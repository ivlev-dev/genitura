//! Property-тесты фасада `genitura` (ADR-0001 §10.1, security S-02/S-06/S-09).
//!
//! Набор детерминирован: каждый `proptest`-раннер запускается с фиксированным
//! seed (`RngSeed::Fixed`) и без записи регрессий на диск. Входы включают
//! граничные значения (`-0.0`, кратные 360°, огромные конечные `f64`,
//! полярные/околополярные широты, южное полушарие), а астрономические
//! property-тесты используют синтетический `Ephemeris` с круговыми орбитами:
//! они не зависят от `GENITURA_TEST_DATA_DIR` и вендоренных данных Octant.

// `deny` вместо `forbid`: единственное исключение — FFI-property-тест
// (модуль `ffi_properties`), который обязан вызывать `unsafe extern "C"`
// функцию `genitura_natal_chart_json`; в самом модуле стоит локальный
// `#[allow(unsafe_code)]` с `// SAFETY:`-комментариями.
#![deny(unsafe_code)]

use std::cmp::Ordering;
use std::fmt::Debug;

use genitura::astro::{
    Epoch, Matrix3, Nutation, apparent_position, apparent_positions, apparent_positions_at_into,
    bias_precession_matrix, cartesian_to_spherical_degrees,
    ecliptic_j2000_to_ecliptic_of_date_matrix, ecliptic_j2000_to_true_equatorial_matrix,
    frame_bias_matrix, normalize_degrees_180, normalize_degrees_360, nutation_iau2000b,
    nutation_matrix, nutations_iau2000b, precession_matrix, precession_nutation_matrices,
    precession_nutation_matrix, rotation_x, rotation_y, rotation_z, spherical_degrees_to_cartesian,
};
use genitura::prelude::*;
use genitura::vedic::nakshatra::{NAKSHATRA_SPAN_DEGREES, PADA_SPAN_DEGREES};
use genitura::vedic::{
    ASHTAKAVARGA_BAV_TOTALS, ASHTAKAVARGA_LAGNA_CONTRIBUTIONS, ASHTAKAVARGA_SAV_TOTAL,
    ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL, AshtakavargaOptions, AshtakavargaPlanet, CharaDashaOptions,
    GocharaOptions, GocharaReference, HoraScheme, NodeGocharaScheme, ShashtiamsaScheme,
    TrikonaZeroRule, VargaOptions, VimshottariOptions, YoginiOptions, ashtakavarga,
    ashtakavarga_from_signs, chara_dasha, ekadhipati_shodhana_row, gochara,
    gochara_with_ashtakavarga, nakshatra_position, trikona_shodhana_row, varga_longitude,
    varga_position, varga_sign, varga_sign_with_options, vimshottari_dasha, yogini_dasha,
};
use genitura::{
    Accuracy, BarycentricState, BodyInfo, DashaSystem, EphemerisError, EphemerisInfo, HouseError,
    HouseOptions, HouseSystem, InputError, ObserverError, RangeError,
    TROPICAL_PROGRESSION_YEAR_DAYS, ValidityWindow,
};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, RngSeed, TestCaseError, TestRunner};

const SIGN_LIST: [Sign; 12] = [
    Sign::Aries,
    Sign::Taurus,
    Sign::Gemini,
    Sign::Cancer,
    Sign::Leo,
    Sign::Virgo,
    Sign::Libra,
    Sign::Scorpio,
    Sign::Sagittarius,
    Sign::Capricorn,
    Sign::Aquarius,
    Sign::Pisces,
];

const ALL_SYSTEMS: [HouseSystem; 10] = [
    HouseSystem::WholeSign,
    HouseSystem::EqualAsc,
    HouseSystem::EqualMc,
    HouseSystem::Porphyry,
    HouseSystem::Alcabitius,
    HouseSystem::Placidus,
    HouseSystem::Koch,
    HouseSystem::Regiomontanus,
    HouseSystem::Campanus,
    HouseSystem::Sripati,
];

const ASPECT_KINDS: [AspectKind; 5] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
];

const MINOR_ASPECT_KINDS: [AspectKind; 6] = [
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

const ALL_ASPECT_KINDS: [AspectKind; 11] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

const ALL_LOTS: [LotKind; 7] = [
    LotKind::Fortune,
    LotKind::Spirit,
    LotKind::Eros,
    LotKind::Victory,
    LotKind::Necessity,
    LotKind::Courage,
    LotKind::Nemesis,
];

const DEFAULT_ASPECT_ORBS: [(AspectKind, f64); 11] = [
    (AspectKind::Conjunction, 8.0),
    (AspectKind::Sextile, 5.0),
    (AspectKind::Square, 7.0),
    (AspectKind::Trine, 7.0),
    (AspectKind::Opposition, 8.0),
    (AspectKind::Semisextile, 2.0),
    (AspectKind::Semisquare, 2.0),
    (AspectKind::Quintile, 1.5),
    (AspectKind::Sesquiquadrate, 2.0),
    (AspectKind::Biquintile, 1.5),
    (AspectKind::Quincunx, 3.0),
];

const AYANAMSHAS: [Ayanamsha; 5] = [
    Ayanamsha::Lahiri,
    Ayanamsha::Raman,
    Ayanamsha::Krishnamurti,
    Ayanamsha::FaganBradley,
    Ayanamsha::Yukteshwar,
];

const CHART_POINTS: [ChartPoint; 8] = [
    ChartPoint::Body(Body::Sun),
    ChartPoint::Body(Body::Moon),
    ChartPoint::Body(Body::Mars),
    ChartPoint::Body(Body::Jupiter),
    ChartPoint::Node(Node::MeanNorth),
    ChartPoint::Angle(ChartAngle::Ascendant),
    ChartPoint::Lot(LotKind::Fortune),
    ChartPoint::Lilith(LilithKind::Mean),
];

const GRAHAS: [Graha; 9] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mercury,
    Graha::Venus,
    Graha::Mars,
    Graha::Jupiter,
    Graha::Saturn,
    Graha::Rahu,
    Graha::Ketu,
];

const SEVEN_PLANETS: [Graha; 7] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mercury,
    Graha::Venus,
    Graha::Mars,
    Graha::Jupiter,
    Graha::Saturn,
];

const ALL_VARGAS: [Varga; 16] = Varga::ALL;

/// Запускает property с фиксированным seed и без файловой персистентности.
fn check_property<T: Debug>(
    seed: u64,
    cases: u32,
    strategy: impl Strategy<Value = T>,
    property: impl Fn(T),
) {
    let config = ProptestConfig {
        cases,
        rng_seed: RngSeed::Fixed(seed),
        failure_persistence: None,
        ..ProptestConfig::default()
    };
    let mut runner = TestRunner::new(config);
    let result = runner.run(&strategy, |value| {
        property(value);
        Ok::<(), TestCaseError>(())
    });
    if let Err(failure) = result {
        panic!("property failed with fixed seed {seed:#x}: {failure}");
    }
}

/// Равномерное значение `[0, 1)` из старших 53 бит `u64`.
fn unit_f64() -> impl Strategy<Value = f64> {
    any::<u64>().prop_map(|bits| {
        const DENOM: f64 = 9_007_199_254_740_992.0; // 2^53
        (bits >> 11) as f64 / DENOM
    })
}

fn range_f64(min: f64, max: f64) -> impl Strategy<Value = f64> {
    unit_f64().prop_map(move |unit| min + unit * (max - min))
}

fn finite_f64() -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(0.0),
        Just(-0.0),
        Just(360.0),
        Just(-360.0),
        Just(720.0),
        Just(-720.0),
        Just(1.0e300),
        Just(-1.0e300),
        Just(f64::MAX),
        Just(f64::MIN),
        any::<f64>().prop_filter("finite", |value| value.is_finite()),
    ]
}

fn sign_strategy() -> impl Strategy<Value = Sign> {
    (0usize..SIGN_LIST.len()).prop_map(|index| SIGN_LIST[index])
}

fn aspect_kind_strategy() -> impl Strategy<Value = AspectKind> {
    (0usize..ASPECT_KINDS.len()).prop_map(|index| ASPECT_KINDS[index])
}

fn ayanamsha_strategy() -> impl Strategy<Value = Ayanamsha> {
    (0usize..AYANAMSHAS.len()).prop_map(|index| AYANAMSHAS[index])
}

fn separation_strategy() -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(0.0),
        Just(-0.0),
        Just(180.0),
        Just(60.0),
        Just(90.0),
        Just(120.0),
        range_f64(0.0, 180.0),
    ]
}

fn distinct_point_pair() -> impl Strategy<Value = (ChartPoint, ChartPoint)> {
    (0usize..CHART_POINTS.len(), 0usize..CHART_POINTS.len()).prop_map(|(first, second)| {
        let second = if first == second {
            (second + 1) % CHART_POINTS.len()
        } else {
            second
        };
        (CHART_POINTS[first], CHART_POINTS[second])
    })
}

fn longitude_strategy() -> impl Strategy<Value = EclipticLongitude> {
    finite_f64().prop_map(|degrees| {
        EclipticLongitude::from_degrees(degrees).expect("finite longitude is accepted")
    })
}

fn sign_index(sign: Sign) -> usize {
    SIGN_LIST
        .iter()
        .position(|&candidate| candidate == sign)
        .expect("known sign")
}

fn angular_difference_deg(first: f64, second: f64) -> f64 {
    (first - second + 180.0).rem_euclid(360.0) - 180.0
}

fn forward_deg(from: f64, to: f64) -> f64 {
    (to - from).rem_euclid(360.0)
}

fn assert_close(actual: f64, expected: f64, tolerance: f64, context: &str) {
    assert!(
        actual.is_finite() && expected.is_finite(),
        "{context}: non-finite values {actual}, {expected}"
    );
    assert!(
        (actual - expected).abs() <= tolerance,
        "{context}: actual {actual}, expected {expected}, diff {} > {tolerance}",
        (actual - expected).abs()
    );
}

// ---------------------------------------------------------------------------
// 1. Углы и единицы
// ---------------------------------------------------------------------------

#[test]
fn property_ecliptic_longitude_normalizes_any_finite_f64() {
    // Явные граничные случаи, включая огромные значения и кратные 360°.
    for degrees in [
        0.0,
        -0.0,
        360.0,
        -360.0,
        720.0,
        -720.0,
        360.0 * 1e10,
        1.0e300,
        -1.0e300,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
    ] {
        let longitude =
            EclipticLongitude::from_degrees(degrees).expect("finite input must be accepted");
        let value = longitude.degrees();
        assert!(
            value.is_finite() && (0.0..360.0).contains(&value),
            "{degrees} normalized to {value}"
        );
        assert!(
            !value.is_sign_negative(),
            "negative zero leaked for {degrees}"
        );
        // `-0.0` и кратные 360° дают ровно 0.0.
        if degrees == 0.0 || degrees.rem_euclid(360.0) == 0.0 {
            assert_eq!(
                value, 0.0,
                "multiple of 360° must normalize to 0.0: {degrees}"
            );
        }
        assert_eq!(
            EclipticLongitude::from_degrees(value).expect("idempotent"),
            longitude
        );
    }

    check_property(0x5EED_0001, 512, finite_f64(), |degrees| {
        let longitude =
            EclipticLongitude::from_degrees(degrees).expect("finite longitude is accepted");
        let value = longitude.degrees();
        assert!(
            value.is_finite() && (0.0..360.0).contains(&value),
            "normalized value {value} for input {degrees}"
        );
        assert!(
            !value.is_sign_negative(),
            "negative zero leaked for input {degrees}"
        );
        let sign = longitude.sign();
        assert!(SIGN_LIST.contains(&sign), "invalid sign for {degrees}");
        let degree_in_sign = longitude.degree_in_sign();
        assert!(
            (0.0..30.0).contains(&degree_in_sign),
            "degree_in_sign {degree_in_sign} for {value}"
        );
        assert_eq!(
            EclipticLongitude::from_degrees(value).expect("idempotent"),
            longitude
        );
        if degrees.abs() < 1.0e9 {
            for shift in [-720.0_f64, -360.0, 360.0, 720.0] {
                let shifted = EclipticLongitude::from_degrees(degrees + shift)
                    .expect("finite shifted longitude");
                assert!(
                    angular_difference_deg(shifted.degrees(), value).abs() < 1.0e-9,
                    "shift {shift} changed {degrees}: {value} vs {}",
                    shifted.degrees()
                );
            }
        }
    });
}

#[test]
fn property_non_finite_angles_are_rejected() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            EclipticLongitude::from_degrees(value),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            EclipticLatitude::from_degrees(value),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            GeographicLongitude::from_degrees(value),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            GeographicLatitude::from_degrees(value),
            Err(Error::Observer(ObserverError::LatitudeOutOfRange))
        ));
        assert!(matches!(
            AyanamshaValue::new(Ayanamsha::Lahiri, value),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            normalize_degrees_360(value),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            normalize_degrees_180(value),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn property_latitude_and_longitude_ranges() {
    check_property(0x5EED_0002, 512, finite_f64(), |degrees| {
        // Эклиптическая широта: [-90, 90] включительно.
        match EclipticLatitude::from_degrees(degrees) {
            Ok(latitude) => {
                assert!((-90.0..=90.0).contains(&degrees));
                assert_eq!(
                    latitude.degrees(),
                    if degrees == 0.0 { 0.0 } else { degrees }
                );
                assert!(
                    latitude.degrees() != 0.0 || !latitude.degrees().is_sign_negative(),
                    "negative zero leaked into ecliptic latitude"
                );
            }
            Err(Error::Input(InputError::OutOfRange { .. })) => {
                assert!(!(-90.0..=90.0).contains(&degrees));
            }
            Err(other) => panic!("unexpected ecliptic latitude error: {other:?}"),
        }

        // Географическая широта: строго (-90, 90); полюса отклоняются.
        match GeographicLatitude::from_degrees(degrees) {
            Ok(latitude) => {
                assert!(degrees > -90.0 && degrees < 90.0);
                assert_eq!(
                    latitude.degrees(),
                    if degrees == 0.0 { 0.0 } else { degrees }
                );
                assert!(
                    latitude.degrees() != 0.0 || !latitude.degrees().is_sign_negative(),
                    "negative zero leaked into geographic latitude"
                );
            }
            Err(Error::Observer(ObserverError::LatitudeOutOfRange)) => {
                assert!(degrees <= -90.0 || degrees >= 90.0);
            }
            Err(other) => panic!("unexpected geographic latitude error: {other:?}"),
        }

        // Долгота: [-180, 180).
        let longitude =
            GeographicLongitude::from_degrees(degrees).expect("finite geographic longitude");
        let value = longitude.degrees();
        assert!(value.is_finite() && (-180.0..180.0).contains(&value));
        assert!(
            value != 0.0 || !value.is_sign_negative(),
            "negative zero leaked into geographic longitude"
        );
        if degrees == 0.0 {
            assert_eq!(value, 0.0);
            assert!(!value.is_sign_negative());
        }
    });
}

#[test]
fn unit_boundaries_are_exact() {
    assert_eq!(
        EclipticLatitude::from_degrees(90.0).unwrap().degrees(),
        90.0
    );
    assert_eq!(
        EclipticLatitude::from_degrees(-90.0).unwrap().degrees(),
        -90.0
    );
    assert!(matches!(
        EclipticLatitude::from_degrees(90.000_000_1),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        EclipticLatitude::from_degrees(-90.000_000_1),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        GeographicLatitude::from_degrees(90.0),
        Err(Error::Observer(ObserverError::LatitudeOutOfRange))
    ));
    assert!(matches!(
        GeographicLatitude::from_degrees(-90.0),
        Err(Error::Observer(ObserverError::LatitudeOutOfRange))
    ));
    assert_eq!(
        GeographicLatitude::from_degrees(-0.0).unwrap().degrees(),
        0.0
    );
    assert!(
        !GeographicLatitude::from_degrees(-0.0)
            .unwrap()
            .degrees()
            .is_sign_negative()
    );
    assert_eq!(
        GeographicLongitude::from_degrees(180.0).unwrap().degrees(),
        -180.0
    );
    assert_eq!(
        GeographicLongitude::from_degrees(-180.0).unwrap().degrees(),
        -180.0
    );
}

#[test]
fn property_ayanamsha_value_invariants() {
    check_property(
        0x5EED_0003,
        256,
        (ayanamsha_strategy(), finite_f64()),
        |(model, degrees)| {
            let value = AyanamshaValue::new(model, degrees).expect("finite ayanamsha");
            assert_eq!(value.model(), model);
            let normalized = value.degrees();
            assert!(
                normalized.is_finite() && (0.0..360.0).contains(&normalized),
                "ayanamsha normalized to {normalized} for {degrees}"
            );
            assert!(
                !normalized.is_sign_negative(),
                "negative zero leaked for ayanamsha {degrees}"
            );
            assert_eq!(
                AyanamshaValue::new(model, normalized).expect("idempotent"),
                value
            );
        },
    );
}

// ---------------------------------------------------------------------------
// 2. Аспекты
// ---------------------------------------------------------------------------

#[test]
fn property_aspect_canonical_order_orb_and_symmetry() {
    check_property(
        0x5EED_0010,
        512,
        (
            distinct_point_pair(),
            aspect_kind_strategy(),
            separation_strategy(),
        ),
        |((first, second), kind, separation)| {
            let aspect = Aspect::new(first, second, kind, separation).expect("valid aspect");
            assert_eq!(aspect.kind(), kind);
            assert_eq!(aspect.exact_degrees(), kind.exact_degrees());
            assert_eq!(
                aspect.separation_degrees(),
                if separation == 0.0 { 0.0 } else { separation }
            );
            assert!(aspect.first() < aspect.second(), "canonical pair order");
            assert!(aspect.separation_degrees().is_finite());
            assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
            let expected_orb = (aspect.separation_degrees() - exact_angle(kind)).abs();
            assert_close(aspect.orb_degrees(), expected_orb, 1.0e-12, "orb");
            assert!(aspect.orb_degrees() >= 0.0);

            let reversed = Aspect::new(second, first, kind, separation).expect("symmetric");
            assert_eq!(aspect, reversed);
            assert_eq!(reversed.orb_degrees(), aspect.orb_degrees());
        },
    );
}

fn exact_angle(kind: AspectKind) -> f64 {
    match kind {
        AspectKind::Conjunction => 0.0,
        AspectKind::Sextile => 60.0,
        AspectKind::Square => 90.0,
        AspectKind::Trine => 120.0,
        AspectKind::Opposition => 180.0,
        _ => panic!("unknown aspect kind in test"),
    }
}

#[test]
fn property_aspect_rejects_invalid_inputs() {
    let first = CHART_POINTS[0];
    let second = CHART_POINTS[1];
    assert!(matches!(
        Aspect::new(first, first, AspectKind::Trine, 120.0),
        Err(Error::Input(InputError::InvalidValue {
            field: "aspect",
            ..
        }))
    ));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Aspect::new(first, second, AspectKind::Trine, bad),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
    for bad in [-0.000_001, 180.000_001, 1.0e300, -1.0e300] {
        assert!(matches!(
            Aspect::new(first, second, AspectKind::Trine, bad),
            Err(Error::Input(InputError::OutOfRange { .. }))
        ));
    }
    // Границы включительны.
    assert!(Aspect::new(first, second, AspectKind::Conjunction, 0.0).is_ok());
    assert!(Aspect::new(first, second, AspectKind::Opposition, 180.0).is_ok());
    // `-0.0` нормализуется в 0.0.
    let zero = Aspect::new(first, second, AspectKind::Conjunction, -0.0).unwrap();
    assert_eq!(zero.separation_degrees(), 0.0);
    assert!(!zero.separation_degrees().is_sign_negative());
}

#[test]
fn property_aspect_options_validation_and_accessors() {
    check_property(
        0x5EED_0011,
        256,
        (
            aspect_kind_strategy(),
            prop_oneof![Just(0.0), Just(-0.0), Just(180.0), range_f64(0.0, 180.0)],
        ),
        |(kind, orb)| {
            let options = AspectOptions::none()
                .include_angles(true)
                .include_nodes(true)
                .include_lots(true);
            for candidate in ASPECT_KINDS {
                assert_eq!(options.orb_degrees(candidate), None);
            }
            assert!(options.includes_angles());
            assert!(options.includes_nodes());
            assert!(options.includes_lots());
            let options = options.with_aspect(kind, orb).expect("valid orb");
            let stored = options.orb_degrees(kind).expect("aspect enabled");
            assert_eq!(stored, if orb == 0.0 { 0.0 } else { orb });
            assert!(!stored.is_sign_negative());
            for other in ASPECT_KINDS {
                if other != kind {
                    assert_eq!(options.orb_degrees(other), None);
                }
            }
        },
    );

    let base = AspectOptions::major();
    for kind in ASPECT_KINDS {
        assert!(base.orb_degrees(kind).is_some());
    }
    for bad in [f64::NAN, f64::INFINITY, -0.1, 180.1, 1.0e300] {
        assert!(base.clone().with_aspect(AspectKind::Trine, bad).is_err());
    }
}

// ---------------------------------------------------------------------------
// 3. Дома
// ---------------------------------------------------------------------------

fn assert_valid_houses(houses: &Houses) {
    let boundaries = houses.boundaries();
    let madhyas = houses.madhyas();
    let mut total_span = 0.0;
    for index in 0..12 {
        let boundary = boundaries[index];
        let next = boundaries[(index + 1) % 12];
        let madhya = madhyas[index];
        for angle in [boundary, next, madhya] {
            let value = angle.degrees();
            assert!(value.is_finite(), "non-finite house angle");
            assert!((0.0..360.0).contains(&value), "angle out of range: {value}");
            assert!(!value.is_sign_negative(), "negative zero in houses");
        }
        let span = forward_deg(boundary.degrees(), next.degrees());
        assert!(
            span > 0.0 && span < 360.0,
            "non-positive/degenerate span {span} in house {}",
            index + 1
        );
        total_span += span;
        let house = HouseNumber::new((index + 1) as u8).expect("valid house number");
        assert_close(
            houses.span_degrees(house),
            span,
            1.0e-9,
            "span_degrees matches boundary arc",
        );
        assert_eq!(houses.boundary(house), boundary);
        assert_eq!(houses.madhya(house), madhya);

        let offset = forward_deg(boundary.degrees(), madhya.degrees());
        assert!(
            offset > 0.0 && offset < span,
            "madhya not strictly inside house {}: offset {offset}, span {span}",
            index + 1
        );
        // Полуоткрытое правило [start, end): граница принадлежит своему дому.
        assert_eq!(
            houses.house_of(boundary),
            house,
            "boundary of house {} maps to {:?}",
            index + 1,
            houses.house_of(boundary)
        );
        assert_eq!(
            houses.house_of(madhya),
            house,
            "madhya of house {} maps to {:?}",
            index + 1,
            houses.house_of(madhya)
        );
        for fraction in [0.01, 0.25, 0.5, 0.75, 0.99] {
            let sample = EclipticLongitude::from_degrees(boundary.degrees() + span * fraction)
                .expect("sample longitude");
            assert_eq!(
                houses.house_of(sample),
                house,
                "sample {fraction} of house {} mapped to {:?}",
                index + 1,
                houses.house_of(sample)
            );
        }
        if span > 1.0e-5 {
            let before = EclipticLongitude::from_degrees(next.degrees() - 1.0e-6)
                .expect("longitude just before boundary");
            assert_eq!(
                houses.house_of(before),
                house,
                "just before start of house {}",
                (index + 1) % 12 + 1
            );
        }
    }
    assert_close(total_span, 360.0, 1.0e-6, "sum of house spans");
}

fn houses_case_strategy() -> impl Strategy<Value = (f64, f64, f64, f64, usize, bool)> {
    (
        prop_oneof![
            range_f64(2_320_000.0, 2_580_000.0),
            Just(2_451_545.0),
            Just(2_305_448.0),
            Just(2_598_006.0),
        ],
        prop_oneof![
            range_f64(-89.5, 89.5),
            Just(-85.0),
            Just(-66.0),
            Just(-23.5),
            Just(0.0),
            Just(23.5),
            Just(66.0),
            Just(85.0),
        ],
        range_f64(-180.0, 180.0),
        range_f64(-1_000.0, 9_000.0),
        0usize..ALL_SYSTEMS.len(),
        any::<bool>(),
    )
}

fn house_case_inputs(
    jd: f64,
    latitude: f64,
    longitude: f64,
    elevation: f64,
    sidereal: bool,
) -> (Moment, Observer, Zodiac) {
    let utc = JulianDate::<Utc>::from_jd(jd).expect("valid UTC JD");
    let moment = Moment::from_utc(utc).expect("valid moment");
    let observer = Observer::new(
        GeographicLatitude::from_degrees(latitude).expect("non-polar latitude"),
        GeographicLongitude::from_degrees(longitude).expect("finite longitude"),
        elevation,
    )
    .expect("valid elevation");
    let zodiac = if sidereal {
        Zodiac::Sidereal(Ayanamsha::Lahiri)
    } else {
        Zodiac::Tropical
    };
    (moment, observer, zodiac)
}

#[test]
fn property_houses_valid_or_typed_error_for_all_systems_and_latitudes() {
    check_property(
        0x5EED_0020,
        48,
        houses_case_strategy(),
        |(jd, latitude, longitude, elevation, system_index, sidereal)| {
            let (moment, observer, zodiac) =
                house_case_inputs(jd, latitude, longitude, elevation, sidereal);
            let system = ALL_SYSTEMS[system_index];
            let options = HouseOptions::new(system);
            match houses(&moment, &observer, zodiac, &options) {
                Ok(result) => {
                    assert_eq!(result.value.system(), system);
                    assert!(
                        result.warnings.is_empty(),
                        "fallback must not occur with HouseFallback::Error"
                    );
                    assert_valid_houses(&result.value);
                }
                Err(Error::House(error)) => match error {
                    HouseError::UndefinedAtLatitude { latitude_deg, .. } => {
                        assert_close(latitude_deg, latitude, 1.0e-9, "error latitude");
                        assert!(latitude_deg.is_finite());
                    }
                    HouseError::DegenerateGeometry { .. } => {}
                    other => panic!("unexpected house error variant: {other:?}"),
                },
                Err(other) => panic!(
                    "houses() must return Ok or typed HouseError, got {other:?} \
                     (system={system}, lat={latitude}, jd={jd})"
                ),
            }
        },
    );
}

#[test]
fn property_houses_fallback_is_explicit_and_valid() {
    check_property(
        0x5EED_0021,
        32,
        (
            houses_case_strategy(),
            prop_oneof![
                Just(HouseFallback::Porphyry),
                Just(HouseFallback::WholeSign)
            ],
        ),
        |((jd, latitude, longitude, elevation, system_index, sidereal), fallback)| {
            let (moment, observer, zodiac) =
                house_case_inputs(jd, latitude, longitude, elevation, sidereal);
            let requested = ALL_SYSTEMS[system_index];
            let options = HouseOptions {
                system: requested,
                fallback,
            };
            match houses(&moment, &observer, zodiac, &options) {
                Ok(result) => {
                    assert_valid_houses(&result.value);
                    let used = result.value.system();
                    let fallback_warning = result.warnings.iter().any(|warning| {
                        matches!(
                            warning,
                            Warning::HouseFallback {
                                requested: warning_requested,
                                used: warning_used,
                                ..
                            } if *warning_requested == requested && *warning_used == used
                        )
                    });
                    if used == requested {
                        assert!(!fallback_warning, "unexpected fallback warning");
                    } else {
                        let expected_used = match fallback {
                            HouseFallback::Porphyry => HouseSystem::Porphyry,
                            HouseFallback::WholeSign => HouseSystem::WholeSign,
                            _ => panic!("unexpected fallback policy"),
                        };
                        assert_eq!(used, expected_used);
                        assert!(fallback_warning, "fallback must be reported as warning");
                    }
                }
                Err(Error::House(_)) => {}
                Err(other) => panic!("unexpected houses() error with fallback: {other:?}"),
            }
        },
    );
}

#[test]
fn houses_grid_covers_all_systems_and_both_hemispheres() {
    let latitudes = [-85.0, -60.0, -23.5, 0.0, 23.5, 60.0, 85.0];
    let jds = [
        2_451_545.0, // 2000-01-01 12:00
        2_451_662.0, // около мартовского равноденствия 2000
        2_451_936.0, // около июньского солнцестояния 2000
        2_420_000.5, // ~1914 (южное полушарие, другая эпоха)
        2_500_000.5, // ~2132
    ];
    for &latitude in &latitudes {
        for &jd in &jds {
            let (moment, observer, zodiac) = house_case_inputs(jd, latitude, 37.6173, 150.0, false);
            for system in ALL_SYSTEMS {
                let result = houses(&moment, &observer, zodiac, &HouseOptions::new(system));
                match result {
                    Ok(result) => {
                        assert_eq!(result.value.system(), system);
                        assert_valid_houses(&result.value);
                    }
                    Err(Error::House(_)) => {
                        // Placidus/Koch и околополярные системы могут быть
                        // неопределены; на средних широтах ожидаем успех.
                        assert!(
                            latitude.abs() > 60.0,
                            "system {system} failed at latitude {latitude}: unexpected"
                        );
                    }
                    Err(other) => panic!(
                        "unexpected error at lat={latitude}, jd={jd}, system={system}: {other:?}"
                    ),
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Астрономия и ядро
// ---------------------------------------------------------------------------

#[test]
fn property_astro_angle_normalization_and_parity_with_core() {
    check_property(0x5EED_0030, 512, finite_f64(), |degrees| {
        let astro = normalize_degrees_360(degrees).expect("finite astro normalization");
        let core = EclipticLongitude::from_degrees(degrees)
            .expect("finite core normalization")
            .degrees();
        assert!(astro.is_finite() && (0.0..360.0).contains(&astro));
        assert!(!astro.is_sign_negative());
        // Паритет скалярной нормализации ядра/астрологического слоя.
        assert_eq!(
            astro, core,
            "astro/core normalization mismatch for {degrees}"
        );

        let wrapped = normalize_degrees_180(degrees).expect("finite 180 normalization");
        assert!(wrapped.is_finite() && (-180.0..180.0).contains(&wrapped));
        assert!(
            wrapped != 0.0 || !wrapped.is_sign_negative(),
            "negative zero leaked into normalize_degrees_180"
        );
        if degrees.abs() < 1.0e9 {
            let expected_diff = angular_difference_deg(degrees, 0.0);
            assert_close(wrapped, expected_diff, 1.0e-9, "normalize_degrees_180");
        }
    });
}

#[test]
fn property_spherical_cartesian_round_trip() {
    check_property(
        0x5EED_0031,
        256,
        (
            range_f64(1.0e-6, 1.0e3),
            range_f64(-720.0, 720.0),
            prop_oneof![
                Just(90.0_f64),
                Just(-90.0_f64),
                Just(0.0_f64),
                range_f64(-90.0, 90.0),
            ],
        ),
        |(radius, longitude, latitude)| {
            let cartesian = spherical_degrees_to_cartesian(radius, longitude, latitude)
                .expect("valid spherical coordinates");
            assert!(cartesian.iter().all(|component| component.is_finite()));
            let back = cartesian_to_spherical_degrees(cartesian).expect("finite cartesian vector");
            assert!(back.radius().is_finite() && back.radius() >= 0.0);
            assert_close(
                back.radius(),
                radius,
                1.0e-9 * radius.max(1.0),
                "radius round-trip",
            );
            assert!(
                back.latitude_deg().is_finite() && (-90.0..=90.0).contains(&back.latitude_deg())
            );
            assert!(
                back.longitude_deg().is_finite() && (0.0..360.0).contains(&back.longitude_deg())
            );
            assert!(!back.longitude_deg().is_sign_negative());
            assert_close(
                back.latitude_deg(),
                latitude,
                1.0e-9 * (1.0 + latitude.abs()),
                "latitude round-trip",
            );
            if latitude.abs() < 89.999 {
                assert!(
                    angular_difference_deg(back.longitude_deg(), longitude).abs() <= 1.0e-8,
                    "longitude round-trip: lon={longitude}, lat={latitude}, back={}",
                    back.longitude_deg()
                );
            } else {
                assert_close(
                    back.latitude_deg().abs(),
                    90.0,
                    1.0e-9,
                    "polar latitude magnitude",
                );
            }
        },
    );

    assert!(matches!(
        spherical_degrees_to_cartesian(-1.0, 0.0, 0.0),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(cartesian_to_spherical_degrees([0.0, 0.0, 0.0]).is_err());
}

fn assert_orthogonal(matrix: Matrix3, tolerance: f64, context: &str) {
    let rows = matrix.rows();
    let product = matrix.transpose().mul_mat(matrix);
    let product_rows = product.rows();
    for (row, product_row) in product_rows.iter().enumerate() {
        for (column, value) in product_row.iter().enumerate() {
            let expected = if row == column { 1.0 } else { 0.0 };
            assert!(
                value.is_finite() && (value - expected).abs() <= tolerance,
                "{context}: (R^T R)[{row}][{column}] = {value}, expected {expected}"
            );
        }
    }
    let determinant = rows[0][0] * (rows[1][1] * rows[2][2] - rows[1][2] * rows[2][1])
        - rows[0][1] * (rows[1][0] * rows[2][2] - rows[1][2] * rows[2][0])
        + rows[0][2] * (rows[1][0] * rows[2][1] - rows[1][1] * rows[2][0]);
    assert!(
        determinant.is_finite() && (determinant - 1.0).abs() <= tolerance * 10.0,
        "{context}: determinant {determinant}"
    );
    let vector = [0.37_f64, -0.81, 0.45];
    let rotated = matrix
        .mul_vec(vector)
        .expect("finite matrix-vector product");
    let original_length =
        (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    let rotated_length =
        (rotated[0] * rotated[0] + rotated[1] * rotated[1] + rotated[2] * rotated[2]).sqrt();
    assert_close(
        rotated_length,
        original_length,
        tolerance * 4.0,
        "norm preservation",
    );
}

#[test]
fn property_rotation_and_precession_matrices_are_orthogonal() {
    check_property(
        0x5EED_0032,
        256,
        range_f64(-10.0 * std::f64::consts::PI, 10.0 * std::f64::consts::PI),
        |angle| {
            assert_orthogonal(
                rotation_x(angle).expect("rotation_x"),
                1.0e-12,
                "rotation_x",
            );
            assert_orthogonal(
                rotation_y(angle).expect("rotation_y"),
                1.0e-12,
                "rotation_y",
            );
            assert_orthogonal(
                rotation_z(angle).expect("rotation_z"),
                1.0e-12,
                "rotation_z",
            );
        },
    );

    check_property(
        0x5EED_0033,
        256,
        range_f64(2_305_448.5, 2_598_006.5),
        |jd| {
            let tt = JulianDate::<Tt>::from_jd(jd).expect("valid TT JD");
            assert_orthogonal(frame_bias_matrix(), 1.0e-12, "frame_bias");
            assert_orthogonal(
                bias_precession_matrix(tt).expect("bias_precession"),
                1.0e-11,
                "bias_precession",
            );
            assert_orthogonal(
                precession_matrix(tt).expect("precession"),
                1.0e-11,
                "precession",
            );
            assert_orthogonal(nutation_matrix(tt).expect("nutation"), 1.0e-11, "nutation");
            assert_orthogonal(
                precession_nutation_matrix(tt).expect("precession_nutation"),
                1.0e-11,
                "precession_nutation",
            );
            assert_orthogonal(
                ecliptic_j2000_to_true_equatorial_matrix(tt).expect("ecliptic_true"),
                1.0e-11,
                "ecliptic_j2000_to_true_equatorial_matrix",
            );
            assert_orthogonal(
                ecliptic_j2000_to_ecliptic_of_date_matrix(tt).expect("ecliptic_date"),
                1.0e-11,
                "ecliptic_j2000_to_ecliptic_of_date_matrix",
            );
        },
    );
}

#[test]
fn property_batch_astro_matches_scalar_single() {
    check_property(
        0x5EED_0034,
        64,
        prop::collection::vec(range_f64(2_320_000.5, 2_580_000.5), 1..=16),
        |jds| {
            let times: Vec<JulianDate<Tt>> = jds
                .iter()
                .map(|&jd| JulianDate::<Tt>::from_jd(jd).expect("valid TT JD"))
                .collect();
            let mut nutations = vec![Nutation::new(0.0, 0.0).expect("zero nutation"); times.len()];
            nutations_iau2000b(&times, &mut nutations).expect("batch nutations");
            let mut matrices =
                vec![
                    Matrix3::from_rows([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
                        .expect("identity matrix");
                    times.len()
                ];
            precession_nutation_matrices(&times, &mut matrices).expect("batch matrices");

            for (index, &time) in times.iter().enumerate() {
                let single_nutation = nutation_iau2000b(time).expect("single nutation");
                assert_close(
                    nutations[index].delta_psi_rad(),
                    single_nutation.delta_psi_rad(),
                    1.0e-12,
                    "nutation delta_psi",
                );
                assert_close(
                    nutations[index].delta_eps_rad(),
                    single_nutation.delta_eps_rad(),
                    1.0e-12,
                    "nutation delta_eps",
                );
                let single_matrix = precession_nutation_matrix(time).expect("single matrix");
                for (row, single_row) in single_matrix.rows().iter().enumerate() {
                    for (column, value) in single_row.iter().enumerate() {
                        assert_close(
                            matrices[index].rows()[row][column],
                            *value,
                            1.0e-12,
                            "precession-nutation matrix element",
                        );
                    }
                }
            }
        },
    );

    // Ошибки длин и диапазона типизированы и не зависят от паники.
    let time = JulianDate::<Tt>::from_jd(2_451_545.0).unwrap();
    let mut short_out = Vec::new();
    assert!(matches!(
        nutations_iau2000b(&[time], &mut short_out),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    let mut matrices = vec![frame_bias_matrix()];
    assert!(matches!(
        precession_nutation_matrices(&[], &mut matrices),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    let outside = JulianDate::<Tt>::from_jd(2_598_007.5).unwrap();
    assert!(matches!(
        nutation_iau2000b(outside),
        Err(Error::Range(RangeError::OutsideGuaranteedRange { .. }))
    ));
}

#[test]
fn property_apparent_positions_batch_matches_single() {
    let ephemeris = SyntheticEphemeris::new();
    let bodies = [Body::Sun, Body::Moon, Body::Mars];
    check_property(
        0x5EED_0035,
        48,
        prop::collection::vec(range_f64(2_400_000.5, 2_500_000.5), 1..=4),
        |jds| {
            let moments: Vec<Moment> = jds
                .iter()
                .map(|&jd| {
                    Moment::from_utc(JulianDate::<Utc>::from_jd(jd).expect("UTC")).expect("moment")
                })
                .collect();
            let epochs: Vec<Epoch> = moments
                .iter()
                .map(|moment| Epoch::from_moment(moment).expect("epoch"))
                .collect();
            let batch = apparent_positions(&ephemeris, &moments, &bodies, None)
                .expect("batch apparent positions");
            assert_eq!(batch.len(), moments.len() * bodies.len());
            let mut into = vec![batch[0]; batch.len()];
            apparent_positions_at_into(&ephemeris, &epochs, &bodies, None, &mut into)
                .expect("into batch");
            assert_eq!(into, batch);

            for (epoch_index, epoch) in epochs.iter().enumerate() {
                for (body_index, &body) in bodies.iter().enumerate() {
                    let single =
                        genitura::astro::apparent_position_at(&ephemeris, *epoch, None, body)
                            .expect("single apparent position");
                    let batched = batch[epoch_index * bodies.len() + body_index];
                    assert_eq!(batched.longitude(), single.longitude());
                    assert_eq!(batched.latitude(), single.latitude());
                    assert_close(
                        batched.distance_au(),
                        single.distance_au(),
                        1.0e-12,
                        "distance",
                    );
                    let longitude = batched.longitude().degrees();
                    assert!(
                        longitude.is_finite() && (0.0..360.0).contains(&longitude),
                        "longitude {longitude}"
                    );
                }
            }
        },
    );

    // Несовпадение длины `out` не должно менять буфер.
    let moment =
        Moment::from_utc(JulianDate::<Utc>::from_jd(2_451_545.0).expect("UTC")).expect("moment");
    let epoch = Epoch::from_moment(&moment).expect("epoch");
    let mut out = vec![apparent_position(&ephemeris, &moment, None, Body::Sun).expect("sun"); 1];
    let before = out[0];
    assert!(apparent_positions_at_into(&ephemeris, &[epoch], &bodies, None, &mut out).is_err());
    assert_eq!(out[0], before);
}

// ---------------------------------------------------------------------------
// 5. Накшатры, варги, Аштакаварга, гочара
// ---------------------------------------------------------------------------

#[test]
fn property_nakshatra_and_pada_invariants_and_boundaries() {
    check_property(0x5EED_0040, 512, longitude_strategy(), |longitude| {
        let position = nakshatra_position(longitude);
        let nakshatra = position.nakshatra();
        let nakshatra_index = usize::from(nakshatra.index());
        assert!(nakshatra_index < 27, "nakshatra index {nakshatra_index}");
        assert!(
            (1..=4).contains(&position.pada()),
            "pada {}",
            position.pada()
        );
        assert!(SIGN_LIST.contains(&position.pada_sign()));
        assert_eq!(position.lord(), nakshatra.lord());
        assert_eq!(
            position.pada_sign(),
            varga_sign(Varga::D9Navamsa, longitude)
        );
        assert!((0.0..1.0).contains(&position.fraction()));
        assert!((0.0..=1.0).contains(&position.remaining_fraction()));
        assert!(
            (position.fraction() + position.remaining_fraction() - 1.0).abs() < 1.0e-12
                || position.fraction() == 0.0,
            "fraction/remaining mismatch for {}",
            longitude.degrees()
        );
        assert!(
            (0.0..NAKSHATRA_SPAN_DEGREES).contains(&position.degrees_into_nakshatra())
                || position.degrees_into_nakshatra() == 0.0
        );
        assert!(position.degrees_into_nakshatra().is_finite());
        assert!(position.offset_in_nakshatra_deg().is_finite());
        assert!(position.elapsed_degrees().is_finite());
        let expected_nakshatra =
            ((longitude.degrees() / NAKSHATRA_SPAN_DEGREES).floor() as usize).min(26);
        assert_eq!(
            nakshatra_index,
            expected_nakshatra,
            "nakshatra index for {}",
            longitude.degrees()
        );
    });

    // Непрерывность всех 27 границ накшатр и 108 границ пад.
    for nakshatra_index in 0..27 {
        let span = NAKSHATRA_SPAN_DEGREES;
        let start = (nakshatra_index as f64) * span;
        let start_lon = EclipticLongitude::from_degrees(start).expect("start");
        let at_start = nakshatra_position(start_lon);
        assert_eq!(
            usize::from(at_start.nakshatra().index()),
            nakshatra_index,
            "start of nakshatra {nakshatra_index}"
        );
        assert_eq!(at_start.pada(), 1);
        assert_eq!(at_start.remaining_fraction(), 1.0);
        assert_eq!(at_start.fraction(), 0.0);

        let end_inside = EclipticLongitude::from_degrees(start + span - 1.0e-7).expect("end");
        let near_end = nakshatra_position(end_inside);
        assert_eq!(
            usize::from(near_end.nakshatra().index()),
            nakshatra_index,
            "end of nakshatra {nakshatra_index}"
        );
        assert_eq!(near_end.pada(), 4);
        assert!(near_end.remaining_fraction() > 0.0);
    }
    for pada_total in 0..108 {
        let start = (pada_total as f64) * PADA_SPAN_DEGREES;
        let longitude = EclipticLongitude::from_degrees(start).expect("pada start");
        let position = nakshatra_position(longitude);
        assert_eq!(
            usize::from(position.nakshatra().index()),
            pada_total / 4,
            "nakshatra at pada {pada_total}"
        );
        assert_eq!(position.pada(), (pada_total % 4 + 1) as u8);
        let near = nakshatra_position(
            EclipticLongitude::from_degrees(start + PADA_SPAN_DEGREES - 1.0e-7).expect("near"),
        );
        assert_eq!(near.pada(), (pada_total % 4 + 1) as u8);
    }
}

#[test]
fn property_vargas_cover_all_sixteen_divisions() {
    check_property(0x5EED_0041, 128, longitude_strategy(), |longitude| {
        for varga in ALL_VARGAS {
            let sign = varga_sign(varga, longitude);
            assert!(SIGN_LIST.contains(&sign));
            let position = varga_position(varga, longitude);
            assert_eq!(position.varga(), varga);
            assert_eq!(position.sign(), sign);
            assert_eq!(position.longitude(), varga_longitude(varga, longitude));
            let varga_lon = position.longitude().degrees();
            assert!(
                varga_lon.is_finite() && (0.0..360.0).contains(&varga_lon),
                "varga longitude {varga_lon} for {varga:?}"
            );
            assert!(!varga_lon.is_sign_negative());
            assert_eq!(position.longitude().sign(), sign);
            let degree = position.degree_in_sign();
            assert!(degree.is_finite() && (0.0..30.0).contains(&degree));
            let fraction = position.part_fraction();
            assert!(fraction.is_finite() && (0.0..=1.0).contains(&fraction));
            assert!(position.part_index() <= 60);
        }
        let d1 = varga_position(Varga::D1Rasi, longitude);
        assert_eq!(d1.longitude(), longitude);
        assert_eq!(d1.sign(), longitude.sign());
        assert_eq!(d1.part_index(), 0);
    });

    // Школьные варианты D2/D60 также дают валидные Sign/долготы.
    check_property(
        0x5EED_0042,
        64,
        (
            longitude_strategy(),
            (0usize..3).prop_map(|index| match index {
                0 => HoraScheme::ParasharaTwoSigns,
                1 => HoraScheme::ParivrittiDvaya,
                _ => HoraScheme::Kashinatha,
            }),
            (0usize..3).prop_map(|index| match index {
                0 => ShashtiamsaScheme::OwnSignForward,
                1 => ShashtiamsaScheme::FromAries,
                _ => ShashtiamsaScheme::EvenReverse,
            }),
        ),
        |(longitude, hora, shashtiamsa)| {
            let options = VargaOptions::new()
                .with_hora(hora)
                .with_shashtiamsa(shashtiamsa);
            for varga in [Varga::D2Hora, Varga::D60Shashtiamsa] {
                let sign = varga_sign_with_options(varga, longitude, options);
                assert!(SIGN_LIST.contains(&sign));
                let position =
                    genitura::vedic::varga_position_with_options(varga, longitude, options);
                assert_eq!(position.sign(), sign);
                assert_eq!(position.options(), options);
                let value = position.longitude().degrees();
                assert!(value.is_finite() && (0.0..360.0).contains(&value));
            }
        },
    );
}

#[test]
fn property_ashtakavarga_control_totals() {
    check_property(
        0x5EED_0043,
        128,
        (sign_strategy(), prop::collection::vec(sign_strategy(), 7)),
        |(lagna, signs)| {
            let graha_signs: Vec<(Graha, Sign)> =
                SEVEN_PLANETS.iter().copied().zip(signs).collect();
            let options = AshtakavargaOptions::new();
            let av = ashtakavarga_from_signs(lagna, &graha_signs, &options)
                .expect("ashtakavarga from signs");
            let checks = av.checks();
            assert!(checks.valid(), "ashtakavarga checks: {checks:?}");
            assert_eq!(checks.bav_totals(), ASHTAKAVARGA_BAV_TOTALS);
            assert_eq!(checks.sav_total(), ASHTAKAVARGA_SAV_TOTAL);
            assert_eq!(checks.sav_total(), 337);
            assert_eq!(checks.sav_without_lagna_total(), 337);
            assert_eq!(checks.expected_sav_total(), 337);
            assert_eq!(
                checks.lagna_contributor_bindus(),
                ASHTAKAVARGA_LAGNA_CONTRIBUTIONS
            );
            assert_eq!(ASHTAKAVARGA_BAV_TOTALS[7], 49);
            assert_eq!(ASHTAKAVARGA_SAV_TOTAL, 337);
            assert_eq!(ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL, 386);

            for (index, planet) in AshtakavargaPlanet::ALL.iter().copied().enumerate() {
                assert_eq!(planet.index(), index);
                let total: u16 = av.bav(planet).iter().map(|&value| u16::from(value)).sum();
                assert_eq!(
                    total, ASHTAKAVARGA_BAV_TOTALS[index],
                    "BAV total for {planet:?}"
                );
                for (sign_index, sign) in SIGN_LIST.iter().copied().enumerate() {
                    assert_eq!(av.bindus(planet, sign), av.bav(planet)[sign_index]);
                }
            }
            assert_eq!(
                av.lagna_bav()
                    .iter()
                    .map(|&value| u16::from(value))
                    .sum::<u16>(),
                49
            );
            let sav_sum: u16 = av.sav().iter().sum();
            assert_eq!(sav_sum, 337);
            for (sign_index, sign) in SIGN_LIST.iter().copied().enumerate() {
                let from_bav: u16 = SEVEN_PLANETS
                    .iter()
                    .copied()
                    .map(|graha| {
                        let planet = AshtakavargaPlanet::from_graha(graha).expect("seven planet");
                        u16::from(av.bav(planet)[sign_index])
                    })
                    .sum();
                assert_eq!(av.sav()[sign_index], from_bav);
                assert_eq!(av.sav_bindus(sign), from_bav);
            }

            let with_lagna_options = AshtakavargaOptions::new().with_lagna_bav_in_sav(true);
            let with_lagna = ashtakavarga_from_signs(lagna, &graha_signs, &with_lagna_options)
                .expect("ashtakavarga with lagna");
            assert!(with_lagna.checks().valid());
            assert_eq!(with_lagna.checks().sav_total(), 386);
            assert_eq!(with_lagna.checks().sav_without_lagna_total(), 337);
            assert_eq!(with_lagna.checks().expected_sav_total(), 386);
            assert_eq!(with_lagna.sav().iter().sum::<u16>(), 386);
            for sign_index in 0..12 {
                assert_eq!(
                    with_lagna.sav()[sign_index],
                    av.sav()[sign_index] + u16::from(av.lagna_bav()[sign_index])
                );
            }
        },
    );

    // Дубликат/отсутствие грахи — типизированная ошибка.
    let mut duplicate = vec![(Graha::Sun, Sign::Aries); 7];
    duplicate[0] = (Graha::Moon, Sign::Taurus);
    assert!(matches!(
        ashtakavarga_from_signs(Sign::Aries, &duplicate, &AshtakavargaOptions::new()),
        Err(Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.graha_signs",
            ..
        }))
    ));
    let missing: Vec<(Graha, Sign)> = SEVEN_PLANETS
        .iter()
        .take(6)
        .copied()
        .map(|graha| (graha, Sign::Aries))
        .collect();
    assert!(matches!(
        ashtakavarga_from_signs(Sign::Aries, &missing, &AshtakavargaOptions::new()),
        Err(Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.graha_signs",
            ..
        }))
    ));
}

fn graha_point(graha: Graha) -> ChartPoint {
    match graha {
        Graha::Sun => ChartPoint::Body(Body::Sun),
        Graha::Moon => ChartPoint::Body(Body::Moon),
        Graha::Mercury => ChartPoint::Body(Body::Mercury),
        Graha::Venus => ChartPoint::Body(Body::Venus),
        Graha::Mars => ChartPoint::Body(Body::Mars),
        Graha::Jupiter => ChartPoint::Body(Body::Jupiter),
        Graha::Saturn => ChartPoint::Body(Body::Saturn),
        Graha::Rahu => ChartPoint::Node(Node::MeanNorth),
        Graha::Ketu => ChartPoint::Node(Node::MeanSouth),
        _ => panic!("unexpected graha"),
    }
}

fn synthetic_vedic_chart(moment: &Moment, lagna_degrees: f64, longitudes: &[f64; 9]) -> VedicChart {
    let placements: Vec<(ChartPoint, EclipticLongitude)> = GRAHAS
        .iter()
        .copied()
        .zip(longitudes)
        .map(|(graha, &degrees)| {
            (
                graha_point(graha),
                EclipticLongitude::from_degrees(degrees).expect("valid longitude"),
            )
        })
        .collect();
    VedicChart::from_placements(
        moment.clone(),
        EclipticLongitude::from_degrees(lagna_degrees).expect("valid lagna"),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic vedic chart")
}

fn fixed_moment() -> Moment {
    Moment::from_utc(JulianDate::<Utc>::from_jd(2_451_545.0).expect("J2000 UTC"))
        .expect("J2000 moment")
}

#[test]
fn property_gochara_houses_and_ashtakavarga_bindus() {
    let moment = fixed_moment();
    check_property(
        0x5EED_0044,
        64,
        (
            range_f64(0.0, 360.0),
            prop::collection::vec(range_f64(0.0, 360.0), 9),
            prop::collection::vec(range_f64(0.0, 360.0), 9),
        ),
        |(natal_lagna, natal_lons, transit_lons)| {
            let natal_array: [f64; 9] = natal_lons.try_into().expect("9 longitudes");
            let transit_array: [f64; 9] = transit_lons.try_into().expect("9 longitudes");
            let natal = synthetic_vedic_chart(&moment, natal_lagna, &natal_array);
            let transit = synthetic_vedic_chart(
                &moment,
                (natal_lagna + 37.0).rem_euclid(360.0),
                &transit_array,
            );
            let options = GocharaOptions::new();
            let result = gochara(&transit, &natal, &options).expect("gochara");
            assert_eq!(result.transits().len(), 9);
            let moon_sign = natal.graha_sign(Graha::Moon).expect("natal moon");
            assert_eq!(result.natal_moon_sign(), moon_sign);
            assert_eq!(result.natal_lagna_sign(), natal.lagna_sign());
            for (index, entry) in result.transits().iter().enumerate() {
                assert_eq!(entry.graha(), GRAHA_ORDER[index]);
                let house = entry.house_from_moon();
                assert!((1..=12).contains(&house.get()));
                let transit_sign = entry.transit_sign();
                assert_eq!(
                    Some(transit_sign),
                    transit.graha_sign(entry.graha()),
                    "transit sign for {:?}",
                    entry.graha()
                );
                let expected_house =
                    (sign_index(transit_sign) + 12 - sign_index(moon_sign)) % 12 + 1;
                assert_eq!(usize::from(house.get()), expected_house);
                assert_eq!(entry.house_from_lagna(), None);
                assert_eq!(entry.is_vedha(), !entry.vedha().is_empty());
                assert_eq!(entry.is_viparita(), entry.viparita_vedha().is_some());
                assert_eq!(entry.bindus(), None);
                assert_eq!(entry.sav_bindus(), None);
                assert_eq!(entry.favourable(), entry.is_favourable());
                assert_eq!(
                    entry.in_favourable_house(),
                    entry.is_favourable() || entry.is_vedha()
                );
                // `get` находит тот же элемент.
                assert_eq!(result.get(entry.graha()), Some(entry));
            }

            // Опора на обе точки: появляются дома от Лагны.
            let both = GocharaOptions::new().with_reference(GocharaReference::Both);
            let result_both = gochara(&transit, &natal, &both).expect("gochara both");
            for entry in result_both.transits() {
                let house_lagna = entry.house_from_lagna().expect("lagna house");
                assert!((1..=12).contains(&house_lagna.get()));
                let expected_lagna =
                    (sign_index(entry.transit_sign()) + 12 - sign_index(natal.lagna_sign())) % 12
                        + 1;
                assert_eq!(usize::from(house_lagna.get()), expected_lagna);
            }

            // Схема без узлов даёт только 7 планет.
            let no_nodes = GocharaOptions::new().with_node_scheme(NodeGocharaScheme::None);
            let result_no_nodes = gochara(&transit, &natal, &no_nodes).expect("gochara no nodes");
            assert_eq!(result_no_nodes.transits().len(), 7);

            // Аштакаварга подставляет BAV для 7 планет и SAV для всех.
            let av = ashtakavarga(&natal).expect("natal ashtakavarga");
            let with_av = gochara_with_ashtakavarga(&transit, &natal, &options, &av)
                .expect("gochara with ashtakavarga");
            for entry in with_av.transits() {
                assert_eq!(
                    entry.sav_bindus(),
                    Some(av.sav_bindus(entry.transit_sign()))
                );
                match AshtakavargaPlanet::from_graha(entry.graha()) {
                    Some(planet) => assert_eq!(
                        entry.bindus(),
                        Some(av.bindus(planet, entry.transit_sign()))
                    ),
                    None => assert_eq!(entry.bindus(), None),
                }
            }
        },
    );
}

const GRAHA_ORDER: [Graha; 9] = GRAHAS;

// ---------------------------------------------------------------------------
// 6. Даши
// ---------------------------------------------------------------------------

fn assert_dasha_tree_invariants(tree: &DashaTree, expected_levels: u8, expected_roots: usize) {
    let checks = tree.checks();
    assert!(checks.valid(), "dasha checks invalid: {checks:?}");
    assert_eq!(checks.root_count(), expected_roots);
    assert_eq!(tree.roots().len(), expected_roots);
    assert_eq!(tree.levels(), expected_levels);
    assert_eq!(checks.levels(), expected_levels);
    assert!(checks.continuous());
    assert!(checks.bounds_valid());
    assert!(checks.children_sum_ok());
    assert!(checks.root_span_ok());
    assert!(tree.anchor().to_jd().is_finite());
    assert!(tree.year_days().is_finite() && tree.year_days() > 0.0);

    let roots = tree.roots();
    assert!(!roots.is_empty());
    for pair in roots.windows(2) {
        assert!(
            (pair[0].end().to_jd() - pair[1].start().to_jd()).abs() <= 1.0e-6,
            "roots must be contiguous"
        );
        assert_close(
            pair[0].duration_days(),
            pair[0].end().to_jd() - pair[0].start().to_jd(),
            1.0e-6,
            "root duration",
        );
    }
    for period in tree.iter() {
        let start = period.start().to_jd();
        let end = period.end().to_jd();
        assert!(start.is_finite() && end.is_finite());
        assert!(
            start < end,
            "period must have start < end: {start} >= {end}"
        );
        assert!(period.duration_days().is_finite() && period.duration_days() > 0.0);
        assert!((1..=expected_levels).contains(&period.level()));
        assert!(period.fraction().is_finite() && period.fraction() > 0.0);
        let children = period.children();
        if !children.is_empty() {
            assert!(
                (children[0].start().to_jd() - start).abs() <= 1.0e-6,
                "first child must start at parent start"
            );
            let last = children.last().expect("non-empty children");
            assert!(
                (last.end().to_jd() - end).abs() <= 1.0e-6,
                "last child must end at parent end"
            );
            for pair in children.windows(2) {
                assert!(
                    (pair[0].end().to_jd() - pair[1].start().to_jd()).abs() <= 1.0e-6,
                    "children must be contiguous"
                );
            }
            for child in children {
                assert_eq!(child.level(), period.level() + 1);
                assert!(child.start() >= period.start());
                assert!(child.end() <= period.end());
            }
        }
    }

    let anchor = tree.anchor();
    let active = tree.active_periods_at(anchor);
    assert!(
        !active.is_empty() && active.len() <= usize::from(expected_levels),
        "active at birth must be a non-empty chain up to levels, got {}",
        active.len()
    );
    for pair in active.windows(2) {
        assert!(
            pair[0].children().contains(pair[1]),
            "active chain must follow parent-child links"
        );
        assert!(pair[1].start() >= pair[0].start() && pair[1].end() <= pair[0].end());
    }
    let first_start = roots[0].start();
    let last_end = roots[expected_roots - 1].end();
    let before = JulianDate::<Utc>::from_jd(first_start.to_jd() - 1.0).expect("before");
    assert!(
        tree.active_periods_at(before).is_empty(),
        "before coverage must have no active periods"
    );
    let after = JulianDate::<Utc>::from_jd(last_end.to_jd() + 1.0).expect("after");
    assert!(
        tree.active_periods_at(after).is_empty(),
        "after coverage must have no active periods"
    );
    assert!(
        tree.active_periods_at(last_end).is_empty(),
        "half-open interval [start, end) excludes last end"
    );
    if expected_roots > 1 {
        let boundary = roots[0].end();
        let active_at_boundary = tree.active_periods_at(boundary);
        assert_eq!(
            active_at_boundary.first().map(|period| period.lord()),
            Some(roots[1].lord()),
            "boundary belongs to the next root"
        );
    }
    // Проверка середин корней: активна ветвь глубины levels (или 1).
    let mid = JulianDate::<Utc>::from_jd((roots[0].start().to_jd() + roots[0].end().to_jd()) * 0.5)
        .expect("mid root");
    let active_mid = tree.active_periods_at(mid);
    assert_eq!(
        active_mid.len(),
        usize::from(expected_levels),
        "mid-root active chain depth"
    );
}

#[test]
fn property_vimshottari_and_yogini_dasha_invariants() {
    let moment = fixed_moment();
    check_property(
        0x5EED_0050,
        64,
        (
            range_f64(0.0, 360.0),
            range_f64(0.0, 360.0),
            (1u8..=3),
            (1u8..=3),
        ),
        |(moon_deg, lagna_deg, vim_levels, yogini_levels)| {
            let mut longitudes = [0.0; 9];
            longitudes[0] = (lagna_deg + 10.0).rem_euclid(360.0);
            longitudes[1] = moon_deg;
            for (index, value) in longitudes.iter_mut().enumerate().skip(2) {
                *value = (lagna_deg + index as f64 * 41.0).rem_euclid(360.0);
            }
            let chart = synthetic_vedic_chart(&moment, lagna_deg, &longitudes);
            assert_eq!(
                chart.moon().expect("moon present").longitude(),
                EclipticLongitude::from_degrees(moon_deg).expect("moon longitude")
            );

            let vim_options = VimshottariOptions::new().with_levels(vim_levels);
            let vim = vimshottari_dasha(&chart, &vim_options).expect("vimshottari");
            assert_eq!(vim.system(), DashaSystem::Vimshottari);
            assert_eq!(vim.levels(), vim_levels);
            assert_close(vim.year_days(), 365.25, 1.0e-9, "julian year days");
            assert_close(
                vim.checks().root_total_days(),
                120.0 * 365.25,
                1.0e-4,
                "vimshottari root total",
            );
            assert_close(
                vim.checks().nominal_root_days(),
                120.0 * 365.25,
                1.0e-4,
                "vimshottari nominal root total",
            );
            assert_dasha_tree_invariants(&vim, vim_levels, 9);

            let yogini_options = YoginiOptions::new().with_levels(yogini_levels);
            let yogini = yogini_dasha(&chart, &yogini_options).expect("yogini");
            assert_eq!(yogini.system(), DashaSystem::Yogini);
            assert_eq!(yogini.levels(), yogini_levels);
            assert_close(
                yogini.checks().root_total_days(),
                36.0 * 365.25,
                1.0e-4,
                "yogini root total",
            );
            assert_close(
                yogini.checks().nominal_root_days(),
                36.0 * 365.25,
                1.0e-4,
                "yogini nominal root total",
            );
            assert_dasha_tree_invariants(&yogini, yogini_levels, 8);
        },
    );

    // Некорректные уровни/циклы — типизированные ошибки, не паника.
    let mut longitudes = [0.0; 9];
    for (index, value) in longitudes.iter_mut().enumerate() {
        *value = index as f64 * 30.0;
    }
    let chart = synthetic_vedic_chart(&moment, 0.0, &longitudes);
    assert!(vimshottari_dasha(&chart, &VimshottariOptions::new().with_levels(0)).is_err());
    assert!(vimshottari_dasha(&chart, &VimshottariOptions::new().with_levels(7)).is_err());
    assert!(yogini_dasha(&chart, &YoginiOptions::new().with_levels(4)).is_err());
}

#[test]
fn property_chara_dasha_tree_invariants() {
    let moment = fixed_moment();
    check_property(
        0x5EED_0051,
        48,
        (
            range_f64(0.0, 360.0),
            prop::collection::vec(range_f64(0.0, 360.0), 9),
        ),
        |(lagna_deg, longitudes)| {
            let array: [f64; 9] = longitudes.try_into().expect("9 longitudes");
            let chart = synthetic_vedic_chart(&moment, lagna_deg, &array);
            let options = CharaDashaOptions::new().with_levels(2);
            let tree = chara_dasha(&chart, &options).expect("chara dasha");
            assert_eq!(tree.system(), DashaSystem::Chara);
            assert_eq!(tree.levels(), 2);
            assert_eq!(tree.roots()[0].sign(), Some(chart.lagna_sign()));
            let root_total = tree.checks().root_total_days();
            assert!(
                (12.0 * 365.25 - 1.0e-4..=144.0 * 365.25 + 1.0e-4).contains(&root_total),
                "chara root total {root_total}"
            );
            assert_dasha_tree_invariants(&tree, 2, 12);
        },
    );
}

// ---------------------------------------------------------------------------
// 7. Карта, прогрессии, дирекции, транзиты, возвраты
// ---------------------------------------------------------------------------

const J2000_JD: f64 = 2_451_545.0;
const VALID_START_JD: f64 = 0.0;
const VALID_END_JD: f64 = 3_000_000.0;

const SYNTHETIC_BODIES: [Body; 9] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
];

struct SyntheticEphemeris {
    info: EphemerisInfo,
    bodies: Vec<BodyInfo>,
}

impl SyntheticEphemeris {
    fn new() -> Self {
        let validity = ValidityWindow::new(
            JulianDate::<Tdb>::from_jd(VALID_START_JD).expect("valid start"),
            JulianDate::<Tdb>::from_jd(VALID_END_JD).expect("valid end"),
        )
        .expect("valid window");
        let bodies = SYNTHETIC_BODIES
            .iter()
            .map(|&body| {
                BodyInfo::new(body, "SYNTHETIC", validity, Accuracy::unspecified())
                    .expect("valid body info")
            })
            .collect();
        let info = EphemerisInfo::new(
            "synthetic",
            "circular-orbits",
            None,
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("valid ephemeris info");
        Self { info, bodies }
    }

    fn state_for(&self, body: Body, time: JulianDate<Tdb>) -> BarycentricState {
        let jd = time.to_jd();
        let (position, velocity) = match body {
            Body::Sun => ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
            Body::Moon => {
                let earth = synthetic_orbit(1.0, 365.256, jd);
                let moon = synthetic_orbit(0.00257, 27.321_66, jd);
                (
                    [
                        earth.0[0] + moon.0[0],
                        earth.0[1] + moon.0[1],
                        earth.0[2] + moon.0[2],
                    ],
                    [
                        earth.1[0] + moon.1[0],
                        earth.1[1] + moon.1[1],
                        earth.1[2] + moon.1[2],
                    ],
                )
            }
            Body::Mercury => synthetic_orbit(0.387, 87.969, jd),
            Body::Venus => synthetic_orbit(0.723, 224.701, jd),
            Body::Mars => synthetic_orbit(1.524, 686.98, jd),
            Body::Jupiter => synthetic_orbit(5.203, 4_332.59, jd),
            Body::Saturn => synthetic_orbit(9.537, 10_759.22, jd),
            Body::Uranus => synthetic_orbit(19.191, 30_688.5, jd),
            Body::Neptune => synthetic_orbit(30.069, 60_182.0, jd),
            _ => unreachable!("unsupported body must not reach state construction"),
        };
        BarycentricState::new(position, velocity).expect("finite synthetic state")
    }

    fn synthetic_error(&self, body: Body) -> EphemerisError {
        EphemerisError::InvalidOutput {
            body,
            engine: self.info.engine().to_owned(),
        }
    }
}

fn synthetic_orbit(radius: f64, period_days: f64, jd: f64) -> ([f64; 3], [f64; 3]) {
    let angular_speed = std::f64::consts::TAU / period_days;
    let angle = angular_speed * (jd - J2000_JD);
    let (sin, cos) = angle.sin_cos();
    (
        [radius * cos, radius * sin, 0.0],
        [
            -radius * angular_speed * sin,
            radius * angular_speed * cos,
            0.0,
        ],
    )
}

impl Ephemeris for SyntheticEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.bodies.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let state = synthetic_orbit(1.0, 365.256, time.to_jd());
        BarycentricState::new(state.0, state.1).map_err(|_| self.synthetic_error(Body::Sun))
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let Some(info) = self.body_info(body) else {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        };
        let validity = info.validity();
        if !validity.contains(time) {
            return Err(EphemerisError::OutOfValidity {
                body,
                requested_tdb: time,
                valid_start_tdb: validity.start_tdb(),
                valid_end_tdb: validity.end_tdb(),
            });
        }
        Ok(self.state_for(body, time))
    }

    fn states_into(
        &self,
        body: Body,
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        if out.len() != times.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: times.len(),
                found: out.len(),
            });
        }
        if self.body_info(body).is_none() {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        }
        for (slot, &time) in out.iter_mut().zip(times) {
            *slot = self.state(body, time)?;
        }
        Ok(())
    }

    fn states_for_bodies_into(
        &self,
        bodies: &[Body],
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        let expected =
            times
                .len()
                .checked_mul(bodies.len())
                .ok_or(EphemerisError::LengthMismatch {
                    expected: usize::MAX,
                    found: out.len(),
                })?;
        if out.len() != expected {
            return Err(EphemerisError::LengthMismatch {
                expected,
                found: out.len(),
            });
        }
        for &body in bodies {
            if self.body_info(body).is_none() {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: self.info.engine().to_owned(),
                });
            }
        }
        for (time_index, &time) in times.iter().enumerate() {
            for (body_index, &body) in bodies.iter().enumerate() {
                out[time_index * bodies.len() + body_index] = self.state(body, time)?;
            }
        }
        Ok(())
    }
}

fn make_observer(latitude: f64, longitude: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude).expect("latitude"),
        GeographicLongitude::from_degrees(longitude).expect("longitude"),
        0.0,
    )
    .expect("observer")
}

fn make_birth(jd: f64, latitude: f64, longitude: f64) -> BirthData {
    BirthData::builder()
        .utc(JulianDate::<Utc>::from_jd(jd).expect("valid UTC JD"))
        .observer(make_observer(latitude, longitude))
        .build()
        .expect("birth data")
}

fn make_chart(
    ephemeris: &SyntheticEphemeris,
    jd: f64,
    latitude: f64,
    longitude: f64,
    options: &ChartOptions,
) -> NatalChart {
    let birth = make_birth(jd, latitude, longitude);
    NatalChart::compute(ephemeris, &birth, options).expect("natal chart")
}

#[test]
fn property_natal_chart_invariants_and_batch_matches_single() {
    let ephemeris = SyntheticEphemeris::new();
    check_property(
        0x5EED_0060,
        24,
        (
            range_f64(2_420_000.5, 2_470_000.5),
            range_f64(-55.0, 55.0),
            range_f64(-180.0, 180.0),
            any::<bool>(),
            prop::collection::vec(
                (
                    range_f64(2_420_000.5, 2_470_000.5),
                    range_f64(-55.0, 55.0),
                    range_f64(-180.0, 180.0),
                ),
                2..=4,
            ),
        ),
        |(jd, latitude, longitude, sidereal, extra_births)| {
            let options = ChartOptions::new()
                .zodiac(if sidereal {
                    Zodiac::Sidereal(Ayanamsha::Lahiri)
                } else {
                    Zodiac::Tropical
                })
                .house_system(HouseSystem::Placidus);
            let chart = make_chart(&ephemeris, jd, latitude, longitude, &options);

            // Дома и аспекты валидны.
            assert_valid_houses(chart.houses());
            for position in chart.positions().iter() {
                let longitude = position.longitude().degrees();
                assert!(longitude.is_finite() && (0.0..360.0).contains(&longitude));
                assert!((1..=12).contains(&position.house().get()));
            }
            for aspect in chart.aspects() {
                assert!(aspect.first() < aspect.second());
                assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
                assert!(aspect.orb_degrees() >= 0.0);
                assert_close(
                    aspect.orb_degrees(),
                    (aspect.separation_degrees() - aspect.exact_degrees()).abs(),
                    1.0e-12,
                    "natal aspect orb",
                );
            }
            assert!(chart.ascendant().degrees() >= 0.0);
            assert!(chart.ascendant().degrees() < 360.0);
            assert_close(
                angular_difference_deg(chart.midheaven().degrees(), chart.midheaven().degrees()),
                0.0,
                1.0e-12,
                "sanity",
            );
            if sidereal {
                assert!(matches!(
                    chart.zodiac(),
                    Zodiac::Sidereal(Ayanamsha::Lahiri)
                ));
                assert!(chart.ayanamsha().is_some());
            } else {
                assert_eq!(chart.zodiac(), Zodiac::Tropical);
                assert!(chart.ayanamsha().is_none());
            }

            // batch == single и детерминизм.
            let mut births = vec![make_birth(jd, latitude, longitude)];
            births.extend(
                extra_births
                    .iter()
                    .map(|&(birth_jd, lat, lon)| make_birth(birth_jd, lat, lon)),
            );
            let batch = NatalChart::batch(&ephemeris, &births, &options).expect("batch");
            assert_eq!(batch.len(), births.len());
            for (index, (computed, birth)) in batch.iter().zip(&births).enumerate() {
                let single =
                    NatalChart::compute(&ephemeris, birth, &options).expect("single chart");
                assert_eq!(computed, &single, "batch/single mismatch at {index}");
            }
            assert_eq!(
                NatalChart::batch(&ephemeris, &births, &options).expect("batch again"),
                batch
            );
            assert!(
                NatalChart::batch(&ephemeris, &[], &options)
                    .expect("empty batch")
                    .is_empty()
            );
        },
    );
}

#[test]
fn property_secondary_progressions_one_day_per_year() {
    let ephemeris = SyntheticEphemeris::new();
    let natal = make_chart(&ephemeris, J2000_JD, 51.5, 0.0, &ChartOptions::default());
    let birth_jd = natal.moment().utc().to_jd();

    check_property(
        0x5EED_0061,
        48,
        (range_f64(0.0, 80.0), any::<bool>()),
        |(age_years, julian)| {
            let year_length = if julian {
                ProgressionYearLength::Julian
            } else {
                ProgressionYearLength::Tropical
            };
            let options = ProgressionOptions::new().year_length(year_length);
            let target = JulianDate::<Utc>::from_jd(birth_jd + age_years * year_length.days())
                .expect("target JD");
            let progressed =
                secondary_progressions(&natal, &ephemeris, target, &options).expect("progressions");
            assert_close(progressed.age_years(), age_years, 1.0e-9, "age years");
            assert_close(
                progressed.moment().utc().to_jd(),
                birth_jd + age_years,
                1.0e-9,
                "1 target day = 1 progressed day",
            );
            assert_close(
                progressed.moment().utc().to_jd(),
                birth_jd + (target.to_jd() - birth_jd) / year_length.days(),
                1.0e-9,
                "linear progression formula",
            );
            for position in progressed.positions() {
                let longitude = position.longitude().degrees();
                assert!(
                    longitude.is_finite() && (0.0..360.0).contains(&longitude),
                    "progressed longitude {longitude}"
                );
            }
            let again = secondary_progressions(&natal, &ephemeris, target, &options)
                .expect("progressions deterministic");
            assert_eq!(progressed, again);
        },
    );
}

#[test]
fn property_solar_arc_directions_and_transits() {
    let ephemeris = SyntheticEphemeris::new();
    let natal = make_chart(&ephemeris, J2000_JD, 51.5, 0.0, &ChartOptions::default());
    let sidereal_natal = make_chart(
        &ephemeris,
        J2000_JD - 5000.0,
        -33.8688,
        151.2093,
        &ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri)),
    );

    check_property(
        0x5EED_0062,
        32,
        (range_f64(0.0, 80.0), any::<bool>()),
        |(age_years, sidereal)| {
            let (natal, target_jd) = if sidereal {
                let birth_jd = sidereal_natal.moment().utc().to_jd();
                (
                    &sidereal_natal,
                    birth_jd + age_years * ProgressionYearLength::Tropical.days(),
                )
            } else {
                let birth_jd = natal.moment().utc().to_jd();
                (
                    &natal,
                    birth_jd + age_years * ProgressionYearLength::Julian.days(),
                )
            };
            let year_length = if sidereal {
                ProgressionYearLength::Tropical
            } else {
                ProgressionYearLength::Julian
            };
            let target = JulianDate::<Utc>::from_jd(target_jd).expect("target JD");
            let arc_options = SolarArcOptions::new().year_length(year_length);
            let directed = solar_arc_directions(natal, &ephemeris, target, &arc_options)
                .expect("solar arc directions");
            let arc = directed.arc_degrees();
            assert!(
                arc.is_finite() && (0.0..360.0).contains(&arc),
                "arc {arc} out of range"
            );
            assert_eq!(directed.positions().len(), natal.positions().len());
            for (directed_position, natal_position) in
                directed.positions().iter().zip(natal.positions().iter())
            {
                assert_eq!(directed_position.point(), natal_position.point());
                assert_eq!(directed_position.origin(), PositionOrigin::Derived);
                let expected =
                    angular_difference_deg(natal_position.longitude().degrees() + arc, 0.0)
                        .rem_euclid(360.0);
                assert_close(
                    angular_difference_deg(directed_position.longitude().degrees(), expected),
                    0.0,
                    1.0e-9,
                    "directed longitude",
                );
                assert!(directed_position.longitude().degrees() < 360.0);
            }
            for aspect in directed.aspects() {
                assert!(aspect.first() < aspect.second());
                assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
                assert!(aspect.orb_degrees() >= 0.0);
                assert_close(
                    aspect.orb_degrees(),
                    (aspect.separation_degrees() - aspect.exact_degrees()).abs(),
                    1.0e-12,
                    "directed aspect orb",
                );
            }
            let again = solar_arc_directions(natal, &ephemeris, target, &arc_options)
                .expect("deterministic arc");
            assert_eq!(directed, again);
        },
    );

    check_property(
        0x5EED_0063,
        32,
        range_f64(2_410_000.5, 2_500_000.5),
        |transit_jd| {
            let transit_moment =
                Moment::from_utc(JulianDate::<Utc>::from_jd(transit_jd).expect("transit JD"))
                    .expect("transit moment");
            let options = TransitOptions::new();
            let transit = transit_chart(&ephemeris, &natal, &transit_moment, None, &options)
                .expect("transit chart");
            assert_eq!(transit.moment(), &transit_moment);
            assert_eq!(transit.zodiac(), natal.zodiac());
            assert_eq!(transit.positions().len(), 9);
            let mut transit_longitudes = Vec::new();
            for position in transit.positions() {
                let longitude = position.longitude().degrees();
                assert!(longitude.is_finite() && (0.0..360.0).contains(&longitude));
                transit_longitudes.push((position.point(), longitude));
            }
            for aspect in transit.aspects() {
                let transit_lon = transit_longitudes
                    .iter()
                    .find(|(point, _)| *point == aspect.transit_point())
                    .map(|(_, longitude)| *longitude)
                    .expect("transit point present");
                let natal_lon = natal
                    .position(aspect.natal_point())
                    .expect("natal point present")
                    .longitude()
                    .degrees();
                let raw_diff = (transit_lon - natal_lon).rem_euclid(360.0);
                let expected_separation = raw_diff.min(360.0 - raw_diff).clamp(0.0, 180.0);
                assert_close(
                    aspect.separation_degrees(),
                    expected_separation,
                    1.0e-9,
                    "transit separation symmetry",
                );
                assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
                assert_close(
                    aspect.orb_degrees(),
                    (aspect.separation_degrees() - aspect.exact_degrees()).abs(),
                    1.0e-9,
                    "transit orb",
                );
                assert!(aspect.orb_degrees() >= 0.0);
                let options = options.get_aspects();
                let max_orb = options
                    .orb_degrees(aspect.kind())
                    .expect("aspect kind enabled in result");
                assert!(
                    aspect.orb_degrees() <= max_orb + 1.0e-12,
                    "orb {} exceeds configured {}",
                    aspect.orb_degrees(),
                    max_orb
                );
                assert!(matches!(
                    aspect.applying(),
                    ApplyingState::Applying | ApplyingState::Separating | ApplyingState::Unknown
                ));
            }
            let again = transit_chart(&ephemeris, &natal, &transit_moment, None, &options)
                .expect("deterministic transit");
            assert_eq!(transit, again);
        },
    );
}

#[test]
fn property_solar_and_lunar_returns_match_target_longitude() {
    let ephemeris = SyntheticEphemeris::new();
    let natal = make_chart(&ephemeris, J2000_JD, 51.5, 0.0, &ChartOptions::default());
    let birth_jd = natal.moment().utc().to_jd();
    let birth_moment = natal.moment().clone();

    check_property(0x5EED_0064, 12, range_f64(1.0, 8_000.0), |offset_days| {
        let target = JulianDate::<Utc>::from_jd(birth_jd + offset_days).expect("target JD");
        let options = ReturnOptions::new();
        let solar = solar_return_after(&natal, &ephemeris, target, &options).expect("solar return");
        assert_eq!(solar.kind(), ReturnKind::Solar);
        assert!(solar.moment().utc() >= target);
        assert_eq!(solar.chart().moment(), solar.moment());
        assert_eq!(solar.chart().zodiac(), natal.zodiac());
        assert!(solar.deviation_arcsec().is_finite());
        assert!(
            solar.deviation_arcsec().abs() <= 1.0,
            "solar return deviation {} arcsec",
            solar.deviation_arcsec()
        );
        let natal_sun = apparent_position(&ephemeris, &birth_moment, None, Body::Sun)
            .expect("natal sun")
            .longitude();
        let return_sun = apparent_position(&ephemeris, solar.moment(), None, Body::Sun)
            .expect("return sun")
            .longitude();
        assert!(
            angular_difference_deg(return_sun.degrees(), natal_sun.degrees()).abs()
                <= 1.0 / 3600.0 + 1.0e-9,
            "solar return longitude mismatch"
        );

        let lunar = lunar_return(&natal, &ephemeris, target, &options).expect("lunar return");
        assert_eq!(lunar.kind(), ReturnKind::Lunar);
        assert!(lunar.moment().utc() >= target);
        assert_eq!(lunar.chart().moment(), lunar.moment());
        assert!(lunar.deviation_arcsec().is_finite());
        assert!(
            lunar.deviation_arcsec().abs() <= 1.0,
            "lunar return deviation {} arcsec",
            lunar.deviation_arcsec()
        );
        let natal_moon = apparent_position(&ephemeris, &birth_moment, None, Body::Moon)
            .expect("natal moon")
            .longitude();
        let return_moon = apparent_position(&ephemeris, lunar.moment(), None, Body::Moon)
            .expect("return moon")
            .longitude();
        assert!(
            angular_difference_deg(return_moon.degrees(), natal_moon.degrees()).abs()
                <= 1.0 / 3600.0 + 1.0e-9,
            "lunar return longitude mismatch"
        );
    });
}

// ---------------------------------------------------------------------------
// 8. Минорные аспекты, семь жребиев, гелиоцентрика, Селена, Сабиан,
//    профекции, первичные дирекции, шодхана/пинда и движок силы
// ---------------------------------------------------------------------------

fn expected_exact_degrees(kind: AspectKind) -> f64 {
    match kind {
        AspectKind::Conjunction => 0.0,
        AspectKind::Sextile => 60.0,
        AspectKind::Square => 90.0,
        AspectKind::Trine => 120.0,
        AspectKind::Opposition => 180.0,
        AspectKind::Semisextile => 30.0,
        AspectKind::Semisquare => 45.0,
        AspectKind::Quintile => 72.0,
        AspectKind::Sesquiquadrate => 135.0,
        AspectKind::Biquintile => 144.0,
        AspectKind::Quincunx => 150.0,
        _ => panic!("unknown aspect kind in test"),
    }
}

#[test]
fn property_aspect_profiles_minor_all_and_eleven_kinds() {
    assert_eq!(AspectOptions::default(), AspectOptions::major());
    let major = AspectOptions::major();
    let minor = AspectOptions::minor();
    let all = AspectOptions::all();
    let none = AspectOptions::none();

    for options in [&major, &minor, &all, &none] {
        assert!(!options.includes_angles());
        assert!(!options.includes_nodes());
        assert!(!options.includes_lots());
    }

    let constants = [
        DEFAULT_ORB_CONJUNCTION_DEG,
        DEFAULT_ORB_SEXTILE_DEG,
        DEFAULT_ORB_SQUARE_DEG,
        DEFAULT_ORB_TRINE_DEG,
        DEFAULT_ORB_OPPOSITION_DEG,
        DEFAULT_ORB_SEMISEXTILE_DEG,
        DEFAULT_ORB_SEMISQUARE_DEG,
        DEFAULT_ORB_QUINTILE_DEG,
        DEFAULT_ORB_SESQUIQUADRATE_DEG,
        DEFAULT_ORB_BIQUINTILE_DEG,
        DEFAULT_ORB_QUINCUNX_DEG,
    ];
    for (index, (kind, expected_orb)) in DEFAULT_ASPECT_ORBS.iter().copied().enumerate() {
        assert_eq!(
            expected_orb, constants[index],
            "default orb constant {index}"
        );
        assert_eq!(kind.exact_degrees(), expected_exact_degrees(kind));
        let is_major = index < 5;
        assert_eq!(major.orb_degrees(kind), is_major.then_some(expected_orb));
        assert_eq!(minor.orb_degrees(kind), (!is_major).then_some(expected_orb));
        assert_eq!(all.orb_degrees(kind), Some(expected_orb));
        assert_eq!(none.orb_degrees(kind), None);
    }
    assert_eq!(ALL_ASPECT_KINDS.len(), 11);
    assert_eq!(MINOR_ASPECT_KINDS.len(), 6);
    for kind in MINOR_ASPECT_KINDS {
        assert_eq!(major.orb_degrees(kind), None);
        assert!(minor.orb_degrees(kind).is_some());
    }
    for kind in ASPECT_KINDS {
        assert!(major.orb_degrees(kind).is_some());
        assert_eq!(minor.orb_degrees(kind), None);
    }

    // Валидация орбиса и замена существующего аспекта.
    for kind in ALL_ASPECT_KINDS {
        assert!(AspectOptions::none().with_aspect(kind, 0.0).is_ok());
        assert!(AspectOptions::none().with_aspect(kind, 180.0).is_ok());
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.001, 180.001] {
            assert!(AspectOptions::none().with_aspect(kind, bad).is_err());
        }
    }
    let replaced = AspectOptions::all()
        .with_aspect(AspectKind::Quincunx, 9.5)
        .expect("valid replacement orb");
    assert_eq!(replaced.orb_degrees(AspectKind::Quincunx), Some(9.5));
    assert_eq!(
        replaced.orb_degrees(AspectKind::Semisextile),
        Some(DEFAULT_ORB_SEMISEXTILE_DEG)
    );

    check_property(
        0x5EED_0012,
        384,
        (
            (0usize..ALL_ASPECT_KINDS.len()),
            distinct_point_pair(),
            separation_strategy(),
        ),
        |(kind_index, (first, second), separation)| {
            let kind = ALL_ASPECT_KINDS[kind_index];
            let aspect = Aspect::new(first, second, kind, separation).expect("valid aspect");
            assert_eq!(aspect.kind(), kind);
            assert_eq!(aspect.exact_degrees(), expected_exact_degrees(kind));
            assert!(aspect.first() < aspect.second());
            assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
            assert_close(
                aspect.orb_degrees(),
                (aspect.separation_degrees() - aspect.exact_degrees()).abs(),
                1.0e-12,
                "minor/all aspect orb",
            );
            let reversed = Aspect::new(second, first, kind, separation).expect("symmetric");
            assert_eq!(aspect, reversed);

            let orb = separation.abs().min(180.0);
            let options = AspectOptions::none()
                .with_aspect(kind, orb)
                .expect("valid orb");
            let stored = options.orb_degrees(kind).expect("enabled kind");
            assert_eq!(stored, if orb == 0.0 { 0.0 } else { orb });
            assert!(!stored.is_sign_negative());
            for other in ALL_ASPECT_KINDS {
                if other != kind {
                    assert_eq!(options.orb_degrees(other), None);
                }
            }
        },
    );
}

fn chart_body_longitude(chart: &NatalChart, body: Body) -> f64 {
    chart
        .position(ChartPoint::Body(body))
        .unwrap_or_else(|| panic!("missing body {body:?}"))
        .longitude()
        .degrees()
}

#[test]
fn property_hermetic_lots_formulas_and_fortune_spirit_sum() {
    let ephemeris = SyntheticEphemeris::new();
    check_property(
        0x5EED_0013,
        12,
        prop_oneof![
            range_f64(J2000_JD - 200.0, J2000_JD + 200.0),
            Just(J2000_JD),
            Just(J2000_JD + 182.625),
        ],
        |jd| {
            let chart = make_chart(&ephemeris, jd, 51.5, 0.0, &ChartOptions::default());
            let asc = chart.ascendant().degrees();
            for lot in ALL_LOTS {
                assert!(
                    chart.position(ChartPoint::Lot(lot)).is_some(),
                    "lot {lot:?} must be present in Positions"
                );
            }
            let sun = chart_body_longitude(&chart, Body::Sun);
            let moon = chart_body_longitude(&chart, Body::Moon);
            let mercury = chart_body_longitude(&chart, Body::Mercury);
            let venus = chart_body_longitude(&chart, Body::Venus);
            let mars = chart_body_longitude(&chart, Body::Mars);
            let jupiter = chart_body_longitude(&chart, Body::Jupiter);
            let saturn = chart_body_longitude(&chart, Body::Saturn);

            let is_day = horizontal_position(
                &ephemeris,
                chart.moment(),
                chart.birth().observer(),
                Body::Sun,
            )
            .expect("sun horizontal")
            .altitude_deg()
                > 0.0;
            let fortune = if is_day {
                asc + moon - sun
            } else {
                asc + sun - moon
            };
            let spirit = if is_day {
                asc + sun - moon
            } else {
                asc + moon - sun
            };
            let (eros, victory, necessity, courage, nemesis) = if is_day {
                (
                    asc + venus - spirit,
                    asc + jupiter - spirit,
                    asc + fortune - mercury,
                    asc + fortune - mars,
                    asc + fortune - saturn,
                )
            } else {
                (
                    asc + spirit - venus,
                    asc + spirit - jupiter,
                    asc + mercury - fortune,
                    asc + mars - fortune,
                    asc + saturn - fortune,
                )
            };
            let expected = [
                (LotKind::Fortune, fortune),
                (LotKind::Spirit, spirit),
                (LotKind::Eros, eros),
                (LotKind::Victory, victory),
                (LotKind::Necessity, necessity),
                (LotKind::Courage, courage),
                (LotKind::Nemesis, nemesis),
            ];
            for (lot, degrees) in expected {
                let actual = chart.lot(lot);
                let value = actual.degrees();
                assert!(
                    value.is_finite() && (0.0..360.0).contains(&value),
                    "lot {lot:?} out of range: {value}"
                );
                assert_eq!(
                    chart.position(ChartPoint::Lot(lot)).map(|p| p.longitude()),
                    Some(actual),
                    "lot {lot:?} must be present in Positions"
                );
                assert!(
                    angular_difference_deg(value, degrees).abs() < 1.0e-9,
                    "lot {lot:?}: actual {value}, expected {degrees}"
                );
            }
            // Fortune + Spirit = 2 * ASC по обеим формулам (день/ночь).
            let sum = (chart.lot(LotKind::Fortune).degrees()
                + chart.lot(LotKind::Spirit).degrees())
            .rem_euclid(360.0);
            let twice_asc = (2.0 * asc).rem_euclid(360.0);
            assert!(
                angular_difference_deg(sum, twice_asc).abs() < 1.0e-9,
                "Fortune + Spirit = {sum}, 2*ASC = {twice_asc}"
            );
        },
    );
}

#[test]
fn property_heliocentric_invariants_batch_and_frames() {
    let ephemeris = SyntheticEphemeris::new();
    let body_list = [
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ];

    // Sun отклоняется с типизированной ошибкой и в одиночном, и в пакетном вызове.
    let sun_error = heliocentric_position(
        &ephemeris,
        &fixed_moment(),
        Body::Sun,
        HeliocentricFrame::EclipticJ2000,
    )
    .expect_err("Sun has no heliocentric position");
    match sun_error {
        Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine }) => {
            assert_eq!(body, Body::Sun);
            assert_eq!(engine, ephemeris.info().engine());
        }
        other => panic!("unexpected Sun heliocentric error: {other:?}"),
    }
    let batch_sun_error = heliocentric_positions(
        &ephemeris,
        &[fixed_moment()],
        &[Body::Moon, Body::Sun],
        HeliocentricFrame::EclipticJ2000,
    )
    .expect_err("Sun in batch must fail");
    assert!(matches!(
        batch_sun_error,
        Error::Ephemeris(EphemerisError::UnsupportedBody {
            body: Body::Sun,
            ..
        })
    ));

    // Пустые батчи валидны.
    for frame in [
        HeliocentricFrame::EclipticJ2000,
        HeliocentricFrame::TrueEclipticOfDate,
    ] {
        assert!(
            heliocentric_positions(&ephemeris, &[], &body_list, frame)
                .expect("empty moments")
                .is_empty()
        );
        assert!(
            heliocentric_positions(&ephemeris, &[fixed_moment()], &[], frame)
                .expect("empty bodies")
                .is_empty()
        );
    }

    // J2000: фреймы практически совпадают (frame bias/прецессия/нутация малы).
    let j2000 = fixed_moment();
    for body in body_list {
        let ecliptic =
            heliocentric_position(&ephemeris, &j2000, body, HeliocentricFrame::EclipticJ2000)
                .expect("J2000 heliocentric");
        let of_date = heliocentric_position(
            &ephemeris,
            &j2000,
            body,
            HeliocentricFrame::TrueEclipticOfDate,
        )
        .expect("of-date heliocentric");
        assert_eq!(ecliptic.frame(), HeliocentricFrame::EclipticJ2000);
        assert_eq!(of_date.frame(), HeliocentricFrame::TrueEclipticOfDate);
        assert_close(
            ecliptic.distance_au(),
            of_date.distance_au(),
            1.0e-12,
            "J2000 frame distance parity",
        );
        assert!(
            angular_difference_deg(
                ecliptic.longitude().degrees(),
                of_date.longitude().degrees()
            )
            .abs()
                < 0.01,
            "J2000 frame longitude separation for {body:?}"
        );
        assert!(
            (ecliptic.latitude().degrees() - of_date.latitude().degrees()).abs() < 0.05,
            "J2000 frame latitude separation for {body:?}"
        );
    }

    check_property(
        0x5EED_0014,
        48,
        (
            prop::collection::vec(range_f64(2_420_000.5, 2_470_000.5), 1..=4),
            prop::collection::vec(1usize..SYNTHETIC_BODIES.len(), 1..=3),
            any::<bool>(),
        ),
        |(jds, body_indices, of_date)| {
            let moments: Vec<Moment> = jds
                .iter()
                .map(|&jd| {
                    Moment::from_utc(JulianDate::<Utc>::from_jd(jd).expect("UTC JD"))
                        .expect("moment")
                })
                .collect();
            let bodies: Vec<Body> = body_indices
                .iter()
                .map(|&index| SYNTHETIC_BODIES[index])
                .collect();
            let frame = if of_date {
                HeliocentricFrame::TrueEclipticOfDate
            } else {
                HeliocentricFrame::EclipticJ2000
            };
            let batch = heliocentric_positions(&ephemeris, &moments, &bodies, frame)
                .expect("batch heliocentric positions");
            assert_eq!(batch.len(), moments.len() * bodies.len());
            for (moment_index, moment) in moments.iter().enumerate() {
                for (body_index, &body) in bodies.iter().enumerate() {
                    let single =
                        heliocentric_position(&ephemeris, moment, body, frame).expect("single");
                    let batched = batch[moment_index * bodies.len() + body_index];
                    assert_eq!(batched, single, "batch/single mismatch");
                    assert_eq!(batched.frame(), frame);
                    let distance = batched.distance_au();
                    assert!(
                        distance.is_finite() && distance > 0.0,
                        "distance {distance}"
                    );
                    let longitude = batched.longitude().degrees();
                    assert!(
                        longitude.is_finite() && (0.0..360.0).contains(&longitude),
                        "longitude {longitude}"
                    );
                    let latitude = batched.latitude().degrees();
                    assert!(
                        latitude.is_finite() && (-90.0..=90.0).contains(&latitude),
                        "latitude {latitude}"
                    );
                    let speed = batched.longitude_speed_deg_per_day();
                    assert!(speed.is_finite(), "speed {speed}");
                    let expected_motion = if speed < 0.0 {
                        Motion::Retrograde
                    } else {
                        Motion::Direct
                    };
                    assert_eq!(
                        batched.motion(),
                        expected_motion,
                        "motion must match speed {speed}"
                    );
                }
            }
        },
    );
}

#[test]
fn property_selena_convention_linearity_and_periodicity() {
    let default = SelenaConvention::default();
    assert_eq!(default.epoch_jd_tt(), 2_451_544.5);
    assert_eq!(default.longitude_at_epoch_deg(), 242.22);
    assert_eq!(default.period_days(), 7.0 * 365.25);
    assert_close(
        default.speed_deg_per_day(),
        360.0 / (7.0 * 365.25),
        1.0e-15,
        "default selena speed",
    );
    assert_eq!(
        SelenaConvention::mean_seven_year(2_451_544.5, 242.22).expect("mean seven year"),
        default
    );

    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(SelenaConvention::mean_seven_year(bad, 0.0).is_err());
        assert!(SelenaConvention::mean_seven_year(0.0, bad).is_err());
        assert!(SelenaConvention::uniform(0.0, 0.0, bad).is_err());
    }
    for bad_period in [0.0, -0.0, -1.0] {
        assert!(SelenaConvention::uniform(0.0, 0.0, bad_period).is_err());
    }
    assert!(default.longitude_at(f64::NAN).is_err());
    assert!(default.longitude_at(f64::INFINITY).is_err());

    check_property(
        0x5EED_0015,
        256,
        (
            range_f64(2_400_000.0, 2_500_000.0),
            range_f64(-720.0, 720.0),
            range_f64(10.0, 5_000.0),
        ),
        |(epoch, longitude_at_epoch, period)| {
            let convention = SelenaConvention::uniform(epoch, longitude_at_epoch, period)
                .expect("valid convention");
            assert_eq!(convention.epoch_jd_tt(), epoch);
            assert_eq!(convention.longitude_at_epoch_deg(), longitude_at_epoch);
            assert_eq!(convention.period_days(), period);
            let speed = convention.speed_deg_per_day();
            assert_close(speed, 360.0 / period, 1.0e-12, "selena speed = 360/period");

            let at_epoch = convention.longitude_at(epoch).expect("at epoch");
            let expected_epoch =
                EclipticLongitude::from_degrees(longitude_at_epoch).expect("expected epoch");
            assert_eq!(at_epoch, expected_epoch);
            let value = at_epoch.degrees();
            assert!(value.is_finite() && (0.0..360.0).contains(&value));

            let quarter = convention
                .longitude_at(epoch + period / 4.0)
                .expect("quarter period");
            let expected_quarter =
                EclipticLongitude::from_degrees(longitude_at_epoch + 90.0).expect("quarter lon");
            assert!(
                angular_difference_deg(quarter.degrees(), expected_quarter.degrees()).abs()
                    < 1.0e-6,
                "quarter period must advance 90 degrees"
            );

            let next_period = convention
                .longitude_at(epoch + period)
                .expect("next period");
            assert!(
                angular_difference_deg(next_period.degrees(), at_epoch.degrees()).abs() < 1.0e-6,
                "periodicity failed for epoch {epoch}, period {period}"
            );

            let future = epoch + 1_234.567;
            let future_lon = convention.longitude_at(future).expect("future");
            let future_next = convention
                .longitude_at(future + period)
                .expect("future periodic");
            assert!(
                angular_difference_deg(future_lon.degrees(), future_next.degrees()).abs() < 1.0e-6,
                "future periodicity failed"
            );
            let expected_future =
                EclipticLongitude::from_degrees(longitude_at_epoch + speed * (future - epoch))
                    .expect("expected future");
            assert!(
                angular_difference_deg(future_lon.degrees(), expected_future.degrees()).abs()
                    < 1.0e-6,
                "linear model mismatch at future epoch"
            );
        },
    );
}

struct TestSabianSource;

const SIGN_NAMES: [&str; 12] = [
    "Aries",
    "Taurus",
    "Gemini",
    "Cancer",
    "Leo",
    "Virgo",
    "Libra",
    "Scorpio",
    "Sagittarius",
    "Capricorn",
    "Aquarius",
    "Pisces",
];

impl SabianSymbolSource for TestSabianSource {
    fn symbol(&self, degree: &SabianDegree) -> Option<&str> {
        let sign_index = usize::from((degree.index() - 1) / 30);
        SIGN_NAMES.get(sign_index).copied()
    }
}

#[test]
fn property_sabian_degree_indexing_coverage_and_source() {
    // Все 360 целых градусов покрыты ровно один раз без пропусков.
    let mut seen = [false; 360];
    for whole in 0..360u16 {
        let longitude = EclipticLongitude::from_degrees(f64::from(whole) + 0.5).expect("lon");
        let degree = sabian_degree(longitude);
        assert_eq!(degree.index(), whole + 1);
        assert_eq!(degree.sign(), SIGN_LIST[usize::from(whole / 30)]);
        assert_eq!(degree.degree_in_sign(), (whole % 30) as u8);
        assert_eq!(degree.degree_number(), (whole % 30) as u8 + 1);
        assert!(degree.degree_in_sign() <= 29);
        assert!((1..=360).contains(&degree.index()));
        assert_eq!(degree.longitude(), longitude);
        let slot = usize::from(degree.index() - 1);
        assert!(!seen[slot], "duplicate Sabian index {}", degree.index());
        seen[slot] = true;
    }
    assert!(seen.iter().all(|&value| value));
    assert_eq!(
        sabian_degree(EclipticLongitude::from_degrees(359.999_999).expect("near 360")).index(),
        360
    );
    assert_eq!(
        sabian_degree(EclipticLongitude::from_degrees(360.0).expect("360")).index(),
        1
    );

    let source = TestSabianSource;
    check_property(0x5EED_0016, 512, longitude_strategy(), |longitude| {
        let degree = sabian_degree(longitude);
        let whole = (longitude.degrees().floor() as u16).min(359);
        assert_eq!(degree.index(), whole + 1);
        assert!((1..=360).contains(&degree.index()));
        assert!(degree.degree_in_sign() <= 29);
        assert_eq!(degree.degree_number(), degree.degree_in_sign() + 1);
        assert_eq!(degree.sign(), longitude.sign());
        assert_eq!(degree.sign(), SIGN_LIST[usize::from(whole / 30)]);
        assert_eq!(degree.longitude(), longitude);
        let expected_name = SIGN_NAMES[usize::from(whole / 30)];
        assert_eq!(sabian_symbol(longitude, &source), Some(expected_name));
        assert_eq!(sabian_symbol(longitude, &source), source.symbol(&degree));
    });
}

#[test]
fn property_profections_invariants() {
    let ephemeris = SyntheticEphemeris::new();
    let natal = make_chart(&ephemeris, J2000_JD, 51.5, 0.0, &ChartOptions::default());
    let birth_jd = natal.moment().utc().to_jd();
    let options = ProfectionOptions::new();
    assert_eq!(options, ProfectionOptions::default());

    let before = JulianDate::<Utc>::from_jd(birth_jd - 2.0).expect("before birth JD");
    let error = annual_profection(&natal, before, &options).expect_err("before birth");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "profections.target",
            ..
        })
    ));
    let error = monthly_profection(&natal, before, &options).expect_err("before birth monthly");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "profections.target",
            ..
        })
    ));

    check_property(
        0x5EED_0017,
        32,
        prop_oneof![
            range_f64(0.0, 29_000.0),
            Just(0.0),
            Just(365.0),
            Just(365.25),
            Just(366.0),
            Just(3_652.425),
        ],
        |offset_days| {
            let target_jd = birth_jd + offset_days;
            let target = JulianDate::<Utc>::from_jd(target_jd).expect("target JD");
            let annual = annual_profection(&natal, target, &options).expect("annual profection");
            assert_eq!(annual.level(), ProfectionLevel::Annual);
            assert_eq!(annual.month_index(), None);
            let house = annual.house().get();
            assert!((1..=12).contains(&house));
            assert_eq!(house, (annual.age_years() % 12) as u8 + 1);
            let expected_sign = EclipticLongitude::from_degrees(
                natal.ascendant().degrees() + 30.0 * f64::from(house - 1),
            )
            .expect("expected sign longitude")
            .sign();
            assert_eq!(annual.sign(), expected_sign);
            assert_eq!(annual.lord(), sign_lord(expected_sign));
            let start = annual.period().start_utc().to_jd();
            let end = annual.period().end_utc().to_jd();
            assert!(start.is_finite() && end.is_finite() && start < end);
            assert!(
                start <= target_jd && target_jd < end,
                "target {target_jd} outside annual period [{start}, {end})"
            );
            let duration = end - start;
            assert!(
                (duration - 365.0).abs() < 1.0e-6 || (duration - 366.0).abs() < 1.0e-6,
                "annual profection duration {duration}"
            );

            let monthly = monthly_profection(&natal, target, &options).expect("monthly");
            assert_eq!(monthly.level(), ProfectionLevel::Monthly);
            let month_index = monthly.month_index().expect("month index");
            assert!(month_index <= 11);
            assert_eq!(monthly.age_years(), annual.age_years());
            let monthly_house = monthly.house().get();
            assert!((1..=12).contains(&monthly_house));
            assert_eq!(
                monthly_house,
                ((house - 1 + month_index) % 12) + 1,
                "monthly house must follow annual house and month index"
            );
            let monthly_sign = EclipticLongitude::from_degrees(
                natal.ascendant().degrees() + 30.0 * f64::from(monthly_house - 1),
            )
            .expect("monthly sign longitude")
            .sign();
            assert_eq!(monthly.sign(), monthly_sign);
            assert_eq!(monthly.lord(), sign_lord(monthly_sign));
            let start = monthly.period().start_utc().to_jd();
            let end = monthly.period().end_utc().to_jd();
            assert!(start.is_finite() && end.is_finite() && start < end);
            assert!(
                start <= target_jd && target_jd < end,
                "target {target_jd} outside monthly period [{start}, {end})"
            );
            let duration = end - start;
            assert!(
                (28.0 - 1.0e-6..=31.0 + 1.0e-6).contains(&duration),
                "monthly profection duration {duration}"
            );
        },
    );
}

fn assert_directions_sorted(directions: &[PrimaryDirection]) {
    for pair in directions.windows(2) {
        let left = &pair[0];
        let right = &pair[1];
        let order = left.date_utc().to_jd().total_cmp(&right.date_utc().to_jd());
        let canonical =
            (left.promissor(), left.significator()) <= (right.promissor(), right.significator());
        assert!(
            order == Ordering::Less || (order == Ordering::Equal && canonical),
            "directions are not sorted: {:?} then {:?}",
            left.promissor(),
            right.promissor()
        );
    }
}

#[test]
fn property_primary_directions_invariants() {
    let ephemeris = SyntheticEphemeris::new();
    let natal = make_chart(&ephemeris, J2000_JD, 51.5, 0.0, &ChartOptions::default());
    let birth_jd = natal.moment().utc().to_jd();

    let base = PrimaryDirectionOptions::default();
    assert_eq!(base.get_method(), PrimaryDirectionMethod::PlacidusSemiArc);
    assert_eq!(base.get_key(), DirectionKey::Naibod);
    assert_eq!(base.get_max_age_years(), 100.0);
    assert_eq!(
        base.get_significators(),
        &[
            ChartPoint::Angle(ChartAngle::Ascendant),
            ChartPoint::Angle(ChartAngle::Midheaven),
        ]
    );
    assert_eq!(base.get_promissors().len(), 7);
    assert!(base.clone().max_age_years(0.0).is_err());
    assert!(base.clone().max_age_years(-1.0).is_err());
    assert!(base.clone().max_age_years(f64::NAN).is_err());
    assert!(base.clone().max_age_years(f64::INFINITY).is_err());
    assert!(base.clone().significators(Vec::new()).is_err());
    assert!(base.clone().promissors(Vec::new()).is_err());
    assert!(
        base.clone()
            .promissors(vec![
                ChartPoint::Body(Body::Sun),
                ChartPoint::Body(Body::Sun),
            ])
            .is_err()
    );
    assert!(
        base.clone()
            .significators(vec![
                ChartPoint::Angle(ChartAngle::Ascendant),
                ChartPoint::Angle(ChartAngle::Ascendant),
            ])
            .is_err()
    );
    assert!(
        base.clone()
            .significators(vec![
                ChartPoint::Angle(ChartAngle::Midheaven),
                ChartPoint::Angle(ChartAngle::Ascendant),
            ])
            .is_ok()
    );

    // Ключ Птолемея и предел 361° дают все 2 × 7 = 14 пар.
    let ptolemy = base
        .clone()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age");
    let all = primary_directions(&natal, &ptolemy).expect("all directions");
    assert_eq!(all.len(), 14);
    assert_directions_sorted(&all);
    let mut pairs = std::collections::BTreeSet::new();
    for direction in &all {
        assert!(pairs.insert((direction.promissor(), direction.significator())));
    }

    check_property(
        0x5EED_0018,
        16,
        (any::<bool>(), range_f64(1.0, 361.0)),
        |(use_ptolemy, max_age)| {
            let key = if use_ptolemy {
                DirectionKey::Ptolemy
            } else {
                DirectionKey::Naibod
            };
            let options = PrimaryDirectionOptions::default()
                .key(key)
                .max_age_years(max_age)
                .expect("valid max age");
            let directions = primary_directions(&natal, &options).expect("directions");
            assert_directions_sorted(&directions);
            let mut seen = std::collections::BTreeSet::new();
            for direction in &directions {
                assert_ne!(direction.promissor(), direction.significator());
                assert_eq!(direction.method(), PrimaryDirectionMethod::PlacidusSemiArc);
                assert_eq!(direction.key(), key);
                assert!(
                    matches!(
                        direction.significator(),
                        ChartPoint::Angle(ChartAngle::Ascendant)
                            | ChartPoint::Angle(ChartAngle::Midheaven)
                    ),
                    "unexpected significator {:?}",
                    direction.significator()
                );
                assert!(matches!(direction.promissor(), ChartPoint::Body(_)));
                assert!(seen.insert((direction.promissor(), direction.significator())));
                let arc = direction.arc_degrees();
                assert!(arc.is_finite() && (0.0..360.0).contains(&arc));
                let years = direction.years();
                assert!(years.is_finite() && years >= 0.0);
                assert!(
                    years <= max_age + 1.0e-9,
                    "years {years} exceed max age {max_age}"
                );
                let expected_years = arc / key.degrees_per_year();
                assert_close(
                    years,
                    expected_years,
                    1.0e-9 * (1.0 + expected_years),
                    "years = arc / degrees_per_year",
                );
                let expected_jd = birth_jd + years * TROPICAL_PROGRESSION_YEAR_DAYS;
                let date_jd = direction.date_utc().to_jd();
                assert!(date_jd.is_finite());
                assert!(
                    (date_jd - expected_jd).abs() < 1.0e-8,
                    "date {date_jd} vs expected {expected_jd}"
                );
            }
            if key == DirectionKey::Ptolemy && max_age >= 360.0 {
                assert_eq!(directions.len(), 14);
            }
        },
    );
}

#[test]
fn property_shodhana_pinda_and_strength_invariants() {
    let moment = fixed_moment();
    check_property(
        0x5EED_0019,
        24,
        (
            range_f64(0.0, 360.0),
            prop::collection::vec(range_f64(0.0, 360.0), 9),
        ),
        |(lagna, longitudes)| {
            let array: [f64; 9] = longitudes.try_into().expect("9 longitudes");
            let chart = synthetic_vedic_chart(&moment, lagna, &array);
            let source = ashtakavarga(&chart).expect("ashtakavarga");
            assert!(source.checks().valid());
            let options = ShodhanaOptions::new().with_pinda(true);
            let result =
                ashtakavarga_with_shodhana(&chart, &AshtakavargaOptions::default(), &options)
                    .expect("ashtakavarga with shodhana");
            assert_eq!(result.source(), &source);
            assert!(result.options().pinda());
            assert!(
                result.checks().valid(),
                "shodhana checks: {:?}",
                result.checks()
            );
            assert_eq!(result.iter().count(), 8);
            assert_eq!(result.iter_soav().count(), 8);
            for planet in AshtakavargaPlanet::ALL {
                let source_row = source.bav(planet);
                let soav = result.soav(planet);
                let ekadhipati = result.ekadhipati(planet);
                assert_eq!(result.rav(planet), soav);
                for sign in 0..12 {
                    assert!(
                        soav[sign] <= source_row[sign],
                        "trikona increased bindu for {planet:?} sign {sign}"
                    );
                    assert!(
                        ekadhipati[sign] <= soav[sign],
                        "ekadhipati increased bindu for {planet:?} sign {sign}"
                    );
                }
                let source_sum: u16 = source_row.iter().map(|&value| u16::from(value)).sum();
                let final_sum: u16 = ekadhipati.iter().map(|&value| u16::from(value)).sum();
                assert_eq!(result.checks().source_totals()[planet.index()], source_sum);
                assert_eq!(
                    result.checks().ekadhipati_totals()[planet.index()],
                    final_sum
                );
            }

            let pindas = result.pindas().expect("stored pindas");
            assert_eq!(pindas.len(), 7);
            assert_eq!(shodhya_pindas(&result).expect("all pindas"), *pindas);
            let totals = result.checks().pinda_totals().expect("pinda totals");
            for (index, pinda) in pindas.iter().enumerate() {
                let planet = AshtakavargaPlanet::ALL[index];
                assert_eq!(
                    Some(pinda.total()),
                    pinda.rasi_pinda().checked_add(pinda.graha_pinda())
                );
                assert_eq!(result.pinda(planet), Some(*pinda));
                assert_eq!(shodhya_pinda(&result, planet).expect("pinda"), *pinda);
                assert_eq!(totals[index], pinda.total());
            }
            assert!(shodhya_pinda(&result, AshtakavargaPlanet::Lagna).is_err());
            assert_eq!(
                shodhana_from_chart(&chart, &source, &options).expect("from chart"),
                result
            );
            assert_eq!(
                shodhana(&source, &result.options()).expect("direct shodhana"),
                result
            );

            // Движок силы: разложение и сумма согласованы для всех грах.
            for graha in GRAHAS {
                let strength = graha_strength(&chart, graha).expect("graha strength");
                assert_eq!(strength.graha(), graha);
                assert_eq!(strength.factors().len(), 3);
                let factor_sum: i32 = strength.factors().iter().map(|f| f.points()).sum();
                assert_eq!(strength.total(), factor_sum);
                assert_eq!(
                    strength.factor_points(StrengthFactorKind::Dignity),
                    Some(strength.dignity().points())
                );
                assert_eq!(
                    strength.factor_points(StrengthFactorKind::House),
                    Some(strength.factors()[1].points())
                );
                assert_eq!(
                    strength
                        .factors()
                        .iter()
                        .map(|factor| factor.kind())
                        .collect::<Vec<_>>(),
                    vec![
                        StrengthFactorKind::Dignity,
                        StrengthFactorKind::House,
                        StrengthFactorKind::Aspects,
                    ]
                );
            }
            for (sign, primary, co_lord) in [
                (Sign::Scorpio, Graha::Mars, Graha::Ketu),
                (Sign::Aquarius, Graha::Saturn, Graha::Rahu),
            ] {
                let result = co_lord_strength(&chart, sign).expect("co-lord strength");
                assert_eq!(result.sign(), sign);
                assert_eq!(result.primary(), primary);
                assert_eq!(result.co_lord(), co_lord);
                assert_eq!(result.primary_shadbala().unwrap().graha(), primary);
                assert!(
                    (result.primary_virupas() - result.primary_shadbala().unwrap().total_virupas())
                        .abs()
                        < 1e-9
                );
                assert!(
                    (result.co_lord_virupas()
                        - f64::from(result.co_lord_strength().total()) * 60.0)
                        .abs()
                        < 1e-9
                );
                let primary_total = result.primary_virupas();
                let co_total = result.co_lord_virupas();
                let diff = primary_total - co_total;
                if diff >= -1e-9 {
                    assert_eq!(result.selected(), primary);
                    assert_eq!(result.tie_broken(), diff.abs() <= 1e-9);
                } else {
                    assert_eq!(result.selected(), co_lord);
                    assert!(!result.tie_broken());
                }
            }
            assert!(co_lord_strength(&chart, Sign::Aries).is_err());
        },
    );

    // Строчные шодханы никогда не увеличивают бинду.
    check_property(
        0x5EED_001A,
        128,
        (
            prop::collection::vec(any::<u8>(), 12).prop_map(|values| {
                let array: [u8; 12] = values.try_into().expect("12 bindus");
                array
            }),
            any::<bool>(),
            any::<u16>(),
        ),
        |(row, zero_rule_alt, mask)| {
            let rule = if zero_rule_alt {
                TrikonaZeroRule::ZeroThirdIfTwoZeros
            } else {
                TrikonaZeroRule::PreserveIfAnyZero
            };
            let trikona = trikona_shodhana_row(&row, rule);
            for sign in 0..12 {
                assert!(trikona[sign] <= row[sign]);
            }
            let mut occupied = [false; 12];
            for (index, occupied_sign) in occupied.iter_mut().enumerate() {
                *occupied_sign = ((mask >> index) & 1) != 0;
            }
            let ekadhipati = ekadhipati_shodhana_row(&row, &occupied);
            for sign in 0..12 {
                assert!(ekadhipati[sign] <= row[sign]);
            }
        },
    );
}

// ---------------------------------------------------------------------------
// 9. serde round-trip (под фичей `serde`)
// ---------------------------------------------------------------------------

#[cfg(feature = "serde")]
mod serde_properties {
    use super::*;
    use serde::de::DeserializeOwned;

    fn assert_json_round_trip<T>(value: &T)
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let json = serde_json::to_string(value).expect("serialize");
        assert!(!json.is_empty());
        assert!(
            !json.contains("NaN") && !json.contains("inf"),
            "non-finite number leaked into JSON: {json}"
        );
        let restored: T = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(&restored, value, "serde round-trip mismatch: {json}");
    }

    #[test]
    fn property_serde_round_trip_key_types() {
        check_property(
            0x5EED_0070,
            128,
            (
                finite_f64(),
                range_f64(-90.0, 90.0),
                range_f64(-89.9, 89.9),
                range_f64(-180.0, 180.0),
                ayanamsha_strategy(),
                distinct_point_pair(),
                aspect_kind_strategy(),
                separation_strategy(),
                (0usize..ALL_SYSTEMS.len()),
                range_f64(2_320_000.5, 2_580_000.5),
                range_f64(-60.0, 60.0),
            ),
            |(
                degrees,
                ecliptic_lat,
                geo_lat,
                geo_lon,
                ayanamsha_model,
                points,
                kind,
                separation,
                system_index,
                jd,
                observer_lat,
            )| {
                let longitude = EclipticLongitude::from_degrees(degrees).expect("longitude");
                assert_json_round_trip(&longitude);

                let ecliptic_latitude =
                    EclipticLatitude::from_degrees(ecliptic_lat).expect("ecliptic latitude");
                assert_json_round_trip(&ecliptic_latitude);

                let geographic_latitude =
                    GeographicLatitude::from_degrees(geo_lat).expect("geo latitude");
                assert_json_round_trip(&geographic_latitude);

                let geographic_longitude =
                    GeographicLongitude::from_degrees(geo_lon).expect("geo longitude");
                assert_json_round_trip(&geographic_longitude);

                let ayanamsha = AyanamshaValue::new(ayanamsha_model, degrees).expect("ayanamsha");
                assert_json_round_trip(&ayanamsha);

                let (first, second) = points;
                let aspect = Aspect::new(first, second, kind, separation).expect("aspect");
                assert_json_round_trip(&aspect);

                let aspect_options = AspectOptions::none()
                    .with_aspect(kind, separation.abs().min(180.0))
                    .expect("aspect options")
                    .include_angles(true)
                    .include_nodes(true)
                    .include_lots(true);
                assert_json_round_trip(&aspect_options);

                let utc = JulianDate::<Utc>::from_jd(jd).expect("UTC JD");
                let moment = Moment::from_utc(utc).expect("moment");
                let observer = make_observer(observer_lat, geo_lon);
                let houses_options = HouseOptions::new(ALL_SYSTEMS[system_index]);
                if let Ok(result) = houses(&moment, &observer, Zodiac::Tropical, &houses_options) {
                    assert_json_round_trip(&result.value);
                }

                let birth = BirthData::builder()
                    .utc(utc)
                    .observer(observer)
                    .build()
                    .expect("birth data");
                assert_json_round_trip(&birth);

                let nakshatra = nakshatra_position(longitude);
                assert_json_round_trip(&nakshatra);
                for varga in [Varga::D9Navamsa, Varga::D30Trimsamsa, Varga::D60Shashtiamsa] {
                    let position = varga_position(varga, longitude);
                    assert_json_round_trip(&position);
                }
            },
        );
    }

    fn assert_json_stable_round_trip<T>(value: &T)
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let first = serde_json::to_string(value).expect("serialize");
        assert!(!first.is_empty());
        assert!(
            !first.contains("NaN") && !first.contains("inf"),
            "non-finite number leaked into JSON: {first}"
        );
        let restored: T = serde_json::from_str(&first).expect("deserialize");
        assert_eq!(&restored, value, "serde round-trip mismatch: {first}");
        let second = serde_json::to_string(&restored).expect("re-serialize");
        assert_eq!(first, second, "serde round-trip is not stable: {first}");
    }

    #[test]
    fn property_serde_round_trip_advanced_types() {
        for kind in ALL_ASPECT_KINDS {
            assert_json_stable_round_trip(&kind);
        }
        for options in [
            AspectOptions::major(),
            AspectOptions::minor(),
            AspectOptions::all(),
            AspectOptions::none(),
            AspectOptions::all()
                .include_angles(true)
                .include_nodes(true)
                .include_lots(true),
        ] {
            assert_json_stable_round_trip(&options);
        }
        for lot in ALL_LOTS {
            assert_json_stable_round_trip(&lot);
        }
        for frame in [
            HeliocentricFrame::EclipticJ2000,
            HeliocentricFrame::TrueEclipticOfDate,
        ] {
            assert_json_stable_round_trip(&frame);
        }
        assert_json_stable_round_trip(&ProfectionOptions::new());
        assert_json_stable_round_trip(&TrikonaZeroRule::PreserveIfAnyZero);
        assert_json_stable_round_trip(&TrikonaZeroRule::ZeroThirdIfTwoZeros);

        let ephemeris = SyntheticEphemeris::new();
        let natal = make_chart(&ephemeris, J2000_JD, 51.5, 0.0, &ChartOptions::default());
        let birth_jd = natal.moment().utc().to_jd();
        let profection_options = ProfectionOptions::new();
        for offset_days in [0.0, 100.0, 365.0, 3_652.425, 10_000.0] {
            let target = JulianDate::<Utc>::from_jd(birth_jd + offset_days).expect("target");
            let annual = annual_profection(&natal, target, &profection_options).expect("annual");
            assert_json_stable_round_trip(&annual);
            assert_json_stable_round_trip(&annual.period());
            let monthly = monthly_profection(&natal, target, &profection_options).expect("monthly");
            assert_json_stable_round_trip(&monthly);
        }
        let direction_options = PrimaryDirectionOptions::default()
            .key(DirectionKey::Ptolemy)
            .max_age_years(361.0)
            .expect("max age");
        assert_json_stable_round_trip(&direction_options);
        let directions = primary_directions(&natal, &direction_options).expect("directions");
        assert!(!directions.is_empty());
        for direction in &directions {
            assert_json_stable_round_trip(direction);
        }

        check_property(
            0x5EED_0080,
            24,
            (
                longitude_strategy(),
                range_f64(2_400_000.0, 2_500_000.0),
                range_f64(-100.0, 100.0),
                range_f64(10.0, 5_000.0),
                any::<bool>(),
                (0usize..ALL_ASPECT_KINDS.len()),
                prop::collection::vec(range_f64(0.0, 360.0), 9),
                (0usize..12),
            ),
            |(
                longitude,
                epoch,
                longitude_at_epoch,
                period,
                use_date_frame,
                kind_index,
                longitudes,
                lagna_index,
            )| {
                let convention = SelenaConvention::uniform(epoch, longitude_at_epoch, period)
                    .expect("valid convention");
                assert_json_stable_round_trip(&convention);

                let sabian = sabian_degree(longitude);
                assert_json_stable_round_trip(&sabian);

                let frame = if use_date_frame {
                    HeliocentricFrame::TrueEclipticOfDate
                } else {
                    HeliocentricFrame::EclipticJ2000
                };
                let latitude = EclipticLatitude::from_degrees(longitude_at_epoch % 90.0)
                    .expect("valid latitude");
                let heliocentric = HeliocentricPosition::new(
                    longitude,
                    latitude,
                    0.1 + (period / 5_000.0),
                    if use_date_frame { -0.25 } else { 0.5 },
                    frame,
                )
                .expect("valid heliocentric position");
                assert_json_stable_round_trip(&heliocentric);

                let kind = ALL_ASPECT_KINDS[kind_index];
                let options = AspectOptions::none()
                    .with_aspect(kind, longitude_at_epoch.abs() % 180.0)
                    .expect("valid orb")
                    .include_angles(use_date_frame)
                    .include_nodes(!use_date_frame)
                    .include_lots(use_date_frame);
                assert_json_stable_round_trip(&options);

                let lagna = f64::from(lagna_index as u8) * 30.0 + 3.0;
                let array: [f64; 9] = longitudes.try_into().expect("9 longitudes");
                let chart = synthetic_vedic_chart(&fixed_moment(), lagna, &array);
                let shodhana_options = ShodhanaOptions::new().with_pinda(true);
                assert_json_stable_round_trip(&shodhana_options);
                let result = ashtakavarga_with_shodhana(
                    &chart,
                    &AshtakavargaOptions::default(),
                    &shodhana_options,
                )
                .expect("shodhana with pinda");
                assert_json_stable_round_trip(&result);
                let pinda = result.pinda(AshtakavargaPlanet::Sun).expect("sun pinda");
                assert_json_stable_round_trip(&pinda);
                let mars = graha_strength(&chart, Graha::Mars).expect("mars strength");
                assert_json_stable_round_trip(&mars);
                for factor in mars.factors() {
                    assert_json_stable_round_trip(factor);
                }
                let co_lord = co_lord_strength(&chart, Sign::Scorpio).expect("scorpio");
                assert_json_stable_round_trip(&co_lord);
            },
        );
    }
}

// ---------------------------------------------------------------------------
// Реальные данные Octant/JPL (пропускаются, если данных нет)
// ---------------------------------------------------------------------------

#[cfg(feature = "octant")]
mod octant_ephemeris_properties {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

    use genitura::DataError;

    const DEFAULT_FILES: [&str; 4] = [
        "vsop87e.octant",
        "elpmpp02-llr.octant",
        "vsop2013.octant",
        "top2013.octant",
    ];
    const ALL_PLANETS: [Body; 8] = [
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ];

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let sequence = NEXT.fetch_add(1, AtomicOrdering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "genitura-properties-{tag}-{}-{sequence}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp data directory");
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn local_octant_dir() -> Option<PathBuf> {
        let dir = workspace_root().join("local-data/octant");
        dir.is_dir().then_some(dir)
    }

    fn has_all(dir: &Path, files: &[&str]) -> bool {
        files.iter().all(|name| dir.join(name).is_file())
    }

    fn tdb(jd: f64) -> JulianDate<Tdb> {
        JulianDate::<Tdb>::from_jd(jd).expect("finite JD")
    }

    fn assert_state_finite(state: BarycentricState, context: &str) {
        assert!(
            state.position_au().iter().all(|value| value.is_finite()),
            "{context}: non-finite position {:?}",
            state.position_au()
        );
        assert!(
            state
                .velocity_au_per_day()
                .iter()
                .all(|value| value.is_finite()),
            "{context}: non-finite velocity {:?}",
            state.velocity_au_per_day()
        );
    }

    fn subtract_state(
        minuend: BarycentricState,
        subtrahend: BarycentricState,
        context: &str,
    ) -> BarycentricState {
        let p = minuend.position_au();
        let q = subtrahend.position_au();
        let v = minuend.velocity_au_per_day();
        let w = subtrahend.velocity_au_per_day();
        BarycentricState::new(
            [p[0] - q[0], p[1] - q[1], p[2] - q[2]],
            [v[0] - w[0], v[1] - w[1], v[2] - w[2]],
        )
        .expect(context)
    }

    fn assert_state_close(
        actual: BarycentricState,
        expected: BarycentricState,
        tolerance: f64,
        context: &str,
    ) {
        for (index, (a, e)) in actual
            .position_au()
            .into_iter()
            .zip(expected.position_au())
            .enumerate()
        {
            assert!(
                a.is_finite() && e.is_finite(),
                "{context}: non-finite position"
            );
            assert!(
                (a - e).abs() <= tolerance,
                "{context}: position[{index}] {a} vs {e} (diff {})",
                (a - e).abs()
            );
        }
        for (index, (a, e)) in actual
            .velocity_au_per_day()
            .into_iter()
            .zip(expected.velocity_au_per_day())
            .enumerate()
        {
            assert!(
                a.is_finite() && e.is_finite(),
                "{context}: non-finite velocity"
            );
            assert!(
                (a - e).abs() <= tolerance,
                "{context}: velocity[{index}] {a} vs {e} (diff {})",
                (a - e).abs()
            );
        }
    }

    fn sentinel_state() -> BarycentricState {
        BarycentricState::new([123.0, -456.0, 789.0], [0.5, 0.25, -0.125])
            .expect("valid sentinel state")
    }

    fn nonzero_difference(a: BarycentricState, b: BarycentricState) -> bool {
        a.position_au()
            .into_iter()
            .zip(b.position_au())
            .chain(
                a.velocity_au_per_day()
                    .into_iter()
                    .zip(b.velocity_au_per_day()),
            )
            .any(|(x, y)| x != y)
    }

    #[test]
    fn property_octant_default_moon_is_elp_mpp02_llr() {
        let Some(dir) = local_octant_dir() else {
            eprintln!("skipping: local-data/octant is not available");
            return;
        };
        if !has_all(&dir, &DEFAULT_FILES) {
            eprintln!("skipping: local-data/octant does not contain default Octant v5 files");
            return;
        }
        let ephemeris = OctantEphemeris::open(&dir).expect("open default Octant ephemeris");
        let moon_info = ephemeris.body_info(Body::Moon).expect("Moon body_info");
        assert_eq!(moon_info.source(), "ELP/MPP02 (LLR)");
        let window = moon_info.validity();
        let start = window.start_tdb().to_jd();
        let end = window.end_tdb().to_jd();
        assert!(
            start.is_finite() && end.is_finite(),
            "non-finite validity: {start}..{end}"
        );
        assert!(start < end, "empty validity window: {start}..{end}");

        let margin = ((end - start) * 0.01).max(1.0);
        let lo = start + margin;
        let hi = end - margin;
        assert!(lo < hi, "validity window too short for property test");

        check_property(0x5EED_0100, 48, range_f64(lo, hi), |jd| {
            let time = tdb(jd);
            let moon = ephemeris.state(Body::Moon, time).expect("Moon state");
            assert_state_finite(moon, "octant Moon state");
            let earth = ephemeris.earth_state(time).expect("Earth state");
            assert_state_finite(earth, "octant Earth state");
            let geocentric =
                Ephemeris::moon_geocentric_state(&ephemeris, time).expect("Moon geocentric");
            assert_state_finite(geocentric, "octant Moon geocentric");
            let expected = subtract_state(moon, earth, "Moon - Earth difference");
            assert_state_close(
                geocentric,
                expected,
                1.0e-9,
                "moon_geocentric_state == state(Moon) - earth_state",
            );

            let second_jd = (jd + 2.5).min(hi);
            let times = [time, tdb(second_jd)];
            let mut out = vec![sentinel_state(); times.len()];
            ephemeris
                .states_into(Body::Moon, &times, &mut out)
                .expect("Moon states_into");
            for (&sample, actual) in times.iter().zip(out.iter()) {
                let single = ephemeris.state(Body::Moon, sample).expect("single Moon");
                assert_state_close(*actual, single, 1.0e-9, "octant states_into == single");
            }

            let bodies = [Body::Moon, Body::Sun];
            let mut matrix = vec![sentinel_state(); times.len() * bodies.len()];
            ephemeris
                .states_for_bodies_into(&bodies, &times, &mut matrix)
                .expect("Moon/Sun states_for_bodies_into");
            for (time_index, &sample) in times.iter().enumerate() {
                for (body_index, &body) in bodies.iter().enumerate() {
                    let single = ephemeris.state(body, sample).expect("single matrix body");
                    assert_state_close(
                        matrix[time_index * bodies.len() + body_index],
                        single,
                        1.0e-9,
                        "octant states_for_bodies_into == single",
                    );
                }
            }
        });
    }

    #[test]
    fn octant_moon_theory_switching_changes_source_and_state() {
        let Some(dir) = local_octant_dir() else {
            eprintln!("skipping: local-data/octant is not available");
            return;
        };
        if !has_all(&dir, &DEFAULT_FILES) {
            eprintln!("skipping: local-data/octant does not contain default Octant v5 files");
            return;
        }
        let llr = OctantEphemeris::open(&dir).expect("open default LLR ephemeris");
        let time = tdb(J2000_JD + 1234.5);
        let llr_state = llr.state(Body::Moon, time).expect("LLR Moon state");
        assert_state_finite(llr_state, "LLR Moon state");

        if dir.join("elpmpp02-de405.octant").is_file() {
            let config = OctantConfig::default().with_moon_theory(MoonTheory::ElpMpp02De405);
            let de405 = OctantEphemeris::open_with_config(&dir, &config)
                .expect("open ELP/MPP02 DE405 ephemeris");
            assert_eq!(
                de405
                    .body_info(Body::Moon)
                    .expect("DE405 Moon info")
                    .source(),
                "ELP/MPP02 (DE405)"
            );
            let de405_state = de405.state(Body::Moon, time).expect("DE405 Moon state");
            assert_state_finite(de405_state, "DE405 Moon state");
            assert!(
                nonzero_difference(de405_state, llr_state),
                "DE405 must change the Moon state compared with LLR"
            );
        } else {
            eprintln!("skipping DE405 branch: elpmpp02-de405.octant is not available");
        }

        if dir.join("elp82b.octant").is_file() {
            let config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
            let elp2000 =
                OctantEphemeris::open_with_config(&dir, &config).expect("open ELP2000 ephemeris");
            assert_eq!(
                elp2000
                    .body_info(Body::Moon)
                    .expect("ELP2000 Moon info")
                    .source(),
                "ELP2000-82B"
            );
            let elp_state = elp2000.state(Body::Moon, time).expect("ELP2000 Moon state");
            assert_state_finite(elp_state, "ELP2000 Moon state");
            assert!(
                nonzero_difference(elp_state, llr_state),
                "ELP2000 must change the Moon state compared with LLR"
            );
        } else {
            eprintln!("skipping ELP2000 branch: elp82b.octant is not available");
        }
    }

    #[test]
    fn octant_elp2000_works_on_vendor_elp82b_data() {
        let root = workspace_root();
        let vsop87e = root.join("vendor/octant/data/vsop87/octant/vsop87e.octant");
        let elp82b = root.join("vendor/octant/data/elp82b/octant/elp82b.octant");
        if !vsop87e.is_file() || !elp82b.is_file() {
            eprintln!("skipping: vendored vsop87e/elp82b Octant data is not available");
            return;
        }
        let dir = TempDir::new("elp2000-vendor");
        fs::copy(&vsop87e, dir.path().join("vsop87e.octant")).expect("copy vendor vsop87e");
        fs::copy(&elp82b, dir.path().join("elp82b.octant")).expect("copy vendor elp82b");

        let mut config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
        for body in ALL_PLANETS {
            config
                .set_without_body(body)
                .expect("exclude planetary body from vendor config");
        }
        let ephemeris = OctantEphemeris::open_with_config(dir.path(), &config)
            .expect("open ELP2000 on vendor data");
        assert_eq!(
            ephemeris
                .body_info(Body::Moon)
                .expect("Moon body_info")
                .source(),
            "ELP2000-82B"
        );
        assert!(ephemeris.body_info(Body::Venus).is_none());
        let state = ephemeris
            .state(Body::Moon, tdb(J2000_JD))
            .expect("ELP2000 Moon state");
        assert_state_finite(state, "ELP2000 Moon state");
    }

    #[test]
    fn octant_missing_lunar_container_reports_not_found() {
        let root = workspace_root();
        let vsop87e = root.join("vendor/octant/data/vsop87/octant/vsop87e.octant");
        if !vsop87e.is_file() {
            eprintln!("skipping: vendored vsop87e.octant is not available");
            return;
        }
        let dir = TempDir::new("missing-lunar");
        fs::copy(&vsop87e, dir.path().join("vsop87e.octant")).expect("copy vendor vsop87e");

        let error = match OctantEphemeris::open(dir.path()) {
            Ok(_) => panic!("default open must fail without elpmpp02-llr.octant"),
            Err(error) => error,
        };
        assert!(
            matches!(&error, Error::Data(DataError::NotFound { file }) if file == "elpmpp02-llr.octant"),
            "unexpected error without elpmpp02-llr.octant: {error:?}"
        );

        let elp2000_config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
        let error = match OctantEphemeris::open_with_config(dir.path(), &elp2000_config) {
            Ok(_) => panic!("ELP2000 open must fail without elp82b.octant"),
            Err(error) => error,
        };
        assert!(
            matches!(&error, Error::Data(DataError::NotFound { file }) if file == "elp82b.octant"),
            "unexpected error without elp82b.octant: {error:?}"
        );

        let missing_dir = dir.path().join("does-not-exist");
        let error = match OctantEphemeris::open(&missing_dir) {
            Ok(_) => panic!("open must fail on a missing data directory"),
            Err(error) => error,
        };
        assert!(
            matches!(&error, Error::Data(DataError::NotFound { file }) if file == "vsop87e.octant"),
            "unexpected error for missing data directory: {error:?}"
        );
    }
}

#[cfg(feature = "jpl")]
mod jpl_ephemeris_properties {
    use super::*;
    use std::path::{Path, PathBuf};

    use genitura::{DataError, JplEphemeris, NumericalSource};

    const JPL_BODIES: [Body; 10] = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ];
    const SAMPLE_BODIES: [Body; 4] = [Body::Sun, Body::Moon, Body::Mars, Body::Pluto];

    fn local_octant_dir() -> Option<PathBuf> {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../local-data/octant");
        dir.is_dir().then_some(dir)
    }

    fn tdb(jd: f64) -> JulianDate<Tdb> {
        JulianDate::<Tdb>::from_jd(jd).expect("finite JD")
    }

    fn assert_state_finite(state: BarycentricState, context: &str) {
        assert!(
            state.position_au().iter().all(|value| value.is_finite()),
            "{context}: non-finite position {:?}",
            state.position_au()
        );
        assert!(
            state
                .velocity_au_per_day()
                .iter()
                .all(|value| value.is_finite()),
            "{context}: non-finite velocity {:?}",
            state.velocity_au_per_day()
        );
    }

    fn subtract_state(
        minuend: BarycentricState,
        subtrahend: BarycentricState,
        context: &str,
    ) -> BarycentricState {
        let p = minuend.position_au();
        let q = subtrahend.position_au();
        let v = minuend.velocity_au_per_day();
        let w = subtrahend.velocity_au_per_day();
        BarycentricState::new(
            [p[0] - q[0], p[1] - q[1], p[2] - q[2]],
            [v[0] - w[0], v[1] - w[1], v[2] - w[2]],
        )
        .expect(context)
    }

    fn assert_state_close(
        actual: BarycentricState,
        expected: BarycentricState,
        tolerance: f64,
        context: &str,
    ) {
        for (index, (a, e)) in actual
            .position_au()
            .into_iter()
            .zip(expected.position_au())
            .enumerate()
        {
            assert!(
                a.is_finite() && e.is_finite(),
                "{context}: non-finite position"
            );
            assert!(
                (a - e).abs() <= tolerance,
                "{context}: position[{index}] {a} vs {e} (diff {})",
                (a - e).abs()
            );
        }
        for (index, (a, e)) in actual
            .velocity_au_per_day()
            .into_iter()
            .zip(expected.velocity_au_per_day())
            .enumerate()
        {
            assert!(
                a.is_finite() && e.is_finite(),
                "{context}: non-finite velocity"
            );
            assert!(
                (a - e).abs() <= tolerance,
                "{context}: velocity[{index}] {a} vs {e} (diff {})",
                (a - e).abs()
            );
        }
    }

    fn zero_state() -> BarycentricState {
        BarycentricState::new([0.0; 3], [0.0; 3]).expect("zero state")
    }

    fn open_de440s(dir: &Path) -> Option<JplEphemeris> {
        if !dir.join("de440s.octant").is_file() {
            eprintln!("skipping: local-data/octant/de440s.octant is not available");
            return None;
        }
        Some(JplEphemeris::open_de440s(dir).expect("open DE440s"))
    }

    #[test]
    fn property_jpl_de440s_states_batches_and_geocentric() {
        let Some(dir) = local_octant_dir() else {
            eprintln!("skipping: local-data/octant is not available");
            return;
        };
        let Some(ephemeris) = open_de440s(&dir) else {
            return;
        };
        assert_eq!(ephemeris.info().engine(), "octant-jpl");
        for body in JPL_BODIES {
            let supported = ephemeris.body_info(body).is_some();
            assert_eq!(
                ephemeris.supports(body),
                supported,
                "supports({body:?}) must match body_info"
            );
            let info = ephemeris
                .body_info(body)
                .unwrap_or_else(|| panic!("DE440s must support {body:?}"));
            assert_eq!(info.body(), body);
            assert!(!info.source().is_empty());
            assert!(info.validity().start_tdb().to_jd() <= info.validity().end_tdb().to_jd());
        }
        for body in [
            Body::Mercury,
            Body::Venus,
            Body::Mars,
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
            Body::Pluto,
        ] {
            assert!(ephemeris.supports(body));
            assert!(ephemeris.body_info(body).is_some());
        }

        let window = ephemeris
            .body_info(Body::Moon)
            .expect("DE440s Moon body_info")
            .validity();
        let start = window.start_tdb().to_jd();
        let end = window.end_tdb().to_jd();
        assert!(start.is_finite() && end.is_finite());
        assert!(start < end, "empty DE440s validity window");
        let margin = ((end - start) * 0.01).max(1.0);
        let lo = start + margin;
        let hi = end - margin;
        assert!(lo < hi, "DE440s validity window too short");

        check_property(0x5EED_0101, 8, range_f64(lo, hi), |jd| {
            let time = tdb(jd);
            let second_time = tdb((jd + 0.25).min(hi));
            let times = [time, second_time];
            let sun = ephemeris.state(Body::Sun, time).expect("JPL Sun state");
            assert_state_finite(sun, "JPL Sun state");
            let moon = ephemeris.state(Body::Moon, time).expect("JPL Moon state");
            assert_state_finite(moon, "JPL Moon state");
            let mars = ephemeris.state(Body::Mars, time).expect("JPL Mars state");
            assert_state_finite(mars, "JPL Mars state");
            let pluto = ephemeris.state(Body::Pluto, time).expect("JPL Pluto state");
            assert_state_finite(pluto, "JPL Pluto state");
            let moon_second = ephemeris
                .state(Body::Moon, second_time)
                .expect("JPL Moon state at second time");
            assert_state_finite(moon_second, "JPL Moon state at second time");
            let mars_second = ephemeris
                .state(Body::Mars, second_time)
                .expect("JPL Mars state at second time");
            assert_state_finite(mars_second, "JPL Mars state at second time");

            let earth = ephemeris.earth_state(time).expect("JPL Earth state");
            assert_state_finite(earth, "JPL Earth state");
            let geocentric =
                Ephemeris::moon_geocentric_state(&ephemeris, time).expect("JPL Moon geocentric");
            assert_state_finite(geocentric, "JPL Moon geocentric");
            let expected = subtract_state(moon, earth, "Moon - Earth difference");
            assert_state_close(
                geocentric,
                expected,
                1.0e-11,
                "JPL moon_geocentric_state == state(Moon) - earth_state",
            );

            let mut out = [zero_state(); 2];
            ephemeris
                .states_into(Body::Moon, &times, &mut out)
                .expect("JPL states_into");
            assert_state_close(out[0], moon, 1.0e-9, "JPL states_into[0] == single");
            assert_state_close(out[1], moon_second, 1.0e-9, "JPL states_into[1] == single");

            let bodies = [Body::Moon, Body::Mars];
            let mut matrix = [zero_state(); 4];
            ephemeris
                .states_for_bodies_into(&bodies, &times, &mut matrix)
                .expect("JPL states_for_bodies_into");
            assert_state_close(matrix[0], moon, 1.0e-9, "JPL matrix Moon 0");
            assert_state_close(matrix[1], mars, 1.0e-9, "JPL matrix Mars 0");
            assert_state_close(matrix[2], moon_second, 1.0e-9, "JPL matrix Moon 1");
            assert_state_close(matrix[3], mars_second, 1.0e-9, "JPL matrix Mars 1");
        });
    }

    #[test]
    fn jpl_de440s_out_of_validity_reports_window() {
        let Some(dir) = local_octant_dir() else {
            eprintln!("skipping: local-data/octant is not available");
            return;
        };
        let Some(ephemeris) = open_de440s(&dir) else {
            return;
        };
        for body in SAMPLE_BODIES {
            let window = ephemeris
                .body_info(body)
                .unwrap_or_else(|| panic!("DE440s must support {body:?}"))
                .validity();
            let before = tdb(window.start_tdb().to_jd() - 1.0);
            let after = tdb(window.end_tdb().to_jd() + 1.0);
            for time in [before, after] {
                let error = match ephemeris.state(body, time) {
                    Ok(_) => panic!("state({body:?}) must fail outside validity"),
                    Err(error) => error,
                };
                assert!(
                    matches!(
                        &error,
                        EphemerisError::OutOfValidity {
                            body: actual_body,
                            requested_tdb,
                            valid_start_tdb,
                            valid_end_tdb,
                        } if *actual_body == body
                            && *requested_tdb == time
                            && *valid_start_tdb == window.start_tdb()
                            && *valid_end_tdb == window.end_tdb()
                    ),
                    "unexpected error for {body:?} at {time:?}: {error:?}"
                );
            }
        }

        let moon_window = ephemeris
            .body_info(Body::Moon)
            .expect("Moon body_info")
            .validity();
        let before = tdb(moon_window.start_tdb().to_jd() - 1.0);
        let after = tdb(moon_window.end_tdb().to_jd() + 1.0);
        let earth_error = match ephemeris.earth_state(before) {
            Ok(_) => panic!("earth_state must fail before the validity window"),
            Err(error) => error,
        };
        assert!(
            matches!(
                earth_error,
                EphemerisError::OutOfValidity {
                    body: Body::Moon,
                    ..
                }
            ),
            "unexpected earth_state error: {earth_error:?}"
        );
        let geo_error = match ephemeris.moon_geocentric_state(after) {
            Ok(_) => panic!("moon_geocentric_state must fail after the validity window"),
            Err(error) => error,
        };
        assert!(
            matches!(
                geo_error,
                EphemerisError::OutOfValidity {
                    body: Body::Moon,
                    ..
                }
            ),
            "unexpected moon_geocentric_state error: {geo_error:?}"
        );
    }

    #[test]
    fn jpl_open_named_rejects_invalid_names() {
        let missing = PathBuf::from("/genitura-jpl-property/does-not-exist");
        for name in [
            "",
            ".",
            "..",
            "a/b",
            "x\\y",
            "foo.txt",
            "/tmp/absolute.octant",
            "C:\\absolute.octant",
            "a\0b",
        ] {
            let error = match JplEphemeris::open_named(&missing, name) {
                Ok(_) => panic!("invalid file name {name:?} must be rejected"),
                Err(error) => error,
            };
            assert!(
                matches!(error, Error::Input(_)),
                "invalid file name {name:?} must be Input error, got {error:?}"
            );
        }
    }

    #[test]
    fn jpl_open_source_opens_de440s_and_de440_when_available() {
        let Some(dir) = local_octant_dir() else {
            eprintln!("skipping: local-data/octant is not available");
            return;
        };
        let mut checked = 0;
        if dir.join("de440s.octant").is_file() {
            let direct = JplEphemeris::open_de440s(&dir).expect("open_de440s");
            let via = JplEphemeris::open_source(&dir, &NumericalSource::De440s)
                .expect("open_source(De440s)");
            assert_eq!(via.info(), direct.info());
            assert_eq!(
                via.body_info(Body::Sun).expect("Sun body_info").source(),
                "JPL-DE440s"
            );
            checked += 1;
        } else {
            eprintln!("skipping DE440s branch: de440s.octant is not available");
        }
        if dir.join("de440.octant").is_file() {
            let direct = JplEphemeris::open_de440(&dir).expect("open_de440");
            let via = JplEphemeris::open_source(&dir, &NumericalSource::De440)
                .expect("open_source(De440)");
            assert_eq!(via.info(), direct.info());
            assert_eq!(
                via.body_info(Body::Sun).expect("Sun body_info").source(),
                "JPL-DE440"
            );
            let moon = via.state(Body::Moon, tdb(J2000_JD)).expect("DE440 Moon");
            assert_state_finite(moon, "DE440 Moon state");
            checked += 1;
        } else {
            eprintln!("skipping DE440 branch: de440.octant is not available");
        }
        if checked == 0 {
            eprintln!("skipping: neither de440s.octant nor de440.octant is available");
        }
    }

    #[test]
    fn jpl_open_inpop21a_and_epm2021_are_available_or_not_found() {
        let Some(dir) = local_octant_dir() else {
            eprintln!("skipping: local-data/octant is not available");
            return;
        };

        match JplEphemeris::open_inpop21a(&dir) {
            Ok(ephemeris) => {
                assert_eq!(ephemeris.info().engine(), "octant-jpl");
                assert_eq!(
                    ephemeris
                        .body_info(Body::Sun)
                        .expect("INPOP21a Sun body_info")
                        .source(),
                    "INPOP21a"
                );
            }
            Err(Error::Data(DataError::NotFound { file })) => {
                assert_eq!(file, "inpop21a.octant");
            }
            Err(other) => panic!("unexpected INPOP21a open error: {other:?}"),
        }

        match JplEphemeris::open_epm2021(&dir) {
            Ok(ephemeris) => {
                assert_eq!(ephemeris.info().engine(), "octant-jpl");
                assert_eq!(
                    ephemeris
                        .body_info(Body::Sun)
                        .expect("EPM2021 Sun body_info")
                        .source(),
                    "EPM2021"
                );
            }
            Err(Error::Data(DataError::NotFound { file })) => {
                assert_eq!(file, "epm2021.octant");
            }
            Err(other) => panic!("unexpected EPM2021 open error: {other:?}"),
        }
    }
}

#[allow(unsafe_code)]
mod ffi_properties {
    use super::*;
    use std::ffi::{CStr, CString};

    use genitura_ffi::{genitura_natal_chart_json, genitura_string_free};
    use serde_json::Value;

    fn assert_ffi_value_shape(value: &Value) {
        assert_eq!(
            value["schema_version"].as_u64(),
            Some(1),
            "schema_version must be 1: {value}"
        );
        let ok = value["ok"]
            .as_bool()
            .unwrap_or_else(|| panic!("`ok` must be boolean: {value}"));
        if ok {
            assert!(
                value.get("chart").is_some(),
                "success must contain chart: {value}"
            );
            assert!(
                value["warnings"].is_array(),
                "success must contain warnings array: {value}"
            );
        } else {
            assert!(
                value.get("chart").is_none(),
                "error must not contain chart: {value}"
            );
            assert!(
                value["error"]["kind"]
                    .as_str()
                    .is_some_and(|kind| !kind.is_empty()),
                "error must contain non-empty kind: {value}"
            );
            assert!(
                value["error"]["message"]
                    .as_str()
                    .is_some_and(|message| !message.is_empty()),
                "error must contain non-empty message: {value}"
            );
        }
    }

    fn call_ffi_bytes(bytes: &[u8]) -> Option<Value> {
        if bytes.contains(&0) {
            return None;
        }
        let request = match CString::new(bytes) {
            Ok(request) => request,
            Err(_) => return None,
        };
        // SAFETY: `request` is a valid NUL-terminated C string that outlives
        // the FFI call.
        let pointer = unsafe { genitura_natal_chart_json(request.as_ptr()) };
        assert!(
            !pointer.is_null(),
            "genitura_natal_chart_json must return a non-null response"
        );
        // SAFETY: `pointer` is a valid NUL-terminated UTF-8 response owned by
        // the caller until `genitura_string_free`.
        let text = unsafe { CStr::from_ptr(pointer) }
            .to_str()
            .map(str::to_owned);
        // SAFETY: `pointer` was returned once by `genitura_natal_chart_json`
        // and is freed exactly once here.
        unsafe { genitura_string_free(pointer) };
        let text = text.expect("FFI response must be valid UTF-8");
        let value: Value = serde_json::from_str(&text)
            .unwrap_or_else(|error| panic!("FFI response is not valid JSON ({error}): {text}"));
        assert_ffi_value_shape(&value);
        Some(value)
    }

    fn call_ffi_null() -> Value {
        // SAFETY: NULL is explicitly accepted by `genitura_natal_chart_json`.
        let pointer = unsafe { genitura_natal_chart_json(std::ptr::null()) };
        assert!(!pointer.is_null());
        // SAFETY: `pointer` is a valid NUL-terminated UTF-8 response owned by
        // the caller until `genitura_string_free`.
        let text = unsafe { CStr::from_ptr(pointer) }
            .to_str()
            .map(str::to_owned);
        // SAFETY: `pointer` was returned once and is freed exactly once here.
        unsafe { genitura_string_free(pointer) };
        let text = text.expect("FFI error response must be valid UTF-8");
        let value: Value = serde_json::from_str(&text)
            .unwrap_or_else(|error| panic!("FFI response is not valid JSON ({error}): {text}"));
        assert_ffi_value_shape(&value);
        value
    }

    #[test]
    fn property_ffi_arbitrary_bytes_return_valid_json() {
        assert!(call_ffi_bytes(b"abc\0def").is_none());
        check_property(
            0x5EED_0102,
            256,
            prop::collection::vec(any::<u8>(), 0..=512),
            |bytes| {
                let _ = call_ffi_bytes(&bytes);
            },
        );
    }

    #[test]
    fn property_ffi_json_like_fragments_return_valid_json() {
        let fragment = prop_oneof![
            Just("null"),
            Just("true"),
            Just("false"),
            Just("0"),
            Just("-1"),
            Just("1.5"),
            Just("{}"),
            Just("[]"),
            Just("\"text\""),
            Just("{\"schema_version\":1,"),
            Just("{\"schema_version\":2,"),
            Just("\"data_dir\":\"\","),
            Just("\"moon_theory\":\"elp2000\","),
            Just("\"moon_theory\":null,"),
            Just("\"numerical\":{\"source\":\"de440s\"},"),
            Just("\"numerical\":{\"source\":\"named\",\"file\":\"../x.octant\"},"),
            Just("\"numerical\":null,"),
            Just("\"birth\":null,"),
            Just("\"birth\":{},"),
            Just("\"options\":null,"),
            Just("\"unknown\":[1,2,3],"),
        ];
        let raw = prop::collection::vec(fragment, 0..=24).prop_map(|parts| parts.concat());
        check_property(0x5EED_0103, 256, raw, |text| {
            let _ = call_ffi_bytes(text.as_bytes()).expect("fragments contain no NUL");
        });
    }

    #[test]
    fn ffi_edge_inputs_do_not_panic_and_return_schema_version() {
        let cases: &[&[u8]] = &[
            b"",
            b"not json",
            b"[]",
            b"null",
            b"{\"schema_version\":1}",
            b"{\"schema_version\":2}",
            b"{\"schema_version\":1,\"birth\":null}",
            b"{\"schema_version\":1,\"birth\":{},\"data_dir\":null,\"moon_theory\":\"elp2000\",\"numerical\":{\"source\":\"de440s\"}}",
            b"{\"schema_version\":1,\"birth\":{},\"data_dir\":\"\",\"unknown\":true}",
            b"\xff\xfe",
        ];
        for bytes in cases {
            let value = call_ffi_bytes(bytes).expect("edge cases contain no NUL");
            assert_eq!(value["ok"].as_bool(), Some(false), "{value}");
        }

        let null = call_ffi_null();
        assert_eq!(null["ok"].as_bool(), Some(false));
        assert_eq!(null["error"]["kind"].as_str(), Some("null_pointer"));
    }
}

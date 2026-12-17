//! Property-тесты фасада `genitura` (ADR-0001 §10.1, security S-02/S-06/S-09).
//!
//! Набор детерминирован: каждый `proptest`-раннер запускается с фиксированным
//! seed (`RngSeed::Fixed`) и без записи регрессий на диск. Входы включают
//! граничные значения (`-0.0`, кратные 360°, огромные конечные `f64`,
//! полярные/околополярные широты, южное полушарие), а астрономические
//! property-тесты используют синтетический `Ephemeris` с круговыми орбитами:
//! они не зависят от `GENITURA_TEST_DATA_DIR` и вендоренных данных Octant.

#![forbid(unsafe_code)]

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
    VargaOptions, VimshottariOptions, YoginiOptions, ashtakavarga, ashtakavarga_from_signs,
    chara_dasha, gochara, gochara_with_ashtakavarga, nakshatra_position, varga_longitude,
    varga_position, varga_sign, varga_sign_with_options, vimshottari_dasha, yogini_dasha,
};
use genitura::{
    Accuracy, BarycentricState, BodyInfo, DashaSystem, EphemerisError, EphemerisInfo, HouseError,
    HouseOptions, HouseSystem, InputError, ObserverError, RangeError, ValidityWindow,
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
// 8. serde round-trip (под фичей `serde`)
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
}

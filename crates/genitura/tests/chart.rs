#![cfg(feature = "octant")]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::prelude::*;
use genitura::{EphemerisError, HouseError, HouseUndefinedReason};

const ALL_POINTS: [ChartPoint; 27] = [
    ChartPoint::Body(Body::Sun),
    ChartPoint::Body(Body::Moon),
    ChartPoint::Body(Body::Mercury),
    ChartPoint::Body(Body::Venus),
    ChartPoint::Body(Body::Mars),
    ChartPoint::Body(Body::Jupiter),
    ChartPoint::Body(Body::Saturn),
    ChartPoint::Body(Body::Uranus),
    ChartPoint::Body(Body::Neptune),
    ChartPoint::Node(Node::MeanNorth),
    ChartPoint::Node(Node::MeanSouth),
    ChartPoint::Node(Node::TrueNorth),
    ChartPoint::Node(Node::TrueSouth),
    ChartPoint::Lilith(LilithKind::Mean),
    ChartPoint::Angle(ChartAngle::Ascendant),
    ChartPoint::Angle(ChartAngle::Midheaven),
    ChartPoint::Angle(ChartAngle::Descendant),
    ChartPoint::Angle(ChartAngle::ImumCoeli),
    ChartPoint::Angle(ChartAngle::Vertex),
    ChartPoint::Angle(ChartAngle::AntiVertex),
    ChartPoint::Lot(LotKind::Fortune),
    ChartPoint::Lot(LotKind::Spirit),
    ChartPoint::Lot(LotKind::Eros),
    ChartPoint::Lot(LotKind::Victory),
    ChartPoint::Lot(LotKind::Necessity),
    ChartPoint::Lot(LotKind::Courage),
    ChartPoint::Lot(LotKind::Nemesis),
];

const ALL_EPHEMERIS_POINTS: [EphemerisPoint; 15] = [
    EphemerisPoint::Body(Body::Sun),
    EphemerisPoint::Body(Body::Moon),
    EphemerisPoint::Body(Body::Mercury),
    EphemerisPoint::Body(Body::Venus),
    EphemerisPoint::Body(Body::Mars),
    EphemerisPoint::Body(Body::Jupiter),
    EphemerisPoint::Body(Body::Saturn),
    EphemerisPoint::Body(Body::Uranus),
    EphemerisPoint::Body(Body::Neptune),
    EphemerisPoint::Body(Body::Pluto),
    EphemerisPoint::Node(Node::MeanNorth),
    EphemerisPoint::Node(Node::MeanSouth),
    EphemerisPoint::Node(Node::TrueNorth),
    EphemerisPoint::Node(Node::TrueSouth),
    EphemerisPoint::Lilith(LilithKind::Mean),
];

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-chart-test-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temporary data directory");
        let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let files = [
            (
                "vendor/octant/data/vsop87/octant/vsop87e.octant",
                "vsop87e.octant",
            ),
            (
                "vendor/octant/data/elp82b/octant/elp82b.octant",
                "elp82b.octant",
            ),
        ];
        for (source, target) in files {
            fs::copy(workspace_root.join(source), path.join(target))
                .expect("copy vendor Octant data file");
        }
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn vsop87_config_without_pluto() -> OctantConfig {
    let mut config = OctantConfig::default();
    for body in [
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ] {
        config
            .set_theory(body, PlanetTheory::Vsop87)
            .expect("VSOP87 theory is available for planet");
    }
    config
        .set_without_body(Body::Pluto)
        .expect("Pluto can be excluded");
    config.set_moon_theory(MoonTheory::Elp2000);
    config
}

fn open_vendor() -> (TempDataDir, OctantEphemeris) {
    let directory = TempDataDir::vendor_octant();
    let ephemeris =
        OctantEphemeris::open_with_config(directory.path(), &vsop87_config_without_pluto())
            .expect("open Octant with VSOP87-only configuration");
    (directory, ephemeris)
}

fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
        0.0,
    )
    .expect("observer")
}

fn birth_utc(civil_text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn greenwich_birth() -> BirthData {
    birth_utc("2000-01-01T12:00:00", 51.5, 0.0)
}

fn point_set_only(point: EphemerisPoint) -> PointSet {
    let mut set = PointSet::default_chart();
    for candidate in ALL_EPHEMERIS_POINTS {
        if candidate != point {
            set = set.without(candidate);
        }
    }
    set.with(point)
}

fn dms(degrees: i32, minutes: i32, seconds: f64) -> f64 {
    f64::from(degrees) + f64::from(minutes) / 60.0 + seconds / 3600.0
}

fn normalize_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    if remainder == 0.0 { 0.0 } else { remainder }
}

fn angular_difference_arcsec(actual: f64, expected: f64) -> f64 {
    let diff = (actual - expected + 180.0).rem_euclid(360.0) - 180.0;
    diff * 3600.0
}

fn assert_within(actual: f64, expected: f64, tolerance_arcsec: f64, context: &str) {
    let diff = angular_difference_arcsec(actual, expected).abs();
    assert!(
        diff <= tolerance_arcsec,
        "{context}: actual {actual:.10} deg, expected {expected:.10} deg, diff {diff:.4}\" > {tolerance_arcsec}\""
    );
}

fn angular_separation_deg(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    let to_vec = |lon_deg: f64, lat_deg: f64| {
        let (sin_lat, cos_lat) = lat_deg.to_radians().sin_cos();
        let (sin_lon, cos_lon) = lon_deg.to_radians().sin_cos();
        [cos_lat * cos_lon, cos_lat * sin_lon, sin_lat]
    };
    let a = to_vec(lon1, lat1);
    let b = to_vec(lon2, lat2);
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}

fn full_orb_aspects() -> AspectOptions {
    let mut options = AspectOptions::none();
    for kind in [
        AspectKind::Conjunction,
        AspectKind::Sextile,
        AspectKind::Square,
        AspectKind::Trine,
        AspectKind::Opposition,
    ] {
        options = options.with_aspect(kind, 180.0).expect("180° orb is valid");
    }
    options
}

fn aspect_kind_order(kind: AspectKind) -> u8 {
    match kind {
        AspectKind::Conjunction => 0,
        AspectKind::Sextile => 1,
        AspectKind::Square => 2,
        AspectKind::Trine => 3,
        AspectKind::Opposition => 4,
        _ => 5,
    }
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn vendor_chart_default_positions_houses_lots_and_provenance() {
    let (_directory, ephemeris) = open_vendor();
    let birth = greenwich_birth();
    let chart = NatalChart::builder(&ephemeris, &birth)
        .build()
        .expect("chart");

    assert_eq!(chart.options(), &ChartOptions::default());
    assert_eq!(chart.birth(), &birth);
    assert_eq!(chart.moment(), birth.moment());
    assert_eq!(chart.zodiac(), Zodiac::Tropical);
    assert_eq!(chart.ayanamsha(), None);
    assert!(chart.warnings().is_empty(), "{:?}", chart.warnings());
    assert_eq!(chart.positions().len(), 27);

    for point in ALL_POINTS {
        assert!(
            chart.position(point).is_some(),
            "missing position {point:?}"
        );
        assert_eq!(
            chart.positions().get(point).map(PointPosition::point),
            Some(point)
        );
    }
    let points: Vec<ChartPoint> = chart.positions().iter().map(PointPosition::point).collect();
    assert!(
        points.windows(2).all(|pair| pair[0] < pair[1]),
        "positions must be strictly canonical"
    );

    let computed_angles =
        angles(chart.moment(), chart.birth().observer(), chart.zodiac()).expect("angles");
    assert_eq!(chart.ascendant(), computed_angles.ascendant());
    assert_eq!(chart.midheaven(), computed_angles.midheaven());
    assert_eq!(
        chart
            .position(ChartPoint::Angle(ChartAngle::Ascendant))
            .expect("ascendant position")
            .longitude(),
        chart.ascendant()
    );
    assert_eq!(
        chart
            .position(ChartPoint::Angle(ChartAngle::Midheaven))
            .expect("midheaven position")
            .longitude(),
        chart.midheaven()
    );

    assert_eq!(chart.houses().system(), HouseSystem::Placidus);
    for position in chart.positions().iter() {
        assert_eq!(
            position.house(),
            chart.houses().house_of(position.longitude()),
            "house mismatch for {:?}",
            position.point()
        );
    }

    for point in [
        ChartPoint::Angle(ChartAngle::Ascendant),
        ChartPoint::Angle(ChartAngle::Midheaven),
        ChartPoint::Angle(ChartAngle::Descendant),
        ChartPoint::Angle(ChartAngle::ImumCoeli),
        ChartPoint::Angle(ChartAngle::Vertex),
        ChartPoint::Angle(ChartAngle::AntiVertex),
        ChartPoint::Lot(LotKind::Fortune),
        ChartPoint::Lot(LotKind::Spirit),
        ChartPoint::Lot(LotKind::Eros),
        ChartPoint::Lot(LotKind::Victory),
        ChartPoint::Lot(LotKind::Necessity),
        ChartPoint::Lot(LotKind::Courage),
        ChartPoint::Lot(LotKind::Nemesis),
    ] {
        let position = chart.position(point).expect("angle/lot position");
        assert_eq!(position.latitude().degrees(), 0.0, "{point:?}");
        assert_eq!(position.distance_au(), None, "{point:?}");
        assert_eq!(position.longitude_speed_deg_per_day(), None, "{point:?}");
        assert_eq!(position.motion(), None, "{point:?}");
        assert_eq!(position.origin(), PositionOrigin::Derived, "{point:?}");
    }
    assert_eq!(
        chart
            .position(ChartPoint::Body(Body::Sun))
            .expect("sun")
            .origin(),
        PositionOrigin::ApparentGeocentric
    );
    for point in [
        ChartPoint::Node(Node::MeanNorth),
        ChartPoint::Node(Node::TrueNorth),
        ChartPoint::Lilith(LilithKind::Mean),
    ] {
        assert_eq!(
            chart.position(point).expect("derived").origin(),
            PositionOrigin::Derived,
            "{point:?}"
        );
    }

    let sun_horizontal = horizontal_position(
        &ephemeris,
        chart.moment(),
        chart.birth().observer(),
        Body::Sun,
    )
    .expect("Sun horizontal position");
    assert!(
        sun_horizontal.altitude_deg() > 0.0,
        "Greenwich 2000-01-01 12:00 UTC must be day"
    );

    let ascendant = chart.ascendant().degrees();
    let sun = chart
        .position(ChartPoint::Body(Body::Sun))
        .expect("sun")
        .longitude()
        .degrees();
    let moon = chart
        .position(ChartPoint::Body(Body::Moon))
        .expect("moon")
        .longitude()
        .degrees();
    let expected_fortune = normalize_360(ascendant + moon - sun);
    let expected_spirit = normalize_360(ascendant + sun - moon);
    assert_within(
        chart.lot(LotKind::Fortune).degrees(),
        expected_fortune,
        1e-4,
        "day Fortune",
    );
    assert_within(
        chart.lot(LotKind::Spirit).degrees(),
        expected_spirit,
        1e-4,
        "day Spirit",
    );
    assert_eq!(
        chart.lot(LotKind::Fortune),
        chart
            .position(ChartPoint::Lot(LotKind::Fortune))
            .expect("Fortune position")
            .longitude()
    );
    assert_eq!(
        chart.lot(LotKind::Spirit),
        chart
            .position(ChartPoint::Lot(LotKind::Spirit))
            .expect("Spirit position")
            .longitude()
    );
    assert_within(
        normalize_360(chart.lot(LotKind::Fortune).degrees() + chart.lot(LotKind::Spirit).degrees()),
        normalize_360(2.0 * ascendant),
        1e-4,
        "Fortune + Spirit = 2 * ASC",
    );

    let provenance = chart.provenance();
    assert_eq!(provenance.engine(), ephemeris.info());
    let models = provenance.models();
    assert_eq!(models.precession(), "IAU 2006 (P03)");
    assert_eq!(models.nutation(), "IAU 2000B");
    assert_eq!(models.earth_rotation(), "IAU 2006 GMST/GAST");
    assert_eq!(models.aberration(), "special-relativistic");
    assert_eq!(models.frame_bias(), "IAU 2006");
    assert_eq!(
        models.delta_t(),
        "SMH2021-S15.2020 + IERS-EOP20-C04(1972-2026) + IANA-leap-seconds.list(2026-12-16) + SMH2016-cubic"
    );
    assert_eq!(models.tzdb(), "2026f");

    assert_send_sync::<NatalChart>();
    assert_send_sync::<BirthData>();
    let debug = format!("{chart:?}");
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("2000-01-01"));
    assert!(!debug.contains("51.5"));
    assert_eq!(chart.clone(), chart);

    // Ночная карта: формула Фортуны/Духа обращается по секте.
    let night_birth = birth_utc("2000-01-01T00:00:00", 51.5, 0.0);
    let night_chart = NatalChart::compute(&ephemeris, &night_birth, &ChartOptions::default())
        .expect("night chart");
    let night_sun_horizontal = horizontal_position(
        &ephemeris,
        night_chart.moment(),
        night_chart.birth().observer(),
        Body::Sun,
    )
    .expect("night Sun horizontal position");
    assert!(night_sun_horizontal.altitude_deg() <= 0.0);
    let night_asc = night_chart.ascendant().degrees();
    let night_sun = night_chart
        .position(ChartPoint::Body(Body::Sun))
        .expect("night sun")
        .longitude()
        .degrees();
    let night_moon = night_chart
        .position(ChartPoint::Body(Body::Moon))
        .expect("night moon")
        .longitude()
        .degrees();
    assert_within(
        night_chart.lot(LotKind::Fortune).degrees(),
        normalize_360(night_asc + night_sun - night_moon),
        1e-4,
        "night Fortune",
    );
    assert_within(
        night_chart.lot(LotKind::Spirit).degrees(),
        normalize_360(night_asc + night_moon - night_sun),
        1e-4,
        "night Spirit",
    );
}

#[test]
fn vendor_sidereal_projection_and_builder_methods() {
    let (_directory, ephemeris) = open_vendor();
    let birth = greenwich_birth();
    let tropical =
        NatalChart::compute(&ephemeris, &birth, &ChartOptions::default()).expect("tropical chart");
    let sidereal = NatalChart::builder(&ephemeris, &birth)
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .build()
        .expect("sidereal chart");

    let ayanamsha = sidereal.ayanamsha().expect("sidereal ayanamsha");
    assert_eq!(ayanamsha.model(), Ayanamsha::Lahiri);
    assert_eq!(
        ayanamsha,
        ayanamsha_value(Ayanamsha::Lahiri, sidereal.moment().tt()).expect("ayanamsha")
    );
    assert_eq!(sidereal.zodiac(), Zodiac::Sidereal(Ayanamsha::Lahiri));
    let shift = ayanamsha.degrees();
    assert_eq!(sidereal.positions().len(), tropical.positions().len());
    for tropical_position in tropical.positions().iter() {
        let sidereal_position = sidereal
            .position(tropical_position.point())
            .expect("same point in sidereal chart");
        let projected = normalize_360(
            tropical_position.longitude().degrees() - sidereal_position.longitude().degrees(),
        );
        assert_within(
            projected,
            shift,
            1e-4,
            &format!("sidereal longitude {:?}", tropical_position.point()),
        );
        assert_eq!(sidereal_position.latitude(), tropical_position.latitude());
        assert_eq!(
            sidereal_position.house(),
            sidereal.houses().house_of(sidereal_position.longitude())
        );
    }
    for index in 0..12 {
        let boundary_shift = normalize_360(
            tropical.houses().boundaries()[index].degrees()
                - sidereal.houses().boundaries()[index].degrees(),
        );
        assert_within(boundary_shift, shift, 1e-4, "sidereal boundary shift");
        let madhya_shift = normalize_360(
            tropical.houses().madhyas()[index].degrees()
                - sidereal.houses().madhyas()[index].degrees(),
        );
        assert_within(madhya_shift, shift, 1e-4, "sidereal madhya shift");
    }

    let custom_points = PointSet::default_chart()
        .without(EphemerisPoint::Node(Node::TrueSouth))
        .without(EphemerisPoint::Lilith(LilithKind::Mean));
    let options = ChartOptions::new()
        .zodiac(Zodiac::Tropical)
        .house_system(HouseSystem::WholeSign)
        .house_fallback(HouseFallback::Error)
        .points(custom_points)
        .frame(PositionFrame::ApparentGeocentric)
        .aspects(AspectOptions::none());

    let built = NatalChart::builder(&ephemeris, &birth)
        .zodiac(Zodiac::Tropical)
        .house_system(HouseSystem::WholeSign)
        .house_fallback(HouseFallback::Error)
        .points(custom_points)
        .frame(PositionFrame::ApparentGeocentric)
        .aspects(AspectOptions::none())
        .build()
        .expect("builder chart");
    assert_eq!(built.options(), &options);
    assert_eq!(built.houses().system(), HouseSystem::WholeSign);
    assert!(built.aspects().is_empty());
    assert!(built.position(ChartPoint::Node(Node::TrueSouth)).is_none());
    assert!(
        built
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .is_none()
    );
    assert_eq!(built.positions().len(), 25);

    // Asc/MC всегда из Angles, а не из границ Whole Sign.
    let whole_sign_angles =
        angles(built.moment(), built.birth().observer(), built.zodiac()).expect("angles");
    assert_eq!(built.ascendant(), whole_sign_angles.ascendant());
    assert_eq!(built.midheaven(), whole_sign_angles.midheaven());
    assert!(
        angular_difference_arcsec(
            built.ascendant().degrees(),
            built.houses().boundaries()[0].degrees()
        )
        .abs()
            > 60.0,
        "Whole Sign cusp1 must differ from ASC for Greenwich 2000"
    );

    let via_options = NatalChart::builder(&ephemeris, &birth)
        .options(
            ChartOptions::new()
                .aspects(AspectOptions::none())
                .points(point_set_only(EphemerisPoint::Body(Body::Sun))),
        )
        .build()
        .expect("options builder chart");
    assert!(via_options.aspects().is_empty());
    assert!(via_options.position(ChartPoint::Body(Body::Sun)).is_some());
    assert!(via_options.position(ChartPoint::Body(Body::Moon)).is_none());
    assert_eq!(via_options.positions().len(), 14);
}

#[test]
fn vendor_topocentric_frame_and_batch_match_single() {
    let (_directory, ephemeris) = open_vendor();
    let birth1 = greenwich_birth();
    let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00").expect("civil");
    let zone = TimeZone::Iana(TzId::new("Europe/Moscow").expect("zone"));
    let birth2 = BirthData::builder()
        .local(civil, zone)
        .observer(observer(55.7558, 37.6173))
        .build()
        .expect("Moscow birth data");

    let options = ChartOptions::default();
    let geocentric = NatalChart::compute(&ephemeris, &birth1, &options).expect("geocentric chart");
    let topocentric_options = ChartOptions::new().frame(PositionFrame::ApparentTopocentric);
    let topocentric =
        NatalChart::compute(&ephemeris, &birth1, &topocentric_options).expect("topocentric chart");

    let moon_geocentric = geocentric
        .position(ChartPoint::Body(Body::Moon))
        .expect("geocentric Moon");
    let moon_topocentric = topocentric
        .position(ChartPoint::Body(Body::Moon))
        .expect("topocentric Moon");
    assert_eq!(moon_geocentric.origin(), PositionOrigin::ApparentGeocentric);
    assert_eq!(
        moon_topocentric.origin(),
        PositionOrigin::ApparentTopocentric
    );
    let separation = angular_separation_deg(
        moon_geocentric.longitude().degrees(),
        moon_geocentric.latitude().degrees(),
        moon_topocentric.longitude().degrees(),
        moon_topocentric.latitude().degrees(),
    );
    assert!(
        (0.1..1.5).contains(&separation),
        "topocentric lunar parallax {separation}°"
    );

    // Лоты в топоцентрическом режиме считаются по топоцентрическим
    // долготам Солнца и Луны.
    let topocentric_sun = topocentric
        .position(ChartPoint::Body(Body::Sun))
        .expect("topocentric Sun")
        .longitude()
        .degrees();
    let topocentric_moon = moon_topocentric.longitude().degrees();
    let topocentric_asc = topocentric.ascendant().degrees();
    let sun_altitude = horizontal_position(
        &ephemeris,
        topocentric.moment(),
        topocentric.birth().observer(),
        Body::Sun,
    )
    .expect("Sun altitude")
    .altitude_deg();
    let (expected_fortune, expected_spirit) = if sun_altitude > 0.0 {
        (
            normalize_360(topocentric_asc + topocentric_moon - topocentric_sun),
            normalize_360(topocentric_asc + topocentric_sun - topocentric_moon),
        )
    } else {
        (
            normalize_360(topocentric_asc + topocentric_sun - topocentric_moon),
            normalize_360(topocentric_asc + topocentric_moon - topocentric_sun),
        )
    };
    assert_within(
        topocentric.lot(LotKind::Fortune).degrees(),
        expected_fortune,
        1e-4,
        "topocentric Fortune",
    );
    assert_within(
        topocentric.lot(LotKind::Spirit).degrees(),
        expected_spirit,
        1e-4,
        "topocentric Spirit",
    );

    let births = vec![birth1.clone(), birth2.clone()];
    let batch = NatalChart::batch(&ephemeris, &births, &options).expect("batch");
    assert_eq!(batch.len(), 2);
    assert_eq!(batch[0].birth(), &birth1);
    assert_eq!(batch[1].birth(), &birth2);
    assert_eq!(batch[0], geocentric);
    let single2 = NatalChart::compute(&ephemeris, &birth2, &options).expect("single chart 2");
    assert_eq!(batch[1], single2);
    assert!(
        NatalChart::batch(&ephemeris, &[], &options)
            .expect("empty batch")
            .is_empty()
    );
}

#[test]
fn vendor_unsupported_pluto_and_aspect_rules() {
    let (_directory, ephemeris) = open_vendor();
    let birth = greenwich_birth();

    let error = NatalChart::compute(
        &ephemeris,
        &birth,
        &ChartOptions::new().points(point_set_only(EphemerisPoint::Body(Body::Pluto))),
    )
    .expect_err("Pluto is unsupported in VSOP87-only configuration");
    assert!(
        matches!(
            error,
            Error::Ephemeris(EphemerisError::UnsupportedBody {
                body: Body::Pluto,
                ..
            })
        ),
        "unexpected error: {error:?}"
    );

    let none_chart = NatalChart::compute(
        &ephemeris,
        &birth,
        &ChartOptions::new()
            .points(point_set_only(EphemerisPoint::Body(Body::Sun)))
            .aspects(
                AspectOptions::none()
                    .include_angles(true)
                    .include_nodes(true)
                    .include_lots(true),
            ),
    )
    .expect("none aspects chart");
    assert!(none_chart.aspects().is_empty());

    let base_options = ChartOptions::new().aspects(full_orb_aspects());
    let base_chart =
        NatalChart::compute(&ephemeris, &birth, &base_options).expect("base aspects chart");
    assert_eq!(base_chart.aspects().len(), 225);
    let base_categories: HashSet<&str> = base_chart
        .aspects()
        .iter()
        .flat_map(|aspect| {
            [
                point_category(aspect.first()),
                point_category(aspect.second()),
            ]
        })
        .collect();
    assert!(base_categories.contains("body"));
    assert!(base_categories.contains("lilith"));
    assert!(!base_categories.contains("node"));
    assert!(!base_categories.contains("angle"));
    assert!(!base_categories.contains("lot"));

    let all_options = ChartOptions::new().aspects(
        full_orb_aspects()
            .include_angles(true)
            .include_nodes(true)
            .include_lots(true),
    );
    let all_chart =
        NatalChart::compute(&ephemeris, &birth, &all_options).expect("all aspects chart");
    assert_eq!(all_chart.aspects().len(), 1755);
    let categories: HashSet<&str> = all_chart
        .aspects()
        .iter()
        .flat_map(|aspect| {
            [
                point_category(aspect.first()),
                point_category(aspect.second()),
            ]
        })
        .collect();
    for expected in ["body", "lilith", "node", "angle", "lot"] {
        assert!(categories.contains(expected), "missing {expected}");
    }

    let mut seen = HashSet::new();
    for aspect in all_chart.aspects() {
        let first = aspect.first();
        let second = aspect.second();
        assert!(
            first < second,
            "pair must be canonical: {first:?} {second:?}"
        );
        assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
        assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
        assert!(aspect.orb_degrees() >= 0.0);
        assert!(
            (aspect.orb_degrees() - (aspect.separation_degrees() - aspect.exact_degrees()).abs())
                .abs()
                < 1e-12
        );
        let orb_limit = all_options
            .aspects_options()
            .orb_degrees(aspect.kind())
            .expect("enabled aspect");
        assert!(aspect.orb_degrees() <= orb_limit + 1e-12);
        assert!(seen.insert((first, second, aspect.kind())));
    }
    assert!(
        all_chart.aspects().windows(2).all(|pair| {
            let left = pair[0]
                .first()
                .cmp(&pair[1].first())
                .then_with(|| pair[0].second().cmp(&pair[1].second()))
                .then_with(|| {
                    aspect_kind_order(pair[0].kind()).cmp(&aspect_kind_order(pair[1].kind()))
                });
            left != std::cmp::Ordering::Greater
        }),
        "aspects must be sorted deterministically"
    );
}

fn point_category(point: ChartPoint) -> &'static str {
    match point {
        ChartPoint::Body(_) => "body",
        ChartPoint::Node(_) => "node",
        ChartPoint::Lilith(_) => "lilith",
        ChartPoint::Angle(_) => "angle",
        ChartPoint::Lot(_) => "lot",
        _ => "other",
    }
}

#[test]
fn vendor_polar_fallback_warning_and_error() {
    let (_directory, ephemeris) = open_vendor();
    let tromso = birth_utc("2000-01-01T12:00:00", 69.6492, 18.9553);

    let fallback_options = ChartOptions::new().house_fallback(HouseFallback::Porphyry);
    let chart =
        NatalChart::compute(&ephemeris, &tromso, &fallback_options).expect("polar fallback chart");
    assert_eq!(chart.houses().system(), HouseSystem::Porphyry);
    let fallback_warnings: Vec<&Warning> = chart
        .warnings()
        .iter()
        .filter(|warning| {
            matches!(
                warning,
                Warning::HouseFallback {
                    requested: HouseSystem::Placidus,
                    used: HouseSystem::Porphyry,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(fallback_warnings.len(), 1, "{:?}", chart.warnings());
    for (index, warning) in chart.warnings().iter().enumerate() {
        assert!(!chart.warnings()[index + 1..].contains(warning));
    }

    let error = NatalChart::compute(&ephemeris, &tromso, &ChartOptions::new())
        .expect_err("Placidus without fallback must fail in Tromso");
    assert!(
        matches!(
            error,
            Error::House(HouseError::UndefinedAtLatitude {
                system: HouseSystem::Placidus,
                reason: HouseUndefinedReason::Circumpolar,
                ..
            })
        ),
        "unexpected error: {error:?}"
    );

    let batch_error = NatalChart::batch(
        &ephemeris,
        &[greenwich_birth(), tromso],
        &ChartOptions::new(),
    )
    .expect_err("batch must fail without partial result");
    assert!(matches!(batch_error, Error::House(_)));
}

#[test]
fn vendor_year_2100_estimated_delta_t_warning_without_duplicates() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2100-01-01T12:00:00", 51.5, 0.0);
    let chart = NatalChart::compute(&ephemeris, &birth, &ChartOptions::new()).expect("2100 chart");

    assert!(
        chart
            .moment()
            .warnings()
            .iter()
            .any(|warning| matches!(warning, Warning::EstimatedDeltaT { .. }))
    );
    let estimated_count = chart
        .warnings()
        .iter()
        .filter(|warning| matches!(warning, Warning::EstimatedDeltaT { .. }))
        .count();
    assert_eq!(estimated_count, 1, "{:?}", chart.warnings());
    for (index, warning) in chart.warnings().iter().enumerate() {
        assert!(!chart.warnings()[index + 1..].contains(warning));
    }
    assert!(chart.warnings().iter().any(|warning| matches!(
        warning,
        Warning::EstimatedDeltaT {
            source: DeltaTSource::PolynomialModel,
            ..
        }
    )));
}

#[test]
fn real_data_greenwich_and_pluto() {
    let Some(data_dir) = std::env::var_os("GENITURA_TEST_DATA_DIR") else {
        eprintln!("skipping real-data chart test: GENITURA_TEST_DATA_DIR is not set");
        return;
    };
    let data_dir = PathBuf::from(data_dir);
    if !data_dir.is_dir() {
        eprintln!(
            "skipping real-data chart test: {} is not a directory",
            data_dir.display()
        );
        return;
    }
    let ephemeris = OctantEphemeris::open(&data_dir).expect("open OctantEphemeris");
    let birth = greenwich_birth();

    let chart = NatalChart::compute(&ephemeris, &birth, &ChartOptions::default())
        .expect("Greenwich 2000 chart");
    let sun = chart
        .position(ChartPoint::Body(Body::Sun))
        .expect("Sun position");
    let sun_diff = angular_difference_arcsec(sun.longitude().degrees(), 280.36894).abs();
    eprintln!(
        "real data: Sun={:.9}° (diff vs 280.36894° = {sun_diff:.3}\"), ASC={:.9}°, MC={:.9}°, aspects={}",
        sun.longitude().degrees(),
        chart.ascendant().degrees(),
        chart.midheaven().degrees(),
        chart.aspects().len()
    );
    assert!(sun_diff < 2.0, "Sun diff {sun_diff}\"");

    // Пример A §5.3: допуск 15″ покрывает различие DUT1/ΔT с Swiss.
    // Swiss/известные значения: геоцентрическая Луна 223.3237754384098°.
    let moon_geo = chart
        .position(ChartPoint::Body(Body::Moon))
        .expect("geocentric Moon");
    assert_within(
        moon_geo.longitude().degrees(),
        223.323_775_438_409_8,
        1.0,
        "Greenwich geocentric Moon",
    );

    assert_within(
        chart.ascendant().degrees(),
        dms(24, 17, 14.2983),
        15.0,
        "Greenwich ASC",
    );
    assert_within(
        chart.midheaven().degrees(),
        dms(279, 36, 39.9161),
        15.0,
        "Greenwich MC",
    );
    let expected_cusps = [
        dms(24, 17, 14.30),
        dms(61, 9, 42.48),
        dms(82, 1, 48.04),
        dms(99, 36, 39.92),
        dms(119, 3, 12.14),
        dms(147, 41, 14.55),
    ];
    for (index, expected) in expected_cusps.into_iter().enumerate() {
        assert_within(
            chart.houses().boundaries()[index].degrees(),
            expected,
            15.0,
            &format!("Greenwich Placidus c{}", index + 1),
        );
    }
    assert_within(
        chart.houses().boundaries()[0].degrees(),
        chart.ascendant().degrees(),
        1e-6,
        "Placidus cusp1 = ASC",
    );
    assert_within(
        chart.houses().boundaries()[9].degrees(),
        chart.midheaven().degrees(),
        1e-6,
        "Placidus cusp10 = MC",
    );

    let topocentric = NatalChart::compute(
        &ephemeris,
        &birth,
        &ChartOptions::new().frame(PositionFrame::ApparentTopocentric),
    )
    .expect("Greenwich topocentric chart");
    let moon_topo = topocentric
        .position(ChartPoint::Body(Body::Moon))
        .expect("topocentric Moon");
    assert_within(
        moon_topo.longitude().degrees(),
        223.084_836_011_722,
        1.0,
        "Greenwich topocentric Moon",
    );
    let lunar_parallax = angular_separation_deg(
        moon_geo.longitude().degrees(),
        moon_geo.latitude().degrees(),
        moon_topo.longitude().degrees(),
        moon_topo.latitude().degrees(),
    );
    eprintln!(
        "real data: Moon geocentric={:.9}° topocentric={:.9}° parallax={lunar_parallax:.6}°",
        moon_geo.longitude().degrees(),
        moon_topo.longitude().degrees()
    );
    assert!(
        (0.1..1.5).contains(&lunar_parallax),
        "lunar parallax {lunar_parallax}°"
    );

    assert!(!chart.aspects().is_empty());
    for aspect in chart.aspects() {
        eprintln!(
            "real data aspect: {:?} {:?} {:?} sep={:.6} orb={:.6}",
            aspect.first(),
            aspect.second(),
            aspect.kind(),
            aspect.separation_degrees(),
            aspect.orb_degrees()
        );
        assert!(
            aspect.orb_degrees()
                <= AspectOptions::major().orb_degrees(aspect.kind()).unwrap() + 1e-12
        );
    }
    // Известные мажорные аспекты карты 2000-01-01 12:00 UT (Swiss):
    // Sun–Moon секстиль, Sun–Saturn трин, Moon–Saturn оппозиция,
    // Moon–Uranus квадрат.
    for (first, second, kind, name) in [
        (
            Body::Sun,
            Body::Moon,
            AspectKind::Sextile,
            "Sun–Moon sextile",
        ),
        (
            Body::Sun,
            Body::Saturn,
            AspectKind::Trine,
            "Sun–Saturn trine",
        ),
        (
            Body::Moon,
            Body::Saturn,
            AspectKind::Opposition,
            "Moon–Saturn opposition",
        ),
        (
            Body::Moon,
            Body::Uranus,
            AspectKind::Square,
            "Moon–Uranus square",
        ),
    ] {
        assert!(
            chart.aspects().iter().any(|aspect| {
                aspect.first() == ChartPoint::Body(first)
                    && aspect.second() == ChartPoint::Body(second)
                    && aspect.kind() == kind
            }),
            "missing known aspect {name}"
        );
    }

    let all_bodies = NatalChart::compute(
        &ephemeris,
        &birth,
        &ChartOptions::new().points(PointSet::all_bodies()),
    )
    .expect("all bodies with Pluto");
    assert_eq!(all_bodies.positions().len(), 23);
    let pluto = all_bodies
        .position(ChartPoint::Body(Body::Pluto))
        .expect("Pluto position");
    assert!((0.0..360.0).contains(&pluto.longitude().degrees()));
    assert_eq!(pluto.origin(), PositionOrigin::ApparentGeocentric);
    assert!(pluto.distance_au().is_some_and(f64::is_finite));
    assert!(pluto.motion().is_some());
    eprintln!(
        "real data: Pluto={:.9}° distance={:.9} AU",
        pluto.longitude().degrees(),
        pluto.distance_au().unwrap_or(f64::NAN)
    );
}

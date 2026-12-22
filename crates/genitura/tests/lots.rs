//! Интеграционные тесты семи герметических жребиев (Павел Александринский,
//! `docs/conventions/astronomy.md` §6.5) в натальной карте и прогнозных
//! представлениях.
//!
//! Тесты используют только вендоренные данные Octant, скопированные во
//! временный каталог (`vsop87e.octant`, `elp82b.octant`), и не зависят от
//! `GENITURA_TEST_DATA_DIR`/`local-data`.

#![cfg(feature = "octant")]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::prelude::*;

const ALL_LOTS: [LotKind; 7] = [
    LotKind::Fortune,
    LotKind::Spirit,
    LotKind::Eros,
    LotKind::Victory,
    LotKind::Necessity,
    LotKind::Courage,
    LotKind::Nemesis,
];

const CLASSICAL_BODIES: [Body; 7] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
];

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-lots-test-{}-{id}", std::process::id()));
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

fn normalize_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    if remainder == 0.0 { 0.0 } else { remainder }
}

fn angular_difference_deg(actual: f64, expected: f64) -> f64 {
    (actual - expected + 180.0).rem_euclid(360.0) - 180.0
}

fn assert_angle_close(actual: f64, expected: f64, context: &str) {
    let diff = angular_difference_deg(actual, expected).abs();
    assert!(
        diff < 1e-8,
        "{context}: actual {actual:.12}°, expected {expected:.12}°, diff {diff:.3e}°"
    );
}

fn body_longitude(chart: &NatalChart, body: Body) -> f64 {
    chart
        .position(ChartPoint::Body(body))
        .unwrap_or_else(|| panic!("missing body position {body:?}"))
        .longitude()
        .degrees()
}

fn expected_lots(chart: &NatalChart, is_day: bool) -> [(LotKind, f64); 7] {
    let asc = chart.ascendant().degrees();
    let sun = body_longitude(chart, Body::Sun);
    let moon = body_longitude(chart, Body::Moon);
    let mercury = body_longitude(chart, Body::Mercury);
    let venus = body_longitude(chart, Body::Venus);
    let mars = body_longitude(chart, Body::Mars);
    let jupiter = body_longitude(chart, Body::Jupiter);
    let saturn = body_longitude(chart, Body::Saturn);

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
    [
        (LotKind::Fortune, normalize_360(fortune)),
        (LotKind::Spirit, normalize_360(spirit)),
        (LotKind::Eros, normalize_360(eros)),
        (LotKind::Victory, normalize_360(victory)),
        (LotKind::Necessity, normalize_360(necessity)),
        (LotKind::Courage, normalize_360(courage)),
        (LotKind::Nemesis, normalize_360(nemesis)),
    ]
}

fn sun_is_day(ephemeris: &OctantEphemeris, chart: &NatalChart) -> bool {
    horizontal_position(
        ephemeris,
        chart.moment(),
        chart.birth().observer(),
        Body::Sun,
    )
    .expect("Sun horizontal position")
    .altitude_deg()
        > 0.0
}

fn verify_all_lots(chart: &NatalChart, ephemeris: &OctantEphemeris, expect_day: bool) {
    assert_eq!(
        sun_is_day(ephemeris, chart),
        expect_day,
        "unexpected sect for {:?}",
        chart.moment()
    );
    for (lot, expected) in expected_lots(chart, expect_day) {
        let point = ChartPoint::Lot(lot);
        let position = chart
            .position(point)
            .unwrap_or_else(|| panic!("missing lot position {lot:?}"));
        assert_eq!(position.point(), point);
        assert_eq!(chart.lot(lot), position.longitude(), "{lot:?}");
        assert_eq!(position.latitude().degrees(), 0.0, "{lot:?}");
        assert_eq!(position.origin(), PositionOrigin::Derived, "{lot:?}");
        assert_eq!(position.distance_au(), None, "{lot:?}");
        assert_eq!(position.longitude_speed_deg_per_day(), None, "{lot:?}");
        assert_eq!(position.motion(), None, "{lot:?}");
        assert_eq!(
            position.house(),
            chart.houses().house_of(position.longitude()),
            "{lot:?}"
        );
        assert_angle_close(
            position.longitude().degrees(),
            expected,
            &format!("{lot:?} formula"),
        );
    }

    let asc = chart.ascendant().degrees();
    let fortune = chart.lot(LotKind::Fortune).degrees();
    let spirit = chart.lot(LotKind::Spirit).degrees();
    assert_angle_close(
        normalize_360(fortune + spirit),
        normalize_360(2.0 * asc),
        "Fortune + Spirit = 2 * ASC",
    );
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

#[test]
fn day_chart_has_seven_hermetic_lots_with_formulas() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let chart = NatalChart::builder(&ephemeris, &birth)
        .aspects(AspectOptions::none())
        .build()
        .expect("day chart");

    // 9 тел + 4 узла + Mean Lilith + 6 углов + 7 жребиев.
    assert_eq!(chart.positions().len(), 27);
    verify_all_lots(&chart, &ephemeris, true);

    for lot in ALL_LOTS {
        assert!(
            chart.positions().get(ChartPoint::Lot(lot)).is_some(),
            "missing {lot:?} in positions"
        );
    }
    let points: Vec<ChartPoint> = chart.positions().iter().map(PointPosition::point).collect();
    assert!(points.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn night_chart_reverses_sect_formulas_for_all_seven_lots() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T00:00:00", 51.5, 0.0);
    let chart = NatalChart::builder(&ephemeris, &birth)
        .aspects(AspectOptions::none())
        .build()
        .expect("night chart");

    verify_all_lots(&chart, &ephemeris, false);

    // Ночью Fortune = ASC + Sun − Moon, Spirit = ASC + Moon − Sun.
    let asc = chart.ascendant().degrees();
    let sun = body_longitude(&chart, Body::Sun);
    let moon = body_longitude(&chart, Body::Moon);
    assert_angle_close(
        chart.lot(LotKind::Fortune).degrees(),
        normalize_360(asc + sun - moon),
        "night Fortune",
    );
    assert_angle_close(
        chart.lot(LotKind::Spirit).degrees(),
        normalize_360(asc + moon - sun),
        "night Spirit",
    );
}

#[test]
fn sidereal_and_draconic_lots_are_projected_by_zodiac_offset() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let tropical = NatalChart::builder(&ephemeris, &birth)
        .aspects(AspectOptions::none())
        .build()
        .expect("tropical chart");
    verify_all_lots(&tropical, &ephemeris, true);

    let zodiacs = [
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::MeanNorth),
        Zodiac::Draconic(DraconicNode::TrueNorth),
    ];
    for zodiac in zodiacs {
        let chart = NatalChart::builder(&ephemeris, &birth)
            .zodiac(zodiac)
            .aspects(AspectOptions::none())
            .build()
            .expect("projected chart");
        verify_all_lots(&chart, &ephemeris, true);
        let offset = chart
            .zodiac_offset_degrees()
            .unwrap_or_else(|| panic!("missing zodiac offset for {zodiac:?}"));
        if let Zodiac::Sidereal(_) = zodiac {
            let ayanamsha = chart.ayanamsha().expect("sidereal ayanamsha");
            assert!((ayanamsha.degrees() - offset).abs() < 1e-12);
        }
        for lot in ALL_LOTS {
            assert_angle_close(
                chart.lot(lot).degrees(),
                normalize_360(tropical.lot(lot).degrees() - offset),
                &format!("{lot:?} in {zodiac:?}"),
            );
        }
    }
}

#[test]
fn lots_are_computed_independently_when_bodies_are_missing_from_point_set() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let full = NatalChart::builder(&ephemeris, &birth)
        .aspects(AspectOptions::none())
        .build()
        .expect("full chart");
    verify_all_lots(&full, &ephemeris, true);

    // Убираем из PointSet все тела, узлы и Лилит: остаются только углы и
    // жребии, которым недостающие долготы тел вычисляются отдельно.
    let mut empty_points = PointSet::default_chart();
    for body in [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ] {
        empty_points = empty_points.without(EphemerisPoint::Body(body));
    }
    for node in [
        Node::MeanNorth,
        Node::MeanSouth,
        Node::TrueNorth,
        Node::TrueSouth,
    ] {
        empty_points = empty_points.without(EphemerisPoint::Node(node));
    }
    empty_points = empty_points.without(EphemerisPoint::Lilith(LilithKind::Mean));
    let empty = NatalChart::builder(&ephemeris, &birth)
        .points(empty_points)
        .aspects(AspectOptions::none())
        .build()
        .expect("chart without PointSet points");
    assert_eq!(empty.positions().len(), 13);
    for point in empty.positions().iter().map(PointPosition::point) {
        assert!(
            matches!(point, ChartPoint::Angle(_) | ChartPoint::Lot(_)),
            "unexpected point {point:?}"
        );
    }
    for body in CLASSICAL_BODIES {
        assert!(
            empty.position(ChartPoint::Body(body)).is_none(),
            "unexpected body {body:?}"
        );
        assert!(full.position(ChartPoint::Body(body)).is_some());
    }
    for lot in ALL_LOTS {
        let point = ChartPoint::Lot(lot);
        let position = empty
            .position(point)
            .unwrap_or_else(|| panic!("missing {lot:?} without bodies"));
        assert_eq!(
            position.longitude(),
            full.position(point).expect("full lot").longitude(),
            "{lot:?} must be computed in the same frame/zodiac"
        );
        assert_eq!(position.latitude().degrees(), 0.0);
        assert_eq!(position.origin(), PositionOrigin::Derived);
    }
}

#[test]
fn include_lots_enables_aspects_to_every_hermetic_lot() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);

    let without_lots = NatalChart::builder(&ephemeris, &birth)
        .aspects(full_orb_aspects())
        .build()
        .expect("chart without lot aspects");
    assert!(without_lots.aspects().iter().all(|aspect| !matches!(
        aspect.first(),
        ChartPoint::Lot(_)
    ) && !matches!(
        aspect.second(),
        ChartPoint::Lot(_)
    )));

    let with_lots = NatalChart::builder(&ephemeris, &birth)
        .aspects(full_orb_aspects().include_lots(true))
        .build()
        .expect("chart with lot aspects");
    assert!(with_lots.aspects().len() > without_lots.aspects().len());
    for lot in ALL_LOTS {
        let point = ChartPoint::Lot(lot);
        assert!(
            with_lots
                .aspects()
                .iter()
                .any(|aspect| aspect.first() == point || aspect.second() == point),
            "no aspects to {lot:?}"
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn natal_chart_serde_roundtrip_accepts_all_seven_lots_and_rejects_missing_lot() {
    use serde_json::json;

    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let chart = NatalChart::builder(&ephemeris, &birth)
        .aspects(AspectOptions::none())
        .build()
        .expect("day chart");
    assert_eq!(chart.positions().len(), 27);

    let text = serde_json::to_string(&chart).expect("serialize NatalChart");
    let restored: NatalChart = serde_json::from_str(&text).expect("deserialize NatalChart");
    assert_eq!(restored, chart);
    for lot in ALL_LOTS {
        assert_eq!(restored.lot(lot), chart.lot(lot), "{lot:?}");
    }

    let base = serde_json::to_value(&chart).expect("chart value");
    let nemesis = serde_json::to_value(ChartPoint::Lot(LotKind::Nemesis)).expect("lot point");
    let nemesis_index = base["positions"]
        .as_array()
        .expect("positions array")
        .iter()
        .position(|position| position["point"] == nemesis)
        .expect("Nemesis position present");
    let mut missing = base.clone();
    missing["positions"]
        .as_array_mut()
        .expect("positions array")
        .remove(nemesis_index);
    assert!(
        serde_json::from_value::<NatalChart>(missing).is_err(),
        "missing Nemesis lot must be rejected"
    );

    let eros = serde_json::to_value(ChartPoint::Lot(LotKind::Eros)).expect("lot point");
    let eros_index = base["positions"]
        .as_array()
        .expect("positions array")
        .iter()
        .position(|position| position["point"] == eros)
        .expect("Eros position present");
    let mut bad_latitude = base.clone();
    bad_latitude["positions"][eros_index]["latitude"] = json!(1.0);
    assert!(
        serde_json::from_value::<NatalChart>(bad_latitude).is_err(),
        "lot with non-zero latitude must be rejected"
    );
    let mut bad_origin = base;
    bad_origin["positions"][eros_index]["origin"] = json!("ApparentGeocentric");
    assert!(
        serde_json::from_value::<NatalChart>(bad_origin).is_err(),
        "lot with non-derived origin must be rejected"
    );
}

#[cfg(feature = "serde")]
#[test]
fn predictive_chart_serde_accepts_natal_chart_with_seven_lots_and_high_aspect_counts() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let points = PointSet::default_chart()
        .with(EphemerisPoint::Lilith(LilithKind::True))
        .with(EphemerisPoint::Selena);
    let natal = NatalChart::builder(&ephemeris, &birth)
        .points(points)
        .aspects(AspectOptions::none())
        .build()
        .expect("natal with nodes, both Lilith and Selena");
    // 9 тел + 4 узла + 2 Лилит + Селена + 6 углов + 7 жребиев.
    assert_eq!(natal.positions().len(), 29);

    let transit_moment = {
        let civil = CivilDateTime::parse_iso("2024-01-01T00:00:00").expect("transit civil");
        Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default())
            .expect("transit moment")
    };
    let transit_options = TransitOptions::new().points(points).aspects(
        full_orb_aspects()
            .include_lots(true)
            .include_angles(true)
            .include_nodes(true),
    );
    let transit = transit_chart(&ephemeris, &natal, &transit_moment, None, &transit_options)
        .expect("transit chart");
    assert_eq!(transit.positions().len(), 16);
    // 16 транзитных точек × 29 натальных позиций × 5 мажорных аспектов.
    let expected_transit_aspects = 16 * 29 * 5;
    assert_eq!(transit.aspects().len(), expected_transit_aspects);
    assert!(expected_transit_aspects > 17 * 25 * 5);
    let transit_text = serde_json::to_string(&transit).expect("serialize TransitChart");
    let restored_transit: TransitChart =
        serde_json::from_str(&transit_text).expect("deserialize TransitChart");
    assert_eq!(restored_transit, transit);

    let target_jd = natal.moment().utc().to_jd() + 10.0 * 365.25;
    let target = JulianDate::<Utc>::from_jd(target_jd).expect("directed target");
    let directed_options = SolarArcOptions::new().aspects(
        full_orb_aspects()
            .include_lots(true)
            .include_angles(true)
            .include_nodes(true),
    );
    let directed = solar_arc_directions(&natal, &ephemeris, target, &directed_options)
        .expect("directed chart");
    assert_eq!(directed.positions().len(), 29);
    let expected_directed_aspects = 29 * 28 / 2 * 5;
    assert_eq!(directed.aspects().len(), expected_directed_aspects);
    assert!(expected_directed_aspects > 25 * 24 / 2 * 5);
    for lot in ALL_LOTS {
        assert!(
            directed.position(ChartPoint::Lot(lot)).is_some(),
            "missing directed {lot:?}"
        );
    }
    let directed_text = serde_json::to_string(&directed).expect("serialize DirectedChart");
    let restored_directed: DirectedChart =
        serde_json::from_str(&directed_text).expect("deserialize DirectedChart");
    assert_eq!(restored_directed, directed);
}

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura_astro::apparent_position;
use genitura_chart::{
    BirthData, ChartOptions, NatalChart, angles as chart_angles, ayanamsha_value,
    houses as chart_houses,
};
use genitura_core::{
    AspectKind, AspectOptions, Ayanamsha, Body, ChartAngle, ChartPoint, EclipticLongitude,
    EphemerisError, Error, GeographicLatitude, GeographicLongitude, HouseOptions, JulianDate,
    LilithKind, Motion, Node, Observer, PointSet, PositionFrame, RangeError, Sign, TimeError, Utc,
    Zodiac,
};
use genitura_octant::{MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory};
use genitura_predictive::{
    ApplyingState, ProgressedAngles, ProgressionOptions, ProgressionYearLength, ReturnKind,
    ReturnOptions, SolarArcOptions, TROPICAL_PROGRESSION_YEAR_DAYS, TransitOptions, lunar_return,
    secondary_progressions, secondary_progressions_at, solar_arc_directions,
    solar_arc_directions_at, solar_return, solar_return_after, transit_chart,
};
use genitura_time::{
    AmbiguityPolicy, CivilDateTime, Moment, TimeZone, civil_from_julian_date,
    julian_date_from_civil,
};

const ALL_ASPECT_KINDS: [AspectKind; 5] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
];

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-predictive-test-{}-{id}",
            std::process::id()
        ));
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

fn moment_utc(civil_text: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn birth_utc(civil_text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn build_natal(
    ephemeris: &OctantEphemeris,
    civil_text: &str,
    latitude_deg: f64,
    longitude_deg: f64,
    options: ChartOptions,
) -> NatalChart {
    let birth = birth_utc(civil_text, latitude_deg, longitude_deg);
    NatalChart::compute(ephemeris, &birth, &options).expect("natal chart")
}

fn normalize_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    if remainder == 0.0 { 0.0 } else { remainder }
}

fn angular_difference_arcsec(actual: f64, expected: f64) -> f64 {
    let diff = (actual - expected + 180.0).rem_euclid(360.0) - 180.0;
    diff * 3600.0
}

fn assert_within_arcsec(actual: f64, expected: f64, tolerance_arcsec: f64, context: &str) {
    let diff = angular_difference_arcsec(actual, expected).abs();
    assert!(
        diff <= tolerance_arcsec,
        "{context}: actual {actual:.10}°, expected {expected:.10}°, diff {diff:.4}\" > {tolerance_arcsec}\""
    );
}

fn assert_close(actual: f64, expected: f64, tolerance: f64, context: &str) {
    let diff = (actual - expected).abs();
    assert!(
        diff <= tolerance,
        "{context}: actual {actual:.15}, expected {expected:.15}, diff {diff:.3e} > {tolerance:.3e}"
    );
}

fn shortest_separation(first_deg: f64, second_deg: f64) -> f64 {
    let difference = (first_deg - second_deg).abs();
    difference.min(360.0 - difference).clamp(0.0, 180.0)
}

fn point_included(point: ChartPoint, options: &AspectOptions) -> bool {
    match point {
        ChartPoint::Body(_) | ChartPoint::Lilith(_) => true,
        ChartPoint::Node(_) => options.includes_nodes(),
        ChartPoint::Lot(_) => options.includes_lots(),
        ChartPoint::Angle(_) => options.includes_angles(),
        _ => false,
    }
}

fn kind_order(kind: AspectKind) -> u8 {
    match kind {
        AspectKind::Conjunction => 0,
        AspectKind::Sextile => 1,
        AspectKind::Square => 2,
        AspectKind::Trine => 3,
        AspectKind::Opposition => 4,
        _ => u8::MAX,
    }
}

#[test]
fn transit_chart_matches_apparent_positions_and_manual_aspects() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let transit_moment = moment_utc("2000-01-01T12:00:00");
    let options = TransitOptions::default();
    let chart =
        transit_chart(&ephemeris, &natal, &transit_moment, None, &options).expect("transit chart");

    assert_eq!(chart.moment(), &transit_moment);
    assert_eq!(chart.zodiac(), Zodiac::Tropical);
    assert_eq!(chart.frame(), PositionFrame::ApparentGeocentric);
    assert!(chart.ayanamsha().is_none());
    assert_eq!(chart.positions().len(), 9);

    for position in chart.positions() {
        let ChartPoint::Body(body) = position.point() else {
            panic!("default transit points are bodies only");
        };
        let expected =
            apparent_position(&ephemeris, &transit_moment, None, body).expect("apparent position");
        assert_close(
            position.longitude().degrees(),
            expected.longitude().degrees(),
            1e-12,
            "transit longitude",
        );
        assert_close(
            position.latitude().degrees(),
            expected.latitude().degrees(),
            1e-12,
            "transit latitude",
        );
        assert_close(
            position.distance_au().expect("distance"),
            expected.distance_au(),
            1e-12,
            "transit distance",
        );
        assert_close(
            position.longitude_speed_deg_per_day().expect("speed"),
            expected.longitude_speed_deg_per_day(),
            1e-12,
            "transit speed",
        );
        assert_eq!(position.motion(), Some(expected.motion()));
    }

    // Ручной пересчёт аспектов по натальным позициям (правила NatalChart).
    let aspects_options = options.get_aspects();
    let natal_participants: Vec<_> = natal
        .positions()
        .iter()
        .filter(|position| point_included(position.point(), aspects_options))
        .collect();
    // По умолчанию NatalChart включает тела и Лилит (без узлов/жребоев/углов).
    assert!(natal_participants.iter().all(|position| matches!(
        position.point(),
        ChartPoint::Body(_) | ChartPoint::Lilith(_)
    )));
    assert!(
        natal_participants
            .iter()
            .any(|position| position.point() == ChartPoint::Lilith(LilithKind::Mean))
    );

    let mut expected_count = 0usize;
    for transit in chart.positions() {
        for natal_position in &natal_participants {
            let separation = shortest_separation(
                transit.longitude().degrees(),
                natal_position.longitude().degrees(),
            );
            for kind in ALL_ASPECT_KINDS {
                let Some(orb_limit) = aspects_options.orb_degrees(kind) else {
                    continue;
                };
                if (separation - kind.exact_degrees()).abs() <= orb_limit + 1e-12 {
                    expected_count += 1;
                }
            }
        }
    }
    assert_eq!(chart.aspects().len(), expected_count);
    assert!(!chart.aspects().is_empty());

    for aspect in chart.aspects() {
        let transit = chart
            .position(aspect.transit_point())
            .expect("transit position");
        let natal_position = natal
            .position(aspect.natal_point())
            .expect("natal position");
        let separation = shortest_separation(
            transit.longitude().degrees(),
            natal_position.longitude().degrees(),
        );
        assert!((aspect.separation_degrees() - separation).abs() < 1e-12);
        assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
        assert!((aspect.orb_degrees() - (separation - aspect.exact_degrees()).abs()).abs() < 1e-12);
        let orb_limit = aspects_options
            .orb_degrees(aspect.kind())
            .expect("aspect kind enabled");
        assert!(aspect.orb_degrees() <= orb_limit + 1e-12);
        assert!(matches!(
            aspect.applying(),
            ApplyingState::Applying | ApplyingState::Separating
        ));
    }
    for pair in chart.aspects().windows(2) {
        let left = (
            pair[0].transit_point(),
            pair[0].natal_point(),
            kind_order(pair[0].kind()),
        );
        let right = (
            pair[1].transit_point(),
            pair[1].natal_point(),
            kind_order(pair[1].kind()),
        );
        assert!(
            left <= right,
            "transit aspects must be deterministically sorted"
        );
    }
}

#[test]
fn transit_chart_options_include_angles_lots_nodes_and_none() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let transit_moment = moment_utc("2000-01-01T12:00:00");

    let none_aspects = TransitOptions::default().aspects(AspectOptions::none());
    let chart = transit_chart(&ephemeris, &natal, &transit_moment, None, &none_aspects)
        .expect("transit without aspects");
    assert!(chart.aspects().is_empty());
    assert_eq!(chart.positions().len(), 9);

    let all_aspects = AspectOptions::major()
        .include_angles(true)
        .include_lots(true)
        .include_nodes(true);
    let options = TransitOptions::default().aspects(all_aspects);
    let chart =
        transit_chart(&ephemeris, &natal, &transit_moment, None, &options).expect("all aspects");
    assert!(chart.aspects().iter().any(|aspect| matches!(
        aspect.natal_point(),
        ChartPoint::Angle(ChartAngle::Ascendant)
    )));
    assert!(
        chart
            .aspects()
            .iter()
            .any(|aspect| matches!(aspect.natal_point(), ChartPoint::Lot(_)))
    );
    assert!(
        chart
            .aspects()
            .iter()
            .any(|aspect| matches!(aspect.natal_point(), ChartPoint::Node(_)))
    );

    // Явный набор транзитных точек с узлами и Лилит.
    let points = PointSet::default_chart();
    let options = TransitOptions::default()
        .points(points)
        .aspects(AspectOptions::none());
    let chart = transit_chart(&ephemeris, &natal, &transit_moment, None, &options)
        .expect("transit with nodes and lilith");
    assert!(chart.position(ChartPoint::Body(Body::Sun)).is_some());
    assert!(chart.position(ChartPoint::Node(Node::TrueNorth)).is_some());
    assert!(
        chart
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .is_some()
    );
    let node_position = chart
        .position(ChartPoint::Node(Node::TrueNorth))
        .expect("node");
    assert!(node_position.longitude_speed_deg_per_day().is_some());
    assert!(node_position.motion().is_some());
}

#[test]
fn transit_chart_sidereal_retrograde_and_frames() {
    let (_dir, ephemeris) = open_vendor();
    let transit_moment = moment_utc("2000-01-01T12:00:00");

    // Сидерическая натальная карта: транзит проецируется айанамшей на
    // транзитный момент.
    let sidereal_options = ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri));
    let natal_sidereal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        sidereal_options,
    );
    let chart = transit_chart(
        &ephemeris,
        &natal_sidereal,
        &transit_moment,
        None,
        &TransitOptions::default(),
    )
    .expect("sidereal transit");
    assert_eq!(chart.zodiac(), Zodiac::Sidereal(Ayanamsha::Lahiri));
    let ayanamsha = ayanamsha_value(Ayanamsha::Lahiri, transit_moment.tt()).expect("ayanamsha");
    assert_eq!(
        chart.ayanamsha().map(|value| value.model()),
        Some(Ayanamsha::Lahiri)
    );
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
        let tropical = apparent_position(&ephemeris, &transit_moment, None, body)
            .expect("apparent")
            .longitude()
            .degrees();
        let expected = normalize_360(tropical - ayanamsha.degrees());
        let actual = chart
            .position(ChartPoint::Body(body))
            .expect("transit body")
            .longitude()
            .degrees();
        assert_within_arcsec(actual, expected, 1e-9, "sidereal transit projection");
    }

    // Ретроградный транзит: Сатурн 2000-01-01 ретрограден.
    let tropical_natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let chart = transit_chart(
        &ephemeris,
        &tropical_natal,
        &transit_moment,
        None,
        &TransitOptions::default(),
    )
    .expect("retrograde transit");
    let saturn = chart
        .position(ChartPoint::Body(Body::Saturn))
        .expect("Saturn");
    assert_eq!(saturn.motion(), Some(Motion::Retrograde));
    assert!(saturn.longitude_speed_deg_per_day().expect("speed") < 0.0);

    // Топоцентрический явный наблюдатель.
    let natal_observer = observer(51.5, 0.0);
    let other_observer = observer(40.7128, -74.006);
    let options = TransitOptions::default().frame(PositionFrame::ApparentTopocentric);
    let chart = transit_chart(
        &ephemeris,
        &tropical_natal,
        &transit_moment,
        Some(&other_observer),
        &options,
    )
    .expect("topocentric transit");
    assert_eq!(chart.frame(), PositionFrame::ApparentTopocentric);
    let expected_moon = apparent_position(
        &ephemeris,
        &transit_moment,
        Some(&other_observer),
        Body::Moon,
    )
    .expect("topocentric moon");
    let actual_moon = chart.position(ChartPoint::Body(Body::Moon)).expect("Moon");
    assert_close(
        actual_moon.longitude().degrees(),
        expected_moon.longitude().degrees(),
        1e-12,
        "topocentric transit moon longitude",
    );
    assert_close(
        actual_moon.latitude().degrees(),
        expected_moon.latitude().degrees(),
        1e-12,
        "topocentric transit moon latitude",
    );

    // Без явного наблюдателя топоцентрика использует наблюдателя натальной
    // карты; при этом фрейм по умолчанию наследуется от натальной карты.
    let topocentric_natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().frame(PositionFrame::ApparentTopocentric),
    );
    let chart = transit_chart(
        &ephemeris,
        &topocentric_natal,
        &transit_moment,
        None,
        &TransitOptions::default(),
    )
    .expect("inherited topocentric transit");
    assert_eq!(chart.frame(), PositionFrame::ApparentTopocentric);
    let expected_moon = apparent_position(
        &ephemeris,
        &transit_moment,
        Some(&natal_observer),
        Body::Moon,
    )
    .expect("natal-observer topocentric moon");
    assert_close(
        chart
            .position(ChartPoint::Body(Body::Moon))
            .expect("Moon")
            .longitude()
            .degrees(),
        expected_moon.longitude().degrees(),
        1e-12,
        "inherited topocentric transit moon longitude",
    );
}

#[test]
fn secondary_progressions_formula_positions_and_angles() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );

    // target = birth + 30 тропических лет -> progressed = birth + 30 суток.
    let birth_jd = natal.moment().utc().to_jd();
    let target_jd = birth_jd + 30.0 * TROPICAL_PROGRESSION_YEAR_DAYS;
    let target = JulianDate::<Utc>::from_jd(target_jd).expect("target");
    let options = ProgressionOptions::default();
    let chart = secondary_progressions(&natal, &ephemeris, target, &options).expect("progression");

    assert!((chart.age_years() - 30.0).abs() < 1e-10);
    assert!((chart.moment().utc().to_jd() - (birth_jd + 30.0)).abs() < 1e-9);
    assert_eq!(chart.zodiac(), Zodiac::Tropical);
    assert_eq!(chart.frame(), PositionFrame::ApparentGeocentric);
    assert!(chart.ayanamsha().is_none());
    assert!(chart.angles().is_none());
    assert!(chart.houses().is_none());
    assert_eq!(chart.angles_mode(), ProgressedAngles::None);
    assert_eq!(chart.positions().len(), 9);

    for position in chart.positions() {
        let ChartPoint::Body(body) = position.point() else {
            panic!("default progression points are bodies only");
        };
        let expected = apparent_position(&ephemeris, chart.moment(), None, body)
            .expect("apparent at progressed moment");
        assert_close(
            position.longitude().degrees(),
            expected.longitude().degrees(),
            1e-12,
            "progressed longitude",
        );
        assert_close(
            position.latitude().degrees(),
            expected.latitude().degrees(),
            1e-12,
            "progressed latitude",
        );
        assert_close(
            position.distance_au().expect("distance"),
            expected.distance_au(),
            1e-12,
            "progressed distance",
        );
        assert_close(
            position.longitude_speed_deg_per_day().expect("speed"),
            expected.longitude_speed_deg_per_day(),
            1e-12,
            "progressed speed",
        );
        assert_eq!(position.motion(), Some(expected.motion()));
    }

    // `_at` эквивалентен варианту с JulianDate<Utc>.
    let target_moment = moment_utc("2020-06-15T12:00:00");
    let at_chart = secondary_progressions_at(&natal, &ephemeris, &target_moment, &options)
        .expect("progression at moment");
    let utc_chart = secondary_progressions(&natal, &ephemeris, target_moment.utc(), &options)
        .expect("progression by utc");
    assert_eq!(at_chart, utc_chart);

    // Юлианский год: age = delta / 365.25.
    let julian_options = ProgressionOptions::default().year_length(ProgressionYearLength::Julian);
    let julian_target = JulianDate::<Utc>::from_jd(birth_jd + 365.25).expect("target");
    let julian_chart = secondary_progressions(&natal, &ephemeris, julian_target, &julian_options)
        .expect("julian progression");
    assert!((julian_chart.age_years() - 1.0).abs() < 1e-10);
    assert!((julian_chart.moment().utc().to_jd() - (birth_jd + 1.0)).abs() < 1e-9);

    // Солнечная дуга для углов.
    let solar_arc_options = ProgressionOptions::default().angles(ProgressedAngles::SolarArc);
    let arc_chart = secondary_progressions(&natal, &ephemeris, target, &solar_arc_options)
        .expect("solar arc angles");
    let natal_sun = natal
        .position(ChartPoint::Body(Body::Sun))
        .expect("natal Sun")
        .longitude()
        .degrees();
    let progressed_sun = apparent_position(&ephemeris, arc_chart.moment(), None, Body::Sun)
        .expect("progressed Sun")
        .longitude()
        .degrees();
    let expected_arc = normalize_360(progressed_sun - natal_sun);
    let angles = arc_chart.angles().expect("solar arc angles");
    assert_within_arcsec(
        angles.ascendant().degrees(),
        natal.ascendant().degrees() + expected_arc,
        1e-6,
        "solar arc ASC",
    );
    assert_within_arcsec(
        angles.midheaven().degrees(),
        natal.midheaven().degrees() + expected_arc,
        1e-6,
        "solar arc MC",
    );
    assert!(arc_chart.houses().is_none());

    // Найбодова мера.
    let naibod_options = ProgressionOptions::default().angles(ProgressedAngles::Naibod);
    let naibod_chart =
        secondary_progressions(&natal, &ephemeris, target, &naibod_options).expect("naibod angles");
    let shift = 0.9856 * naibod_chart.age_years();
    let angles = naibod_chart.angles().expect("naibod angles");
    assert_within_arcsec(
        angles.midheaven().degrees(),
        natal.midheaven().degrees() + shift,
        1e-6,
        "naibod MC",
    );
    assert_within_arcsec(
        angles.ascendant().degrees(),
        natal.ascendant().degrees() + shift,
        1e-6,
        "naibod ASC",
    );
    assert!(naibod_chart.houses().is_none());

    // Ежедневные дома на прогрессированный момент на месте рождения.
    let daily_options = ProgressionOptions::default().angles(ProgressedAngles::DailyHouses);
    let daily_chart =
        secondary_progressions(&natal, &ephemeris, target, &daily_options).expect("daily houses");
    let expected_angles = chart_angles(
        daily_chart.moment(),
        natal.birth().observer(),
        natal.zodiac(),
    )
    .expect("daily angles");
    let angles = daily_chart.angles().expect("daily angles");
    assert_eq!(angles.ascendant(), expected_angles.ascendant());
    assert_eq!(angles.midheaven(), expected_angles.midheaven());
    let expected_houses = chart_houses(
        daily_chart.moment(),
        natal.birth().observer(),
        natal.zodiac(),
        &HouseOptions {
            system: natal.options().get_house_system(),
            fallback: natal.options().get_house_fallback(),
        },
    )
    .expect("daily houses")
    .value;
    assert_eq!(daily_chart.houses(), Some(&expected_houses));
}

#[test]
fn secondary_progressions_sidereal_and_topocentric() {
    let (_dir, ephemeris) = open_vendor();
    let sidereal_options = ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri));
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        sidereal_options,
    );
    let target = JulianDate::<Utc>::from_jd(
        natal.moment().utc().to_jd() + 10.0 * TROPICAL_PROGRESSION_YEAR_DAYS,
    )
    .expect("target");
    let chart = secondary_progressions(&natal, &ephemeris, target, &ProgressionOptions::default())
        .expect("sidereal progression");
    assert_eq!(chart.zodiac(), Zodiac::Sidereal(Ayanamsha::Lahiri));
    assert_eq!(
        chart.ayanamsha().map(|value| value.model()),
        Some(Ayanamsha::Lahiri)
    );
    let ayanamsha = ayanamsha_value(Ayanamsha::Lahiri, chart.moment().tt()).expect("ayanamsha");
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
        let tropical = apparent_position(&ephemeris, chart.moment(), None, body)
            .expect("apparent")
            .longitude()
            .degrees();
        let expected = normalize_360(tropical - ayanamsha.degrees());
        let actual = chart
            .position(ChartPoint::Body(body))
            .expect("progressed body")
            .longitude()
            .degrees();
        assert_within_arcsec(actual, expected, 1e-9, "sidereal progression projection");
    }

    // Явная топоцентрика использует наблюдателя натальной карты.
    let topo_options = ProgressionOptions::default().frame(PositionFrame::ApparentTopocentric);
    let topo_chart = secondary_progressions(&natal, &ephemeris, target, &topo_options)
        .expect("topocentric progression");
    assert_eq!(topo_chart.frame(), PositionFrame::ApparentTopocentric);
    let expected_moon = apparent_position(
        &ephemeris,
        topo_chart.moment(),
        Some(natal.birth().observer()),
        Body::Moon,
    )
    .expect("topocentric moon");
    let topo_ayanamsha =
        ayanamsha_value(Ayanamsha::Lahiri, topo_chart.moment().tt()).expect("ayanamsha");
    let expected_topo_sidereal =
        normalize_360(expected_moon.longitude().degrees() - topo_ayanamsha.degrees());
    assert_within_arcsec(
        topo_chart
            .position(ChartPoint::Body(Body::Moon))
            .expect("Moon")
            .longitude()
            .degrees(),
        expected_topo_sidereal,
        1e-9,
        "topocentric sidereal progression moon",
    );
}

#[test]
fn solar_arc_directions_shift_all_natal_points() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let target = JulianDate::<Utc>::from_jd(
        natal.moment().utc().to_jd() + 30.0 * TROPICAL_PROGRESSION_YEAR_DAYS,
    )
    .expect("target");
    let options = SolarArcOptions::default();
    let directed =
        solar_arc_directions(&natal, &ephemeris, target, &options).expect("solar arc directions");
    assert_eq!(directed.zodiac(), Zodiac::Tropical);
    assert!(directed.arc_degrees().is_finite());
    assert!((0.0..360.0).contains(&directed.arc_degrees()));

    let progressed_chart = secondary_progressions_at(
        &natal,
        &ephemeris,
        &Moment::from_utc(target).expect("target moment"),
        &ProgressionOptions::default(),
    )
    .expect("progression");
    let natal_sun = natal
        .position(ChartPoint::Body(Body::Sun))
        .expect("natal Sun")
        .longitude()
        .degrees();
    let progressed_sun = apparent_position(&ephemeris, progressed_chart.moment(), None, Body::Sun)
        .expect("progressed Sun")
        .longitude()
        .degrees();
    assert_within_arcsec(
        directed.arc_degrees(),
        normalize_360(progressed_sun - natal_sun),
        1e-9,
        "solar arc equals progressed Sun minus natal Sun",
    );

    assert_eq!(directed.positions().len(), natal.positions().len());
    for original in natal.positions().iter() {
        let shifted = directed
            .position(original.point())
            .expect("directed position");
        assert_within_arcsec(
            shifted.longitude().degrees(),
            original.longitude().degrees() + directed.arc_degrees(),
            1e-9,
            "directed longitude",
        );
        assert_eq!(shifted.latitude(), original.latitude());
        assert!(shifted.longitude_speed_deg_per_day().is_none());
        assert!(shifted.motion().is_none());
        assert!(shifted.distance_au().is_none());
        assert_eq!(shifted.origin(), genitura_core::PositionOrigin::Derived);
    }

    // Аспекты между дирекционными точками по правилам NatalChart.
    let aspects_options = options.get_aspects();
    let participants: Vec<_> = directed
        .positions()
        .iter()
        .filter(|position| point_included(position.point(), aspects_options))
        .collect();
    let mut expected_count = 0usize;
    for (index, first) in participants.iter().enumerate() {
        for second in participants.iter().skip(index + 1) {
            let separation =
                shortest_separation(first.longitude().degrees(), second.longitude().degrees());
            for kind in ALL_ASPECT_KINDS {
                let orb_limit = aspects_options.orb_degrees(kind).expect("orb");
                if (separation - kind.exact_degrees()).abs() <= orb_limit + 1e-12 {
                    expected_count += 1;
                }
            }
        }
    }
    assert_eq!(directed.aspects().len(), expected_count);
    assert!(!directed.aspects().is_empty());
    for aspect in directed.aspects() {
        assert!(aspect.first() <= aspect.second());
        assert!(
            aspect.orb_degrees()
                <= aspects_options.orb_degrees(aspect.kind()).expect("orb") + 1e-12
        );
    }

    let directed_at = solar_arc_directions_at(
        &natal,
        &ephemeris,
        &Moment::from_utc(target).expect("target moment"),
        &options,
    )
    .expect("solar arc at moment");
    assert_eq!(directed, directed_at);

    // Сидерическая карта: дуга — разность в том же зодиаке.
    let sidereal_options = ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri));
    let natal_sidereal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        sidereal_options,
    );
    let directed_sidereal = solar_arc_directions(
        &natal_sidereal,
        &ephemeris,
        target,
        &SolarArcOptions::default(),
    )
    .expect("sidereal solar arc");
    assert_eq!(
        directed_sidereal.zodiac(),
        Zodiac::Sidereal(Ayanamsha::Lahiri)
    );
    let progressed = secondary_progressions(
        &natal_sidereal,
        &ephemeris,
        target,
        &ProgressionOptions::default(),
    )
    .expect("sidereal progression");
    let natal_sidereal_sun = natal_sidereal
        .position(ChartPoint::Body(Body::Sun))
        .expect("sidereal natal Sun")
        .longitude()
        .degrees();
    let progressed_sidereal_sun = progressed
        .position(ChartPoint::Body(Body::Sun))
        .expect("sidereal progressed Sun")
        .longitude()
        .degrees();
    assert_within_arcsec(
        directed_sidereal.arc_degrees(),
        normalize_360(progressed_sidereal_sun - natal_sidereal_sun),
        1e-9,
        "sidereal solar arc",
    );
}

#[test]
fn solar_returns_match_swiss_and_build_charts() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let natal_sun = apparent_position(&ephemeris, natal.moment(), None, Body::Sun)
        .expect("natal Sun")
        .longitude()
        .degrees();

    // Swiss Ephemeris 2.10.03: solcross_ut для 280.36891967534325°.
    // 2024: JD 2460310.8237857437 (2024-01-01 07:46:15 UTC).
    // 2025 (годовщина 2025): JD 2460676.063878496 (2024-12-31 13:31:59 UTC).
    let cases = [
        (2024, 2_460_310.823_785_743_7_f64),
        (2025, 2_460_676.063_878_496_f64),
    ];
    let mut civil_2025 = None;
    for (year, expected_jd) in cases {
        let result = solar_return(&natal, &ephemeris, year, &ReturnOptions::default())
            .unwrap_or_else(|error| panic!("solar return {year}: {error}"));
        assert_eq!(result.kind(), ReturnKind::Solar);
        assert!(result.deviation_arcsec().abs() < 0.5);
        let delta_seconds = (result.moment().utc().to_jd() - expected_jd).abs() * 86_400.0;
        eprintln!(
            "solar return {year}: delta vs Swiss = {delta_seconds:.3} s, deviation = {:.4}\"",
            result.deviation_arcsec()
        );
        assert!(
            delta_seconds < 180.0,
            "solar return {year} differs from Swiss by {delta_seconds:.3} s"
        );
        let chart = result.chart();
        assert_eq!(chart.moment(), result.moment());
        assert_eq!(chart.zodiac(), Zodiac::Tropical);
        let return_sun = chart
            .position(ChartPoint::Body(Body::Sun))
            .expect("return Sun")
            .longitude()
            .degrees();
        assert_within_arcsec(return_sun, natal_sun, 0.5, "solar return Sun");
        assert!(chart.position(ChartPoint::Body(Body::Moon)).is_some());
        if year == 2025 {
            civil_2025 =
                Some(civil_from_julian_date(result.moment().utc().to_jd()).expect("civil"));
        }
    }

    // Год 2025 около границы года: точный момент возврата — 31.12.2024 UTC.
    let civil = civil_2025.expect("2025 return checked");
    assert_eq!((civil.year(), civil.month(), civil.day()), (2024, 12, 31));

    // `solar_return_after` после 2025-01-01 находит следующий возврат
    // (31.12.2025 19:17 UTC; Swiss JD 2461041.3040314456).
    let target = JulianDate::<Utc>::from_jd(2_460_676.5).expect("target");
    let next = solar_return_after(&natal, &ephemeris, target, &ReturnOptions::default())
        .expect("next solar return");
    let expected_next = 2_461_041.304_031_445_6_f64;
    let delta_seconds = (next.moment().utc().to_jd() - expected_next).abs() * 86_400.0;
    eprintln!("next solar return: delta vs Swiss = {delta_seconds:.3} s");
    assert!(delta_seconds < 180.0);
    assert!(next.deviation_arcsec().abs() < 0.5);
}

#[test]
fn lunar_returns_match_swiss_and_are_sidereal_compatible() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let natal_moon = apparent_position(&ephemeris, natal.moment(), None, Body::Moon)
        .expect("natal Moon")
        .longitude()
        .degrees();

    // Swiss Ephemeris 2.10.03: корни равенства долготы Луны натальной.
    // target 2024-01-01 00:00 UT -> JD 2460316.093810006.
    // target 2025-01-01 00:00 UT -> JD 2460698.303923416.
    let target_2024 =
        julian_date_from_civil(&CivilDateTime::parse_iso("2024-01-01T00:00:00").expect("civil"));
    let result = lunar_return(
        &natal,
        &ephemeris,
        JulianDate::<Utc>::from_jd(target_2024).expect("target"),
        &ReturnOptions::default(),
    )
    .expect("lunar return 2024");
    assert_eq!(result.kind(), ReturnKind::Lunar);
    assert!(result.deviation_arcsec().abs() < 1.0);
    let expected_jd = 2_460_316.093_810_006_f64;
    let delta_seconds = (result.moment().utc().to_jd() - expected_jd).abs() * 86_400.0;
    eprintln!(
        "lunar return 2024: delta vs Swiss = {delta_seconds:.3} s, deviation = {:.4}\"",
        result.deviation_arcsec()
    );
    assert!(
        delta_seconds < 180.0,
        "lunar return differs from Swiss by {delta_seconds:.3} s"
    );
    let return_moon = result
        .chart()
        .position(ChartPoint::Body(Body::Moon))
        .expect("return Moon")
        .longitude()
        .degrees();
    assert_within_arcsec(return_moon, natal_moon, 1.0, "lunar return Moon");

    let target_2025 =
        julian_date_from_civil(&CivilDateTime::parse_iso("2025-01-01T00:00:00").expect("civil"));
    let result = lunar_return(
        &natal,
        &ephemeris,
        JulianDate::<Utc>::from_jd(target_2025).expect("target"),
        &ReturnOptions::default(),
    )
    .expect("lunar return 2025");
    let expected_jd = 2_460_698.303_923_416_f64;
    let delta_seconds = (result.moment().utc().to_jd() - expected_jd).abs() * 86_400.0;
    eprintln!(
        "lunar return 2025: delta vs Swiss = {delta_seconds:.3} s, deviation = {:.4}\"",
        result.deviation_arcsec()
    );
    assert!(delta_seconds < 180.0);
    assert!(result.deviation_arcsec().abs() < 1.0);

    // Сидерическая натальная карта: возврат по тропической долготе, но
    // карта возврата строится в сидерическом зодиаке натальной карты.
    let sidereal_options = ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri));
    let natal_sidereal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        sidereal_options,
    );
    let return_options =
        ReturnOptions::default().chart_options(ChartOptions::new().zodiac(Zodiac::Tropical));
    let result = solar_return(&natal_sidereal, &ephemeris, 2024, &return_options)
        .expect("sidereal solar return");
    assert_eq!(result.chart().zodiac(), Zodiac::Sidereal(Ayanamsha::Lahiri));
    assert!(result.deviation_arcsec().abs() < 0.5);
    let natal_ayanamsha = natal_sidereal.ayanamsha().expect("natal ayanamsha");
    let return_ayanamsha = result.chart().ayanamsha().expect("return ayanamsha");
    let natal_sidereal_sun = natal_sidereal
        .position(ChartPoint::Body(Body::Sun))
        .expect("sidereal natal Sun")
        .longitude()
        .degrees();
    let return_sidereal_sun = result
        .chart()
        .position(ChartPoint::Body(Body::Sun))
        .expect("sidereal return Sun")
        .longitude()
        .degrees();
    // return_sid − natal_sid = A_natal − A_return (прецессия за годы).
    let expected_drift = normalize_360(natal_ayanamsha.degrees() - return_ayanamsha.degrees());
    assert_within_arcsec(
        normalize_360(return_sidereal_sun - natal_sidereal_sun),
        expected_drift,
        2.0,
        "sidereal solar return precession drift",
    );
    // Восстановленная тропическая долгота равна натальной тропической.
    assert_within_arcsec(
        return_sidereal_sun + return_ayanamsha.degrees(),
        natal_sidereal_sun + natal_ayanamsha.degrees(),
        0.5,
        "sidereal return tropical Sun equals natal tropical Sun",
    );
}

#[test]
fn return_options_observer_and_errors() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let explicit = observer(40.7128, -74.006);
    let options = ReturnOptions::default().observer(explicit);
    let result = solar_return(&natal, &ephemeris, 2024, &options).expect("explicit observer");
    assert_eq!(result.chart().birth().observer(), &explicit);

    // Год вне гарантированного диапазона/окна валидности.
    let error = solar_return(&natal, &ephemeris, 2500, &ReturnOptions::default())
        .expect_err("year 2500 must fail");
    assert!(matches!(
        error,
        Error::Time(TimeError::OutsideGuaranteedRange { .. })
            | Error::Range(RangeError::OutsideGuaranteedRange { .. })
    ));

    let invalid_tolerance = ReturnOptions::default().tolerance_seconds(0.0);
    assert!(invalid_tolerance.is_err());

    // Недоступное тело: эфемерида без Меркурия, а транзит по умолчанию его
    // запрашивает.
    let directory = TempDataDir::vendor_octant();
    let mut config = vsop87_config_without_pluto();
    config
        .set_without_body(Body::Mercury)
        .expect("Mercury can be excluded");
    let reduced =
        OctantEphemeris::open_with_config(directory.path(), &config).expect("open reduced Octant");
    let transit_moment = moment_utc("2000-01-01T12:00:00");
    let error = transit_chart(
        &reduced,
        &natal,
        &transit_moment,
        None,
        &TransitOptions::default(),
    )
    .expect_err("missing Mercury must fail");
    assert!(matches!(
        error,
        Error::Ephemeris(EphemerisError::UnsupportedBody {
            body: Body::Mercury,
            ..
        })
    ));
    // Та же операция с явным набором без Меркурия успешна.
    let mut points = PointSet::default_chart();
    points = points.without(genitura_core::EphemerisPoint::Body(Body::Mercury));
    let options = TransitOptions::default()
        .points(points)
        .aspects(AspectOptions::none());
    transit_chart(&reduced, &natal, &transit_moment, None, &options)
        .expect("transit without Mercury works");
}

#[test]
fn predictive_positions_and_debug_redact_sensitive_data() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let moment = moment_utc("2000-01-01T12:00:00");
    let transit = transit_chart(
        &ephemeris,
        &natal,
        &moment,
        None,
        &TransitOptions::default(),
    )
    .expect("transit");
    let debug = format!("{transit:?}");
    assert!(!debug.contains("2000"));
    assert!(!debug.contains("2451545"));
    assert!(!debug.contains("51.5"));

    let target = JulianDate::<Utc>::from_jd(natal.moment().utc().to_jd() + 30.0).expect("target");
    let progressed =
        secondary_progressions(&natal, &ephemeris, target, &ProgressionOptions::default())
            .expect("progressed");
    let progress_debug = format!("{progressed:?}");
    assert!(!progress_debug.contains("1990"));
    assert!(!progress_debug.contains("2451545"));

    let directed = solar_arc_directions(&natal, &ephemeris, target, &SolarArcOptions::default())
        .expect("directed");
    let directed_debug = format!("{directed:?}");
    assert!(!directed_debug.contains("1990"));

    let returned =
        solar_return(&natal, &ephemeris, 2024, &ReturnOptions::default()).expect("return");
    let return_debug = format!("{returned:?}");
    assert!(!return_debug.contains("2000"));
    assert!(!return_debug.contains("51.5"));

    // Типы позиций/знаков не паникуют на границах нормализации.
    assert_eq!(
        EclipticLongitude::from_degrees(-0.0).expect("zero").sign(),
        Sign::Aries
    );
}

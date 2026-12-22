#![cfg(feature = "octant")]

//! Интеграционные тесты драконического зодиака (0° Овна = Северный лунный
//! узел): модель, проекция карты, углы/дома, прогнозный слой и serde-инварианты.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::prelude::*;
use genitura::{Error, InputError, OctantConfig, OctantEphemeris, PlanetTheory};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-draconic-test-{}-{id}",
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

fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn norm360(value: f64) -> f64 {
    value.rem_euclid(360.0)
}

fn signed_diff_deg(actual: f64, expected: f64) -> f64 {
    (actual - expected + 180.0).rem_euclid(360.0) - 180.0
}

fn assert_angle_close(actual: f64, expected: f64, tolerance_deg: f64, context: &str) {
    let diff = signed_diff_deg(actual, expected).abs();
    assert!(
        diff <= tolerance_deg,
        "{context}: actual {actual:.12}°, expected {expected:.12}°, diff {diff:.3e}° > {tolerance_deg:.3e}°"
    );
}

fn assert_close(actual: f64, expected: f64, tolerance: f64, context: &str) {
    let diff = (actual - expected).abs();
    assert!(
        diff <= tolerance,
        "{context}: actual {actual:.12}, expected {expected:.12}, diff {diff:.3e} > {tolerance:.3e}"
    );
}

fn node_of(draconic: DraconicNode) -> Node {
    match draconic {
        DraconicNode::MeanNorth => Node::MeanNorth,
        DraconicNode::TrueNorth => Node::TrueNorth,
        _ => panic!("unsupported draconic node"),
    }
}

fn sample_birth() -> BirthData {
    BirthData::builder()
        .local(
            CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil"),
            TimeZone::Utc,
        )
        .observer(observer(51.5, 0.0))
        .build()
        .expect("birth data")
}

fn sample_options() -> ChartOptions {
    ChartOptions::new()
        .zodiac(Zodiac::Tropical)
        .house_system(HouseSystem::Placidus)
        .points(PointSet::default_chart())
        .aspects(
            AspectOptions::major()
                .include_nodes(true)
                .include_angles(true)
                .include_lots(true),
        )
}

#[test]
fn draconic_chart_is_uniform_rotation_by_north_node() {
    let (_directory, ephemeris) = open_vendor();
    let birth = sample_birth();
    let moment = birth.moment();
    let tropical = NatalChart::compute(&ephemeris, &birth, &sample_options()).expect("tropical");
    assert_eq!(tropical.zodiac(), Zodiac::Tropical);
    assert_eq!(tropical.ayanamsha(), None);
    assert_eq!(tropical.zodiac_offset_degrees(), None);

    let mut offsets = Vec::new();
    for draconic_node in [DraconicNode::MeanNorth, DraconicNode::TrueNorth] {
        let zodiac = Zodiac::Draconic(draconic_node);
        let options = sample_options().zodiac(zodiac);
        let chart = NatalChart::compute(&ephemeris, &birth, &options).expect("draconic chart");

        assert_eq!(chart.zodiac(), zodiac);
        assert_eq!(chart.ayanamsha(), None);
        let offset = chart
            .zodiac_offset_degrees()
            .expect("draconic chart exposes zodiac offset");
        let expected_node_longitude = node_position(&ephemeris, moment, node_of(draconic_node))
            .expect("node position")
            .longitude()
            .degrees();
        assert_angle_close(
            offset,
            expected_node_longitude,
            1e-12,
            "zodiac offset equals North node longitude",
        );
        assert_angle_close(
            offset,
            zodiac_offset_degrees(&ephemeris, moment, zodiac).expect("offset helper"),
            1e-12,
            "helper offset matches chart",
        );
        offsets.push(offset);

        // Северный узел выбранного типа — 0°, Южный — 180°.
        let north = chart
            .position(ChartPoint::Node(node_of(draconic_node)))
            .expect("selected North node present");
        assert_angle_close(north.longitude().degrees(), 0.0, 1e-9, "North node at 0°");
        let south_kind = match draconic_node {
            DraconicNode::MeanNorth => Node::MeanSouth,
            DraconicNode::TrueNorth => Node::TrueSouth,
            _ => panic!("unsupported draconic node"),
        };
        let south = chart
            .position(ChartPoint::Node(south_kind))
            .expect("selected South node present");
        assert_angle_close(
            south.longitude().degrees(),
            180.0,
            1e-9,
            "South node at 180°",
        );

        // Все позиции: единый поворот долгот, прочие величины не изменились.
        assert_eq!(chart.positions().len(), tropical.positions().len());
        for (actual, base) in chart.positions().iter().zip(tropical.positions().iter()) {
            assert_eq!(actual.point(), base.point(), "canonical point order");
            assert_angle_close(
                actual.longitude().degrees(),
                norm360(base.longitude().degrees() - offset),
                1e-9,
                &format!("{:?} longitude", actual.point()),
            );
            assert_eq!(
                actual.latitude(),
                base.latitude(),
                "{:?} latitude unchanged",
                actual.point()
            );
            assert_eq!(
                actual.distance_au(),
                base.distance_au(),
                "{:?} distance unchanged",
                actual.point()
            );
            assert_eq!(
                actual.longitude_speed_deg_per_day(),
                base.longitude_speed_deg_per_day(),
                "{:?} speed unchanged",
                actual.point()
            );
            assert_eq!(
                actual.motion(),
                base.motion(),
                "{:?} motion unchanged",
                actual.point()
            );
            assert_eq!(
                actual.origin(),
                base.origin(),
                "{:?} origin",
                actual.point()
            );
            assert_eq!(
                actual.house(),
                base.house(),
                "{:?} house number invariant under rotation",
                actual.point()
            );
            assert_eq!(
                actual.house(),
                chart.houses().house_of(actual.longitude()),
                "{:?} house_of consistency",
                actual.point()
            );
        }

        // Дома: границы и мадхья — тропические минус сдвиг.
        assert_eq!(chart.houses().system(), tropical.houses().system());
        for index in 0..12 {
            assert_angle_close(
                chart.houses().boundaries()[index].degrees(),
                norm360(tropical.houses().boundaries()[index].degrees() - offset),
                1e-9,
                &format!("house boundary {index}"),
            );
            assert_angle_close(
                chart.houses().madhyas()[index].degrees(),
                norm360(tropical.houses().madhyas()[index].degrees() - offset),
                1e-9,
                &format!("house madhya {index}"),
            );
        }

        // Углы: ascendant/midheaven и остальные — тропические минус сдвиг.
        assert_angle_close(
            chart.ascendant().degrees(),
            norm360(tropical.ascendant().degrees() - offset),
            1e-9,
            "ASC rotated",
        );
        assert_angle_close(
            chart.midheaven().degrees(),
            norm360(tropical.midheaven().degrees() - offset),
            1e-9,
            "MC rotated",
        );
        for angle in [
            ChartAngle::Ascendant,
            ChartAngle::Midheaven,
            ChartAngle::Descendant,
            ChartAngle::ImumCoeli,
            ChartAngle::Vertex,
            ChartAngle::AntiVertex,
        ] {
            let point = ChartPoint::Angle(angle);
            assert_angle_close(
                chart.position(point).expect("angle").longitude().degrees(),
                norm360(
                    tropical
                        .position(point)
                        .expect("angle")
                        .longitude()
                        .degrees()
                        - offset,
                ),
                1e-9,
                &format!("angle {angle:?} rotated"),
            );
        }

        // Жребии линейны по долготам, значит тоже повёрнуты на −offset.
        for lot in [
            LotKind::Fortune,
            LotKind::Spirit,
            LotKind::Eros,
            LotKind::Victory,
            LotKind::Necessity,
            LotKind::Courage,
            LotKind::Nemesis,
        ] {
            assert_angle_close(
                chart.lot(lot).degrees(),
                norm360(tropical.lot(lot).degrees() - offset),
                1e-9,
                &format!("lot {lot:?} rotated"),
            );
        }

        // Аспекты: разности долгот инвариантны, но пересчитаны по драконическим
        // позициям.
        assert_eq!(chart.aspects().len(), tropical.aspects().len());
        for (actual, base) in chart.aspects().iter().zip(tropical.aspects().iter()) {
            assert_eq!(actual.first(), base.first());
            assert_eq!(actual.second(), base.second());
            assert_eq!(actual.kind(), base.kind());
            assert_close(
                actual.exact_degrees(),
                base.exact_degrees(),
                1e-12,
                "aspect exact",
            );
            assert_close(
                actual.separation_degrees(),
                base.separation_degrees(),
                1e-9,
                "aspect separation invariant",
            );
            assert_close(
                actual.orb_degrees(),
                base.orb_degrees(),
                1e-9,
                "aspect orb invariant",
            );
            let first = chart
                .position(actual.first())
                .expect("aspect first present")
                .longitude()
                .degrees();
            let second = chart
                .position(actual.second())
                .expect("aspect second present")
                .longitude()
                .degrees();
            let diff = (first - second).abs();
            let separation = diff.min(360.0 - diff);
            assert_close(
                actual.separation_degrees(),
                separation,
                1e-9,
                "aspect matches draconic positions",
            );
        }
    }

    // Средний и истинный узлы дают разные опорные точки.
    let mean_true_diff = signed_diff_deg(offsets[0], offsets[1]).abs();
    assert!(
        mean_true_diff > 1e-3,
        "MeanNorth and TrueNorth offsets must differ, got {mean_true_diff}°"
    );
}

#[test]
fn angles_and_houses_helpers_work_with_draconic_and_keep_legacy_behavior() {
    let (_directory, ephemeris) = open_vendor();
    let birth = sample_birth();
    let moment = birth.moment();
    let observer = *birth.observer();

    // Старые angles/houses сохраняют поведение для Tropical/Sidereal и
    // одинаковы с *_with_ephemeris.
    for zodiac in [Zodiac::Tropical, Zodiac::Sidereal(Ayanamsha::Lahiri)] {
        let legacy_angles = angles(moment, &observer, zodiac).expect("legacy angles");
        let ephemeris_angles =
            angles_with_ephemeris(&ephemeris, moment, &observer, zodiac).expect("ephemeris angles");
        assert_eq!(legacy_angles, ephemeris_angles);

        let house_options = HouseOptions::new(HouseSystem::Placidus);
        let legacy_houses =
            houses(moment, &observer, zodiac, &house_options).expect("legacy houses");
        let ephemeris_houses =
            houses_with_ephemeris(&ephemeris, moment, &observer, zodiac, &house_options)
                .expect("ephemeris houses");
        assert_eq!(legacy_houses, ephemeris_houses);

        let expected_offset = match zodiac {
            Zodiac::Tropical => 0.0,
            Zodiac::Sidereal(Ayanamsha::Lahiri) => ayanamsha_value(Ayanamsha::Lahiri, moment.tt())
                .expect("ayanamsha")
                .degrees(),
            _ => unreachable!(),
        };
        assert_close(
            zodiac_offset_degrees(&ephemeris, moment, zodiac).expect("offset"),
            expected_offset,
            1e-12,
            "offset tropical/sidereal",
        );
    }

    // Для Draconic старые функции без эфемериды возвращают понятную ошибку.
    for node in [DraconicNode::MeanNorth, DraconicNode::TrueNorth] {
        let zodiac = Zodiac::Draconic(node);
        let err = angles(moment, &observer, zodiac).expect_err("legacy angles reject draconic");
        match err {
            Error::Input(InputError::InvalidValue { field, .. }) => assert_eq!(field, "zodiac"),
            other => panic!("unexpected error: {other:?}"),
        }
        let house_options = HouseOptions::new(HouseSystem::Placidus);
        let err = houses(moment, &observer, zodiac, &house_options)
            .expect_err("legacy houses reject draconic");
        match err {
            Error::Input(InputError::InvalidValue { field, .. }) => assert_eq!(field, "zodiac"),
            other => panic!("unexpected error: {other:?}"),
        }

        // *_with_ephemeris совпадают с NatalChart.
        let chart = NatalChart::compute(&ephemeris, &birth, &sample_options().zodiac(zodiac))
            .expect("draconic chart");
        let helper_angles =
            angles_with_ephemeris(&ephemeris, moment, &observer, zodiac).expect("helper angles");
        assert_close(
            helper_angles.ascendant().degrees(),
            chart.ascendant().degrees(),
            1e-12,
            "helper ASC matches chart",
        );
        assert_close(
            helper_angles.midheaven().degrees(),
            chart.midheaven().degrees(),
            1e-12,
            "helper MC matches chart",
        );
        let helper_houses = houses_with_ephemeris(
            &ephemeris,
            moment,
            &observer,
            zodiac,
            &HouseOptions::new(HouseSystem::Placidus),
        )
        .expect("helper houses");
        assert_eq!(helper_houses.value, *chart.houses());
        assert!(
            helper_houses.warnings.is_empty(),
            "no house warnings for Placidus at 51.5N"
        );
    }
}

#[test]
fn draconic_predictive_layer_projects_with_node_at_event_moments() {
    let (_directory, ephemeris) = open_vendor();
    let birth = sample_birth();
    let natal = NatalChart::compute(
        &ephemeris,
        &birth,
        &sample_options().zodiac(Zodiac::Draconic(DraconicNode::MeanNorth)),
    )
    .expect("draconic natal");
    assert!(natal.zodiac_offset_degrees().is_some());
    assert_eq!(natal.ayanamsha(), None);

    // Транзит: проекция узлом на транзитный момент.
    let transit_moment = moment_utc(2024, 1, 1, 0, 0, 0);
    let transit = transit_chart(
        &ephemeris,
        &natal,
        &transit_moment,
        None,
        &TransitOptions::default().points(PointSet::default_chart()),
    )
    .expect("draconic transit");
    assert_eq!(transit.zodiac(), Zodiac::Draconic(DraconicNode::MeanNorth));
    assert_eq!(transit.ayanamsha(), None);
    let transit_offset = node_position(&ephemeris, &transit_moment, Node::MeanNorth)
        .expect("transit mean node")
        .longitude()
        .degrees();
    assert_angle_close(
        zodiac_offset_degrees(
            &ephemeris,
            &transit_moment,
            Zodiac::Draconic(DraconicNode::MeanNorth),
        )
        .expect("transit offset"),
        transit_offset,
        1e-12,
        "transit offset helper",
    );
    let transit_sun = transit
        .position(ChartPoint::Body(Body::Sun))
        .expect("transit Sun");
    let expected_transit_sun = apparent_position(&ephemeris, &transit_moment, None, Body::Sun)
        .expect("apparent Sun")
        .longitude()
        .degrees();
    assert_angle_close(
        transit_sun.longitude().degrees(),
        norm360(expected_transit_sun - transit_offset),
        1e-9,
        "transit Sun projected with transit-moment node",
    );
    let transit_north = transit
        .position(ChartPoint::Node(Node::MeanNorth))
        .expect("transit North node");
    assert_angle_close(
        transit_north.longitude().degrees(),
        0.0,
        1e-9,
        "transit North node at 0°",
    );
    let transit_south = transit
        .position(ChartPoint::Node(Node::MeanSouth))
        .expect("transit South node");
    assert_angle_close(
        transit_south.longitude().degrees(),
        180.0,
        1e-9,
        "transit South node at 180°",
    );
    assert_angle_close(
        natal
            .position(ChartPoint::Node(Node::MeanNorth))
            .expect("natal North node")
            .longitude()
            .degrees(),
        0.0,
        1e-9,
        "natal North node remains at 0°",
    );
    for aspect in transit.aspects() {
        let first = transit
            .position(aspect.transit_point())
            .expect("transit aspect point")
            .longitude()
            .degrees();
        let second = natal
            .position(aspect.natal_point())
            .expect("natal aspect point")
            .longitude()
            .degrees();
        let diff = (first - second).abs();
        let separation = diff.min(360.0 - diff);
        assert_close(
            aspect.separation_degrees(),
            separation,
            1e-9,
            "transit aspect separation matches projected positions",
        );
    }

    // Вторичная прогрессия: проекция узлом на прогрессированный момент.
    let progression_options = ProgressionOptions::default()
        .points(PointSet::default_chart())
        .angles(ProgressedAngles::DailyHouses);
    let target = JulianDate::<Utc>::from_jd(
        natal.moment().utc().to_jd() + 10.0 * ProgressionYearLength::Tropical.days(),
    )
    .expect("target");
    let progressed = secondary_progressions(&natal, &ephemeris, target, &progression_options)
        .expect("draconic progression");
    assert_eq!(
        progressed.zodiac(),
        Zodiac::Draconic(DraconicNode::MeanNorth)
    );
    assert_eq!(progressed.ayanamsha(), None);
    let progressed_offset = node_position(&ephemeris, progressed.moment(), Node::MeanNorth)
        .expect("progressed mean node")
        .longitude()
        .degrees();
    let progressed_sun = progressed
        .position(ChartPoint::Body(Body::Sun))
        .expect("progressed Sun");
    let expected_progressed_sun =
        apparent_position(&ephemeris, progressed.moment(), None, Body::Sun)
            .expect("apparent progressed Sun")
            .longitude()
            .degrees();
    assert_angle_close(
        progressed_sun.longitude().degrees(),
        norm360(expected_progressed_sun - progressed_offset),
        1e-9,
        "progressed Sun projected with progressed-moment node",
    );
    let progressed_north = progressed
        .position(ChartPoint::Node(Node::MeanNorth))
        .expect("progressed North node");
    assert_angle_close(
        progressed_north.longitude().degrees(),
        0.0,
        1e-9,
        "progressed North node at 0°",
    );
    let progressed_angles = progressed.angles().expect("DailyHouses angles");
    let expected_angles = angles_with_ephemeris(
        &ephemeris,
        progressed.moment(),
        birth.observer(),
        progressed.zodiac(),
    )
    .expect("progressed angles");
    assert_angle_close(
        progressed_angles.ascendant().degrees(),
        expected_angles.ascendant().degrees(),
        1e-12,
        "progressed ASC",
    );
    let progressed_houses = progressed.houses().expect("DailyHouses houses");
    let expected_houses = houses_with_ephemeris(
        &ephemeris,
        progressed.moment(),
        birth.observer(),
        progressed.zodiac(),
        &HouseOptions::new(natal.options().get_house_system()),
    )
    .expect("progressed houses");
    assert_eq!(*progressed_houses, expected_houses.value);

    // Солнечные дуги: разность драконических Солнц прогрессированного и
    // натального моментов (у каждого момента свой узел).
    let directed = solar_arc_directions(&natal, &ephemeris, target, &SolarArcOptions::default())
        .expect("draconic solar arc");
    assert_eq!(directed.zodiac(), Zodiac::Draconic(DraconicNode::MeanNorth));
    let natal_sun_draconic = natal
        .position(ChartPoint::Body(Body::Sun))
        .expect("natal Sun")
        .longitude()
        .degrees();
    let expected_arc =
        norm360(norm360(expected_progressed_sun - progressed_offset) - natal_sun_draconic);
    assert_angle_close(
        directed.arc_degrees(),
        expected_arc,
        1e-9,
        "solar arc is difference of draconic Suns at their moments",
    );
    for position in directed.positions() {
        let base = natal
            .position(position.point())
            .expect("directed point is natal");
        assert_angle_close(
            position.longitude().degrees(),
            norm360(base.longitude().degrees() + directed.arc_degrees()),
            1e-9,
            &format!("directed {:?} shifted by arc", position.point()),
        );
        assert_eq!(position.latitude(), base.latitude());
    }

    // Возвраты: цель — видимая геоцентрическая тропическая долгота; карта
    // возврата — в драконическом зодиаке с узлом на момент возврата.
    let solar = solar_return(&natal, &ephemeris, 2025, &ReturnOptions::default())
        .expect("draconic solar return");
    assert_eq!(solar.zodiac(), Zodiac::Draconic(DraconicNode::MeanNorth));
    assert_eq!(solar.chart().ayanamsha(), None);
    assert!(solar.deviation_arcsec().abs() < 1.0);
    let return_offset = node_position(&ephemeris, solar.moment(), Node::MeanNorth)
        .expect("return node")
        .longitude()
        .degrees();
    assert_angle_close(
        solar
            .chart()
            .zodiac_offset_degrees()
            .expect("return chart offset"),
        return_offset,
        1e-12,
        "return chart offset uses return-moment node",
    );
    assert_angle_close(
        solar
            .chart()
            .position(ChartPoint::Node(Node::MeanNorth))
            .expect("return North node")
            .longitude()
            .degrees(),
        0.0,
        1e-9,
        "return chart North node at 0°",
    );
    let return_sun = solar
        .chart()
        .position(ChartPoint::Body(Body::Sun))
        .expect("return Sun")
        .longitude()
        .degrees();
    let return_sun_tropical = apparent_position(&ephemeris, solar.moment(), None, Body::Sun)
        .expect("apparent return Sun")
        .longitude()
        .degrees();
    assert_angle_close(
        return_sun,
        norm360(return_sun_tropical - return_offset),
        1e-9,
        "return Sun projected with return-moment node",
    );

    let lunar_target =
        JulianDate::<Utc>::from_jd(natal.moment().utc().to_jd() + 30.0).expect("lunar target");
    let lunar = lunar_return(&natal, &ephemeris, lunar_target, &ReturnOptions::default())
        .expect("draconic lunar return");
    assert_eq!(lunar.zodiac(), Zodiac::Draconic(DraconicNode::MeanNorth));
    assert!(lunar.deviation_arcsec().abs() < 1.0);
}

#[test]
fn draconic_true_node_chart_offsets_and_helpers_are_consistent() {
    let (_directory, ephemeris) = open_vendor();
    let birth = sample_birth();
    let moment = birth.moment();
    let true_offset = node_position(&ephemeris, moment, Node::TrueNorth)
        .expect("true node")
        .longitude()
        .degrees();
    let mean_offset = node_position(&ephemeris, moment, Node::MeanNorth)
        .expect("mean node")
        .longitude()
        .degrees();
    assert!(
        signed_diff_deg(true_offset, mean_offset).abs() > 1e-3,
        "true and mean nodes must differ at sample moment"
    );

    let chart = NatalChart::compute(
        &ephemeris,
        &birth,
        &sample_options().zodiac(Zodiac::Draconic(DraconicNode::TrueNorth)),
    )
    .expect("draconic true-node chart");
    assert_angle_close(
        chart.zodiac_offset_degrees().expect("offset"),
        true_offset,
        1e-12,
        "true node offset",
    );
    assert_angle_close(
        chart
            .position(ChartPoint::Node(Node::TrueNorth))
            .expect("true North")
            .longitude()
            .degrees(),
        0.0,
        1e-9,
        "TrueNorth at 0°",
    );
    // Средний узел в драконическом зодиаке по истинному узлу не ноль.
    let mean_in_true = chart
        .position(ChartPoint::Node(Node::MeanNorth))
        .expect("mean North")
        .longitude()
        .degrees();
    assert_angle_close(
        mean_in_true,
        norm360(mean_offset - true_offset),
        1e-9,
        "mean node is shifted relative to true node",
    );
    assert!(
        signed_diff_deg(mean_in_true, 0.0).abs() > 1e-3,
        "mean node must not coincide with 0° in true-node draconic chart"
    );

    // Прогрессия с истинным узлом на прогрессированный момент.
    let progression_options = ProgressionOptions::default()
        .points(PointSet::default_chart())
        .angles(ProgressedAngles::SolarArc);
    let target = JulianDate::<Utc>::from_jd(
        birth.moment().utc().to_jd() + 5.0 * ProgressionYearLength::Tropical.days(),
    )
    .expect("target");
    let progressed = secondary_progressions(&chart, &ephemeris, target, &progression_options)
        .expect("true-node progression");
    assert_angle_close(
        progressed
            .position(ChartPoint::Node(Node::TrueNorth))
            .expect("progressed TrueNorth")
            .longitude()
            .degrees(),
        0.0,
        1e-9,
        "progressed true North at 0°",
    );
    assert!(
        progressed
            .position(ChartPoint::Node(Node::MeanNorth))
            .is_some(),
        "mean node present in progressed positions"
    );
    assert!(progressed.angles().is_some());
}

#[test]
fn draconic_node_and_zodiac_display_and_errors() {
    assert_eq!(DraconicNode::MeanNorth.to_string(), "mean North node");
    assert_eq!(DraconicNode::TrueNorth.to_string(), "true North node");
    let zodiac = Zodiac::Draconic(DraconicNode::TrueNorth);
    assert_eq!(zodiac, Zodiac::Draconic(DraconicNode::TrueNorth));
    assert_ne!(zodiac, Zodiac::Draconic(DraconicNode::MeanNorth));
}

#![cfg(feature = "octant")]

//! Интеграционные тесты истинной (оскулирующей) Лилит: модель `LilithKind::True`,
//! расчёт `genitura_astro::true_lilith`/`lilith_position`, карта, зодиаки,
//! батч, serde и проброс ошибок.
//!
//! Оракул — Swiss Ephemeris 2.10.03 (`pyswisseph`, Moshier fallback,
//! `swe.calc_ut(jd_ut, swe.OSCU_APOG, swe.FLG_SWIEPH|swe.FLG_SPEED)`).
//! Данные Octant — `vendor/octant` (VSOP87E + ELP2000-82B) во временном
//! каталоге, чтобы тест не зависел от `GENITURA_TEST_DATA_DIR`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::astro::{lilith_position, mean_lilith, true_lilith};
use genitura::prelude::*;
use genitura::{EphemerisError, EphemerisInfo};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-lilith-test-{}-{id}", std::process::id()));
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

fn moment_utc(year: i32, month: u8, day: u8, hour: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, 0, 0).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default())
        .expect("moment in guaranteed range")
}

fn birth_utc(text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(text).expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn norm360(value: f64) -> f64 {
    let remainder = value.rem_euclid(360.0);
    if remainder == 0.0 { 0.0 } else { remainder }
}

fn angular_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

fn point_set_with_both_lilith() -> PointSet {
    PointSet::default_chart().with(EphemerisPoint::Lilith(LilithKind::True))
}

fn point_set_only(point: EphemerisPoint) -> PointSet {
    let mut set = PointSet::default_chart();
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
        Body::Pluto,
    ] {
        set = set.without(EphemerisPoint::Body(body));
    }
    for node in [
        Node::MeanNorth,
        Node::MeanSouth,
        Node::TrueNorth,
        Node::TrueSouth,
    ] {
        set = set.without(EphemerisPoint::Node(node));
    }
    set = set.without(EphemerisPoint::Lilith(LilithKind::Mean));
    set = set.without(EphemerisPoint::Lilith(LilithKind::True));
    set.with(point)
}

/// Контрольные даты и оракул Swiss `SE_OSCU_APOG` / `SE_MEAN_APOG` в
/// тропической истинной эклиптике даты (UT, без файлов — Moshier fallback).
struct LilithOracleCase {
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    true_lon_deg: f64,
    true_lat_deg: f64,
    true_speed_deg_per_day: f64,
    mean_lon_deg: f64,
    mean_lat_deg: f64,
}

const LILITH_ORACLE: [LilithOracleCase; 5] = [
    LilithOracleCase {
        year: 1900,
        month: 1,
        day: 1,
        hour: 0,
        true_lon_deg: 136.768_570_702_642,
        true_lat_deg: -4.383_857_153_763,
        true_speed_deg_per_day: -2.287_502_598_460,
        mean_lon_deg: 154.332_767_061_131,
        mean_lat_deg: -4.974_908_936_752,
    },
    LilithOracleCase {
        year: 1990,
        month: 6,
        day: 15,
        hour: 0,
        true_lon_deg: 258.311_325_539_331,
        true_lat_deg: -3.947_605_790_117,
        true_speed_deg_per_day: 1.735_858_049_994,
        mean_lon_deg: 234.895_347_260_697,
        mean_lat_deg: -4.966_988_210_246,
    },
    LilithOracleCase {
        year: 2000,
        month: 1,
        day: 1,
        hour: 0,
        true_lon_deg: 252.212_593_320_891,
        true_lat_deg: 4.120_454_221_324,
        true_speed_deg_per_day: 1.409_919_579_603,
        mean_lon_deg: 263.408_669_511_639,
        mean_lat_deg: 3.425_224_849_615,
    },
    LilithOracleCase {
        year: 2024,
        month: 1,
        day: 1,
        hour: 0,
        true_lon_deg: 163.962_833_780_883,
        true_lat_deg: 3.041_021_849_480,
        true_speed_deg_per_day: -0.606_985_454_072,
        mean_lon_deg: 159.973_333_642_200,
        mean_lat_deg: 3.374_323_274_966,
    },
    LilithOracleCase {
        year: 2100,
        month: 1,
        day: 1,
        hour: 0,
        true_lon_deg: 3.664_406_448_740,
        true_lat_deg: 1.212_807_978_983,
        true_speed_deg_per_day: 3.174_437_527_042,
        mean_lon_deg: 12.223_457_069_011,
        mean_lat_deg: 1.872_255_248_401,
    },
];

#[test]
fn true_lilith_is_exported_from_root_prelude_and_astro() {
    use genitura::astro::{
        lilith_position as astro_lilith_position, mean_lilith as astro_mean_lilith,
        true_lilith as astro_true_lilith,
    };

    type TrueFn = fn(&dyn Ephemeris, &Moment) -> Result<DerivedPosition, Error>;
    type KindFn = fn(&dyn Ephemeris, &Moment, LilithKind) -> Result<DerivedPosition, Error>;
    type MeanFn = fn(&Moment) -> Result<DerivedPosition, Error>;

    let root_true: TrueFn = genitura::true_lilith;
    let root_kind: KindFn = genitura::lilith_position;
    let prelude_true: TrueFn = genitura::prelude::true_lilith;
    let prelude_kind: KindFn = genitura::prelude::lilith_position;
    let prelude_mean: MeanFn = genitura::prelude::mean_lilith;
    let astro_true: TrueFn = astro_true_lilith;
    let astro_kind: KindFn = astro_lilith_position;
    let astro_mean: MeanFn = astro_mean_lilith;

    let (_directory, ephemeris) = open_vendor();
    let moment = moment_utc(2000, 1, 1, 0);
    let expected = astro_true(&ephemeris, &moment).expect("astro::true_lilith");
    assert_eq!(root_true(&ephemeris, &moment).unwrap(), expected);
    assert_eq!(prelude_true(&ephemeris, &moment).unwrap(), expected);
    assert_eq!(
        root_kind(&ephemeris, &moment, LilithKind::True).unwrap(),
        expected
    );
    assert_eq!(
        prelude_kind(&ephemeris, &moment, LilithKind::True).unwrap(),
        expected
    );
    let expected_mean = astro_mean(&moment).unwrap();
    assert_eq!(prelude_mean(&moment).unwrap(), expected_mean);
    assert_eq!(
        root_kind(&ephemeris, &moment, LilithKind::Mean).unwrap(),
        expected_mean
    );
    assert_eq!(
        prelude_kind(&ephemeris, &moment, LilithKind::Mean).unwrap(),
        expected_mean
    );
    assert_eq!(
        astro_kind(&ephemeris, &moment, LilithKind::Mean).unwrap(),
        expected_mean
    );
}

#[test]
fn true_lilith_matches_swiss_oracle_and_oscillates_around_mean() {
    let (_directory, ephemeris) = open_vendor();
    let mut max_lon_diff = 0.0_f64;
    let mut max_lat_diff = 0.0_f64;
    let mut max_speed_diff = 0.0_f64;
    let mut max_mean_true_diff = 0.0_f64;

    for case in LILITH_ORACLE {
        let moment = moment_utc(case.year, case.month, case.day, case.hour);
        let true_pos = true_lilith(&ephemeris, &moment).expect("true Lilith");
        let mean_pos = mean_lilith(&moment).expect("mean Lilith");
        assert_eq!(
            lilith_position(&ephemeris, &moment, LilithKind::True).expect("True kind"),
            true_pos
        );
        assert_eq!(
            lilith_position(&ephemeris, &moment, LilithKind::Mean).expect("Mean kind"),
            mean_pos
        );

        let lon_diff = angular_difference_arcsec(true_pos.longitude().degrees(), case.true_lon_deg);
        let lat_diff = (true_pos.latitude().degrees() - case.true_lat_deg).abs() * 3600.0;
        let speed = true_pos
            .longitude_speed_deg_per_day()
            .expect("true Lilith has speed");
        let speed_diff = (speed - case.true_speed_deg_per_day).abs();
        max_lon_diff = max_lon_diff.max(lon_diff);
        max_lat_diff = max_lat_diff.max(lat_diff);
        max_speed_diff = max_speed_diff.max(speed_diff);

        // Фактические отклонения Octant ELP2000-82B от Swiss (Moshier):
        // долгота до ~106″ (2100), широта до ~8.3″, скорость до 0.012°/сут.
        // Оскулирующие элементы усиливают ошибку лунного состояния по
        // сравнению с истинным узлом; допуск 2′ по долготе и 15″ по широте
        // фиксирует измеренный класс точности без подгонки.
        assert!(
            lon_diff < 120.0,
            "{}-{:02}-{:02}: true Lilith lon diff={lon_diff:.3}\" (limit 120\")",
            case.year,
            case.month,
            case.day
        );
        assert!(
            lat_diff < 15.0,
            "{}-{:02}-{:02}: true Lilith lat diff={lat_diff:.3}\" (limit 15\")",
            case.year,
            case.month,
            case.day
        );
        assert!(
            speed_diff < 0.03,
            "{}-{:02}-{:02}: true Lilith speed diff={speed_diff:.5}°/day",
            case.year,
            case.month,
            case.day
        );

        assert!(true_pos.longitude().degrees().is_finite());
        assert!((0.0..360.0).contains(&true_pos.longitude().degrees()));
        assert!(true_pos.latitude().degrees().is_finite());
        assert!(speed.is_finite());
        let expected_motion = if case.true_speed_deg_per_day < 0.0 {
            Motion::Retrograde
        } else {
            Motion::Direct
        };
        assert_eq!(true_pos.motion(), Some(expected_motion));

        // Средняя Лилит не изменилась: совпадает с прежним оракулом Swiss.
        assert!(
            angular_difference_arcsec(mean_pos.longitude().degrees(), case.mean_lon_deg) < 2.0,
            "{}-{:02}-{:02}: mean Lilith lon changed",
            case.year,
            case.month,
            case.day
        );
        assert!(
            (mean_pos.latitude().degrees() - case.mean_lat_deg).abs() * 3600.0 < 0.1,
            "{}-{:02}-{:02}: mean Lilith lat changed",
            case.year,
            case.month,
            case.day
        );
        assert_eq!(mean_pos.motion(), Some(Motion::Direct));

        // Оскулирующая Лилит колеблется вокруг средней на градусы.
        let mean_true_diff = angular_difference_arcsec(
            true_pos.longitude().degrees(),
            mean_pos.longitude().degrees(),
        ) / 3600.0;
        max_mean_true_diff = max_mean_true_diff.max(mean_true_diff);
        assert!(
            mean_true_diff > 0.5,
            "{}-{:02}-{:02}: true and mean Lilith too close: {mean_true_diff:.3}°",
            case.year,
            case.month,
            case.day
        );
        eprintln!(
            "{}-{:02}-{:02}: true dlon={lon_diff:.2}\" dlat={lat_diff:.2}\" dspeed={speed_diff:.5}°/d; mean/true={mean_true_diff:.2}°",
            case.year, case.month, case.day
        );
    }
    assert!(
        max_mean_true_diff > 5.0,
        "expected osculating amplitude > 5°, got {max_mean_true_diff:.3}°"
    );
    eprintln!(
        "max Octant vs Swiss: true dlon={max_lon_diff:.2}\" dlat={max_lat_diff:.2}\" dspeed={max_speed_diff:.5}°/d; mean/true={max_mean_true_diff:.2}°"
    );
}

#[test]
fn true_lilith_boundary_uses_one_sided_speed() {
    let (_directory, ephemeris) = open_vendor();
    // Вблизи начала гарантированного диапазона шаг назад (−0.01 сут)
    // выходит за [1600, 2401) TT: скорость должна считаться односторонней
    // разностью, а не падать с ошибкой.
    let start = moment_utc(1600, 1, 1, 0);
    let at_start = true_lilith(&ephemeris, &start).expect("true Lilith at start");
    assert!(at_start.longitude().degrees().is_finite());
    let start_speed = at_start
        .longitude_speed_deg_per_day()
        .expect("one-sided speed at start");
    assert!(start_speed.is_finite());
    assert!(at_start.motion().is_some());

    let end = moment_utc(2400, 12, 31, 22);
    let near_end = true_lilith(&ephemeris, &end).expect("true Lilith near end");
    assert!(near_end.longitude().degrees().is_finite());
    assert!(
        near_end
            .longitude_speed_deg_per_day()
            .expect("speed near end")
            .is_finite()
    );
    assert!(near_end.motion().is_some());
}

#[test]
fn chart_supports_mean_and_true_lilith_across_zodiacs() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let moment = birth.moment();
    let points = point_set_with_both_lilith();
    assert!(points.contains(EphemerisPoint::Lilith(LilithKind::Mean)));
    assert!(points.contains(EphemerisPoint::Lilith(LilithKind::True)));

    let tropical_true = true_lilith(&ephemeris, moment).expect("tropical true Lilith");
    let tropical_mean = mean_lilith(moment).expect("tropical mean Lilith");
    assert!(
        angular_difference_arcsec(
            tropical_true.longitude().degrees(),
            tropical_mean.longitude().degrees()
        ) > 3600.0,
        "true and mean Lilith must differ by more than 1 degree"
    );

    let zodiacs = [
        Zodiac::Tropical,
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::MeanNorth),
        Zodiac::Draconic(DraconicNode::TrueNorth),
    ];
    let mut tropical_lat_speed = None;

    for zodiac in zodiacs {
        let chart = NatalChart::builder(&ephemeris, &birth)
            .points(points)
            .zodiac(zodiac)
            .aspects(AspectOptions::none())
            .build()
            .expect("chart with Mean+True Lilith");
        assert_eq!(chart.zodiac(), zodiac);
        // 9 тел (без Pluto) + 4 узла + 2 Лилит + 6 углов + 7 жребиев.
        assert_eq!(chart.positions().len(), 28);
        let offset = chart.zodiac_offset_degrees().unwrap_or(0.0);
        if matches!(zodiac, Zodiac::Tropical) {
            assert!(chart.zodiac_offset_degrees().is_none());
        } else {
            assert!(chart.zodiac_offset_degrees().is_some());
        }

        for (kind, derived, tropical_lon) in [
            (LilithKind::Mean, tropical_mean, tropical_mean.longitude()),
            (LilithKind::True, tropical_true, tropical_true.longitude()),
        ] {
            let point = ChartPoint::Lilith(kind);
            let position = chart
                .position(point)
                .unwrap_or_else(|| panic!("missing {point:?} in {zodiac:?}"));
            let expected_lon = norm360(tropical_lon.degrees() - offset);
            let lon_diff = angular_difference_arcsec(position.longitude().degrees(), expected_lon);
            assert!(
                lon_diff < 1.0e-6,
                "{zodiac:?} {kind:?}: projected lon diff={lon_diff}\" expected={expected_lon} actual={}",
                position.longitude().degrees()
            );
            assert!((position.latitude().degrees() - derived.latitude().degrees()).abs() < 1.0e-12);
            assert_eq!(
                position.longitude_speed_deg_per_day(),
                derived.longitude_speed_deg_per_day()
            );
            assert_eq!(position.motion(), derived.motion());
            assert_eq!(position.origin(), PositionOrigin::Derived);
            assert!(position.distance_au().is_none());
            assert_eq!(
                position.house(),
                chart.houses().house_of(position.longitude())
            );

            if matches!(zodiac, Zodiac::Tropical) {
                let current = (
                    position.latitude().degrees(),
                    position.longitude_speed_deg_per_day(),
                    position.motion(),
                );
                if kind == LilithKind::True {
                    tropical_lat_speed = Some(current);
                }
            }
        }
        // Лабораторные значения широты/скорости/движения не зависят от зодиака.
        if !matches!(zodiac, Zodiac::Tropical) {
            let (lat, speed, motion) = tropical_lat_speed.expect("tropical baseline set");
            let true_pos = chart
                .position(ChartPoint::Lilith(LilithKind::True))
                .expect("true Lilith");
            assert!((true_pos.latitude().degrees() - lat).abs() < 1.0e-12);
            assert_eq!(true_pos.longitude_speed_deg_per_day(), speed);
            assert_eq!(true_pos.motion(), motion);
        }
        eprintln!(
            "{zodiac:?}: offset={offset:.6} mean={:.6} true={:.6}",
            chart
                .position(ChartPoint::Lilith(LilithKind::Mean))
                .expect("mean Lilith")
                .longitude()
                .degrees(),
            chart
                .position(ChartPoint::Lilith(LilithKind::True))
                .expect("true Lilith")
                .longitude()
                .degrees()
        );
    }

    // PointSet с одной True Lilith (без Mean) тоже строится.
    let only_true_chart = NatalChart::builder(&ephemeris, &birth)
        .points(point_set_only(EphemerisPoint::Lilith(LilithKind::True)))
        .aspects(AspectOptions::none())
        .build()
        .expect("chart with only True Lilith");
    assert!(
        only_true_chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_some()
    );
    assert!(
        only_true_chart
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .is_none()
    );
    // В наборе только True Lilith: 1 Лилит + 6 углов + 7 жребиев.
    assert_eq!(only_true_chart.positions().len(), 14);
}

#[test]
fn batch_with_true_lilith_matches_sequential() {
    let (_directory, ephemeris) = open_vendor();
    let options = ChartOptions::new()
        .points(point_set_with_both_lilith())
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .aspects(AspectOptions::none());
    let births = [
        birth_utc("2000-01-01T12:00:00", 51.5, 0.0),
        birth_utc("2024-01-01T00:00:00", 55.7558, 37.6173),
    ];
    let batch = NatalChart::batch(&ephemeris, &births, &options).expect("batch");
    assert_eq!(batch.len(), births.len());
    for (chart, birth) in batch.iter().zip(&births) {
        assert_eq!(
            chart,
            &NatalChart::compute(&ephemeris, birth, &options).expect("chart")
        );
        let true_pos = chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("true Lilith in batch");
        let mean_pos = chart
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .expect("mean Lilith in batch");
        assert_eq!(true_pos.origin(), PositionOrigin::Derived);
        assert_eq!(mean_pos.origin(), PositionOrigin::Derived);
        assert!(true_pos.longitude_speed_deg_per_day().is_some());
        assert!(true_pos.motion().is_some());
        assert_ne!(true_pos.longitude(), mean_pos.longitude());
        assert_eq!(
            true_pos.house(),
            chart.houses().house_of(true_pos.longitude())
        );
    }
}

#[test]
fn true_lilith_errors_are_propagated() {
    struct MoonFailingEphemeris {
        info: EphemerisInfo,
        body_infos: Vec<BodyInfo>,
        sun: BarycentricState,
        earth: BarycentricState,
        valid_start: JulianDate<Tdb>,
        valid_end: JulianDate<Tdb>,
    }

    impl MoonFailingEphemeris {
        fn new() -> Self {
            let valid_start = JulianDate::<Tdb>::from_jd(2_305_447.5).unwrap();
            let valid_end = JulianDate::<Tdb>::from_jd(2_598_007.5).unwrap();
            let validity = ValidityWindow::new(valid_start, valid_end).unwrap();
            let body_infos = vec![
                BodyInfo::new(Body::Sun, "TEST_SUN", validity, Accuracy::unspecified()).unwrap(),
            ];
            let info = EphemerisInfo::new(
                "moon-failing-test",
                "synthetic failing Moon",
                None,
                "BarycentricEclipticJ2000",
                "TDB",
            )
            .unwrap();
            Self {
                info,
                body_infos,
                sun: BarycentricState::new([1.0, 0.0, 0.0], [0.0, 0.017, 0.0]).unwrap(),
                earth: BarycentricState::new([0.0; 3], [0.0; 3]).unwrap(),
                valid_start,
                valid_end,
            }
        }

        fn out_of_validity(&self, time: JulianDate<Tdb>) -> EphemerisError {
            EphemerisError::OutOfValidity {
                body: Body::Moon,
                requested_tdb: time,
                valid_start_tdb: self.valid_start,
                valid_end_tdb: self.valid_end,
            }
        }
    }

    impl Ephemeris for MoonFailingEphemeris {
        fn info(&self) -> &EphemerisInfo {
            &self.info
        }

        fn body_info(&self, body: Body) -> Option<&BodyInfo> {
            self.body_infos.iter().find(|info| info.body() == body)
        }

        fn earth_state(&self, _time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
            Ok(self.earth)
        }

        fn state(
            &self,
            body: Body,
            time: JulianDate<Tdb>,
        ) -> Result<BarycentricState, EphemerisError> {
            if body == Body::Sun {
                Ok(self.sun)
            } else {
                Err(self.out_of_validity(time))
            }
        }

        fn moon_geocentric_state(
            &self,
            time: JulianDate<Tdb>,
        ) -> Result<BarycentricState, EphemerisError> {
            Err(self.out_of_validity(time))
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
            for (time_index, &time) in times.iter().enumerate() {
                for (body_index, &body) in bodies.iter().enumerate() {
                    out[time_index * bodies.len() + body_index] = self.state(body, time)?;
                }
            }
            Ok(())
        }
    }

    let ephemeris = MoonFailingEphemeris::new();
    let moment = moment_utc(2000, 1, 1, 0);
    assert!(matches!(
        true_lilith(&ephemeris, &moment),
        Err(Error::Ephemeris(EphemerisError::OutOfValidity {
            body: Body::Moon,
            ..
        }))
    ));
    assert!(matches!(
        lilith_position(&ephemeris, &moment, LilithKind::True),
        Err(Error::Ephemeris(EphemerisError::OutOfValidity {
            body: Body::Moon,
            ..
        }))
    ));
    // Mean Lilith не зависит от эфемериды и остаётся доступной.
    assert!(lilith_position(&ephemeris, &moment, LilithKind::Mean).is_ok());

    // Ошибка эфемериды при расчёте карты с True Lilith пробрасывается.
    let birth = birth_utc("2000-01-01T00:00:00", 51.5, 0.0);
    let options = ChartOptions::new()
        .points(point_set_only(EphemerisPoint::Lilith(LilithKind::True)))
        .aspects(AspectOptions::none());
    assert!(matches!(
        NatalChart::compute(&ephemeris, &birth, &options),
        Err(Error::Ephemeris(EphemerisError::OutOfValidity {
            body: Body::Moon,
            ..
        }))
    ));
}

#[cfg(feature = "serde")]
#[test]
fn true_lilith_serde_roundtrip_and_validation() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let points = point_set_with_both_lilith();
    let chart = NatalChart::builder(&ephemeris, &birth)
        .points(points)
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .aspects(AspectOptions::none())
        .build()
        .expect("chart for serde");
    assert!(
        chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_some()
    );

    // Enum-значения и точка с True сериализуются/десериализуются.
    let kind_json = serde_json::to_value(LilithKind::True).unwrap();
    assert_eq!(kind_json, serde_json::json!("True"));
    let kind: LilithKind = serde_json::from_value(kind_json).unwrap();
    assert_eq!(kind, LilithKind::True);
    let chart_point: ChartPoint =
        serde_json::from_value(serde_json::to_value(ChartPoint::Lilith(LilithKind::True)).unwrap())
            .unwrap();
    assert_eq!(chart_point, ChartPoint::Lilith(LilithKind::True));
    let ephem_point: EphemerisPoint = serde_json::from_value(
        serde_json::to_value(EphemerisPoint::Lilith(LilithKind::True)).unwrap(),
    )
    .unwrap();
    assert_eq!(ephem_point, EphemerisPoint::Lilith(LilithKind::True));

    // PointSet с Mean+True: канонический порядок Mean, True.
    let points_json = serde_json::to_value(points).unwrap();
    let array = points_json.as_array().expect("point set array");
    let mean_index = array
        .iter()
        .position(|value| value == &serde_json::json!({"Lilith": "Mean"}))
        .expect("Mean Lilith in serialized point set");
    let true_index = array
        .iter()
        .position(|value| value == &serde_json::json!({"Lilith": "True"}))
        .expect("True Lilith in serialized point set");
    assert!(mean_index < true_index);
    let restored_points: PointSet = serde_json::from_value(points_json).unwrap();
    assert_eq!(restored_points, points);
    assert!(
        serde_json::from_value::<PointSet>(serde_json::json!([
            {"Lilith": "True"},
            {"Lilith": "Mean"}
        ]))
        .is_err()
    );

    // Карта с Mean+True: полный round-trip.
    let chart_json = serde_json::to_value(&chart).unwrap();
    let restored: NatalChart = serde_json::from_value(chart_json.clone()).unwrap();
    assert_eq!(restored, chart);
    assert_eq!(
        restored
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("true Lilith after round-trip")
            .longitude(),
        chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("true Lilith before round-trip")
            .longitude()
    );

    // Валидация: запрошенная True Lilith обязана присутствовать в positions.
    let mut missing_true = chart_json.clone();
    let positions = missing_true["positions"]
        .as_array_mut()
        .expect("positions array");
    let before = positions.len();
    positions.retain(|position| position["point"] != serde_json::json!({"Lilith": "True"}));
    assert_eq!(positions.len(), before - 1);
    assert!(serde_json::from_value::<NatalChart>(missing_true).is_err());

    // Валидация: незапрошенная True Lilith не должна появляться.
    let birth_without_true = birth.clone();
    let chart_without_true = NatalChart::builder(&ephemeris, &birth_without_true)
        .points(PointSet::default_chart())
        .aspects(AspectOptions::none())
        .build()
        .expect("chart without True Lilith");
    assert!(
        chart_without_true
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_none()
    );
    let mut unexpected_true = serde_json::to_value(&chart_without_true).unwrap();
    let extra_position = serde_json::to_value(
        chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("true Lilith position"),
    )
    .unwrap();
    unexpected_true["positions"]
        .as_array_mut()
        .expect("positions array")
        .push(extra_position);
    assert!(serde_json::from_value::<NatalChart>(unexpected_true).is_err());
}

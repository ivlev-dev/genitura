#![cfg(feature = "octant")]

//! Интеграционные тесты фиктивной точки Селена (Белая Луна): явная
//! конвенция, `selena_position`, `NatalChart` во всех зодиаках, дома,
//! аспекты, пользовательская конвенция, батч и ошибки параметров.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::astro::apparent_position;
use genitura::prelude::*;
use genitura::{Error, InputError};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-selena-test-{}-{id}", std::process::id()));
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

fn birth_utc(text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(text).expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn norm360(value: f64) -> f64 {
    let remainder = value.rem_euclid(360.0);
    if remainder == 0.0 { 0.0 } else { remainder }
}

fn angular_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

#[test]
fn default_convention_reference_values_and_properties() {
    let convention = SelenaConvention::default();
    assert_eq!(convention.epoch_jd_tt(), 2_451_544.5);
    assert_eq!(convention.longitude_at_epoch_deg(), 242.22);
    assert_eq!(convention.period_days(), 7.0 * 365.25);
    let expected_speed = 360.0 / (7.0 * 365.25);
    assert!((convention.speed_deg_per_day() - expected_speed).abs() < 1e-15);

    // Условная конвенция: 242.22° на 2000-01-01T00:00:00 TT, затем
    // равномерный ход ~0.140803°/сут (51.44°/год).
    let mut previous_unwrapped = f64::NEG_INFINITY;
    for text in [
        "2000-01-01T00:00:00",
        "2010-06-15T12:00:00",
        "2024-07-15T12:30:00",
    ] {
        let civil = CivilDateTime::parse_iso(text).expect("civil");
        let moment =
            Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap();
        let position = selena_position(&moment, &convention).expect("Selena");
        let jd_tt = moment.tt().to_jd();
        let unwrapped = 242.22 + expected_speed * (jd_tt - 2_451_544.5);
        let reference = norm360(unwrapped);
        assert!(
            angular_difference_arcsec(position.longitude().degrees(), reference) < 1e-6,
            "{text}: actual={} reference={reference}",
            position.longitude().degrees()
        );
        assert!(unwrapped > previous_unwrapped);
        previous_unwrapped = unwrapped;
        assert_eq!(position.latitude().degrees(), 0.0);
        assert!(position.latitude().degrees().is_sign_positive());
        assert_eq!(
            position.longitude_speed_deg_per_day(),
            Some(convention.speed_deg_per_day())
        );
        assert_eq!(position.motion(), Some(Motion::Direct));
    }

    // Для 2000-01-01 UTC TT отличается от UTC на ~64 с; долгота около 242.22°.
    let epoch_moment = moment_utc(2000, 1, 1, 0, 0, 0);
    let epoch_position = selena_position(&epoch_moment, &convention).unwrap();
    assert!(
        angular_difference_arcsec(epoch_position.longitude().degrees(), 242.22) < 1.0,
        "longitude at 2000-01-01 UTC should be near 242.22° (TT−UTC ≈ 64 s → ~0.38″), got {}",
        epoch_position.longitude().degrees()
    );
    let direct_epoch = convention.longitude_at(2_451_544.5).unwrap();
    assert_eq!(direct_epoch.degrees(), 242.22);
}

#[test]
fn custom_convention_and_invalid_parameters() {
    let moment = moment_utc(2024, 7, 15, 12, 30, 0);
    let default = selena_position(&moment, &SelenaConvention::default()).expect("default");
    let convention =
        SelenaConvention::mean_seven_year(moment.tt().to_jd(), 12.5).expect("custom convention");
    let custom = selena_position(&moment, &convention).expect("custom Selena");
    assert!(
        angular_difference_arcsec(custom.longitude().degrees(), 12.5) < 0.001,
        "epoch convention should place Selena at 12.5°, got {}",
        custom.longitude().degrees()
    );
    assert_ne!(default.longitude(), custom.longitude());

    let uniform = SelenaConvention::uniform(moment.tt().to_jd(), 15.0, 365.25).expect("uniform");
    let uniform_position = selena_position(&moment, &uniform).expect("uniform Selena");
    assert!(
        (uniform_position.longitude_speed_deg_per_day().unwrap() - 360.0 / 365.25).abs() < 1e-12
    );
    assert_eq!(uniform_position.motion(), Some(Motion::Direct));

    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            SelenaConvention::mean_seven_year(bad, 0.0),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            SelenaConvention::mean_seven_year(0.0, bad),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            SelenaConvention::uniform(0.0, 0.0, bad),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
    for bad_period in [0.0, -1.0, -0.0] {
        assert!(matches!(
            SelenaConvention::uniform(0.0, 0.0, bad_period),
            Err(Error::Input(InputError::OutOfRange { .. }))
        ));
    }
}

#[test]
fn natal_chart_supports_selena_across_zodiacs_houses_aspects_and_batch() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2000-01-01T12:00:00", 51.5, 0.0);
    let moment = birth.moment();
    let points = PointSet::default_chart().with(EphemerisPoint::Selena);
    assert!(points.contains(EphemerisPoint::Selena));
    assert!(!PointSet::default_chart().contains(EphemerisPoint::Selena));
    assert!(!PointSet::all_bodies().contains(EphemerisPoint::Selena));

    // По умолчанию Селены в карте нет, даже при заданной конвенции.
    let without_selena = NatalChart::builder(&ephemeris, &birth)
        .build()
        .expect("default chart");
    assert!(without_selena.position(ChartPoint::Selena).is_none());

    let convention = SelenaConvention::default();
    let tropical_selena = selena_position(moment, &convention).expect("Selena");

    let zodiacs = [
        Zodiac::Tropical,
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::MeanNorth),
        Zodiac::Draconic(DraconicNode::TrueNorth),
    ];
    for zodiac in zodiacs {
        let chart = NatalChart::builder(&ephemeris, &birth)
            .points(points)
            .zodiac(zodiac)
            .aspects(AspectOptions::none())
            .build()
            .expect("chart with Selena");
        // 9 тел (без Pluto) + 4 узла + Mean Lilith + Selena + 6 углов + 7 жребиев.
        assert_eq!(chart.positions().len(), 28, "{zodiac:?}");
        let offset = chart.zodiac_offset_degrees().unwrap_or(0.0);
        let position = chart
            .position(ChartPoint::Selena)
            .unwrap_or_else(|| panic!("missing Selena in {zodiac:?}"));
        let expected = norm360(tropical_selena.longitude().degrees() - offset);
        let diff = angular_difference_arcsec(position.longitude().degrees(), expected);
        assert!(diff < 1e-6, "{zodiac:?}: Selena lon diff={diff}\"");
        assert_eq!(position.point(), ChartPoint::Selena);
        assert_eq!(position.latitude().degrees(), 0.0);
        assert!(position.latitude().degrees().is_sign_positive());
        assert_eq!(
            position.longitude_speed_deg_per_day(),
            Some(convention.speed_deg_per_day())
        );
        assert_eq!(position.motion(), Some(Motion::Direct));
        assert_eq!(position.origin(), PositionOrigin::Derived);
        assert!(position.distance_au().is_none());
        assert_eq!(
            position.house(),
            chart.houses().house_of(position.longitude())
        );
        // Селена присутствует в позициях в каноническом порядке (после Лилит).
        let lilith_index = chart
            .positions()
            .iter()
            .position(|item| item.point() == ChartPoint::Lilith(LilithKind::Mean))
            .unwrap();
        let selena_index = chart
            .positions()
            .iter()
            .position(|item| item.point() == ChartPoint::Selena)
            .unwrap();
        assert!(lilith_index < selena_index);
    }

    // Пользовательская конвенция сдвигает долготу Селены в карте, а при
    // совпадении с Солнцем Селена участвует в аспектах (соединение).
    let sun = apparent_position(&ephemeris, moment, None, Body::Sun).expect("Sun");
    let user_convention =
        SelenaConvention::mean_seven_year(moment.tt().to_jd(), sun.longitude().degrees())
            .expect("user convention");
    let chart = NatalChart::builder(&ephemeris, &birth)
        .points(points)
        .selena_convention(user_convention)
        .build()
        .expect("chart with user Selena convention");
    assert_eq!(chart.options().get_selena_convention(), user_convention);
    let selena_position_in_chart = chart.position(ChartPoint::Selena).expect("Selena");
    assert!(
        angular_difference_arcsec(
            selena_position_in_chart.longitude().degrees(),
            sun.longitude().degrees()
        ) < 0.001
    );
    assert_ne!(
        selena_position_in_chart.longitude(),
        tropical_selena.longitude()
    );
    assert!(
        chart.aspects().iter().any(|aspect| {
            aspect.kind() == AspectKind::Conjunction
                && ((aspect.first() == ChartPoint::Body(Body::Sun)
                    && aspect.second() == ChartPoint::Selena)
                    || (aspect.first() == ChartPoint::Selena
                        && aspect.second() == ChartPoint::Body(Body::Sun)))
        }),
        "Selena must participate in aspects"
    );

    // Батч с Selena совпадает с одиночным расчётом.
    let options = ChartOptions::new()
        .points(points)
        .selena_convention(convention);
    let birth2 = birth_utc("2010-06-15T12:00:00", 55.7558, 37.6173);
    let births = vec![birth.clone(), birth2];
    let batch = NatalChart::batch(&ephemeris, &births, &options).expect("batch");
    assert_eq!(batch.len(), 2);
    let single = NatalChart::compute(&ephemeris, &birth, &options).expect("single");
    assert_eq!(batch[0], single);
    for chart in &batch {
        assert!(chart.position(ChartPoint::Selena).is_some());
    }
}

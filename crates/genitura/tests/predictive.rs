//! Интеграционные тесты фасада `genitura::predictive` (v0.3-Western):
//! доступность реэкспортов/модуля/`prelude` и сквозной сценарий на
//! vendor-данных Octant.

use genitura::prelude::*;

fn assert_type<T>() {}

#[test]
fn facade_predictive_reexports_and_prelude_are_available() {
    // Модуль `genitura::predictive` доступен и совпадает с корневыми
    // реэкспортами.
    let options: genitura::predictive::TransitOptions = TransitOptions::default();
    assert!(options.get_frame().is_none());
    let progression: genitura::predictive::ProgressionOptions = ProgressionOptions::default();
    assert_eq!(
        progression.get_year_length(),
        ProgressionYearLength::Tropical
    );
    assert_eq!(progression.get_angles(), ProgressedAngles::None);
    let returns: genitura::predictive::ReturnOptions = ReturnOptions::default();
    assert_eq!(
        returns.get_tolerance_seconds(),
        genitura::DEFAULT_RETURN_TOLERANCE_SECONDS
    );

    let _: ApplyingState = ApplyingState::Unknown;
    let _: ReturnKind = ReturnKind::Lunar;
    let _: genitura::ApplyingState = genitura::predictive::ApplyingState::Separating;
    let _: genitura::ReturnKind = genitura::predictive::ReturnKind::Solar;

    assert_type::<TransitChart>();
    assert_type::<TransitAspect>();
    assert_type::<TransitOptions>();
    assert_type::<PredictivePosition>();
    assert_type::<ProgressedChart>();
    assert_type::<ProgressionOptions>();
    assert_type::<ProgressionYearLength>();
    assert_type::<ProgressedAngles>();
    assert_type::<ProgressedAngleValues>();
    assert_type::<genitura::SolarReturn>();
    assert_type::<genitura::LunarReturn>();
    assert_type::<DirectedChart>();
    assert_type::<SolarArcOptions>();
    assert_type::<ReturnChart>();
    assert_type::<ReturnOptions>();
    assert_type::<ReturnKind>();

    // Функции доступны и через корень, и через `prelude`, и через модуль.
    let _ = (
        transit_chart,
        secondary_progressions,
        secondary_progressions_at,
        solar_arc_directions,
        solar_arc_directions_at,
        solar_return,
        solar_return_after,
        lunar_return,
    );
    let _ = genitura::predictive::transit_chart;
    let _ = genitura::solar_return;
}

#[cfg(feature = "octant")]
mod vendor_scenario {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use genitura::prelude::*;
    use genitura::{OctantConfig, OctantEphemeris, PlanetTheory};

    struct TempDataDir {
        path: PathBuf,
    }

    impl TempDataDir {
        fn vendor_octant() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "genitura-predictive-facade-test-{}-{id}",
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

    fn angular_difference_arcsec(actual: f64, expected: f64) -> f64 {
        let diff = (actual - expected + 180.0).rem_euclid(360.0) - 180.0;
        diff * 3600.0
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64, context: &str) {
        let diff = (actual - expected).abs();
        assert!(
            diff <= tolerance,
            "{context}: actual {actual:.15}, expected {expected:.15}, diff {diff:.3e}"
        );
    }

    #[test]
    fn facade_predictive_vendor_end_to_end() {
        let directory = TempDataDir::vendor_octant();
        let ephemeris =
            OctantEphemeris::open_with_config(directory.path(), &vsop87_config_without_pluto())
                .expect("open Octant with VSOP87-only configuration");

        let natal_civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil");
        let birth = BirthData::builder()
            .local(natal_civil, TimeZone::Utc)
            .observer(observer(51.5, 0.0))
            .build()
            .expect("birth data");
        let natal =
            NatalChart::compute(&ephemeris, &birth, &ChartOptions::new()).expect("natal chart");

        // Транзит в зодиаке натальной карты.
        let transit_moment = moment_utc("2024-01-01T00:00:00");
        let transit = transit_chart(
            &ephemeris,
            &natal,
            &transit_moment,
            None,
            &TransitOptions::default(),
        )
        .expect("transit chart");
        assert_eq!(transit.zodiac(), Zodiac::Tropical);
        assert_eq!(transit.positions().len(), 9);
        let transit_sun = transit
            .position(ChartPoint::Body(Body::Sun))
            .expect("transit Sun");
        let expected_sun =
            apparent_position(&ephemeris, &transit_moment, None, Body::Sun).expect("apparent Sun");
        assert_close(
            transit_sun.longitude().degrees(),
            expected_sun.longitude().degrees(),
            1e-12,
            "transit Sun longitude",
        );

        // Вторичная прогрессия на 10 лет вперёд.
        let target = JulianDate::<Utc>::from_jd(
            natal.moment().utc().to_jd() + 10.0 * ProgressionYearLength::Tropical.days(),
        )
        .expect("progression target");
        let progressed =
            secondary_progressions(&natal, &ephemeris, target, &ProgressionOptions::default())
                .expect("progressed chart");
        assert!((progressed.age_years() - 10.0).abs() < 1e-9);
        let progressed_sun = progressed
            .position(ChartPoint::Body(Body::Sun))
            .expect("progressed Sun");
        let expected_progressed_sun =
            apparent_position(&ephemeris, progressed.moment(), None, Body::Sun)
                .expect("apparent progressed Sun");
        assert_close(
            progressed_sun.longitude().degrees(),
            expected_progressed_sun.longitude().degrees(),
            1e-12,
            "progressed Sun longitude",
        );

        // Соляр 2024: карта возврата строится в зодиаке натальной карты.
        let solar = solar_return(&natal, &ephemeris, 2024, &ReturnOptions::default())
            .expect("solar return 2024");
        assert_eq!(solar.kind(), ReturnKind::Solar);
        assert_eq!(solar.zodiac(), Zodiac::Tropical);
        assert!(solar.deviation_arcsec().abs() < 1.0);
        let natal_sun = natal
            .position(ChartPoint::Body(Body::Sun))
            .expect("natal Sun")
            .longitude()
            .degrees();
        let return_sun = solar
            .chart()
            .position(ChartPoint::Body(Body::Sun))
            .expect("return Sun")
            .longitude()
            .degrees();
        assert!(
            angular_difference_arcsec(return_sun, natal_sun).abs() < 1.0,
            "return Sun {return_sun}° vs natal Sun {natal_sun}°"
        );
    }
}

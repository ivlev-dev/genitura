//! Интеграционные тесты фасада для Шадбалы и Дрик-балы: доступность через
//! корень/`prelude`/`genitura::vedic`, сквозной расчёт на синтетической и
//! реальной (vendor Octant) картах, метаданные `VedicChart`, опции, ошибки и
//! serde. Детальные BPHS-формулы проверяются в `genitura-vedic`; здесь —
//! фасад, инварианты результата и интеграция с `NatalChart`.

use genitura::prelude::*;
use genitura::vedic::{PointEphemeris, VedicChart, shadbala as vedic_shadbala};
use genitura::{
    CheshtaMotion, CheshtaSource, DrikBalaScheme, Error, InputError, MissingCheshtaPolicy,
    MoolatrikonaScope, SHADBALA_GRAHAS, SHADBALA_REQUIRED_MINIMUM_VIRUPAS, SaptavargajaScheme,
    VIRUPAS_PER_RUPA, required_minimum_virupas,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn latitude(degrees: f64) -> EclipticLatitude {
    EclipticLatitude::from_degrees(degrees).expect("valid latitude")
}

fn moment_utc(text: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(text).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn point_for(graha: Graha) -> ChartPoint {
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
        _ => panic!("unsupported graha in facade test"),
    }
}

/// Синтетическая карта: Лагна 0° Овна, семь грах в точках экзальтации,
/// полдень субботы 2000-01-01 UTC. Без эфемеридных сведений точек.
fn reference_chart() -> VedicChart {
    let placements = [
        (Graha::Sun, 10.0),
        (Graha::Moon, 33.0),
        (Graha::Mars, 298.0),
        (Graha::Mercury, 165.0),
        (Graha::Jupiter, 95.0),
        (Graha::Venus, 357.0),
        (Graha::Saturn, 200.0),
    ];
    let points: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, degrees)| (point_for(graha), longitude(degrees)))
        .collect();
    VedicChart::from_placements(
        moment_utc("2000-01-01T12:00:00"),
        longitude(0.0),
        &points,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

fn assert_invalid_field(error: Error, expected: &str) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. })
        | Error::Input(InputError::NonFinite { field })
        | Error::Input(InputError::OutOfRange { field }) => assert_eq!(field, expected),
        other => panic!("unexpected error: {other:?}"),
    }
}

fn assert_close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{label}: expected {expected}, got {actual}"
    );
}

#[test]
fn facade_exports_shadbala_from_root_prelude_and_vedic() {
    // Корень `genitura::*`: все ключевые типы/константы/функции.
    let root_fn: fn(
        &genitura::VedicChart,
        &genitura::ShadbalaOptions,
    ) -> Result<genitura::Shadbala, Error> = genitura::shadbala;
    let _: Option<&genitura::PlanetShadbala> = None;
    let _: Option<&genitura::SthanaBala> = None;
    let _: Option<&genitura::KalaBala> = None;
    let _: Option<&genitura::CheshtaBala> = None;
    let _: Option<&genitura::DrikBala> = None;
    let _: Option<&genitura::DrikAspect> = None;
    let _: Option<&genitura::YuddhaEvent> = None;
    let _: Option<&genitura::SaptavargajaPart> = None;
    let _: Option<&genitura::SaptavargajaDignity> = None;
    let _: Option<&genitura::SaptavargajaScheme> = None;
    let _: Option<&genitura::MoolatrikonaScope> = None;
    let _: Option<&genitura::CheshtaSource> = None;
    let _: Option<&genitura::CheshtaMotion> = None;
    let _: Option<&genitura::MissingCheshtaPolicy> = None;
    let _: Option<&genitura::YuddhaRule> = None;
    let _: Option<&genitura::DrikBalaScheme> = None;
    let _: Option<&genitura::VarshaMasaDinaHoraBala> = None;
    let required_fn: fn(Graha) -> Option<f64> = genitura::required_minimum_virupas;
    assert_eq!(genitura::SHADBALA_GRAHAS.len(), 7);
    assert_eq!(genitura::SHADBALA_REQUIRED_MINIMUM_VIRUPAS.len(), 7);
    assert_eq!(genitura::VIRUPAS_PER_RUPA, 60.0);
    assert_eq!(required_fn(Graha::Sun), Some(390.0));
    assert_eq!(required_fn(Graha::Rahu), None);

    // `prelude::*`: основное подмножество (имена пришли через `use ...prelude::*`).
    let prelude_fn: fn(&VedicChart, &ShadbalaOptions) -> Result<Shadbala, Error> = shadbala;
    let _: Option<&PlanetShadbala> = None;
    let _: Option<&SthanaBala> = None;
    let _: Option<&KalaBala> = None;
    let _: Option<&CheshtaBala> = None;
    let _: Option<&DrikBala> = None;

    // Профильный модуль `genitura::vedic::*`.
    let vedic_fn: fn(
        &genitura::vedic::VedicChart,
        &genitura::vedic::ShadbalaOptions,
    ) -> Result<genitura::vedic::Shadbala, Error> = vedic_shadbala;
    let _: Option<&genitura::vedic::DrikBalaScheme> = None;

    // Функции указывают на одну и ту же реализацию.
    let chart = reference_chart();
    let options = ShadbalaOptions::new();
    assert_eq!(
        root_fn(&chart, &options).expect("root shadbala"),
        prelude_fn(&chart, &options).expect("prelude shadbala")
    );
    assert_eq!(
        root_fn(&chart, &options).expect("root shadbala"),
        vedic_fn(&chart, &options).expect("vedic shadbala")
    );
}

#[test]
fn synthetic_shadbala_invariants_units_and_required_minimums() {
    let chart = reference_chart();
    let options = ShadbalaOptions::new();
    let result = shadbala(&chart, &options).expect("shadbala");
    assert_eq!(result.options(), options);
    assert_eq!(result.planets().len(), 7);
    assert_eq!(result.iter().count(), 7);
    assert!(result.planet(Graha::Rahu).is_none());
    assert!(result.planet(Graha::Ketu).is_none());

    for (index, graha) in SHADBALA_GRAHAS.iter().copied().enumerate() {
        assert_eq!(result.planets()[index].graha(), graha);
        assert_eq!(result.planet(graha).map(|p| p.graha()), Some(graha));
        let planet = result.planet(graha).expect("planet result");
        assert_eq!(
            required_minimum_virupas(graha),
            Some(SHADBALA_REQUIRED_MINIMUM_VIRUPAS[index])
        );

        let sthana = planet.sthana();
        let kala = planet.kala();
        let vmdh = kala.varsha_masa_dina_hora();
        let cheshta = planet.cheshta();
        let drik = planet.drik();
        for (value, label) in [
            (planet.sthana().uchcha_bala(), "uchcha"),
            (sthana.saptavargaja_bala(), "saptavargaja"),
            (sthana.ojayugmarasyamsa_bala(), "ojayugma"),
            (sthana.kendradi_bala(), "kendradi"),
            (sthana.drekkana_bala(), "drekkana"),
            (sthana.total_virupas(), "sthana"),
            (planet.dig_bala_virupas(), "dig"),
            (kala.nathonnatha_bala(), "nathonnatha"),
            (kala.paksha_bala(), "paksha"),
            (kala.tribhaga_bala(), "tribhaga"),
            (vmdh.varsha_bala(), "varsha"),
            (vmdh.masa_bala(), "masa"),
            (vmdh.dina_bala(), "dina"),
            (vmdh.hora_bala(), "hora"),
            (kala.ayana_bala(), "ayana"),
            (kala.yuddha_bala(), "yuddha"),
            (kala.total_virupas(), "kala"),
            (cheshta.virupas(), "cheshta"),
            (planet.naisargika_bala_virupas(), "naisargika"),
            (drik.benefic_virupas(), "drik benefic"),
            (drik.malefic_virupas(), "drik malefic"),
            (drik.full_bonus_virupas(), "drik bonus"),
            (drik.total_virupas(), "drik"),
            (planet.total_virupas(), "total"),
            (planet.total_rupas(), "total rupas"),
            (planet.ratio(), "ratio"),
        ] {
            assert!(
                value.is_finite(),
                "{graha:?} {label} is not finite: {value}"
            );
        }

        let sum = sthana.total_virupas()
            + planet.dig_bala_virupas()
            + kala.total_virupas()
            + cheshta.virupas()
            + planet.naisargika_bala_virupas()
            + drik.total_virupas();
        assert_close(planet.total_virupas(), sum, "total component sum");
        assert_close(
            planet.total_rupas(),
            planet.total_virupas() / VIRUPAS_PER_RUPA,
            "total rupas",
        );
        assert_close(
            sthana.total_rupas(),
            sthana.total_virupas() / VIRUPAS_PER_RUPA,
            "sthana rupas",
        );
        assert_close(
            planet.dig_bala_rupas(),
            planet.dig_bala_virupas() / VIRUPAS_PER_RUPA,
            "dig rupas",
        );
        assert_close(
            kala.total_rupas(),
            kala.total_virupas() / VIRUPAS_PER_RUPA,
            "kala rupas",
        );
        assert_close(
            cheshta.rupas(),
            cheshta.virupas() / VIRUPAS_PER_RUPA,
            "cheshta rupas",
        );
        assert_close(
            planet.naisargika_bala_rupas(),
            planet.naisargika_bala_virupas() / VIRUPAS_PER_RUPA,
            "naisargika rupas",
        );
        assert_close(
            drik.total_rupas(),
            drik.total_virupas() / VIRUPAS_PER_RUPA,
            "drik rupas",
        );
        assert_close(
            drik.total_virupas(),
            drik.benefic_virupas() - drik.malefic_virupas() + drik.full_bonus_virupas(),
            "drik sum",
        );

        let required = planet.required_minimum_virupas();
        assert_close(
            required,
            SHADBALA_REQUIRED_MINIMUM_VIRUPAS[index],
            "required minimum",
        );
        assert_close(
            planet.required_minimum_rupas(),
            required / VIRUPAS_PER_RUPA,
            "required rupas",
        );
        assert_close(planet.ratio(), planet.total_virupas() / required, "ratio");
        assert_eq!(
            planet.is_strong(),
            planet.total_virupas() + 1e-9 >= required,
            "{graha:?} is_strong mismatch"
        );
    }
}

#[test]
fn options_change_result_and_invalid_options_are_rejected() {
    let chart = reference_chart();
    let base = shadbala(&chart, &ShadbalaOptions::new()).expect("base shadbala");
    let base_mars = base.planet(Graha::Mars).expect("mars");
    assert_eq!(base_mars.cheshta().source(), CheshtaSource::Missing);
    assert_close(base_mars.cheshta().virupas(), 0.0, "base mars cheshta");

    // Строгая политика отсутствующей Чешты — явная ошибка.
    let strict = ShadbalaOptions::new().with_missing_cheshta(MissingCheshtaPolicy::Error);
    let error = shadbala(&chart, &strict).expect_err("missing cheshta must fail");
    assert_invalid_field(error, "shadbala.cheshta");

    // Явная кендра меняет Чешту Марса: 120 / 3 = 40 вируп.
    let kendra = ShadbalaOptions::new().with_cheshta_kendra(Graha::Mars, 120.0);
    let with_kendra = shadbala(&chart, &kendra).expect("kendra shadbala");
    let mars = with_kendra.planet(Graha::Mars).expect("mars");
    assert_eq!(mars.cheshta().source(), CheshtaSource::Kendra);
    assert_close(mars.cheshta().virupas(), 40.0, "kendra mars cheshta");
    assert!(
        (mars.total_virupas() - base_mars.total_virupas()).abs() > 1.0,
        "kendra option must change total"
    );

    // Схема саптаваргаджи меняет стхана-балу (и итог).
    let sripati = ShadbalaOptions::new()
        .with_saptavargaja_scheme(SaptavargajaScheme::Sripati)
        .with_moolatrikona_scope(MoolatrikonaScope::AllVargas);
    let with_sripati = shadbala(&chart, &sripati).expect("sripati shadbala");
    let sun_base = base.planet(Graha::Sun).expect("sun");
    let sun_sripati = with_sripati.planet(Graha::Sun).expect("sun");
    assert!(
        (sun_sripati.sthana().saptavargaja_bala() - sun_base.sthana().saptavargaja_bala()).abs()
            > 1e-6
    );
    assert!(
        (sun_sripati.total_virupas() - sun_base.total_virupas()).abs() > 1e-6,
        "saptavargaja scheme must change total"
    );

    // Схема Дрик-балы QuarterOnly убирает полную добавку Меркурия/Юпитера.
    let quarter = ShadbalaOptions::new().with_drik_scheme(DrikBalaScheme::QuarterOnly);
    let with_quarter = shadbala(&chart, &quarter).expect("quarter shadbala");
    let sun_base_drik = base.planet(Graha::Sun).expect("sun").drik();
    let sun_quarter_drik = with_quarter.planet(Graha::Sun).expect("sun").drik();
    assert!(sun_base_drik.full_bonus_virupas() > 0.0);
    assert_close(sun_quarter_drik.full_bonus_virupas(), 0.0, "quarter bonus");
    assert!(
        (sun_quarter_drik.total_virupas() - sun_base_drik.total_virupas()).abs() > 1e-6,
        "drik scheme must change drik total"
    );

    // Ошибки валидации опций на фасаде.
    for (options, field) in [
        (
            ShadbalaOptions::new().with_hours_from_midnight(24.0),
            "shadbala.hours_from_midnight",
        ),
        (
            ShadbalaOptions::new().with_day_window(18.0, 6.0),
            "shadbala.sunrise_hour",
        ),
        (
            ShadbalaOptions::new().with_cheshta_kendra(Graha::Rahu, 120.0),
            "shadbala.cheshta_kendra",
        ),
        (
            ShadbalaOptions::new().with_varsha_lord(Some(Graha::Ketu)),
            "shadbala.varsha_lord",
        ),
    ] {
        let error = shadbala(&chart, &options).expect_err("invalid option must fail");
        assert_invalid_field(error, field);
    }

    // Отсутствие одной из семи грах — ошибка `shadbala.graha`.
    let partial = VedicChart::from_placements(
        moment_utc("2000-01-01T12:00:00"),
        longitude(0.0),
        &[
            (ChartPoint::Body(Body::Sun), longitude(10.0)),
            (ChartPoint::Body(Body::Moon), longitude(33.0)),
        ],
        VedicOptions::default(),
    )
    .expect("partial chart");
    let error = shadbala(&partial, &ShadbalaOptions::new()).expect_err("missing grahas");
    assert_invalid_field(error, "shadbala.graha");
}

#[test]
fn synthetic_chart_metadata_getters_and_cheshta_speed_source() {
    let chart = reference_chart();
    let mars_point = point_for(Graha::Mars);
    let ephemeris = PointEphemeris::new()
        .with_latitude(Some(latitude(1.5)))
        .with_distance_au(Some(1.6))
        .with_speed_deg_per_day(Some(-0.2))
        .with_motion(Some(Motion::Retrograde));
    let chart = chart
        .with_point_ephemeris(mars_point, ephemeris)
        .expect("attach ephemeris")
        .with_zodiac_offset_degrees(Some(23.5))
        .expect("attach offset");
    assert_eq!(chart.zodiac_offset_degrees(), Some(23.5));
    let point = chart.point(mars_point).expect("mars point");
    assert_eq!(point.latitude(), Some(latitude(1.5)));
    assert_eq!(point.distance_au(), Some(1.6));
    assert_eq!(point.speed_deg_per_day(), Some(-0.2));
    assert_eq!(point.motion(), Some(Motion::Retrograde));
    assert_eq!(point.ephemeris(), ephemeris);

    // Скорость/направление точки дают Чешту по шкале движения (Vakra = 60).
    let result = shadbala(&chart, &ShadbalaOptions::new()).expect("shadbala");
    let mars = result.planet(Graha::Mars).expect("mars");
    assert_eq!(mars.cheshta().source(), CheshtaSource::SpeedGrade);
    assert_eq!(mars.cheshta().motion_state(), Some(CheshtaMotion::Vakra));
    assert_close(mars.cheshta().virupas(), 60.0, "mars vakra cheshta");
    // Сдвиг зодиака карты используется в аяна-бале без явной опции.
    assert!(result.planet(Graha::Sun).unwrap().kala().ayana_bala() > 0.0);
}

#[cfg(feature = "serde")]
mod serde_tests {
    use std::fmt::Debug;

    use genitura::YuddhaRule;
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
    }

    #[test]
    fn shadbala_and_options_serde_roundtrip_through_facade() {
        let options = ShadbalaOptions::new()
            .with_hours_from_midnight(15.5)
            .with_day_window(5.5, 19.0)
            .with_vara(Vara::Thursday)
            .with_varsha_lord(Some(Graha::Jupiter))
            .with_masa_lord(Some(Graha::Venus))
            .with_ayanamsa_deg(23.85)
            .with_cheshta_kendra(Graha::Mars, 100.0)
            .with_mercury_benefic(false)
            .with_saptavargaja_scheme(SaptavargajaScheme::Sripati)
            .with_moolatrikona_scope(MoolatrikonaScope::AllVargas)
            .with_missing_cheshta(MissingCheshtaPolicy::Zero)
            .with_yuddha_rule(YuddhaRule::LowerLongitude)
            .with_drik_scheme(DrikBalaScheme::QuarterOnly);
        assert_roundtrip(&options);

        let chart = reference_chart();
        let result = shadbala(&chart, &options).expect("shadbala");
        assert_roundtrip(&result);
        assert_roundtrip(&result.options());
        for planet in result.iter() {
            assert_roundtrip(planet);
            assert_roundtrip(planet.sthana());
            assert_roundtrip(planet.kala());
            assert_roundtrip(planet.cheshta());
            assert_roundtrip(planet.drik());
        }

        // Невалидный JSON отклоняется (часы вне [0, 24) и лишнее поле).
        let mut value = serde_json::to_value(options).expect("options json");
        value["hours_from_midnight"] = json!(24.0);
        assert!(serde_json::from_value::<ShadbalaOptions>(value).is_err());
        let mut value = serde_json::to_value(&result).expect("result json");
        value["extra"] = json!(true);
        assert!(serde_json::from_value::<Shadbala>(value).is_err());
    }
}

#[cfg(feature = "octant")]
mod octant_tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    struct TempDataDir {
        path: PathBuf,
    }

    impl TempDataDir {
        fn vendor_octant() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "genitura-shadbala-test-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temporary data directory");
            let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            for (source, target) in [
                (
                    "vendor/octant/data/vsop87/octant/vsop87e.octant",
                    "vsop87e.octant",
                ),
                (
                    "vendor/octant/data/elp82b/octant/elp82b.octant",
                    "elp82b.octant",
                ),
            ] {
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

    #[test]
    fn natal_chart_to_vedic_chart_fills_metadata_and_shadbala_uses_speeds() {
        let (_directory, ephemeris) = open_vendor();
        let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00").expect("civil");
        let observer = Observer::new(
            GeographicLatitude::from_degrees(55.7558).expect("latitude"),
            GeographicLongitude::from_degrees(37.6173).expect("longitude"),
            0.0,
        )
        .expect("observer");
        let birth = BirthData::builder()
            .local(civil, TimeZone::Utc)
            .observer(observer)
            .build()
            .expect("birth");
        let natal = NatalChart::builder(&ephemeris, &birth)
            .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
            .house_system(HouseSystem::WholeSign)
            .build()
            .expect("natal chart");

        let vedic = VedicChart::from_natal(&natal, VedicOptions::default()).expect("vedic chart");
        assert_eq!(vedic.zodiac_offset_degrees(), natal.zodiac_offset_degrees());
        let offset = vedic
            .zodiac_offset_degrees()
            .expect("sidereal chart carries zodiac offset");
        assert!(offset.is_finite());
        assert!((20.0..30.0).contains(&offset));

        for graha in SHADBALA_GRAHAS {
            let point = vedic
                .iter()
                .find(|point| point.graha() == Some(graha))
                .unwrap_or_else(|| panic!("{graha:?} missing in vedic chart"));
            assert!(
                point.speed_deg_per_day().is_some(),
                "{graha:?} speed must be filled from NatalChart"
            );
            assert!(
                point.motion().is_some(),
                "{graha:?} motion must be filled from NatalChart"
            );
            assert!(
                point.latitude().is_some(),
                "{graha:?} latitude must be filled from NatalChart"
            );
            assert!(
                point.distance_au().is_some(),
                "{graha:?} distance must be filled from NatalChart"
            );
            let ephemeris = point.ephemeris();
            assert_eq!(ephemeris.speed_deg_per_day(), point.speed_deg_per_day());
            assert_eq!(ephemeris.motion(), point.motion());
            assert_eq!(ephemeris.latitude(), point.latitude());
            assert_eq!(ephemeris.distance_au(), point.distance_au());
        }

        let result = shadbala(&vedic, &ShadbalaOptions::new()).expect("shadbala");
        assert_eq!(result.planets().len(), 7);
        for planet in result.iter() {
            assert!(planet.total_virupas().is_finite());
            let sum = planet.sthana().total_virupas()
                + planet.dig_bala_virupas()
                + planet.kala().total_virupas()
                + planet.cheshta().virupas()
                + planet.naisargika_bala_virupas()
                + planet.drik().total_virupas();
            assert_close(planet.total_virupas(), sum, "real chart total sum");
        }
        for graha in [
            Graha::Mars,
            Graha::Mercury,
            Graha::Jupiter,
            Graha::Venus,
            Graha::Saturn,
        ] {
            assert_eq!(
                result.planet(graha).expect("planet").cheshta().source(),
                CheshtaSource::SpeedGrade,
                "{graha:?} must use speed-based cheshta in real chart"
            );
        }
        // Строгая политика проходит, потому что скорости Марса–Сатурна есть.
        let strict = ShadbalaOptions::new().with_missing_cheshta(MissingCheshtaPolicy::Error);
        assert!(shadbala(&vedic, &strict).is_ok());
    }
}

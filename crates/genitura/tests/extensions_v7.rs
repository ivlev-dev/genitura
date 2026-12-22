//! Интеграционные тесты фасада v0.7: Octant v5 (`MoonTheory`,
//! `PlanetTheory::Top2010`, дефолт Луны ELP/MPP02 LLR) и опциональный
//! численный backend `jpl` (`JplEphemeris`, `NumericalEphemeris`,
//! `NumericalSource`).
//!
//! Тесты экспорта и валидации не требуют данных; сценарий DE440s выполняется
//! только при наличии `local-data/octant/de440s.octant`.

#![forbid(unsafe_code)]

#[cfg(feature = "octant")]
mod octant_theories {
    use genitura::prelude::*;
    use genitura::{BodyTheory, InputError, MoonTheory, OctantConfig, PlanetTheory};

    fn assert_type<T>() {}

    #[test]
    fn moon_and_planet_theories_are_exported_with_expected_defaults() {
        assert_type::<genitura::BodyTheory>();
        assert_type::<genitura::prelude::BodyTheory>();
        assert_type::<genitura::octant::BodyTheory>();
        assert_type::<genitura::MoonTheory>();
        assert_type::<genitura::prelude::MoonTheory>();
        assert_type::<genitura::octant::MoonTheory>();
        assert_type::<genitura::PlanetTheory>();
        assert_type::<genitura::prelude::PlanetTheory>();
        assert_type::<genitura::octant::PlanetTheory>();
        assert_type::<genitura::OctantConfig>();
        assert_type::<genitura::prelude::OctantConfig>();
        assert_type::<genitura::octant::OctantConfig>();

        let theories = [
            MoonTheory::ElpMpp02Llr,
            MoonTheory::ElpMpp02De405,
            MoonTheory::Elp2000,
        ];
        assert!(theories.contains(&MoonTheory::ElpMpp02Llr));
        assert!(theories.contains(&MoonTheory::ElpMpp02De405));
        assert!(theories.contains(&MoonTheory::Elp2000));
        assert_eq!(MoonTheory::default(), MoonTheory::ElpMpp02Llr);

        let planet_theories = [
            PlanetTheory::Vsop87,
            PlanetTheory::Vsop2010,
            PlanetTheory::Vsop2013,
            PlanetTheory::Top2010,
            PlanetTheory::Top2013,
        ];
        assert!(planet_theories.contains(&PlanetTheory::Top2010));

        let default = OctantConfig::default();
        assert_eq!(default.moon_theory(), Some(MoonTheory::ElpMpp02Llr));
        assert_eq!(default.body_theory(Body::Sun), Some(BodyTheory::Vsop87));
        assert_eq!(
            default.body_theory(Body::Moon),
            Some(BodyTheory::ElpMpp02Llr)
        );
        assert_eq!(default.theory(Body::Sun), None);
        assert_eq!(default.theory(Body::Moon), None);
        for body in [Body::Mercury, Body::Venus, Body::Mars] {
            assert_eq!(default.theory(body), Some(PlanetTheory::Vsop2013));
        }
        for body in [
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
            Body::Pluto,
        ] {
            assert_eq!(default.theory(body), Some(PlanetTheory::Top2013));
        }

        let mut configured = default.clone().with_moon_theory(MoonTheory::ElpMpp02De405);
        assert_eq!(configured.moon_theory(), Some(MoonTheory::ElpMpp02De405));
        configured.set_moon_theory(MoonTheory::Elp2000);
        assert_eq!(configured.moon_theory(), Some(MoonTheory::Elp2000));

        let with_theory = OctantConfig::default()
            .with_body_theory(Body::Sun, BodyTheory::Vsop87)
            .expect("Sun VSOP87")
            .with_body_theory(Body::Moon, BodyTheory::Elp2000)
            .expect("Moon ELP2000");
        assert_eq!(with_theory.body_theory(Body::Sun), Some(BodyTheory::Vsop87));
        assert_eq!(
            with_theory.body_theory(Body::Moon),
            Some(BodyTheory::Elp2000)
        );
        assert_eq!(with_theory.moon_theory(), Some(MoonTheory::Elp2000));

        let invalid_moon = OctantConfig::default()
            .with_body_theory(Body::Moon, BodyTheory::Vsop2013)
            .expect_err("VSOP2013 is unavailable for the Moon");
        match invalid_moon {
            Error::Input(InputError::InvalidValue { field, .. }) => {
                assert_eq!(field, "octant.theory");
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let top2010 = OctantConfig::default()
            .with_theory(Body::Jupiter, PlanetTheory::Top2010)
            .expect("TOP2010 is allowed for Jupiter")
            .with_theory(Body::Pluto, PlanetTheory::Top2010)
            .expect("TOP2010 is allowed for Pluto");
        assert_eq!(top2010.theory(Body::Jupiter), Some(PlanetTheory::Top2010));
        assert_eq!(top2010.theory(Body::Pluto), Some(PlanetTheory::Top2010));

        let error = OctantConfig::default()
            .with_theory(Body::Mercury, PlanetTheory::Top2010)
            .expect_err("TOP2010 is unavailable for Mercury");
        match error {
            Error::Input(InputError::InvalidValue { field, .. }) => {
                assert_eq!(field, "octant.theory");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}

#[cfg(feature = "jpl")]
mod jpl_backend {
    use std::path::PathBuf;

    use genitura::jpl::{
        DE440_FILE_NAME, DE440S_FILE_NAME, DE441_FILE_NAME, DE442_FILE_NAME, DE442S_FILE_NAME,
        DEFAULT_FILE_NAME, EPM2021_FILE_NAME, EPM2021H_FILE_NAME, INPOP21A_FILE_NAME, JplEphemeris,
        NumericalEphemeris, NumericalSource,
    };
    use genitura::prelude::*;

    fn assert_type<T>() {}

    #[test]
    fn jpl_exports_and_source_names_are_accessible() {
        assert_type::<genitura::JplEphemeris>();
        assert_type::<genitura::prelude::JplEphemeris>();
        assert_type::<genitura::jpl::JplEphemeris>();
        assert_type::<genitura::NumericalEphemeris>();
        assert_type::<genitura::prelude::NumericalEphemeris>();
        assert_type::<genitura::jpl::NumericalEphemeris>();
        assert_type::<genitura::NumericalSource>();
        assert_type::<genitura::prelude::NumericalSource>();
        assert_type::<genitura::jpl::NumericalSource>();

        assert_eq!(
            std::any::type_name::<NumericalEphemeris>(),
            std::any::type_name::<JplEphemeris>()
        );
        assert_eq!(DEFAULT_FILE_NAME, "jpl_de.octant");
        assert_eq!(DE440S_FILE_NAME, "de440s.octant");
        assert_eq!(DE440_FILE_NAME, "de440.octant");
        assert_eq!(DE441_FILE_NAME, "de441.octant");
        assert_eq!(DE442S_FILE_NAME, "de442s.octant");
        assert_eq!(DE442_FILE_NAME, "de442.octant");
        assert_eq!(INPOP21A_FILE_NAME, "inpop21a.octant");
        assert_eq!(EPM2021_FILE_NAME, "epm2021.octant");
        assert_eq!(EPM2021H_FILE_NAME, "epm2021h.octant");
        assert_eq!(genitura::DEFAULT_FILE_NAME, DEFAULT_FILE_NAME);

        let sources = [
            (NumericalSource::JplDe, "jpl_de.octant"),
            (NumericalSource::De440, "de440.octant"),
            (NumericalSource::De440s, "de440s.octant"),
            (NumericalSource::De441, "de441.octant"),
            (NumericalSource::De442, "de442.octant"),
            (NumericalSource::De442s, "de442s.octant"),
            (NumericalSource::Inpop21a, "inpop21a.octant"),
            (NumericalSource::Epm2021, "epm2021.octant"),
            (NumericalSource::Epm2021h, "epm2021h.octant"),
            (
                NumericalSource::Named("custom.octant".to_owned()),
                "custom.octant",
            ),
        ];
        for (source, expected) in sources {
            assert_eq!(source.file_name(), expected);
        }
    }

    #[test]
    fn open_named_rejects_traversal_before_touching_data() {
        fn open_error(result: Result<JplEphemeris, Error>, message: &str) -> Error {
            match result {
                Ok(_) => panic!("{message}"),
                Err(error) => error,
            }
        }

        let missing = std::env::temp_dir().join("genitura-v7-missing-data-dir");
        assert!(!missing.exists());
        let error = open_error(
            JplEphemeris::open_named(&missing, "../vsop87e.octant"),
            "path traversal must be rejected",
        );
        assert!(matches!(error, Error::Input(_)), "{error:?}");

        let error = open_error(
            JplEphemeris::open_named(&missing, "de440s.bsp"),
            "non-.octant name must be rejected",
        );
        assert!(matches!(error, Error::Input(_)), "{error:?}");

        let error = open_error(
            JplEphemeris::open_named(&missing, "inpop21a.octant"),
            "missing directory must be a data error",
        );
        assert!(matches!(error, Error::Data(_)), "{error:?}");
    }

    #[test]
    fn open_de440s_computes_sun_and_mars_positions_when_available() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../local-data/octant");
        if !dir.join(DE440S_FILE_NAME).is_file() {
            eprintln!("skipping: local-data/octant/de440s.octant is not available");
            return;
        }
        let ephemeris = JplEphemeris::open_de440s(&dir).expect("open DE440s numerical ephemeris");
        assert_eq!(ephemeris.info().engine(), "octant-jpl");
        assert!(
            ephemeris.info().model().contains("DE440s"),
            "unexpected model: {}",
            ephemeris.info().model()
        );

        let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil datetime");
        let moment = Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default())
            .expect("moment");
        for body in [Body::Sun, Body::Mars] {
            let position =
                apparent_position(&ephemeris, &moment, None, body).expect("apparent position");
            assert!(
                position.longitude().degrees().is_finite(),
                "non-finite longitude for {body:?}"
            );
            assert!(position.latitude().degrees().is_finite());
        }
        let named =
            JplEphemeris::open_named(&dir, DE440S_FILE_NAME).expect("open_named de440s.octant");
        assert_eq!(named.info(), ephemeris.info());
        let via_source =
            JplEphemeris::open_source(&dir, &NumericalSource::De440s).expect("open_source DE440s");
        assert_eq!(via_source.info(), ephemeris.info());
    }
}

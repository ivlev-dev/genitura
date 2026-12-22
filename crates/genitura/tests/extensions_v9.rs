//! Интеграционные тесты фасада v0.9: единый per-body выбор теорий
//! (`BodyTheory`, `OctantConfig::with_body_theory`/`set_body_theory`/
//! `body_theory`, `moon_theory() -> Option<MoonTheory>`) и численные
//! per-body источники.
//!
//! Тесты экспорта и валидации не требуют данных; сценарии
//! `OctantEphemeris::open_with_config` выполняются только при наличии нужных
//! контейнеров в `local-data/octant` и иначе пропускаются.

#![forbid(unsafe_code)]

#[cfg(feature = "octant")]
mod per_body_theories {
    use std::path::PathBuf;

    use genitura::prelude::*;
    use genitura::{
        BodyTheory, InputError, MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory,
    };

    fn assert_type<T>() {}

    fn local_data_dir(required: &[&str]) -> Option<PathBuf> {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../local-data/octant");
        for name in required {
            if !dir.join(name).is_file() {
                eprintln!("skipping: local-data/octant does not contain {name}");
                return None;
            }
        }
        Some(dir)
    }

    #[test]
    fn body_theory_is_exported_and_defaults_cover_all_bodies() {
        assert_type::<genitura::BodyTheory>();
        assert_type::<genitura::prelude::BodyTheory>();
        assert_type::<genitura::octant::BodyTheory>();
        assert_type::<genitura::OctantConfig>();
        assert_type::<genitura::prelude::OctantConfig>();
        assert_type::<genitura::octant::OctantConfig>();
        assert_type::<genitura::MoonTheory>();
        assert_type::<genitura::prelude::MoonTheory>();
        assert_type::<genitura::octant::MoonTheory>();

        let config = OctantConfig::default();
        let expected = [
            (Body::Sun, BodyTheory::Vsop87),
            (Body::Moon, BodyTheory::ElpMpp02Llr),
            (Body::Mercury, BodyTheory::Vsop2013),
            (Body::Venus, BodyTheory::Vsop2013),
            (Body::Mars, BodyTheory::Vsop2013),
            (Body::Jupiter, BodyTheory::Top2013),
            (Body::Saturn, BodyTheory::Top2013),
            (Body::Uranus, BodyTheory::Top2013),
            (Body::Neptune, BodyTheory::Top2013),
            (Body::Pluto, BodyTheory::Top2013),
        ];
        for (body, theory) in expected {
            assert_eq!(
                config.body_theory(body),
                Some(theory),
                "unexpected default theory for {body:?}"
            );
        }
        assert_eq!(config.moon_theory(), Some(MoonTheory::ElpMpp02Llr));
        assert_eq!(config.theory(Body::Sun), None);
        assert_eq!(config.theory(Body::Moon), None);
        for body in [Body::Mercury, Body::Venus, Body::Mars] {
            assert_eq!(config.theory(body), Some(PlanetTheory::Vsop2013));
        }
        for body in [
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
            Body::Pluto,
        ] {
            assert_eq!(config.theory(body), Some(PlanetTheory::Top2013));
        }
    }

    #[test]
    fn with_body_theory_accessors_and_moon_theory_work() {
        let configured = OctantConfig::default()
            .with_body_theory(Body::Sun, BodyTheory::Vsop87)
            .expect("Sun VSOP87")
            .with_body_theory(Body::Moon, BodyTheory::ElpMpp02De405)
            .expect("Moon DE405")
            .with_body_theory(Body::Mars, BodyTheory::Vsop2010)
            .expect("Mars VSOP2010")
            .with_body_theory(Body::Pluto, BodyTheory::Top2010)
            .expect("Pluto TOP2010");
        assert_eq!(configured.body_theory(Body::Sun), Some(BodyTheory::Vsop87));
        assert_eq!(
            configured.body_theory(Body::Moon),
            Some(BodyTheory::ElpMpp02De405)
        );
        assert_eq!(
            configured.body_theory(Body::Mars),
            Some(BodyTheory::Vsop2010)
        );
        assert_eq!(
            configured.body_theory(Body::Pluto),
            Some(BodyTheory::Top2010)
        );
        assert_eq!(configured.moon_theory(), Some(MoonTheory::ElpMpp02De405));

        let mut mutable = OctantConfig::default();
        mutable
            .set_body_theory(Body::Moon, BodyTheory::Elp2000)
            .expect("Moon ELP2000");
        assert_eq!(mutable.body_theory(Body::Moon), Some(BodyTheory::Elp2000));
        assert_eq!(mutable.moon_theory(), Some(MoonTheory::Elp2000));
        mutable.set_moon_theory(MoonTheory::ElpMpp02Llr);
        assert_eq!(
            mutable.body_theory(Body::Moon),
            Some(BodyTheory::ElpMpp02Llr)
        );
        assert_eq!(mutable.moon_theory(), Some(MoonTheory::ElpMpp02Llr));

        // Без тела теория отсутствует; установка теории снова включает планету.
        let mut reenabled = OctantConfig::default();
        reenabled
            .set_without_body(Body::Mars)
            .expect("exclude Mars");
        assert_eq!(reenabled.body_theory(Body::Mars), None);
        assert_eq!(reenabled.theory(Body::Mars), None);
        reenabled
            .set_body_theory(Body::Mars, BodyTheory::Vsop87)
            .expect("re-enable Mars");
        assert_eq!(reenabled.body_theory(Body::Mars), Some(BodyTheory::Vsop87));
        assert_eq!(reenabled.theory(Body::Mars), Some(PlanetTheory::Vsop87));
    }

    #[test]
    fn incompatible_body_theory_combinations_are_rejected() {
        let invalid = [
            (Body::Moon, BodyTheory::Vsop2013),
            (Body::Moon, BodyTheory::Vsop87),
            (Body::Moon, BodyTheory::Top2013),
            (Body::Mars, BodyTheory::Top2013),
            (Body::Mars, BodyTheory::Top2010),
            (Body::Mercury, BodyTheory::Top2010),
            (Body::Sun, BodyTheory::ElpMpp02Llr),
            (Body::Sun, BodyTheory::Elp2000),
            (Body::Sun, BodyTheory::Vsop2013),
            (Body::Sun, BodyTheory::Top2013),
            (Body::Pluto, BodyTheory::Vsop87),
            (Body::Jupiter, BodyTheory::ElpMpp02De405),
        ];
        for (body, theory) in invalid {
            let error = OctantConfig::default()
                .with_body_theory(body, theory.clone())
                .expect_err("incompatible body/theory must be rejected");
            match error {
                Error::Input(InputError::InvalidValue { field, .. }) => {
                    assert_eq!(field, "octant.theory");
                }
                other => panic!("unexpected error: {other:?}"),
            }

            let mut config = OctantConfig::default();
            let before = config.clone();
            assert!(config.set_body_theory(body, theory).is_err());
            assert_eq!(config, before, "failed update must not change config");
        }
    }

    #[test]
    fn analytical_mixed_open_reports_body_sources_when_data_available() {
        let required = [
            "vsop87e.octant",
            "elpmpp02-de405.octant",
            "vsop2010.octant",
            "vsop2013.octant",
            "top2010.octant",
            "top2013.octant",
        ];
        let Some(dir) = local_data_dir(&required) else {
            return;
        };
        let mut config = OctantConfig::default()
            .with_body_theory(Body::Moon, BodyTheory::ElpMpp02De405)
            .expect("Moon DE405")
            .with_body_theory(Body::Mercury, BodyTheory::Vsop2010)
            .expect("Mercury VSOP2010")
            .with_body_theory(Body::Mars, BodyTheory::Vsop87)
            .expect("Mars VSOP87")
            .with_body_theory(Body::Jupiter, BodyTheory::Top2010)
            .expect("Jupiter TOP2010");
        config
            .set_body_theory(Body::Pluto, BodyTheory::Top2010)
            .expect("Pluto TOP2010");
        let ephemeris = OctantEphemeris::open_with_config(&dir, &config)
            .expect("open mixed analytical configuration");
        assert_eq!(
            ephemeris.info().model(),
            "VSOP87E+configured per-body theories"
        );
        assert_eq!(
            ephemeris.body_info(Body::Sun).expect("Sun").source(),
            "VSOP87E"
        );
        assert_eq!(
            ephemeris.body_info(Body::Moon).expect("Moon").source(),
            "ELP/MPP02 (DE405)"
        );
        assert_eq!(
            ephemeris
                .body_info(Body::Mercury)
                .expect("Mercury")
                .source(),
            "VSOP2010"
        );
        assert_eq!(
            ephemeris.body_info(Body::Mars).expect("Mars").source(),
            "VSOP87E"
        );
        assert_eq!(
            ephemeris
                .body_info(Body::Jupiter)
                .expect("Jupiter")
                .source(),
            "TOP2010"
        );
        assert_eq!(
            ephemeris.body_info(Body::Pluto).expect("Pluto").source(),
            "TOP2010"
        );
        assert_eq!(
            ephemeris
                .body_info(Body::Neptune)
                .expect("Neptune")
                .source(),
            "TOP2013"
        );
    }

    #[cfg(feature = "jpl")]
    #[test]
    fn numerical_per_body_open_reports_sources_when_data_available() {
        let required = [
            "vsop87e.octant",
            "vsop2013.octant",
            "top2013.octant",
            "de440s.octant",
        ];
        let Some(dir) = local_data_dir(&required) else {
            return;
        };
        let mut config = OctantConfig::default()
            .with_body_theory(Body::Sun, BodyTheory::Numerical(NumericalSource::De440s))
            .expect("Sun DE440s")
            .with_body_theory(Body::Moon, BodyTheory::Numerical(NumericalSource::De440s))
            .expect("Moon DE440s")
            .with_body_theory(
                Body::Mars,
                BodyTheory::Numerical(NumericalSource::Named("de440s.octant".to_owned())),
            )
            .expect("Mars named DE440s");
        config
            .set_body_theory(Body::Jupiter, BodyTheory::Top2013)
            .expect("Jupiter TOP2013");
        let ephemeris = OctantEphemeris::open_with_config(&dir, &config)
            .expect("open mixed numerical configuration");
        assert_eq!(
            ephemeris.info().model(),
            "VSOP87E+configured per-body theories"
        );
        for body in [Body::Sun, Body::Moon, Body::Mars] {
            let source = ephemeris
                .body_info(body)
                .unwrap_or_else(|| panic!("missing body info for {body:?}"))
                .source();
            assert!(
                source.contains("DE440s"),
                "unexpected source for {body:?}: {source}"
            );
        }
        for body in [Body::Mercury, Body::Venus] {
            assert_eq!(
                ephemeris.body_info(body).expect("inner planet").source(),
                "VSOP2013"
            );
        }
        for body in [
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
            Body::Pluto,
        ] {
            assert_eq!(
                ephemeris.body_info(body).expect("outer planet").source(),
                "TOP2013"
            );
        }
    }
}

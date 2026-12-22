//! Интеграционные тесты фасада v0.8: расширенные гармоники (20 видов
//! аспектов), профекции Daily/Hourly и `ProfectionAnchor`, синастрия и
//! композитные карты, ведические деептади-авастхи / варга-дипадья (Вимшопака)
//! / йоги, а также лицензируемый загрузчик таблиц Сабианских символов.
//!
//! Тесты не зависят от `local-data`: синтетические данные и вендорные
//! контейнеры Octant во временном каталоге (для сценариев с `NatalChart`).

#![forbid(unsafe_code)]

use genitura::prelude::*;

fn assert_type<T>() {}

#[test]
fn aspect_extended_harmonics_and_orbs_are_exported() {
    use genitura::{DEFAULT_ORB_BINOVILE_DEG, DEFAULT_ORB_DECILE_DEG, core};
    use genitura::{
        DEFAULT_ORB_QUINDECILE_DEG, DEFAULT_ORB_SEMISEPTILE_DEG, DEFAULT_ORB_TREDECILE_DEG,
        DEFAULT_ORB_TRISEPTILE_DEG, DEFAULT_ORB_VIGINTILE_DEG,
    };

    assert_type::<genitura::AspectKind>();
    assert_type::<genitura::prelude::AspectOptions>();
    assert_type::<genitura::core::AspectKind>();

    let kinds = [
        AspectKind::Conjunction,
        AspectKind::Sextile,
        AspectKind::Square,
        AspectKind::Trine,
        AspectKind::Opposition,
        AspectKind::Semisextile,
        AspectKind::Semisquare,
        AspectKind::Quintile,
        AspectKind::Sesquiquadrate,
        AspectKind::Biquintile,
        AspectKind::Quincunx,
        AspectKind::Septile,
        AspectKind::Novile,
        AspectKind::Semiseptile,
        AspectKind::Decile,
        AspectKind::Tredecile,
        AspectKind::Quindecile,
        AspectKind::Vigintile,
        AspectKind::Binovile,
        AspectKind::Triseptile,
    ];
    assert_eq!(kinds.len(), 20);

    let full = AspectOptions::full();
    for kind in kinds {
        assert!(
            full.orb_degrees(kind).is_some(),
            "full profile must enable {kind:?}"
        );
    }
    assert_eq!(
        full.orb_degrees(AspectKind::Semiseptile),
        Some(DEFAULT_ORB_SEMISEPTILE_DEG)
    );
    assert_eq!(
        full.orb_degrees(AspectKind::Decile),
        Some(DEFAULT_ORB_DECILE_DEG)
    );
    assert_eq!(
        full.orb_degrees(AspectKind::Tredecile),
        Some(DEFAULT_ORB_TREDECILE_DEG)
    );
    assert_eq!(
        full.orb_degrees(AspectKind::Quindecile),
        Some(DEFAULT_ORB_QUINDECILE_DEG)
    );
    assert_eq!(
        full.orb_degrees(AspectKind::Vigintile),
        Some(DEFAULT_ORB_VIGINTILE_DEG)
    );
    assert_eq!(
        full.orb_degrees(AspectKind::Binovile),
        Some(DEFAULT_ORB_BINOVILE_DEG)
    );
    assert_eq!(
        full.orb_degrees(AspectKind::Triseptile),
        Some(DEFAULT_ORB_TRISEPTILE_DEG)
    );
    assert_eq!(full, AspectOptions::all_with_harmonics());
    assert_eq!(
        AspectOptions::extended(),
        AspectOptions::extended_harmonics()
    );

    // Профили: 7 новых гармоник только в extended_harmonics/full.
    for kind in [
        AspectKind::Semiseptile,
        AspectKind::Decile,
        AspectKind::Tredecile,
        AspectKind::Quindecile,
        AspectKind::Vigintile,
        AspectKind::Binovile,
        AspectKind::Triseptile,
    ] {
        assert!(
            AspectOptions::extended_harmonics()
                .orb_degrees(kind)
                .is_some()
        );
        assert_eq!(AspectOptions::complete().orb_degrees(kind), None);
        assert_eq!(AspectOptions::all().orb_degrees(kind), None);
        assert_eq!(AspectOptions::harmonics().orb_degrees(kind), None);
        assert_eq!(AspectOptions::major().orb_degrees(kind), None);
        assert_eq!(AspectOptions::minor().orb_degrees(kind), None);
    }
    for kind in [
        AspectKind::Semiseptile,
        AspectKind::Decile,
        AspectKind::Tredecile,
        AspectKind::Quindecile,
        AspectKind::Vigintile,
        AspectKind::Binovile,
        AspectKind::Triseptile,
    ] {
        assert!(AspectOptions::complete().orb_degrees(kind).is_none());
    }
    assert!(
        AspectOptions::complete()
            .orb_degrees(AspectKind::Septile)
            .is_some()
    );
    assert!(
        AspectOptions::complete()
            .orb_degrees(AspectKind::Novile)
            .is_some()
    );
    assert_eq!(
        AspectOptions::extended_harmonics().orb_degrees(AspectKind::Septile),
        None
    );

    // Точные углы новых гармоник.
    let expected = [
        (AspectKind::Semiseptile, 360.0 / 14.0),
        (AspectKind::Decile, 36.0),
        (AspectKind::Tredecile, 108.0),
        (AspectKind::Quindecile, 24.0),
        (AspectKind::Vigintile, 18.0),
        (AspectKind::Binovile, 80.0),
        (AspectKind::Triseptile, 3.0 * 360.0 / 7.0),
    ];
    for (kind, degrees) in expected {
        assert!((kind.exact_degrees() - degrees).abs() < 1e-12);
    }

    // Константы доступны также в genitura::core и prelude (импортированы выше).
    let _: f64 = DEFAULT_ORB_SEMISEPTILE_DEG;
    let _: f64 = core::DEFAULT_ORB_TRISEPTILE_DEG;
    let _ = (
        genitura::DEFAULT_ORB_DECILE_DEG,
        genitura::DEFAULT_ORB_TREDECILE_DEG,
        genitura::DEFAULT_ORB_QUINDECILE_DEG,
        genitura::DEFAULT_ORB_VIGINTILE_DEG,
        genitura::DEFAULT_ORB_BINOVILE_DEG,
    );
    let _ = genitura::prelude::DEFAULT_ORB_SEMISEPTILE_DEG;
}

#[test]
fn profection_synastry_and_composite_api_is_exported() {
    use genitura::{ProfectionAnchor, predictive};

    assert_type::<ProfectionAnchor>();
    assert_type::<genitura::prelude::ProfectionAnchor>();
    assert_type::<predictive::ProfectionAnchor>();
    assert_type::<Profection>();
    assert_type::<ProfectionLevel>();
    assert_type::<ProfectionOptions>();
    assert_type::<ProfectionPeriod>();

    let default = ProfectionOptions::default();
    assert_eq!(default.get_anchor(), ProfectionAnchor::Ascendant);
    for anchor in [
        ProfectionAnchor::Ascendant,
        ProfectionAnchor::Moon,
        ProfectionAnchor::Sun,
        ProfectionAnchor::Lot(LotKind::Fortune),
    ] {
        let options = ProfectionOptions::new().anchor(anchor);
        assert_eq!(options.get_anchor(), anchor);
    }

    // Проверка сигнатур функций без данных.
    let _: fn(
        &NatalChart,
        JulianDate<Utc>,
        ProfectionLevel,
        &ProfectionOptions,
    ) -> Result<Profection, Error> = profection;
    let _: fn(&NatalChart, JulianDate<Utc>, &ProfectionOptions) -> Result<Profection, Error> =
        daily_profection;
    let _: fn(&NatalChart, JulianDate<Utc>, &ProfectionOptions) -> Result<Profection, Error> =
        hourly_profection;
    let _: fn(&NatalChart, JulianDate<Utc>, &ProfectionOptions) -> Result<Profection, Error> =
        predictive::daily_profection;
    let _: fn(&NatalChart, JulianDate<Utc>, &ProfectionOptions) -> Result<Profection, Error> =
        genitura::prelude::hourly_profection;

    assert_type::<Synastry>();
    assert_type::<SynastryOptions>();
    assert_type::<SynastryAspect>();
    assert_type::<HouseOverlay>();
    assert_type::<CompositeChart>();
    assert_type::<CompositeOptions>();
    assert_type::<MidpointPolicy>();
    assert_type::<genitura::prelude::Synastry>();
    assert_type::<genitura::prelude::CompositeChart>();
    assert_type::<predictive::SynastryOptions>();
    assert_type::<predictive::CompositeOptions>();

    let synastry_default = SynastryOptions::default();
    assert_eq!(synastry_default.get_aspects(), &AspectOptions::major());
    assert!(synastry_default.includes_angles());
    assert!(!synastry_default.includes_nodes());
    assert!(!synastry_default.includes_lilith());
    assert!(!synastry_default.includes_lots());
    assert!(!synastry_default.includes_selena());
    let configured = SynastryOptions::new()
        .aspects(AspectOptions::full())
        .include_angles(false)
        .include_nodes(true)
        .include_lilith(true)
        .include_lots(true)
        .include_selena(true);
    assert_eq!(configured.get_aspects(), &AspectOptions::full());
    assert!(configured.includes_nodes());
    assert!(!configured.includes_angles());

    let composite_default = CompositeOptions::default();
    assert_eq!(
        composite_default.get_midpoint_policy(),
        MidpointPolicy::ShortestArc
    );
    assert_eq!(composite_default.get_aspects(), &AspectOptions::major());
    let composite_options = CompositeOptions::new()
        .aspects(AspectOptions::complete())
        .midpoint_policy(MidpointPolicy::ShortestArc);
    assert_eq!(composite_options.get_aspects(), &AspectOptions::complete());

    let _: fn(&NatalChart, &NatalChart, &SynastryOptions) -> Result<Synastry, Error> = synastry;
    let _: fn(&NatalChart, &NatalChart, &CompositeOptions) -> Result<CompositeChart, Error> =
        composite_chart;
    let _ = predictive::synastry;
    let _ = genitura::prelude::composite_chart;
}

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment_utc() -> Moment {
    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil datetime");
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
        other => panic!("unexpected graha: {other:?}"),
    }
}

fn synthetic_vedic_chart() -> VedicChart {
    let placements = [
        (Graha::Sun, 10.0),
        (Graha::Moon, 40.0),
        (Graha::Mercury, 70.0),
        (Graha::Venus, 100.0),
        (Graha::Mars, 130.0),
        (Graha::Jupiter, 160.0),
        (Graha::Saturn, 190.0),
    ];
    let points: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, degrees)| (point_for(graha), longitude(degrees)))
        .collect();
    VedicChart::from_placements(
        moment_utc(),
        longitude(0.0),
        &points,
        VedicOptions::default(),
    )
    .expect("synthetic VedicChart")
}

#[test]
fn vedic_avastha_varga_dipadya_and_yoga_exports_and_synthetic_runs() {
    use genitura::vedic;

    assert_type::<DeeptadiAvastha>();
    assert_type::<AvasthaDignity>();
    assert_type::<AvasthaFriendship>();
    assert_type::<AvasthaPriority>();
    assert_type::<AvasthaOptions>();
    assert_type::<RetrogradeMissingPolicy>();
    assert_type::<PlanetAvastha>();
    assert_type::<Avasthas>();
    assert_type::<vedic::DeeptadiAvastha>();
    assert_type::<vedic::Avasthas>();

    assert_type::<VargaDipadyaScheme>();
    assert_type::<VargaDipadyaReport>();
    assert_type::<VargaDipadyaOptions>();
    assert_type::<PlanetVargaDipadya>();
    assert_type::<VargaDipadyaPart>();
    assert_type::<VargaDipadyaBand>();
    assert_type::<VargaDipadyaDignity>();
    assert_type::<VargaDipadyaDignityMode>();
    assert_type::<vedic::VargaDipadyaReport>();

    assert_type::<YogaKind>();
    assert_type::<YogaOptions>();
    assert_type::<YogaReport>();
    assert_type::<YogaOccurrence>();
    assert_type::<YogaConnection>();
    assert_type::<YogaConnectionOptions>();
    assert_type::<LakshmiScheme>();
    assert_type::<vedic::YogaReport>();
    // Панчанга-йога и йоги-отчёт не конфликтуют: Yoga — из панчанги.
    assert_type::<Yoga>();

    assert_eq!(DeeptadiAvastha::ALL.len(), 11);
    assert_eq!(YogaKind::ALL.len(), 23);
    assert_eq!(YOGA_REPORT_SCHEMA_VERSION, 1);

    let schemes = [
        VargaDipadyaScheme::Shadvarga,
        VargaDipadyaScheme::Saptavarga,
        VargaDipadyaScheme::Dasavarga,
        VargaDipadyaScheme::Shodasavarga,
    ];
    for scheme in schemes {
        let total: f64 = scheme.weights().iter().map(|&(_, weight)| weight).sum();
        assert!(
            (total - 20.0).abs() < 1e-12,
            "{scheme:?} weights sum {total}"
        );
    }
    assert_eq!(SHADVARGA_WEIGHTS.len(), 6);
    assert_eq!(SAPTAVARGA_WEIGHTS.len(), 7);
    assert_eq!(DASAVARGA_WEIGHTS.len(), 10);
    assert_eq!(SHODASAVARGA_WEIGHTS.len(), 16);
    assert_eq!(SHADVARGA_WEIGHTS.iter().map(|&(_, w)| w).sum::<f64>(), 20.0);
    assert_eq!(
        SHODASAVARGA_WEIGHTS.iter().map(|&(_, w)| w).sum::<f64>(),
        20.0
    );

    let avastha_options = AvasthaOptions::new()
        .with_priority(AvasthaPriority::DignityFirst)
        .with_friendship(AvasthaFriendship::Natural);
    assert_eq!(avastha_options.priority(), AvasthaPriority::DignityFirst);
    assert_eq!(avastha_options.friendship(), AvasthaFriendship::Natural);

    let yoga_options = YogaOptions::new();
    assert!(!yoga_options.include_kala_sarpa());
    assert!(yoga_options.kemadruma_cancellation());
    assert_eq!(yoga_options.lakshmi_scheme(), LakshmiScheme::Phaladeepika);

    let chart = synthetic_vedic_chart();
    let avasthas_report = avasthas(&chart, &AvasthaOptions::new()).expect("avasthas");
    assert_eq!(avasthas_report.planets().len(), 7);
    assert!(
        avasthas_report
            .iter()
            .all(|planet| !planet.avastha().name().is_empty())
    );
    let single = deeptadi_avastha(&chart, Graha::Sun, &AvasthaOptions::new()).expect("sun avastha");
    assert_eq!(
        Some(single),
        avasthas_report
            .planet(Graha::Sun)
            .map(PlanetAvastha::avastha)
    );

    let varga = varga_dipadya(&chart, &VargaDipadyaOptions::new()).expect("varga dipadya");
    assert_eq!(varga.planets().len(), 7);
    for planet in varga.iter() {
        assert_eq!(planet.parts().len(), 16);
        assert!(planet.total() >= 0.0 && planet.total() <= 20.0 + 1e-9);
        assert!((1..=7).contains(&planet.rank()));
    }
    let shadvarga = varga_dipadya(
        &chart,
        &VargaDipadyaOptions::new().with_scheme(VargaDipadyaScheme::Shadvarga),
    )
    .expect("shadvarga");
    assert!(
        shadvarga
            .planets()
            .iter()
            .all(|planet| planet.parts().len() == 6)
    );

    let yoga_report = yogas(&chart, &YogaOptions::new()).expect("yogas");
    assert_eq!(yoga_report.schema_version(), YOGA_REPORT_SCHEMA_VERSION);
    assert_eq!(yoga_report.options(), YogaOptions::new());
    assert!(!yoga_report.has(YogaKind::KalaSarpa));
    let with_kala = yogas(&chart, &YogaOptions::new().with_include_kala_sarpa(true))
        .expect("yogas with kala sarpa option");
    assert!(with_kala.options().include_kala_sarpa());
}

#[test]
fn sabian_synthetic_json_table_and_symbol_lookup() {
    use genitura::chart::{
        MAX_SABIAN_METADATA_CHARS, MAX_SABIAN_SYMBOL_CHARS, MAX_SABIAN_TABLE_BYTES,
        SABIAN_SYMBOL_COUNT, SabianError, SabianSymbolMetadata, SabianSymbolTable,
    };
    use genitura::prelude::{
        MAX_SABIAN_METADATA_CHARS as PRELUDE_MAX_METADATA, SabianSymbolTable as PreludeTable,
    };
    use serde_json::json;

    assert_type::<SabianSymbolTable>();
    assert_type::<SabianSymbolMetadata>();
    assert_type::<SabianError>();
    assert_type::<PreludeTable>();
    assert_eq!(SABIAN_SYMBOL_COUNT, 360);
    assert_eq!(MAX_SABIAN_SYMBOL_CHARS, 2000);
    assert_eq!(MAX_SABIAN_METADATA_CHARS, 4096);
    assert_eq!(PRELUDE_MAX_METADATA, MAX_SABIAN_METADATA_CHARS);
    assert_eq!(MAX_SABIAN_TABLE_BYTES, 4 * 1024 * 1024);

    let mut symbols = serde_json::Map::new();
    for index in 1..=360u16 {
        symbols.insert(index.to_string(), json!(format!("Synthetic {index}")));
    }
    let json_text = json!({
        "schema_version": 1,
        "name": "Synthetic fixture",
        "source": "Synthetic test data (no real symbol texts)",
        "license": "CC0-1.0",
        "symbols": symbols,
    })
    .to_string();

    let table = SabianSymbolTable::from_json_str(&json_text).expect("synthetic table");
    assert_eq!(table.metadata().name(), "Synthetic fixture");
    assert_eq!(table.metadata().license(), "CC0-1.0");
    let degree = sabian_degree(longitude(0.5));
    assert_eq!(degree.index(), 1);
    assert_eq!(table.symbol_text(&degree), "Synthetic 1");
    assert_eq!(sabian_symbol(longitude(0.5), &table), Some("Synthetic 1"));
    assert_eq!(
        sabian_symbol(longitude(359.999), &table),
        Some("Synthetic 360")
    );

    let exported = table.to_json_string().expect("export synthetic table");
    let restored = SabianSymbolTable::from_json_str(&exported).expect("roundtrip table");
    assert_eq!(restored, table);

    assert!(SabianSymbolTable::from_json_str("{}").is_err());
    assert!(SabianSymbolMetadata::new("", "source", "license").is_err());
}

#[cfg(feature = "serde")]
mod serde_roundtrip {
    use super::*;
    use std::fmt::Debug;

    use serde::Serialize;
    use serde::de::DeserializeOwned;

    fn assert_roundtrip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) -> T {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
        restored
    }

    fn synthetic_vedic_chart() -> VedicChart {
        super::synthetic_vedic_chart()
    }

    #[test]
    fn new_options_and_enums_roundtrip() {
        assert_roundtrip(&AspectOptions::full());
        assert_roundtrip(&AspectOptions::extended_harmonics());
        assert_roundtrip(&AspectOptions::complete());
        for kind in [
            AspectKind::Semiseptile,
            AspectKind::Decile,
            AspectKind::Tredecile,
            AspectKind::Quindecile,
            AspectKind::Vigintile,
            AspectKind::Binovile,
            AspectKind::Triseptile,
        ] {
            assert_roundtrip(&kind);
        }

        for anchor in [
            ProfectionAnchor::Ascendant,
            ProfectionAnchor::Moon,
            ProfectionAnchor::Sun,
            ProfectionAnchor::Lot(LotKind::Fortune),
        ] {
            assert_roundtrip(&anchor);
            assert_roundtrip(&ProfectionOptions::new().anchor(anchor));
        }
        for level in [
            ProfectionLevel::Annual,
            ProfectionLevel::Monthly,
            ProfectionLevel::Daily,
            ProfectionLevel::Hourly,
        ] {
            assert_roundtrip(&level);
        }
        assert_roundtrip(&SynastryOptions::new().include_lots(true));
        assert_roundtrip(&CompositeOptions::new().aspects(AspectOptions::complete()));
        assert_roundtrip(&MidpointPolicy::ShortestArc);

        for value in DeeptadiAvastha::ALL {
            assert_roundtrip(&value);
        }
        for value in [
            AvasthaDignity::Exalted,
            AvasthaDignity::Moolatrikona,
            AvasthaDignity::OwnSign,
            AvasthaDignity::GreatFriend,
            AvasthaDignity::Friend,
            AvasthaDignity::Neutral,
            AvasthaDignity::Enemy,
            AvasthaDignity::GreatEnemy,
            AvasthaDignity::Debilitated,
        ] {
            assert_roundtrip(&value);
        }
        assert_roundtrip(&AvasthaFriendship::Compound);
        assert_roundtrip(&AvasthaFriendship::Natural);
        assert_roundtrip(&AvasthaPriority::AfflictionFirst);
        assert_roundtrip(&AvasthaPriority::DignityFirst);
        assert_roundtrip(&RetrogradeMissingPolicy::Ignore);
        assert_roundtrip(&RetrogradeMissingPolicy::Error);
        assert_roundtrip(
            &AvasthaOptions::new()
                .with_friendship(AvasthaFriendship::Natural)
                .with_priority(AvasthaPriority::DignityFirst),
        );

        for value in [
            VargaDipadyaScheme::Shadvarga,
            VargaDipadyaScheme::Saptavarga,
            VargaDipadyaScheme::Dasavarga,
            VargaDipadyaScheme::Shodasavarga,
        ] {
            assert_roundtrip(&value);
        }
        assert_roundtrip(&VargaDipadyaDignityMode::FullDignity);
        assert_roundtrip(&VargaDipadyaDignityMode::RelationOnly);
        assert_roundtrip(
            &VargaDipadyaOptions::new()
                .with_scheme(VargaDipadyaScheme::Dasavarga)
                .with_dignity_mode(VargaDipadyaDignityMode::RelationOnly)
                .with_strong_threshold(12.5),
        );

        for kind in YogaKind::ALL {
            assert_roundtrip(&kind);
        }
        for connection in [
            YogaConnection::Conjunction,
            YogaConnection::MutualAspect,
            YogaConnection::Exchange,
        ] {
            assert_roundtrip(&connection);
        }
        assert_roundtrip(&YogaConnectionOptions::new());
        assert_roundtrip(&LakshmiScheme::Phaladeepika);
        assert_roundtrip(&LakshmiScheme::Bphs36);
        assert_roundtrip(&YogaOptions::new().with_include_kala_sarpa(false));
    }

    #[test]
    fn vedic_reports_roundtrip_on_synthetic_chart() {
        let chart = synthetic_vedic_chart();

        let avasthas_report = avasthas(&chart, &AvasthaOptions::new()).expect("avasthas");
        let restored = assert_roundtrip(&avasthas_report);
        assert_eq!(restored.planets().len(), 7);

        let varga = varga_dipadya(&chart, &VargaDipadyaOptions::new()).expect("varga dipadya");
        let restored = assert_roundtrip(&varga);
        assert_eq!(restored.planets().len(), 7);
        let raw = serde_json::to_value(&varga).expect("to value");
        assert!(raw.get("options").is_some());

        let yoga_report = yogas(&chart, &YogaOptions::new()).expect("yogas");
        let restored = assert_roundtrip(&yoga_report);
        assert_eq!(restored.schema_version(), YOGA_REPORT_SCHEMA_VERSION);
        let raw = serde_json::to_value(&yoga_report).expect("to value");
        assert_eq!(raw["schema_version"], 1);
    }

    #[cfg(feature = "octant")]
    mod vendor_only {
        use super::*;
        use genitura::{
            InputError, MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory, Zodiac,
        };

        struct TempDataDir {
            path: std::path::PathBuf,
        }

        impl TempDataDir {
            fn vendor_octant() -> Self {
                use std::sync::atomic::{AtomicU64, Ordering};

                static COUNTER: AtomicU64 = AtomicU64::new(0);
                let id = COUNTER.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!(
                    "genitura-extensions-v8-{}-{id}",
                    std::process::id()
                ));
                let _ = std::fs::remove_dir_all(&path);
                std::fs::create_dir_all(&path).expect("create temporary data directory");
                let workspace_root =
                    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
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
                    std::fs::copy(workspace_root.join(source), path.join(target))
                        .expect("copy vendor Octant data file");
                }
                Self { path }
            }
        }

        impl Drop for TempDataDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.path);
            }
        }

        fn open_vendor() -> (TempDataDir, OctantEphemeris) {
            let directory = TempDataDir::vendor_octant();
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
                    .expect("VSOP87 is available for planets");
            }
            config.set_without_body(Body::Pluto).expect("remove Pluto");
            config.set_moon_theory(MoonTheory::Elp2000);
            let ephemeris =
                OctantEphemeris::open_with_config(&directory.path, &config).expect("open Octant");
            (directory, ephemeris)
        }

        fn build_chart(
            ephemeris: &OctantEphemeris,
            civil_text: &str,
            zodiac: Zodiac,
            house_system: HouseSystem,
        ) -> NatalChart {
            let civil = CivilDateTime::parse_iso(civil_text).expect("civil");
            let observer = Observer::new(
                GeographicLatitude::from_degrees(51.5).expect("latitude"),
                GeographicLongitude::from_degrees(0.0).expect("longitude"),
                0.0,
            )
            .expect("observer");
            let birth = BirthData::builder()
                .local(civil, TimeZone::Utc)
                .observer(observer)
                .build()
                .expect("birth");
            NatalChart::builder(ephemeris, &birth)
                .zodiac(zodiac)
                .house_system(house_system)
                .build()
                .expect("natal chart")
        }

        #[test]
        fn profection_synastry_and_composite_roundtrip_with_vendor_data() {
            let (_directory, ephemeris) = open_vendor();
            let tropical = build_chart(
                &ephemeris,
                "1990-06-15T12:00:00",
                Zodiac::Tropical,
                HouseSystem::Placidus,
            );
            let other = build_chart(
                &ephemeris,
                "1992-03-20T08:30:00",
                Zodiac::Tropical,
                HouseSystem::Placidus,
            );

            // Профекции всех уровней и опор.
            let target_civil =
                CivilDateTime::parse_iso("2020-06-15T08:30:00").expect("target civil");
            let target = Moment::from_local(
                target_civil,
                TimeZone::Utc,
                None,
                AmbiguityPolicy::default(),
            )
            .expect("target moment")
            .utc();
            let options = ProfectionOptions::new().anchor(ProfectionAnchor::Moon);
            let daily = daily_profection(&tropical, target, &options).expect("daily profection");
            assert_eq!(daily.level(), ProfectionLevel::Daily);
            assert!(daily.day_index().is_some());
            let hourly = hourly_profection(&tropical, target, &options).expect("hourly profection");
            assert_eq!(hourly.level(), ProfectionLevel::Hourly);
            assert!(hourly.hour_index().is_some());
            let generic = profection(&tropical, target, ProfectionLevel::Hourly, &options)
                .expect("generic hourly profection");
            assert_eq!(generic.house(), hourly.house());
            assert_eq!(generic.anchor(), ProfectionAnchor::Moon);
            let annual = annual_profection(&tropical, target, &options).expect("annual profection");
            assert_roundtrip(&annual);
            assert_roundtrip(&hourly);
            let restored = assert_roundtrip(&generic);
            assert_eq!(restored.level(), ProfectionLevel::Hourly);
            assert_eq!(restored.anchor(), ProfectionAnchor::Moon);

            // Синастрия: межкартные аспекты, оверлеи и serde.
            let synastry_result =
                synastry(&tropical, &other, &SynastryOptions::new()).expect("synastry");
            assert!(!synastry_result.aspects().is_empty());
            assert!(!synastry_result.a_in_b_houses().is_empty());
            let restored = assert_roundtrip(&synastry_result);
            assert_eq!(restored.aspects().len(), synastry_result.aspects().len());
            assert_roundtrip(&SynastryOptions::new().aspects(AspectOptions::all()));

            // Композит: позиции, дома, аспекты и serde.
            let composite =
                composite_chart(&tropical, &other, &CompositeOptions::new()).expect("composite");
            assert!(!composite.positions().is_empty());
            assert!(!composite.aspects().is_empty());
            let restored = assert_roundtrip(&composite);
            assert_eq!(restored.zodiac(), composite.zodiac());
            assert_eq!(restored.house_system(), composite.house_system());
            assert_roundtrip(&CompositeOptions::new());

            // Разные зодиаки/системы домов отклоняются типизированной ошибкой.
            let sidereal = build_chart(
                &ephemeris,
                "1992-03-20T08:30:00",
                Zodiac::Sidereal(Ayanamsha::Lahiri),
                HouseSystem::Placidus,
            );
            assert!(matches!(
                synastry(&tropical, &sidereal, &SynastryOptions::new()),
                Err(Error::Input(InputError::InvalidValue {
                    field: "synastry.zodiac",
                    ..
                }))
            ));
            assert!(matches!(
                composite_chart(&tropical, &sidereal, &CompositeOptions::new()),
                Err(Error::Input(InputError::InvalidValue {
                    field: "composite.zodiac",
                    ..
                }))
            ));
            let whole_sign = build_chart(
                &ephemeris,
                "1992-03-20T08:30:00",
                Zodiac::Tropical,
                HouseSystem::WholeSign,
            );
            assert!(matches!(
                composite_chart(&tropical, &whole_sign, &CompositeOptions::new()),
                Err(Error::Input(InputError::InvalidValue {
                    field: "composite.house_system",
                    ..
                }))
            ));
        }
    }
}

//! Интеграционные тесты варга-дипадьи / Вимшопака-балы (`varga_dipadya.rs`).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError, Sign};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    AvasthaFriendship, Graha, Varga, VargaDipadyaBand, VargaDipadyaDignity,
    VargaDipadyaDignityMode, VargaDipadyaOptions, VargaDipadyaScheme, VedicChart, VedicOptions,
    varga_dipadya,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment() -> Moment {
    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil");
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
        other => panic!("unexpected graha {other:?}"),
    }
}

fn chart_with(overrides: &[(Graha, f64)]) -> VedicChart {
    let mut placements = [
        (Graha::Sun, 180.0),     // Libra
        (Graha::Moon, 120.0),    // 0° Leo
        (Graha::Mercury, 60.0),  // Gemini
        (Graha::Venus, 90.0),    // Cancer
        (Graha::Mars, 180.0),    // Libra
        (Graha::Jupiter, 180.0), // Libra
        (Graha::Saturn, 270.0),  // Capricorn
    ];
    for &(graha, degrees) in overrides {
        let entry = placements
            .iter_mut()
            .find(|(item, _)| *item == graha)
            .expect("base chart has all seven grahas");
        entry.1 = degrees;
    }
    let points: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, degrees)| (point_for(graha), longitude(degrees)))
        .collect();
    VedicChart::from_placements(moment(), longitude(0.0), &points, VedicOptions::default())
        .expect("chart")
}

/// Луна в 0° Льва; Солнце, Марс и Юпитер — в Весах (временные друзья Луны
/// из Льва; естественно Солнце — друг Луны, Марс и Юпитер — нейтралы).
fn moon_leo_chart() -> VedicChart {
    chart_with(&[])
}

fn assert_close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{label}: expected {expected}, got {actual}"
    );
}

fn assert_invalid_field(error: Error, expected: &str) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. })
        | Error::Input(InputError::NonFinite { field })
        | Error::Input(InputError::OutOfRange { field }) => assert_eq!(field, expected),
        other => panic!("unexpected error: {other:?}"),
    }
}

fn check_parts(
    report: &genitura_vedic::VargaDipadyaReport,
    graha: Graha,
    expected: &[(Varga, Sign, Graha, VargaDipadyaDignity, f64, f64, f64)],
) -> f64 {
    let planet = report.planet(graha).expect("planet");
    assert_eq!(planet.parts().len(), expected.len());
    for (part, &(varga, sign, lord, dignity, weight, vishva, score)) in
        planet.parts().iter().zip(expected.iter())
    {
        assert_eq!(part.varga(), varga);
        assert_eq!(part.sign(), sign);
        assert_eq!(part.sign_lord(), lord);
        assert_eq!(part.dignity(), dignity);
        assert_close(part.weight(), weight, "weight");
        assert_close(part.varga_vishva(), vishva, "varga_vishva");
        assert_close(part.score(), score, "score");
    }
    expected.iter().map(|entry| entry.6).sum()
}

#[test]
fn moon_manual_shadvarga_and_saptavarga_values() {
    use VargaDipadyaDignity::{Friend, GreatFriend, Neutral};

    let chart = moon_leo_chart();
    let compound = varga_dipadya(
        &chart,
        &VargaDipadyaOptions::new().with_scheme(VargaDipadyaScheme::Shadvarga),
    )
    .expect("shadvarga");
    let expected = [
        (
            Varga::D1,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            6.0,
            18.0,
            5.4,
        ),
        (
            Varga::D2,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            2.0,
            18.0,
            1.8,
        ),
        (
            Varga::D3,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            4.0,
            18.0,
            3.6,
        ),
        (Varga::D9, Sign::Aries, Graha::Mars, Friend, 5.0, 15.0, 3.75),
        (
            Varga::D12,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            2.0,
            18.0,
            1.8,
        ),
        (
            Varga::D30,
            Sign::Aries,
            Graha::Mars,
            Friend,
            1.0,
            15.0,
            0.75,
        ),
    ];
    let total = check_parts(&compound, Graha::Moon, &expected);
    assert_close(total, 17.1, "sum of expected");
    let moon = compound.planet(Graha::Moon).expect("moon");
    assert_close(moon.total(), 17.1, "moon shadvarga total");
    assert!(moon.is_strong());
    assert_eq!(moon.band(), VargaDipadyaBand::Full);

    // Естественная дружба: Солнце — друг (15), Марс — нейтрал (10).
    let natural = varga_dipadya(
        &chart,
        &VargaDipadyaOptions::new()
            .with_scheme(VargaDipadyaScheme::Shadvarga)
            .with_friendship(AvasthaFriendship::Natural),
    )
    .expect("natural");
    assert_close(
        natural.planet(Graha::Moon).unwrap().total(),
        13.5,
        "natural total",
    );
    let moon = natural.planet(Graha::Moon).unwrap();
    assert!(!moon.is_strong());
    assert_eq!(moon.band(), VargaDipadyaBand::Moderate);
    let expected_natural = [
        (Varga::D1, Sign::Leo, Graha::Sun, Friend, 6.0, 15.0, 4.5),
        (Varga::D2, Sign::Leo, Graha::Sun, Friend, 2.0, 15.0, 1.5),
        (Varga::D3, Sign::Leo, Graha::Sun, Friend, 4.0, 15.0, 3.0),
        (Varga::D9, Sign::Aries, Graha::Mars, Neutral, 5.0, 10.0, 2.5),
        (Varga::D12, Sign::Leo, Graha::Sun, Friend, 2.0, 15.0, 1.5),
        (
            Varga::D30,
            Sign::Aries,
            Graha::Mars,
            Neutral,
            1.0,
            10.0,
            0.5,
        ),
    ];
    check_parts(&natural, Graha::Moon, &expected_natural);

    // Саптаварга добавляет D7 (0° Льва → Лев, Солнце → великий друг).
    let saptavarga = varga_dipadya(
        &chart,
        &VargaDipadyaOptions::new().with_scheme(VargaDipadyaScheme::Saptavarga),
    )
    .expect("saptavarga");
    let moon = saptavarga.planet(Graha::Moon).unwrap();
    assert_eq!(moon.parts().len(), 7);
    let expected_sapta = [
        (
            Varga::D1,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            5.0,
            18.0,
            4.5,
        ),
        (
            Varga::D2,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            2.0,
            18.0,
            1.8,
        ),
        (
            Varga::D3,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            3.0,
            18.0,
            2.7,
        ),
        (
            Varga::D7,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            2.5,
            18.0,
            2.25,
        ),
        (
            Varga::D9,
            Sign::Aries,
            Graha::Mars,
            Friend,
            4.5,
            15.0,
            3.375,
        ),
        (
            Varga::D12,
            Sign::Leo,
            Graha::Sun,
            GreatFriend,
            2.0,
            18.0,
            1.8,
        ),
        (
            Varga::D30,
            Sign::Aries,
            Graha::Mars,
            Friend,
            1.0,
            15.0,
            0.75,
        ),
    ];
    check_parts(&saptavarga, Graha::Moon, &expected_sapta);
    assert_close(moon.total(), 17.175, "moon saptavarga total");

    // Dasavarga / Shodasavarga: инварианты и отсутствие узлов.
    for scheme in [
        VargaDipadyaScheme::Dasavarga,
        VargaDipadyaScheme::Shodasavarga,
    ] {
        let report = varga_dipadya(&chart, &VargaDipadyaOptions::new().with_scheme(scheme))
            .expect("scheme report");
        assert_eq!(report.planets().len(), 7);
        assert!(report.planet(Graha::Rahu).is_none());
        assert_eq!(report.is_strong(Graha::Rahu), None);
        let weights = scheme.weights();
        assert_close(
            weights.iter().map(|(_, weight)| weight).sum::<f64>(),
            20.0,
            "weights sum",
        );
        for planet in report.iter() {
            assert_eq!(planet.parts().len(), weights.len());
            let mut sum = 0.0;
            for (part, &(varga, weight)) in planet.parts().iter().zip(weights.iter()) {
                assert_eq!(part.varga(), varga);
                assert_close(part.weight(), weight, "scheme weight");
                assert_close(
                    part.score(),
                    part.weight() * part.varga_vishva() / 20.0,
                    "part formula",
                );
                sum += part.score();
            }
            assert_close(planet.total(), sum, "total equals parts sum");
            assert!((0.0..=20.0).contains(&planet.total()));
        }
        assert_eq!(report.ranked().len(), 7);
    }
}

#[test]
fn full_vs_relation_only_modes() {
    let chart = chart_with(&[(Graha::Mars, 280.0)]); // 10° Козерога
    let full = varga_dipadya(
        &chart,
        &VargaDipadyaOptions::new()
            .with_scheme(VargaDipadyaScheme::Shadvarga)
            .with_friendship(AvasthaFriendship::Natural)
            .with_dignity_mode(VargaDipadyaDignityMode::FullDignity),
    )
    .expect("full");
    let mars_d1 = full.planet(Graha::Mars).unwrap().parts()[0];
    assert_eq!(mars_d1.sign(), Sign::Capricorn);
    assert_eq!(mars_d1.dignity(), VargaDipadyaDignity::Exalted);
    assert_close(mars_d1.varga_vishva(), 20.0, "exalted points");

    let relation = varga_dipadya(
        &chart,
        &VargaDipadyaOptions::new()
            .with_scheme(VargaDipadyaScheme::Shadvarga)
            .with_friendship(AvasthaFriendship::Natural)
            .with_dignity_mode(VargaDipadyaDignityMode::RelationOnly),
    )
    .expect("relation");
    let mars_d1 = relation.planet(Graha::Mars).unwrap().parts()[0];
    assert_eq!(mars_d1.sign(), Sign::Capricorn);
    assert_eq!(mars_d1.dignity(), VargaDipadyaDignity::Neutral);
    assert_close(mars_d1.varga_vishva(), 10.0, "relation neutral points");
}

#[test]
fn deterministic_ranking_threshold_and_defaults() {
    let chart = moon_leo_chart();
    let options = VargaDipadyaOptions::new();
    assert_eq!(options.scheme(), VargaDipadyaScheme::Shodasavarga);
    assert_eq!(options.friendship(), AvasthaFriendship::Compound);
    assert_eq!(options.dignity_mode(), VargaDipadyaDignityMode::FullDignity);
    assert_close(options.strong_threshold(), 15.0, "default threshold");

    let report = varga_dipadya(&chart, &options).expect("report");
    let ranked = report.ranked();
    assert_eq!(ranked.len(), 7);
    for pair in ranked.windows(2) {
        assert!(pair[0].total() >= pair[1].total());
    }
    for planet in report.iter() {
        let greater = report
            .iter()
            .filter(|other| other.total() > planet.total() + 1e-9)
            .count();
        assert_eq!(usize::from(planet.rank()), greater + 1);
        assert_eq!(planet.is_strong(), planet.total() + 1e-9 >= 15.0);
        let expected_band = if planet.total() < 5.0 - 1e-9 {
            VargaDipadyaBand::Negligible
        } else if planet.total() < 10.0 - 1e-9 {
            VargaDipadyaBand::Small
        } else if planet.total() < 15.0 - 1e-9 {
            VargaDipadyaBand::Moderate
        } else {
            VargaDipadyaBand::Full
        };
        assert_eq!(planet.band(), expected_band);
    }

    // Для Shadvarga Moon = 17.1: порог 17.2 отключает is_strong.
    let shadvarga = VargaDipadyaOptions::new().with_scheme(VargaDipadyaScheme::Shadvarga);
    let strict = varga_dipadya(&chart, &shadvarga.with_strong_threshold(17.2)).unwrap();
    assert!(!strict.planet(Graha::Moon).unwrap().is_strong());
    assert_close(strict.planet(Graha::Moon).unwrap().total(), 17.1, "total");
    let exact = varga_dipadya(&chart, &shadvarga.with_strong_threshold(17.1)).unwrap();
    assert!(exact.planet(Graha::Moon).unwrap().is_strong());

    let zero = varga_dipadya(&chart, &shadvarga.with_strong_threshold(0.0)).unwrap();
    assert!(zero.iter().all(|planet| planet.is_strong()));
    let high = varga_dipadya(&chart, &shadvarga.with_strong_threshold(20.0)).unwrap();
    assert!(!high.planet(Graha::Moon).unwrap().is_strong());

    for threshold in [-0.1, 20.1, f64::NAN, f64::INFINITY] {
        let error = varga_dipadya(&chart, &shadvarga.with_strong_threshold(threshold))
            .expect_err("invalid threshold");
        assert_invalid_field(error, "varga_dipadya.strong_threshold");
    }
}

#[test]
fn missing_graha_is_an_error() {
    let partial = VedicChart::from_placements(
        moment(),
        longitude(0.0),
        &[
            (ChartPoint::Body(Body::Sun), longitude(0.0)),
            (ChartPoint::Body(Body::Moon), longitude(30.0)),
        ],
        VedicOptions::default(),
    )
    .expect("partial");
    let error = varga_dipadya(&partial, &VargaDipadyaOptions::default()).unwrap_err();
    assert_invalid_field(error, "varga_dipadya.graha");
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let json = serde_json::to_value(value).expect("serialize");
        let back: T = serde_json::from_value(json).expect("deserialize");
        assert_eq!(&back, value);
    }

    #[test]
    fn varga_dipadya_serde_roundtrip_and_negative_cases() {
        assert_roundtrip(&VargaDipadyaOptions::default());
        let options = VargaDipadyaOptions::new()
            .with_scheme(VargaDipadyaScheme::Dasavarga)
            .with_friendship(AvasthaFriendship::Natural)
            .with_dignity_mode(VargaDipadyaDignityMode::RelationOnly)
            .with_strong_threshold(12.5);
        assert_roundtrip(&options);
        for scheme in [
            VargaDipadyaScheme::Shadvarga,
            VargaDipadyaScheme::Saptavarga,
            VargaDipadyaScheme::Dasavarga,
            VargaDipadyaScheme::Shodasavarga,
        ] {
            assert_roundtrip(&scheme);
        }
        assert_roundtrip(&VargaDipadyaDignityMode::FullDignity);
        assert_roundtrip(&VargaDipadyaDignityMode::RelationOnly);
        for dignity in VargaDipadyaDignity::ALL {
            assert_roundtrip(&dignity);
        }
        for band in [
            VargaDipadyaBand::Negligible,
            VargaDipadyaBand::Small,
            VargaDipadyaBand::Moderate,
            VargaDipadyaBand::Full,
        ] {
            assert_roundtrip(&band);
        }

        let chart = moon_leo_chart();
        let report = varga_dipadya(&chart, &options).expect("report");
        assert_roundtrip(&report);
        for planet in report.iter() {
            assert_roundtrip(planet);
            for part in planet.parts() {
                assert_roundtrip(part);
            }
        }

        // Негативные JSON для опций.
        let base = serde_json::to_value(options).unwrap();
        for (key, bad) in [
            ("strong_threshold", json!(20.1)),
            ("strong_threshold", json!(-1.0)),
            ("strong_threshold", json!("NaN")),
            ("extra", json!(1)),
            ("scheme", json!("Unknown")),
            ("dignity_mode", json!("Unknown")),
            ("friendship", json!("Unknown")),
        ] {
            let mut value = base.clone();
            value[key] = bad;
            assert!(
                serde_json::from_value::<VargaDipadyaOptions>(value).is_err(),
                "options field {key} should be rejected"
            );
        }

        // Негативные JSON для отчёта.
        let report_value = serde_json::to_value(&report).unwrap();
        let mut value = report_value.clone();
        value["extra"] = json!(1);
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][0]["total"] = json!(19.999);
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][0]["rank"] = json!(7);
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][0]["parts"][0]["score"] = json!(20.0);
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][0]["parts"][0]["weight"] = json!(1.0);
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][0]["parts"][0]["sign_lord"] = json!("Sun");
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][0]["parts"][0]["dignity"] = json!("Unknown");
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value = report_value.clone();
        value["planets"][1]["graha"] = json!("Sun");
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());

        let mut value: Value = report_value;
        value["planets"][0]["parts"] = json!([]);
        assert!(serde_json::from_value::<genitura_vedic::VargaDipadyaReport>(value).is_err());
    }
}

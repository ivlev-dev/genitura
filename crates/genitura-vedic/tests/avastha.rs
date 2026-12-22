//! Интеграционные тесты деептади-авастх (`avastha.rs`).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError, Motion, Node};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::shadbala::CombustionPolicy;
use genitura_vedic::{
    AvasthaDignity, AvasthaFriendship, AvasthaOptions, AvasthaPriority, DeeptadiAvastha, Graha,
    PointEphemeris, RetrogradeMissingPolicy, SHADBALA_GRAHAS, VedicChart, VedicOptions, avasthas,
    deeptadi_avastha,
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
        Graha::Rahu => ChartPoint::Node(Node::MeanNorth),
        Graha::Ketu => ChartPoint::Node(Node::MeanSouth),
        other => panic!("unexpected graha {other:?}"),
    }
}

fn base_placements() -> Vec<(Graha, f64)> {
    vec![
        (Graha::Sun, 0.0),       // Aries
        (Graha::Moon, 30.0),     // Taurus
        (Graha::Mercury, 60.0),  // Gemini
        (Graha::Venus, 90.0),    // Cancer
        (Graha::Mars, 120.0),    // Leo
        (Graha::Jupiter, 150.0), // Virgo
        (Graha::Saturn, 180.0),  // Libra
    ]
}

fn chart_with(overrides: &[(Graha, f64)]) -> VedicChart {
    let mut placements = base_placements();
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

fn pure_options() -> AvasthaOptions {
    AvasthaOptions::new()
        .with_combustion_policy(CombustionPolicy::Disabled)
        .with_malefic_company(false)
        .with_retrograde_state(false)
}

fn assert_invalid_field(error: Error, expected: &str) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. })
        | Error::Input(InputError::NonFinite { field })
        | Error::Input(InputError::OutOfRange { field }) => assert_eq!(field, expected),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn every_deeptadi_avastha_has_a_synthetic_example() {
    let pure = pure_options();
    let mut seen = Vec::new();

    // Deepta: Марс в Козероге (экзальтация).
    let chart = chart_with(&[(Graha::Mars, 280.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Deepta);
    assert_eq!(planet.dignity(), AvasthaDignity::Exalted);
    seen.push(planet.avastha());

    // Swastha: Марс в Скорпионе (собственный знак), затем в Овне (мулатрикона).
    let chart = chart_with(&[(Graha::Mars, 220.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Swastha);
    assert_eq!(planet.dignity(), AvasthaDignity::OwnSign);
    seen.push(planet.avastha());

    let chart = chart_with(&[(Graha::Mars, 10.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Swastha);
    assert_eq!(planet.dignity(), AvasthaDignity::Moolatrikona);
    let no_moola = avasthas(&chart, &pure.with_moolatrikona_as_swastha(false))
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(no_moola.avastha(), DeeptadiAvastha::Swastha);
    assert_eq!(no_moola.dignity(), AvasthaDignity::OwnSign);

    // Pramudita: Марс в Льве (естественный друг Солнце), Солнце в Весах — временный друг.
    let chart = chart_with(&[(Graha::Mars, 120.0), (Graha::Sun, 180.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Pramudita);
    assert_eq!(planet.dignity(), AvasthaDignity::GreatFriend);
    seen.push(planet.avastha());

    // Santa: Марс в Весах (нейтрал к Венере), Венера в Стрельце — временный друг.
    let chart = chart_with(&[(Graha::Mars, 180.0), (Graha::Venus, 240.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Santa);
    assert_eq!(planet.dignity(), AvasthaDignity::Friend);
    seen.push(planet.avastha());

    // Santa в естественной дружбе: Марс в знаке друга Солнца (Лев).
    let natural = pure.with_friendship(AvasthaFriendship::Natural);
    let chart = chart_with(&[(Graha::Mars, 130.0)]);
    let planet = avasthas(&chart, &natural)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Santa);

    // Deena: Марс в Льве, Солнце тоже во Льве — друг + временный враг = нейтрал.
    let chart = chart_with(&[(Graha::Mars, 120.0), (Graha::Sun, 120.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Deena);
    assert_eq!(planet.dignity(), AvasthaDignity::Neutral);
    seen.push(planet.avastha());

    // Khala: Марс в Весах (нейтрал к Венере), Венера тоже в Весах — временный враг.
    let chart = chart_with(&[(Graha::Mars, 180.0), (Graha::Venus, 180.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Khala);
    assert_eq!(planet.dignity(), AvasthaDignity::Enemy);
    seen.push(planet.avastha());

    // Atikhala: Марс в Близнецах (враг Меркурий), Меркурий тоже в Близнецах.
    let chart = chart_with(&[(Graha::Mars, 60.0), (Graha::Mercury, 60.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Atikhala);
    assert_eq!(planet.dignity(), AvasthaDignity::GreatEnemy);
    seen.push(planet.avastha());

    // Duhkhita: Марс в Раке (дебитация).
    let chart = chart_with(&[(Graha::Mars, 100.0)]);
    let planet = avasthas(&chart, &pure)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Duhkhita);
    assert_eq!(planet.dignity(), AvasthaDignity::Debilitated);
    seen.push(planet.avastha());

    // Vikala: Марс вместе с Сатурном в одном знаке (вредитель), без сожжения.
    let chart = chart_with(&[(Graha::Mars, 120.0), (Graha::Saturn, 120.0)]);
    let options = pure.with_malefic_company(true);
    let planet = avasthas(&chart, &options)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Vikala);
    assert!(planet.malefic_company());
    assert!(!planet.combust());
    seen.push(planet.avastha());

    // Kopa: Марс в 10° Овна при Солнце в 0° Овна (орбис 17°, сожжение).
    let chart = chart_with(&[(Graha::Sun, 0.0), (Graha::Mars, 10.0)]);
    let options = pure.with_combustion_policy(CombustionPolicy::Standard);
    let planet = avasthas(&chart, &options)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Kopa);
    assert!(planet.combust());
    let combustion = planet.combustion().expect("mars combustion info");
    assert!(combustion.is_combust());
    assert!((combustion.orb_deg() - 17.0).abs() < 1e-9);
    seen.push(planet.avastha());

    // Vakra: ретроградный Марс по скорости/движению.
    let chart = chart_with(&[(Graha::Mars, 120.0)])
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new()
                .with_speed_deg_per_day(Some(-0.3))
                .with_motion(Some(Motion::Retrograde)),
        )
        .unwrap();
    let options = pure.with_retrograde_state(true);
    let planet = avasthas(&chart, &options)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(planet.avastha(), DeeptadiAvastha::Vakra);
    assert!(planet.retrograde());
    assert!(planet.retrograde_known());
    seen.push(planet.avastha());

    for avastha in DeeptadiAvastha::ALL {
        assert!(seen.contains(&avastha), "missing example for {avastha:?}");
    }
}

#[test]
fn priority_between_combustion_and_dignity_is_explicit() {
    // Солнце 0° Козерога, Марс 10° Козерога: Марс экзальтирован, но сожжён
    // (10° <= 17°), а также делит знак с Солнцем (вредитель).
    let chart = chart_with(&[(Graha::Sun, 270.0), (Graha::Mars, 280.0)]);
    let affliction = AvasthaOptions::new();
    let mars = avasthas(&chart, &affliction)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(mars.dignity(), AvasthaDignity::Exalted);
    assert!(mars.combust());
    assert!(mars.malefic_company());
    assert_eq!(mars.avastha(), DeeptadiAvastha::Kopa);

    let dignity = AvasthaOptions::new().with_priority(AvasthaPriority::DignityFirst);
    let mars = avasthas(&chart, &dignity)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(mars.avastha(), DeeptadiAvastha::Deepta);
    assert!(mars.combust());
    assert!(mars.malefic_company());

    let disabled = AvasthaOptions::new()
        .with_combustion_policy(CombustionPolicy::Disabled)
        .with_malefic_company(false);
    let mars = avasthas(&chart, &disabled)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(mars.avastha(), DeeptadiAvastha::Deepta);
    assert!(mars.combustion().is_none());
    assert!(!mars.combust());
    assert!(!mars.malefic_company());

    // Без сожжения, но с соединением вредителя: Kopa не срабатывает, Vikala да.
    let chart = chart_with(&[(Graha::Mars, 120.0), (Graha::Saturn, 120.0)]);
    let options = AvasthaOptions::new()
        .with_combustion_policy(CombustionPolicy::Disabled)
        .with_malefic_company(true);
    let mars = avasthas(&chart, &options)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert_eq!(mars.avastha(), DeeptadiAvastha::Vikala);

    // Отключение Vikala возвращает знаковое состояние.
    let no_vikala = avasthas(&chart, &options.with_malefic_company(false))
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert!(!no_vikala.malefic_company());
    assert_ne!(no_vikala.avastha(), DeeptadiAvastha::Vikala);
}

#[test]
fn combustion_boundaries_and_retrograde_orbs() {
    let options = pure_options().with_combustion_policy(CombustionPolicy::Standard);
    // Марс: орбис 17°, граница включительна.
    let at_orb = chart_with(&[(Graha::Sun, 0.0), (Graha::Mars, 17.0)]);
    let mars = avasthas(&at_orb, &options)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert!(mars.combust());
    assert_eq!(mars.avastha(), DeeptadiAvastha::Kopa);
    let beyond = chart_with(&[(Graha::Sun, 0.0), (Graha::Mars, 17.001)]);
    let mars = avasthas(&beyond, &options)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert!(!mars.combust());
    assert_ne!(mars.avastha(), DeeptadiAvastha::Kopa);

    // Меркурий: 14° прямо, 12° ретроградно. 13° — вне орбиса только в ретро.
    let retro_chart = chart_with(&[(Graha::Sun, 0.0), (Graha::Mercury, 13.0)])
        .with_point_ephemeris(
            point_for(Graha::Mercury),
            PointEphemeris::new()
                .with_speed_deg_per_day(Some(-0.2))
                .with_motion(Some(Motion::Retrograde)),
        )
        .unwrap();
    let mercury = avasthas(&retro_chart, &options)
        .unwrap()
        .planet(Graha::Mercury)
        .copied()
        .unwrap();
    assert!(!mercury.combust());
    assert!((mercury.combustion().unwrap().orb_deg() - 12.0).abs() < 1e-9);

    let direct_chart = chart_with(&[(Graha::Sun, 0.0), (Graha::Mercury, 13.0)]);
    let mercury = avasthas(&direct_chart, &options)
        .unwrap()
        .planet(Graha::Mercury)
        .copied()
        .unwrap();
    assert!(mercury.combust());
    assert!((mercury.combustion().unwrap().orb_deg() - 14.0).abs() < 1e-9);

    // Солнце не бывает сожжённым, combustion() == None.
    let sun = avasthas(&chart_with(&[]), &options)
        .unwrap()
        .planet(Graha::Sun)
        .copied()
        .unwrap();
    assert!(sun.combustion().is_none());
    assert!(!sun.combust());
}

#[test]
fn retrograde_missing_policy_and_speed_only_motion() {
    let chart = chart_with(&[(Graha::Mars, 120.0)]);
    let strict = AvasthaOptions::new()
        .with_combustion_policy(CombustionPolicy::Disabled)
        .with_malefic_company(false)
        .with_retrograde_state(true)
        .with_missing_retrograde(RetrogradeMissingPolicy::Error);
    let error = deeptadi_avastha(&chart, Graha::Mars, &strict).expect_err("missing motion");
    assert_invalid_field(error, "avastha.retrograde");

    // Для Солнца ретроградность не требуется.
    let sun = deeptadi_avastha(&chart, Graha::Sun, &strict).expect("sun no retrograde");
    assert_eq!(sun, DeeptadiAvastha::Deepta);

    // По умолчанию (Ignore) отсутствие данных — не ретроградность.
    let ignore = strict.with_missing_retrograde(RetrogradeMissingPolicy::Ignore);
    let planet = avasthas(&chart, &ignore)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert!(!planet.retrograde());
    assert!(!planet.retrograde_known());
    assert_ne!(planet.avastha(), DeeptadiAvastha::Vakra);

    // Достаточно одной отрицательной скорости без Motion.
    let speed_only = chart_with(&[(Graha::Mars, 120.0)])
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new().with_speed_deg_per_day(Some(-0.1)),
        )
        .unwrap();
    let planet = avasthas(&speed_only, &ignore)
        .unwrap()
        .planet(Graha::Mars)
        .copied()
        .unwrap();
    assert!(planet.retrograde());
    assert!(planet.retrograde_known());
    assert_eq!(planet.avastha(), DeeptadiAvastha::Vakra);
}

#[test]
fn errors_missing_graha_and_nodes() {
    let chart = chart_with(&[]);
    let error = deeptadi_avastha(&chart, Graha::Rahu, &AvasthaOptions::default())
        .expect_err("node unsupported");
    assert_invalid_field(error, "avastha.graha");

    let partial = VedicChart::from_placements(
        moment(),
        longitude(0.0),
        &[(ChartPoint::Body(Body::Sun), longitude(0.0))],
        VedicOptions::default(),
    )
    .expect("partial chart");
    let error = deeptadi_avastha(&partial, Graha::Mars, &AvasthaOptions::default())
        .expect_err("missing mars");
    assert_invalid_field(error, "avastha.graha");

    // Для сожжения нужно Солнце (естественная дружба не требует его
    // присутствия для оценки знака, поэтому ошибка именно о Солнце).
    let only_mars = VedicChart::from_placements(
        moment(),
        longitude(0.0),
        &[(ChartPoint::Body(Body::Mars), longitude(120.0))],
        VedicOptions::default(),
    )
    .expect("mars only");
    let options = AvasthaOptions::default().with_friendship(AvasthaFriendship::Natural);
    let error = deeptadi_avastha(&only_mars, Graha::Mars, &options).expect_err("missing sun");
    assert_invalid_field(error, "avastha.sun");
}

#[test]
fn avasthas_result_order_and_accessors() {
    let chart = chart_with(&[]);
    let result = avasthas(&chart, &pure_options()).expect("avasthas");
    assert_eq!(result.planets().len(), 7);
    for (index, graha) in SHADBALA_GRAHAS.iter().enumerate() {
        assert_eq!(result.planets()[index].graha(), *graha);
        assert_eq!(result.planet(*graha).unwrap().graha(), *graha);
        assert!(result.avastha(*graha).is_some());
    }
    assert!(result.planet(Graha::Rahu).is_none());
    assert!(result.avastha(Graha::Ketu).is_none());
    assert_eq!(result.options(), pure_options());
    assert_eq!(result.iter().count(), 7);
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
    fn avastha_types_serde_roundtrip_and_negative_cases() {
        assert_roundtrip(&AvasthaOptions::default());
        let options = AvasthaOptions::new()
            .with_combustion_policy(CombustionPolicy::Disabled)
            .with_friendship(AvasthaFriendship::Natural)
            .with_moolatrikona_as_swastha(false)
            .with_malefic_company(false)
            .with_retrograde_state(true)
            .with_missing_retrograde(RetrogradeMissingPolicy::Error)
            .with_priority(AvasthaPriority::DignityFirst);
        assert_roundtrip(&options);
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
        assert_roundtrip(&RetrogradeMissingPolicy::Ignore);
        assert_roundtrip(&AvasthaPriority::AfflictionFirst);

        let chart = chart_with(&[(Graha::Mars, 280.0)]);
        let result_options = options.with_missing_retrograde(RetrogradeMissingPolicy::Ignore);
        let result = avasthas(&chart, &result_options).expect("avasthas");
        assert_roundtrip(&result);
        assert_roundtrip(result.planet(Graha::Mars).unwrap());

        // Негативные JSON: лишнее поле и неверное перечисление.
        let mut value = serde_json::to_value(AvasthaOptions::default()).unwrap();
        value["extra"] = json!(1);
        assert!(serde_json::from_value::<AvasthaOptions>(value).is_err());

        let mut value = serde_json::to_value(AvasthaOptions::default()).unwrap();
        value["priority"] = json!("Unknown");
        assert!(serde_json::from_value::<AvasthaOptions>(value).is_err());

        let mut value = serde_json::to_value(result.planet(Graha::Mars).unwrap()).unwrap();
        value["extra"] = json!(true);
        assert!(serde_json::from_value::<genitura_vedic::PlanetAvastha>(value).is_err());

        let mut value = serde_json::to_value(&result).unwrap();
        value["extra"] = json!(1);
        assert!(serde_json::from_value::<genitura_vedic::Avasthas>(value).is_err());

        let mut value: Value = serde_json::to_value(&result).unwrap();
        value["planets"][0]["avastha"] = json!("NotAnAvastha");
        assert!(serde_json::from_value::<genitura_vedic::Avasthas>(value).is_err());
    }
}

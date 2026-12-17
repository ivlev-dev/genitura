//! Интеграционные тесты движка силы грах и выбора соуправителей
//! (`docs/conventions/vedic.md` §4.3–4.4).

use genitura_core::{
    Body, ChartPoint, EclipticLongitude, Error, HouseNumber, InputError, Node, Sign,
};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    ArudhaOptions, CoLordPolicy, Graha, GrahaDignity, StrengthFactorKind, StrengthReason,
    VedicChart, VedicOptions, arudha_padas, arudha_padas_from_graha_signs, co_lord_strength,
    graha_strength,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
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
        _ => panic!("unknown graha"),
    }
}

fn chart_from_sign_map(lagna: Sign, signs: &[(Graha, Sign)]) -> VedicChart {
    let placements: Vec<(ChartPoint, EclipticLongitude)> = signs
        .iter()
        .map(|&(graha, sign)| {
            (
                point_for(graha),
                longitude(f64::from(u8::from(sign)) * 30.0 + 3.0),
            )
        })
        .collect();
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(f64::from(u8::from(lagna)) * 30.0 + 3.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

fn assert_invalid_field(error: Error, expected: &str) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, expected);
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

fn chart_a_primary_wins() -> VedicChart {
    // Лагна Овен. Марс в Козероге (экзальтация, 10-й дом), Сатурн в Весах
    // (экзальтация, 7-й дом); Раху в Скорпионе (дебитация, 8-й дом), Кету в
    // Тельце (дебитация, 2-й дом).
    chart_from_sign_map(
        Sign::Aries,
        &[
            (Graha::Sun, Sign::Aries),
            (Graha::Moon, Sign::Gemini),
            (Graha::Mars, Sign::Capricorn),
            (Graha::Mercury, Sign::Leo),
            (Graha::Jupiter, Sign::Aquarius),
            (Graha::Venus, Sign::Pisces),
            (Graha::Saturn, Sign::Libra),
            (Graha::Rahu, Sign::Scorpio),
            (Graha::Ketu, Sign::Taurus),
        ],
    )
}

fn chart_b_co_lords_win() -> VedicChart {
    // Лагна Лев. Марс в Раке (дебитация, 12-й дом), Кету в Скорпионе
    // (экзальтация, 4-й дом); Сатурн в Овне (дебитация, 9-й дом), Раху в
    // Водолее (свой знак, 7-й дом).
    chart_from_sign_map(
        Sign::Leo,
        &[
            (Graha::Sun, Sign::Gemini),
            (Graha::Moon, Sign::Virgo),
            (Graha::Mars, Sign::Cancer),
            (Graha::Mercury, Sign::Sagittarius),
            (Graha::Jupiter, Sign::Virgo),
            (Graha::Venus, Sign::Pisces),
            (Graha::Saturn, Sign::Aries),
            (Graha::Rahu, Sign::Aquarius),
            (Graha::Ketu, Sign::Scorpio),
        ],
    )
}

#[test]
fn graha_strength_factor_breakdown_and_missing_errors() {
    let chart = chart_from_sign_map(
        Sign::Aries,
        &[(Graha::Mars, Sign::Capricorn), (Graha::Ketu, Sign::Taurus)],
    );
    let mars = graha_strength(&chart, Graha::Mars).expect("mars");
    assert_eq!(mars.graha(), Graha::Mars);
    assert_eq!(mars.sign(), Sign::Capricorn);
    assert_eq!(mars.house(), HouseNumber::new(10).unwrap());
    assert_eq!(mars.dignity(), GrahaDignity::Exalted);
    assert_eq!(mars.dignity().points(), 6);
    assert_eq!(mars.total(), 9);
    assert_eq!(mars.factors().len(), 3);
    assert_eq!(mars.factor_points(StrengthFactorKind::Dignity), Some(6));
    assert_eq!(mars.factor_points(StrengthFactorKind::House), Some(3));
    assert_eq!(mars.factor_points(StrengthFactorKind::Aspects), Some(0));
    assert_eq!(mars.factors()[0].reason(), StrengthReason::Exaltation);
    assert_eq!(mars.factors()[1].reason(), StrengthReason::Kendra);
    assert_eq!(
        mars.factors()[2].reason(),
        StrengthReason::Aspected {
            benefic: 0,
            malefic: 0
        }
    );
    assert_eq!(
        mars.factors()
            .iter()
            .map(|factor| factor.points())
            .sum::<i32>(),
        mars.total()
    );

    let ketu = graha_strength(&chart, Graha::Ketu).expect("ketu");
    assert_eq!(ketu.sign(), Sign::Taurus);
    assert_eq!(ketu.house(), HouseNumber::new(2).unwrap());
    assert_eq!(ketu.dignity(), GrahaDignity::Debilitated);
    assert_eq!(ketu.total(), -6);
    assert_eq!(ketu.factors()[1].reason(), StrengthReason::NeutralHouse);

    // Отсутствующая граха и отсутствующий соуправитель — ошибки.
    let only_mars = chart_from_sign_map(Sign::Aries, &[(Graha::Mars, Sign::Capricorn)]);
    let error = graha_strength(&only_mars, Graha::Ketu).expect_err("missing graha");
    assert_invalid_field(error, "strength.graha");
    let error = co_lord_strength(&only_mars, Sign::Scorpio).expect_err("missing co-lord");
    assert_invalid_field(error, "strength.graha");
}

#[test]
fn dignity_table_for_planets_and_nodes() {
    // Знаковые достоинства (без градусов) и приоритет exaltation > debilitation
    // > moolatrikona > own > friend/neutral/enemy.
    let cases = [
        (Graha::Mars, Sign::Aries, GrahaDignity::Moolatrikona),
        (Graha::Mars, Sign::Scorpio, GrahaDignity::OwnSign),
        (Graha::Mars, Sign::Leo, GrahaDignity::Friend),
        (Graha::Mars, Sign::Libra, GrahaDignity::Neutral),
        (Graha::Mars, Sign::Gemini, GrahaDignity::Enemy),
        (Graha::Mars, Sign::Cancer, GrahaDignity::Debilitated),
        (Graha::Sun, Sign::Leo, GrahaDignity::Moolatrikona),
        (Graha::Sun, Sign::Aries, GrahaDignity::Exalted),
        (Graha::Moon, Sign::Cancer, GrahaDignity::OwnSign),
        (Graha::Moon, Sign::Taurus, GrahaDignity::Exalted),
        (Graha::Mercury, Sign::Gemini, GrahaDignity::OwnSign),
        (Graha::Mercury, Sign::Virgo, GrahaDignity::Exalted),
        (Graha::Jupiter, Sign::Pisces, GrahaDignity::OwnSign),
        (
            Graha::Jupiter,
            Sign::Sagittarius,
            GrahaDignity::Moolatrikona,
        ),
        (Graha::Jupiter, Sign::Cancer, GrahaDignity::Exalted),
        (Graha::Venus, Sign::Taurus, GrahaDignity::OwnSign),
        (Graha::Venus, Sign::Libra, GrahaDignity::Moolatrikona),
        (Graha::Venus, Sign::Pisces, GrahaDignity::Exalted),
        (Graha::Saturn, Sign::Aquarius, GrahaDignity::Moolatrikona),
        (Graha::Saturn, Sign::Capricorn, GrahaDignity::OwnSign),
        (Graha::Saturn, Sign::Libra, GrahaDignity::Exalted),
        (Graha::Saturn, Sign::Aries, GrahaDignity::Debilitated),
        // Узлы: Раху экзальт Телец / дебил Скорпион / свой Водолей.
        (Graha::Rahu, Sign::Taurus, GrahaDignity::Exalted),
        (Graha::Rahu, Sign::Scorpio, GrahaDignity::Debilitated),
        (Graha::Rahu, Sign::Aquarius, GrahaDignity::OwnSign),
        (Graha::Rahu, Sign::Libra, GrahaDignity::Friend),
        (Graha::Rahu, Sign::Aries, GrahaDignity::Neutral),
        (Graha::Rahu, Sign::Leo, GrahaDignity::Enemy),
        // Кету: экзальт/свой Скорпион, дебил Телец; в Деве — нейтрал
        // (управитель Меркурий не друг и не враг Кету).
        (Graha::Ketu, Sign::Scorpio, GrahaDignity::Exalted),
        (Graha::Ketu, Sign::Taurus, GrahaDignity::Debilitated),
        (Graha::Ketu, Sign::Virgo, GrahaDignity::Neutral),
    ];
    for (graha, sign, expected) in cases {
        let chart = chart_from_sign_map(Sign::Aries, &[(graha, sign)]);
        let strength = graha_strength(&chart, graha).expect("strength");
        assert_eq!(strength.dignity(), expected, "{graha:?} in {sign:?}");
    }
}

#[test]
fn house_factor_buckets_and_aspect_factor() {
    let signs = [
        Sign::Aries,
        Sign::Taurus,
        Sign::Gemini,
        Sign::Cancer,
        Sign::Leo,
        Sign::Virgo,
        Sign::Libra,
        Sign::Scorpio,
        Sign::Sagittarius,
        Sign::Capricorn,
        Sign::Aquarius,
        Sign::Pisces,
    ];
    let expected_house_points = [5, 0, 1, 3, 4, -3, 3, -3, 4, 3, 1, -3];
    for (sign, expected_points) in signs.into_iter().zip(expected_house_points) {
        let chart = chart_from_sign_map(Sign::Aries, &[(Graha::Mars, sign)]);
        let strength = graha_strength(&chart, Graha::Mars).expect("mars");
        assert_eq!(
            strength.factor_points(StrengthFactorKind::House),
            Some(expected_points),
            "{sign:?}"
        );
    }

    // Аспекты к знаку Марса (Овен): Юпитер из Стрельца (5-й), Венера из Весов
    // (7-й) — благотворные; Сатурн из Рака (10-й) — вредительный. Итого +1.
    let chart = chart_from_sign_map(
        Sign::Aries,
        &[
            (Graha::Mars, Sign::Aries),
            (Graha::Jupiter, Sign::Sagittarius),
            (Graha::Venus, Sign::Libra),
            (Graha::Saturn, Sign::Cancer),
        ],
    );
    let mars = graha_strength(&chart, Graha::Mars).expect("mars");
    assert_eq!(mars.factor_points(StrengthFactorKind::Aspects), Some(1));
    assert_eq!(
        mars.factors()[2].reason(),
        StrengthReason::Aspected {
            benefic: 2,
            malefic: 1
        }
    );
    let expected_total =
        mars.dignity().points() + mars.factor_points(StrengthFactorKind::House).unwrap() + 1;
    assert_eq!(mars.total(), expected_total);
}

#[test]
fn co_lord_selection_stronger_and_tie_break() {
    let chart_a = chart_a_primary_wins();
    let scorpio = co_lord_strength(&chart_a, Sign::Scorpio).expect("scorpio");
    assert_eq!(scorpio.sign(), Sign::Scorpio);
    assert_eq!(scorpio.primary(), Graha::Mars);
    assert_eq!(scorpio.co_lord(), Graha::Ketu);
    assert_eq!(scorpio.primary_strength().total(), 9);
    assert_eq!(scorpio.co_lord_strength().total(), -7);
    assert_eq!(scorpio.selected(), Graha::Mars);
    assert!(!scorpio.tie_broken());

    let aquarius = co_lord_strength(&chart_a, Sign::Aquarius).expect("aquarius");
    assert_eq!(aquarius.primary(), Graha::Saturn);
    assert_eq!(aquarius.co_lord(), Graha::Rahu);
    assert_eq!(aquarius.primary_strength().total(), 9);
    assert_eq!(aquarius.co_lord_strength().total(), -10);
    assert_eq!(aquarius.selected(), Graha::Saturn);
    assert!(!aquarius.tie_broken());

    let chart_b = chart_b_co_lords_win();
    let scorpio_b = co_lord_strength(&chart_b, Sign::Scorpio).expect("scorpio b");
    assert_eq!(scorpio_b.primary_strength().total(), -9);
    assert_eq!(scorpio_b.co_lord_strength().total(), 9);
    assert_eq!(scorpio_b.selected(), Graha::Ketu);
    assert!(!scorpio_b.tie_broken());

    let aquarius_b = co_lord_strength(&chart_b, Sign::Aquarius).expect("aquarius b");
    assert_eq!(aquarius_b.primary_strength().total(), -2);
    assert_eq!(aquarius_b.co_lord_strength().total(), 6);
    assert_eq!(aquarius_b.selected(), Graha::Rahu);
    assert!(!aquarius_b.tie_broken());

    // Равенство: Марс и Кету в Весах, Лагна Овен (7-й дом), обе — нейтрал.
    let tie_chart = chart_from_sign_map(
        Sign::Aries,
        &[(Graha::Mars, Sign::Libra), (Graha::Ketu, Sign::Libra)],
    );
    let tie = co_lord_strength(&tie_chart, Sign::Scorpio).expect("tie");
    assert_eq!(tie.primary_strength().total(), 3);
    assert_eq!(tie.co_lord_strength().total(), 3);
    assert_eq!(tie.selected(), Graha::Mars);
    assert!(tie.tie_broken());

    // Сила соуправителей определена только для Скорпиона и Водолея.
    let error = co_lord_strength(&chart_a, Sign::Aries).expect_err("not co-lord sign");
    assert_invalid_field(error, "strength.sign");
}

#[test]
fn arudha_stronger_uses_strength_engine_and_is_deterministic() {
    let chart_a = chart_a_primary_wins();
    let stronger = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Stronger);
    let primary = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::PrimaryOnly);
    let ketu_rahu = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::KetuRahu);

    let padas_a = arudha_padas(&chart_a, &stronger).expect("stronger chart a");
    let again_a = arudha_padas(&chart_a, &stronger).expect("deterministic");
    assert_eq!(padas_a, again_a);
    let padas_primary = arudha_padas(&chart_a, &primary).expect("primary");
    assert_eq!(padas_a, padas_primary);
    assert_eq!(
        padas_a.lord_used(HouseNumber::new(8).unwrap()),
        Some(Graha::Mars)
    );
    assert_eq!(
        padas_a.lord_used(HouseNumber::new(11).unwrap()),
        Some(Graha::Saturn)
    );

    let chart_b = chart_b_co_lords_win();
    let padas_b = arudha_padas(&chart_b, &stronger).expect("stronger chart b");
    let padas_b_again = arudha_padas(&chart_b, &stronger).expect("deterministic b");
    assert_eq!(padas_b, padas_b_again);
    let padas_ketu_rahu = arudha_padas(&chart_b, &ketu_rahu).expect("jaimini");
    assert_eq!(padas_b, padas_ketu_rahu);
    // Лагна Лев: Скорпион — 4-й дом, Водолей — 7-й.
    assert_eq!(
        padas_b.lord_used(HouseNumber::new(4).unwrap()),
        Some(Graha::Ketu)
    );
    assert_eq!(
        padas_b.lord_used(HouseNumber::new(7).unwrap()),
        Some(Graha::Rahu)
    );

    // Чистая функция без карты по-прежнему отказывает для Stronger.
    let signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mercury, Sign::Gemini),
        (Graha::Venus, Sign::Cancer),
        (Graha::Mars, Sign::Aries),
        (Graha::Jupiter, Sign::Leo),
        (Graha::Saturn, Sign::Aries),
        (Graha::Rahu, Sign::Gemini),
        (Graha::Ketu, Sign::Pisces),
    ];
    let error = arudha_padas_from_graha_signs(Sign::Aries, &signs, &stronger)
        .expect_err("stronger requires chart");
    assert_invalid_field(error, "arudha.co_lord_policy");

    // Существующие политики не изменились.
    let explicit = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Explicit {
        scorpio: Graha::Ketu,
        aquarius: Graha::Saturn,
    });
    let padas_explicit = arudha_padas(&chart_a, &explicit).expect("explicit");
    assert_eq!(
        padas_explicit.lord_used(HouseNumber::new(8).unwrap()),
        Some(Graha::Ketu)
    );
    assert_eq!(
        padas_explicit.lord_used(HouseNumber::new(11).unwrap()),
        Some(Graha::Saturn)
    );
    let padas_jaimini = arudha_padas(&chart_a, &ketu_rahu).expect("jaimini");
    assert_eq!(
        padas_jaimini.lord_used(HouseNumber::new(8).unwrap()),
        Some(Graha::Ketu)
    );
    assert_eq!(
        padas_jaimini.lord_used(HouseNumber::new(11).unwrap()),
        Some(Graha::Rahu)
    );
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::Value;
    use serde_json::json;

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
    }

    #[test]
    fn strength_and_arudha_serde_roundtrip() {
        let chart = chart_a_primary_wins();
        let mars = graha_strength(&chart, Graha::Mars).expect("mars");
        assert_roundtrip(&mars);
        assert_roundtrip(&mars.factors()[0]);
        assert_roundtrip(&mars.dignity());
        assert_roundtrip(&StrengthFactorKind::Dignity);
        assert_roundtrip(&StrengthReason::Aspected {
            benefic: 2,
            malefic: 1,
        });
        for dignity in [
            GrahaDignity::Exalted,
            GrahaDignity::Moolatrikona,
            GrahaDignity::OwnSign,
            GrahaDignity::Friend,
            GrahaDignity::Neutral,
            GrahaDignity::Enemy,
            GrahaDignity::Debilitated,
        ] {
            assert_roundtrip(&dignity);
        }
        let co_lord = co_lord_strength(&chart, Sign::Scorpio).expect("scorpio");
        assert_roundtrip(&co_lord);
        assert_roundtrip(&co_lord_strength(&chart_a_primary_wins(), Sign::Aquarius).unwrap());
        let padas = arudha_padas(
            &chart,
            &ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Stronger),
        )
        .expect("padas");
        assert_roundtrip(&padas);
        assert_eq!(
            padas.lord_used(HouseNumber::new(8).unwrap()),
            Some(Graha::Mars)
        );
        assert_eq!(
            padas.lord_used(HouseNumber::new(11).unwrap()),
            Some(Graha::Saturn)
        );

        // Негативные serde-кейсы.
        let mut value = serde_json::to_value(&mars).unwrap();
        value["extra"] = json!(1);
        assert!(serde_json::from_value::<genitura_vedic::GrahaStrength>(value).is_err());
        let mut value: Value = serde_json::to_value(&mars).unwrap();
        value.as_object_mut().unwrap().remove("total");
        assert!(serde_json::from_value::<genitura_vedic::GrahaStrength>(value).is_err());
        assert!(serde_json::from_str::<GrahaDignity>(r#""Bogus""#).is_err());
    }
}

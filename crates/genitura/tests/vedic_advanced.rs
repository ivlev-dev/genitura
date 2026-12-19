//! Интеграционные тесты фасада `genitura` для расширений ведического слоя:
//! шодхана/шодхья-пинда Аштакаварги, движок силы грах и
//! `CoLordPolicy::Stronger`. Набор синтетический и не зависит от
//! `GENITURA_TEST_DATA_DIR`/Octant.

use genitura::InputError;
use genitura::prelude::*;

use genitura::vedic::{
    ArudhaMode, ArudhaOptions, AshtakavargaOptions, AshtakavargaPlanet,
    AshtakavargaReductionOptions, CoLordPolicy, Graha, GrahaDignity, ShodhanaChecks,
    ShodhanaOptions, ShodhyaPinda, StrengthFactorKind, StrengthReason, TrikonaZeroRule, VedicChart,
    VedicOptions, arudha_padas, arudha_padas_from_graha_signs, ashtakavarga,
    ashtakavarga_with_shodhana, co_lord_strength, ekadhipati_shodhana_row, graha_strength,
    shodhana, shodhana_from_chart, shodhya_pinda, shodhya_pindas, trikona_shodhana_row,
};

fn assert_type<T>() {}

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

fn all_in_aries_chart() -> VedicChart {
    chart_from_sign_map(
        Sign::Aries,
        &[
            (Graha::Sun, Sign::Aries),
            (Graha::Moon, Sign::Aries),
            (Graha::Mars, Sign::Aries),
            (Graha::Mercury, Sign::Aries),
            (Graha::Jupiter, Sign::Aries),
            (Graha::Venus, Sign::Aries),
            (Graha::Saturn, Sign::Aries),
            (Graha::Rahu, Sign::Taurus),
            (Graha::Ketu, Sign::Scorpio),
        ],
    )
}

fn chart_primary_co_lords_win() -> VedicChart {
    // Лагна Овен: Марс в Козероге (экзальтация, 10-й дом), Кету в Тельце
    // (дебитация, 2-й дом); Сатурн в Весах (экзальтация, 7-й дом), Раху в
    // Скорпионе (дебитация, 8-й дом).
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

fn chart_co_lords_win() -> VedicChart {
    // Лагна Лев: Марс в Раке (дебитация, 12-й дом), Кету в Скорпионе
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
fn vedic_advanced_exports_are_available_through_root_prelude_and_module() {
    // Модуль `genitura::vedic` реэкспортирует всё, корень и prelude — новые
    // ключевые имена.
    assert_type::<genitura::ShodhanaOptions>();
    assert_type::<genitura::prelude::ShodhanaOptions>();
    assert_type::<genitura::vedic::ShodhanaOptions>();
    assert_type::<genitura::AshtakavargaReductionOptions>();
    assert_type::<genitura::prelude::AshtakavargaReductionOptions>();
    assert_type::<genitura::vedic::AshtakavargaReductionOptions>();
    assert_type::<genitura::ShodhanaAshtakavarga>();
    assert_type::<genitura::prelude::ShodhanaAshtakavarga>();
    assert_type::<genitura::vedic::ShodhanaAshtakavarga>();
    assert_type::<genitura::ShodhyaPinda>();
    assert_type::<genitura::prelude::ShodhyaPinda>();
    assert_type::<genitura::vedic::ShodhyaPinda>();
    assert_type::<genitura::ShodhanaChecks>();
    assert_type::<genitura::prelude::ShodhanaChecks>();
    assert_type::<genitura::vedic::ShodhanaChecks>();
    assert_type::<genitura::GrahaStrength>();
    assert_type::<genitura::prelude::GrahaStrength>();
    assert_type::<genitura::vedic::GrahaStrength>();
    assert_type::<genitura::GrahaDignity>();
    assert_type::<genitura::prelude::GrahaDignity>();
    assert_type::<genitura::vedic::GrahaDignity>();
    assert_type::<genitura::CoLordStrength>();
    assert_type::<genitura::prelude::CoLordStrength>();
    assert_type::<genitura::vedic::CoLordStrength>();
    assert_type::<genitura::StrengthFactor>();
    assert_type::<genitura::prelude::StrengthFactor>();
    assert_type::<genitura::vedic::StrengthFactor>();
    assert_type::<genitura::StrengthReason>();
    assert_type::<genitura::prelude::StrengthReason>();
    assert_type::<genitura::vedic::StrengthReason>();
    assert_type::<genitura::StrengthFactorKind>();
    assert_type::<genitura::prelude::StrengthFactorKind>();
    assert_type::<genitura::vedic::StrengthFactorKind>();
    assert_type::<genitura::TrikonaZeroRule>();
    assert_type::<genitura::prelude::TrikonaZeroRule>();
    assert_type::<genitura::vedic::TrikonaZeroRule>();
    assert_eq!(
        genitura::SHODHYA_RASI_MULTIPLIERS,
        [7, 10, 8, 4, 10, 6, 7, 8, 9, 5, 11, 12]
    );
    assert_eq!(
        genitura::vedic::SHODHYA_GRAHA_MULTIPLIERS,
        [5, 5, 8, 5, 10, 7, 5]
    );

    // Синоним-алиас `AshtakavargaReductionOptions` совпадает с
    // `ShodhanaOptions`.
    let alias: AshtakavargaReductionOptions = ShodhanaOptions::new();
    assert_eq!(alias, ShodhanaOptions::default());
    let _: genitura::ShodhanaOptions = alias;

    // Функции доступны через корень, prelude (glob выше) и модуль.
    let _ = (
        genitura::shodhana,
        genitura::shodhana_from_chart,
        genitura::ashtakavarga_with_shodhana,
        genitura::shodhya_pinda,
        genitura::shodhya_pindas,
        genitura::trikona_shodhana_row,
        genitura::ekadhipati_shodhana_row,
        genitura::graha_strength,
        genitura::co_lord_strength,
    );
    let _ = (
        shodhana,
        shodhana_from_chart,
        ashtakavarga_with_shodhana,
        shodhya_pinda,
        shodhya_pindas,
        trikona_shodhana_row,
        ekadhipati_shodhana_row,
        graha_strength,
        co_lord_strength,
    );
    let _ = (
        genitura::vedic::shodhana,
        genitura::vedic::shodhana_from_chart,
        genitura::vedic::ashtakavarga_with_shodhana,
        genitura::vedic::shodhya_pinda,
        genitura::vedic::shodhya_pindas,
        genitura::vedic::trikona_shodhana_row,
        genitura::vedic::ekadhipati_shodhana_row,
        genitura::vedic::graha_strength,
        genitura::vedic::co_lord_strength,
    );
    // Смежные имена, которые должны оставаться доступными.
    let _: ArudhaMode = ArudhaMode::Sign;
    let _: genitura::prelude::CoLordPolicy = CoLordPolicy::PrimaryOnly;
}

#[test]
fn stronger_co_lord_policy_selects_deterministic_lord_on_chart() {
    let options = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Stronger);
    let chart_a = chart_primary_co_lords_win();
    let padas_a = arudha_padas(&chart_a, &options).expect("Stronger on chart A");
    let padas_a_again = arudha_padas(&chart_a, &options).expect("deterministic repeat");
    assert_eq!(padas_a, padas_a_again);
    assert_eq!(
        padas_a.lord_used(HouseNumber::new(8).unwrap()),
        Some(Graha::Mars)
    );
    assert_eq!(
        padas_a.lord_used(HouseNumber::new(11).unwrap()),
        Some(Graha::Saturn)
    );
    // Для знаков без соуправителей используется основной управитель.
    assert_eq!(padas_a.lord_used(HouseNumber::new(1).unwrap()), None);
    assert_eq!(
        padas_a
            .co_lord_used()
            .iter()
            .filter(|lord| lord.is_some())
            .count(),
        2
    );

    // Chart B: Кету (экзальтация, 4-й дом; 9 баллов = 540 вируп) сильнее
    // Марса (Шадбала ~360.6); Сатурн (полная Шадбала ~388.0 несмотря на
    // дебитацию в Овне) сильнее Раху (свой знак, 7-й; 6 баллов = 360 вируп).
    let chart_b = chart_co_lords_win();
    let padas_b = arudha_padas(&chart_b, &options).expect("Stronger on chart B");
    assert_eq!(
        padas_b.lord_used(HouseNumber::new(4).unwrap()),
        Some(Graha::Ketu)
    );
    assert_eq!(
        padas_b.lord_used(HouseNumber::new(7).unwrap()),
        Some(Graha::Saturn)
    );
    // Пады совпадают с явной политикой с выбранными движком управителями.
    let explicit = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Explicit {
        scorpio: Graha::Ketu,
        aquarius: Graha::Saturn,
    });
    assert_eq!(
        arudha_padas(&chart_b, &explicit).expect("explicit"),
        padas_b
    );

    // Чистая функция без домов/аспектов недоступна для Stronger.
    let signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mercury, Sign::Gemini),
        (Graha::Venus, Sign::Cancer),
        (Graha::Mars, Sign::Leo),
        (Graha::Jupiter, Sign::Virgo),
        (Graha::Saturn, Sign::Libra),
        (Graha::Rahu, Sign::Scorpio),
        (Graha::Ketu, Sign::Sagittarius),
    ];
    let error = arudha_padas_from_graha_signs(Sign::Aries, &signs, &options)
        .expect_err("Stronger requires VedicChart");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "arudha.co_lord_policy",
            ..
        })
    ));
}

#[test]
fn graha_and_co_lord_strength_breakdown() {
    // Минимальная карта: Марс в Козероге (экзальтация, 10-й дом), Кету в
    // Тельце (дебитация, 2-й дом), без аспектирующих грах.
    let chart = chart_from_sign_map(
        Sign::Aries,
        &[(Graha::Mars, Sign::Capricorn), (Graha::Ketu, Sign::Taurus)],
    );
    let mars = graha_strength(&chart, Graha::Mars).expect("mars strength");
    assert_eq!(mars.graha(), Graha::Mars);
    assert_eq!(mars.sign(), Sign::Capricorn);
    assert_eq!(mars.house(), HouseNumber::new(10).unwrap());
    assert_eq!(mars.dignity(), GrahaDignity::Exalted);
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
    let ketu = graha_strength(&chart, Graha::Ketu).expect("ketu strength");
    assert_eq!(ketu.dignity(), GrahaDignity::Debilitated);
    assert_eq!(ketu.total(), -6);

    // Co-lord strength для Скорпиона: Марс (основной) и Кету.
    let chart_a = chart_primary_co_lords_win();
    let scorpio = co_lord_strength(&chart_a, Sign::Scorpio).expect("scorpio");
    assert_eq!(scorpio.sign(), Sign::Scorpio);
    assert_eq!(scorpio.primary(), Graha::Mars);
    assert_eq!(scorpio.co_lord(), Graha::Ketu);
    assert_eq!(scorpio.selected(), Graha::Mars);
    assert!(!scorpio.tie_broken());
    assert_eq!(
        scorpio.primary_strength().total(),
        graha_strength(&chart_a, Graha::Mars).unwrap().total()
    );
    assert_eq!(
        scorpio.co_lord_strength().total(),
        graha_strength(&chart_a, Graha::Ketu).unwrap().total()
    );
    assert!(scorpio.primary_strength().total() > scorpio.co_lord_strength().total());

    let aquarius = co_lord_strength(&chart_a, Sign::Aquarius).expect("aquarius");
    assert_eq!(aquarius.primary(), Graha::Saturn);
    assert_eq!(aquarius.co_lord(), Graha::Rahu);
    assert_eq!(aquarius.selected(), Graha::Saturn);

    // Движок определён только для Скорпиона и Водолея.
    let error = co_lord_strength(&chart_a, Sign::Aries).expect_err("unsupported sign");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "strength.sign",
            ..
        })
    ));
}

#[test]
fn shodhana_and_shodhya_pinda_on_synthetic_chart() {
    let chart = all_in_aries_chart();
    let source = ashtakavarga(&chart).expect("source ashtakavarga");
    assert!(source.checks().valid());
    assert_eq!(
        *source.bav(AshtakavargaPlanet::Sun),
        [3, 3, 3, 4, 2, 5, 4, 3, 5, 6, 7, 3]
    );

    let options = ShodhanaOptions::new().with_pinda(true);
    let result = ashtakavarga_with_shodhana(&chart, &AshtakavargaOptions::default(), &options)
        .expect("ashtakavarga with shodhana");
    assert_eq!(result.source(), &source);
    assert!(result.checks().valid());
    assert_eq!(
        result.checks().source_totals(),
        [48, 49, 39, 54, 56, 52, 39, 49]
    );
    assert_eq!(
        result.checks().trikona_totals(),
        [15, 22, 21, 15, 17, 28, 24, 25]
    );

    // Ручной контроль для Солнца:
    // BAV [3,3,3,4,2,5,4,3,5,6,7,3] -> трикона [1,0,0,1,0,2,1,0,3,3,4,0]
    // -> экадхипати [1,0,0,1,0,2,1,0,3,3,3,0].
    let sun_trikona = [1, 0, 0, 1, 0, 2, 1, 0, 3, 3, 4, 0];
    let sun_final = [1, 0, 0, 1, 0, 2, 1, 0, 3, 3, 3, 0];
    assert_eq!(
        *result.soav(AshtakavargaPlanet::Sun),
        trikona_shodhana_row(
            source.bav(AshtakavargaPlanet::Sun),
            TrikonaZeroRule::PreserveIfAnyZero
        )
    );
    assert_eq!(*result.soav(AshtakavargaPlanet::Sun), sun_trikona);
    assert_eq!(
        *result.ekadhipati(AshtakavargaPlanet::Sun),
        ekadhipati_shodhana_row(&sun_trikona, &result.options().occupied_signs())
    );
    assert_eq!(*result.ekadhipati(AshtakavargaPlanet::Sun), sun_final);

    // Раши-пинда Солнца: 1*7 + 1*4 + 2*6 + 1*7 + 3*9 + 3*5 + 3*11 = 105.
    // Все 7 планет в Овне: граха-пинда = row[Ar] * sum(множителей) = 1*45.
    let sun_pinda = result
        .pinda(AshtakavargaPlanet::Sun)
        .expect("stored sun pinda");
    assert_eq!(sun_pinda.rasi_pinda(), 105);
    assert_eq!(sun_pinda.graha_pinda(), 45);
    assert_eq!(sun_pinda.total(), 150);
    assert_eq!(
        shodhya_pinda(&result, AshtakavargaPlanet::Sun).expect("pinda"),
        sun_pinda
    );

    let pindas = result.pindas().expect("7 stored pindas");
    assert_eq!(pindas.len(), 7);
    assert_eq!(shodhya_pindas(&result).expect("all pindas"), *pindas);
    let totals = result.checks().pinda_totals().expect("pinda checks");
    assert_eq!(totals.len(), 7);
    for (index, pinda) in pindas.iter().enumerate() {
        assert!(pinda.total() > 0, "planet {index} total");
        assert_eq!(pinda.total(), pinda.rasi_pinda() + pinda.graha_pinda());
        assert_eq!(totals[index], pinda.total());
    }

    // Шодхана по карте совпадает с прямой шодханой по готовой Аштакаварге.
    let from_chart = shodhana_from_chart(&chart, &source, &options).expect("shodhana from chart");
    assert_eq!(from_chart, result);
    let direct = shodhana(&source, &from_chart.options()).expect("direct shodhana");
    assert_eq!(direct, result);
    assert!(direct.checks().valid());
    assert_type::<ShodhanaChecks>();
    assert_type::<ShodhyaPinda>();

    // Пинда не определяется для Лагны.
    let error = shodhya_pinda(&result, AshtakavargaPlanet::Lagna)
        .expect_err("Lagna shodhya pinda must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "ashtakavarga_shodhana.pinda",
            ..
        })
    ));

    // Правило нулей триконы и минимальная контрольная строка.
    let row_with_zero = [5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0];
    let preserved = trikona_shodhana_row(&row_with_zero, TrikonaZeroRule::PreserveIfAnyZero);
    assert_eq!((preserved[0], preserved[4], preserved[8]), (5, 2, 0));
    let zeroed = trikona_shodhana_row(&row_with_zero, TrikonaZeroRule::ZeroThirdIfTwoZeros);
    assert_eq!((zeroed[0], zeroed[4], zeroed[8]), (5, 2, 0));
    let row_all_positive = [5, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0];
    let reduced = trikona_shodhana_row(&row_all_positive, TrikonaZeroRule::PreserveIfAnyZero);
    assert_eq!((reduced[0], reduced[4], reduced[8]), (3, 0, 1));
    let two_zeros = [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(
        trikona_shodhana_row(&two_zeros, TrikonaZeroRule::ZeroThirdIfTwoZeros)[0],
        0
    );
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use genitura::vedic::{CoLordStrength, ShodhanaAshtakavarga, StrengthFactor};
    use serde::Serialize;
    use serde::de::DeserializeOwned;

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
    }

    #[test]
    fn strength_and_shodhana_types_roundtrip() {
        let chart = chart_primary_co_lords_win();
        let mars = graha_strength(&chart, Graha::Mars).expect("mars");
        assert_roundtrip(&mars);
        let factor: StrengthFactor = mars.factors()[0];
        assert_roundtrip(&factor);
        assert_roundtrip(&GrahaDignity::Exalted);
        assert_roundtrip(&GrahaDignity::Moolatrikona);
        assert_roundtrip(&StrengthFactorKind::Dignity);
        assert_roundtrip(&StrengthReason::Aspected {
            benefic: 2,
            malefic: 1,
        });
        let co_lord: CoLordStrength = co_lord_strength(&chart, Sign::Scorpio).expect("scorpio");
        assert_roundtrip(&co_lord);

        let chart = all_in_aries_chart();
        let options = ShodhanaOptions::new().with_pinda(true);
        assert_roundtrip(&options);
        assert_roundtrip(&TrikonaZeroRule::PreserveIfAnyZero);
        let result: ShodhanaAshtakavarga =
            ashtakavarga_with_shodhana(&chart, &AshtakavargaOptions::default(), &options)
                .expect("shodhana");
        assert_roundtrip(&result);
        let pinda: ShodhyaPinda = result.pinda(AshtakavargaPlanet::Sun).expect("sun pinda");
        assert_roundtrip(&pinda);
    }
}

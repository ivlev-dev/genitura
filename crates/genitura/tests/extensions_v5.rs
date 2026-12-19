//! Интеграционные тесты фасада расширений v0.5: интеграция Шадбалы в
//! выбор соуправителей (`CoLordPolicy::Stronger`), экспорт
//! `co_lord_strength_with_options`/`NODE_VIRUPAS_PER_POINT` и новые варианты
//! даш (`CharaAntardashaScheme::Bphs51`, `SankataLords::RahuFirstHalfKetuSecond`).
//!
//! Набор синтетический и не зависит от `GENITURA_TEST_DATA_DIR`/Octant.

#![forbid(unsafe_code)]

use genitura::prelude::*;
use genitura::vedic::{
    CharaAntardashaScheme, CharaDashaOptions, DashaOptions, Graha, NODE_VIRUPAS_PER_POINT,
    SankataLords, SaptavargajaScheme, ShadbalaOptions, VedicChart, VedicOptions, YoginiOptions,
    arudha_padas, chara_dasha, co_lord_strength_with_options, shadbala, yogini_dasha,
};

type CoLordStrengthFn =
    fn(&VedicChart, Sign, &ShadbalaOptions) -> Result<CoLordStrength, genitura::Error>;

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

/// Синтетическая карта: Лагна Овен; Марс экзальтирован в Козероге (10-й дом),
/// Сатурн экзальтирован в Весах (7-й дом); Кету дебилитирован в Тельце,
/// Раху дебилитирован в Скорпионе; остальные грахи присутствуют.
fn synthetic_chart() -> VedicChart {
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

#[test]
fn stronger_exports_are_available_from_root_prelude_and_vedic() {
    let root: CoLordStrengthFn = genitura::co_lord_strength_with_options;
    let prelude: CoLordStrengthFn = co_lord_strength_with_options;
    let module: CoLordStrengthFn = genitura::vedic::co_lord_strength_with_options;
    assert!(std::ptr::fn_addr_eq(root, prelude));
    assert!(std::ptr::fn_addr_eq(root, module));

    assert_eq!(NODE_VIRUPAS_PER_POINT, 60.0);
    assert_eq!(genitura::NODE_VIRUPAS_PER_POINT, 60.0);
    assert_eq!(genitura::vedic::NODE_VIRUPAS_PER_POINT, 60.0);

    // Существующие имена остаются доступными через корень и модуль.
    let root_policy: genitura::CoLordPolicy = genitura::CoLordPolicy::Stronger;
    let module_policy: CoLordPolicy = genitura::vedic::CoLordPolicy::Stronger;
    assert_eq!(root_policy, module_policy);
    let _: genitura::ArudhaOptions = ArudhaOptions::new();
    let _: genitura::DashaOptions = DashaOptions::new();
    let _: genitura::CharaAntardashaScheme =
        genitura::vedic::CharaAntardashaScheme::KnRaoNextSignLastOwn;
    let _: genitura::SankataLords = genitura::vedic::SankataLords::Rahu;
}

#[test]
fn stronger_uses_shadbala_and_node_virupas_scale_on_synthetic_chart() {
    let chart = synthetic_chart();
    let default_options = ShadbalaOptions::default();
    let scorpio =
        co_lord_strength_with_options(&chart, Sign::Scorpio, &default_options).expect("scorpio");
    assert_eq!(scorpio.primary(), Graha::Mars);
    assert_eq!(scorpio.co_lord(), Graha::Ketu);
    assert_eq!(scorpio.selected(), Graha::Mars);
    assert!(!scorpio.tie_broken());

    let full = shadbala(&chart, &default_options).expect("shadbala");
    let mars_total = full
        .planet(Graha::Mars)
        .expect("mars shadbala")
        .total_virupas();
    assert!((scorpio.primary_virupas() - mars_total).abs() < 1e-9);
    assert_eq!(
        scorpio.primary_shadbala().map(|planet| planet.graha()),
        Some(Graha::Mars)
    );
    let ketu_points = f64::from(scorpio.co_lord_strength().total());
    assert!((scorpio.co_lord_virupas() - ketu_points * NODE_VIRUPAS_PER_POINT).abs() < 1e-9);

    // `ArudhaOptions::with_shadbala_options` пробрасывает опции Шадбалы в
    // `CoLordPolicy::Stronger`; результат совпадает с явным выбором.
    let alt_shadbala = ShadbalaOptions::new().with_saptavargaja_scheme(SaptavargajaScheme::Sripati);
    let alt =
        co_lord_strength_with_options(&chart, Sign::Scorpio, &alt_shadbala).expect("scorpio alt");
    let arudha_options = ArudhaOptions::new()
        .with_co_lord_policy(CoLordPolicy::Stronger)
        .with_shadbala_options(alt_shadbala);
    assert_eq!(arudha_options.effective_shadbala_options(), alt_shadbala);
    let padas = arudha_padas(&chart, &arudha_options).expect("arudha padas");
    assert_eq!(
        padas.lord_used(HouseNumber::new(8).expect("8th house")),
        Some(alt.selected())
    );

    // Для Водолея сравниваются Шадбала Сатурна и вирупа-оценка Раху.
    let aquarius =
        co_lord_strength_with_options(&chart, Sign::Aquarius, &default_options).expect("aquarius");
    assert_eq!(aquarius.primary(), Graha::Saturn);
    assert_eq!(aquarius.co_lord(), Graha::Rahu);
    let saturn_total = full
        .planet(Graha::Saturn)
        .expect("saturn shadbala")
        .total_virupas();
    assert!((aquarius.primary_virupas() - saturn_total).abs() < 1e-9);
    assert!(
        (aquarius.co_lord_virupas()
            - f64::from(aquarius.co_lord_strength().total()) * NODE_VIRUPAS_PER_POINT)
            .abs()
            < 1e-9
    );
}

#[test]
fn bphs51_and_split_sankata_options_create_trees() {
    // Миргашира начинается с 30° + 23°20′: Санката — первый период.
    let mrigashira = {
        let placements = [(
            ChartPoint::Body(Body::Moon),
            longitude(30.0 + 23.0 + 20.0 / 60.0),
        )];
        VedicChart::from_placements(
            moment("2000-01-01T12:00:00"),
            longitude(0.0),
            &placements,
            VedicOptions::default(),
        )
        .expect("moon chart")
    };
    let split = yogini_dasha(
        &mrigashira,
        &YoginiOptions::new()
            .with_sankata_lords(SankataLords::RahuFirstHalfKetuSecond)
            .with_levels(1),
    )
    .expect("split sankata");
    assert!(split.checks().valid());
    assert_eq!(split.roots().len(), 9);
    assert_eq!(split.roots()[0].lord().graha(), Some(Graha::Rahu));
    assert_eq!(split.roots()[1].lord().graha(), Some(Graha::Ketu));

    let chara_chart = chart_from_sign_map(
        Sign::Aries,
        &[
            (Graha::Sun, Sign::Aries),
            (Graha::Moon, Sign::Taurus),
            (Graha::Mars, Sign::Gemini),
            (Graha::Mercury, Sign::Cancer),
            (Graha::Jupiter, Sign::Leo),
            (Graha::Venus, Sign::Virgo),
            (Graha::Saturn, Sign::Libra),
            (Graha::Rahu, Sign::Scorpio),
            (Graha::Ketu, Sign::Sagittarius),
        ],
    );
    let bphs_options = CharaDashaOptions::new()
        .with_antardasha_scheme(CharaAntardashaScheme::Bphs51)
        .with_levels(2);
    let tree = chara_dasha(&chara_chart, &bphs_options).expect("bphs51 chara dasha");
    assert!(tree.checks().valid());
    assert_eq!(tree.roots().len(), 12);
    assert_eq!(tree.roots()[0].children().len(), 12);
}

#[cfg(feature = "serde")]
#[test]
fn bphs51_and_split_sankata_serde_roundtrip() {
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

    assert_roundtrip(&CharaAntardashaScheme::Bphs51);
    assert_roundtrip(&SankataLords::RahuFirstHalfKetuSecond);
    let bphs = CharaDashaOptions::bphs_classical();
    assert_eq!(bphs.antardasha_scheme(), CharaAntardashaScheme::Bphs51);
    assert_roundtrip(&bphs);
    let split = YoginiOptions::new().with_sankata_lords(SankataLords::RahuFirstHalfKetuSecond);
    assert_roundtrip(&split);
    let combined = DashaOptions::new().with_chara(bphs).with_yogini(split);
    assert_roundtrip(&combined);
    assert_eq!(combined.chara(), bphs);
    assert_eq!(combined.yogini(), split);
}

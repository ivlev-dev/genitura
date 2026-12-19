//! Интеграционные тесты расширений даш: раздельная Санката в Йогини-даше
//! (`vedic.md` §8.3) и классические антардаши BPHS 51 в Чара-даше (§8.4.4).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Node, Sign};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    CharaAntardashaScheme, CharaDashaOptions, DashaSystem, Graha, SankataLords, VedicChart,
    VedicOptions, Yogini, YoginiOptions, chara_dasha_from_signs, yogini_dasha,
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

fn chart_with_moon(moon_deg: f64) -> VedicChart {
    let placements = [(point_for(Graha::Moon), longitude(moon_deg))];
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(0.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic vedic chart")
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

fn assert_utc_close(a: genitura_core::JulianDate<genitura_core::Utc>, b: f64) {
    assert!((a.to_jd() - b).abs() < 1e-6, "{} != {b}", a.to_jd());
}

const ALL_GRAHAS: [Graha; 9] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mercury,
    Graha::Venus,
    Graha::Mars,
    Graha::Jupiter,
    Graha::Saturn,
    Graha::Rahu,
    Graha::Ketu,
];

fn graha_signs_in(sign: Sign) -> [(Graha, Sign); 9] {
    ALL_GRAHAS.map(|graha| (graha, sign))
}

#[test]
fn yogini_sankata_split_into_rahu_and_ketu_halves() {
    // Миргашира: (5 + 3) mod 8 = 0 -> Санката (8-я, 8 лет) с первого периода.
    let mrigashira_start = 30.0 + 23.0 + 20.0 / 60.0;
    let chart = chart_with_moon(mrigashira_start);
    let birth = chart.moment().utc();
    let split = YoginiOptions::new().with_sankata_lords(SankataLords::RahuFirstHalfKetuSecond);

    let tree = yogini_dasha(&chart, &split).expect("split sankata");
    assert_eq!(tree.system(), DashaSystem::Yogini);
    assert!(tree.checks().valid(), "{:?}", tree.checks());
    let roots = tree.roots();
    assert_eq!(
        roots.len(),
        9,
        "Sankata yields two roots, other 7 unchanged"
    );
    assert_eq!(
        roots[0].lord(),
        genitura_vedic::DashaLord::Graha(Graha::Rahu)
    );
    assert_eq!(
        roots[1].lord(),
        genitura_vedic::DashaLord::Graha(Graha::Ketu)
    );
    assert_eq!(roots[0].level(), 1);
    assert_eq!(roots[1].level(), 1);
    assert_utc_close(roots[0].start(), birth.to_jd());
    assert_close(roots[0].duration_days(), 4.0 * 365.25);
    assert_close(roots[1].duration_days(), 4.0 * 365.25);
    assert_utc_close(roots[1].start(), birth.to_jd() + 4.0 * 365.25);
    assert_utc_close(roots[1].end(), birth.to_jd() + 8.0 * 365.25);
    assert_close(roots[0].fraction(), 4.0 / 36.0);
    assert_close(roots[1].fraction(), 4.0 / 36.0);

    let expected_after = [
        Yogini::Mangala,
        Yogini::Pingala,
        Yogini::Dhanya,
        Yogini::Bhramari,
        Yogini::Bhadrika,
        Yogini::Ulka,
        Yogini::Siddha,
    ];
    for (offset, expected) in expected_after.into_iter().enumerate() {
        let root = &roots[offset + 2];
        assert_eq!(root.lord().yogini(), Some(expected));
        assert_eq!(root.level(), 1);
        assert_close(root.duration_days(), f64::from(expected.years()) * 365.25);
    }
    assert_utc_close(roots[2].start(), birth.to_jd() + 8.0 * 365.25);
    assert_utc_close(roots[8].end(), birth.to_jd() + 36.0 * 365.25);
    assert_close(tree.checks().root_total_days(), 36.0 * 365.25);

    // У каждой половины свои антардаши: тот же цикл йогинь от слота Санкаты,
    // длительности пропорциональны весам йогинь в пределах 4-летней половины.
    let expected_children = [
        Yogini::Sankata,
        Yogini::Mangala,
        Yogini::Pingala,
        Yogini::Dhanya,
        Yogini::Bhramari,
        Yogini::Bhadrika,
        Yogini::Ulka,
        Yogini::Siddha,
    ];
    for half in &roots[..2] {
        let children = half.children();
        assert_eq!(children.len(), 8);
        for (index, child) in children.iter().enumerate() {
            assert_eq!(child.level(), 2);
            assert_eq!(child.lord().yogini(), Some(expected_children[index]));
            assert_close(
                child.duration_days(),
                half.duration_days() * f64::from(expected_children[index].years()) / 36.0,
            );
        }
        assert_utc_close(children[0].start(), half.start().to_jd());
        assert_utc_close(children[7].end(), half.end().to_jd());
        assert_eq!(children[0].children().len(), 8);
        assert_eq!(children[0].children()[0].level(), 3);
    }
    assert_eq!(tree.periods().len(), 9 * (1 + 8 + 64));

    // Остальные йогини совпадают с обычной (Rahu) дашей по порядку, границам
    // и длительностям.
    let regular = yogini_dasha(&chart, &YoginiOptions::new()).expect("regular sankata");
    assert_eq!(regular.roots().len(), 8);
    assert_eq!(regular.roots()[0].lord().yogini(), Some(Yogini::Sankata));
    assert_close(regular.roots()[0].duration_days(), 8.0 * 365.25);
    for index in 1..8_usize {
        let base = &regular.roots()[index];
        let variant = &roots[index + 1];
        assert_eq!(variant.lord(), base.lord());
        assert_utc_close(variant.start(), base.start().to_jd());
        assert_utc_close(variant.end(), base.end().to_jd());
        assert_close(variant.duration_days(), base.duration_days());
        assert_eq!(variant.children().len(), base.children().len());
        for (left, right) in variant.children().iter().zip(base.children()) {
            assert_eq!(left.lord(), right.lord());
            assert_close(left.duration_days(), right.duration_days());
        }
    }

    // Два цикла: 18 корней, проверки инвариантов проходят.
    let two_cycles = yogini_dasha(&chart, &split.with_cycles(2)).expect("two cycles");
    assert_eq!(two_cycles.roots().len(), 18);
    assert_eq!(
        two_cycles.roots()[9].lord(),
        genitura_vedic::DashaLord::Graha(Graha::Rahu)
    );
    assert!(two_cycles.checks().valid());

    // ClipAtBirth: рождение в середине Санкаты — остаётся только половина
    // Кету (если рождение ровно в середине 8-летнего периода).
    let mrigashira_mid = mrigashira_start + 6.0 + 40.0 / 60.0;
    let mid_chart = chart_with_moon(mrigashira_mid);
    let clipped = yogini_dasha(
        &mid_chart,
        &split
            .with_levels(1)
            .with_first_period_mode(genitura_vedic::FirstPeriodMode::ClipAtBirth),
    )
    .expect("clipped split");
    assert!(clipped.checks().valid(), "{:?}", clipped.checks());
    assert_eq!(
        clipped.roots()[0].lord(),
        genitura_vedic::DashaLord::Graha(Graha::Ketu)
    );
}

#[cfg(feature = "serde")]
#[test]
fn yogini_split_serde_roundtrip_and_validation() {
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::Value;

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
    }

    let options = YoginiOptions::new()
        .with_sankata_lords(SankataLords::RahuFirstHalfKetuSecond)
        .with_levels(2);
    assert_roundtrip(&options);
    assert_roundtrip(&SankataLords::RahuFirstHalfKetuSecond);

    let chart = chart_with_moon(30.0 + 23.0 + 20.0 / 60.0);
    let tree = yogini_dasha(&chart, &options).expect("split tree");
    assert_roundtrip(&tree);

    // Негативный кейс: 9 корней обязательны для split-варианта.
    let mut value: Value = serde_json::to_value(&tree).unwrap();
    value["roots"].as_array_mut().unwrap().pop();
    assert!(serde_json::from_value::<genitura_vedic::DashaTree>(value).is_err());
}

fn bphs51_children(lagna: Sign, graha_signs: &[(Graha, Sign)]) -> Vec<Sign> {
    let birth = moment("2000-01-01T12:00:00").utc();
    let options = CharaDashaOptions::new()
        .with_levels(2)
        .with_antardasha_scheme(CharaAntardashaScheme::Bphs51);
    let tree = chara_dasha_from_signs(lagna, graha_signs, birth, &options).expect("chara");
    assert!(tree.checks().valid(), "{:?}", tree.checks());
    let root = &tree.roots()[0];
    assert_eq!(root.sign(), Some(lagna));
    assert_eq!(root.children().len(), 12);
    for (index, child) in root.children().iter().enumerate() {
        assert_close(child.duration_days(), root.duration_days() / 12.0);
        assert_utc_close(
            child.start(),
            if index == 0 {
                root.start().to_jd()
            } else {
                root.children()[index - 1].end().to_jd()
            },
        );
        assert_close(child.fraction(), 1.0 / 12.0);
    }
    assert_utc_close(root.children()[11].end(), root.end().to_jd());
    let mut signs: Vec<Sign> = root.children().iter().filter_map(|p| p.sign()).collect();
    assert_eq!(signs.len(), 12);
    signs.sort_by_key(|sign| u8::from(*sign));
    signs.dedup();
    assert_eq!(signs.len(), 12, "antardashas must visit all 12 signs");
    root.children().iter().filter_map(|p| p.sign()).collect()
}

#[test]
fn chara_bphs51_full_orders_for_movable_fixed_and_dual_signs() {
    // Грахи в Близнецах: ни Лагна, ни 7-я от неё не заняты в тестируемых
    // случаях (кроме явного теста 7-й), поэтому старт — сама MD-раша.
    let neutral = graha_signs_in(Sign::Gemini);

    let cases: [(Sign, [Sign; 12]); 6] = [
        // Подвижный нечётный: вперёд подряд.
        (
            Sign::Aries,
            [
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
            ],
        ),
        // Подвижный чётный: назад подряд.
        (
            Sign::Cancer,
            [
                Sign::Cancer,
                Sign::Gemini,
                Sign::Taurus,
                Sign::Aries,
                Sign::Pisces,
                Sign::Aquarius,
                Sign::Capricorn,
                Sign::Sagittarius,
                Sign::Scorpio,
                Sign::Libra,
                Sign::Virgo,
                Sign::Leo,
            ],
        ),
        // Фиксированный нечётный (Водолей, пример СПХШ 51.7-9): каждый 6-й
        // включительно (шаг +5).
        (
            Sign::Aquarius,
            [
                Sign::Aquarius,
                Sign::Cancer,
                Sign::Sagittarius,
                Sign::Taurus,
                Sign::Libra,
                Sign::Pisces,
                Sign::Leo,
                Sign::Capricorn,
                Sign::Gemini,
                Sign::Scorpio,
                Sign::Aries,
                Sign::Virgo,
            ],
        ),
        // Фиксированный чётный: шаг −5.
        (
            Sign::Taurus,
            [
                Sign::Taurus,
                Sign::Sagittarius,
                Sign::Cancer,
                Sign::Aquarius,
                Sign::Virgo,
                Sign::Aries,
                Sign::Scorpio,
                Sign::Gemini,
                Sign::Capricorn,
                Sign::Leo,
                Sign::Pisces,
                Sign::Libra,
            ],
        ),
        // Двойственный нечётный: сам знак, кендры, кендры 5-го, кендры 9-го
        // (вперёд).
        (
            Sign::Gemini,
            [
                Sign::Gemini,
                Sign::Virgo,
                Sign::Sagittarius,
                Sign::Pisces,
                Sign::Libra,
                Sign::Capricorn,
                Sign::Aries,
                Sign::Cancer,
                Sign::Aquarius,
                Sign::Taurus,
                Sign::Leo,
                Sign::Scorpio,
            ],
        ),
        // Двойственный чётный (Рыбы, пример СПХШ): назад.
        (
            Sign::Pisces,
            [
                Sign::Pisces,
                Sign::Sagittarius,
                Sign::Virgo,
                Sign::Gemini,
                Sign::Scorpio,
                Sign::Leo,
                Sign::Taurus,
                Sign::Aquarius,
                Sign::Cancer,
                Sign::Aries,
                Sign::Capricorn,
                Sign::Libra,
            ],
        ),
    ];
    for (lagna, expected) in cases {
        let signs = bphs51_children(lagna, &neutral);
        assert_eq!(signs, expected, "lagna {lagna:?}");
    }

    // Старт от 7-й раши, если она более занята (занятость важнее пустого).
    let mut seventh_heavy = vec![];
    seventh_heavy.extend(graha_signs_in(Sign::Libra));
    let signs = bphs51_children(Sign::Aries, &seventh_heavy);
    assert_eq!(
        signs,
        vec![
            Sign::Libra,
            Sign::Scorpio,
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
            Sign::Aries,
            Sign::Taurus,
            Sign::Gemini,
            Sign::Cancer,
            Sign::Leo,
            Sign::Virgo,
        ]
    );
    // Но MD-раша остаётся Aries.
    let birth = moment("2000-01-01T12:00:00").utc();
    let options = CharaDashaOptions::new()
        .with_levels(2)
        .with_antardasha_scheme(CharaAntardashaScheme::Bphs51);
    let tree = chara_dasha_from_signs(Sign::Aries, &seventh_heavy, birth, &options).unwrap();
    assert_eq!(tree.roots()[0].sign(), Some(Sign::Aries));
    assert!(tree.checks().valid());
}

#[test]
fn chara_bphs51_differs_from_kn_rao_and_options_roundtrip() {
    let birth = moment("2000-01-01T12:00:00").utc();
    let placements = graha_signs_in(Sign::Gemini);
    let bphs = CharaDashaOptions::new()
        .with_levels(2)
        .with_antardasha_scheme(CharaAntardashaScheme::Bphs51);
    let kn_rao = CharaDashaOptions::new().with_levels(2);
    assert_eq!(
        kn_rao.antardasha_scheme(),
        CharaAntardashaScheme::KnRaoNextSignLastOwn
    );
    let bphs_tree = chara_dasha_from_signs(Sign::Pisces, &placements, birth, &bphs).unwrap();
    let kn_tree = chara_dasha_from_signs(Sign::Pisces, &placements, birth, &kn_rao).unwrap();
    assert_eq!(
        bphs_tree.roots()[0].children()[0].sign(),
        Some(Sign::Pisces)
    );
    assert_ne!(
        bphs_tree.roots()[0].children()[0].sign(),
        kn_tree.roots()[0].children()[0].sign()
    );
    // Длительности всегда равные 1/12 MD в обеих схемах.
    for tree in [&bphs_tree, &kn_tree] {
        let root = &tree.roots()[0];
        for child in root.children() {
            assert_close(child.duration_days(), root.duration_days() / 12.0);
        }
    }
    assert_eq!(
        CharaDashaOptions::bphs_classical().antardasha_scheme(),
        CharaAntardashaScheme::Bphs51
    );
}

#[cfg(feature = "serde")]
#[test]
fn chara_bphs51_tree_serde_roundtrip() {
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

    let options = CharaDashaOptions::new()
        .with_levels(3)
        .with_antardasha_scheme(CharaAntardashaScheme::Bphs51);
    assert_roundtrip(&options);
    let birth = moment("2000-01-01T12:00:00").utc();
    let tree = chara_dasha_from_signs(Sign::Pisces, &graha_signs_in(Sign::Gemini), birth, &options)
        .unwrap();
    assert_roundtrip(&tree);
}

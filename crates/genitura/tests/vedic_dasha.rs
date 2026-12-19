//! Интеграционные тесты даш v0.3: Вимшоттари, Йогини и Чара-даша
//! (`docs/conventions/vedic.md` §8). Синтетические карты без внешних данных.

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::{
    CharaAntardashaScheme, CharaCoLordRule, CharaDashaOptions, CharaDurationRule, CharaScheme,
    CoLordReason, DashaOptions, DashaSystem, DignityAdjustment, FirstPeriodMode, Nakshatra,
    SankataLords, SecondCycleRule, VimshottariSeed, YearLength, Yogini, YoginiStartRule,
    chara_dasha_from_signs, vimshottari_dasha, yogini_dasha,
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

fn chart_from_degrees(lagna_deg: f64, placements: &[(Graha, f64)]) -> VedicChart {
    let pairs: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, deg)| (point_for(graha), longitude(deg)))
        .collect();
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(lagna_deg),
        &pairs,
        VedicOptions::default(),
    )
    .expect("synthetic vedic chart")
}

fn chart_with_moon(moon_deg: f64) -> VedicChart {
    chart_from_degrees(0.0, &[(Graha::Moon, moon_deg)])
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

fn assert_utc_close(a: JulianDate<Utc>, b: f64) {
    assert!((a.to_jd() - b).abs() < 1e-6, "{} != {b}", a.to_jd());
}

#[test]
fn vimshottari_control_points_and_tree_invariants() {
    // Луна в 0° Овна (Ашвини, Ketu): полные 7 лет с рождения.
    let chart = chart_with_moon(0.0);
    let birth = chart.moment().utc();
    let options = VimshottariOptions::new();
    assert_eq!(options.seed(), VimshottariSeed::MoonJanma);
    assert_eq!(options.levels(), 3);
    assert_eq!(options.first_period_mode(), FirstPeriodMode::FullPeriod);

    let tree = vimshottari_dasha(&chart, &options).expect("vimshottari");
    assert_eq!(tree.system(), DashaSystem::Vimshottari);
    assert_eq!(tree.levels(), 3);
    assert!(!tree.clip_to_birth());
    assert_eq!(tree.year_length(), YearLength::default());
    assert_close(tree.year_days(), 365.25);
    assert!(tree.checks().valid(), "{:?}", tree.checks());

    let roots = tree.roots();
    assert_eq!(roots.len(), 9);
    let expected_lords = [
        Graha::Ketu,
        Graha::Venus,
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Rahu,
        Graha::Jupiter,
        Graha::Saturn,
        Graha::Mercury,
    ];
    let expected_years = [7.0, 20.0, 6.0, 10.0, 7.0, 18.0, 16.0, 19.0, 17.0];
    for (index, root) in roots.iter().enumerate() {
        assert_eq!(root.lord().graha(), Some(expected_lords[index]));
        assert_eq!(root.level(), 1);
        assert_close(root.fraction(), expected_years[index] / 120.0);
        assert_close(root.duration_days(), expected_years[index] * 365.25);
    }
    assert_utc_close(roots[0].start(), birth.to_jd());
    assert_utc_close(roots[0].end(), birth.to_jd() + 7.0 * 365.25);
    assert_utc_close(roots[8].end(), birth.to_jd() + 120.0 * 365.25);
    assert_close(tree.checks().root_total_days(), 120.0 * 365.25);

    // Дети: 9 антардаш, доли пропорциональны, сумма = длительности родителя.
    let ketu_md = &roots[0];
    assert_eq!(ketu_md.children().len(), 9);
    assert_eq!(ketu_md.children()[0].lord().graha(), Some(Graha::Ketu));
    assert_eq!(ketu_md.children()[8].lord().graha(), Some(Graha::Mercury));
    assert_close(
        ketu_md.children()[0].duration_days(),
        ketu_md.duration_days() * 7.0 / 120.0,
    );
    assert_utc_close(ketu_md.children()[8].end(), ketu_md.end().to_jd());
    assert_eq!(ketu_md.children()[0].children().len(), 9);
    assert_eq!(ketu_md.children()[0].children()[0].level(), 3);
    assert_eq!(tree.periods().len(), 9 * (1 + 9 + 81));
    assert_eq!(tree.iter().count(), 819);
    assert_eq!(tree.checks().period_count(), 819);
    for period in tree.iter() {
        assert!(period.start() < period.end());
        if !period.children().is_empty() {
            let first = &period.children()[0];
            let last = &period.children()[period.children().len() - 1];
            assert_utc_close(first.start(), period.start().to_jd());
            assert_utc_close(last.end(), period.end().to_jd());
            for pair in period.children().windows(2) {
                assert_utc_close(pair[0].end(), pair[1].start().to_jd());
            }
        }
    }
}

#[test]
fn vimshottari_mid_nakshatra_boundary_and_active_chain() {
    // Середина Ашвини (6°40′): половина Кету прошла до рождения.
    let chart = chart_with_moon(6.0 + 40.0 / 60.0);
    let birth = chart.moment().utc();
    let tree = vimshottari_dasha(&chart, &VimshottariOptions::new()).expect("dasha");
    let first = &tree.roots()[0];
    let half = 3.5 * 365.25;
    assert_utc_close(first.start(), birth.to_jd() - half);
    assert_utc_close(first.end(), birth.to_jd() + half);
    let before = tree.active_periods_at(JulianDate::from_jd(birth.to_jd() - half - 0.1).unwrap());
    assert!(before.is_empty());
    let at_birth = tree.active_periods_at(birth);
    assert_eq!(at_birth.len(), 3);
    assert_eq!(at_birth[0].lord().graha(), Some(Graha::Ketu));
    assert_eq!(at_birth[0].level(), 1);
    assert_eq!(at_birth[2].level(), 3);
    let after_tree =
        tree.active_periods_at(JulianDate::from_jd(birth.to_jd() + 121.0 * 365.25).unwrap());
    assert!(after_tree.is_empty());
    // На точной границе конца Кету активна уже Венера.
    let at_boundary = tree.active_periods_at(first.end());
    assert_eq!(at_boundary[0].lord().graha(), Some(Graha::Venus));
    // Точка ровно на старте всего дерева включается.
    let at_start = tree.active_periods_at(first.start());
    assert_eq!(at_start[0].lord().graha(), Some(Graha::Ketu));

    // Граница накшатры 13°20′ Овна -> Бхарани, Венера на полные 20 лет.
    let boundary = chart_with_moon(13.0 + 20.0 / 60.0);
    let tree = vimshottari_dasha(&boundary, &VimshottariOptions::new()).expect("dasha");
    let first = &tree.roots()[0];
    assert_eq!(first.lord().graha(), Some(Graha::Venus));
    assert_utc_close(first.start(), boundary.moment().utc().to_jd());
    assert_close(first.duration_days(), 20.0 * 365.25);

    // Бхарани в начале: остаток ровно 1.0.
    let start_pos = Nakshatra::Bharani;
    assert_eq!(start_pos.number(), 2);
}

#[test]
fn vimshottari_seeds_and_lagna() {
    let chart = chart_with_moon(0.0);
    let cases = [
        (VimshottariSeed::Moon4Kshema, 3_u8, Graha::Moon, 10.0),
        (VimshottariSeed::Moon5Utpanna, 4, Graha::Mars, 7.0),
        (VimshottariSeed::Moon8Adhana, 7, Graha::Saturn, 19.0),
    ];
    for (seed, offset, lord, years) in cases {
        let options = VimshottariOptions::new().with_seed(seed).with_levels(1);
        let tree = vimshottari_dasha(&chart, &options).expect("seed dasha");
        let root = &tree.roots()[0];
        assert_eq!(
            root.lord().graha(),
            Some(lord),
            "seed {seed:?} offset {offset}"
        );
        assert_utc_close(root.start(), chart.moment().utc().to_jd());
        assert_close(root.duration_days(), years * 365.25);
    }

    // Lagna seed: Лагна в 6°40′ Ашвини -> половина Кету пройдена.
    let lagna_chart = chart_from_degrees(6.0 + 40.0 / 60.0, &[]);
    let options = VimshottariOptions::new()
        .with_seed(VimshottariSeed::Lagna)
        .with_levels(1);
    let tree = vimshottari_dasha(&lagna_chart, &options).expect("lagna seed");
    let root = &tree.roots()[0];
    assert_eq!(root.lord().graha(), Some(Graha::Ketu));
    assert_utc_close(
        root.start(),
        lagna_chart.moment().utc().to_jd() - 3.5 * 365.25,
    );
    // Без Луны MoonJanma даёт ошибку, Lagna — работает.
    let error =
        vimshottari_dasha(&lagna_chart, &VimshottariOptions::new()).expect_err("moon required");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => assert_eq!(field, "dasha.moon"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn vimshottari_clip_year_length_and_errors() {
    let chart = chart_with_moon(6.0 + 40.0 / 60.0);
    let birth = chart.moment().utc();
    let full = vimshottari_dasha(&chart, &VimshottariOptions::new()).expect("full");
    let clipped = vimshottari_dasha(
        &chart,
        &VimshottariOptions::new()
            .with_levels(2)
            .with_first_period_mode(FirstPeriodMode::ClipAtBirth),
    )
    .expect("clipped");
    assert!(clipped.clip_to_birth());
    assert!(clipped.checks().valid());
    let first = &clipped.roots()[0];
    assert_utc_close(first.start(), birth.to_jd());
    assert_utc_close(first.end(), full.roots()[0].end().to_jd());
    assert_close(clipped.checks().clip_prebirth_days(), 3.5 * 365.25);
    for period in clipped.iter() {
        assert!(period.start() >= birth);
        assert!(period.end() > birth);
    }
    assert_eq!(clipped.active_periods_at(birth).len(), 2);

    // Савана-год 360 дней и 2 цикла.
    let tree = vimshottari_dasha(
        &chart,
        &VimshottariOptions::new()
            .with_levels(1)
            .with_year_length(YearLength::FixedDays(360.0))
            .with_cycles(2),
    )
    .expect("savana cycles");
    assert_close(tree.roots()[0].duration_days(), 7.0 * 360.0);
    assert_close(tree.checks().root_total_days(), 240.0 * 360.0);
    assert_eq!(tree.roots().len(), 18);
    assert!(tree.checks().valid());

    let error =
        vimshottari_dasha(&chart, &VimshottariOptions::new().with_levels(0)).expect_err("levels 0");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "dasha.levels");
        }
        other => panic!("unexpected error: {other:?}"),
    }
    let error =
        vimshottari_dasha(&chart, &VimshottariOptions::new().with_levels(7)).expect_err("levels 7");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "dasha.levels",
            ..
        })
    ));
    let error = vimshottari_dasha(
        &chart,
        &VimshottariOptions::new().with_year_length(YearLength::FixedDays(0.0)),
    )
    .expect_err("zero year");
    assert!(matches!(
        error,
        Error::Input(InputError::OutOfRange {
            field: "year_length"
        })
    ));
    let error = vimshottari_dasha(
        &chart,
        &VimshottariOptions::new().with_year_length(YearLength::Tithi360),
    )
    .expect_err("variable year");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "year_length",
            ..
        })
    ));
    let error = vimshottari_dasha(&chart, &VimshottariOptions::new().with_cycles(0))
        .expect_err("zero cycles");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "dasha.cycles",
            ..
        })
    ));
    let _ = DashaOptions::default().with_year_length(YearLength::FixedDays(360.0));
}

#[test]
fn yogini_control_points_and_children() {
    // Mrigashira начинается на 23°20′ Тельца.
    let mrigashira_start = 30.0 + 23.0 + 20.0 / 60.0;
    let chart = chart_with_moon(mrigashira_start);
    let birth = chart.moment().utc();
    let options = YoginiOptions::new();
    assert_eq!(options.start_rule(), YoginiStartRule::AddThreeModEight);
    assert_eq!(options.sankata_lords(), SankataLords::Rahu);
    let tree = yogini_dasha(&chart, &options).expect("yogini");
    assert_eq!(tree.system(), DashaSystem::Yogini);
    assert!(tree.checks().valid());
    let roots = tree.roots();
    assert_eq!(roots.len(), 8);
    assert_eq!(roots[0].lord().yogini(), Some(Yogini::Sankata));
    assert_eq!(roots[0].lord().graha(), Some(Graha::Rahu));
    assert_utc_close(roots[0].start(), birth.to_jd());
    assert_close(roots[0].duration_days(), 8.0 * 365.25);
    let expected_order = [
        Yogini::Sankata,
        Yogini::Mangala,
        Yogini::Pingala,
        Yogini::Dhanya,
        Yogini::Bhramari,
        Yogini::Bhadrika,
        Yogini::Ulka,
        Yogini::Siddha,
    ];
    for (index, root) in roots.iter().enumerate() {
        assert_eq!(root.lord().yogini(), Some(expected_order[index]));
        assert_eq!(root.level(), 1);
    }
    assert_close(tree.checks().root_total_days(), 36.0 * 365.25);
    assert_eq!(roots[0].children().len(), 8);
    assert_eq!(
        roots[0].children()[0].lord().yogini(),
        Some(Yogini::Sankata)
    );
    assert_eq!(roots[0].children()[7].lord().yogini(), Some(Yogini::Siddha));
    assert_close(
        roots[0].children()[0].duration_days(),
        roots[0].duration_days() * 8.0 / 36.0,
    );
    assert_utc_close(roots[0].children()[7].end(), roots[0].end().to_jd());
    assert_eq!(tree.iter().count(), 8 + 8 * 8 + 8 * 8 * 8);

    // Ashvini -> Bhramari; Punarvasu -> Pingala.
    let ashvini = chart_with_moon(0.0);
    let tree = yogini_dasha(&ashvini, &YoginiOptions::new().with_levels(1)).expect("ashvini");
    assert_eq!(tree.roots()[0].lord().yogini(), Some(Yogini::Bhramari));
    assert_close(tree.roots()[0].duration_days(), 4.0 * 365.25);
    let punarvasu_start = 6.0 * (360.0 / 27.0);
    let punarvasu = chart_with_moon(punarvasu_start);
    let tree = yogini_dasha(&punarvasu, &YoginiOptions::new().with_levels(1)).expect("punarvasu");
    assert_eq!(tree.roots()[0].lord().yogini(), Some(Yogini::Pingala));
    assert_close(tree.roots()[0].duration_days(), 2.0 * 365.25);

    // Половина накшатры: баланс половины периода.
    let mid = chart_with_moon(6.0 + 40.0 / 60.0 + 13.0 + 20.0 / 60.0); // середина Бхарани
    let tree = yogini_dasha(&mid, &YoginiOptions::new().with_levels(1)).expect("mid");
    assert_utc_close(
        tree.roots()[0].start(),
        mid.moment().utc().to_jd() - 0.5 * tree.roots()[0].duration_days(),
    );
}

#[test]
fn yogini_options_errors_and_no_offset_rule() {
    let chart = chart_with_moon(0.0);
    let error = yogini_dasha(&chart, &YoginiOptions::new().with_levels(4)).expect_err("levels");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "dasha.levels",
            ..
        })
    ));
    // Раздельная Санката: 8 лет = 4 года Раху + 4 года Кету (9 корней цикла).
    // Для Ашвини старт — Бхрамари (4), Бхадрика (5), Улка (6), Сиддха (7),
    // затем Санката двумя половинами: Раху (4 года) и Кету (4 года).
    let split = yogini_dasha(
        &chart,
        &YoginiOptions::new()
            .with_sankata_lords(SankataLords::RahuFirstHalfKetuSecond)
            .with_levels(1),
    )
    .expect("split sankata");
    assert_eq!(split.roots().len(), 9);
    assert_eq!(split.roots()[4].lord().graha(), Some(Graha::Rahu));
    assert_eq!(split.roots()[4].lord().yogini(), None);
    assert_eq!(split.roots()[5].lord().graha(), Some(Graha::Ketu));
    assert_eq!(split.roots()[5].lord().yogini(), None);
    assert_close(split.roots()[4].duration_days(), 4.0 * 365.25);
    assert_close(split.roots()[5].duration_days(), 4.0 * 365.25);
    assert!(split.checks().valid());
    let tree = yogini_dasha(
        &chart,
        &YoginiOptions::new()
            .with_start_rule(YoginiStartRule::NoOffset)
            .with_levels(1),
    )
    .expect("no offset");
    assert_eq!(tree.roots()[0].lord().yogini(), Some(Yogini::Mangala));
    let _ = DashaOptions::default();
}

fn full_chara_chart() -> VedicChart {
    // Лагна Овен. Расположение из ручного расчёта в тесте.
    chart_from_degrees(
        0.0,
        &[
            (Graha::Sun, 5.0),      // Ar
            (Graha::Moon, 35.0),    // Ta
            (Graha::Mercury, 65.0), // Ge
            (Graha::Venus, 335.0),  // Pi
            (Graha::Mars, 275.0),   // Cp (экзальтация)
            (Graha::Jupiter, 95.0), // Cn (экзальтация)
            (Graha::Saturn, 10.0),  // Ar
            (Graha::Rahu, 305.0),   // Aq
            (Graha::Ketu, 215.0),   // Sc
        ],
    )
}

fn sign_index(sign: Sign) -> u8 {
    u8::from(sign)
}

fn sign_from_index(index: u8) -> Sign {
    const SIGNS: [Sign; 12] = [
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
    SIGNS[usize::from(index % 12)]
}

#[test]
fn chara_manual_example_years_and_antardashas() {
    let chart = full_chara_chart();
    let birth = chart.moment().utc();
    let options = CharaDashaOptions::new();
    assert_eq!(options.scheme(), CharaScheme::KnRao);
    assert_eq!(options.duration_rule(), CharaDurationRule::CountMinusOne);
    assert_eq!(options.dignity_adjustment(), DignityAdjustment::None);
    assert_eq!(
        options.antardasha_scheme(),
        CharaAntardashaScheme::KnRaoNextSignLastOwn
    );
    assert_eq!(options.second_cycle_rule(), SecondCycleRule::Repeat);
    let tree = genitura::vedic::chara_dasha(&chart, &options).expect("chara");
    assert_eq!(tree.system(), DashaSystem::Chara);
    assert!(tree.checks().valid(), "{:?}", tree.checks());
    assert_utc_close(tree.roots()[0].start(), birth.to_jd());

    let expected_signs = [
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
    let expected_years = [9_u8, 10, 12, 2, 4, 3, 5, 2, 7, 9, 10, 8];
    let roots = tree.roots();
    assert_eq!(roots.len(), 12);
    for (index, root) in roots.iter().enumerate() {
        assert_eq!(root.sign(), Some(expected_signs[index]));
        assert_eq!(root.level(), 1);
        assert_close(
            root.duration_days(),
            f64::from(expected_years[index]) * 365.25,
        );
        assert_close(root.fraction(), f64::from(expected_years[index]) / 81.0);
    }
    assert_close(tree.checks().root_total_days(), 81.0 * 365.25);
    // Соуправители Sc/Aq: один в своём знаке (Ketu в Sc, Rahu в Aq) —
    // выбирается другой (Mars / Saturn).
    let scorpio = &roots[7];
    assert_eq!(scorpio.co_lord(), Some(Graha::Mars));
    assert_eq!(
        scorpio.co_lord_reason(),
        Some(CoLordReason::OtherThanOwnSign)
    );
    let aquarius = &roots[10];
    assert_eq!(aquarius.co_lord(), Some(Graha::Saturn));
    assert_eq!(
        aquarius.co_lord_reason(),
        Some(CoLordReason::OtherThanOwnSign)
    );

    // Антардаши Aries: вперёд со следующего знака, Aries последний.
    let aries_children = roots[0].children();
    assert_eq!(aries_children.len(), 12);
    let expected_ar_ad = [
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
        Sign::Aries,
    ];
    for (index, child) in aries_children.iter().enumerate() {
        assert_eq!(child.sign(), Some(expected_ar_ad[index]));
        assert_close(child.duration_days(), roots[0].duration_days() / 12.0);
        assert_close(child.fraction(), 1.0 / 12.0);
    }
    // Антардаши Scorpio из §8.4.4.
    let expected_sc_ad = [
        Sign::Libra,
        Sign::Virgo,
        Sign::Leo,
        Sign::Cancer,
        Sign::Gemini,
        Sign::Taurus,
        Sign::Aries,
        Sign::Pisces,
        Sign::Aquarius,
        Sign::Capricorn,
        Sign::Sagittarius,
        Sign::Scorpio,
    ];
    for (index, child) in roots[7].children().iter().enumerate() {
        assert_eq!(child.sign(), Some(expected_sc_ad[index]));
    }
    // PD от первой AD Aries (Taurus): назад от Taurus, собственный последний.
    let first_ad = &roots[0].children()[0];
    assert_eq!(first_ad.children().len(), 12);
    let expected_pd = [
        Sign::Aries,
        Sign::Pisces,
        Sign::Aquarius,
        Sign::Capricorn,
        Sign::Sagittarius,
        Sign::Scorpio,
        Sign::Libra,
        Sign::Virgo,
        Sign::Leo,
        Sign::Cancer,
        Sign::Gemini,
        Sign::Taurus,
    ];
    for (index, child) in first_ad.children().iter().enumerate() {
        assert_eq!(child.sign(), Some(expected_pd[index]));
    }
    assert_eq!(tree.iter().count(), 12 * (1 + 12 + 144));
    assert_eq!(tree.active_periods_at(birth).len(), 3);
}

#[test]
fn chara_options_direction_dignity_and_cycles() {
    let chart = full_chara_chart();

    // Inclusive: Aries count=10 -> 10 лет вместо 9.
    let inclusive = genitura::vedic::chara_dasha(
        &chart,
        &CharaDashaOptions::new().with_duration_rule(CharaDurationRule::Inclusive),
    )
    .expect("inclusive");
    assert_close(inclusive.roots()[0].duration_days(), 10.0 * 365.25);

    // BPHS ±1: Mars экзальтирован в Козероге -> Aries 9+1=10.
    let dignity = genitura::vedic::chara_dasha(
        &chart,
        &CharaDashaOptions::new().with_dignity_adjustment(DignityAdjustment::BphsPlusMinusOne),
    )
    .expect("dignity");
    assert_close(dignity.roots()[0].duration_days(), 10.0 * 365.25);
    assert!(dignity.checks().valid());

    // Явный соуправитель: Ketu в Sc (свой знак) -> 12 лет.
    let explicit = genitura::vedic::chara_dasha(
        &chart,
        &CharaDashaOptions::new().with_co_lord_rule(CharaCoLordRule::Explicit {
            scorpio: Graha::Ketu,
            aquarius: Graha::Rahu,
        }),
    )
    .expect("explicit");
    assert_eq!(explicit.roots()[7].co_lord(), Some(Graha::Ketu));
    assert_eq!(
        explicit.roots()[7].co_lord_reason(),
        Some(CoLordReason::Explicit)
    );
    assert_close(explicit.roots()[7].duration_days(), 12.0 * 365.25);
    assert_close(explicit.roots()[10].duration_days(), 12.0 * 365.25);

    // Оба соуправителя в собственном знаке -> 12 лет.
    let both_own = chart_from_degrees(
        0.0,
        &[
            (Graha::Sun, 5.0),
            (Graha::Moon, 35.0),
            (Graha::Mercury, 65.0),
            (Graha::Venus, 95.0),
            (Graha::Mars, 215.0), // Sc
            (Graha::Jupiter, 125.0),
            (Graha::Saturn, 305.0), // Aq
            (Graha::Rahu, 305.0),   // Aq вместе с Сатурном
            (Graha::Ketu, 215.0),   // Sc вместе с Марсом
        ],
    );
    let tree = genitura::vedic::chara_dasha(&both_own, &CharaDashaOptions::new()).expect("own");
    let scorpio = tree
        .roots()
        .iter()
        .find(|p| p.sign() == Some(Sign::Scorpio))
        .unwrap();
    assert_eq!(scorpio.co_lord_reason(), Some(CoLordReason::BothInOwnSign));
    assert_close(scorpio.duration_days(), 12.0 * 365.25);
    let aquarius = tree
        .roots()
        .iter()
        .find(|p| p.sign() == Some(Sign::Aquarius))
        .unwrap();
    assert_eq!(aquarius.co_lord_reason(), Some(CoLordReason::BothInOwnSign));
    assert_close(aquarius.duration_days(), 12.0 * 365.25);

    // Второй цикл: Repeat vs Complement12.
    let repeat = genitura::vedic::chara_dasha(
        &chart,
        &CharaDashaOptions::new().with_levels(1).with_cycles(2),
    )
    .expect("repeat");
    assert_eq!(repeat.roots().len(), 24);
    assert_eq!(repeat.roots()[12].sign(), Some(Sign::Aries));
    assert_close(repeat.roots()[12].duration_days(), 9.0 * 365.25);
    assert_close(
        repeat.roots()[12].start().to_jd() - chart.moment().utc().to_jd(),
        81.0 * 365.25,
    );
    let complement = genitura::vedic::chara_dasha(
        &chart,
        &CharaDashaOptions::new()
            .with_levels(1)
            .with_cycles(2)
            .with_second_cycle_rule(SecondCycleRule::Complement12),
    )
    .expect("complement");
    assert_close(complement.roots()[12].duration_days(), 3.0 * 365.25);
    assert!(complement.checks().valid());

    // BPHS 51: Aries занят 2 планетами, 7-й Libra пуст -> старт с Aries,
    // вперёд; подвижный знак идёт подряд, первая AD — Aries (а не Taurus,
    // как у K.N. Rao).
    let bphs = genitura::vedic::chara_dasha(
        &chart,
        &CharaDashaOptions::new().with_antardasha_scheme(CharaAntardashaScheme::Bphs51),
    )
    .expect("bphs51");
    assert_eq!(bphs.roots()[0].children()[0].sign(), Some(Sign::Aries));
    assert_eq!(bphs.roots()[0].children()[1].sign(), Some(Sign::Taurus));
    let _ = CharaScheme::BphsClassical;
    assert_eq!(
        CharaDashaOptions::bphs_classical().scheme(),
        CharaScheme::BphsClassical
    );
}

#[test]
fn chara_direction_table_for_all_lagnas() {
    // Все грахи в Овне; порядок MD определяется таблицей §8.4.2.
    let base = [
        (Graha::Sun, 5.0),
        (Graha::Moon, 5.0),
        (Graha::Mercury, 5.0),
        (Graha::Venus, 5.0),
        (Graha::Mars, 5.0),
        (Graha::Jupiter, 5.0),
        (Graha::Saturn, 5.0),
        (Graha::Rahu, 5.0),
        (Graha::Ketu, 5.0),
    ];
    let forward = [
        true, false, false, false, true, true, true, false, false, false, true, true,
    ];
    for lagna_idx in 0..12_u8 {
        let lagna_sign = sign_from_index(lagna_idx);
        let chart = chart_from_degrees(f64::from(lagna_idx) * 30.0 + 3.0, &base);
        let tree = genitura::vedic::chara_dasha(&chart, &CharaDashaOptions::new().with_levels(1))
            .expect("chara direction");
        let direction: i16 = if forward[usize::from(lagna_idx)] {
            1
        } else {
            -1
        };
        for (step, root) in tree.roots().iter().enumerate() {
            let expected_idx =
                (i16::from(lagna_idx) + direction * step as i16).rem_euclid(12) as u8;
            assert_eq!(
                root.sign(),
                Some(sign_from_index(expected_idx)),
                "lagna {lagna_sign:?}, step {step}"
            );
        }
    }
}

#[test]
fn chara_from_signs_and_errors() {
    let birth = moment("2000-01-01T12:00:00").utc();
    let signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mercury, Sign::Gemini),
        (Graha::Venus, Sign::Pisces),
        (Graha::Mars, Sign::Capricorn),
        (Graha::Jupiter, Sign::Cancer),
        (Graha::Saturn, Sign::Aries),
        (Graha::Rahu, Sign::Aquarius),
        (Graha::Ketu, Sign::Scorpio),
    ];
    let tree = chara_dasha_from_signs(
        Sign::Aries,
        &signs,
        birth,
        &CharaDashaOptions::new().with_levels(1),
    )
    .expect("from signs");
    assert_eq!(tree.roots()[0].sign(), Some(Sign::Aries));
    assert_close(tree.roots()[0].duration_days(), 9.0 * 365.25);

    let missing =
        chara_dasha_from_signs(Sign::Aries, &signs[..4], birth, &CharaDashaOptions::new())
            .expect_err("missing");
    assert!(matches!(
        missing,
        Error::Input(InputError::InvalidValue {
            field: "chara.graha_signs",
            ..
        })
    ));
    let mut duplicate = signs.to_vec();
    duplicate.push((Graha::Sun, Sign::Leo));
    let duplicate =
        chara_dasha_from_signs(Sign::Aries, &duplicate, birth, &CharaDashaOptions::new())
            .expect_err("duplicate");
    assert!(matches!(
        duplicate,
        Error::Input(InputError::InvalidValue {
            field: "chara.graha_signs",
            ..
        })
    ));
    let error = genitura::vedic::chara_dasha(
        &chart_from_degrees(0.0, &[(Graha::Moon, 0.0)]),
        &CharaDashaOptions::new(),
    )
    .expect_err("missing chart grahas");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "chara.graha_signs",
            ..
        })
    ));
    let error = genitura::vedic::chara_dasha(
        &full_chara_chart(),
        &CharaDashaOptions::new().with_levels(4),
    )
    .expect_err("levels");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "dasha.levels",
            ..
        })
    ));
    assert_eq!(sign_index(Sign::Aries), 0);
}

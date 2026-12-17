//! Интеграционные тесты Сударшана-даши (`vedic.md` §7.2).

use genitura_core::{
    Body, ChartPoint, EclipticLongitude, Error, InputError, JulianDate, Sign, Utc,
};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::chart::{VedicChart, VedicOptions};
use genitura_vedic::{
    SUDARSHANA_CYCLE_YEARS, SudarshanaAnchor, SudarshanaDasha, SudarshanaDashaOptions,
    SudarshanaWheel, YearLength, sudarshana_dasha, sudarshana_dasha_from_signs,
    sudarshana_dasha_with_options,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn chart_with(lagna: f64, placements: &[(Body, f64)]) -> VedicChart {
    let pairs: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(body, degree)| (ChartPoint::Body(body), longitude(degree)))
        .collect();
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(lagna),
        &pairs,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

fn base_chart() -> VedicChart {
    // Лагна Овен (0°), Луна Рак (90°), Солнце Лев (120°).
    chart_with(0.0, &[(Body::Moon, 90.0), (Body::Sun, 120.0)])
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

fn jd(value: f64) -> JulianDate<Utc> {
    JulianDate::<Utc>::from_jd(value).expect("valid jd")
}

#[test]
fn default_tree_structure_invariants_and_signs() {
    let chart = base_chart();
    let birth = chart.moment().utc();
    let options = SudarshanaDashaOptions::new();
    assert_eq!(options.year_length(), YearLength::default());
    assert_eq!(options.year_length().days().unwrap(), 365.25);
    assert_eq!(options.levels(), 3);
    assert_eq!(options.cycles(), 1);
    assert_eq!(options.anchor(), SudarshanaAnchor::AllThree);

    let dasha = sudarshana_dasha(&chart).expect("sudarshana dasha");
    assert_eq!(dasha.lagna_sign(), Sign::Aries);
    assert_eq!(dasha.moon_sign(), Sign::Cancer);
    assert_eq!(dasha.sun_sign(), Sign::Leo);
    assert_eq!(dasha.anchor_mode(), SudarshanaAnchor::AllThree);
    assert_eq!(dasha.effective_wheel(), None);
    assert_eq!(dasha.levels(), 3);
    assert_eq!(dasha.anchor(), birth);
    assert_eq!(dasha.anchor_instant(), birth);
    assert_close(dasha.year_days(), 365.25);
    assert_eq!(dasha.year_length(), YearLength::default());
    assert!(dasha.checks().valid(), "{:?}", dasha.checks());
    assert_eq!(dasha.checks().levels(), 3);
    assert_eq!(dasha.checks().root_count(), 12);
    assert!(dasha.checks().continuous());
    assert!(dasha.checks().children_sum_ok());
    assert!(dasha.checks().bounds_valid());
    assert!(dasha.checks().root_span_ok());
    // 12 корней * (1 + 12 + 144) = 1884 периода.
    assert_eq!(dasha.checks().period_count(), 1884);
    assert_eq!(dasha.periods().len(), 1884);
    assert_close(dasha.total_root_days(), 12.0 * 365.25);

    let roots = dasha.roots();
    assert_eq!(roots.len(), usize::from(SUDARSHANA_CYCLE_YEARS));
    for (index, root) in roots.iter().enumerate() {
        assert_eq!(root.level(), 1);
        assert_eq!(root.house().get(), u8::try_from(index).unwrap() + 1);
        assert_eq!(root.wheel(), None);
        assert_eq!(root.fraction(), 1.0 / 12.0);
        assert_eq!(root.sign(), root.signs()[0]);
        let expected_start = birth.to_jd() + index as f64 * 365.25;
        let expected_end = birth.to_jd() + (index as f64 + 1.0) * 365.25;
        assert_close(root.start().to_jd(), expected_start);
        assert_close(root.end().to_jd(), expected_end);
        assert_close(root.duration_days(), 365.25);
        if index > 0 {
            assert_eq!(root.start(), roots[index - 1].end());
        }
        assert_eq!(root.children().len(), 12);
    }

    // Дом 1: [Овен, Рак, Лев]; дом 2: [Телец, Лев, Дева]; дом 12: [Рыбы, Близнецы, Рак].
    assert_eq!(roots[0].signs(), [Sign::Aries, Sign::Cancer, Sign::Leo]);
    assert_eq!(roots[1].signs(), [Sign::Taurus, Sign::Leo, Sign::Virgo]);
    assert_eq!(
        roots[11].signs(),
        [Sign::Pisces, Sign::Gemini, Sign::Cancer]
    );
    assert_eq!(dasha.house_signs(roots[0].house()), roots[0].signs());
    assert_eq!(
        dasha.sign_in_house(SudarshanaWheel::Moon, roots[0].house()),
        Sign::Cancer
    );
    assert_eq!(
        dasha.house_of_sign(SudarshanaWheel::Sun, Sign::Leo),
        roots[0].house()
    );

    // Антардаши: 12 равных частей года; первая — тот же дом, далее вперёд.
    let first = &roots[0];
    let children = first.children();
    for (step, child) in children.iter().enumerate() {
        assert_eq!(child.level(), 2);
        let expected_house = u8::try_from(step).unwrap() + 1;
        assert_eq!(child.house().get(), expected_house);
        assert_eq!(child.fraction(), 1.0 / 12.0);
        assert_close(child.duration_days(), 365.25 / 12.0);
        if step > 0 {
            assert_eq!(child.start(), children[step - 1].end());
        }
        assert_eq!(child.children().len(), 12);
        for (sub_step, pd) in child.children().iter().enumerate() {
            assert_eq!(pd.level(), 3);
            let expected_sub = ((usize::from(expected_house - 1) + sub_step) % 12 + 1) as u8;
            assert_eq!(pd.house().get(), expected_sub);
            assert_eq!(pd.fraction(), 1.0 / 12.0);
            assert_close(pd.duration_days(), 365.25 / 144.0);
            assert!(pd.children().is_empty());
        }
    }
    assert_eq!(children[0].house(), first.house());
    assert_eq!(children[0].start(), first.start());
    assert_eq!(children[11].end(), first.end());
    // AD дома 12, последняя PD: (12 - 1 + 11) mod 12 + 1 = 11.
    assert_eq!(roots[0].children()[11].children()[11].house().get(), 11);

    // Обёртка дома 12 -> 1 в антардашах.
    let last_root = &roots[11];
    assert_eq!(last_root.children()[0].house().get(), 12);
    assert_eq!(last_root.children()[1].house().get(), 1);
    assert_eq!(
        last_root.signs(),
        [Sign::Pisces, Sign::Gemini, Sign::Cancer]
    );
}

#[test]
fn active_periods_at_boundaries_and_outside() {
    let chart = base_chart();
    let birth = chart.moment().utc();
    let dasha = sudarshana_dasha(&chart).expect("sudarshana dasha");
    let year = 365.25;
    let month = year / 12.0;
    let day = year / 144.0;

    let active_birth = dasha.active_periods_at(birth);
    assert_eq!(active_birth.len(), 3);
    assert_eq!(active_birth[0].house().get(), 1);
    assert_eq!(active_birth[0].level(), 1);
    assert_eq!(active_birth[1].house().get(), 1);
    assert_eq!(active_birth[1].level(), 2);
    assert_eq!(active_birth[2].house().get(), 1);
    assert_eq!(active_birth[2].level(), 3);
    assert_eq!(dasha.active_at(birth).len(), 3);

    // Середина AD дома 2: MD дом 1, AD дом 2; внутри AD дома 2 прошло 6/12
    // -> 7-й PD: (2 - 1 + 6) mod 12 + 1 = 8.
    let middle = jd(birth.to_jd() + 1.5 * month);
    let active = dasha.active_periods_at(middle);
    assert_eq!(active.len(), 3);
    assert_eq!(active[0].house().get(), 1);
    assert_eq!(active[1].house().get(), 2);
    assert_eq!(active[2].house().get(), 8);

    // Точная граница года принадлежит следующему MD (дом 2) и его первой AD.
    let boundary = jd(birth.to_jd() + year);
    let active = dasha.active_periods_at(boundary);
    assert_eq!(active.len(), 3);
    assert_eq!(active[0].house().get(), 2);
    assert_eq!(active[1].house().get(), 2);
    assert_eq!(active[2].house().get(), 2);
    assert_eq!(active[0].sign(), Sign::Taurus);

    // Граница антардаши: первая AD дома 1 закончилась, начинается AD дома 2.
    let ad_boundary = jd(birth.to_jd() + month);
    let active = dasha.active_periods_at(ad_boundary);
    assert_eq!(active[0].house().get(), 1);
    assert_eq!(active[1].house().get(), 2);
    assert_eq!(active[2].house().get(), 2);

    // Граница пратьянтардаши внутри второй AD.
    let pd_boundary = jd(birth.to_jd() + month + day);
    let active = dasha.active_periods_at(pd_boundary);
    assert_eq!(active[0].house().get(), 1);
    assert_eq!(active[1].house().get(), 2);
    assert_eq!(active[2].house().get(), 3);

    // Вне покрытия дерева.
    assert!(dasha.active_periods_at(jd(birth.to_jd() - 1e-3)).is_empty());
    assert!(
        dasha
            .active_periods_at(jd(birth.to_jd() + 12.0 * year + 1e-3))
            .is_empty()
    );
}

#[test]
fn options_levels_cycles_year_length_and_errors() {
    let chart = base_chart();
    let birth = chart.moment().utc();

    // levels = 1: только корни.
    let dasha =
        sudarshana_dasha_with_options(&chart, &SudarshanaDashaOptions::new().with_levels(1))
            .expect("levels 1");
    assert_eq!(dasha.roots().len(), 12);
    assert!(dasha.roots().iter().all(|root| root.children().is_empty()));
    assert_eq!(dasha.checks().period_count(), 12);
    assert!(dasha.checks().valid());

    // levels = 2: корни + антардаши.
    let dasha =
        sudarshana_dasha_with_options(&chart, &SudarshanaDashaOptions::new().with_levels(2))
            .expect("levels 2");
    assert_eq!(dasha.checks().period_count(), 12 * 13);
    assert!(dasha.roots().iter().all(|root| {
        root.children().len() == 12
            && root
                .children()
                .iter()
                .all(|child| child.children().is_empty())
    }));
    assert!(dasha.checks().valid());

    // 2 цикла: 24 корня, дома повторяются 1..12.
    let dasha = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new().with_levels(1).with_cycles(2),
    )
    .expect("cycles 2");
    assert_eq!(dasha.roots().len(), 24);
    assert_eq!(dasha.roots()[12].house().get(), 1);
    assert_eq!(dasha.roots()[23].house().get(), 12);
    assert_eq!(dasha.roots()[12].signs(), dasha.roots()[0].signs());
    assert_close(
        dasha.roots()[23].end().to_jd(),
        birth.to_jd() + 24.0 * 365.25,
    );
    assert!(dasha.checks().valid());
    let active = dasha.active_periods_at(jd(birth.to_jd() + 12.0 * 365.25));
    assert_eq!(active[0].house().get(), 1);

    // Савана-год 360 суток.
    let dasha = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_year_length(YearLength::FixedDays(360.0)),
    )
    .expect("360 day year");
    assert_close(dasha.year_days(), 360.0);
    assert_close(dasha.roots()[0].duration_days(), 360.0);
    assert_close(
        dasha.roots()[11].end().to_jd(),
        birth.to_jd() + 12.0 * 360.0,
    );
    assert!(dasha.checks().valid());

    // Ошибки.
    for levels in [0_u8, 4_u8] {
        match sudarshana_dasha_with_options(
            &chart,
            &SudarshanaDashaOptions::new().with_levels(levels),
        ) {
            Err(Error::Input(InputError::InvalidValue { field, .. })) => {
                assert_eq!(field, "sudarshana.levels");
            }
            other => panic!("expected levels error, got {other:?}"),
        }
    }
    match sudarshana_dasha_with_options(&chart, &SudarshanaDashaOptions::new().with_cycles(0)) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => {
            assert_eq!(field, "sudarshana.cycles");
        }
        other => panic!("expected cycles error, got {other:?}"),
    }
    match sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new().with_year_length(YearLength::SolarLongitude360),
    ) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => {
            assert_eq!(field, "year_length");
        }
        other => panic!("expected year_length error, got {other:?}"),
    }
    match sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new().with_year_length(YearLength::FixedDays(0.0)),
    ) {
        Err(Error::Input(InputError::OutOfRange { field })) => {
            assert_eq!(field, "year_length");
        }
        other => panic!("expected year_length range error, got {other:?}"),
    }
}

#[test]
fn anchors_lagna_strongest_and_pure_from_signs() {
    let chart = base_chart();
    let birth = chart.moment().utc();

    // Lagna: активен только знак от Лагны.
    let dasha = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_anchor(SudarshanaAnchor::Lagna),
    )
    .expect("lagna anchor");
    assert_eq!(dasha.effective_wheel(), Some(SudarshanaWheel::Lagna));
    assert_eq!(dasha.anchor_mode(), SudarshanaAnchor::Lagna);
    assert_eq!(dasha.roots()[0].wheel(), Some(SudarshanaWheel::Lagna));
    assert_eq!(dasha.roots()[0].sign(), Sign::Aries);
    assert_eq!(dasha.roots()[1].sign(), Sign::Taurus);
    assert_eq!(
        dasha.roots()[0].sign_for_wheel(SudarshanaWheel::Moon),
        Sign::Cancer
    );
    assert_eq!(
        dasha.roots()[0].signs(),
        [Sign::Aries, Sign::Cancer, Sign::Leo]
    );

    // StrongestOfThree на карте с перевесом планет в знаке Луны (Рак):
    // 4 планеты в Раке против 0 в Овне/Льве -> выбирается колесо Луны.
    let chart = chart_with(
        0.0,
        &[
            (Body::Moon, 90.0),
            (Body::Sun, 120.0),
            (Body::Mercury, 95.0),
            (Body::Venus, 100.0),
            (Body::Mars, 105.0),
            (Body::Jupiter, 110.0),
        ],
    );
    let dasha = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_anchor(SudarshanaAnchor::StrongestOfThree),
    )
    .expect("strongest anchor");
    assert_eq!(dasha.anchor_mode(), SudarshanaAnchor::StrongestOfThree);
    assert_eq!(dasha.effective_wheel(), Some(SudarshanaWheel::Moon));
    assert_eq!(dasha.roots()[0].wheel(), Some(SudarshanaWheel::Moon));
    assert_eq!(dasha.roots()[0].sign(), Sign::Cancer);
    assert_eq!(dasha.roots()[1].sign(), Sign::Leo);

    // Перевес в знаке Лагны (Овен) -> выбирается колесо Лагны.
    let tie_chart = chart_with(0.0, &[(Body::Moon, 10.0), (Body::Sun, 20.0)]);
    let dasha = sudarshana_dasha_with_options(
        &tie_chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_anchor(SudarshanaAnchor::StrongestOfThree),
    )
    .expect("lagna strongest anchor");
    assert_eq!(dasha.effective_wheel(), Some(SudarshanaWheel::Lagna));

    let chart = base_chart();

    // Чистое ядро: совпадает с картой при AllThree и не требует планет.
    let from_signs: SudarshanaDasha = sudarshana_dasha_from_signs(
        Sign::Aries,
        Sign::Cancer,
        Sign::Leo,
        birth,
        &SudarshanaDashaOptions::new(),
    )
    .expect("from signs");
    let from_chart = sudarshana_dasha(&chart).expect("from chart");
    assert_eq!(from_signs, from_chart);
    assert!(from_signs.checks().valid());

    // StrongestOfThree без занятости (from_signs) -> Lagna.
    let dasha = sudarshana_dasha_from_signs(
        Sign::Aries,
        Sign::Cancer,
        Sign::Leo,
        birth,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_anchor(SudarshanaAnchor::StrongestOfThree),
    )
    .expect("from signs strongest");
    assert_eq!(dasha.effective_wheel(), Some(SudarshanaWheel::Lagna));
}

#[test]
fn missing_sun_or_moon_is_an_input_error() {
    let no_sun = chart_with(0.0, &[(Body::Moon, 90.0)]);
    match sudarshana_dasha(&no_sun) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => assert_eq!(field, "sun"),
        other => panic!("expected sun error, got {other:?}"),
    }
    let no_moon = chart_with(0.0, &[(Body::Sun, 120.0)]);
    match sudarshana_dasha(&no_moon) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => assert_eq!(field, "moon"),
        other => panic!("expected moon error, got {other:?}"),
    }
}

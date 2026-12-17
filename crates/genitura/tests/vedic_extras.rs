//! Интеграционные тесты фасада для ведических расширений: панчанга,
//! Сударшана-даша и 28-накшатровая схема с Абхиджит.
//!
//! Тест полностью синтетический и не зависит от `GENITURA_TEST_DATA_DIR`.

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::nakshatra_position_with_scheme;

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn chart_from(lagna: f64, placements: &[(Body, f64)], options: VedicOptions) -> VedicChart {
    let pairs: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(body, degree)| (ChartPoint::Body(body), longitude(degree)))
        .collect();
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(lagna),
        &pairs,
        options,
    )
    .expect("synthetic vedic chart")
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

#[test]
fn exports_are_available_through_root_prelude_and_vedic_module() {
    // Корень фасада.
    let _: Option<genitura::Panchanga> = None;
    let _: Option<genitura::PanchangaOptions> = None;
    let _: Option<genitura::Paksha> = None;
    let _: Option<genitura::Tithi> = None;
    let _: Option<genitura::Yoga> = None;
    let _: Option<genitura::Karana> = None;
    let _: Option<genitura::SudarshanaDasha> = None;
    let _: Option<genitura::SudarshanaDashaOptions> = None;
    let _: Option<genitura::SudarshanaPeriod> = None;
    let _: Option<genitura::SudarshanaAnchor> = None;
    let _: Option<genitura::SudarshanaDashaChecks> = None;
    let _: Option<genitura::NakshatraScheme> = None;
    let _ = genitura::ABHIJIT_START_DEGREES;
    let _ = genitura::ABHIJIT_END_DEGREES;
    let _ = genitura::panchanga;
    let _ = genitura::panchanga_with_options;
    let _ = genitura::panchanga_with_vara;
    let _ = genitura::panchanga_from_longitudes;
    let _ = genitura::sudarshana_dasha;
    let _ = genitura::sudarshana_dasha_with_options;

    // Модуль `genitura::vedic`.
    let _: Option<genitura::vedic::Panchanga> = None;
    let _: Option<genitura::vedic::SudarshanaDasha> = None;
    let _: Option<genitura::vedic::SudarshanaDashaOptions> = None;
    let _: Option<genitura::vedic::SudarshanaPeriod> = None;
    let _: Option<genitura::vedic::SudarshanaAnchor> = None;
    let _: Option<genitura::vedic::SudarshanaDashaChecks> = None;
    let _: Option<genitura::vedic::Nakshatra> = None;
    let _ = genitura::vedic::panchanga;
    let _ = genitura::vedic::sudarshana_dasha;
    let _ = genitura::vedic::ABHIJIT_SPAN_DEGREES;

    // Prelude (импортирован глобально выше): типы и функции доступны без
    // квалификации.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(0.0));
    assert_eq!(p.tithi().index(), 1);
    let options = PanchangaOptions::new().with_vara(Some(Vara::Monday));
    assert_eq!(options.vara(), Some(Vara::Monday));
    assert_eq!(NakshatraScheme::WithAbhijit.count(), 28);
    assert_eq!(SudarshanaAnchor::default(), SudarshanaAnchor::AllThree);
    assert!((ABHIJIT_START_DEGREES - (276.0 + 40.0 / 60.0)).abs() < 1e-12);
    assert!((ABHIJIT_END_DEGREES - (280.0 + 53.0 / 60.0 + 20.0 / 3600.0)).abs() < 1e-12);
    let _: Paksha = Paksha::Shukla;
    let _: Yoga = Yoga::Vishkumbha;
    let _: Karana = Karana::Kimstughna;
    let _: Tithi = Tithi::from_index(1).unwrap();
}

#[test]
fn panchanga_from_longitudes_control_points() {
    // Sun 0°, Moon 0°: Шукла Пратипада, Ашвини, Вишкумбха, Кимстугхна.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(0.0));
    assert_eq!(p.tithi().index(), 1);
    assert_eq!(p.tithi().name(), "Pratipada");
    assert_eq!(p.paksha(), Paksha::Shukla);
    assert_eq!(p.nakshatra().nakshatra(), Nakshatra::Ashvini);
    assert_eq!(p.nakshatra().scheme(), NakshatraScheme::Nakshatra27);
    assert_eq!(p.yoga(), Yoga::Vishkumbha);
    assert_eq!(p.karana(), Karana::Kimstughna);
    assert_eq!(p.karana_number(), 1);
    assert_eq!(p.vara(), None);
    assert_eq!(p.tithi_elapsed_fraction(), 0.0);

    // Sun 0°, Moon 6°: вторая половина Пратипады — Бава.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(6.0));
    assert_eq!(p.tithi().index(), 1);
    assert_eq!(p.karana(), Karana::Bava);
    assert_eq!(p.karana_number(), 2);
    assert_close(p.tithi_elapsed_fraction(), 0.5);

    // Sun 0°, Moon 12°: Двития и начало караны 3 (Балава) — граница [12°,18°).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(12.0));
    assert_eq!(p.tithi().index(), 2);
    assert_eq!(p.tithi().name(), "Dwitiya");
    assert_eq!(p.karana(), Karana::Balava);
    assert_eq!(p.karana_number(), 3);

    // Sun 0°, Moon 180°: граница -> Кришна Пратипада (титхи 16), не Пурнима.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(180.0));
    assert_eq!(p.tithi().index(), 16);
    assert_eq!(p.paksha(), Paksha::Krishna);
    let p = panchanga_from_longitudes(longitude(0.0), longitude(179.999));
    assert_eq!(p.tithi().index(), 15);
    assert_eq!(p.paksha(), Paksha::Shukla);
    assert_eq!(p.tithi().name(), "Purnima");

    // Sun 0°, Moon 355°: Амавасья (титхи 30).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(355.0));
    assert_eq!(p.tithi().index(), 30);
    assert_eq!(p.tithi().name(), "Amavasya");
    assert_eq!(p.paksha(), Paksha::Krishna);

    // Явный вар-день передаётся через *_with_vara.
    let p = genitura::vedic::panchanga_from_longitudes_with_vara(
        longitude(0.0),
        longitude(12.0),
        Some(Vara::Friday),
    );
    assert_eq!(p.tithi().index(), 2);
    assert_eq!(p.vara(), Some(Vara::Friday));
}

#[test]
fn panchanga_on_synthetic_sidereal_chart() {
    // Сидерическая D-1 карта: Лагна Овен, Солнце 10°, Луна 190°.
    let chart = chart_from(
        0.0,
        &[(Body::Sun, 10.0), (Body::Moon, 190.0)],
        VedicOptions::default(),
    );
    assert_eq!(chart.lagna_sign(), Sign::Aries);

    let p = panchanga(&chart).expect("panchanga");
    // diff = 180° -> титхи 16 (Кришна Пратипада), sum = 200° -> йога 16
    // (Сиддхи), карана 31 (Балава), Луна 190° -> Свати.
    assert_eq!(p.tithi().index(), 16);
    assert_eq!(p.tithi().full_name(), "Krishna Pratipada");
    assert_eq!(p.paksha(), Paksha::Krishna);
    assert_eq!(p.yoga(), Yoga::Siddhi);
    assert_eq!(p.karana_number(), 31);
    assert_eq!(p.karana(), Karana::Balava);
    assert_eq!(p.nakshatra().nakshatra(), Nakshatra::Swati);
    // Вар-день по умолчанию не подставляется по гражданской дате.
    assert_eq!(p.vara(), None);

    let options = PanchangaOptions::new().with_vara(Some(Vara::Wednesday));
    assert_eq!(options.vara(), Some(Vara::Wednesday));
    let with_options = panchanga_with_options(&chart, &options).expect("panchanga options");
    assert_eq!(with_options.vara(), Some(Vara::Wednesday));
    assert_eq!(with_options.tithi(), p.tithi());
    assert_eq!(with_options.yoga(), p.yoga());
    assert_eq!(with_options.karana(), p.karana());

    let with_vara = panchanga_with_vara(&chart, Some(Vara::Thursday)).expect("panchanga vara");
    assert_eq!(with_vara.vara(), Some(Vara::Thursday));
    let without_vara = panchanga_with_vara(&chart, None).expect("panchanga no vara");
    assert_eq!(without_vara.vara(), None);

    // Нет Солнца/Луны -> понятная Input-ошибка.
    let no_sun = chart_from(0.0, &[(Body::Moon, 190.0)], VedicOptions::default());
    match panchanga(&no_sun) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => assert_eq!(field, "sun"),
        other => panic!("expected sun error, got {other:?}"),
    }
    let no_moon = chart_from(0.0, &[(Body::Sun, 10.0)], VedicOptions::default());
    match panchanga(&no_moon) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => assert_eq!(field, "moon"),
        other => panic!("expected moon error, got {other:?}"),
    }
}

#[test]
fn sudarshana_dasha_on_synthetic_chart() {
    // Лагна Овен (0°), Луна Рак (90°), Солнце Лев (120°).
    let chart = chart_from(
        0.0,
        &[(Body::Moon, 90.0), (Body::Sun, 120.0)],
        VedicOptions::default(),
    );
    let birth = chart.moment().utc();
    let options = SudarshanaDashaOptions::new();
    assert_eq!(options.year_length(), YearLength::FixedDays(365.25));
    assert_eq!(options.levels(), 3);
    assert_eq!(options.cycles(), 1);
    assert_eq!(options.anchor(), SudarshanaAnchor::AllThree);

    let dasha = sudarshana_dasha(&chart).expect("sudarshana dasha");
    assert_eq!(dasha.lagna_sign(), Sign::Aries);
    assert_eq!(dasha.moon_sign(), Sign::Cancer);
    assert_eq!(dasha.sun_sign(), Sign::Leo);
    assert_eq!(dasha.anchor(), birth);
    assert_eq!(dasha.effective_wheel(), None);
    assert!(dasha.checks().valid());
    assert_eq!(dasha.checks().root_count(), 12);
    assert_eq!(dasha.checks().period_count(), 1884);

    let roots = dasha.roots();
    assert_eq!(roots.len(), 12);
    for (index, root) in roots.iter().enumerate() {
        assert_eq!(root.level(), 1);
        assert_eq!(root.house().get(), u8::try_from(index).unwrap() + 1);
        assert_eq!(root.duration_days(), 365.25);
        assert_eq!(root.fraction(), 1.0 / 12.0);
        if index > 0 {
            assert_eq!(root.start(), roots[index - 1].end());
        }
        assert_eq!(root.children().len(), 12);
    }
    assert_eq!(roots[0].signs(), [Sign::Aries, Sign::Cancer, Sign::Leo]);
    assert_eq!(roots[1].signs(), [Sign::Taurus, Sign::Leo, Sign::Virgo]);
    assert_eq!(
        roots[11].signs(),
        [Sign::Pisces, Sign::Gemini, Sign::Cancer]
    );
    assert_eq!(roots[0].sign(), Sign::Aries);
    assert_eq!(
        roots[0].children()[0].house().get(),
        1,
        "первая антардаша — тот же дом"
    );
    assert_eq!(roots[0].children()[1].house().get(), 2);
    assert_eq!(roots[0].children()[11].children()[0].house().get(), 12);
    assert_close(roots[11].end().to_jd() - birth.to_jd(), 12.0 * 365.25);

    // Активная цепочка на рождение: MD/AD/PD дома 1.
    let active = dasha.active_periods_at(birth);
    assert_eq!(active.len(), 3);
    assert_eq!(active[0].house().get(), 1);
    assert_eq!(active[1].house().get(), 1);
    assert_eq!(active[2].house().get(), 1);
    assert_eq!(dasha.active_at(birth).len(), 3);

    // Точная граница года -> следующий MD (дом 2, знак Тельца).
    let boundary = JulianDate::<Utc>::from_jd(birth.to_jd() + 365.25).unwrap();
    let active = dasha.active_periods_at(boundary);
    assert_eq!(active[0].house().get(), 2);
    assert_eq!(active[0].sign(), Sign::Taurus);
    assert_eq!(active[1].house().get(), 2);

    // Середина второго месяца: MD дом 1, AD дом 3.
    let month_boundary = JulianDate::<Utc>::from_jd(birth.to_jd() + 365.25 / 12.0).unwrap();
    assert_eq!(dasha.active_periods_at(month_boundary)[1].house().get(), 2);
    assert!(
        dasha
            .active_periods_at(JulianDate::<Utc>::from_jd(birth.to_jd() - 1.0).unwrap())
            .is_empty()
    );

    // Опции: уровни, циклы, длина года, опора Лагны.
    let simple = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_cycles(2)
            .with_year_length(YearLength::FixedDays(360.0)),
    )
    .expect("sudarshana options");
    assert_eq!(simple.roots().len(), 24);
    assert_eq!(simple.roots()[12].house().get(), 1);
    assert_eq!(simple.roots()[12].signs(), simple.roots()[0].signs());
    assert_close(simple.total_root_days(), 24.0 * 360.0);
    assert!(simple.checks().valid());

    let lagna = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_anchor(SudarshanaAnchor::Lagna),
    )
    .expect("sudarshana lagna");
    assert_eq!(lagna.effective_wheel(), Some(SudarshanaWheel::Lagna));
    assert_eq!(lagna.roots()[0].wheel(), Some(SudarshanaWheel::Lagna));
    assert_eq!(lagna.roots()[1].sign(), Sign::Taurus);

    // Ошибки опций.
    match sudarshana_dasha_with_options(&chart, &SudarshanaDashaOptions::new().with_levels(0)) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => {
            assert_eq!(field, "sudarshana.levels");
        }
        other => panic!("expected levels error, got {other:?}"),
    }
    match sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new().with_year_length(YearLength::Tithi360),
    ) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => {
            assert_eq!(field, "year_length");
        }
        other => panic!("expected year_length error, got {other:?}"),
    }
}

#[test]
fn abhijit_boundaries_lord_and_twenty_eight_interval_coverage() {
    let scheme = NakshatraScheme::WithAbhijit;
    let start = 276.0 + 40.0 / 60.0;
    let end = 280.0 + 53.0 / 60.0 + 20.0 / 3600.0;
    let span = end - start;
    assert_close(ABHIJIT_START_DEGREES, start);
    assert_close(ABHIJIT_END_DEGREES, end);

    // 27-схема внутри дуги Абхиджит не изменилась.
    let p = nakshatra_position(longitude(start));
    assert_eq!(p.nakshatra(), Nakshatra::UttaraAshadha);
    assert_eq!(p.pada(), 4);
    assert_eq!(p.scheme(), NakshatraScheme::Nakshatra27);
    let p = nakshatra_position(longitude(280.0));
    assert_eq!(p.nakshatra(), Nakshatra::Shravana);
    assert_eq!(p.scheme(), NakshatraScheme::Nakshatra27);

    // Начало дуги — Абхиджит, пада 1; управителя Вимшоттари нет.
    let p = nakshatra_position_with_scheme(longitude(start), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Abhijit);
    assert_eq!(p.scheme(), scheme);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.pada_sign(), Sign::Pisces);
    assert_eq!(p.lord_opt(), None);
    assert_eq!(Nakshatra::Abhijit.lord_opt(), None);
    assert_close(p.fraction(), 0.0);
    assert_close(p.remaining_fraction(), 1.0);

    // Внутри дуги: пады 1..=4, доля относительно дуги Абхиджит.
    for pada_index in 0..4_u8 {
        let degrees = start + f64::from(pada_index) * (span / 4.0) + 1e-4;
        let p = nakshatra_position_with_scheme(longitude(degrees), scheme);
        assert_eq!(p.nakshatra(), Nakshatra::Abhijit);
        assert_eq!(p.pada(), pada_index + 1);
        assert_eq!(p.lord_opt(), None);
        assert_close(p.fraction(), (degrees - start) / span);
    }

    // Конец дуги (исключительная граница) — Шравана с управителем Moon.
    let p = nakshatra_position_with_scheme(longitude(end), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Shravana);
    assert_eq!(p.scheme(), scheme);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.lord_opt(), Some(NakshatraLord::Moon));
    assert_eq!(p.lord(), NakshatraLord::Moon);
    assert_close(p.degrees_into_nakshatra(), 0.0);
    assert_close(p.fraction(), 0.0);

    // Чуть до начала — Уттара-Ашадха в 28-схеме.
    let p = nakshatra_position_with_scheme(longitude(start - 1e-4), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::UttaraAshadha);
    assert_eq!(p.lord_opt(), Some(NakshatraLord::Sun));

    // 28 интервалов покрывают 0..360 без разрывов и перекрытий.
    let mut segments: Vec<(f64, f64, Nakshatra)> = Vec::new();
    for index in 0..=20_usize {
        let nakshatra = Nakshatra::ALL[index];
        let seg_start = nakshatra.start_degrees();
        let seg_end = if index == 20 {
            start
        } else {
            nakshatra.end_degrees()
        };
        segments.push((seg_start, seg_end, nakshatra));
    }
    segments.push((start, end, Nakshatra::Abhijit));
    segments.push((end, Nakshatra::Shravana.end_degrees(), Nakshatra::Shravana));
    for index in 22..27_usize {
        let nakshatra = Nakshatra::ALL[index];
        segments.push((
            nakshatra.start_degrees().max(end),
            nakshatra.end_degrees(),
            nakshatra,
        ));
    }
    assert_eq!(segments.len(), 28);

    let mut previous_end = 0.0;
    for (seg_start, seg_end, expected) in &segments {
        assert_close(*seg_start, previous_end);
        assert!(*seg_end > *seg_start);
        previous_end = *seg_end;
        let mid = (*seg_start + *seg_end) / 2.0;
        let p = nakshatra_position_with_scheme(longitude(mid), scheme);
        assert_eq!(p.nakshatra(), *expected, "segment [{seg_start}, {seg_end})");
    }
    assert_close(previous_end, 360.0);

    // Даша на карте с 28-схемой всё равно использует 27-схему: Луна 280° —
    // Абхиджит в карте, но Шравана (управитель Moon) в Вимшоттари.
    let chart_28 = chart_from(
        0.0,
        &[(Body::Moon, 280.0), (Body::Sun, 10.0)],
        VedicOptions::new().with_nakshatra(NakshatraScheme::WithAbhijit),
    );
    assert_eq!(
        chart_28.moon().unwrap().nakshatra().nakshatra(),
        Nakshatra::Abhijit
    );
    let chart_27 = chart_from(
        0.0,
        &[(Body::Moon, 280.0), (Body::Sun, 10.0)],
        VedicOptions::default(),
    );
    let dasha_28 = vimshottari_dasha(&chart_28, &VimshottariOptions::new()).expect("dasha 28");
    let dasha_27 = vimshottari_dasha(&chart_27, &VimshottariOptions::new()).expect("dasha 27");
    assert_eq!(dasha_28, dasha_27);
    assert_eq!(dasha_28.roots()[0].lord().graha(), Some(Graha::Moon));
}

#[cfg(feature = "serde")]
#[test]
fn serde_roundtrip_for_extras() {
    fn roundtrip<T>(value: &T)
    where
        T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let json = serde_json::to_value(value).expect("serialize");
        let back: T = serde_json::from_value(json).expect("deserialize");
        assert_eq!(&back, value);
    }

    // Панчанга.
    let chart = chart_from(
        0.0,
        &[(Body::Sun, 10.0), (Body::Moon, 190.0)],
        VedicOptions::default(),
    );
    let p = panchanga(&chart).expect("panchanga");
    roundtrip(&p);
    let p_vara = panchanga_with_vara(&chart, Some(Vara::Wednesday)).expect("panchanga vara");
    roundtrip(&p_vara);
    roundtrip(&Tithi::from_index(16).unwrap());
    roundtrip(&Paksha::Krishna);
    roundtrip(&Yoga::Siddhi);
    roundtrip(&Karana::Balava);
    roundtrip(&PanchangaOptions::new().with_vara(Some(Vara::Monday)));

    // Сударшана-даша.
    let dasha_chart = chart_from(
        0.0,
        &[(Body::Moon, 90.0), (Body::Sun, 120.0)],
        VedicOptions::default(),
    );
    let dasha = sudarshana_dasha(&dasha_chart).expect("sudarshana dasha");
    roundtrip(&dasha);
    let options = SudarshanaDashaOptions::new()
        .with_levels(2)
        .with_cycles(1)
        .with_anchor(SudarshanaAnchor::Lagna);
    roundtrip(&options);
    let short = sudarshana_dasha_with_options(&dasha_chart, &options).expect("short dasha");
    roundtrip(&short);
    roundtrip(&SudarshanaAnchor::StrongestOfThree);

    // Абхиджит и 28-схема.
    roundtrip(&Nakshatra::Abhijit);
    roundtrip(&NakshatraScheme::WithAbhijit);
    let with_abhijit =
        nakshatra_position_with_scheme(longitude(278.0), NakshatraScheme::WithAbhijit);
    assert_eq!(with_abhijit.nakshatra(), Nakshatra::Abhijit);
    roundtrip(&with_abhijit);
    let plain = nakshatra_position(longitude(123.456));
    roundtrip(&plain);

    // Негативные JSON-кейсы.
    let mut value = serde_json::to_value(with_abhijit).unwrap();
    value["scheme"] = serde_json::json!("Nakshatra27");
    assert!(serde_json::from_value::<NakshatraPosition>(value).is_err());

    let mut value = serde_json::to_value(p).unwrap();
    value["tithi"] = serde_json::json!(0);
    assert!(serde_json::from_value::<Panchanga>(value).is_err());

    let mut value = serde_json::to_value(dasha).unwrap();
    value["checks"]["valid"] = serde_json::json!(false);
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());
}

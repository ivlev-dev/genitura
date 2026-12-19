//! Тесты переменной длины даша-года (`YearLength::{SolarReturn,
//! SolarLongitude360, Tithi360}`) через синтетический провайдер долгот
//! и `VariableYearCalendar`.

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError, Node, Sign};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    CharaDashaOptions, DashaOptions, DashaSystem, Graha, SolarYearFrame, SolarYearMode,
    SudarshanaDashaOptions, VariableYearCalendar, VedicChart, VedicOptions, YearLength,
    YearLongitudeProvider, arudha_padas_from_graha_signs, chara_dasha_with_calendar,
    sudarshana_dasha_with_calendar, vimshottari_dasha, vimshottari_dasha_with_calendar,
    yogini_dasha_with_calendar,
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

/// Луна в 0° Овна (начало Ашвини, первый MD — Кету на полные 7 лет).
fn chart_with_planets(include_all_grahas: bool) -> VedicChart {
    let mut placements = vec![
        (ChartPoint::Body(Body::Moon), longitude(0.0)),
        (ChartPoint::Body(Body::Sun), longitude(10.0)),
    ];
    if include_all_grahas {
        for (graha, degrees) in [
            (Graha::Mars, 40.0),
            (Graha::Mercury, 70.0),
            (Graha::Jupiter, 100.0),
            (Graha::Venus, 130.0),
            (Graha::Saturn, 160.0),
            (Graha::Rahu, 190.0),
            (Graha::Ketu, 10.0),
        ] {
            placements.push((point_for(graha), longitude(degrees)));
        }
    }
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(0.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

#[derive(Clone, Copy)]
struct Provider {
    sun_rate: f64,
    moon_rate: f64,
    sun_amp: f64,
    moon_amp: f64,
}

impl Provider {
    fn linear(sun_year_days: f64) -> Self {
        Self {
            sun_rate: 360.0 / sun_year_days,
            moon_rate: 13.176_396,
            sun_amp: 0.0,
            moon_amp: 0.0,
        }
    }

    fn perturbed() -> Self {
        Self {
            sun_rate: 360.0 / 365.242_2,
            moon_rate: 13.176_396,
            sun_amp: 1.5,
            moon_amp: 5.0,
        }
    }
}

impl YearLongitudeProvider for Provider {
    fn tropical_longitude(&self, jd_utc: f64, body: Body) -> Result<f64, Error> {
        let t = jd_utc - 2_451_545.0;
        let value = match body {
            Body::Sun => {
                self.sun_rate * t + self.sun_amp * (std::f64::consts::TAU * t / 365.242_2).sin()
            }
            Body::Moon => {
                self.moon_rate * t + self.moon_amp * (std::f64::consts::TAU * t / 27.321_66).sin()
            }
            _ => {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "test.provider",
                    message: "only Sun and Moon are supported",
                }));
            }
        };
        Ok(value.rem_euclid(360.0))
    }
}

fn assert_close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b} (tol {tolerance})");
}

fn assert_year_length_error(error: Error) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "year_length");
        }
        other => panic!("expected year_length error, got {other:?}"),
    }
}

#[test]
fn solar_longitude360_linear_boundaries_and_trees() {
    let chart = chart_with_planets(true);
    let anchor = chart.moment().utc();
    let provider = Provider::linear(366.0);
    let model = YearLength::SolarLongitude360;
    let calendar = VariableYearCalendar::from_provider(&chart, &provider, model).expect("calendar");

    // Границы: ровно 366 суток, вперёд и назад.
    use genitura_vedic::YearArithmetic;
    let year1 = calendar.year_start(anchor, 1).unwrap();
    let year2 = calendar.year_start(anchor, 2).unwrap();
    let year_minus1 = calendar.year_start(anchor, -1).unwrap();
    assert_close(year1 - anchor.to_jd(), 366.0, 1e-6);
    assert_close(year2 - year1, 366.0, 1e-6);
    assert_close(anchor.to_jd() - year_minus1, 366.0, 1e-6);
    let half = calendar
        .instant_at(anchor, 1.5)
        .expect("fractional instant");
    assert_close(half.to_jd() - year1, 183.0, 1e-6);
    let backward = calendar
        .instant_at(anchor, -0.25)
        .expect("negative instant");
    assert_close(anchor.to_jd() - backward.to_jd(), 91.5, 1e-6);

    // Без календаря переменная модель даёт явную ошибку.
    let options = DashaOptions::default()
        .with_year_length(model)
        .with_vimshottari(
            genitura_vedic::VimshottariOptions::new()
                .with_levels(2)
                .with_year_length(model),
        )
        .with_yogini(
            genitura_vedic::YoginiOptions::new()
                .with_levels(2)
                .with_year_length(model),
        );
    let error = vimshottari_dasha(&chart, &options.vimshottari()).expect_err("needs calendar");
    assert_year_length_error(error);

    // Вимшоттари: все 120 лет по 366 суток, дети покрывают родителя.
    let tree = vimshottari_dasha_with_calendar(&chart, &options.vimshottari(), &calendar)
        .expect("vimshottari solar360");
    assert_eq!(tree.system(), DashaSystem::Vimshottari);
    assert!(tree.checks().valid(), "{:?}", tree.checks());
    assert_close(tree.year_days(), 366.0, 1e-6);
    assert_eq!(tree.roots().len(), 9);
    assert_close(tree.roots()[0].start().to_jd(), anchor.to_jd(), 1e-9);
    assert_close(tree.roots()[0].duration_days(), 7.0 * 366.0, 1e-5);
    assert_close(tree.roots()[1].duration_days(), 20.0 * 366.0, 1e-5);
    assert_close(
        tree.roots()[8].end().to_jd(),
        anchor.to_jd() + 120.0 * 366.0,
        1e-5,
    );
    assert_eq!(
        tree.active_periods_at(tree.roots()[1].start())[0].lord(),
        tree.roots()[1].lord()
    );

    // DashaOptions-обёртка даёт то же дерево.
    let via_options = options
        .vimshottari_dasha_with_calendar(&chart, &calendar)
        .expect("options calendar");
    assert_eq!(via_options, tree);

    // Йогини: цикл 36 лет по 366 суток.
    let yogini =
        yogini_dasha_with_calendar(&chart, &options.yogini(), &calendar).expect("yogini solar360");
    assert!(yogini.checks().valid(), "{:?}", yogini.checks());
    assert_close(yogini.year_days(), 366.0, 1e-6);
    assert_close(
        yogini.roots().last().unwrap().end().to_jd(),
        anchor.to_jd() + 36.0 * 366.0,
        1e-5,
    );

    // Чара: сумма всех 12 длительностей кальпы по 366 суток.
    let chara_options = CharaDashaOptions::new()
        .with_levels(2)
        .with_year_length(model);
    let chara =
        chara_dasha_with_calendar(&chart, &chara_options, &calendar).expect("chara solar360");
    assert!(chara.checks().valid(), "{:?}", chara.checks());
    let total_years: f64 = chara
        .roots()
        .iter()
        .map(|root| root.duration_days() / 366.0)
        .sum();
    assert_close(total_years, total_years.round(), 1e-5);
    assert_close(chara.total_root_days(), total_years * 366.0, 1e-5);
    assert_eq!(chara.roots().len(), 12);

    // Сударшана: 12 домов-лет по 366 суток.
    let sudarshana_options = SudarshanaDashaOptions::new()
        .with_levels(1)
        .with_year_length(model);
    let sd = sudarshana_dasha_with_calendar(&chart, &sudarshana_options, &calendar)
        .expect("sudarshana solar360");
    assert!(sd.checks().valid(), "{:?}", sd.checks());
    assert_close(sd.year_days(), 366.0, 1e-6);
    assert_close(sd.roots()[0].duration_days(), 366.0, 1e-6);
    assert_close(
        sd.roots()[11].end().to_jd(),
        anchor.to_jd() + 12.0 * 366.0,
        1e-5,
    );
}

#[test]
fn solar_return_mean_true_and_sidereal_boundaries() {
    let chart = chart_with_planets(false);
    let anchor = chart.moment().utc();

    // Истинный тропический возврат с линейным провайдером: 365.25 суток.
    let provider = Provider::linear(365.25);
    for (frame, mode) in [
        (SolarYearFrame::Tropical, SolarYearMode::True),
        (SolarYearFrame::Sidereal, SolarYearMode::True),
    ] {
        let model = YearLength::SolarReturn {
            frame,
            mean_or_true: mode,
        };
        let calendar =
            VariableYearCalendar::from_provider(&chart, &provider, model).expect("calendar");
        use genitura_vedic::YearArithmetic;
        let len = calendar.year_start(anchor, 1).unwrap() - anchor.to_jd();
        assert_close(len, 365.25, 1e-6);
    }

    // Mean: аналитическая средняя долгота (Meeus 25.2), без провайдера.
    let mean_model = YearLength::SolarReturn {
        frame: SolarYearFrame::Tropical,
        mean_or_true: SolarYearMode::Mean,
    };
    let failing_provider = Provider {
        sun_rate: f64::NAN,
        ..Provider::linear(365.25)
    };
    let mean_calendar = VariableYearCalendar::from_provider(&chart, &failing_provider, mean_model)
        .expect("mean calendar");
    use genitura_vedic::YearArithmetic;
    let mean_len = mean_calendar.year_start(anchor, 1).unwrap() - anchor.to_jd();
    assert_close(mean_len, 365.242_2, 0.01);
    assert!((mean_len - 365.25).abs() > 1e-4);
}

#[test]
fn tithi360_synthetic_perturbed_calendar_and_serde() {
    let chart = chart_with_planets(true);
    let anchor = chart.moment().utc();
    let provider = Provider::perturbed();
    let model = YearLength::Tithi360;
    let calendar = VariableYearCalendar::from_provider(&chart, &provider, model).expect("calendar");
    use genitura_vedic::YearArithmetic;

    let year1 = calendar.year_start(anchor, 1).unwrap() - anchor.to_jd();
    let year2 = calendar.year_start(anchor, 2).unwrap() - calendar.year_start(anchor, 1).unwrap();
    // 360 титхи ≈ 12 синодических месяцев ≈ 354.37 суток, не 365.25.
    assert!((year1 - 354.37).abs() < 3.0, "year1 = {year1}");
    assert!((year2 - 354.37).abs() < 3.0, "year2 = {year2}");
    assert!(
        (year1 - year2).abs() > 1e-3,
        "perturbed tithi years must differ: {year1} vs {year2}"
    );
    assert!((year1 - 365.25).abs() > 5.0);
    let year_minus1 = anchor.to_jd() - calendar.year_start(anchor, -1).unwrap();
    assert!((year_minus1 - 354.37).abs() < 3.0);

    let options = genitura_vedic::VimshottariOptions::new()
        .with_levels(2)
        .with_cycles(2)
        .with_year_length(model);
    let tree =
        vimshottari_dasha_with_calendar(&chart, &options, &calendar).expect("vimshottari tithi360");
    assert!(tree.checks().valid(), "{:?}", tree.checks());
    assert_eq!(tree.roots().len(), 18);
    let nominal_span = calendar.year_start(anchor, 240).unwrap() - anchor.to_jd();
    assert_close(tree.total_root_days(), nominal_span, 1e-4);
    assert_close(tree.year_days(), nominal_span / 240.0, 1e-6);
    assert_close(tree.total_root_days(), nominal_span, 1e-4);
    // Границы первых 7 лет Кету = 7 годовых интервалов календаря.
    let ketu_end = calendar.year_start(anchor, 7).unwrap();
    assert_close(tree.roots()[0].end().to_jd(), ketu_end, 1e-7);
    // Активность на границе принадлежит следующему периоду.
    let active = tree.active_periods_at(tree.roots()[0].end());
    assert_eq!(active[0].lord(), tree.roots()[1].lord());
    // Доли корней — доли фактической длительности цикла.
    let cycle1_days: f64 = tree.roots()[..9]
        .iter()
        .map(|root| root.duration_days())
        .sum();
    let fraction_sum: f64 = tree.roots()[..9].iter().map(|root| root.fraction()).sum();
    assert_close(fraction_sum, 1.0, 1e-9);
    for root in &tree.roots()[..9] {
        assert_close(root.duration_days(), cycle1_days * root.fraction(), 1e-5);
    }

    // Календарь с другой моделью отклоняется.
    let mismatch =
        VariableYearCalendar::from_provider(&chart, &provider, YearLength::SolarLongitude360)
            .expect("solar calendar");
    let error =
        vimshottari_dasha_with_calendar(&chart, &options, &mismatch).expect_err("model mismatch");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "dasha.year_calendar");
        }
        other => panic!("expected year_calendar error, got {other:?}"),
    }

    // FixedDays календарь не принимает.
    let fixed_error =
        VariableYearCalendar::from_provider(&chart, &provider, YearLength::FixedDays(365.25))
            .expect_err("fixed model rejected");
    assert_year_length_error(fixed_error);

    // Через Sudarshana и Йогини переменный Tithi360 тоже проверяем.
    let sudarshana_options = SudarshanaDashaOptions::new()
        .with_levels(2)
        .with_year_length(model);
    let sd = sudarshana_dasha_with_calendar(&chart, &sudarshana_options, &calendar)
        .expect("sudarshana tithi360");
    assert!(sd.checks().valid(), "{:?}", sd.checks());
    let span12 = calendar.year_start(anchor, 12).unwrap() - anchor.to_jd();
    assert_close(sd.checks().root_total_days(), span12, 1e-4);
    assert_close(sd.year_days(), span12 / 12.0, 1e-6);

    #[cfg(feature = "serde")]
    {
        let json = serde_json::to_string(&tree).expect("serialize variable tree");
        let back: genitura_vedic::DashaTree =
            serde_json::from_str(&json).expect("deserialize variable tree");
        assert_eq!(back, tree);
        let sd_json = serde_json::to_string(&sd).expect("serialize variable sudarshana");
        let sd_back: genitura_vedic::SudarshanaDasha =
            serde_json::from_str(&sd_json).expect("deserialize variable sudarshana");
        assert_eq!(sd_back, sd);
        // Fixed-дерево по-прежнему без дополнительных полей.
        let fixed_tree = vimshottari_dasha(
            &chart,
            &genitura_vedic::VimshottariOptions::new().with_levels(1),
        )
        .expect("fixed tree");
        let fixed_json = serde_json::to_value(&fixed_tree).expect("fixed json");
        assert!(fixed_json.get("cycle_durations_days").is_none());
    }
}

#[test]
fn exact_arudha_matches_sign_algorithm_at_sign_starts() {
    let graha_signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Aries),
        (Graha::Mercury, Sign::Pisces),
        (Graha::Venus, Sign::Aries),
        (Graha::Mars, Sign::Aries),
        (Graha::Jupiter, Sign::Aries),
        (Graha::Saturn, Sign::Aries),
        (Graha::Rahu, Sign::Aries),
        (Graha::Ketu, Sign::Aries),
    ];
    let options = genitura_vedic::ArudhaOptions::new()
        .with_co_lord_policy(genitura_vedic::CoLordPolicy::PrimaryOnly);
    let sign_padas =
        arudha_padas_from_graha_signs(Sign::Virgo, &graha_signs, &options).expect("sign padas");

    // Долготы в начале знаков: точный алгоритм совпадает со знаковым.
    let lagna = longitude(150.0); // 0° Девы
    let longitudes: Vec<(Graha, EclipticLongitude)> = graha_signs
        .iter()
        .map(|&(graha, sign)| (graha, longitude(f64::from(u8::from(sign)) * 30.0)))
        .collect();
    let exact_options = options.with_mode(genitura_vedic::ArudhaMode::ExactLongitude);
    let exact = genitura_vedic::arudha_longitude_padas_from_graha_longitudes(
        lagna,
        &longitudes,
        exact_options,
    )
    .expect("exact padas");
    assert_eq!(exact.signs(), sign_padas.signs());
    for (house, pada_longitude) in exact.iter() {
        assert_eq!(pada_longitude.degrees() % 30.0, 0.0, "house {house:?}");
    }
    assert_eq!(exact.co_lord_used(), sign_padas.co_lord_used());

    // Тот же расчёт через карту и через arudha_padas с ExactLongitude.
    let mut placements = Vec::new();
    for &(graha, sign) in &graha_signs {
        let body_point = match graha {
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
        };
        placements.push((body_point, longitude(f64::from(u8::from(sign)) * 30.0)));
    }
    let chart = VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        lagna,
        &placements,
        VedicOptions::default(),
    )
    .expect("chart");
    let via_chart =
        genitura_vedic::arudha_longitude_padas(&chart, &exact_options).expect("chart exact");
    assert_eq!(via_chart, exact);
    let signs_only = arudha_padas_from_graha_signs(Sign::Virgo, &graha_signs, &exact_options)
        .expect_err("sign-only exact rejected");
    match signs_only {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "arudha.mode");
        }
        other => panic!("expected arudha.mode error, got {other:?}"),
    }
    let card_padas = genitura_vedic::arudha_padas(&chart, &exact_options).expect("arudha_padas");
    assert_eq!(card_padas.signs(), exact.signs());
}

#[test]
fn exact_arudha_mid_sign_degrees_and_exception() {
    // Лагна 0° Овна; управитель Марс в 0° Овна (в доме).
    let lagna = longitude(0.0);
    let graha_longitudes = [
        (Graha::Mars, longitude(0.0)),
        (Graha::Sun, longitude(30.0)),
        (Graha::Moon, longitude(60.0)),
        (Graha::Mercury, longitude(90.0)),
        (Graha::Jupiter, longitude(120.0)),
        (Graha::Venus, longitude(150.0)),
        (Graha::Saturn, longitude(180.0)),
        (Graha::Rahu, longitude(210.0)),
        (Graha::Ketu, longitude(240.0)),
    ];
    let options = genitura_vedic::ArudhaOptions::new()
        .with_mode(genitura_vedic::ArudhaMode::ExactLongitude)
        .with_co_lord_policy(genitura_vedic::CoLordPolicy::PrimaryOnly);
    let padas = genitura_vedic::arudha_longitude_padas_from_graha_longitudes(
        lagna,
        &graha_longitudes,
        options,
    )
    .expect("exact padas");
    // A1: P = 2*0 - 0 = 0° попадает в знак A (Овен) -> +270° = 270°
    // (10-й знак от Овна, Козерог, 0°).
    assert_close(
        padas
            .get(genitura_core::HouseNumber::new(1).unwrap())
            .degrees(),
        270.0,
        1e-9,
    );
    // Без исключения остаётся 0°.
    let no_exception = genitura_vedic::arudha_longitude_padas_from_graha_longitudes(
        lagna,
        &graha_longitudes,
        options.with_exception(false),
    )
    .expect("no exception");
    assert_close(
        no_exception
            .get(genitura_core::HouseNumber::new(1).unwrap())
            .degrees(),
        0.0,
        1e-9,
    );

    // Точная пада с ненулевым градусом: Лагна 15° Овна, Марс 10° Овна.
    // A1 = 15°; P = 2*10 - 15 = 5° Овна -> знак A (Овен) => +270 = 275°.
    let lagna_mid = longitude(15.0);
    let mut mid_longitudes = graha_longitudes;
    mid_longitudes[0] = (Graha::Mars, longitude(10.0));
    let mid = genitura_vedic::arudha_longitude_padas_from_graha_longitudes(
        lagna_mid,
        &mid_longitudes,
        options,
    )
    .expect("mid padas");
    assert_close(
        mid.get(genitura_core::HouseNumber::new(1).unwrap())
            .degrees(),
        275.0,
        1e-9,
    );

    // Без исключения: P=5° -> 5° Овна, знак Aries.
    let mid_no_exc = genitura_vedic::arudha_longitude_padas_from_graha_longitudes(
        lagna_mid,
        &mid_longitudes,
        options.with_exception(false),
    )
    .expect("mid no exception");
    assert_close(
        mid_no_exc
            .get(genitura_core::HouseNumber::new(1).unwrap())
            .degrees(),
        5.0,
        1e-9,
    );
    assert_eq!(
        mid_no_exc.sign(genitura_core::HouseNumber::new(1).unwrap()),
        Sign::Aries
    );

    // Дупликаты долгот отклоняются.
    let duplicate_error = genitura_vedic::arudha_longitude_padas_from_graha_longitudes(
        lagna,
        &[(Graha::Sun, longitude(1.0)), (Graha::Sun, longitude(2.0))],
        options,
    )
    .expect_err("duplicate");
    match duplicate_error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "arudha.graha_longitudes");
        }
        other => panic!("expected duplicate error, got {other:?}"),
    }

    #[cfg(feature = "serde")]
    {
        let json = serde_json::to_string(&padas).expect("serialize exact padas");
        let back: genitura_vedic::ArudhaLongitudePadas =
            serde_json::from_str(&json).expect("deserialize exact padas");
        assert_eq!(back, padas);
        let mut value = serde_json::to_value(padas).unwrap();
        value["co_lord_used"][7] = serde_json::json!(null);
        assert!(serde_json::from_value::<genitura_vedic::ArudhaLongitudePadas>(value).is_err());
    }
}

//! Интеграционные тесты 28-накшатровой схемы с Абхиджит (`vedic.md` §1.2).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Sign};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::chart::{VedicChart, VedicOptions};
use genitura_vedic::{
    ABHIJIT_END_DEGREES, ABHIJIT_SPAN_DEGREES, ABHIJIT_START_DEGREES, NAKSHATRA_COUNT, Nakshatra,
    NakshatraLord, NakshatraScheme, VimshottariOptions, VimshottariSeed, YoginiOptions,
    abhijit_span, nakshatra_position, nakshatra_position_with_scheme, vimshottari_dasha,
    yogini_dasha,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn chart_with_moon(moon: f64, options: VedicOptions) -> VedicChart {
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(0.0),
        &[(ChartPoint::Body(Body::Moon), longitude(moon))],
        options,
    )
    .expect("synthetic chart")
}

fn dms(degrees: f64, minutes: f64, seconds: f64) -> f64 {
    degrees + minutes / 60.0 + seconds / 3600.0
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

#[test]
fn abhijit_span_constants_and_nakshatra_metadata() {
    let expected_start = dms(276.0, 40.0, 0.0);
    let expected_end = dms(280.0, 53.0, 20.0);
    assert_close(ABHIJIT_START_DEGREES, expected_start);
    assert_close(ABHIJIT_END_DEGREES, expected_end);
    assert_close(ABHIJIT_SPAN_DEGREES, dms(4.0, 13.0, 20.0));
    assert_close(ABHIJIT_START_DEGREES, 276.0 + 40.0 / 60.0);
    assert_close(ABHIJIT_END_DEGREES, 280.0 + 53.0 / 60.0 + 20.0 / 3600.0);
    let (start, end) = abhijit_span();
    assert_eq!(start, ABHIJIT_START_DEGREES);
    assert_eq!(end, ABHIJIT_END_DEGREES);

    assert_eq!(NAKSHATRA_COUNT, 27);
    assert_eq!(Nakshatra::ALL.len(), 27);
    assert_eq!(Nakshatra::ALL_28.len(), 28);
    assert_eq!(Nakshatra::ALL_28[27], Nakshatra::Abhijit);
    assert_eq!(Nakshatra::Abhijit.name(), "Abhijit");
    assert_eq!(Nakshatra::Abhijit.index(), 27);
    assert_eq!(Nakshatra::Abhijit.number(), 28);
    assert!(Nakshatra::Abhijit.is_abhijit());
    assert!(!Nakshatra::Revati.is_abhijit());
    assert_eq!(Nakshatra::from_index(27), Some(Nakshatra::Abhijit));
    assert_eq!(Nakshatra::from_number(28), Some(Nakshatra::Abhijit));
    assert_eq!(Nakshatra::from_index(28), None);
    assert_eq!(Nakshatra::from_number(29), None);
    assert_eq!(Nakshatra::from_number(27), Some(Nakshatra::Revati));
    // У Абхиджит нет управителя Вимшоттари (в документе «—»).
    assert_eq!(Nakshatra::Abhijit.lord_opt(), None);
    assert_eq!(Nakshatra::Revati.lord_opt(), Some(NakshatraLord::Mercury));
    assert_close(Nakshatra::Abhijit.start_degrees(), ABHIJIT_START_DEGREES);
    assert_close(Nakshatra::Abhijit.end_degrees(), ABHIJIT_END_DEGREES);
    assert_close(
        Nakshatra::Abhijit.start_degrees_in_scheme(NakshatraScheme::WithAbhijit),
        ABHIJIT_START_DEGREES,
    );
    assert_close(
        Nakshatra::Abhijit.end_degrees_in_scheme(NakshatraScheme::WithAbhijit),
        ABHIJIT_END_DEGREES,
    );
    assert_close(
        Nakshatra::UttaraAshadha.end_degrees_in_scheme(NakshatraScheme::WithAbhijit),
        ABHIJIT_START_DEGREES,
    );
    assert_close(
        Nakshatra::Shravana.start_degrees_in_scheme(NakshatraScheme::WithAbhijit),
        ABHIJIT_END_DEGREES,
    );

    assert_eq!(NakshatraScheme::default(), NakshatraScheme::Nakshatra27);
    assert_eq!(NakshatraScheme::Nakshatra27.count(), 27);
    assert_eq!(NakshatraScheme::WithAbhijit.count(), 28);
    assert_eq!(NakshatraScheme::Nakshatra27.name(), "Nakshatra27");
    assert_eq!(NakshatraScheme::WithAbhijit.name(), "WithAbhijit");
}

#[test]
fn twenty_seven_scheme_is_unchanged_inside_abhijit_arc() {
    let start = ABHIJIT_START_DEGREES;
    let mid = 280.0;
    let end = ABHIJIT_END_DEGREES;

    // 276°40′ в 27-схеме — Уттара-Ашадха, пада 4 (Рыбы).
    let p = nakshatra_position(longitude(start));
    assert_eq!(p.nakshatra(), Nakshatra::UttaraAshadha);
    assert_eq!(p.pada(), 4);
    assert_eq!(p.pada_sign(), Sign::Pisces);
    assert_eq!(p.scheme(), NakshatraScheme::Nakshatra27);
    assert_eq!(p.lord(), NakshatraLord::Sun);
    assert_close(p.degrees_into_nakshatra(), 10.0);
    assert_close(p.fraction(), 0.75);

    // 280° в 27-схеме — Шравана, пада 1 (Овен).
    let p = nakshatra_position(longitude(mid));
    assert_eq!(p.nakshatra(), Nakshatra::Shravana);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.pada_sign(), Sign::Aries);
    assert_eq!(p.lord(), NakshatraLord::Moon);
    assert_close(p.degrees_into_nakshatra(), 0.0);
    assert_close(p.fraction(), 0.0);
    assert_close(p.remaining_fraction(), 1.0);

    // 280°53′20″ в 27-схеме — всё ещё Шравана, пада 1.
    let p = nakshatra_position(longitude(end));
    assert_eq!(p.nakshatra(), Nakshatra::Shravana);
    assert_eq!(p.pada(), 1);
    assert_close(p.degrees_into_nakshatra(), end - 280.0);

    // Явная 27-схема совпадает с дефолтной в этой дуге.
    assert_eq!(
        nakshatra_position_with_scheme(longitude(mid), NakshatraScheme::Nakshatra27),
        nakshatra_position(longitude(mid))
    );
}

#[test]
fn with_abhijit_boundaries_and_padas() {
    let scheme = NakshatraScheme::WithAbhijit;
    let start = ABHIJIT_START_DEGREES;
    let end = ABHIJIT_END_DEGREES;
    let span = ABHIJIT_SPAN_DEGREES;

    // Чуть до начала — Уттара-Ашадха (пада 3, Водолей), не Абхиджит.
    let p = nakshatra_position_with_scheme(longitude(start - 1e-6), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::UttaraAshadha);
    assert_eq!(p.pada(), 3);
    assert_eq!(p.pada_sign(), Sign::Aquarius);
    assert_eq!(p.scheme(), scheme);
    assert_eq!(p.lord_opt(), Some(NakshatraLord::Sun));
    assert_close(
        p.degrees_into_nakshatra(),
        (start - 1e-6) - Nakshatra::UttaraAshadha.start_degrees_28(),
    );

    // Точное начало дуги 276°40′ — Абхиджит, пада 1.
    let p = nakshatra_position_with_scheme(longitude(start), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Abhijit);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.pada_index(), 0);
    // Знак пады — D9-знак фактической долготы (абсолютная пада 83 -> Рыбы).
    assert_eq!(p.pada_sign(), Sign::Pisces);
    assert_eq!(p.scheme(), scheme);
    assert_eq!(p.lord_opt(), None);
    assert_eq!(p.lord(), NakshatraLord::Sun);
    assert_close(p.degrees_into_nakshatra(), 0.0);
    assert_close(p.fraction(), 0.0);
    assert_close(p.remaining_fraction(), 1.0);

    // Допуск на границе: значение на 1e-13 ниже начала относится к Абхиджит.
    let p = nakshatra_position_with_scheme(longitude(start - 1e-13), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Abhijit);
    assert_close(p.fraction(), 0.0);

    // Четверти дуги Абхиджит: пады 1..=4.
    for pada_index in 0..4_u8 {
        let degrees = start + f64::from(pada_index) * (span / 4.0) + 1e-4;
        let p = nakshatra_position_with_scheme(longitude(degrees), scheme);
        assert_eq!(p.nakshatra(), Nakshatra::Abhijit, "pada {pada_index}");
        assert_eq!(p.pada(), pada_index + 1, "pada {pada_index}");
        assert_close(p.degrees_into_nakshatra(), degrees - start);
        assert_close(p.fraction(), (degrees - start) / span);
        assert_close(p.remaining_fraction(), 1.0 - p.fraction());
    }

    // 280° внутри Абхиджит: совместимый управитель 27-схемы — Moon
    // (Шравана), но lord_opt всё равно None.
    let p = nakshatra_position_with_scheme(longitude(280.0), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Abhijit);
    assert_eq!(p.lord_opt(), None);
    assert_eq!(p.lord(), NakshatraLord::Moon);

    // Конец дуги 280°53′20″ (исключительная граница) — Шравана.
    let p = nakshatra_position_with_scheme(longitude(end), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Shravana);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.pada_sign(), Sign::Aries);
    assert_eq!(p.scheme(), scheme);
    assert_eq!(p.lord_opt(), Some(NakshatraLord::Moon));
    assert_eq!(p.lord(), NakshatraLord::Moon);
    assert_close(p.degrees_into_nakshatra(), 0.0);
    assert_close(p.fraction(), 0.0);
    assert_close(p.remaining_fraction(), 1.0);

    // Чуть ниже конца — ещё Абхиджит (последняя пада).
    let p = nakshatra_position_with_scheme(longitude(end - 1e-6), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Abhijit);
    assert_eq!(p.pada(), 4);
    assert_eq!(p.lord_opt(), None);

    // Чуть выше конца — Шравана с ненулевой долей.
    let p = nakshatra_position_with_scheme(longitude(end + 1e-4), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::Shravana);
    assert_close(p.degrees_into_nakshatra(), 1e-4);
    assert_close(
        p.fraction(),
        1e-4 / (Nakshatra::Shravana.end_degrees() - end),
    );

    // В укороченной Уттара-Ашадхе (28-схема) пада 4 недостижима:
    // последний участок до 276°40′ — пада 3.
    let p = nakshatra_position_with_scheme(longitude(start - 1e-4), scheme);
    assert_eq!(p.nakshatra(), Nakshatra::UttaraAshadha);
    assert_eq!(p.pada(), 3);
    assert_eq!(p.pada_sign(), Sign::Aquarius);
    assert_close(
        p.fraction(),
        ((start - 1e-4) - Nakshatra::UttaraAshadha.start_degrees()) / 10.0,
    );
}

#[test]
fn twenty_eight_scheme_covers_zodiac_without_gaps() {
    let scheme = NakshatraScheme::WithAbhijit;
    let start_u = Nakshatra::UttaraAshadha.start_degrees(); // 266°40′
    let start_a = ABHIJIT_START_DEGREES; // 276°40′
    let end_a = ABHIJIT_END_DEGREES; // 280°53′20″
    let start_s = Nakshatra::Shravana.start_degrees(); // 280°
    let end_s = Nakshatra::Shravana.end_degrees(); // 293°20′
    assert!(start_u < start_a && start_a < start_s && start_s < end_a && end_a < end_s);

    // Полный список 28 границ/интервалов в координатном порядке.
    let mut segments: Vec<(f64, f64, Nakshatra)> = Vec::new();
    for index in 0..=20_usize {
        let nakshatra = Nakshatra::ALL[index];
        let seg_start = nakshatra.start_degrees();
        let seg_end = if index == 20 {
            start_a
        } else {
            nakshatra.end_degrees()
        };
        segments.push((seg_start, seg_end, nakshatra));
    }
    segments.push((start_a, end_a, Nakshatra::Abhijit));
    segments.push((end_a, end_s, Nakshatra::Shravana));
    for index in 22..27_usize {
        let nakshatra = Nakshatra::ALL[index];
        segments.push((
            nakshatra.start_degrees(),
            nakshatra.end_degrees(),
            nakshatra,
        ));
    }
    assert_eq!(segments.len(), 28);

    // Соседние интервалы стыкуются: без разрывов и перекрытий.
    let mut previous_end = 0.0;
    for (seg_start, seg_end, _) in &segments {
        assert_close(*seg_start, previous_end);
        assert!(*seg_end > *seg_start);
        previous_end = *seg_end;
    }
    assert_close(previous_end, 360.0);

    for (seg_start, seg_end, expected) in &segments {
        // Начало интервала принадлежит ему.
        let at_start = nakshatra_position_with_scheme(longitude(*seg_start), scheme);
        assert_eq!(at_start.nakshatra(), *expected, "start {seg_start}");
        assert_close(at_start.fraction(), 0.0);
        // Середина интервала.
        let mid = (*seg_start + *seg_end) / 2.0;
        let at_mid = nakshatra_position_with_scheme(longitude(mid), scheme);
        assert_eq!(at_mid.nakshatra(), *expected, "mid {mid}");
        // Конец интервала принадлежит следующему (кроме 360 -> 0).
        let at_end = if (*seg_end % 360.0).abs() < 1e-12 {
            nakshatra_position_with_scheme(longitude(0.0), scheme)
        } else {
            nakshatra_position_with_scheme(longitude(*seg_end), scheme)
        };
        assert_ne!(at_end.nakshatra(), *expected, "end {seg_end}");
    }

    // Каждая из 28 накшатр встречается в своём сегменте, в том числе
    // Абхиджит, и 27-схема в той же точке даёт другую накшатру.
    let inside = nakshatra_position_with_scheme(longitude(278.0), scheme);
    assert_eq!(inside.nakshatra(), Nakshatra::Abhijit);
    let plain = nakshatra_position(longitude(278.0));
    assert_eq!(plain.nakshatra(), Nakshatra::UttaraAshadha);
    assert_eq!(plain.scheme(), NakshatraScheme::Nakshatra27);

    // Грубая проверка всего круга: покрытие без пропусков по шагу 0.25°.
    for step in 0..1440 {
        let degrees = f64::from(step) * 0.25;
        let p = nakshatra_position_with_scheme(longitude(degrees), scheme);
        assert_eq!(p.scheme(), scheme);
        assert!((1..=4).contains(&p.pada()));
        assert!((0.0..1.0).contains(&p.fraction()));
        assert!((0.0..=1.0).contains(&p.remaining_fraction()));
        assert_close(p.fraction() + p.remaining_fraction(), 1.0);
    }
}

#[test]
fn dashas_always_use_twenty_seven_scheme() {
    // Луна 280° (в дуге Абхиджит); в 28-схеме — Абхиджит, в 27-схеме —
    // Шравана (управитель Moon), начало накшатры, остаток 1.
    let chart_27 = chart_with_moon(280.0, VedicOptions::default());
    let chart_28 = chart_with_moon(
        280.0,
        VedicOptions::new().with_nakshatra(NakshatraScheme::WithAbhijit),
    );
    assert_eq!(
        chart_27.moon().unwrap().nakshatra().nakshatra(),
        Nakshatra::Shravana
    );
    assert_eq!(
        chart_28.moon().unwrap().nakshatra().nakshatra(),
        Nakshatra::Abhijit
    );
    assert_eq!(chart_28.moon().unwrap().nakshatra().lord_opt(), None);

    let vim = VimshottariOptions::new();
    let tree_27 = vimshottari_dasha(&chart_27, &vim).expect("vimshottari 27");
    let tree_28 = vimshottari_dasha(&chart_28, &vim).expect("vimshottari 28");
    assert_eq!(tree_28.roots()[0].lord(), tree_27.roots()[0].lord());
    assert_eq!(
        tree_28.roots()[0].lord().graha(),
        Some(genitura_vedic::Graha::Moon)
    );
    assert_eq!(tree_28, tree_27);
    assert!(tree_28.checks().valid());

    let yog = YoginiOptions::new();
    let y27 = yogini_dasha(&chart_27, &yog).expect("yogini 27");
    let y28 = yogini_dasha(&chart_28, &yog).expect("yogini 28");
    assert_eq!(y28, y27);
    assert!(y28.checks().valid());

    // VimshottariSeed::Lagna: Лагна в дуге Абхиджит 277°; seed всё равно по
    // 27-схеме — Уттара-Ашадха, управитель Sun.
    let placements = [
        (ChartPoint::Body(Body::Moon), longitude(10.0)),
        (ChartPoint::Body(Body::Sun), longitude(20.0)),
    ];
    let lagna_27 = VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(277.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("chart 27 lagna");
    let lagna_28 = VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(277.0),
        &placements,
        VedicOptions::new().with_nakshatra(NakshatraScheme::WithAbhijit),
    )
    .expect("chart 28 lagna");
    assert_eq!(lagna_28.lagna_nakshatra().nakshatra(), Nakshatra::Abhijit);
    let seed_options = VimshottariOptions::new().with_seed(VimshottariSeed::Lagna);
    let t27 = vimshottari_dasha(&lagna_27, &seed_options).expect("lagna seed 27");
    let t28 = vimshottari_dasha(&lagna_28, &seed_options).expect("lagna seed 28");
    assert_eq!(t28, t27);
    assert_eq!(
        t28.roots()[0].lord().graha(),
        Some(genitura_vedic::Graha::Sun)
    );
}

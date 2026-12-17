//! Интеграционные тесты панчанги (`vedic.md` §1, §3.3).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::chart::{VedicChart, VedicOptions};
use genitura_vedic::{
    Karana, Nakshatra, NakshatraScheme, Paksha, PanchangaOptions, Tithi, Vara, Yoga, panchanga,
    panchanga_from_longitudes, panchanga_from_longitudes_with_vara, panchanga_with_options,
    panchanga_with_vara,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn chart_with(sun: Option<f64>, moon: Option<f64>) -> VedicChart {
    let mut placements = Vec::new();
    if let Some(deg) = sun {
        placements.push((ChartPoint::Body(Body::Sun), longitude(deg)));
    }
    if let Some(deg) = moon {
        placements.push((ChartPoint::Body(Body::Moon), longitude(deg)));
    }
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(0.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

#[test]
fn control_examples_and_formulas() {
    // Sun 0°, Moon 0°: Шукла Пратипада, Ашвини, Вишкумбха, Кимстугхна.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(0.0));
    assert_eq!(p.tithi(), Tithi::from_index(1).unwrap());
    assert_eq!(p.tithi().index(), 1);
    assert_eq!(p.tithi().name(), "Pratipada");
    assert_eq!(p.tithi().full_name(), "Shukla Pratipada");
    assert_eq!(p.paksha(), Paksha::Shukla);
    assert_eq!(p.nakshatra().nakshatra(), Nakshatra::Ashvini);
    assert_eq!(p.nakshatra().scheme(), NakshatraScheme::Nakshatra27);
    assert_eq!(p.yoga(), Yoga::Vishkumbha);
    assert_eq!(p.karana(), Karana::Kimstughna);
    assert_eq!(p.karana_number(), 1);
    assert_eq!(p.vara(), None);
    assert_close(p.tithi_elapsed_fraction(), 0.0);
    assert_close(p.yoga_elapsed_fraction(), 0.0);
    assert_close(p.karana_elapsed_fraction(), 0.0);

    // Sun 0°, Moon 6°: вторая половина Пратипады — Бава (карана 2).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(6.0));
    assert_eq!(p.tithi().index(), 1);
    assert_eq!(p.karana_number(), 2);
    assert_eq!(p.karana(), Karana::Bava);
    assert_close(p.tithi_elapsed_fraction(), 0.5);
    assert_close(p.karana_elapsed_fraction(), 0.0);

    // Sun 0°, Moon 12°: Двития (начало титхи 2), карана 3 = Балава
    // (граница [12°, 18°); Бава закончилась на 12°).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(12.0));
    assert_eq!(p.tithi().index(), 2);
    assert_eq!(p.tithi().name(), "Dwitiya");
    assert_eq!(p.karana_number(), 3);
    assert_eq!(p.karana(), Karana::Balava);
    assert_close(p.tithi_elapsed_fraction(), 0.0);
    assert_close(p.karana_elapsed_fraction(), 0.0);

    // Sun 0°, Moon 18°: середина Двитии — карана 4 Каулава.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(18.0));
    assert_eq!(p.tithi().index(), 2);
    assert_eq!(p.karana_number(), 4);
    assert_eq!(p.karana(), Karana::Kaulava);

    // Sun 0°, Moon 180°: точно на границе [180°, 192°) — Кришна Пратипада
    // (титхи 16), Пурнима — титхи 15 на [168°, 180°).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(180.0));
    assert_eq!(p.tithi().index(), 16);
    assert_eq!(p.paksha(), Paksha::Krishna);
    assert_eq!(p.tithi().full_name(), "Krishna Pratipada");
    assert_eq!(p.tithi().paksha_index(), 1);
    let p = panchanga_from_longitudes(longitude(0.0), longitude(179.999));
    assert_eq!(p.tithi().index(), 15);
    assert_eq!(p.paksha(), Paksha::Shukla);
    assert_eq!(p.tithi().full_name(), "Purnima");
    assert!(p.tithi().is_purnima());

    // Sun 0°, Moon 348°..360°: Амавасья (титхи 30).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(355.0));
    assert_eq!(p.tithi().index(), 30);
    assert_eq!(p.tithi().name(), "Amavasya");
    assert_eq!(p.tithi().full_name(), "Amavasya");
    assert_eq!(p.paksha(), Paksha::Krishna);
    assert!(p.tithi().is_amavasya());

    // Нормализация разности: Moon 350°, Sun 10° -> разность 340°,
    // сумма 0° (йога 1).
    let p = panchanga_from_longitudes(longitude(10.0), longitude(350.0));
    assert_eq!(p.tithi().index(), 29);
    assert_eq!(p.yoga(), Yoga::Vishkumbha);
    assert_eq!(p.karana_number(), 57);
    assert_eq!(p.karana(), Karana::Vishti);
}

#[test]
fn yoga_control_points_and_boundaries() {
    // Сумма 0° -> Вишкумбха.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(0.0));
    assert_eq!(p.yoga().index(), 0);
    assert_eq!(p.yoga().number(), 1);
    assert_eq!(p.yoga().name(), "Vishkumbha");

    // Сумма 13°20′ -> Прити (йога 2).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(13.0 + 20.0 / 60.0));
    assert_eq!(p.yoga(), Yoga::Priti);
    assert_eq!(p.yoga().number(), 2);
    assert_close(p.yoga_elapsed_fraction(), 0.0);

    // Сумма чуть меньше 13°20′ -> всё ещё Вишкумбха.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(13.0 + 19.0 / 60.0));
    assert_eq!(p.yoga(), Yoga::Vishkumbha);

    // Сумма 180°: 180 / (360/27) = 13.5 -> йога 14 (Харшана).
    let p = panchanga_from_longitudes(longitude(0.0), longitude(180.0));
    assert_eq!(p.yoga(), Yoga::Harshana);
    assert_eq!(p.yoga().number(), 14);
    assert_close(p.yoga_elapsed_fraction(), 0.5);

    // Последняя йога: сумма на границе 26*(13°20′) = 346°40′ -> Вайдхрити.
    let last_start = 26.0 * 360.0 / 27.0;
    let p = panchanga_from_longitudes(longitude(0.0), longitude(last_start));
    assert_eq!(p.yoga(), Yoga::Vaidhriti);
    assert_eq!(p.yoga().number(), 27);

    // Сумма 359.999° всё ещё Вайдхрити; ровно 0 после нормализации — йога 1.
    let p = panchanga_from_longitudes(longitude(0.0), longitude(359.999));
    assert_eq!(p.yoga(), Yoga::Vaidhriti);
    let p = panchanga_from_longitudes(longitude(180.0), longitude(180.0));
    assert_eq!(p.yoga(), Yoga::Vishkumbha);

    // Все 27 йог в порядке.
    assert_eq!(Yoga::ALL.len(), 27);
    for (index, yoga) in Yoga::ALL.iter().enumerate() {
        assert_eq!(usize::from(yoga.index()), index);
        assert_eq!(usize::from(yoga.number()), index + 1);
        assert_eq!(Yoga::from_index(yoga.index()), Some(*yoga));
        assert_eq!(Yoga::from_number(yoga.number()), Some(*yoga));
        let angle = (f64::from(yoga.index()) + 0.5) * (360.0 / 27.0);
        let p = panchanga_from_longitudes(longitude(0.0), longitude(angle));
        assert_eq!(p.yoga(), *yoga, "yoga index {index}");
    }
    assert_eq!(Yoga::from_index(27), None);
    assert_eq!(Yoga::from_number(28), None);
    assert_eq!(Yoga::from_number(0), None);
}

#[test]
fn karana_all_60_positions_and_fixed_points() {
    // Покрытие всех 60 каран и классическое соответствие.
    let movable = [
        Karana::Bava,
        Karana::Balava,
        Karana::Kaulava,
        Karana::Taitila,
        Karana::Gara,
        Karana::Vanija,
        Karana::Vishti,
    ];
    let mut counts = std::collections::BTreeMap::new();
    for number in 1_u8..=60 {
        let angle = (f64::from(number) - 0.5) * 6.0;
        let p = panchanga_from_longitudes(longitude(0.0), longitude(angle));
        assert_eq!(p.karana_number(), number, "karana number at {angle}");
        let expected = match number {
            1 => Karana::Kimstughna,
            2..=57 => movable[usize::from((number - 2) % 7)],
            58 => Karana::Shakuni,
            59 => Karana::Chatushpada,
            60 => Karana::Naga,
            _ => unreachable!(),
        };
        assert_eq!(p.karana(), expected, "karana number {number}");
        assert_eq!(Karana::from_number(number), Some(expected));
        *counts.entry(p.karana()).or_insert(0_u8) += 1;
    }
    assert_eq!(counts.get(&Karana::Kimstughna), Some(&1));
    for &karana in &movable {
        assert_eq!(counts.get(&karana), Some(&8), "{karana:?}");
        assert!(karana.is_movable());
        assert!(!karana.is_fixed());
    }
    for karana in [
        Karana::Kimstughna,
        Karana::Shakuni,
        Karana::Chatushpada,
        Karana::Naga,
    ] {
        assert_eq!(counts.get(&karana), Some(&1), "{karana:?}");
        assert!(karana.is_fixed());
        assert!(!karana.is_movable());
    }
    assert_eq!(counts.len(), 11);
    assert_eq!(Karana::ALL.len(), 11);
    assert_eq!(Karana::MOVABLE.len(), 7);
    assert_eq!(Karana::FIXED.len(), 4);
    assert_eq!(Karana::from_number(0), None);
    assert_eq!(Karana::from_number(61), None);

    // Точные границы.
    for (angle, number, karana) in [
        (0.0, 1, Karana::Kimstughna),
        (6.0, 2, Karana::Bava),
        (11.999, 2, Karana::Bava),
        (12.0, 3, Karana::Balava),
        (336.0, 57, Karana::Vishti),
        (341.999, 57, Karana::Vishti),
        (342.0, 58, Karana::Shakuni),
        (348.0, 59, Karana::Chatushpada),
        (354.0, 60, Karana::Naga),
        (359.999, 60, Karana::Naga),
    ] {
        let p = panchanga_from_longitudes(longitude(0.0), longitude(angle));
        assert_eq!(p.karana_number(), number, "angle {angle}");
        assert_eq!(p.karana(), karana, "angle {angle}");
    }
}

#[test]
fn all_tithis_cover_lunar_month_and_boundaries() {
    assert_eq!(Paksha::ALL, [Paksha::Shukla, Paksha::Krishna]);
    for index in 1_u8..=30 {
        let angle = (f64::from(index) - 0.5) * 12.0;
        let p = panchanga_from_longitudes(longitude(0.0), longitude(angle));
        assert_eq!(p.tithi().index(), index, "tithi at {angle}");
        let expected_paksha = if index <= 15 {
            Paksha::Shukla
        } else {
            Paksha::Krishna
        };
        assert_eq!(p.paksha(), expected_paksha);
        assert_eq!(p.tithi().paksha(), expected_paksha);
        assert_eq!(Tithi::from_index(index), Some(p.tithi()));
        assert_close(p.tithi_elapsed_fraction(), 0.5);

        // Точная граница начала титхи принадлежит этому титхи, доля 0.
        let start_angle = f64::from(index - 1) * 12.0;
        let p = panchanga_from_longitudes(longitude(0.0), longitude(start_angle));
        assert_eq!(p.tithi().index(), index, "start of tithi {index}");
        assert_close(p.tithi_elapsed_fraction(), 0.0);
    }
    assert_eq!(Tithi::from_index(0), None);
    assert_eq!(Tithi::from_index(31), None);
    assert_eq!(Tithi::from_index(15).unwrap().name(), "Purnima");
    assert_eq!(Tithi::from_index(30).unwrap().name(), "Amavasya");
    assert_eq!(Tithi::from_index(30).unwrap().paksha_index(), 15);
}

#[test]
fn full_revolution_keeps_identities() {
    for step in 0..3600 {
        let sun_deg = f64::from(step) * 0.1;
        let moon_deg = (sun_deg * 1.7 + 123.456) % 360.0;
        let sun = longitude(sun_deg);
        let moon = longitude(moon_deg);
        let p = panchanga_from_longitudes(sun, moon);
        assert!((1..=30).contains(&p.tithi().index()));
        assert!((1..=60).contains(&p.karana_number()));
        assert!((0.0..1.0).contains(&p.tithi_elapsed_fraction()));
        assert!((0.0..1.0).contains(&p.karana_elapsed_fraction()));
        assert!((0.0..1.0).contains(&p.yoga_elapsed_fraction()));
        assert_eq!(p.paksha(), p.tithi().paksha());
        assert_eq!(p.karana(), Karana::from_number(p.karana_number()).unwrap());
        assert_eq!(p.nakshatra().scheme(), NakshatraScheme::Nakshatra27);
    }
}

#[test]
fn chart_level_panchanga_options_and_vara() {
    let chart = chart_with(Some(10.0), Some(190.0));
    let p = panchanga(&chart).expect("panchanga");
    // Разность 180° -> титхи 16 (Кришна Пратипада), сумма 200° -> йога 16
    // (Сиддхи), накшатра Луны 190° -> Свати (186°40′–200°).
    assert_eq!(p.tithi().index(), 16);
    assert_eq!(p.paksha(), Paksha::Krishna);
    assert_eq!(p.yoga(), Yoga::Siddhi);
    assert_eq!(p.nakshatra().nakshatra(), Nakshatra::Swati);
    assert_eq!(p.vara(), None);

    assert_eq!(PanchangaOptions::default().vara(), None);
    let options = PanchangaOptions::new().with_vara(Some(Vara::Wednesday));
    assert_eq!(options.vara(), Some(Vara::Wednesday));
    let p = panchanga_with_options(&chart, &options).expect("panchanga with options");
    assert_eq!(p.vara(), Some(Vara::Wednesday));

    let p = panchanga_with_vara(&chart, Some(Vara::Sunday)).expect("panchanga with vara");
    assert_eq!(p.vara(), Some(Vara::Sunday));
    let p = panchanga_with_vara(&chart, None).expect("panchanga without vara");
    assert_eq!(p.vara(), None);

    let p =
        panchanga_from_longitudes_with_vara(longitude(0.0), longitude(12.0), Some(Vara::Friday));
    assert_eq!(p.tithi().index(), 2);
    assert_eq!(p.vara(), Some(Vara::Friday));
}

#[test]
fn missing_sun_or_moon_is_an_input_error() {
    let no_sun = chart_with(None, Some(12.0));
    match panchanga(&no_sun) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => assert_eq!(field, "sun"),
        other => panic!("expected sun error, got {other:?}"),
    }

    let no_moon = chart_with(Some(12.0), None);
    match panchanga(&no_moon) {
        Err(Error::Input(InputError::InvalidValue { field, .. })) => assert_eq!(field, "moon"),
        other => panic!("expected moon error, got {other:?}"),
    }
}

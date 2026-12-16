//! Интеграционные тесты фасада `genitura::vedic` этапа v0.2-B:
//! арудха-пады, упаграхи (чистое ядро) и Сударшана-карта.

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::{
    ArudhaMode, ArudhaOptions, CoLordPolicy, DayWindow, Graha, MandiScheme, PartForGulika,
    PolarFallback, SudarshanaChart, SudarshanaWheel, SunriseDefinition, Upagraha, UpagrahaOptions,
    Upagrahas, Vara, VelaMoment, WeekdayBoundary, arudha_pada_for_sign,
    arudha_padas_from_graha_signs, solar_upagrahas, temporal_upagrahas,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn utc_moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("utc moment")
}

fn full_graha_signs_custom(mercury: Sign, mars: Sign, ketu: Sign) -> Vec<(Graha, Sign)> {
    vec![
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mercury, mercury),
        (Graha::Venus, Sign::Gemini),
        (Graha::Mars, mars),
        (Graha::Jupiter, Sign::Cancer),
        (Graha::Saturn, Sign::Aries),
        (Graha::Rahu, Sign::Gemini),
        (Graha::Ketu, ketu),
    ]
}

#[test]
fn arudha_parashara_example_lagna_virgo() {
    // Пример vedic.md §4.1: Лагна в Деве, Меркурий в Рыбах.
    let signs = full_graha_signs_custom(Sign::Pisces, Sign::Aries, Sign::Libra);
    let options = ArudhaOptions::new();
    assert_eq!(options.mode(), ArudhaMode::Sign);
    assert_eq!(options.co_lord_policy(), CoLordPolicy::PrimaryOnly);
    assert!(options.apply_exception());

    let padas = arudha_padas_from_graha_signs(Sign::Virgo, &signs, &options).expect("arudhas");
    let a1 = HouseNumber::new(1).unwrap();
    let a10 = HouseNumber::new(10).unwrap();
    assert_eq!(padas.get(a1), Sign::Gemini, "AL = A1 в Близнецах");
    assert_eq!(padas.get(a10), Sign::Virgo, "A10 в Деве");
    assert_eq!(padas.signs().len(), 12);
    assert_eq!(padas.signs()[0], Sign::Gemini);
    assert_eq!(padas.signs()[9], Sign::Virgo);
    assert_eq!(padas.iter().count(), 12);
    assert_eq!(padas.pada_of_sign(Sign::Gemini), Some(a1));
    assert!(padas.padas_of_sign(Sign::Virgo).contains(&a10));
}

#[test]
fn arudha_algorithm_private_cases_and_exception() {
    // Управитель в собственном знаке: P = A -> 10-й от A.
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Aries, true),
        Sign::Capricorn
    );
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Aries, false),
        Sign::Aries
    );

    // Управитель в 4-м от A: P = 7-й от A -> 10-й от P = 4-й от A.
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Cancer, true),
        Sign::Cancer
    );
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Cancer, false),
        Sign::Libra
    );

    // Управитель в 7-м от A: P = A -> исключение -> 10-й от A.
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Libra, true),
        Sign::Capricorn
    );
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Libra, false),
        Sign::Aries
    );

    // Обычный случай без исключения: Aries -> Gemini (3-й), n=3, P=Leo (5-й).
    assert_eq!(
        arudha_pada_for_sign(Sign::Aries, Sign::Gemini, true),
        Sign::Leo
    );

    // Все 12 домов: для любой раскладки, если исключение включено, пада не
    // совпадает с исходным знаком и не является 7-м от него.
    for offset in 0..12_u8 {
        let lords: Vec<(Graha, Sign)> = [
            Graha::Sun,
            Graha::Moon,
            Graha::Mercury,
            Graha::Venus,
            Graha::Mars,
            Graha::Jupiter,
            Graha::Saturn,
            Graha::Rahu,
            Graha::Ketu,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, graha)| {
            let sign_index = (index as u8 + offset) % 12;
            let sign = match sign_index {
                0 => Sign::Aries,
                1 => Sign::Taurus,
                2 => Sign::Gemini,
                3 => Sign::Cancer,
                4 => Sign::Leo,
                5 => Sign::Virgo,
                6 => Sign::Libra,
                7 => Sign::Scorpio,
                8 => Sign::Sagittarius,
                9 => Sign::Capricorn,
                10 => Sign::Aquarius,
                _ => Sign::Pisces,
            };
            (graha, sign)
        })
        .collect();
        let padas = arudha_padas_from_graha_signs(Sign::Aries, &lords, &ArudhaOptions::new())
            .expect("arudhas");
        for house_number in 1..=12_u8 {
            let house = HouseNumber::new(house_number).unwrap();
            let house_sign = padas_house_sign(Sign::Aries, house);
            let pada = padas.get(house);
            assert_ne!(u8::from(pada), 255);
            let a = u16::from(u8::from(house_sign));
            let p = u16::from(u8::from(pada));
            assert_ne!(p, a, "pada must differ from source sign");
            assert_ne!(p, (a + 6) % 12, "pada must not be 7th from source sign");
        }
        assert_eq!(padas.signs().len(), 12);
    }
}

fn padas_house_sign(lagna: Sign, house: HouseNumber) -> Sign {
    let idx = (u8::from(lagna) + house.get() - 1) % 12;
    match idx {
        0 => Sign::Aries,
        1 => Sign::Taurus,
        2 => Sign::Gemini,
        3 => Sign::Cancer,
        4 => Sign::Leo,
        5 => Sign::Virgo,
        6 => Sign::Libra,
        7 => Sign::Scorpio,
        8 => Sign::Sagittarius,
        9 => Sign::Capricorn,
        10 => Sign::Aquarius,
        _ => Sign::Pisces,
    }
}

#[test]
fn arudha_comanagment_scorpio_aquarius_policies_and_errors() {
    // Лагна Овен: 8-й дом — Скорпион, 11-й — Водолей.
    let signs = vec![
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
    let h8 = HouseNumber::new(8).unwrap();
    let h11 = HouseNumber::new(11).unwrap();

    let primary =
        arudha_padas_from_graha_signs(Sign::Aries, &signs, &ArudhaOptions::new()).expect("primary");
    assert_eq!(primary.lord_used(h8), Some(Graha::Mars));
    assert_eq!(primary.lord_used(h11), Some(Graha::Saturn));
    assert_eq!(primary.lord_used(HouseNumber::new(1).unwrap()), None);
    assert_eq!(
        primary.get(h8),
        arudha_pada_for_sign(Sign::Scorpio, Sign::Aries, true)
    );
    assert_eq!(primary.get(h8), Sign::Virgo);

    let ketu_rahu = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::KetuRahu);
    let jaimini = arudha_padas_from_graha_signs(Sign::Aries, &signs, &ketu_rahu).expect("jaimini");
    assert_eq!(jaimini.lord_used(h8), Some(Graha::Ketu));
    assert_eq!(jaimini.lord_used(h11), Some(Graha::Rahu));
    assert_eq!(
        jaimini.get(h8),
        arudha_pada_for_sign(Sign::Scorpio, Sign::Pisces, true)
    );
    assert_eq!(jaimini.get(h8), Sign::Cancer);
    assert_eq!(
        jaimini.get(h11),
        arudha_pada_for_sign(Sign::Aquarius, Sign::Gemini, true)
    );

    let explicit = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Explicit {
        scorpio: Graha::Ketu,
        aquarius: Graha::Saturn,
    });
    let custom = arudha_padas_from_graha_signs(Sign::Aries, &signs, &explicit).expect("explicit");
    assert_eq!(custom.lord_used(h8), Some(Graha::Ketu));
    assert_eq!(custom.lord_used(h11), Some(Graha::Saturn));
    assert_eq!(custom.get(h8), jaimini.get(h8));
    assert_eq!(custom.get(h11), primary.get(h11));

    let stronger = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Stronger);
    let error = arudha_padas_from_graha_signs(Sign::Aries, &signs, &stronger)
        .expect_err("Stronger requires a strength engine");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "arudha.co_lord_policy");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let exact = ArudhaOptions::new().with_mode(ArudhaMode::ExactLongitude);
    let error = arudha_padas_from_graha_signs(Sign::Aries, &signs, &exact)
        .expect_err("exact longitude is reserved");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "arudha.mode");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Исключение можно отключить исследовательски.
    let no_exception = ArudhaOptions::new().with_exception(false);
    let raw = arudha_padas_from_graha_signs(Sign::Aries, &signs, &no_exception).expect("raw");
    let h1 = HouseNumber::new(1).unwrap();
    assert_eq!(raw.get(h1), Sign::Aries);
    assert_eq!(primary.get(h1), Sign::Capricorn);
    assert_eq!(
        raw.get(h8),
        arudha_pada_for_sign(Sign::Scorpio, Sign::Aries, false)
    );

    // Недостающий управитель и дубликат — ошибки входа.
    let missing = arudha_padas_from_graha_signs(
        Sign::Aries,
        &[(Graha::Sun, Sign::Aries)],
        &ArudhaOptions::new(),
    )
    .expect_err("missing lord");
    match missing {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "arudha.lord_sign");
        }
        other => panic!("unexpected error: {other:?}"),
    }
    let duplicate = arudha_padas_from_graha_signs(
        Sign::Aries,
        &[(Graha::Mars, Sign::Aries), (Graha::Mars, Sign::Taurus)],
        &ArudhaOptions::new(),
    )
    .expect_err("duplicate graha");
    match duplicate {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "arudha.graha_signs");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn solar_upagrahas_formulas_and_oppositions() {
    let sun = longitude(0.0);
    let solar = solar_upagrahas(sun);
    let dhuma = 133.0 + 20.0 / 60.0;
    let vyatipata = 360.0 - dhuma;
    let parivesha = (vyatipata + 180.0) % 360.0;
    let indrachapa = (360.0 - parivesha) % 360.0;
    let upaketu = (indrachapa + 16.0 + 40.0 / 60.0) % 360.0;
    assert!((solar.dhuma().degrees() - dhuma).abs() < 1e-9);
    assert!((solar.vyatipata().degrees() - vyatipata).abs() < 1e-9);
    assert!((solar.parivesha().degrees() - parivesha).abs() < 1e-9);
    assert!((solar.indrachapa().degrees() - indrachapa).abs() < 1e-9);
    assert!((solar.upaketu().degrees() - upaketu).abs() < 1e-9);
    assert!((solar.upaketu().degrees() - 330.0).abs() < 1e-9);
    assert_eq!(solar.get(Upagraha::Upaketu), Some(solar.upaketu()));
    assert_eq!(solar.get(Upagraha::Kaala), None);
    assert_eq!(solar.longitudes().len(), 5);
    assert_eq!(solar.iter().count(), 5);

    for degrees in [0.0, 17.25, 100.0, 200.5, 359.99] {
        let sun = longitude(degrees);
        let solar = solar_upagrahas(sun);
        for (a, b) in [
            (Upagraha::Dhuma, Upagraha::Indrachapa),
            (Upagraha::Vyatipata, Upagraha::Parivesha),
        ] {
            let diff = (solar.get(a).unwrap().degrees() - solar.get(b).unwrap().degrees())
                .rem_euclid(360.0);
            assert!((diff - 180.0).abs() < 1e-9, "{a:?}/{b:?} opposite");
        }
        let upaketu_plus_30 = (solar.upaketu().degrees() + 30.0).rem_euclid(360.0);
        assert!((upaketu_plus_30 - sun.degrees()).abs() < 1e-9);
    }
}

fn synthetic_ascendant(moment: &Moment) -> Result<EclipticLongitude, Error> {
    let jd = moment.utc().to_jd();
    EclipticLongitude::from_degrees((jd * 360.0).rem_euclid(360.0))
}

fn synthetic_window() -> (Moment, Moment, Moment, Moment) {
    let sunrise = utc_moment("2024-07-15T06:00:00");
    let sunset = utc_moment("2024-07-15T18:00:00");
    let next_sunrise = utc_moment("2024-07-16T06:00:00");
    (
        utc_moment("2024-07-15T12:00:00"),
        sunrise,
        sunset,
        next_sunrise,
    )
}

fn synthetic_day_window(vara: Vara) -> DayWindow {
    let (_, sunrise, sunset, next_sunrise) = synthetic_window();
    DayWindow::new(sunrise, sunset, next_sunrise, vara).expect("day window")
}

fn assert_moment_close(actual: &Moment, expected: &Moment, tolerance_days: f64) {
    let diff = (actual.utc().to_jd() - expected.utc().to_jd()).abs();
    assert!(diff < tolerance_days, "moment diff {diff} days");
}

#[test]
fn temporal_upagrahas_monday_day_table_and_moments() {
    let (birth, _, _, _) = synthetic_window();
    let options = UpagrahaOptions::new();
    assert_eq!(
        options.sunrise_definition(),
        SunriseDefinition::VisibleUpperLimb
    );
    assert_eq!(options.weekday_boundary(), WeekdayBoundary::AtSunrise);
    assert_eq!(options.part_for_gulika(), PartForGulika::SaturnPart);
    assert_eq!(options.other_velas_moment(), VelaMoment::Start);
    assert_eq!(options.gulika_moment(), VelaMoment::Start);
    assert_eq!(options.mandi_moment(), VelaMoment::Middle);
    assert_eq!(options.mandi_scheme(), MandiScheme::SeparateMiddle);
    assert_eq!(options.polar_fallback(), PolarFallback::Unavailable);

    let window = synthetic_day_window(Vara::Monday);
    let temporal = temporal_upagrahas(&window, &birth, Sign::Aries, &options, synthetic_ascendant)
        .expect("temporal");

    // Понедельник день: Moon, Mars, Merc, Jup, Ven, Sat, —, Sun.
    // Часть = 12ч/8 = 1.5ч.
    let expected = [
        (
            Upagraha::Kaala,
            7_u8,
            Some(Graha::Sun),
            "2024-07-15T16:30:00",
        ),
        (
            Upagraha::Mrityu,
            1,
            Some(Graha::Mars),
            "2024-07-15T07:30:00",
        ),
        (
            Upagraha::ArthaPraharaka,
            2,
            Some(Graha::Mercury),
            "2024-07-15T09:00:00",
        ),
        (
            Upagraha::YamaGhantaka,
            3,
            Some(Graha::Jupiter),
            "2024-07-15T10:30:00",
        ),
        (
            Upagraha::Gulika,
            5,
            Some(Graha::Saturn),
            "2024-07-15T13:30:00",
        ),
        (
            Upagraha::Mandi,
            5,
            Some(Graha::Saturn),
            "2024-07-15T14:15:00",
        ),
    ];
    for (upagraha, part_index, part_lord, iso) in expected {
        let position = temporal.get(upagraha).expect("temporal position");
        assert_eq!(position.upagraha(), upagraha);
        assert_eq!(position.part_index(), Some(part_index));
        assert_eq!(position.part_lord(), part_lord);
        let expected_moment = utc_moment(iso);
        assert_moment_close(position.moment().unwrap(), &expected_moment, 1e-8);
        let expected_longitude = synthetic_ascendant(&expected_moment).unwrap();
        assert!((position.longitude().degrees() - expected_longitude.degrees()).abs() < 1e-6);
        let house =
            HouseNumber::new((u8::from(position.sign()) + 12 - u8::from(Sign::Aries)) % 12 + 1)
                .unwrap();
        assert_eq!(position.house(), house);
    }
    assert_eq!(temporal.positions().len(), 6);
    assert_eq!(temporal.iter().count(), 6);
    assert_eq!(temporal.get(Upagraha::Dhuma), None);
    assert_eq!(temporal.kaala().upagraha(), Upagraha::Kaala);
    assert_eq!(temporal.mandi().upagraha(), Upagraha::Mandi);
}

#[test]
fn temporal_upagrahas_monday_night_and_thursday_night() {
    let birth = utc_moment("2024-07-15T22:00:00");
    let options = UpagrahaOptions::new();
    let window = synthetic_day_window(Vara::Monday);
    let temporal = temporal_upagrahas(&window, &birth, Sign::Aries, &options, synthetic_ascendant)
        .expect("night");

    // Понедельник ночь: Venus, Sat, —, Sun, Moon, Mars, Merc, Jup.
    // Окно 18:00–06:00, часть 1.5ч.
    let expected = [
        (
            Upagraha::Kaala,
            3_u8,
            Some(Graha::Sun),
            "2024-07-15T22:30:00",
        ),
        (
            Upagraha::Mrityu,
            5,
            Some(Graha::Mars),
            "2024-07-16T01:30:00",
        ),
        (
            Upagraha::ArthaPraharaka,
            6,
            Some(Graha::Mercury),
            "2024-07-16T03:00:00",
        ),
        (
            Upagraha::YamaGhantaka,
            7,
            Some(Graha::Jupiter),
            "2024-07-16T04:30:00",
        ),
        (
            Upagraha::Gulika,
            1,
            Some(Graha::Saturn),
            "2024-07-15T19:30:00",
        ),
        (
            Upagraha::Mandi,
            1,
            Some(Graha::Saturn),
            "2024-07-15T20:15:00",
        ),
    ];
    for (upagraha, part_index, part_lord, iso) in expected {
        let position = temporal.get(upagraha).expect("position");
        assert_eq!(position.part_index(), Some(part_index));
        assert_eq!(position.part_lord(), part_lord);
        assert_moment_close(position.moment().unwrap(), &utc_moment(iso), 1e-8);
    }

    // Ночь четверга: Moon, Mars, Merc, Jup, Ven, Sat, —, Sun.
    let birth = utc_moment("2024-07-15T22:00:00");
    let thursday = temporal_upagrahas(
        &synthetic_day_window(Vara::Thursday),
        &birth,
        Sign::Aries,
        &options,
        synthetic_ascendant,
    )
    .expect("thursday night");
    let expected = [
        (Upagraha::Kaala, 7_u8, Some(Graha::Sun)),
        (Upagraha::Mrityu, 1, Some(Graha::Mars)),
        (Upagraha::ArthaPraharaka, 2, Some(Graha::Mercury)),
        (Upagraha::YamaGhantaka, 3, Some(Graha::Jupiter)),
        (Upagraha::Gulika, 5, Some(Graha::Saturn)),
    ];
    for (upagraha, part_index, part_lord) in expected {
        let position = thursday.get(upagraha).unwrap();
        assert_eq!(position.part_index(), Some(part_index));
        assert_eq!(position.part_lord(), part_lord);
    }

    // Рождение вне окна — ошибка.
    let outside = utc_moment("2024-07-16T06:00:00");
    let error = temporal_upagrahas(
        &synthetic_day_window(Vara::Monday),
        &outside,
        Sign::Aries,
        &options,
        synthetic_ascendant,
    )
    .expect_err("outside window");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "upagraha.birth");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn temporal_upagrahas_options_gulika_mandi_vela_moments() {
    let (birth, _, _, _) = synthetic_window();

    // Все кала-велы в середине части (PVR-вариант).
    let middle = UpagrahaOptions::new().with_other_velas_moment(VelaMoment::Middle);
    let temporal = temporal_upagrahas(
        &synthetic_day_window(Vara::Monday),
        &birth,
        Sign::Aries,
        &middle,
        synthetic_ascendant,
    )
    .unwrap();
    // Monday day Kaala part7 (16:30–18:00) -> middle 17:15.
    assert_moment_close(
        temporal.kaala().moment().unwrap(),
        &utc_moment("2024-07-15T17:15:00"),
        1e-8,
    );

    // Конец части.
    let end = UpagrahaOptions::new().with_other_velas_moment(VelaMoment::End);
    let temporal = temporal_upagrahas(
        &synthetic_day_window(Vara::Monday),
        &birth,
        Sign::Aries,
        &end,
        synthetic_ascendant,
    )
    .unwrap();
    assert_moment_close(
        temporal.kaala().moment().unwrap(),
        &utc_moment("2024-07-15T18:00:00"),
        1e-8,
    );

    // Восьмая (без управителя) часть для Гулики/Манди.
    let eighth = UpagrahaOptions::new().with_part_for_gulika(PartForGulika::EighthPart);
    let temporal = temporal_upagrahas(
        &synthetic_day_window(Vara::Monday),
        &birth,
        Sign::Aries,
        &eighth,
        synthetic_ascendant,
    )
    .unwrap();
    assert_eq!(temporal.gulika().part_index(), Some(6));
    assert_eq!(temporal.gulika().part_lord(), None);
    assert_eq!(temporal.mandi().part_index(), Some(6));
    assert_eq!(temporal.mandi().part_lord(), None);
    assert_moment_close(
        temporal.gulika().moment().unwrap(),
        &utc_moment("2024-07-15T15:00:00"),
        1e-8,
    );
    assert_moment_close(
        temporal.mandi().moment().unwrap(),
        &utc_moment("2024-07-15T15:45:00"),
        1e-8,
    );

    // Манди = Гулика (классический синоним BPHS).
    let same = UpagrahaOptions::new()
        .with_mandi_scheme(MandiScheme::SameAsGulika)
        .with_gulika_moment(VelaMoment::Middle)
        .with_mandi_moment(VelaMoment::Start);
    let temporal = temporal_upagrahas(
        &synthetic_day_window(Vara::Monday),
        &birth,
        Sign::Aries,
        &same,
        synthetic_ascendant,
    )
    .unwrap();
    assert_eq!(temporal.gulika().moment(), temporal.mandi().moment());
    assert_eq!(temporal.gulika().longitude(), temporal.mandi().longitude());
    assert_eq!(
        temporal.gulika().part_index(),
        temporal.mandi().part_index()
    );
    assert_eq!(temporal.mandi().upagraha(), Upagraha::Mandi);
    assert_eq!(temporal.gulika().upagraha(), Upagraha::Gulika);
    assert_moment_close(
        temporal.mandi().moment().unwrap(),
        &utc_moment("2024-07-15T14:15:00"),
        1e-8,
    );
}

#[test]
fn temporal_upagrahas_fixed_ghati_and_invalid_options() {
    let (birth, sunrise, sunset, next_sunrise) = synthetic_window();
    let fixed = UpagrahaOptions::new().with_mandi_scheme(MandiScheme::FixedGhati);
    // Воскресенье день: 26 гхати из 30 от 06:00 = 06:00 + 10ч24м = 16:24.
    let temporal = temporal_upagrahas(
        &synthetic_day_window(Vara::Sunday),
        &birth,
        Sign::Aries,
        &fixed,
        synthetic_ascendant,
    )
    .unwrap();
    let mandi = temporal.mandi();
    assert_moment_close(
        mandi.moment().unwrap(),
        &utc_moment("2024-07-15T16:24:00"),
        1e-8,
    );
    assert_eq!(mandi.part_index(), Some(6));
    assert_eq!(mandi.part_lord(), Some(Graha::Saturn));

    // Ночь воскресенья: 10 гхати из 30 от 18:00 = 18:00 + 4ч = 22:00.
    let night_birth = utc_moment("2024-07-15T21:00:00");
    let temporal = temporal_upagrahas(
        &synthetic_day_window(Vara::Sunday),
        &night_birth,
        Sign::Aries,
        &fixed,
        synthetic_ascendant,
    )
    .unwrap();
    assert_moment_close(
        temporal.mandi().moment().unwrap(),
        &utc_moment("2024-07-15T22:00:00"),
        1e-8,
    );
    assert_eq!(temporal.mandi().part_index(), Some(2));
    assert_eq!(temporal.mandi().part_lord(), Some(Graha::Saturn));

    // Некорректное окно отклоняется уже при создании DayWindow.
    let error = DayWindow::new(
        sunset.clone(),
        sunrise.clone(),
        next_sunrise.clone(),
        Vara::Monday,
    )
    .expect_err("invalid window");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, "upagraha.window");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let options = UpagrahaOptions::new()
        .with_sunrise_definition(SunriseDefinition::CenterWithoutRefraction)
        .with_weekday_boundary(WeekdayBoundary::AtMidnight)
        .with_vara(Some(Vara::Friday))
        .with_part_for_gulika(PartForGulika::EighthPart)
        .with_other_velas_moment(VelaMoment::End)
        .with_gulika_moment(VelaMoment::Middle)
        .with_mandi_moment(VelaMoment::End)
        .with_mandi_scheme(MandiScheme::FixedGhati)
        .with_polar_fallback(PolarFallback::EqualDayNight);
    assert_eq!(
        options.sunrise_definition(),
        SunriseDefinition::CenterWithoutRefraction
    );
    assert_eq!(options.weekday_boundary(), WeekdayBoundary::AtMidnight);
    assert_eq!(options.vara_override(), Some(Vara::Friday));
    assert_eq!(options.part_for_gulika(), PartForGulika::EighthPart);
    assert_eq!(options.other_velas_moment(), VelaMoment::End);
    assert_eq!(options.gulika_moment(), VelaMoment::Middle);
    assert_eq!(options.mandi_moment(), VelaMoment::End);
    assert_eq!(options.mandi_scheme(), MandiScheme::FixedGhati);
    assert_eq!(options.polar_fallback(), PolarFallback::EqualDayNight);
}

#[test]
fn solar_sunrise_definitions_and_vara_metadata() {
    assert_eq!(
        SunriseDefinition::VisibleUpperLimb.horizon_altitude_degrees(),
        None
    );
    assert_eq!(
        SunriseDefinition::CenterWithoutRefraction.horizon_altitude_degrees(),
        Some(0.0)
    );
    assert!(
        SunriseDefinition::UpperLimbWithoutRefraction
            .horizon_altitude_degrees()
            .unwrap()
            < 0.0
    );
    assert!(
        SunriseDefinition::ApparentCenter
            .horizon_altitude_degrees()
            .unwrap()
            < SunriseDefinition::UpperLimbWithoutRefraction
                .horizon_altitude_degrees()
                .unwrap()
    );
    assert_eq!(Vara::Sunday.lord(), Graha::Sun);
    assert_eq!(Vara::Monday.lord(), Graha::Moon);
    assert_eq!(Vara::Tuesday.lord(), Graha::Mars);
    assert_eq!(Vara::Wednesday.lord(), Graha::Mercury);
    assert_eq!(Vara::Thursday.lord(), Graha::Jupiter);
    assert_eq!(Vara::Friday.lord(), Graha::Venus);
    assert_eq!(Vara::Saturday.lord(), Graha::Saturn);
    assert_eq!(Vara::ALL.len(), 7);
    assert_eq!(Vara::from_index(3), Some(Vara::Wednesday));
    assert_eq!(Vara::from_index(7), None);
    assert_eq!(Vara::Monday.name(), "Monday");
    assert_eq!(Upagraha::ALL.len(), 11);
    assert_eq!(Upagraha::Upaketu.index(), 4);
    assert!(Upagraha::Dhuma.is_solar());
    assert!(Upagraha::Mandi.is_temporal());
    assert_eq!(Upagraha::Gulika.name(), "Gulika");
}

#[test]
fn sudarshana_chart_three_wheels_synthetic() {
    let those = [
        (ChartPoint::Body(Body::Mars), Sign::Gemini),
        (ChartPoint::Body(Body::Mercury), Sign::Virgo),
    ];
    let chart = SudarshanaChart::from_signs(Sign::Aries, Sign::Cancer, Sign::Leo, &those);
    assert_eq!(chart.lagna_sign(), Sign::Aries);
    assert_eq!(chart.moon_sign(), Sign::Cancer);
    assert_eq!(chart.sun_sign(), Sign::Leo);
    assert_eq!(chart.reference_sign(SudarshanaWheel::Lagna), Sign::Aries);
    assert_eq!(chart.reference_sign(SudarshanaWheel::Moon), Sign::Cancer);
    assert_eq!(chart.reference_sign(SudarshanaWheel::Sun), Sign::Leo);

    let lagna_wheel = chart.wheel(SudarshanaWheel::Lagna);
    let moon_wheel = chart.wheel(SudarshanaWheel::Moon);
    let sun_wheel = chart.wheel(SudarshanaWheel::Sun);
    assert_eq!(lagna_wheel[0], Sign::Aries);
    assert_eq!(lagna_wheel[2], Sign::Gemini);
    assert_eq!(moon_wheel[0], Sign::Cancer);
    assert_eq!(moon_wheel[11], Sign::Gemini);
    assert_eq!(sun_wheel[0], Sign::Leo);
    assert_eq!(sun_wheel[10], Sign::Gemini);

    let mars = chart.point(ChartPoint::Body(Body::Mars)).unwrap();
    assert_eq!(mars.sign(), Sign::Gemini);
    assert_eq!(mars.house_from_lagna(), HouseNumber::new(3).unwrap());
    assert_eq!(mars.house_from_moon(), HouseNumber::new(12).unwrap());
    assert_eq!(mars.house_from_sun(), HouseNumber::new(11).unwrap());
    assert_eq!(
        mars.houses(),
        [
            HouseNumber::new(3).unwrap(),
            HouseNumber::new(12).unwrap(),
            HouseNumber::new(11).unwrap(),
        ]
    );
    let mercury = chart.point(ChartPoint::Body(Body::Mercury)).unwrap();
    assert_eq!(mercury.house_from_lagna(), HouseNumber::new(6).unwrap());
    assert_eq!(mercury.house_from_moon(), HouseNumber::new(3).unwrap());
    assert_eq!(mercury.house_from_sun(), HouseNumber::new(2).unwrap());
    assert_eq!(chart.iter().count(), 2);

    let house3 = HouseNumber::new(3).unwrap();
    assert_eq!(
        chart.house_signs(house3),
        [Sign::Gemini, Sign::Virgo, Sign::Libra]
    );
    for wheel in SudarshanaWheel::ALL {
        for house_number in 1..=12_u8 {
            let house = HouseNumber::new(house_number).unwrap();
            let sign = chart.sign_in_house(wheel, house);
            assert_eq!(chart.house_of_sign(wheel, sign), house);
        }
    }
    assert_eq!(chart.wheels().len(), 3);
    assert_eq!(
        SudarshanaWheel::ALL.map(SudarshanaWheel::name),
        ["Lagna", "Moon", "Sun"]
    );
}

#[test]
fn upagrahas_reexport_type_is_usable() {
    // Проверка, что тип результата высокоуровневой функции доступен из фасада.
    fn assert_type(_: Option<&Upagrahas>) {}
    assert_type(None);
    let _ = longitude(0.0);
    let _ = WeekdayBoundary::AtSunrise;
}

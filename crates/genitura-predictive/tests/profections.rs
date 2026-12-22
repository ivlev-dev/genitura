mod support;

use genitura_chart::{ChartOptions, NatalChart};
use genitura_core::{
    Ayanamsha, Body, ChartPoint, DraconicNode, EclipticLongitude, Error, InputError, JulianDate,
    LotKind, PointSet, Sign, Utc, Zodiac,
};
use genitura_predictive::{
    ProfectionAnchor, ProfectionLevel, ProfectionOptions, annual_profection, daily_profection,
    hourly_profection, monthly_profection, profection, sign_lord,
};
use genitura_time::{
    AmbiguityPolicy, CivilDateTime, Moment, TimeZone, civil_from_julian_date,
    julian_date_from_civil,
};
use support::{build_natal, open_vendor};

fn utc_moment(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil date");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn utc_date_jd(year: i32, month: u8, day: u8) -> JulianDate<Utc> {
    let civil = CivilDateTime::new(year, month, day, 0, 0, 0).expect("civil date");
    JulianDate::from_jd(julian_date_from_civil(&civil)).expect("julian date")
}

fn expected_sign(natal: &NatalChart, house_number: u8) -> Sign {
    EclipticLongitude::from_degrees(
        natal.ascendant().degrees() + 30.0 * f64::from(house_number - 1),
    )
    .expect("longitude")
    .sign()
}

#[test]
fn annual_profection_age_house_sign_and_period() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();
    let asc_sign = natal.ascendant().sign();

    // День рождения: возраст 0, 1-й дом, знак ASC.
    let target_birth = utc_moment(1990, 6, 15, 0, 0, 0).utc();
    let profection = annual_profection(&natal, target_birth, &options).expect("annual age 0");
    assert_eq!(profection.level(), ProfectionLevel::Annual);
    assert_eq!(profection.age_years(), 0);
    assert_eq!(profection.month_index(), None);
    assert_eq!(profection.house().get(), 1);
    assert_eq!(profection.sign(), asc_sign);
    assert_eq!(profection.lord(), sign_lord(asc_sign));
    assert_eq!(profection.period().start_utc(), utc_date_jd(1990, 6, 15));
    assert_eq!(profection.period().end_utc(), utc_date_jd(1991, 6, 15));
    let start_civil =
        civil_from_julian_date(profection.period().start_utc().to_jd()).expect("start civil");
    assert_eq!(
        (start_civil.year(), start_civil.month(), start_civil.day()),
        (1990, 6, 15)
    );
    assert_eq!(
        (
            start_civil.hour(),
            start_civil.minute(),
            start_civil.second()
        ),
        (0, 0, 0)
    );

    // 12 полных лет — снова 1-й дом.
    let target_12 = utc_moment(2002, 6, 15, 12, 0, 0).utc();
    let p12 = annual_profection(&natal, target_12, &options).expect("annual age 12");
    assert_eq!(p12.age_years(), 12);
    assert_eq!(p12.house().get(), 1);
    assert_eq!(p12.sign(), asc_sign);

    // 30 полных лет — (30 mod 12) + 1 = 7-й дом (знак ASC + 180°).
    let target_30 = utc_moment(2020, 6, 15, 12, 0, 0).utc();
    let p30 = annual_profection(&natal, target_30, &options).expect("annual age 30");
    assert_eq!(p30.age_years(), 30);
    assert_eq!(p30.house().get(), 7);
    assert_eq!(p30.sign(), expected_sign(&natal, 7));
    assert_eq!(p30.lord(), sign_lord(expected_sign(&natal, 7)));
    assert_eq!(p30.period().start_utc(), utc_date_jd(2020, 6, 15));
    assert_eq!(p30.period().end_utc(), utc_date_jd(2021, 6, 15));

    // За секунду до полуночи дня рождения — ещё 29 лет и 6-й дом.
    let target_before = utc_moment(2020, 6, 14, 23, 59, 59).utc();
    let p_before = annual_profection(&natal, target_before, &options).expect("age 29");
    assert_eq!(p_before.age_years(), 29);
    assert_eq!(p_before.house().get(), 6);
    assert_eq!(p_before.sign(), expected_sign(&natal, 6));

    // В полночь дня рождения — уже 30 лет.
    let target_midnight = utc_moment(2020, 6, 15, 0, 0, 0).utc();
    let p_midnight = annual_profection(&natal, target_midnight, &options).expect("age 30");
    assert_eq!(p_midnight.age_years(), 30);
    assert_eq!(p_midnight.house().get(), 7);

    // 31 год — 8-й дом.
    let target_31 = utc_moment(2021, 6, 15, 0, 0, 0).utc();
    let p31 = annual_profection(&natal, target_31, &options).expect("annual age 31");
    assert_eq!(p31.age_years(), 31);
    assert_eq!(p31.house().get(), 8);
    assert_eq!(p31.sign(), expected_sign(&natal, 8));
}

#[test]
fn monthly_profection_advances_one_house_per_month_and_resets_on_birthday() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();
    let birthday = utc_moment(2020, 6, 15, 0, 0, 0).utc();
    let annual = annual_profection(&natal, birthday, &options).expect("annual age 30");
    assert_eq!(annual.age_years(), 30);
    assert_eq!(annual.house().get(), 7);

    for month_index in 0..12u8 {
        let total_month = 6 + i32::from(month_index);
        let year = 2020 + (total_month - 1) / 12;
        let month = u8::try_from((total_month - 1) % 12 + 1).expect("month");
        let target = utc_moment(year, month, 15, 12, 0, 0).utc();
        let monthly = monthly_profection(&natal, target, &options).expect("monthly profection");
        assert_eq!(monthly.level(), ProfectionLevel::Monthly);
        assert_eq!(monthly.age_years(), 30);
        assert_eq!(monthly.month_index(), Some(month_index));
        let expected_house = ((7u8 - 1 + month_index) % 12) + 1;
        assert_eq!(monthly.house().get(), expected_house);
        assert_eq!(monthly.sign(), expected_sign(&natal, expected_house));
        assert_eq!(monthly.lord(), sign_lord(monthly.sign()));

        let start = civil_from_julian_date(monthly.period().start_utc().to_jd())
            .expect("period start civil");
        assert_eq!(
            (start.year(), start.month(), start.day()),
            (year, month, 15)
        );
        assert_eq!(
            (
                start.hour(),
                start.minute(),
                start.second(),
                start.nanosecond()
            ),
            (0, 0, 0, 0)
        );
        let next_total = total_month + 1;
        let next_year = 2020 + (next_total - 1) / 12;
        let next_month = u8::try_from((next_total - 1) % 12 + 1).expect("month");
        let end =
            civil_from_julian_date(monthly.period().end_utc().to_jd()).expect("period end civil");
        assert_eq!(
            (end.year(), end.month(), end.day()),
            (next_year, next_month, 15)
        );
        let duration = monthly.period().end_utc().to_jd() - monthly.period().start_utc().to_jd();
        assert!((28.0..=31.0).contains(&duration));
    }

    // На следующем дне рождения годовой дом сменился (31 → 8), а месячный
    // снова в месяце 0 совпадает с новым годовым домом.
    let next_birthday = utc_moment(2021, 6, 15, 0, 0, 0).utc();
    let annual_next = annual_profection(&natal, next_birthday, &options).expect("annual age 31");
    assert_eq!(annual_next.age_years(), 31);
    assert_eq!(annual_next.house().get(), 8);
    let monthly_next =
        monthly_profection(&natal, next_birthday, &options).expect("monthly at birthday");
    assert_eq!(monthly_next.age_years(), 31);
    assert_eq!(monthly_next.month_index(), Some(0));
    assert_eq!(monthly_next.house().get(), 8);
    assert_eq!(monthly_next.sign(), expected_sign(&natal, 8));
}

#[test]
fn leap_day_birthday_and_pre_birth_target() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-02-29T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();

    // В невисокосном году годовщина 29.02 отмечается 28.02.
    let before = utc_moment(2021, 2, 27, 23, 0, 0).utc();
    let p_before = annual_profection(&natal, before, &options).expect("age 20");
    assert_eq!(p_before.age_years(), 20);
    assert_eq!(p_before.house().get(), (20 % 12) + 1);

    let anniversary = utc_moment(2021, 2, 28, 0, 0, 0).utc();
    let p_anniversary = annual_profection(&natal, anniversary, &options).expect("age 21");
    assert_eq!(p_anniversary.age_years(), 21);
    assert_eq!(p_anniversary.house().get(), (21 % 12) + 1);
    assert_eq!(p_anniversary.period().start_utc(), utc_date_jd(2021, 2, 28));

    // Месячные границы в этом году идут по 28-му числу.
    let month_zero_before =
        monthly_profection(&natal, utc_moment(2021, 3, 27, 23, 0, 0).utc(), &options)
            .expect("month 0");
    assert_eq!(month_zero_before.age_years(), 21);
    assert_eq!(month_zero_before.month_index(), Some(0));
    assert_eq!(month_zero_before.house().get(), (21 % 12) + 1);
    let month_one = monthly_profection(&natal, utc_moment(2021, 3, 28, 0, 0, 0).utc(), &options)
        .expect("month 1");
    assert_eq!(month_one.age_years(), 21);
    assert_eq!(month_one.month_index(), Some(1));
    assert_eq!(month_one.house().get(), 11);

    // В високосном 2020 году 29.02 — полные 20 лет.
    let leap_birthday = utc_moment(2020, 2, 29, 12, 0, 0).utc();
    let p_leap = annual_profection(&natal, leap_birthday, &options).expect("age 20 leap");
    assert_eq!(p_leap.age_years(), 20);
    assert_eq!(p_leap.house().get(), (20 % 12) + 1);

    // Цель раньше даты рождения по UTC — типизированная ошибка Input.
    let pre_birth = utc_moment(2000, 2, 28, 23, 59, 59).utc();
    let error =
        annual_profection(&natal, pre_birth, &options).expect_err("target before birth must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "profections.target",
            ..
        })
    ));
    let error_monthly = monthly_profection(&natal, pre_birth, &options)
        .expect_err("monthly target before birth must fail");
    assert!(matches!(
        error_monthly,
        Error::Input(InputError::InvalidValue {
            field: "profections.target",
            ..
        })
    ));
}

#[test]
fn sidereal_and_draconic_signs_follow_natal_zodiac() {
    let (_dir, ephemeris) = open_vendor();
    let options = ProfectionOptions::default();
    let target_birth = utc_moment(1990, 6, 15, 12, 0, 0).utc();
    let target_30 = utc_moment(2020, 6, 15, 12, 0, 0).utc();
    let target_monthly = utc_moment(2020, 10, 15, 12, 0, 0).utc();

    for zodiac in [
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::MeanNorth),
    ] {
        let natal = build_natal(
            &ephemeris,
            "1990-06-15T12:00:00",
            51.5,
            0.0,
            ChartOptions::new().zodiac(zodiac),
        );
        let p0 = annual_profection(&natal, target_birth, &options).expect("annual age 0");
        assert_eq!(p0.sign(), natal.ascendant().sign());
        assert_eq!(p0.lord(), sign_lord(natal.ascendant().sign()));

        let p30 = annual_profection(&natal, target_30, &options).expect("annual age 30");
        assert_eq!(p30.house().get(), 7);
        assert_eq!(p30.sign(), expected_sign(&natal, 7));
        assert_eq!(p30.lord(), sign_lord(expected_sign(&natal, 7)));

        let monthly = monthly_profection(&natal, target_monthly, &options).expect("monthly age 30");
        assert_eq!(monthly.month_index(), Some(4));
        assert_eq!(monthly.house().get(), 11);
        assert_eq!(monthly.sign(), expected_sign(&natal, 11));
        assert_eq!(monthly.lord(), sign_lord(expected_sign(&natal, 11)));
    }
}

#[cfg(feature = "serde")]
#[test]
fn profection_serde_roundtrip_and_validation() {
    use genitura_predictive::{Profection, ProfectionPeriod};

    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-02-15T12:15:15",
        51.4,
        0.1,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();
    let target = utc_moment(2020, 3, 1, 12, 0, 0).utc();
    let annual = annual_profection(&natal, target, &options).expect("annual");
    let monthly = monthly_profection(&natal, target, &options).expect("monthly");

    // Options: пустой объект, неизвестные поля отклоняются.
    assert_eq!(
        serde_json::to_value(options).expect("options json"),
        serde_json::json!({})
    );
    let options_back: ProfectionOptions =
        serde_json::from_value(serde_json::json!({})).expect("options roundtrip");
    assert_eq!(options_back, options);
    assert!(serde_json::from_value::<ProfectionOptions>(serde_json::json!({"x": 1})).is_err());

    for profection in [&annual, &monthly] {
        let value = serde_json::to_value(profection).expect("profection json");
        assert_eq!(value["schema_version"], 1);
        let back: Profection = serde_json::from_value(value.clone()).expect("roundtrip");
        assert_eq!(&back, profection);
        let debug = format!("{profection:?}");
        assert!(debug.contains("<redacted>"));
    }

    let value = serde_json::to_value(&annual).expect("annual json");
    let mut bad = value.clone();
    bad["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<Profection>(bad).is_err());

    let mut bad = value.clone();
    let wrong_house = if annual.house().get() == 12 { 11 } else { 12 };
    bad["house"] = serde_json::json!(wrong_house);
    assert!(serde_json::from_value::<Profection>(bad).is_err());

    let mut bad = value.clone();
    let wrong_lord = if annual.lord() == Some(genitura_core::ClassicalPlanet::Sun) {
        "Moon"
    } else {
        "Sun"
    };
    bad["lord"] = serde_json::json!(wrong_lord);
    assert!(serde_json::from_value::<Profection>(bad).is_err());

    let mut bad = value.clone();
    let start = bad["period"]["start_utc"].clone();
    bad["period"]["end_utc"] = start;
    assert!(serde_json::from_value::<Profection>(bad).is_err());

    let mut bad = value.clone();
    bad["month_index"] = serde_json::json!(0);
    assert!(serde_json::from_value::<Profection>(bad).is_err());

    let period_value = serde_json::to_value(annual.period()).expect("period json");
    let period_back: ProfectionPeriod =
        serde_json::from_value(period_value).expect("period roundtrip");
    assert_eq!(period_back, annual.period());
    assert!(
        serde_json::from_value::<ProfectionPeriod>(serde_json::json!({
            "start_utc": 2_460_000.0,
            "end_utc": 2_460_000.0
        }))
        .is_err()
    );
}

fn expected_sign_from(base_longitude: EclipticLongitude, house_number: u8) -> Sign {
    EclipticLongitude::from_degrees(base_longitude.degrees() + 30.0 * f64::from(house_number - 1))
        .expect("longitude")
        .sign()
}

#[test]
fn daily_profection_walks_days_and_resets_at_monthly_boundary() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();

    // День годовщины: месяц 0, годовой/месячный дом 7, день 0.
    let start = utc_moment(2020, 6, 15, 12, 0, 0).utc();
    let p = daily_profection(&natal, start, &options).expect("daily day 0");
    assert_eq!(p.level(), ProfectionLevel::Daily);
    assert_eq!(p.anchor(), ProfectionAnchor::Ascendant);
    assert_eq!(p.age_years(), 30);
    assert_eq!(p.month_index(), Some(0));
    assert_eq!(p.day_index(), Some(0));
    assert_eq!(p.hour_index(), None);
    assert_eq!(p.house().get(), 7);
    assert_eq!(p.sign(), expected_sign(&natal, 7));
    assert_eq!(p.lord(), sign_lord(expected_sign(&natal, 7)));
    assert_eq!(p.period().start_utc(), utc_date_jd(2020, 6, 15));
    assert_eq!(p.period().end_utc(), utc_date_jd(2020, 6, 16));

    // 16 июня 00:00 — полный день 1, дом 8.
    let next_day = utc_moment(2020, 6, 16, 0, 0, 0).utc();
    let p1 = daily_profection(&natal, next_day, &options).expect("daily day 1");
    assert_eq!(p1.month_index(), Some(0));
    assert_eq!(p1.day_index(), Some(1));
    assert_eq!(p1.house().get(), 8);
    assert_eq!(p1.period().start_utc(), utc_date_jd(2020, 6, 16));
    assert_eq!(p1.period().end_utc(), utc_date_jd(2020, 6, 17));

    // За секунду до полуночи — ещё день 0, в полночь — день 1.
    let before_midnight = utc_moment(2020, 6, 15, 23, 59, 59).utc();
    let p_before = daily_profection(&natal, before_midnight, &options).expect("daily late");
    assert_eq!(p_before.day_index(), Some(0));
    assert_eq!(p_before.house().get(), 7);

    // 27 июня: 12 полных дней → дом снова 7.
    let day12 = utc_moment(2020, 6, 27, 0, 0, 0).utc();
    let p12 = daily_profection(&natal, day12, &options).expect("daily day 12");
    assert_eq!(p12.day_index(), Some(12));
    assert_eq!(p12.house().get(), 7);

    // Последний день месячного периода (14 июля): 29 полных дней от 15 июня.
    let last_june_month = utc_moment(2020, 7, 14, 23, 59, 59).utc();
    let p_last = daily_profection(&natal, last_june_month, &options).expect("daily month end");
    assert_eq!(p_last.month_index(), Some(0));
    assert_eq!(p_last.day_index(), Some(29));
    let monthly_house = 7u8;
    let expected_last_house = (monthly_house - 1 + 29 % 12) % 12 + 1;
    assert_eq!(p_last.house().get(), expected_last_house);
    assert_eq!(p_last.sign(), expected_sign(&natal, expected_last_house));
    assert_eq!(p_last.lord(), sign_lord(p_last.sign()));
    assert_eq!(p_last.period().start_utc(), utc_date_jd(2020, 7, 14));
    assert_eq!(p_last.period().end_utc(), utc_date_jd(2020, 7, 15));

    // Переход через месячную границу: 15 июля — месяц 1, дом 8, день 0.
    let next_month = utc_moment(2020, 7, 15, 0, 0, 0).utc();
    let p_next = daily_profection(&natal, next_month, &options).expect("daily new month");
    assert_eq!(p_next.month_index(), Some(1));
    assert_eq!(p_next.day_index(), Some(0));
    assert_eq!(p_next.house().get(), 8);
    assert_eq!(p_next.sign(), expected_sign(&natal, 8));
    assert_eq!(p_next.period().start_utc(), utc_date_jd(2020, 7, 15));
    assert_eq!(p_next.period().end_utc(), utc_date_jd(2020, 7, 16));

    // Переход через годовую границу: 15 июня 2021 — возраст 31, дом 8, день 0.
    let next_year = utc_moment(2021, 6, 15, 0, 0, 0).utc();
    let p_year = daily_profection(&natal, next_year, &options).expect("daily new year");
    assert_eq!(p_year.age_years(), 31);
    assert_eq!(p_year.month_index(), Some(0));
    assert_eq!(p_year.day_index(), Some(0));
    assert_eq!(p_year.house().get(), 8);
}

#[test]
fn daily_profection_handles_31_day_month_max_day_index() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-01-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();
    // Месяц 0 — с 15 января по 15 февраля (31 день), 14 февраля — day_index 30.
    let target = utc_moment(2020, 2, 14, 23, 0, 0).utc();
    let p = daily_profection(&natal, target, &options).expect("daily day 30");
    assert_eq!(p.month_index(), Some(0));
    assert_eq!(p.day_index(), Some(30));
    let annual_house = (30 % 12) + 1;
    let expected_house = u8::try_from((annual_house - 1 + 30 % 12) % 12 + 1).expect("house");
    assert_eq!(p.house().get(), expected_house);
    assert_eq!(p.period().start_utc(), utc_date_jd(2020, 2, 14));
    assert_eq!(p.period().end_utc(), utc_date_jd(2020, 2, 15));
}

#[test]
fn hourly_profection_walks_hours_and_crosses_day_boundary() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = ProfectionOptions::default();
    // 15 июня 2020: месяц 0, день 0, дневной дом 7.
    let target0 = utc_moment(2020, 6, 15, 0, 0, 0).utc();
    let p0 = hourly_profection(&natal, target0, &options).expect("hourly hour 0");
    assert_eq!(p0.level(), ProfectionLevel::Hourly);
    assert_eq!(p0.month_index(), Some(0));
    assert_eq!(p0.day_index(), Some(0));
    assert_eq!(p0.hour_index(), Some(0));
    assert_eq!(p0.house().get(), 7);
    assert_eq!(
        p0.period().start_utc(),
        utc_moment(2020, 6, 15, 0, 0, 0).utc()
    );
    assert_eq!(
        p0.period().end_utc(),
        utc_moment(2020, 6, 15, 1, 0, 0).utc()
    );

    // 12-й час: (7 − 1 + 12 mod 12) mod 12 + 1 = 7.
    let target12 = utc_moment(2020, 6, 15, 12, 0, 0).utc();
    let p12 = hourly_profection(&natal, target12, &options).expect("hourly hour 12");
    assert_eq!(p12.hour_index(), Some(12));
    assert_eq!(p12.house().get(), 7);
    assert_eq!(
        p12.period().start_utc(),
        utc_moment(2020, 6, 15, 12, 0, 0).utc()
    );
    assert_eq!(
        p12.period().end_utc(),
        utc_moment(2020, 6, 15, 13, 0, 0).utc()
    );

    // 13:00 — час 13 (проверка округления f64 на границе часа), дом 8.
    let target13 = utc_moment(2020, 6, 15, 13, 0, 0).utc();
    let p13 = hourly_profection(&natal, target13, &options).expect("hourly hour 13");
    assert_eq!(p13.hour_index(), Some(13));
    assert_eq!(p13.house().get(), 8);
    assert_eq!(
        p13.period().start_utc(),
        utc_moment(2020, 6, 15, 13, 0, 0).utc()
    );
    assert_eq!(
        p13.period().end_utc(),
        utc_moment(2020, 6, 15, 14, 0, 0).utc()
    );

    // Внутри часа и за секунду до следующего — тот же час 13.
    let inside = utc_moment(2020, 6, 15, 13, 59, 59).utc();
    let p_inside = hourly_profection(&natal, inside, &options).expect("hourly inside");
    assert_eq!(p_inside.hour_index(), Some(13));
    assert_eq!(p_inside.house().get(), 8);
    assert_eq!(p_inside.period(), p13.period());

    // 23:59:59 — час 23, дом (7 − 1 + 11) mod 12 + 1 = 6, конец периода — следующие сутки.
    let late = utc_moment(2020, 6, 15, 23, 59, 59).utc();
    let p23 = hourly_profection(&natal, late, &options).expect("hourly hour 23");
    assert_eq!(p23.hour_index(), Some(23));
    assert_eq!(p23.house().get(), 6);
    assert_eq!(
        p23.period().start_utc(),
        utc_moment(2020, 6, 15, 23, 0, 0).utc()
    );
    assert_eq!(
        p23.period().end_utc(),
        utc_moment(2020, 6, 16, 0, 0, 0).utc()
    );

    // Переход через сутки: 16 июня 00:00 — день 1, дом 8, час 0.
    let next_day = utc_moment(2020, 6, 16, 0, 0, 0).utc();
    let p_next = hourly_profection(&natal, next_day, &options).expect("hourly next day");
    assert_eq!(p_next.day_index(), Some(1));
    assert_eq!(p_next.hour_index(), Some(0));
    assert_eq!(p_next.house().get(), 8);
    assert_eq!(p_next.sign(), expected_sign(&natal, 8));
    assert_eq!(
        p_next.period().start_utc(),
        utc_moment(2020, 6, 16, 0, 0, 0).utc()
    );
    assert_eq!(
        p_next.period().end_utc(),
        utc_moment(2020, 6, 16, 1, 0, 0).utc()
    );

    // Generic profection() совпадает со специализированной функцией.
    let generic =
        profection(&natal, target13, ProfectionLevel::Hourly, &options).expect("generic hourly");
    assert_eq!(generic, p13);
}

#[test]
fn profection_anchors_moon_sun_and_lots() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let target_birth = utc_moment(1990, 6, 15, 12, 0, 0).utc();
    let target_30 = utc_moment(2020, 6, 15, 12, 0, 0).utc();

    let moon = natal
        .position(ChartPoint::Body(Body::Moon))
        .expect("Moon position")
        .longitude();
    let sun = natal
        .position(ChartPoint::Body(Body::Sun))
        .expect("Sun position")
        .longitude();
    let fortune = natal
        .position(ChartPoint::Lot(LotKind::Fortune))
        .expect("Fortune position")
        .longitude();
    let cases = [
        (ProfectionAnchor::Moon, moon),
        (ProfectionAnchor::Sun, sun),
        (ProfectionAnchor::Lot(LotKind::Fortune), fortune),
    ];
    for (anchor, base_longitude) in cases {
        let options = ProfectionOptions::new().anchor(anchor);
        assert_eq!(options.get_anchor(), anchor);
        let p0 = annual_profection(&natal, target_birth, &options).expect("anchor age 0");
        assert_eq!(p0.anchor(), anchor);
        assert_eq!(p0.house().get(), 1);
        assert_eq!(p0.sign(), base_longitude.sign());
        assert_eq!(p0.lord(), sign_lord(base_longitude.sign()));

        let p30 = annual_profection(&natal, target_30, &options).expect("anchor age 30");
        assert_eq!(p30.anchor(), anchor);
        assert_eq!(p30.house().get(), 7);
        assert_eq!(p30.sign(), expected_sign_from(base_longitude, 7));
        assert_eq!(p30.lord(), sign_lord(expected_sign_from(base_longitude, 7)));

        let monthly =
            monthly_profection(&natal, utc_moment(2020, 10, 15, 12, 0, 0).utc(), &options)
                .expect("anchor monthly");
        assert_eq!(monthly.anchor(), anchor);
        assert_eq!(monthly.house().get(), 11);
        assert_eq!(monthly.sign(), expected_sign_from(base_longitude, 11));

        let daily = daily_profection(&natal, utc_moment(2020, 6, 16, 0, 0, 0).utc(), &options)
            .expect("anchor daily");
        assert_eq!(daily.anchor(), anchor);
        assert_eq!(daily.house().get(), 8);
        assert_eq!(daily.sign(), expected_sign_from(base_longitude, 8));
    }

    // Default — Ascendant; опора без изменения — знак ASC.
    assert_eq!(
        ProfectionOptions::default().get_anchor(),
        ProfectionAnchor::Ascendant
    );
    let default_p = annual_profection(&natal, target_birth, &ProfectionOptions::default())
        .expect("default anchor");
    assert_eq!(default_p.anchor(), ProfectionAnchor::Ascendant);
    assert_eq!(default_p.sign(), natal.ascendant().sign());
}

#[test]
fn missing_anchor_point_returns_input_error() {
    let (_dir, ephemeris) = open_vendor();
    let points = PointSet::default_chart().without(genitura_core::EphemerisPoint::Body(Body::Moon));
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().points(points),
    );
    assert!(natal.position(ChartPoint::Body(Body::Moon)).is_none());
    let options = ProfectionOptions::new().anchor(ProfectionAnchor::Moon);
    let target = utc_moment(1990, 6, 15, 12, 0, 0).utc();
    let error =
        annual_profection(&natal, target, &options).expect_err("missing Moon anchor must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "profections.anchor",
            ..
        })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn daily_hourly_and_anchor_serde_roundtrip_and_validation() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-02-15T12:15:15",
        51.4,
        0.1,
        ChartOptions::new(),
    );
    let target = utc_moment(2020, 3, 1, 13, 30, 0).utc();

    // Опции: default сериализуется как {}, старый JSON читается с Ascendant.
    let default_options = ProfectionOptions::default();
    assert_eq!(
        serde_json::to_value(default_options).expect("default options json"),
        serde_json::json!({})
    );
    let moon_options = ProfectionOptions::new().anchor(ProfectionAnchor::Moon);
    assert_eq!(
        serde_json::to_value(moon_options).expect("moon options json"),
        serde_json::json!({"anchor": "Moon"})
    );
    let lot_options = ProfectionOptions::new().anchor(ProfectionAnchor::Lot(LotKind::Fortune));
    let lot_json = serde_json::to_value(lot_options).expect("lot options json");
    assert_eq!(lot_json, serde_json::json!({"anchor": {"Lot": "Fortune"}}));
    let lot_back: ProfectionOptions =
        serde_json::from_value(lot_json).expect("lot options roundtrip");
    assert_eq!(lot_back, lot_options);
    assert!(serde_json::from_value::<ProfectionOptions>(serde_json::json!({"x": 1})).is_err());
    assert!(
        serde_json::from_value::<ProfectionOptions>(serde_json::json!({"anchor": "Bogus"}))
            .is_err()
    );

    let daily = daily_profection(&natal, target, &default_options).expect("daily");
    let hourly = hourly_profection(&natal, target, &default_options).expect("hourly");
    let monthly = monthly_profection(&natal, target, &default_options).expect("monthly");
    let annual = annual_profection(&natal, target, &default_options).expect("annual");
    let hourly_moon = hourly_profection(&natal, target, &moon_options).expect("hourly moon");

    for profection in [&daily, &hourly, &monthly, &annual, &hourly_moon] {
        let value = serde_json::to_value(profection).expect("profection json");
        assert_eq!(value["schema_version"], 1);
        let back: genitura_predictive::Profection =
            serde_json::from_value(value.clone()).expect("profection roundtrip");
        assert_eq!(&back, profection);
        let debug = format!("{profection:?}");
        assert!(debug.contains("<redacted>"));
    }

    // Старый JSON без anchor/day_index/hour_index читается с разумными
    // умолчаниями (Ascendant, None, None).
    let mut old_annual = serde_json::to_value(&annual).expect("annual json");
    let object = old_annual.as_object_mut().expect("object");
    object.remove("anchor");
    object.remove("day_index");
    object.remove("hour_index");
    let old_back: genitura_predictive::Profection =
        serde_json::from_value(old_annual).expect("old annual json");
    assert_eq!(old_back, annual);
    assert_eq!(old_back.anchor(), ProfectionAnchor::Ascendant);
    assert_eq!(old_back.day_index(), None);
    assert_eq!(old_back.hour_index(), None);

    let mut old_monthly = serde_json::to_value(&monthly).expect("monthly json");
    let object = old_monthly.as_object_mut().expect("object");
    object.remove("anchor");
    object.remove("day_index");
    object.remove("hour_index");
    let old_monthly_back: genitura_predictive::Profection =
        serde_json::from_value(old_monthly).expect("old monthly json");
    assert_eq!(old_monthly_back, monthly);

    // Негативные случаи для дневной/часовой профекции.
    let daily_value = serde_json::to_value(&daily).expect("daily json");
    let mut bad = daily_value.clone();
    bad.as_object_mut().unwrap().remove("day_index");
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = daily_value.clone();
    bad["day_index"] = serde_json::json!(31);
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = daily_value.clone();
    bad["hour_index"] = serde_json::json!(0);
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = daily_value.clone();
    bad["house"] = serde_json::json!(12);
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = daily_value.clone();
    let start = bad["period"]["start_utc"].clone();
    bad["period"]["end_utc"] = start;
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = daily_value;
    bad.as_object_mut().unwrap().remove("level");
    bad["level"] = serde_json::json!("Hourly");
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());

    let hourly_value = serde_json::to_value(&hourly).expect("hourly json");
    let mut bad = hourly_value.clone();
    bad.as_object_mut().unwrap().remove("hour_index");
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = hourly_value.clone();
    bad["hour_index"] = serde_json::json!(24);
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = hourly_value.clone();
    let start = bad["period"]["start_utc"].clone();
    bad["period"]["end_utc"] = start;
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
    let mut bad = hourly_value;
    bad["period"]["end_utc"] =
        serde_json::json!(bad["period"]["start_utc"].as_f64().unwrap() + 1.0);
    assert!(serde_json::from_value::<genitura_predictive::Profection>(bad).is_err());
}

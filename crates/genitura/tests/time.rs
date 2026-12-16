use genitura::prelude::*;
use genitura::time::days_in_month;
use genitura::{InputError, civil_from_julian_date, delta_t, julian_date_from_civil};

fn civil(text: &str) -> CivilDateTime {
    CivilDateTime::parse_iso(text).expect("valid civil datetime")
}

fn iana(name: &str) -> TimeZone {
    TimeZone::Iana(TzId::new(name).expect("valid IANA zone"))
}

fn observer(latitude: f64, longitude: f64) -> Observer {
    let lat = GeographicLatitude::from_degrees(latitude).unwrap();
    let lon = GeographicLongitude::from_degrees(longitude).unwrap();
    Observer::new(lat, lon, 0.0).unwrap()
}

fn jd_seconds_diff(a: f64, b: f64) -> f64 {
    (a - b) * 86_400.0
}

fn assert_jd_close_seconds(actual: f64, expected: f64, tol_seconds: f64) {
    let diff = jd_seconds_diff(actual, expected).abs();
    assert!(
        diff <= tol_seconds,
        "JD difference {diff} s exceeds {tol_seconds} s (actual {actual}, expected {expected})"
    );
}

fn utc_jd(text: &str) -> JulianDate<Utc> {
    JulianDate::<Utc>::from_jd(civil(text).julian_date()).unwrap()
}

fn tt_jd(text: &str) -> JulianDate<Tt> {
    JulianDate::<Tt>::from_jd(civil(text).julian_date()).unwrap()
}

fn assert_send_sync<T: Send + Sync>() {}
fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn jd_civil_known_dates_and_leap_years() {
    assert_eq!(
        julian_date_from_civil(&civil("2000-01-01T12:00:00")),
        2_451_545.0
    );
    assert_eq!(
        julian_date_from_civil(&civil("2000-01-01T00:00:00")),
        2_451_544.5
    );
    assert_eq!(
        julian_date_from_civil(&civil("1600-01-01T00:00:00")),
        2_305_447.5
    );
    assert_eq!(
        julian_date_from_civil(&civil("2400-12-31T00:00:00")),
        2_598_006.5
    );
    assert_eq!(
        julian_date_from_civil(&civil("2401-01-01T00:00:00")),
        2_598_007.5
    );

    assert_eq!(
        civil_from_julian_date(2_451_545.0).unwrap(),
        civil("2000-01-01T12:00:00")
    );
    assert_eq!(
        civil_from_julian_date(2_305_447.5).unwrap(),
        civil("1600-01-01T00:00:00")
    );
    assert_eq!(
        civil_from_julian_date(2_598_006.5).unwrap(),
        civil("2400-12-31T00:00:00")
    );

    // Пролептический григорианский календарь: 2000 и 2400 — високосные,
    // 1900 и 2100 — нет.
    assert!(CivilDateTime::new(2000, 2, 29, 0, 0, 0).is_ok());
    assert!(CivilDateTime::new(1900, 2, 29, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(2100, 2, 29, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(2400, 2, 29, 0, 0, 0).is_ok());

    // Дробная часть секунды.
    let fractional = civil("2000-01-01T12:00:00.5");
    assert_eq!(fractional.nanosecond(), 500_000_000);
    assert_jd_close_seconds(
        julian_date_from_civil(&fractional),
        2_451_545.0 + 0.5 / 86_400.0,
        1e-6,
    );
}

#[test]
fn civil_datetime_validation_and_strict_iso() {
    let invalid_components = [
        (2024, 13, 1, 0, 0, 0),
        (2024, 0, 1, 0, 0, 0),
        (2024, 1, 0, 0, 0, 0),
        (2024, 4, 31, 0, 0, 0),
        (1900, 2, 29, 0, 0, 0),
        (2024, 1, 1, 24, 0, 0),
        (2024, 1, 1, 0, 60, 0),
        (2024, 1, 1, 0, 0, 60),
        (10_000, 1, 1, 0, 0, 0),
        (-10_000, 1, 1, 0, 0, 0),
    ];
    for (y, m, d, h, min, s) in invalid_components {
        assert!(
            matches!(
                CivilDateTime::new(y, m, d, h, min, s),
                Err(Error::Time(TimeError::InvalidCivilDateTime))
            ),
            "{y}-{m}-{d} {h}:{min}:{s}"
        );
    }
    assert!(CivilDateTime::new(2024, 2, 29, 23, 59, 59).is_ok());
    let with_nano = civil("2024-02-29T23:59:59")
        .with_nanosecond(999_999_999)
        .unwrap();
    assert_eq!(with_nano.nanosecond(), 999_999_999);
    assert!(matches!(
        with_nano.with_nanosecond(1_000_000_000),
        Err(Error::Time(TimeError::InvalidCivilDateTime))
    ));

    for text in [
        "",
        "2020-01-01",
        "2020-01-01T00:00:00Z",
        "2020-01-01 00:00:00",
        "2020-01-01T00:00:00.",
        "2020-01-01T00:00:00.1234567890",
        "2020-01-01T00:00:00+03:00",
        "2020-01-01T00:00:00é",
        "2020-01-01T00:00:0é",
        "это не дата",
        &"9".repeat(10_000),
    ] {
        assert!(
            matches!(
                CivilDateTime::parse_iso(text),
                Err(Error::Time(TimeError::InvalidFormat))
            ),
            "{text:?}"
        );
    }

    for text in [
        "1900-02-29T00:00:00",
        "2100-02-29T00:00:00",
        "2020-13-01T00:00:00",
        "2020-01-01T24:00:00",
        "2020-01-01T23:59:60",
    ] {
        assert!(
            matches!(
                CivilDateTime::parse_iso(text),
                Err(Error::Time(TimeError::InvalidCivilDateTime))
            ),
            "{text:?}"
        );
        let error = CivilDateTime::parse_iso(text).unwrap_err();
        let display = error.to_string();
        assert!(!display.contains(text), "error must not echo raw input");
    }

    assert_eq!(
        CivilDateTime::parse_iso("2024-02-29T23:59:59.5")
            .unwrap()
            .nanosecond(),
        500_000_000
    );
    assert_eq!(
        CivilDateTime::parse_iso("2024-02-29T23:59:59.123456789")
            .unwrap()
            .nanosecond(),
        123_456_789
    );
}

#[test]
fn tzid_and_fixed_offset_validation() {
    for name in [
        "Europe/Moscow",
        "America/New_York",
        "Asia/Kolkata",
        "Australia/Lord_Howe",
        "UTC",
    ] {
        let id = TzId::new(name).unwrap();
        assert_eq!(id.as_str(), name);
        assert_eq!(id.to_string(), name);
    }

    for bad in [
        "",
        "../etc/passwd",
        "/etc/localtime",
        "Europe/Moscow/..",
        "europe/moscow",
        "Europe/Not_A_Zone",
        "Europe/Moscow\0",
        "Europe/Moscow ",
        "Europe\\Moscow",
        "Европа/Москва",
        &"A".repeat(100),
    ] {
        let error = TzId::new(bad).unwrap_err();
        assert!(matches!(error, Error::Time(TimeError::UnknownTimeZone)));
        let display = error.to_string();
        assert!(!display.is_empty());
        if !bad.is_empty() {
            assert!(!display.contains(bad), "raw input echoed: {display}");
        }
    }

    assert_eq!(FixedOffset::from_seconds(0).unwrap().seconds(), 0);
    assert_eq!(FixedOffset::from_seconds(19_800).unwrap().seconds(), 19_800);
    assert_eq!(
        FixedOffset::from_seconds(-18_000).unwrap().seconds(),
        -18_000
    );
    assert_eq!(FixedOffset::from_seconds(86_399).unwrap().seconds(), 86_399);
    assert_eq!(
        FixedOffset::from_seconds(-86_399).unwrap().seconds(),
        -86_399
    );
    for bad in [86_400, -86_400, i32::MAX, i32::MIN] {
        assert!(matches!(
            FixedOffset::from_seconds(bad),
            Err(Error::Time(TimeError::InvalidOffset))
        ));
    }
}

#[test]
fn ambiguity_policy_axes_are_independent() {
    let default = AmbiguityPolicy::default();
    assert_eq!(default.fold_choice(), FoldChoice::Reject);
    assert_eq!(default.gap_choice(), GapChoice::Reject);

    let fold_later = default.on_fold(FoldChoice::Later);
    assert_eq!(fold_later.fold_choice(), FoldChoice::Later);
    assert_eq!(fold_later.gap_choice(), GapChoice::Reject);

    let gap_forward = default.on_gap(GapChoice::ShiftForward);
    assert_eq!(gap_forward.fold_choice(), FoldChoice::Reject);
    assert_eq!(gap_forward.gap_choice(), GapChoice::ShiftForward);

    let both = default
        .on_fold(FoldChoice::Earlier)
        .on_gap(GapChoice::ShiftForward);
    assert_eq!(both.fold_choice(), FoldChoice::Earlier);
    assert_eq!(both.gap_choice(), GapChoice::ShiftForward);
}

#[test]
fn new_york_gap_and_fold() {
    let zone = iana("America/New_York");

    // Gap: 2021-03-14 02:30 не существует (переход EST→EDT).
    let gap = civil("2021-03-14T02:30:00");
    let error = Moment::from_local(gap, zone.clone(), None, AmbiguityPolicy::default())
        .expect_err("gap must be rejected by default");
    match error {
        Error::Time(TimeError::NonExistentLocalTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond,
            zone: ref error_zone,
        }) => {
            assert_eq!(
                (year, month, day, hour, minute, second, nanosecond),
                (2021, 3, 14, 2, 30, 0, 0)
            );
            assert_eq!(error_zone, "America/New_York");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Независимость: политика fold не открывает gap.
    let fold_only = AmbiguityPolicy::default().on_fold(FoldChoice::Earlier);
    assert!(matches!(
        Moment::from_local(gap, zone.clone(), None, fold_only),
        Err(Error::Time(TimeError::NonExistentLocalTime { .. }))
    ));

    // GapChoice::ShiftForward: 02:30 → 03:30 EDT (UTC−4) = 07:30 UTC.
    let gap_policy = AmbiguityPolicy::default().on_gap(GapChoice::ShiftForward);
    let shifted = Moment::from_local(gap, zone.clone(), None, gap_policy).unwrap();
    assert_eq!(
        shifted.resolution().kind(),
        ResolutionKind::GapShiftedForward
    );
    assert_eq!(shifted.resolution().utc_offset_seconds(), Some(-4 * 3600));
    assert_jd_close_seconds(
        shifted.utc().to_jd(),
        civil("2021-03-14T07:30:00").julian_date(),
        0.001,
    );
    assert!(shifted.warnings().is_empty());

    // Fold: 2021-11-07 01:30 повторяется (EDT −4, затем EST −5).
    let fold = civil("2021-11-07T01:30:00");
    let error = Moment::from_local(fold, zone.clone(), None, AmbiguityPolicy::default())
        .expect_err("fold must be rejected by default");
    match error {
        Error::Time(TimeError::AmbiguousLocalTime {
            earlier_offset_seconds,
            later_offset_seconds,
            zone: ref error_zone,
            year,
            month,
            day,
            hour,
            minute,
            ..
        }) => {
            assert_eq!(earlier_offset_seconds, -4 * 3600);
            assert_eq!(later_offset_seconds, -5 * 3600);
            assert_eq!(error_zone, "America/New_York");
            assert_eq!((year, month, day, hour, minute), (2021, 11, 7, 1, 30));
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Независимость: политика gap не открывает fold.
    let gap_only = AmbiguityPolicy::default().on_gap(GapChoice::ShiftForward);
    assert!(matches!(
        Moment::from_local(fold, zone.clone(), None, gap_only),
        Err(Error::Time(TimeError::AmbiguousLocalTime { .. }))
    ));

    let earlier = Moment::from_local(
        fold,
        zone.clone(),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Earlier),
    )
    .unwrap();
    assert_eq!(earlier.resolution().kind(), ResolutionKind::FoldEarlier);
    assert_eq!(earlier.resolution().utc_offset_seconds(), Some(-4 * 3600));
    assert_jd_close_seconds(
        earlier.utc().to_jd(),
        civil("2021-11-07T05:30:00").julian_date(),
        0.001,
    );

    let later = Moment::from_local(
        fold,
        zone,
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Later),
    )
    .unwrap();
    assert_eq!(later.resolution().kind(), ResolutionKind::FoldLater);
    assert_eq!(later.resolution().utc_offset_seconds(), Some(-5 * 3600));
    assert_jd_close_seconds(
        later.utc().to_jd(),
        civil("2021-11-07T06:30:00").julian_date(),
        0.001,
    );
    assert_jd_close_seconds(
        later.utc().to_jd() - earlier.utc().to_jd(),
        3600.0 / 86_400.0,
        0.001,
    );

    // Примеры из ADR §10.1: 2024-03-10 gap и 2024-11-03 fold.
    let gap_2024 = Moment::from_local(
        civil("2024-03-10T02:30:00"),
        iana("America/New_York"),
        None,
        AmbiguityPolicy::default().on_gap(GapChoice::ShiftForward),
    )
    .unwrap();
    assert_jd_close_seconds(
        gap_2024.utc().to_jd(),
        civil("2024-03-10T07:30:00").julian_date(),
        0.001,
    );
    assert_eq!(gap_2024.resolution().utc_offset_seconds(), Some(-4 * 3600));

    let fold_2024_earlier = Moment::from_local(
        civil("2024-11-03T01:30:00"),
        iana("America/New_York"),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Earlier),
    )
    .unwrap();
    let fold_2024_later = Moment::from_local(
        civil("2024-11-03T01:30:00"),
        iana("America/New_York"),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Later),
    )
    .unwrap();
    assert_eq!(
        fold_2024_earlier.resolution().utc_offset_seconds(),
        Some(-4 * 3600)
    );
    assert_eq!(
        fold_2024_later.resolution().utc_offset_seconds(),
        Some(-5 * 3600)
    );
}

#[test]
fn moscow_historical_and_dst() {
    let moscow = iana("Europe/Moscow");

    let winter_2010 = Moment::from_local(
        civil("2010-01-15T12:00:00"),
        moscow.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        winter_2010.resolution().utc_offset_seconds(),
        Some(3 * 3600)
    );

    let summer_2010 = Moment::from_local(
        civil("2010-07-15T12:00:00"),
        moscow.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        summer_2010.resolution().utc_offset_seconds(),
        Some(4 * 3600)
    );

    // 2011–2014: постоянное «декретное» летнее время UTC+4.
    let permanent_2012 = Moment::from_local(
        civil("2012-01-15T12:00:00"),
        moscow.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        permanent_2012.resolution().utc_offset_seconds(),
        Some(4 * 3600)
    );

    let before_2014 = Moment::from_local(
        civil("2014-10-25T12:00:00"),
        moscow.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        before_2014.resolution().utc_offset_seconds(),
        Some(4 * 3600)
    );

    // 2014-10-26 01:30: fold при переводе часов назад (UTC+4 → UTC+3).
    let fold_civil = civil("2014-10-26T01:30:00");
    assert!(matches!(
        Moment::from_local(fold_civil, moscow.clone(), None, AmbiguityPolicy::default()),
        Err(Error::Time(TimeError::AmbiguousLocalTime {
            earlier_offset_seconds: 14_400,
            later_offset_seconds: 10_800,
            ..
        }))
    ));
    let earlier = Moment::from_local(
        fold_civil,
        moscow.clone(),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Earlier),
    )
    .unwrap();
    assert_eq!(earlier.resolution().utc_offset_seconds(), Some(4 * 3600));
    assert_jd_close_seconds(
        earlier.utc().to_jd(),
        civil("2014-10-25T21:30:00").julian_date(),
        0.001,
    );
    let later = Moment::from_local(
        fold_civil,
        moscow.clone(),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Later),
    )
    .unwrap();
    assert_eq!(later.resolution().utc_offset_seconds(), Some(3 * 3600));
    assert_jd_close_seconds(
        later.utc().to_jd(),
        civil("2014-10-25T22:30:00").julian_date(),
        0.001,
    );

    let after_fold = Moment::from_local(
        civil("2014-10-26T02:30:00"),
        moscow.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(after_fold.resolution().utc_offset_seconds(), Some(3 * 3600));

    let modern = Moment::from_local(
        civil("2024-07-15T12:30:00"),
        moscow.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(modern.resolution().kind(), ResolutionKind::Unambiguous);
    assert_eq!(modern.resolution().utc_offset_seconds(), Some(3 * 3600));
    assert_jd_close_seconds(
        modern.utc().to_jd(),
        civil("2024-07-15T09:30:00").julian_date(),
        0.001,
    );
    assert!(modern.warnings().is_empty());

    // История до 1972: смещение применяется к UT1 + ΔT, с предупреждением.
    let historical = Moment::from_local(
        civil("1950-01-01T12:00:00"),
        moscow,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(historical.resolution().utc_offset_seconds(), Some(3 * 3600));
    assert_eq!(historical.delta_t().source(), DeltaTSource::HistoricalTable);
    assert_jd_close_seconds(
        historical.ut1().to_jd(),
        civil("1950-01-01T09:00:00").julian_date(),
        0.001,
    );
    assert_eq!(historical.utc().to_jd(), historical.ut1().to_jd());
    assert_eq!(historical.warnings().len(), 1);
    assert!(matches!(
        historical.warnings()[0],
        Warning::Pre1972CivilTimeApproximation { year: 1950 }
    ));
    let delta_seconds = (historical.tt().to_jd() - historical.ut1().to_jd()) * 86_400.0;
    assert!((delta_seconds - historical.delta_t().seconds()).abs() < 0.002);
}

#[test]
fn kolkata_and_lord_howe() {
    let kolkata = iana("Asia/Kolkata");
    let m = Moment::from_local(
        civil("2024-07-15T12:00:00"),
        kolkata,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        m.resolution().utc_offset_seconds(),
        Some(5 * 3600 + 30 * 60)
    );
    assert_jd_close_seconds(
        m.utc().to_jd(),
        civil("2024-07-15T06:30:00").julian_date(),
        0.001,
    );

    let lord_howe = iana("Australia/Lord_Howe");
    let summer = Moment::from_local(
        civil("2024-01-15T12:00:00"),
        lord_howe.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(summer.resolution().utc_offset_seconds(), Some(11 * 3600));
    let winter = Moment::from_local(
        civil("2024-07-15T12:00:00"),
        lord_howe.clone(),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        winter.resolution().utc_offset_seconds(),
        Some(10 * 3600 + 30 * 60)
    );

    // 30-минутный gap: 2024-10-06 02:15 → 02:45 (+11:00) = 15:45 UTC предыдущего дня.
    let gap_civil = civil("2024-10-06T02:15:00");
    assert!(matches!(
        Moment::from_local(
            gap_civil,
            lord_howe.clone(),
            None,
            AmbiguityPolicy::default()
        ),
        Err(Error::Time(TimeError::NonExistentLocalTime { .. }))
    ));
    let gap_shifted = Moment::from_local(
        gap_civil,
        lord_howe.clone(),
        None,
        AmbiguityPolicy::default().on_gap(GapChoice::ShiftForward),
    )
    .unwrap();
    assert_eq!(
        gap_shifted.resolution().kind(),
        ResolutionKind::GapShiftedForward
    );
    assert_eq!(
        gap_shifted.resolution().utc_offset_seconds(),
        Some(11 * 3600)
    );
    assert_jd_close_seconds(
        gap_shifted.utc().to_jd(),
        civil("2024-10-05T15:45:00").julian_date(),
        0.001,
    );

    // 30-минутный fold 2024-04-07 01:45: +11:00 vs +10:30.
    let fold_civil = civil("2024-04-07T01:45:00");
    let earlier = Moment::from_local(
        fold_civil,
        lord_howe.clone(),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Earlier),
    )
    .unwrap();
    assert_eq!(earlier.resolution().utc_offset_seconds(), Some(11 * 3600));
    let later = Moment::from_local(
        fold_civil,
        lord_howe,
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Later),
    )
    .unwrap();
    assert_eq!(
        later.resolution().utc_offset_seconds(),
        Some(10 * 3600 + 30 * 60)
    );
    assert_jd_close_seconds(
        later.utc().to_jd() - earlier.utc().to_jd(),
        1800.0 / 86_400.0,
        0.001,
    );
}

#[test]
fn lmt_requires_observer_and_uses_longitude() {
    let moscow_observer = observer(55.7558, 37.6173);
    let civil_local = civil("2000-01-01T12:00:00");

    let error = Moment::from_local(civil_local, TimeZone::Lmt, None, AmbiguityPolicy::default())
        .expect_err("LMT requires observer");
    assert!(matches!(error, Error::Time(TimeError::LmtRequiresObserver)));

    let lmt = Moment::from_local(
        civil_local,
        TimeZone::Lmt,
        Some(&moscow_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(lmt.resolution().kind(), ResolutionKind::Lmt);
    assert_eq!(lmt.resolution().utc_offset_seconds(), None);
    assert!(lmt.warnings().is_empty());
    assert_eq!(lmt.delta_t().source(), DeltaTSource::ObservedEop);
    let expected_ut1 = civil_local.julian_date() - 37.6173 / 360.0;
    assert_jd_close_seconds(lmt.ut1().to_jd(), expected_ut1, 0.001);
    let delta_seconds = (lmt.tt().to_jd() - lmt.ut1().to_jd()) * 86_400.0;
    assert!((delta_seconds - lmt.delta_t().seconds()).abs() < 0.002);

    // Западная долгота: UT1 = LMT − (−75°)/15h = LMT + 5h.
    let west_observer = observer(40.0, -75.0);
    let west = Moment::from_local(
        civil_local,
        TimeZone::Lmt,
        Some(&west_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_jd_close_seconds(
        west.ut1().to_jd(),
        civil("2000-01-01T17:00:00").julian_date(),
        0.001,
    );

    // LMT до 1972: без Pre1972-предупреждения (LMT всегда через UT1+ΔT).
    let historical_observer = observer(55.7558, 37.6173);
    let historical_lmt = Moment::from_local(
        civil("1900-06-15T12:00:00"),
        TimeZone::Lmt,
        Some(&historical_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(historical_lmt.resolution().kind(), ResolutionKind::Lmt);
    assert_eq!(
        historical_lmt.delta_t().source(),
        DeltaTSource::HistoricalTable
    );
    assert!(historical_lmt.warnings().is_empty());
    let delta_seconds = (historical_lmt.tt().to_jd() - historical_lmt.ut1().to_jd()) * 86_400.0;
    assert!((delta_seconds - historical_lmt.delta_t().seconds()).abs() < 0.002);

    // LMT в будущем: прогнозная ΔT с предупреждением EstimatedDeltaT.
    let future_lmt = Moment::from_local(
        civil("2100-01-01T00:00:00"),
        TimeZone::Lmt,
        Some(&moscow_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(future_lmt.resolution().kind(), ResolutionKind::Lmt);
    assert_eq!(future_lmt.delta_t().source(), DeltaTSource::PolynomialModel);
    assert!(future_lmt.warnings().iter().any(|warning| matches!(
        warning,
        Warning::EstimatedDeltaT {
            source: DeltaTSource::PolynomialModel,
            ..
        }
    )));
}

#[test]
fn utc_tt_leap_seconds_and_1972_boundary() {
    // 2016-12-31 23:59:59 UTC: TAI−UTC = 36 → TT−UTC = 68.184 с.
    let before_leap = Moment::from_utc(utc_jd("2016-12-31T23:59:59")).unwrap();
    assert_jd_close_seconds(
        before_leap.tt().to_jd() - before_leap.utc().to_jd(),
        68.184 / 86_400.0,
        0.001,
    );
    let delta_before = before_leap.delta_t();
    assert_eq!(delta_before.source(), DeltaTSource::ObservedEop);
    // ΔT = 32.184 + 36 − DUT1; DUT1 непосредственно перед скачком ≈ −0.4087 с.
    assert!((delta_before.seconds() - 68.5927).abs() < 0.002);
    assert!((delta_before.uncertainty_seconds() - 0.02).abs() < 1e-12);
    assert!(before_leap.warnings().is_empty());
    let dut1_before = (before_leap.ut1().to_jd() - before_leap.utc().to_jd()) * 86_400.0;
    assert!((dut1_before + 0.4087).abs() < 0.003);

    // 2017-01-01 00:00:00 UTC: TAI−UTC = 37 → TT−UTC = 69.184 с.
    let after_leap = Moment::from_local(
        civil("2017-01-01T00:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_jd_close_seconds(
        after_leap.tt().to_jd() - after_leap.utc().to_jd(),
        69.184 / 86_400.0,
        0.001,
    );
    // ΔT = 32.184 + 37 − (+0.591287) = 68.592713 с — непрерывна через
    // високосную секунду, как и физическая TT − UT1.
    assert!((after_leap.delta_t().seconds() - 68.592713).abs() < 0.001);
    assert!((after_leap.delta_t().seconds() - before_leap.delta_t().seconds()).abs() < 0.001);
    assert_eq!(after_leap.resolution().kind(), ResolutionKind::Utc);
    assert_eq!(after_leap.resolution().utc_offset_seconds(), Some(0));
    // DUT1 скачком меняется с ≈ −0.4087 на +0.591287 с.
    let dut1_after = (after_leap.ut1().to_jd() - after_leap.utc().to_jd()) * 86_400.0;
    assert!((dut1_after - 0.591287).abs() < 1e-3);
    assert!((dut1_after - dut1_before - 1.0).abs() < 0.003);
    // Между соседними гражданскими секундами TT сдвигается на 2 с:
    // +1 с UTC и +1 с из-за новой високосной секунды. UT1 также +2 с.
    assert_jd_close_seconds(
        after_leap.tt().to_jd() - before_leap.tt().to_jd(),
        2.0 / 86_400.0,
        0.001,
    );
    assert_jd_close_seconds(
        after_leap.ut1().to_jd() - before_leap.ut1().to_jd(),
        2.0 / 86_400.0,
        0.003,
    );

    // Ещё один скачок таблицы: 2015-07-01 (35 → 36).
    let before_2015 = Moment::from_utc(utc_jd("2015-06-30T23:59:59")).unwrap();
    let after_2015 = Moment::from_utc(utc_jd("2015-07-01T00:00:00")).unwrap();
    assert_jd_close_seconds(
        before_2015.tt().to_jd() - before_2015.utc().to_jd(),
        67.184 / 86_400.0,
        0.001,
    );
    assert_jd_close_seconds(
        after_2015.tt().to_jd() - after_2015.utc().to_jd(),
        68.184 / 86_400.0,
        0.001,
    );

    // 1971-12-31 23:59:59 UTC: гражданская пред-1972 аппроксимация.
    let pre_boundary = Moment::from_local(
        civil("1971-12-31T23:59:59"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        pre_boundary.delta_t().source(),
        DeltaTSource::HistoricalTable
    );
    assert_eq!(pre_boundary.utc().to_jd(), pre_boundary.ut1().to_jd());
    assert!(pre_boundary.warnings().iter().any(|warning| matches!(
        warning,
        Warning::Pre1972CivilTimeApproximation { year: 1971 }
    )));
    assert!(
        !pre_boundary
            .warnings()
            .iter()
            .any(|warning| matches!(warning, Warning::EstimatedDeltaT { .. }))
    );
    let pre_delta = (pre_boundary.tt().to_jd() - pre_boundary.ut1().to_jd()) * 86_400.0;
    assert!((pre_delta - pre_boundary.delta_t().seconds()).abs() < 0.002);
    assert!((pre_delta - 42.0).abs() < 0.2);

    // 1972-01-01 00:00:00 UTC: TAI−UTC = 10, DUT1 = −0.0454859 с (IERS C04)
    // → ΔT = 32.184 + 10 − (−0.0454859) = 42.2294859 с, без pre-1972.
    let boundary = Moment::from_local(
        civil("1972-01-01T00:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(boundary.resolution().kind(), ResolutionKind::Utc);
    assert_eq!(boundary.delta_t().source(), DeltaTSource::ObservedEop);
    assert!((boundary.delta_t().seconds() - 42.2294859).abs() < 1e-3);
    assert_jd_close_seconds(
        boundary.tt().to_jd() - boundary.utc().to_jd(),
        42.184 / 86_400.0,
        0.001,
    );
    assert_jd_close_seconds(
        boundary.tt().to_jd() - boundary.ut1().to_jd(),
        42.2294859 / 86_400.0,
        0.001,
    );
    let boundary_dut1 = (boundary.ut1().to_jd() - boundary.utc().to_jd()) * 86_400.0;
    assert!((boundary_dut1 + 0.0454859).abs() < 1e-3);
    assert!(boundary.warnings().is_empty());

    // from_utc и from_local(Utc) дают одинаковый результат для поста-1972 даты.
    let via_local = Moment::from_local(
        civil("2024-07-15T12:30:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    let via_utc = Moment::from_utc(utc_jd("2024-07-15T12:30:00")).unwrap();
    assert_eq!(via_local.utc().to_jd(), via_utc.utc().to_jd());
    assert_eq!(via_local.tt().to_jd(), via_utc.tt().to_jd());
    assert_eq!(via_local.ut1().to_jd(), via_utc.ut1().to_jd());
}

#[test]
fn iers_dut1_observed_and_eop_end_boundary() {
    // Наблюдаемые DUT1 = UT1 − UTC из IERS EOP 20 C04 (узлы таблицы — 0h UTC).
    let known = [
        ("1972-01-01T00:00:00", -0.0454859),
        ("2000-01-01T00:00:00", 0.355_472_4),
        ("2016-12-31T00:00:00", -0.407_769_7),
        ("2017-01-01T00:00:00", 0.591_287),
        ("2026-01-01T00:00:00", 0.074_086_9),
        ("2026-11-16T00:00:00", -0.070_573),
    ];
    for (date, expected_dut1) in known {
        let m = Moment::from_local(civil(date), TimeZone::Utc, None, AmbiguityPolicy::default())
            .unwrap();
        let dut1 = (m.ut1().to_jd() - m.utc().to_jd()) * 86_400.0;
        assert!(
            (dut1 - expected_dut1).abs() < 1e-3,
            "{date}: DUT1 = {dut1}, expected {expected_dut1}"
        );
        assert_eq!(m.delta_t().source(), DeltaTSource::ObservedEop);
        assert_eq!(m.delta_t().uncertainty_seconds(), 0.02);
        assert!(m.warnings().is_empty());
        let delta_seconds = (m.tt().to_jd() - m.ut1().to_jd()) * 86_400.0;
        assert!((delta_seconds - m.delta_t().seconds()).abs() < 0.002);
    }

    // Контрольные значения ΔT на границах наблюдаемой эпохи.
    let m2000 = Moment::from_local(
        civil("2000-01-01T00:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    // 32.184 + 32 − 0.3554724 = 63.8285276 с (Swiss 2.10.03: 63.8285).
    assert!((m2000.delta_t().seconds() - 63.828_527_6).abs() < 1e-3);
    assert!((63.82..=63.84).contains(&m2000.delta_t().seconds()));

    let m2026 = Moment::from_local(
        civil("2026-01-01T00:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    // 32.184 + 37 − 0.0740869 = 69.1099131 с.
    assert!((m2026.delta_t().seconds() - 69.109_913_1).abs() < 1e-3);
    assert!((69.05..=69.18).contains(&m2026.delta_t().seconds()));

    // from_local для FixedOffset и IANA после 1972 также использует DUT1:
    // разность UT1 − UTC равна DUT1 в соответствующий момент UTC.
    let fixed = Moment::from_local(
        civil("2000-01-01T12:00:00"),
        TimeZone::FixedOffset(FixedOffset::from_seconds(3 * 3600).unwrap()),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_jd_close_seconds(
        fixed.utc().to_jd(),
        civil("2000-01-01T09:00:00").julian_date(),
        0.001,
    );
    let fixed_dut1 = (fixed.ut1().to_jd() - fixed.utc().to_jd()) * 86_400.0;
    assert!((fixed_dut1 - 0.355_472_4).abs() < 0.01);

    let moscow = Moment::from_local(
        civil("2000-01-01T12:00:00"),
        iana("Europe/Moscow"),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_jd_close_seconds(
        moscow.utc().to_jd(),
        civil("2000-01-01T09:00:00").julian_date(),
        0.001,
    );
    let moscow_dut1 = (moscow.ut1().to_jd() - moscow.utc().to_jd()) * 86_400.0;
    assert!((moscow_dut1 - 0.355_472_4).abs() < 0.01);

    // Последняя точка таблицы EOP (2026-11-16 00:00 UTC) ещё наблюдаемая.
    let last_observed = Moment::from_local(
        civil("2026-11-16T00:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(last_observed.delta_t().source(), DeltaTSource::ObservedEop);
    assert!(last_observed.warnings().is_empty());
    // 32.184 + 37 − (−0.070573) = 69.254573 с.
    assert!((last_observed.delta_t().seconds() - 69.254_573).abs() < 1e-3);
    assert_eq!(last_observed.delta_t().uncertainty_seconds(), 0.02);

    // Через секунду после последней точки — прогноз SMH 2016 + предупреждение;
    // UT1−UTC вне таблицы не используется (UT1 = TT − ΔT).
    let after_observed = Moment::from_local(
        civil("2026-11-16T00:00:01"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        after_observed.delta_t().source(),
        DeltaTSource::PolynomialModel
    );
    assert!(after_observed.delta_t().uncertainty_seconds() > 0.02);
    assert!(after_observed.warnings().iter().any(|warning| matches!(
        warning,
        Warning::EstimatedDeltaT {
            source: DeltaTSource::PolynomialModel,
            ..
        }
    )));
    let after_delta = (after_observed.tt().to_jd() - after_observed.ut1().to_jd()) * 86_400.0;
    assert!((after_delta - after_observed.delta_t().seconds()).abs() < 0.002);

    // Граница сегментов в TT-шкале: 2026-11-16 00:00 TT ещё наблюдаемая,
    // 00:02:00 TT — уже прогноз (граница по TT ≈ 00:01:09.184).
    let tt_before = delta_t(tt_jd("2026-11-16T00:00:00")).unwrap();
    assert_eq!(tt_before.source(), DeltaTSource::ObservedEop);
    let tt_after = delta_t(tt_jd("2026-11-16T00:02:00")).unwrap();
    assert_eq!(tt_after.source(), DeltaTSource::PolynomialModel);
    assert_eq!(tt_after.warnings().len(), 1);
}

#[test]
fn delta_t_models_controls_and_warnings() {
    // Ориентиры из docs/conventions/astronomy.md §1.4 (Jan 1 00:00 TT).
    // Допуски широкие, т.к. исторические модели различаются на секунды;
    // в наблюдаемой эпохе 1972–2026 используется IERS EOP C04 (DUT1).
    let controls = [
        (
            "1600-01-01T00:00:00",
            109.13,
            2.0,
            DeltaTSource::HistoricalTable,
        ),
        (
            "1700-01-01T00:00:00",
            14.10,
            1.5,
            DeltaTSource::HistoricalTable,
        ),
        (
            "1800-01-01T00:00:00",
            18.37,
            1.0,
            DeltaTSource::HistoricalTable,
        ),
        (
            "1900-01-01T00:00:00",
            -1.98,
            0.5,
            DeltaTSource::HistoricalTable,
        ),
        (
            "1950-01-01T00:00:00",
            28.93,
            0.3,
            DeltaTSource::HistoricalTable,
        ),
        (
            "2000-01-01T00:00:00",
            63.83,
            0.05,
            DeltaTSource::ObservedEop,
        ),
        (
            "2026-01-01T00:00:00",
            69.11,
            0.10,
            DeltaTSource::ObservedEop,
        ),
        (
            "2050-01-01T00:00:00",
            75.38,
            1.0,
            DeltaTSource::PolynomialModel,
        ),
        (
            "2100-01-01T00:00:00",
            93.48,
            1.0,
            DeltaTSource::PolynomialModel,
        ),
        (
            "2200-01-01T00:00:00",
            163.00,
            1.0,
            DeltaTSource::PolynomialModel,
        ),
        (
            "2300-01-01T00:00:00",
            296.99,
            1.5,
            DeltaTSource::PolynomialModel,
        ),
        (
            "2400-01-01T00:00:00",
            519.58,
            2.0,
            DeltaTSource::PolynomialModel,
        ),
    ];

    for (date, expected_seconds, tolerance, expected_source) in controls {
        let value = delta_t(tt_jd(date)).unwrap();
        assert!(
            (value.seconds() - expected_seconds).abs() <= tolerance,
            "{date}: {} vs {expected_seconds} ± {tolerance}",
            value.seconds()
        );
        assert_eq!(value.source(), expected_source, "{date}");
        assert!(value.uncertainty_seconds().is_finite());
        assert!(value.uncertainty_seconds() >= 0.0);
        if expected_source == DeltaTSource::PolynomialModel {
            let warnings = value.warnings();
            assert_eq!(warnings.len(), 1, "{date}");
            match warnings[0] {
                Warning::EstimatedDeltaT {
                    seconds,
                    uncertainty_seconds,
                    source,
                } => {
                    assert_eq!(seconds, value.seconds());
                    assert_eq!(uncertainty_seconds, value.uncertainty_seconds());
                    assert_eq!(source, DeltaTSource::PolynomialModel);
                }
                ref other => panic!("unexpected warning {other:?}"),
            }
        } else {
            assert!(value.warnings().is_empty(), "{date}");
        }
    }

    // Неопределённость растёт к далёкому прошлому и будущему.
    let past_1600 = delta_t(tt_jd("1600-01-01T00:00:00")).unwrap();
    let past_1800 = delta_t(tt_jd("1800-01-01T00:00:00")).unwrap();
    let past_1900 = delta_t(tt_jd("1900-01-01T00:00:00")).unwrap();
    assert!(past_1600.uncertainty_seconds() >= 15.0);
    assert!(past_1600.uncertainty_seconds() > past_1800.uncertainty_seconds());
    assert!(past_1800.uncertainty_seconds() > past_1900.uncertainty_seconds());

    let future_uncertainties: Vec<f64> = [
        "2050-01-01T00:00:00",
        "2100-01-01T00:00:00",
        "2200-01-01T00:00:00",
        "2300-01-01T00:00:00",
        "2400-01-01T00:00:00",
    ]
    .iter()
    .map(|date| delta_t(tt_jd(date)).unwrap().uncertainty_seconds())
    .collect();
    for pair in future_uncertainties.windows(2) {
        assert!(pair[0] < pair[1], "uncertainty must grow: {pair:?}");
    }

    // Момент в наблюдаемой эпохе не имеет EstimatedDeltaT; в прогнозной — имеет.
    let observed_moment = Moment::from_local(
        civil("2000-01-01T12:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        observed_moment.delta_t().source(),
        DeltaTSource::ObservedEop
    );
    assert!(observed_moment.warnings().is_empty());

    let future_moment = Moment::from_local(
        civil("2100-01-01T00:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        future_moment.delta_t().source(),
        DeltaTSource::PolynomialModel
    );
    assert!(future_moment.warnings().iter().any(|warning| matches!(
        warning,
        Warning::EstimatedDeltaT {
            source: DeltaTSource::PolynomialModel,
            ..
        }
    )));

    // Вне гарантированного диапазона delta_t недоступна.
    assert!(matches!(
        delta_t(tt_jd("2401-01-01T00:00:00")),
        Err(Error::Time(TimeError::DeltaTUnavailable))
    ));
    assert!(matches!(
        delta_t(tt_jd("1599-12-31T12:00:00")),
        Err(Error::Time(TimeError::DeltaTUnavailable))
    ));

    // Конструктор DeltaT валидирует значения.
    assert!(DeltaT::new(f64::NAN, 0.0, DeltaTSource::ObservedEop).is_err());
    assert!(DeltaT::new(1.0, f64::INFINITY, DeltaTSource::ObservedEop).is_err());
    assert!(DeltaT::new(1.0, -1.0, DeltaTSource::ObservedEop).is_err());
    let manual = DeltaT::new(70.0, 1.0, DeltaTSource::PolynomialModel).unwrap();
    assert_eq!(manual.seconds(), 70.0);
    assert_eq!(manual.uncertainty_seconds(), 1.0);
    assert_eq!(manual.source(), DeltaTSource::PolynomialModel);
    assert_eq!(manual.warnings().len(), 1);
}

#[test]
fn tdb_ut1_and_monotonicity() {
    for date in [
        "1600-01-01T00:00:00",
        "1700-01-01T00:00:00",
        "1800-01-01T00:00:00",
        "1900-01-01T00:00:00",
        "1950-01-01T00:00:00",
        "1972-01-02T00:00:00",
        "2000-01-01T12:00:00",
        "2017-01-02T00:00:00",
        "2026-06-01T00:00:00",
        "2100-01-01T00:00:00",
        "2200-01-01T00:00:00",
        "2300-01-01T00:00:00",
        "2400-12-30T00:00:00",
    ] {
        let m = Moment::from_local(civil(date), TimeZone::Utc, None, AmbiguityPolicy::default())
            .unwrap();
        let tdb_minus_tt = (m.tdb().to_jd() - m.tt().to_jd()) * 86_400.0;
        assert!(
            tdb_minus_tt.abs() < 0.002,
            "{date}: TDB-TT = {tdb_minus_tt} s"
        );
        let tt_minus_ut1 = (m.tt().to_jd() - m.ut1().to_jd()) * 86_400.0;
        assert!(
            (tt_minus_ut1 - m.delta_t().seconds()).abs() < 0.002,
            "{date}: tt-ut1 = {tt_minus_ut1}, delta_t = {}",
            m.delta_t().seconds()
        );
    }

    // TDB − TT около J2000: порядок −0.1 мс, в пределах 2 мс.
    let j2000 = Moment::from_local(
        civil("2000-01-01T12:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    let tdb_at_j2000 = (j2000.tdb().to_jd() - j2000.tt().to_jd()) * 86_400.0;
    assert!(tdb_at_j2000.abs() < 0.0005);

    // Монотонность по датам, включая границы 1972 и високосных секунд.
    let mut previous: Option<(f64, f64, f64, f64)> = None;
    let mut dates = Vec::new();
    for year in [
        1600, 1700, 1800, 1900, 1950, 1972, 1973, 2000, 2016, 2017, 2024, 2026, 2050, 2100, 2200,
        2300, 2400,
    ] {
        dates.push(CivilDateTime::new(year, 1, 1, 0, 0, 0).unwrap());
    }
    // Секундные шаги вокруг високосной секунды 2016/2017 и границы 1971/1972.
    for text in [
        "2016-12-31T23:59:58",
        "2016-12-31T23:59:59",
        "2017-01-01T00:00:00",
        "2017-01-01T00:00:01",
        "1971-12-31T23:59:59",
        "1972-01-01T00:00:00",
        "1972-01-01T00:00:01",
    ] {
        dates.push(civil(text));
    }
    dates.sort();
    dates.dedup();
    for date in dates {
        let m = Moment::from_local(date, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap();
        let current = (
            m.utc().to_jd(),
            m.tt().to_jd(),
            m.tdb().to_jd(),
            m.ut1().to_jd(),
        );
        if let Some(prev) = previous {
            assert!(current.0 > prev.0, "utc not increasing at {date:?}");
            assert!(current.1 > prev.1, "tt not increasing at {date:?}");
            assert!(current.2 > prev.2, "tdb not increasing at {date:?}");
            assert!(current.3 > prev.3, "ut1 not increasing at {date:?}");
        }
        previous = Some(current);
    }
}

#[test]
fn guaranteed_range_boundaries() {
    let policy = AmbiguityPolicy::default();
    let utc = TimeZone::Utc;

    // Нижняя граница: 1600-01-01 00:00 UTC + ΔT ≈ 109 с → внутри диапазона.
    let inside_low = Moment::from_local(civil("1600-01-01T00:00:00"), utc.clone(), None, policy);
    assert!(inside_low.is_ok());
    assert!(
        inside_low
            .unwrap()
            .warnings()
            .iter()
            .any(|warning| matches!(
                warning,
                Warning::Pre1972CivilTimeApproximation { year: 1600 }
            ))
    );

    // 1599-12-31 23:59 UTC + 109 с = 1600-01-01 00:00:49 TT → внутри.
    assert!(Moment::from_local(civil("1599-12-31T23:59:00"), utc.clone(), None, policy).is_ok());
    // 1599-12-31 23:58 UTC + 109 с = 1599-12-31 23:59:49 TT → вне.
    assert!(matches!(
        Moment::from_local(civil("1599-12-31T23:58:00"), utc.clone(), None, policy),
        Err(Error::Time(TimeError::OutsideGuaranteedRange { .. }))
    ));

    // Верхняя граница: локальная дата сама по себе не определяет диапазон.
    // 2400-12-31 23:58 UTC + 69.184 с = 23:59:09.184 TT → внутри.
    assert!(Moment::from_local(civil("2400-12-31T23:58:00"), utc.clone(), None, policy).is_ok());
    // 2400-12-31 23:59 UTC + 69.184 с = 2401-01-01 00:00:09.184 TT → вне.
    assert!(matches!(
        Moment::from_local(civil("2400-12-31T23:59:00"), utc.clone(), None, policy),
        Err(Error::Time(TimeError::OutsideGuaranteedRange { .. }))
    ));
    assert!(matches!(
        Moment::from_local(civil("2401-01-01T00:00:00"), utc.clone(), None, policy),
        Err(Error::Time(TimeError::OutsideGuaranteedRange { .. }))
    ));

    // LMT с восточной долготой сдвигает UT1 раньше: 179° в.д.
    let east = observer(0.0, 179.0);
    assert!(matches!(
        Moment::from_local(
            civil("1600-01-01T00:00:00"),
            TimeZone::Lmt,
            Some(&east),
            policy
        ),
        Err(Error::Time(TimeError::OutsideGuaranteedRange { .. }))
    ));

    // Экстремальные конечные JD отклоняются как вне диапазона.
    let huge = JulianDate::<Utc>::from_jd(1e308).unwrap();
    assert!(matches!(
        Moment::from_utc(huge),
        Err(Error::Time(TimeError::OutsideGuaranteedRange { .. }))
    ));
    let huge_negative = JulianDate::<Utc>::from_jd(-1e308).unwrap();
    assert!(matches!(
        Moment::from_utc(huge_negative),
        Err(Error::Time(TimeError::OutsideGuaranteedRange { .. }))
    ));
}

#[test]
fn negative_numeric_and_errors() {
    assert!(matches!(
        JulianDate::<Utc>::from_jd(f64::NAN),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));
    assert!(matches!(
        JulianDate::<Utc>::from_jd(f64::INFINITY),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));

    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            civil_from_julian_date(invalid),
            Err(Error::Time(TimeError::NonFinite { .. }))
        ));
    }
    for huge in [1e308, -1e308] {
        assert!(matches!(
            civil_from_julian_date(huge),
            Err(Error::Time(TimeError::InvalidCivilDateTime))
        ));
    }

    let error = CivilDateTime::parse_iso("raw-input-should-not-echo").unwrap_err();
    assert!(!error.to_string().contains("raw-input-should-not-echo"));
    let error = TzId::new("../secret/path").unwrap_err();
    assert!(!error.to_string().contains("../secret/path"));

    let error = Moment::from_local(
        civil("2024-07-15T12:00:00"),
        TimeZone::Lmt,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap_err();
    assert!(matches!(error, Error::Time(TimeError::LmtRequiresObserver)));
}

#[test]
fn property_moments_and_roundtrip() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let low = julian_date_from_civil(&civil("1600-01-02T00:00:00"));
    let high = julian_date_from_civil(&civil("2400-12-30T00:00:00"));
    let mut max_jd_roundtrip_ns = 0.0f64;

    for _ in 0..300 {
        let unit = (next() >> 11) as f64 / (1u64 << 53) as f64;
        let jd = low + unit * (high - low);
        let moment = Moment::from_utc(JulianDate::<Utc>::from_jd(jd).unwrap()).unwrap();
        let delta = moment.delta_t();
        assert!(delta.seconds().is_finite());
        assert!(delta.uncertainty_seconds().is_finite());
        assert!(delta.uncertainty_seconds() >= 0.0);

        let tt_minus_ut1 = (moment.tt().to_jd() - moment.ut1().to_jd()) * 86_400.0;
        assert!(
            (tt_minus_ut1 - delta.seconds()).abs() < 0.002,
            "tt-ut1={tt_minus_ut1}, delta={}",
            delta.seconds()
        );
        let tdb_minus_tt = (moment.tdb().to_jd() - moment.tt().to_jd()) * 86_400.0;
        assert!(tdb_minus_tt.abs() < 0.002);

        let civil_roundtrip = civil_from_julian_date(jd).unwrap();
        let jd_roundtrip = julian_date_from_civil(&civil_roundtrip);
        let diff_ns = (jd_roundtrip - jd).abs() * 86_400.0 * 1e9;
        max_jd_roundtrip_ns = max_jd_roundtrip_ns.max(diff_ns);
        assert!(diff_ns < 1_000.0, "JD roundtrip diff {diff_ns} ns");
    }
    assert!(max_jd_roundtrip_ns < 1_000.0);

    // Round-trip гражданских дат: погрешность ограничена дискретностью f64 JD
    // (~40 мкс) и не превышает 100 мкс.
    for _ in 0..200 {
        let year = 1601 + (next() % 799) as i32;
        let month = 1 + (next() % 12) as u8;
        let max_day = days_in_month(year, month).unwrap();
        let day = 1 + (next() % u64::from(max_day)) as u8;
        let hour = 1 + (next() % 23) as u8;
        let minute = (next() % 60) as u8;
        let second = (next() % 60) as u8;
        let original = CivilDateTime::new(year, month, day, hour, minute, second).unwrap();
        let restored = civil_from_julian_date(julian_date_from_civil(&original)).unwrap();
        assert_eq!(
            (restored.year(), restored.month(), restored.day()),
            (original.year(), original.month(), original.day())
        );
        let original_tod = (i64::from(original.hour()) * 3600
            + i64::from(original.minute()) * 60
            + i64::from(original.second()))
            * 1_000_000_000
            + i64::from(original.nanosecond());
        let restored_tod = (i64::from(restored.hour()) * 3600
            + i64::from(restored.minute()) * 60
            + i64::from(restored.second()))
            * 1_000_000_000
            + i64::from(restored.nanosecond());
        assert!(
            (restored_tod - original_tod).abs() < 100_000,
            "civil roundtrip diff {} ns at {original}",
            restored_tod - original_tod
        );
    }
}

#[test]
fn facade_exports_send_sync_debug_and_error_display() {
    assert_send_sync::<CivilDateTime>();
    assert_send_sync::<TzId>();
    assert_send_sync::<FixedOffset>();
    assert_send_sync::<TimeZone>();
    assert_send_sync::<AmbiguityPolicy>();
    assert_send_sync::<Moment>();
    assert_send_sync::<TimeResolution>();
    assert_send_sync::<DeltaT>();
    assert_send_sync::<TimeError>();
    assert_send_sync::<Error>();
    assert_error::<TimeError>();
    assert_error::<Error>();

    let moment = Moment::from_local(
        civil("2024-07-15T12:30:00"),
        iana("Europe/Moscow"),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    let debug = format!("{moment:?}");
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("2024-07-15"));
    assert!(!debug.contains("12:30"));
    assert!(!debug.contains("Europe/Moscow"));
    let resolution_debug = format!("{:?}", moment.resolution());
    assert!(resolution_debug.contains("<redacted>"));
    assert!(!resolution_debug.contains("2024-07-15"));
    assert!(!resolution_debug.contains("Europe/Moscow"));

    // Реэкспорт через genitura::time и genitura::core.
    let _: genitura::time::Moment = moment.clone();
    let _: genitura::core::TimeError = TimeError::InvalidFormat;
    let _: genitura::time::DeltaTSource = DeltaTSource::ObservedEop;
    let _: genitura::DeltaT = moment.delta_t();
    let _: genitura::time::CivilDateTime = civil("2000-01-01T00:00:00");
}

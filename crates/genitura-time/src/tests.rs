use super::*;
use crate::scales::{
    JD_1600_01_01_TT, JD_2401_01_01_TT, check_tt_range, delta_t_at_tt_jd, tdb_minus_tt_seconds,
    tt_jd_to_tdb_jd,
};
use genitura_core::Error;

fn civil(s: &str) -> CivilDateTime {
    CivilDateTime::parse_iso(s).expect("valid civil datetime")
}

fn assert_close(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "actual {actual} != expected {expected} within {tol}"
    );
}

#[test]
fn jd_known_dates_and_calendar_rules() {
    assert_close(
        julian_date_from_civil(&civil("2000-01-01T12:00:00")),
        2_451_545.0,
        0.0,
    );
    assert_close(
        julian_date_from_civil(&civil("2000-01-01T00:00:00")),
        2_451_544.5,
        0.0,
    );
    assert_close(
        julian_date_from_civil(&civil("1600-01-01T00:00:00")),
        2_305_447.5,
        0.0,
    );
    assert_close(
        julian_date_from_civil(&civil("2400-12-31T00:00:00")),
        2_598_006.5,
        0.0,
    );
    assert_close(
        julian_date_from_civil(&civil("2401-01-01T00:00:00")),
        2_598_007.5,
        0.0,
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

    assert!(CivilDateTime::new(2000, 2, 29, 0, 0, 0).is_ok());
    assert!(CivilDateTime::new(1900, 2, 29, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(2100, 2, 29, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(2400, 2, 29, 0, 0, 0).is_ok());
    assert!(CivilDateTime::new(2024, 4, 31, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(2024, 13, 1, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(2024, 1, 1, 24, 0, 0).is_err());
    assert!(CivilDateTime::new(2024, 1, 1, 0, 60, 0).is_err());
    assert!(CivilDateTime::new(2024, 1, 1, 0, 0, 60).is_err());
    assert!(CivilDateTime::new(10_000, 1, 1, 0, 0, 0).is_err());
    assert!(CivilDateTime::new(-10_000, 1, 1, 0, 0, 0).is_err());
}

#[test]
fn jd_negative_years_roundtrip() {
    for (y, m, d) in [
        (-1, 12, 31),
        (0, 1, 1),
        (0, 2, 29),
        (-400, 2, 29),
        (-9999, 1, 1),
    ] {
        let original = CivilDateTime::new(y, m, d, 12, 34, 56).unwrap();
        let jd = julian_date_from_civil(&original);
        assert!(jd.is_finite());
        let restored = civil_from_julian_date(jd).unwrap();
        assert_eq!(
            (restored.year(), restored.month(), restored.day()),
            (y, m, d)
        );
        assert!((i32::from(restored.hour()) - 12).abs() <= 1);
    }
}

#[test]
fn jd_roundtrip_precision_is_sub_100us() {
    let samples = [
        "1600-01-01T00:00:00",
        "1700-03-15T06:17:45",
        "1900-06-01T23:59:59",
        "2000-01-01T12:00:00",
        "2024-07-15T12:30:45",
        "2100-02-28T18:00:00",
        "2400-12-31T23:59:59",
    ];
    for text in samples {
        let original = civil(text);
        let jd = julian_date_from_civil(&original);
        let restored = civil_from_julian_date(jd).unwrap();
        let diff_ns = (julian_date_from_civil(&restored) - jd).abs() * 86_400.0 * 1_000_000_000.0;
        assert!(diff_ns < 100_000.0, "{text}: roundtrip diff {diff_ns} ns");
    }
}

#[test]
fn parse_iso_rejects_without_panics() {
    let valid = [
        ("2024-02-29T23:59:59", 0),
        ("2024-02-29T23:59:59.5", 500_000_000),
        ("2024-02-29T23:59:59.123456789", 123_456_789),
        ("0000-01-01T00:00:00", 0),
    ];
    for (text, nanos) in valid {
        let parsed = CivilDateTime::parse_iso(text).unwrap();
        assert_eq!(parsed.nanosecond(), nanos);
    }

    let bad_format = [
        "",
        "2020-01-01",
        "2020-01-01T00:00:00Z",
        "2020-01-01 00:00:00",
        "2020-01-01T00:00:00.",
        "2020-01-01T00:00:00.1234567890",
        "2020-01-01T00:00:00.12345678901234567890",
        "2020-01-01T00:00:00+03:00",
        "2020-01-01T00:00:00é",
        "2020-01-01T00:00:0é",
        "2020-01-01T00:00:00 extra",
        &"2".repeat(1000),
    ];
    for text in bad_format {
        assert!(
            matches!(
                CivilDateTime::parse_iso(text),
                Err(Error::Time(TimeError::InvalidFormat))
            ),
            "{text:?}"
        );
    }

    let bad_civil = [
        "1900-02-29T00:00:00",
        "2100-02-29T00:00:00",
        "2020-13-01T00:00:00",
        "2020-00-01T00:00:00",
        "2020-01-32T00:00:00",
        "2020-01-01T24:00:00",
        "2020-01-01T23:60:00",
        "2020-01-01T23:59:60",
    ];
    for text in bad_civil {
        assert!(
            matches!(
                CivilDateTime::parse_iso(text),
                Err(Error::Time(TimeError::InvalidCivilDateTime))
            ),
            "{text:?}"
        );
    }

    // Детерминированный fuzz-лайк набор строк: любые строки должны давать
    // ошибку или валидный результат, но не панику.
    let alphabet: Vec<char> = "0123456789-:T. é日+/".chars().collect();
    let mut state = 0x1234_5678_9abc_def0u64;
    for _ in 0..500 {
        let mut text = String::new();
        let len = {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state % 40) as usize
        };
        for _ in 0..len {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let idx = ((state >> 33) as usize) % alphabet.len();
            text.push(alphabet[idx]);
        }
        let _ = CivilDateTime::parse_iso(&text);
    }
}

#[test]
fn exact_tt_range_boundaries() {
    assert!(check_tt_range(JD_1600_01_01_TT).is_ok());
    assert!(check_tt_range(JD_1600_01_01_TT - 1e-6).is_err());
    assert!(check_tt_range(JD_2401_01_01_TT).is_err());
    assert!(check_tt_range(JD_2401_01_01_TT - 1e-6).is_ok());
    assert!(check_tt_range(f64::NAN).is_err());
    assert!(check_tt_range(f64::INFINITY).is_err());
}

#[test]
fn tdb_minus_tt_formula_bounds() {
    for jd in [2_305_447.5, 2_451_545.0, 2_461_041.5, 2_598_007.0] {
        let seconds = tdb_minus_tt_seconds(jd);
        assert!(seconds.is_finite());
        assert!(seconds.abs() < 0.002);
        let tdb = tt_jd_to_tdb_jd(jd);
        assert!((tdb - jd).abs() < 0.002 / 86_400.0);
    }
    let at_j2000 = tdb_minus_tt_seconds(2_451_545.0);
    assert!(at_j2000 < 0.0);
    assert!(at_j2000 > -0.0003);
}

#[test]
fn delta_t_internal_boundary_uses_observed_rule_at_1972() {
    let before = delta_t_at_tt_jd(2_441_317.5 - 1.0 / 86_400.0).unwrap();
    assert_eq!(before.source(), DeltaTSource::HistoricalTable);
    let boundary = delta_t_at_tt_jd(2_441_317.5 + 42.184 / 86_400.0).unwrap();
    assert_eq!(boundary.source(), DeltaTSource::ObservedEop);
    // 1972-01-01 00:00 UTC: ΔT = 32.184 + 10 − (−0.0454859) по IERS C04.
    assert_close(boundary.seconds(), 42.2294859, 1e-4);
    assert_close(boundary.uncertainty_seconds(), 0.02, 0.0);
}

#[test]
fn delta_t_validation_and_warnings() {
    assert!(DeltaT::new(f64::NAN, 0.0, DeltaTSource::ObservedEop).is_err());
    assert!(DeltaT::new(f64::INFINITY, 0.0, DeltaTSource::ObservedEop).is_err());
    assert!(DeltaT::new(1.0, f64::NAN, DeltaTSource::ObservedEop).is_err());
    assert!(DeltaT::new(1.0, -0.1, DeltaTSource::ObservedEop).is_err());
    let estimated = DeltaT::new(70.0, 1.0, DeltaTSource::PolynomialModel).unwrap();
    assert_eq!(estimated.warnings().len(), 1);
    let observed = DeltaT::new(69.11, 0.02, DeltaTSource::ObservedEop).unwrap();
    assert!(observed.warnings().is_empty());
}

#[test]
fn bundled_tzdb_and_tzid_validation() {
    assert!(TzId::new("Europe/Moscow").is_ok());
    assert!(TzId::new("America/New_York").is_ok());
    assert!(TzId::new("Asia/Kolkata").is_ok());
    assert!(TzId::new("Australia/Lord_Howe").is_ok());
    assert!(TzId::new("UTC").is_ok());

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
        ".",
        "..",
        "a//b",
        &"A".repeat(65),
    ] {
        let error = TzId::new(bad).unwrap_err();
        assert!(matches!(error, Error::Time(TimeError::UnknownTimeZone)));
        let display = error.to_string();
        assert!(!display.contains(bad) || bad.is_empty() || bad == "." || bad == "..");
    }
}

#[test]
fn fixed_offset_bounds() {
    assert_eq!(FixedOffset::from_seconds(0).unwrap().seconds(), 0);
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

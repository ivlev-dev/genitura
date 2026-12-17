#![no_main]

use genitura::{CivilDateTime, days_in_month};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Inputs longer than the documented maximum are rejected by length before
    // any parsing; keep a few oversized samples around but avoid wasting time
    // on multi-megabyte inputs.
    if data.len() > 4096 {
        // Still exercise the early-rejection path on an oversized ASCII string.
        let s = "0".repeat(4097);
        assert!(CivilDateTime::parse_iso(&s).is_err());
        return;
    }

    let s = String::from_utf8_lossy(data);
    if let Ok(dt) = CivilDateTime::parse_iso(&s) {
        // Every successfully parsed value must satisfy documented invariants.
        assert!(dt.year() >= 0 && dt.year() <= 9999);
        assert!((1..=12).contains(&dt.month()));
        assert!(dt.day() >= 1);
        let max_day = days_in_month(dt.year(), dt.month()).expect("valid month has max day");
        assert!(dt.day() <= max_day);
        assert!(dt.hour() <= 23);
        assert!(dt.minute() <= 59);
        assert!(dt.second() <= 59);
        assert!(dt.nanosecond() <= 999_999_999);
        assert!(dt.julian_date().is_finite());

        // Display is canonical ISO-8601 and must parse back identically.
        let displayed = dt.to_string();
        assert!(displayed.is_ascii());
        assert!((19..=29).contains(&displayed.len()));
        let reparsed = CivilDateTime::parse_iso(&displayed).expect("display must reparse");
        assert_eq!(reparsed, dt);
    }
});

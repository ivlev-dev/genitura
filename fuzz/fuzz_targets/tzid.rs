#![no_main]

use genitura::{CivilDateTime, FixedOffset, TzId, days_in_month};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 4096 {
        return;
    }
    let Some((&mode, payload)) = data.split_first() else {
        // Empty input still exercises the boundary constructors.
        assert!(TzId::new("").is_err());
        assert!(FixedOffset::from_seconds(0).is_ok());
        assert!(FixedOffset::from_seconds(-86_399).is_ok());
        assert!(FixedOffset::from_seconds(86_399).is_ok());
        assert!(FixedOffset::from_seconds(86_400).is_err());
        assert!(FixedOffset::from_seconds(-86_400).is_err());
        assert!(CivilDateTime::new(0, 1, 1, 0, 0, 0).is_ok());
        return;
    };

    match mode % 3 {
        0 => {
            let name = String::from_utf8_lossy(payload);
            match TzId::new(&name) {
                Ok(id) => {
                    let canonical = id.as_str();
                    assert!(!canonical.is_empty());
                    assert!(canonical.len() <= 64);
                    assert!(canonical.is_ascii());
                    assert_eq!(id.to_string(), canonical);
                    // A canonical id must be accepted again and stay stable.
                    let again = TzId::new(canonical).expect("canonical id must be accepted");
                    assert_eq!(again, id);
                }
                Err(_) => {}
            }
        }
        1 => {
            // Interpret up to 4 bytes as a little-endian i32; short inputs use a
            // zero-padded value so all three boundary regimes remain reachable.
            let mut bytes = [0u8; 4];
            let copy = payload.len().min(4);
            bytes[..copy].copy_from_slice(&payload[..copy]);
            if payload.len() >= 5 {
                // Also probe extreme i32 values via a 5th selector byte.
                let seconds = match payload[4] % 4 {
                    0 => i32::MIN,
                    1 => i32::MAX,
                    2 => -86_400,
                    _ => 86_400,
                };
                assert!(FixedOffset::from_seconds(seconds).is_err());
            }
            let seconds = i32::from_le_bytes(bytes);
            match FixedOffset::from_seconds(seconds) {
                Ok(offset) => {
                    let value = offset.seconds();
                    assert_eq!(value, seconds);
                    assert!((-86_399..=86_399).contains(&value));
                    let text = offset.to_string();
                    assert!(text.starts_with("UTC"));
                }
                Err(_) => {
                    assert!(!(-86_399..=86_399).contains(&seconds));
                }
            }
        }
        _ => {
            // Arbitrary components for CivilDateTime::new: 4-byte year and 1
            // byte for each remaining field (zero-padded for short inputs).
            let mut buf = [0u8; 9];
            let copy = payload.len().min(buf.len());
            buf[..copy].copy_from_slice(&payload[..copy]);
            let year = i32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            let month = buf[4];
            let day = buf[5];
            let hour = buf[6];
            let minute = buf[7];
            let second = buf[8];
            match CivilDateTime::new(year, month, day, hour, minute, second) {
                Ok(civil) => {
                    assert!((-9999..=9999).contains(&year));
                    assert!((1..=12).contains(&month));
                    assert!(days_in_month(year, month).is_some());
                    assert!(day >= 1 && day <= days_in_month(year, month).unwrap());
                    assert!(hour <= 23);
                    assert!(minute <= 59);
                    assert!(second <= 59);
                    assert_eq!(civil.year(), year);
                    assert_eq!(civil.month(), month);
                    assert_eq!(civil.day(), day);
                    assert_eq!(civil.hour(), hour);
                    assert_eq!(civil.minute(), minute);
                    assert_eq!(civil.second(), second);
                    assert_eq!(civil.nanosecond(), 0);
                    assert!(civil.julian_date().is_finite());
                }
                Err(_) => {
                    let valid = (-9999..=9999).contains(&year)
                        && (1..=12).contains(&month)
                        && days_in_month(year, month).is_some_and(|max| (1..=max).contains(&day))
                        && hour <= 23
                        && minute <= 59
                        && second <= 59;
                    assert!(!valid, "valid civil datetime was rejected");
                }
            }
        }
    }
});

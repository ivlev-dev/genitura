#![no_main]

use genitura::BirthData;
use libfuzzer_sys::fuzz_target;

const MAX_INPUT: usize = 64 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT {
        return;
    }
    if let Ok(value) = serde_json::from_slice::<BirthData>(data) {
        // Any accepted BirthData must serialize and roundtrip stably.
        let serialized = serde_json::to_vec(&value).expect("serialize BirthData");
        let restored: BirthData = serde_json::from_slice(&serialized).expect("roundtrip BirthData");
        assert_eq!(restored, value);
        assert!(value.moment().utc().to_jd().is_finite());
        assert!(value.observer().latitude().degrees().abs() < 90.0);
    }
});

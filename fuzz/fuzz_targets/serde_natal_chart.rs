#![no_main]

use genitura::NatalChart;
use libfuzzer_sys::fuzz_target;

const MAX_INPUT: usize = 64 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT {
        return;
    }
    if let Ok(chart) = serde_json::from_slice::<NatalChart>(data) {
        let serialized = serde_json::to_vec(&chart).expect("serialize NatalChart");
        let restored: NatalChart =
            serde_json::from_slice(&serialized).expect("roundtrip NatalChart");
        assert_eq!(restored, chart);
        assert!(restored.moment().utc().to_jd().is_finite());
        assert!(
            restored
                .houses()
                .boundaries()
                .iter()
                .all(|lon| lon.degrees().is_finite())
        );
        assert!(
            restored
                .positions()
                .iter()
                .all(|position| position.longitude().degrees().is_finite())
        );
    }
});

#![no_main]

use genitura::{
    Ashtakavarga, DashaTree, NakshatraPosition, Panchanga, ProgressedChart, ReturnChart,
    SudarshanaChart, TransitChart, Upagrahas, VedicChart,
};
use libfuzzer_sys::fuzz_target;
use serde::Serialize;
use serde::de::DeserializeOwned;

const MAX_INPUT: usize = 64 * 1024;

fn check<T: DeserializeOwned + Serialize>(data: &[u8]) {
    let Ok(value) = serde_json::from_slice::<T>(data) else {
        return;
    };
    let first = serde_json::to_vec(&value).expect("serialize accepted value");
    let reparsed: T = serde_json::from_slice(&first).expect("accepted value must roundtrip");
    let second = serde_json::to_vec(&reparsed).expect("serialize roundtripped value");
    assert_eq!(first, second, "roundtrip serialization must be stable");
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT {
        return;
    }
    let Some((&selector, body)) = data.split_first() else {
        return;
    };
    match selector % 10 {
        0 => check::<NakshatraPosition>(body),
        1 => check::<VedicChart>(body),
        2 => check::<DashaTree>(body),
        3 => check::<Ashtakavarga>(body),
        4 => check::<Panchanga>(body),
        5 => check::<Upagrahas>(body),
        6 => check::<SudarshanaChart>(body),
        7 => check::<TransitChart>(body),
        8 => check::<ReturnChart>(body),
        _ => check::<ProgressedChart>(body),
    }
});

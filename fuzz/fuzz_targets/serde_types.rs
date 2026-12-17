#![no_main]

use genitura::{
    Angles, Aspect, AspectOptions, ChartOptions, CivilDateTime, Houses, Moment, Observer,
    PointPosition, Positions, Provenance, TimeZone,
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
    match selector % 12 {
        0 => check::<Moment>(body),
        1 => check::<Observer>(body),
        2 => check::<ChartOptions>(body),
        3 => check::<Houses>(body),
        4 => check::<Angles>(body),
        5 => check::<Positions>(body),
        6 => check::<AspectOptions>(body),
        7 => check::<CivilDateTime>(body),
        8 => check::<TimeZone>(body),
        9 => check::<Aspect>(body),
        10 => check::<PointPosition>(body),
        _ => check::<Provenance>(body),
    }
});

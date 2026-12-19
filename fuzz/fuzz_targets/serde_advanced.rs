#![no_main]

use genitura::{
    AshtakavargaPlanet, AspectKind, CoLordStrength, GrahaStrength, HeliocentricFrame,
    HeliocentricPosition, LotKind, PrimaryDirection, PrimaryDirectionOptions, Profection,
    ProfectionLevel, ProfectionOptions, ProfectionPeriod, SabianDegree, SelenaConvention,
    ShodhanaAshtakavarga, ShodhanaOptions, ShodhyaPinda, StrengthFactor, sabian_degree,
};
use libfuzzer_sys::fuzz_target;
use serde::Serialize;
use serde::de::DeserializeOwned;

const MAX_INPUT: usize = 64 * 1024;
const SELECTORS: u8 = 17;

fn check<T: DeserializeOwned + Serialize>(data: &[u8]) -> Option<T> {
    let Ok(value) = serde_json::from_slice::<T>(data) else {
        return None;
    };
    let first = serde_json::to_vec(&value).expect("serialize accepted value");
    let reparsed: T = serde_json::from_slice(&first).expect("accepted value must roundtrip");
    let second = serde_json::to_vec(&reparsed).expect("serialize roundtripped value");
    assert_eq!(first, second, "roundtrip serialization must be stable");
    Some(reparsed)
}

fn check_shodhana(data: &[u8]) {
    let Some(value) = check::<ShodhanaAshtakavarga>(data) else {
        return;
    };
    let checks = value.checks();
    assert!(
        checks.valid(),
        "accepted ShodhanaAshtakavarga must be valid"
    );
    assert_eq!(
        value.pindas().is_some(),
        value.options().pinda(),
        "pindas must match options"
    );
    for (index, total) in checks.source_totals().iter().enumerate() {
        let planet = AshtakavargaPlanet::ALL[index];
        let sum: u16 = value
            .source()
            .bav(planet)
            .iter()
            .map(|&bindu| u16::from(bindu))
            .sum();
        assert_eq!(*total, sum, "source total for {planet:?}");
    }
    for (index, total) in checks.ekadhipati_totals().iter().enumerate() {
        let sum: u16 = value.ekadhipati_all()[index]
            .iter()
            .map(|&bindu| u16::from(bindu))
            .sum();
        assert_eq!(*total, sum, "ekadhipati total at index {index}");
    }
    if let Some(pindas) = value.pindas() {
        for pinda in pindas {
            assert_eq!(
                Some(pinda.total()),
                pinda.rasi_pinda().checked_add(pinda.graha_pinda())
            );
        }
    }
}

fn check_profection(data: &[u8]) {
    let Some(value) = check::<Profection>(data) else {
        return;
    };
    let house = value.house().get();
    assert!((1..=12).contains(&house));
    assert!(value.period().start_utc().to_jd() < value.period().end_utc().to_jd());
    let annual_house = (value.age_years() % 12) as u8 + 1;
    match value.level() {
        ProfectionLevel::Annual => {
            assert_eq!(value.month_index(), None);
            assert_eq!(house, annual_house);
        }
        ProfectionLevel::Monthly => {
            let month = value.month_index().expect("monthly profection month index");
            assert!(month <= 11);
            assert_eq!(house, ((annual_house - 1 + month) % 12) + 1);
        }
        _ => panic!("unknown profection level"),
    }
    assert_eq!(value.lord(), genitura::sign_lord(value.sign()));
}

fn check_primary_direction(data: &[u8]) {
    let Some(value) = check::<PrimaryDirection>(data) else {
        return;
    };
    assert_ne!(value.promissor(), value.significator());
    let arc = value.arc_degrees();
    assert!(arc.is_finite() && (0.0..360.0).contains(&arc));
    let years = value.years();
    assert!(years.is_finite() && years >= 0.0);
    let expected = arc / value.key().degrees_per_year();
    assert!(
        (years - expected).abs() <= 1e-9 * expected.max(1.0),
        "years {years} must match arc/key {expected}"
    );
    assert!(value.date_utc().to_jd().is_finite());
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT {
        return;
    }
    let Some((&selector, body)) = data.split_first() else {
        return;
    };
    match selector % SELECTORS {
        0 => {
            let _ = check::<ShodhanaOptions>(body);
        }
        1 => check_shodhana(body),
        2 => {
            if let Some(value) = check::<ShodhyaPinda>(body) {
                assert_eq!(
                    value.total(),
                    value
                        .rasi_pinda()
                        .checked_add(value.graha_pinda())
                        .expect("accepted ShodhyaPinda must not overflow")
                );
            }
        }
        3 => {
            let _ = check::<GrahaStrength>(body);
        }
        4 => {
            let _ = check::<CoLordStrength>(body);
        }
        5 => {
            let _ = check::<StrengthFactor>(body);
        }
        6 => check_profection(body),
        7 => {
            if let Some(value) = check::<ProfectionPeriod>(body) {
                let start = value.start_utc().to_jd();
                let end = value.end_utc().to_jd();
                assert!(start.is_finite() && end.is_finite() && start < end);
            }
        }
        8 => {
            let _ = check::<ProfectionOptions>(body);
        }
        9 => check_primary_direction(body),
        10 => {
            if let Some(value) = check::<PrimaryDirectionOptions>(body) {
                let max_age = value.get_max_age_years();
                assert!(max_age.is_finite() && max_age > 0.0);
                let significators = value.get_significators();
                assert!(!significators.is_empty());
                assert!(significators.windows(2).all(|pair| pair[0] < pair[1]));
                let promissors = value.get_promissors();
                assert!(!promissors.is_empty());
                assert!(promissors.windows(2).all(|pair| pair[0] < pair[1]));
            }
        }
        11 => {
            if let Some(value) = check::<SelenaConvention>(body) {
                let epoch = value.epoch_jd_tt();
                let longitude_at_epoch = value.longitude_at_epoch_deg();
                let period = value.period_days();
                assert!(epoch.is_finite() && longitude_at_epoch.is_finite());
                assert!(period.is_finite() && period > 0.0);
                let speed = value.speed_deg_per_day();
                assert!(speed.is_finite() && speed > 0.0);
                let at_epoch = value.longitude_at(epoch).expect("finite epoch");
                let degrees = at_epoch.degrees();
                assert!(degrees.is_finite() && (0.0..360.0).contains(&degrees));
            }
        }
        12 => {
            if let Some(value) = check::<SabianDegree>(body) {
                assert!((1..=360).contains(&value.index()));
                assert!(value.degree_in_sign() <= 29);
                assert_eq!(value.degree_number(), value.degree_in_sign() + 1);
                let expected = sabian_degree(value.longitude());
                assert_eq!(expected, value);
            }
        }
        13 => {
            if let Some(value) = check::<HeliocentricPosition>(body) {
                assert!(
                    value.distance_au().is_finite() && value.distance_au() > 0.0,
                    "distance must be positive and finite"
                );
                assert!(value.longitude_speed_deg_per_day().is_finite());
                let expected_motion = if value.longitude_speed_deg_per_day() < 0.0 {
                    genitura::Motion::Retrograde
                } else {
                    genitura::Motion::Direct
                };
                assert_eq!(value.motion(), expected_motion);
                let longitude = value.longitude().degrees();
                assert!(longitude.is_finite() && (0.0..360.0).contains(&longitude));
                let latitude = value.latitude().degrees();
                assert!(latitude.is_finite() && (-90.0..=90.0).contains(&latitude));
            }
        }
        14 => {
            let _ = check::<HeliocentricFrame>(body);
        }
        15 => {
            let _ = check::<LotKind>(body);
        }
        _ => {
            if let Some(value) = check::<AspectKind>(body) {
                let exact = value.exact_degrees();
                assert!(exact.is_finite() && (0.0..=180.0).contains(&exact));
                let expected = match value {
                    AspectKind::Conjunction => 0.0,
                    AspectKind::Sextile => 60.0,
                    AspectKind::Square => 90.0,
                    AspectKind::Trine => 120.0,
                    AspectKind::Opposition => 180.0,
                    AspectKind::Semisextile => 30.0,
                    AspectKind::Semisquare => 45.0,
                    AspectKind::Quintile => 72.0,
                    AspectKind::Sesquiquadrate => 135.0,
                    AspectKind::Biquintile => 144.0,
                    AspectKind::Quincunx => 150.0,
                    _ => panic!("unknown aspect kind"),
                };
                assert_eq!(exact, expected);
            }
        }
    }
});

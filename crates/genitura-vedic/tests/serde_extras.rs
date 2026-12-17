#![cfg(feature = "serde")]
//! Serde-тесты новых типов (панчанга, Сударшана-даша, Абхиджит) и
//! валидация некорректных данных.

use genitura_core::{Body, ChartPoint, EclipticLongitude};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::chart::{VedicChart, VedicOptions};
use genitura_vedic::{
    Karana, Nakshatra, NakshatraPosition, NakshatraScheme, Paksha, Panchanga, PanchangaOptions,
    SudarshanaAnchor, SudarshanaDasha, SudarshanaDashaOptions, Tithi, Vara, Yoga,
    nakshatra_position, nakshatra_position_with_scheme, panchanga,
    panchanga_from_longitudes_with_vara, sudarshana_dasha, sudarshana_dasha_with_options,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn chart_with_moon_sun(moon: f64, sun: f64, options: VedicOptions) -> VedicChart {
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(0.0),
        &[
            (ChartPoint::Body(Body::Moon), longitude(moon)),
            (ChartPoint::Body(Body::Sun), longitude(sun)),
        ],
        options,
    )
    .expect("chart")
}

fn assert_roundtrip<T>(value: &T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_value(value).expect("serialize");
    let back: T = serde_json::from_value(json).expect("deserialize");
    assert_eq!(&back, value);
}

#[test]
fn nakshatra_abhijit_serde_roundtrip_and_validation() {
    for value in [Nakshatra::Ashvini, Nakshatra::Revati, Nakshatra::Abhijit] {
        assert_roundtrip(&value);
    }
    assert_roundtrip(&NakshatraScheme::Nakshatra27);
    assert_roundtrip(&NakshatraScheme::WithAbhijit);

    let plain = nakshatra_position(longitude(123.456));
    assert_roundtrip(&plain);

    let with_abhijit =
        nakshatra_position_with_scheme(longitude(278.0), NakshatraScheme::WithAbhijit);
    assert_eq!(with_abhijit.nakshatra(), Nakshatra::Abhijit);
    assert_roundtrip(&with_abhijit);

    let near_end = nakshatra_position_with_scheme(longitude(281.5), NakshatraScheme::WithAbhijit);
    assert_eq!(near_end.nakshatra(), Nakshatra::Shravana);
    assert_roundtrip(&near_end);

    // Неизвестная схема Nakshatra28 по-прежнему отклоняется.
    let mut value = serde_json::to_value(plain).unwrap();
    value["scheme"] = serde_json::json!("Nakshatra28");
    assert!(serde_json::from_value::<NakshatraPosition>(value).is_err());

    // Абхиджит в 27-схеме невозможен.
    let mut value = serde_json::to_value(with_abhijit).unwrap();
    value["scheme"] = serde_json::json!("Nakshatra27");
    assert!(serde_json::from_value::<NakshatraPosition>(value).is_err());

    // Неверный управитель для Абхиджит (допустимы только Sun/Moon).
    let mut value = serde_json::to_value(with_abhijit).unwrap();
    value["lord"] = serde_json::json!("Ketu");
    assert!(serde_json::from_value::<NakshatraPosition>(value).is_err());

    // Обычная накшатра с чужим управителем.
    let mut value = serde_json::to_value(plain).unwrap();
    value["lord"] = serde_json::json!("Sun");
    assert!(serde_json::from_value::<NakshatraPosition>(value).is_err());

    // Доля/смещение должны соответствовать интервалу схемы.
    let mut value = serde_json::to_value(with_abhijit).unwrap();
    value["degrees_into_nakshatra"] = serde_json::json!(10.0);
    assert!(serde_json::from_value::<NakshatraPosition>(value).is_err());
}

#[test]
fn panchanga_serde_roundtrip_and_validation() {
    assert_eq!(
        serde_json::from_value::<Tithi>(serde_json::json!(1)).unwrap(),
        Tithi::from_index(1).unwrap()
    );
    assert_roundtrip(&Tithi::from_index(30).unwrap());
    assert!(serde_json::from_value::<Tithi>(serde_json::json!(0)).is_err());
    assert!(serde_json::from_value::<Tithi>(serde_json::json!(31)).is_err());

    assert_roundtrip(&Paksha::Shukla);
    assert_roundtrip(&Yoga::Vaidhriti);
    assert_roundtrip(&Karana::Chatushpada);

    let p =
        panchanga_from_longitudes_with_vara(longitude(10.0), longitude(190.0), Some(Vara::Monday));
    assert_roundtrip(&p);

    let chart = chart_with_moon_sun(190.0, 10.0, VedicOptions::default());
    let p = panchanga(&chart).expect("panchanga");
    assert_roundtrip(&p);

    let options = PanchangaOptions::new().with_vara(Some(Vara::Friday));
    assert_roundtrip(&options);
    assert_roundtrip(&PanchangaOptions::default());

    // Некорректные поля.
    let base = serde_json::to_value(p).unwrap();
    for (key, bad) in [
        ("paksha", serde_json::json!("Shukla")),
        ("karana_number", serde_json::json!(0)),
        ("karana_number", serde_json::json!(61)),
        ("karana", serde_json::json!("Bava")),
        ("tithi_elapsed_fraction", serde_json::json!(1.0)),
        ("yoga_elapsed_fraction", serde_json::json!(-0.1)),
        ("karana_elapsed_fraction", serde_json::json!("NaN")),
        (
            "nakshatra",
            serde_json::json!({
                "nakshatra": "Abhijit",
                "pada": 1,
                "pada_sign": "Pisces",
                "elapsed_fraction": 0.0,
                "remaining_fraction": 1.0,
                "degrees_into_nakshatra": 0.0,
                "lord": "Sun",
                "scheme": "WithAbhijit"
            }),
        ),
        ("extra", serde_json::json!(1)),
    ] {
        let mut value = base.clone();
        value[key] = bad;
        assert!(
            serde_json::from_value::<Panchanga>(value).is_err(),
            "field {key} with bad value should fail"
        );
    }
}

#[test]
fn sudarshana_dasha_serde_roundtrip_and_validation() {
    let options = SudarshanaDashaOptions::new()
        .with_levels(2)
        .with_cycles(1)
        .with_anchor(SudarshanaAnchor::Lagna);
    assert_roundtrip(&options);
    assert_roundtrip(&SudarshanaDashaOptions::default());
    assert_roundtrip(&SudarshanaAnchor::StrongestOfThree);

    for (key, bad) in [
        ("levels", serde_json::json!(0)),
        ("levels", serde_json::json!(4)),
        ("cycles", serde_json::json!(0)),
    ] {
        let mut value = serde_json::to_value(options).unwrap();
        value[key] = bad;
        assert!(serde_json::from_value::<SudarshanaDashaOptions>(value).is_err());
    }

    let chart = chart_with_moon_sun(90.0, 120.0, VedicOptions::default());
    let dasha = sudarshana_dasha(&chart).expect("sudarshana dasha");
    assert_roundtrip(&dasha);

    let lagna = sudarshana_dasha_with_options(
        &chart,
        &SudarshanaDashaOptions::new()
            .with_levels(1)
            .with_anchor(SudarshanaAnchor::Lagna),
    )
    .expect("lagna dasha");
    assert_roundtrip(&lagna);

    // Некорректные поля дерева.
    let base = serde_json::to_value(&dasha).unwrap();
    let mut value = base.clone();
    value["levels"] = serde_json::json!(0);
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());

    let mut value = base.clone();
    value["anchor"] = serde_json::json!("Lagna");
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());

    let mut value = base.clone();
    value["checks"]["valid"] = serde_json::json!(false);
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());

    let mut value = base.clone();
    value["roots"][0]["signs"][0] = serde_json::json!("Taurus");
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());

    let mut value = base.clone();
    value["roots"][0]["house"] = serde_json::json!(2);
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());

    let mut value = base;
    value["roots"][0]["children"][0]["level"] = serde_json::json!(3);
    assert!(serde_json::from_value::<SudarshanaDasha>(value).is_err());

    // Произвольный "Abhijit" в схеме по умолчанию через VedicChart serde тоже
    // отклоняется.
    let mut value = serde_json::to_value(&chart).unwrap();
    value["lagna_nakshatra"]["nakshatra"] = serde_json::json!("Abhijit");
    assert!(serde_json::from_value::<VedicChart>(value).is_err());
}

mod support;

use genitura_chart::{ChartOptions, HouseSystem, NatalChart};
use genitura_core::{
    AspectOptions, Ayanamsha, ChartPoint, EclipticLongitude, Error, InputError, PositionOrigin,
    Zodiac,
};
use genitura_predictive::{CompositeOptions, MidpointPolicy, composite_chart};
use support::{build_natal, open_vendor};

fn midpoint_degrees(first: f64, second: f64) -> f64 {
    let mut difference = (second - first).rem_euclid(360.0);
    if difference > 180.0 {
        difference -= 360.0;
    }
    let midpoint = (first + difference / 2.0).rem_euclid(360.0);
    if midpoint == 0.0 { 0.0 } else { midpoint }
}

fn angle_diff(first: f64, second: f64) -> f64 {
    ((first - second + 180.0).rem_euclid(360.0) - 180.0).abs()
}

fn separate(longitude_a: EclipticLongitude, longitude_b: EclipticLongitude) -> f64 {
    let difference = (longitude_a.degrees() - longitude_b.degrees()).abs();
    difference.min(360.0 - difference)
}

fn build_pair(
    options: ChartOptions,
) -> (
    support::TempDataDir,
    genitura_octant::OctantEphemeris,
    NatalChart,
    NatalChart,
) {
    let (dir, ephemeris) = open_vendor();
    let a = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        options.clone(),
    );
    let b = build_natal(&ephemeris, "1992-03-20T08:30:00", 55.75, 37.62, options);
    (dir, ephemeris, a, b)
}

#[test]
fn composite_midpoints_positions_houses_and_aspects() {
    let (_dir, _ephemeris, a, b) = build_pair(ChartOptions::new());
    let options = CompositeOptions::default();
    assert_eq!(options.get_midpoint_policy(), MidpointPolicy::ShortestArc);
    assert_eq!(options.get_aspects(), &AspectOptions::major());

    let composite = composite_chart(&a, &b, &options).expect("composite");
    assert_eq!(composite.zodiac(), a.zodiac());
    assert_eq!(composite.house_system(), a.houses().system());
    assert_eq!(composite.options(), &options);

    // Дома: границы и мадхья — середины по кратчайшей дуге.
    for index in 0..12 {
        let expected_boundary = midpoint_degrees(
            a.houses().boundaries()[index].degrees(),
            b.houses().boundaries()[index].degrees(),
        );
        let actual_boundary = composite.houses().boundaries()[index].degrees();
        assert!(
            angle_diff(actual_boundary, expected_boundary) < 1e-9,
            "boundary {index}: {actual_boundary} vs {expected_boundary}"
        );
        let expected_madhya = midpoint_degrees(
            a.houses().madhyas()[index].degrees(),
            b.houses().madhyas()[index].degrees(),
        );
        let actual_madhya = composite.houses().madhyas()[index].degrees();
        assert!(
            angle_diff(actual_madhya, expected_madhya) < 1e-9,
            "madhya {index}: {actual_madhya} vs {expected_madhya}"
        );
    }

    // Позиции — пересечение точек обеих карт с серединами долгот/широт.
    let intersection: Vec<_> = a
        .positions()
        .iter()
        .filter(|position| b.position(position.point()).is_some())
        .collect();
    assert_eq!(composite.positions().len(), intersection.len());
    assert!(!intersection.is_empty());
    for expected in &intersection {
        let other = b.position(expected.point()).expect("point in B");
        let actual = composite
            .position(expected.point())
            .expect("composite point present");
        let expected_longitude =
            midpoint_degrees(expected.longitude().degrees(), other.longitude().degrees());
        assert!(
            angle_diff(actual.longitude().degrees(), expected_longitude) < 1e-9,
            "{:?}: {} vs {}",
            expected.point(),
            actual.longitude().degrees(),
            expected_longitude
        );
        let expected_latitude = (expected.latitude().degrees() + other.latitude().degrees()) / 2.0;
        assert!((actual.latitude().degrees() - expected_latitude).abs() < 1e-9);
        assert_eq!(actual.origin(), PositionOrigin::Derived);
        assert!(actual.distance_au().is_none());
        assert!(actual.longitude_speed_deg_per_day().is_none());
        assert!(actual.motion().is_none());
        assert_eq!(
            actual.house(),
            composite.houses().house_of(actual.longitude())
        );
        if matches!(expected.point(), ChartPoint::Angle(_) | ChartPoint::Lot(_)) {
            assert_eq!(actual.latitude().degrees(), 0.0);
        }
    }
    for point in [
        ChartPoint::Angle(genitura_core::ChartAngle::Ascendant),
        ChartPoint::Angle(genitura_core::ChartAngle::Midheaven),
        ChartPoint::Lot(genitura_core::LotKind::Fortune),
    ] {
        assert!(composite.position(point).is_some());
    }

    // Аспекты детерминированы, отсортированы и соответствуют данным.
    let aspects = composite.aspects();
    assert!(!aspects.is_empty());
    for aspect in aspects {
        assert!(composite.position(aspect.first()).is_some());
        assert!(composite.position(aspect.second()).is_some());
        let first = composite.position(aspect.first()).unwrap().longitude();
        let second = composite.position(aspect.second()).unwrap().longitude();
        let separation = separate(first, second);
        assert!((aspect.separation_degrees() - separation).abs() < 1e-9);
        assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
        let orb = (separation - aspect.kind().exact_degrees()).abs();
        assert!((aspect.orb_degrees() - orb).abs() < 1e-9);
        let limit = options
            .get_aspects()
            .orb_degrees(aspect.kind())
            .expect("enabled kind");
        assert!(aspect.orb_degrees() <= limit + 1e-12);
        assert!(!matches!(
            aspect.first(),
            ChartPoint::Angle(_) | ChartPoint::Lot(_) | ChartPoint::Node(_)
        ));
        assert!(!matches!(
            aspect.second(),
            ChartPoint::Angle(_) | ChartPoint::Lot(_) | ChartPoint::Node(_)
        ));
    }
    for pair in aspects.windows(2) {
        assert!(
            (pair[0].first(), pair[0].second()) < (pair[1].first(), pair[1].second())
                || (pair[0].first() == pair[1].first() && pair[0].second() == pair[1].second())
        );
    }

    // Симметрия для неантиподальных реальных долгот (с точностью f64) и
    // детерминизм.
    let swapped = composite_chart(&b, &a, &options).expect("swapped composite");
    assert_eq!(composite.zodiac(), swapped.zodiac());
    assert_eq!(composite.house_system(), swapped.house_system());
    assert_eq!(composite.positions().len(), swapped.positions().len());
    for (left, right) in composite.positions().iter().zip(swapped.positions().iter()) {
        assert_eq!(left.point(), right.point());
        assert!(angle_diff(left.longitude().degrees(), right.longitude().degrees()) < 1e-9);
        assert!((left.latitude().degrees() - right.latitude().degrees()).abs() < 1e-9);
        assert_eq!(left.house(), right.house());
    }
    for index in 0..12 {
        assert!(
            angle_diff(
                composite.houses().boundaries()[index].degrees(),
                swapped.houses().boundaries()[index].degrees()
            ) < 1e-9
        );
        assert!(
            angle_diff(
                composite.houses().madhyas()[index].degrees(),
                swapped.houses().madhyas()[index].degrees()
            ) < 1e-9
        );
    }
    assert_eq!(composite.aspects().len(), swapped.aspects().len());
    for (left, right) in composite.aspects().iter().zip(swapped.aspects().iter()) {
        assert_eq!(left.first(), right.first());
        assert_eq!(left.second(), right.second());
        assert_eq!(left.kind(), right.kind());
        assert!((left.separation_degrees() - right.separation_degrees()).abs() < 1e-9);
        assert!((left.orb_degrees() - right.orb_degrees()).abs() < 1e-9);
    }
    assert_eq!(
        composite,
        composite_chart(&a, &b, &options).expect("repeat")
    );
}

#[test]
fn composite_respects_aspect_options_and_angle_flags() {
    let (_dir, _ephemeris, a, b) = build_pair(ChartOptions::new());
    let all_options = CompositeOptions::new()
        .aspects(
            AspectOptions::full()
                .include_angles(true)
                .include_nodes(true)
                .include_lots(true),
        )
        .midpoint_policy(MidpointPolicy::ShortestArc);
    let composite = composite_chart(&a, &b, &all_options).expect("full composite");
    assert!(!composite.aspects().is_empty());
    for aspect in composite.aspects() {
        assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
        let limit = all_options
            .get_aspects()
            .orb_degrees(aspect.kind())
            .expect("full enables every kind");
        assert!(aspect.orb_degrees() <= limit + 1e-12);
        for point in [aspect.first(), aspect.second()] {
            match point {
                ChartPoint::Body(_) | ChartPoint::Lilith(_) | ChartPoint::Selena => {}
                ChartPoint::Angle(_) => assert!(all_options.get_aspects().includes_angles()),
                ChartPoint::Node(_) => assert!(all_options.get_aspects().includes_nodes()),
                ChartPoint::Lot(_) => assert!(all_options.get_aspects().includes_lots()),
                _ => panic!("unexpected aspect point"),
            }
        }
    }
    // По умолчанию (major, include_angles=false) углы не участвуют.
    let default_composite =
        composite_chart(&a, &b, &CompositeOptions::default()).expect("default composite");
    for aspect in default_composite.aspects() {
        assert!(!matches!(
            aspect.first(),
            ChartPoint::Angle(_) | ChartPoint::Lot(_) | ChartPoint::Node(_)
        ));
        assert!(!matches!(
            aspect.second(),
            ChartPoint::Angle(_) | ChartPoint::Lot(_) | ChartPoint::Node(_)
        ));
    }
    let none = CompositeOptions::new().aspects(AspectOptions::none());
    assert!(
        composite_chart(&a, &b, &none)
            .expect("none aspects composite")
            .aspects()
            .is_empty()
    );
}

#[test]
fn composite_rejects_mismatched_zodiac_and_house_system() {
    let (_dir, ephemeris) = open_vendor();
    let base = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let sidereal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri)),
    );
    let error = composite_chart(&base, &sidereal, &CompositeOptions::default())
        .expect_err("different zodiac must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "composite.zodiac",
            ..
        })
    ));

    let whole_sign = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().house_system(HouseSystem::WholeSign),
    );
    let error = composite_chart(&base, &whole_sign, &CompositeOptions::default())
        .expect_err("different house system must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "composite.house_system",
            ..
        })
    ));

    // Одинаковая WholeSign-система работает.
    let whole_sign_b = build_natal(
        &ephemeris,
        "1992-03-20T08:30:00",
        55.75,
        37.62,
        ChartOptions::new().house_system(HouseSystem::WholeSign),
    );
    let composite = composite_chart(&whole_sign, &whole_sign_b, &CompositeOptions::default())
        .expect("whole sign composite");
    assert_eq!(composite.house_system(), HouseSystem::WholeSign);
}

#[cfg(feature = "serde")]
#[test]
fn composite_serde_roundtrip_and_validation() {
    let (_dir, _ephemeris, a, b) = build_pair(ChartOptions::new());
    let options = CompositeOptions::new()
        .aspects(AspectOptions::full().include_angles(true))
        .midpoint_policy(MidpointPolicy::ShortestArc);
    let options_value = serde_json::to_value(&options).expect("options json");
    let options_back: CompositeOptions =
        serde_json::from_value(options_value.clone()).expect("options roundtrip");
    assert_eq!(options_back, options);
    let mut bad_options = options_value;
    bad_options["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<CompositeOptions>(bad_options).is_err());

    let composite = composite_chart(&a, &b, &options).expect("composite");
    let value = serde_json::to_value(&composite).expect("composite json");
    assert_eq!(value["schema_version"], 1);
    let back: genitura_predictive::CompositeChart =
        serde_json::from_value(value.clone()).expect("composite roundtrip");
    assert_eq!(back, composite);
    let debug = format!("{composite:?}");
    assert!(debug.contains("positions_count"));

    let mut bad = value.clone();
    bad["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    let mut bad = value.clone();
    bad["zodiac"] = serde_json::json!("Unknown");
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    let mut bad = value.clone();
    bad["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    // Позиция с неверным происхождением, домом или широтой угла/жребия.
    let mut bad = value.clone();
    bad["positions"][0]["origin"] = serde_json::json!("ApparentGeocentric");
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    let mut bad = value.clone();
    bad["positions"][0]["house"] = serde_json::json!(0);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    let mut bad = value.clone();
    let angle_index = composite
        .positions()
        .iter()
        .position(|position| matches!(position.point(), ChartPoint::Angle(_)))
        .expect("angle position");
    bad["positions"][angle_index]["latitude"] = serde_json::json!(5.0);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    // Дом позиции не соответствует композитным домам.
    let mut bad = value.clone();
    let first_house = composite.positions().iter().next().unwrap().house().get();
    let wrong_house = if first_house == 12 { 11 } else { 12 };
    bad["positions"][0]["house"] = serde_json::json!(wrong_house);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    // Аспекты: неправильный orb, дубликат/порядок, подмена позиции.
    let first_aspect = value["aspects"][0].clone();
    let mut bad = value.clone();
    bad["aspects"][0]["orb_degrees"] = serde_json::json!(99.0);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());
    let mut bad = value.clone();
    bad["aspects"][0]["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    let mut bad = value.clone();
    let count = bad["aspects"].as_array().unwrap().len();
    if count >= 2 {
        let duplicate = bad["aspects"][0].clone();
        bad["aspects"][1] = duplicate;
    } else {
        bad["aspects"].as_array_mut().unwrap().push(first_aspect);
    }
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());

    if count >= 2 {
        let mut bad = value.clone();
        bad["aspects"].as_array_mut().unwrap().swap(0, 1);
        assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());
    }

    let mut bad = value;
    let position_extra = bad["positions"][0]["origin"].clone();
    assert_eq!(position_extra, serde_json::json!("Derived"));
    bad["positions"][0]["origin"] = serde_json::json!("Derived");
    bad["positions"][0]["distance_au"] = serde_json::json!(1.0);
    assert!(serde_json::from_value::<genitura_predictive::CompositeChart>(bad).is_err());
}

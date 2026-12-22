mod support;

use genitura_chart::{ChartOptions, NatalChart};
use genitura_core::{
    AspectKind, AspectOptions, Ayanamsha, Body, ChartAngle, ChartPoint, EphemerisPoint, Error,
    InputError, LilithKind, Node, PointSet, Zodiac,
};
use genitura_predictive::{SynastryOptions, synastry};
use support::{build_natal, open_vendor};

fn point_categories() -> PointSet {
    PointSet::default_chart()
        .with(EphemerisPoint::Lilith(LilithKind::True))
        .with(EphemerisPoint::Selena)
}

fn build_pair() -> (
    support::TempDataDir,
    genitura_octant::OctantEphemeris,
    NatalChart,
    NatalChart,
) {
    let (dir, ephemeris) = open_vendor();
    let options = ChartOptions::new()
        .points(point_categories())
        .aspects(AspectOptions::major());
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

fn options_for(kind: AspectKind, orb: f64) -> AspectOptions {
    AspectOptions::none()
        .with_aspect(kind, orb)
        .expect("valid orb")
}

#[test]
fn default_synastry_is_cross_only_and_respects_participation_flags() {
    let (_dir, ephemeris) = open_vendor();
    // A: только Солнце и Луна; B: Марс, Венера, Юпитер. Пересечение тел пусто,
    // поэтому внутрикартные аспекты дали бы точку B из множества A.
    let mut only_a = PointSet::all_bodies();
    only_a = only_a.without(EphemerisPoint::Body(Body::Pluto));
    for body in [
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        only_a = only_a.without(EphemerisPoint::Body(body));
    }
    let mut only_b = PointSet::all_bodies();
    only_b = only_b.without(EphemerisPoint::Body(Body::Pluto));
    for body in [Body::Sun, Body::Moon] {
        only_b = only_b.without(EphemerisPoint::Body(body));
    }
    let a = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().points(only_a),
    );
    let b = build_natal(
        &ephemeris,
        "1992-03-20T08:30:00",
        55.75,
        37.62,
        ChartOptions::new().points(only_b),
    );
    let options = SynastryOptions::new()
        .aspects(AspectOptions::all())
        .include_angles(false);
    let result = synastry(&a, &b, &options).expect("synastry");
    assert!(!result.aspects().is_empty());
    let a_points = [ChartPoint::Body(Body::Sun), ChartPoint::Body(Body::Moon)];
    let b_points = [
        ChartPoint::Body(Body::Mercury),
        ChartPoint::Body(Body::Venus),
        ChartPoint::Body(Body::Mars),
        ChartPoint::Body(Body::Jupiter),
        ChartPoint::Body(Body::Saturn),
        ChartPoint::Body(Body::Uranus),
        ChartPoint::Body(Body::Neptune),
    ];
    for aspect in result.aspects() {
        assert!(a_points.contains(&aspect.a_point()), "{:?}", aspect);
        assert!(b_points.contains(&aspect.b_point()), "{:?}", aspect);
        assert!(aspect.orb_degrees() >= 0.0);
        assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
    }
    // Внутрикартные аспекты не появились бы даже при наличии видов аспектов
    // для пар A и B.
    assert!(
        !result
            .aspects()
            .iter()
            .any(|aspect| a_points.contains(&aspect.b_point())
                || b_points.contains(&aspect.a_point()))
    );

    // Флаги участия по умолчанию: тела и углы; узлы/Лилит/жребии/Селена
    // выключены.
    let (_dir2, _ephemeris2, chart_a, chart_b) = build_pair();
    let default_options = SynastryOptions::default();
    assert!(default_options.includes_angles());
    assert!(!default_options.includes_nodes());
    assert!(!default_options.includes_lilith());
    assert!(!default_options.includes_lots());
    assert!(!default_options.includes_selena());
    let default_result = synastry(&chart_a, &chart_b, &default_options).expect("default synastry");
    assert!(!default_result.aspects().is_empty());
    for overlay in default_result
        .a_in_b_houses()
        .iter()
        .chain(default_result.b_in_a_houses())
    {
        assert!(
            matches!(overlay.point(), ChartPoint::Body(_) | ChartPoint::Angle(_)),
            "unexpected default overlay point: {:?}",
            overlay.point()
        );
    }
    assert!(
        default_result
            .a_in_b_houses()
            .iter()
            .any(|overlay| matches!(overlay.point(), ChartPoint::Body(_)))
    );
    assert!(
        default_result
            .a_in_b_houses()
            .iter()
            .any(|overlay| matches!(overlay.point(), ChartPoint::Angle(_)))
    );
    for aspect in default_result.aspects() {
        assert!(matches!(
            aspect.a_point(),
            ChartPoint::Body(_) | ChartPoint::Angle(_)
        ));
        assert!(matches!(
            aspect.b_point(),
            ChartPoint::Body(_) | ChartPoint::Angle(_)
        ));
    }

    let all_options = SynastryOptions::new()
        .aspects(AspectOptions::all())
        .include_angles(true)
        .include_nodes(true)
        .include_lilith(true)
        .include_lots(true)
        .include_selena(true);
    let all_result = synastry(&chart_a, &chart_b, &all_options).expect("all-points synastry");
    let overlay_points: Vec<_> = all_result
        .a_in_b_houses()
        .iter()
        .map(|overlay| overlay.point())
        .collect();
    for expected in [
        ChartPoint::Node(Node::MeanNorth),
        ChartPoint::Lilith(LilithKind::Mean),
        ChartPoint::Lilith(LilithKind::True),
        ChartPoint::Selena,
        ChartPoint::Lot(genitura_core::LotKind::Fortune),
        ChartPoint::Angle(ChartAngle::Ascendant),
        ChartPoint::Body(Body::Sun),
    ] {
        assert!(
            overlay_points.contains(&expected),
            "missing overlay point {expected:?}"
        );
    }
}

#[test]
fn house_overlays_match_chart_houses_and_are_filtered() {
    let (_dir, _ephemeris, a, b) = build_pair();
    let options = SynastryOptions::new()
        .aspects(AspectOptions::major())
        .include_nodes(true)
        .include_lilith(true)
        .include_lots(true);
    let result = synastry(&a, &b, &options).expect("synastry");

    let expected_a_in_b: Vec<_> = a
        .positions()
        .iter()
        .filter(|position| {
            matches!(
                position.point(),
                ChartPoint::Body(_)
                    | ChartPoint::Angle(_)
                    | ChartPoint::Node(_)
                    | ChartPoint::Lilith(_)
                    | ChartPoint::Lot(_)
            )
        })
        .map(|position| {
            assert_eq!(
                result
                    .a_in_b_houses()
                    .iter()
                    .find(|overlay| overlay.point() == position.point())
                    .expect("overlay for A point")
                    .house(),
                b.houses().house_of(position.longitude())
            );
            position.point()
        })
        .collect();
    let actual_a_in_b: Vec<_> = result
        .a_in_b_houses()
        .iter()
        .map(|overlay| overlay.point())
        .collect();
    assert_eq!(actual_a_in_b, expected_a_in_b);

    for overlay in result.b_in_a_houses() {
        let position = b
            .position(overlay.point())
            .expect("B point exists in B chart");
        assert_eq!(overlay.house(), a.houses().house_of(position.longitude()));
    }
    assert_eq!(
        result.b_in_a_houses().len(),
        result.a_in_b_houses().len(),
        "both charts have the same point set"
    );
}

#[test]
fn synastry_is_symmetric_under_chart_swap() {
    let (_dir, _ephemeris, a, b) = build_pair();
    let options = SynastryOptions::new()
        .aspects(AspectOptions::full())
        .include_angles(true)
        .include_nodes(true)
        .include_lilith(true)
        .include_lots(true)
        .include_selena(true);
    let ab = synastry(&a, &b, &options).expect("A to B");
    let ba = synastry(&b, &a, &options).expect("B to A");
    assert_eq!(ab.aspects().len(), ba.aspects().len());
    assert!(!ab.aspects().is_empty());
    for aspect in ab.aspects() {
        let matching = ba
            .aspects()
            .iter()
            .find(|other| {
                other.a_point() == aspect.b_point()
                    && other.b_point() == aspect.a_point()
                    && other.kind() == aspect.kind()
            })
            .expect("symmetric aspect");
        assert!((matching.separation_degrees() - aspect.separation_degrees()).abs() < 1e-12);
        assert!((matching.orb_degrees() - aspect.orb_degrees()).abs() < 1e-12);
        assert_eq!(matching.exact_degrees(), aspect.exact_degrees());
    }
    assert_eq!(ab.a_in_b_houses(), ba.b_in_a_houses());
    assert_eq!(ab.b_in_a_houses(), ba.a_in_b_houses());
    // Детерминизм.
    assert_eq!(ab, synastry(&a, &b, &options).expect("repeat"));
}

#[test]
fn orb_boundary_is_inclusive_and_none_yields_no_aspects() {
    let (_dir, _ephemeris, a, b) = build_pair();
    let options = SynastryOptions::new().aspects(AspectOptions::major());
    let base = synastry(&a, &b, &options).expect("base synastry");
    let sample = base
        .aspects()
        .iter()
        .find(|aspect| aspect.orb_degrees() > 1e-4)
        .expect("at least one aspect with nonzero orb");
    let kind = sample.kind();
    let orb = sample.orb_degrees();
    let a_point = sample.a_point();
    let b_point = sample.b_point();

    let exact_boundary = synastry(
        &a,
        &b,
        &SynastryOptions::new().aspects(options_for(kind, orb)),
    )
    .expect("boundary synastry");
    assert!(exact_boundary.aspects().iter().any(|aspect| {
        aspect.a_point() == a_point
            && aspect.b_point() == b_point
            && aspect.kind() == kind
            && (aspect.orb_degrees() - orb).abs() < 1e-12
    }));

    let narrower = synastry(
        &a,
        &b,
        &SynastryOptions::new().aspects(options_for(kind, orb - 1e-6)),
    )
    .expect("narrow synastry");
    assert!(!narrower.aspects().iter().any(|aspect| {
        aspect.a_point() == a_point && aspect.b_point() == b_point && aspect.kind() == kind
    }));

    let none = synastry(
        &a,
        &b,
        &SynastryOptions::new().aspects(AspectOptions::none()),
    )
    .expect("none synastry");
    assert!(none.aspects().is_empty());
    assert!(!none.a_in_b_houses().is_empty());
}

#[test]
fn different_zodiacs_are_rejected() {
    let (_dir, ephemeris) = open_vendor();
    let a = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let b = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri)),
    );
    let error =
        synastry(&a, &b, &SynastryOptions::default()).expect_err("different zodiacs must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "synastry.zodiac",
            ..
        })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn synastry_serde_roundtrip_and_validation() {
    let (_dir, _ephemeris, a, b) = build_pair();
    let options = SynastryOptions::new()
        .aspects(AspectOptions::full())
        .include_angles(true)
        .include_nodes(true)
        .include_lilith(true)
        .include_lots(true)
        .include_selena(true);
    let options_value = serde_json::to_value(&options).expect("options json");
    assert_eq!(options_value["include_angles"], true);
    let options_back: SynastryOptions =
        serde_json::from_value(options_value.clone()).expect("options roundtrip");
    assert_eq!(options_back, options);
    let mut bad_options = options_value;
    bad_options["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<SynastryOptions>(bad_options).is_err());

    let result = synastry(&a, &b, &options).expect("synastry");
    assert!(!result.aspects().is_empty());
    let value = serde_json::to_value(&result).expect("synastry json");
    assert_eq!(value["schema_version"], 1);
    let back: genitura_predictive::Synastry =
        serde_json::from_value(value.clone()).expect("synastry roundtrip");
    assert_eq!(back, result);
    let debug = format!("{result:?}");
    assert!(debug.contains("aspects_count"));

    let mut bad = value.clone();
    bad["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());

    let first_aspect = value["aspects"][0].clone();
    for (field, bad_value) in [
        ("separation_degrees", serde_json::json!(181.0)),
        ("separation_degrees", serde_json::json!(-1.0)),
        ("orb_degrees", serde_json::json!(-1.0)),
        ("orb_degrees", serde_json::json!(99.0)),
        ("exact_degrees", serde_json::json!(123.0)),
        ("extra", serde_json::json!(1)),
    ] {
        let mut bad = value.clone();
        bad["aspects"][0][field] = bad_value;
        assert!(
            serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err(),
            "aspect field {field} must be validated"
        );
    }

    // Дубликат или неправильный порядок аспектов.
    let mut bad = value.clone();
    let count = bad["aspects"].as_array().unwrap().len();
    if count >= 2 {
        let aspect = bad["aspects"][0].clone();
        bad["aspects"][1] = aspect;
    } else {
        let aspect = first_aspect.clone();
        bad["aspects"].as_array_mut().unwrap().push(aspect);
    }
    assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());

    if count >= 2 {
        let mut bad = value.clone();
        let aspects = bad["aspects"].as_array_mut().unwrap();
        aspects.swap(0, 1);
        assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());
    }

    // Оверлеи: порядок/дубликаты/неизвестные поля.
    let mut bad = value.clone();
    let overlays = bad["a_in_b_houses"].as_array_mut().unwrap();
    assert!(overlays.len() >= 2);
    let duplicate = overlays[0].clone();
    overlays[1] = duplicate;
    assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());

    let mut bad = value.clone();
    bad["a_in_b_houses"][0]["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());

    let mut bad = value.clone();
    bad["a_in_b_houses"][0]["house"] = serde_json::json!(0);
    assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());

    let mut bad = value;
    bad["b_in_a_houses"].as_array_mut().unwrap().reverse();
    assert!(serde_json::from_value::<genitura_predictive::Synastry>(bad).is_err());
}

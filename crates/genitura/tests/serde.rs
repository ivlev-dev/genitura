#![cfg(feature = "serde")]

use std::fmt::Debug;

use genitura::astro::Epoch;
use genitura::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn roundtrip<T: Serialize + DeserializeOwned>(value: &T) -> T {
    let text = serde_json::to_string(value).expect("serialize");
    serde_json::from_str(&text).expect("deserialize")
}

fn assert_roundtrip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) {
    let restored = roundtrip(value);
    assert_eq!(&restored, value);
}

fn assert_json_err<T: DeserializeOwned>(text: &str) {
    assert!(
        serde_json::from_str::<T>(text).is_err(),
        "expected deserialization error for {text}"
    );
}

fn assert_value_err<T: DeserializeOwned>(value: &Value) {
    let text = serde_json::to_string(value).expect("serialize tampered value");
    assert!(
        serde_json::from_str::<T>(&text).is_err(),
        "expected deserialization error for {text}"
    );
}

fn civil(text: &str) -> CivilDateTime {
    CivilDateTime::parse_iso(text).expect("valid civil datetime")
}

fn observer(lat: f64, lon: f64, elevation_m: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(lat).unwrap(),
        GeographicLongitude::from_degrees(lon).unwrap(),
        elevation_m,
    )
    .unwrap()
}

fn iana(name: &str) -> TimeZone {
    TimeZone::Iana(TzId::new(name).unwrap())
}

fn utc_moment(jd: f64) -> Moment {
    Moment::from_utc(JulianDate::<Utc>::from_jd(jd).unwrap()).unwrap()
}

fn sample_houses() -> Houses {
    let boundaries =
        std::array::from_fn(|index| EclipticLongitude::from_degrees(30.0 * index as f64).unwrap());
    let madhyas = std::array::from_fn(|index| {
        EclipticLongitude::from_degrees(30.0 * index as f64 + 15.0).unwrap()
    });
    Houses::new(HouseSystem::WholeSign, boundaries, madhyas).unwrap()
}

fn sample_position(point: ChartPoint, longitude: f64, house: u8) -> PointPosition {
    PointPosition::new(
        point,
        EclipticLongitude::from_degrees(longitude).unwrap(),
        EclipticLatitude::from_degrees(-0.0).unwrap(),
        HouseNumber::new(house).unwrap(),
        PositionOrigin::Derived,
    )
}

fn sample_engine_info() -> EphemerisInfo {
    EphemerisInfo::new(
        "octant",
        "VSOP87E+ELP2000-82B",
        Some("test-rev"),
        "BarycentricEclipticJ2000",
        "TDB",
    )
    .unwrap()
}

fn sample_model_versions() -> ModelVersions {
    ModelVersions::new(
        "IAU 2006 (P03)",
        "IAU 2000B",
        "IAU 2006 GMST/GAST",
        "special-relativistic",
        "IAU 2006",
        "S15.2020+IERS",
        "2026f",
    )
    .unwrap()
}

fn sample_provenance() -> Provenance {
    Provenance::new(sample_engine_info(), sample_model_versions())
}

fn assert_moment_roundtrip(moment: &Moment, label: &str) {
    let restored = roundtrip(moment);
    assert_eq!(restored.utc(), moment.utc(), "{label}: utc");
    assert_eq!(restored.tt(), moment.tt(), "{label}: tt");
    assert_eq!(restored.tdb(), moment.tdb(), "{label}: tdb");
    assert_eq!(restored.ut1(), moment.ut1(), "{label}: ut1");
    assert_eq!(restored.delta_t(), moment.delta_t(), "{label}: delta_t");
    assert_eq!(
        restored.resolution(),
        moment.resolution(),
        "{label}: resolution"
    );
    assert_eq!(restored.warnings(), moment.warnings(), "{label}: warnings");
    assert_eq!(restored, *moment, "{label}: Moment PartialEq");
}

#[test]
fn core_units_and_simple_enums_roundtrip_and_validate() {
    let lon = EclipticLongitude::from_degrees(370.0).unwrap();
    assert_roundtrip(&lon);
    let neg_zero: EclipticLongitude = serde_json::from_str("-0.0").unwrap();
    assert_eq!(neg_zero.degrees(), 0.0);
    assert!(neg_zero.degrees().is_sign_positive());
    let wrap: EclipticLongitude = serde_json::from_str("360.0").unwrap();
    assert_eq!(wrap.degrees(), 0.0);
    for bad in ["\"NaN\"", "null", "true", "1e400", "[10]"] {
        assert_json_err::<EclipticLongitude>(bad);
    }

    let lat = EclipticLatitude::from_degrees(-90.0).unwrap();
    assert_roundtrip(&lat);
    for bad in ["90.1", "-91.0", "\"NaN\"", "null", "1e400"] {
        assert_json_err::<EclipticLatitude>(bad);
    }

    let glat = GeographicLatitude::from_degrees(55.7558).unwrap();
    assert_roundtrip(&glat);
    for bad in ["90.0", "-90.0", "91.0", "\"NaN\"", "null"] {
        assert_json_err::<GeographicLatitude>(bad);
    }

    let glon = GeographicLongitude::from_degrees(180.0).unwrap();
    assert_eq!(glon.degrees(), -180.0);
    assert_roundtrip(&glon);
    for bad in ["\"NaN\"", "null", "1e400"] {
        assert_json_err::<GeographicLongitude>(bad);
    }

    let ay = AyanamshaValue::new(Ayanamsha::Lahiri, 23.5).unwrap();
    assert_roundtrip(&ay);
    let ay_wrap: AyanamshaValue =
        serde_json::from_str(r#"{"model":"Lahiri","degrees":360.0}"#).unwrap();
    assert_eq!(ay_wrap.degrees(), 0.0);
    assert_json_err::<AyanamshaValue>(r#"{"model":"Unknown","degrees":1.0}"#);
    assert_json_err::<AyanamshaValue>(r#"{"model":"Lahiri"}"#);
    assert_json_err::<AyanamshaValue>(r#"{"model":"Lahiri","degrees":1.0,"x":1}"#);
    assert_json_err::<AyanamshaValue>(r#"{"model":"Lahiri","degrees":"NaN"}"#);

    for value in [Sign::Aries, Sign::Pisces] {
        assert_roundtrip(&value);
    }
    for value in [Body::Sun, Body::Pluto] {
        assert_roundtrip(&value);
    }
    for value in [Node::MeanNorth, Node::TrueSouth] {
        assert_roundtrip(&value);
    }
    for value in [LilithKind::Mean, LilithKind::True] {
        assert_roundtrip(&value);
    }
    for value in [ChartAngle::Ascendant, ChartAngle::AntiVertex] {
        assert_roundtrip(&value);
    }
    for value in [
        LotKind::Fortune,
        LotKind::Spirit,
        LotKind::Eros,
        LotKind::Victory,
        LotKind::Necessity,
        LotKind::Courage,
        LotKind::Nemesis,
    ] {
        assert_roundtrip(&value);
        assert_roundtrip(&ChartPoint::Lot(value));
    }
    for value in [Ayanamsha::FaganBradley, Ayanamsha::Yukteshwar] {
        assert_roundtrip(&value);
    }
    for value in [DraconicNode::MeanNorth, DraconicNode::TrueNorth] {
        assert_roundtrip(&value);
    }
    for value in [
        PositionFrame::ApparentGeocentric,
        PositionFrame::ApparentTopocentric,
    ] {
        assert_roundtrip(&value);
    }
    for value in [Motion::Direct, Motion::Retrograde] {
        assert_roundtrip(&value);
    }
    for value in [HouseSystem::Placidus, HouseSystem::Sripati] {
        assert_roundtrip(&value);
    }
    for value in [
        HouseFallback::Error,
        HouseFallback::Porphyry,
        HouseFallback::WholeSign,
    ] {
        assert_roundtrip(&value);
    }
    for value in [
        AspectKind::Conjunction,
        AspectKind::Opposition,
        AspectKind::Septile,
        AspectKind::Novile,
    ] {
        assert_roundtrip(&value);
    }
    for value in [ClassicalPlanet::Sun, ClassicalPlanet::Saturn] {
        assert_roundtrip(&value);
    }
    for value in [TermsScheme::Egyptian, TermsScheme::Ptolemaic] {
        assert_roundtrip(&value);
    }
    for value in [PositionOrigin::ApparentGeocentric, PositionOrigin::Derived] {
        assert_roundtrip(&value);
    }
    for value in [DeltaTSource::ObservedEop, DeltaTSource::PolynomialModel] {
        assert_roundtrip(&value);
    }
    for value in [
        HouseUndefinedReason::NoSolution,
        HouseUndefinedReason::NonFinite,
    ] {
        assert_roundtrip(&value);
    }
    for value in [
        ChartPoint::Body(Body::Mars),
        ChartPoint::Node(Node::MeanSouth),
        ChartPoint::Lilith(LilithKind::Mean),
        ChartPoint::Lilith(LilithKind::True),
        ChartPoint::Selena,
        ChartPoint::Angle(ChartAngle::Vertex),
        ChartPoint::Lot(LotKind::Fortune),
    ] {
        assert_roundtrip(&value);
    }
    for value in [
        EphemerisPoint::Body(Body::Venus),
        EphemerisPoint::Node(Node::TrueNorth),
        EphemerisPoint::Lilith(LilithKind::Mean),
        EphemerisPoint::Lilith(LilithKind::True),
        EphemerisPoint::Selena,
    ] {
        assert_roundtrip(&value);
    }
    for value in [
        Zodiac::Tropical,
        Zodiac::Sidereal(Ayanamsha::Krishnamurti),
        Zodiac::Draconic(DraconicNode::MeanNorth),
        Zodiac::Draconic(DraconicNode::TrueNorth),
    ] {
        assert_roundtrip(&value);
    }

    assert_json_err::<Body>(r#""Chiron""#);
    assert_json_err::<Zodiac>(r#"{"Sidereal":"Unknown"}"#);
    assert_json_err::<Zodiac>(r#"{"Draconic":"Unknown"}"#);
    assert_json_err::<DraconicNode>(r#""Bogus""#);
    assert_json_err::<HouseSystem>(r#""Magic""#);
    assert_json_err::<AspectKind>(r#""Undecile""#);
    assert_json_err::<PositionOrigin>(r#""Bogus""#);
    assert_json_err::<DeltaTSource>(r#""Bogus""#);
    assert_json_err::<Motion>(r#""Stationary""#);
    assert_json_err::<ChartPoint>(r#"{"Bogus":1}"#);
}

#[test]
fn core_invariant_types_roundtrip() {
    let number = HouseNumber::new(12).unwrap();
    assert_roundtrip(&number);
    for bad in ["0", "13", "255", "256", "-1", "1.5", "\"1\"", "null"] {
        assert_json_err::<HouseNumber>(bad);
    }

    let houses = sample_houses();
    assert_roundtrip(&houses);
    let house_options = HouseOptions {
        system: HouseSystem::Placidus,
        fallback: HouseFallback::Porphyry,
    };
    assert_roundtrip(&house_options);

    let sun = ChartPoint::Body(Body::Sun);
    let moon = ChartPoint::Body(Body::Moon);
    let aspect = Aspect::new(moon, sun, AspectKind::Square, 85.0).unwrap();
    assert_roundtrip(&aspect);
    assert_eq!(aspect.first(), sun);
    assert_eq!(aspect.orb_degrees(), 5.0);

    let options = AspectOptions::none()
        .with_aspect(AspectKind::Square, 7.5)
        .unwrap()
        .include_angles(true)
        .include_nodes(true);
    assert_roundtrip(&options);
    assert_roundtrip(&AspectOptions::major());

    assert_roundtrip(&Decan::new(Sign::Aries, 2, ClassicalPlanet::Sun).unwrap());
    assert_roundtrip(&Term::new(Sign::Aries, 6.0, 12.0, ClassicalPlanet::Venus).unwrap());

    assert_roundtrip(&PointSet::default_chart());
    assert_roundtrip(&PointSet::all_bodies());
    let custom_points = PointSet::default_chart()
        .without(EphemerisPoint::Node(Node::TrueSouth))
        .with(EphemerisPoint::Body(Body::Pluto))
        .with(EphemerisPoint::Lilith(LilithKind::True))
        .with(EphemerisPoint::Selena);
    assert_roundtrip(&custom_points);
    assert!(custom_points.contains(EphemerisPoint::Selena));
    let selena_convention = SelenaConvention::default();
    assert_roundtrip(&selena_convention);
    let custom_convention = SelenaConvention::mean_seven_year(2_451_545.0, 10.0).unwrap();
    assert_roundtrip(&custom_convention);
    assert_eq!(
        roundtrip(&custom_convention)
            .longitude_at(2_451_545.0)
            .unwrap()
            .degrees(),
        10.0
    );
    assert_value_err::<SelenaConvention>(&json!({
        "epoch_jd_tt": 2451545.0,
        "longitude_at_epoch_deg": 0.0,
        "period_days": 0.0
    }));
    assert_value_err::<SelenaConvention>(&json!({
        "epoch_jd_tt": 2451545.0,
        "longitude_at_epoch_deg": 0.0,
        "period_days": -10.0
    }));
    assert_value_err::<SelenaConvention>(&json!({
        "epoch_jd_tt": "NaN",
        "longitude_at_epoch_deg": 0.0,
        "period_days": 2556.75
    }));
    assert_value_err::<SelenaConvention>(&json!({
        "epoch_jd_tt": 2451545.0,
        "longitude_at_epoch_deg": 0.0,
        "period_days": 2556.75,
        "extra": 1
    }));
    let serialized = serde_json::to_value(PointSet::default_chart()).unwrap();
    assert!(serialized.is_array());

    let position = PointPosition::new(
        sun,
        EclipticLongitude::from_degrees(15.0).unwrap(),
        EclipticLatitude::from_degrees(-1.5).unwrap(),
        HouseNumber::new(1).unwrap(),
        PositionOrigin::ApparentGeocentric,
    )
    .with_distance_au(Some(1.0))
    .unwrap()
    .with_longitude_speed_deg_per_day(Some(0.9856))
    .unwrap()
    .with_motion(Some(Motion::Direct));
    assert_roundtrip(&position);

    let positions = Positions::new(vec![
        sample_position(ChartPoint::Angle(ChartAngle::Ascendant), 10.0, 1),
        sample_position(moon, 20.0, 1),
        sample_position(sun, 30.0, 2),
    ])
    .unwrap();
    assert_roundtrip(&positions);

    assert_roundtrip(&ChartOptions::default());
    let chart_options = ChartOptions::new()
        .zodiac(Zodiac::Sidereal(Ayanamsha::Raman))
        .house_system(HouseSystem::Sripati)
        .house_fallback(HouseFallback::WholeSign)
        .points(PointSet::all_bodies())
        .frame(PositionFrame::ApparentTopocentric)
        .aspects(AspectOptions::none())
        .selena_convention(SelenaConvention::mean_seven_year(2_451_545.0, 10.0).unwrap());
    assert_roundtrip(&chart_options);
    // Обратная совместимость: старый JSON без selena_convention получает
    // условную конвенцию по умолчанию.
    let mut legacy_options = serde_json::to_value(ChartOptions::default()).unwrap();
    legacy_options
        .as_object_mut()
        .unwrap()
        .remove("selena_convention");
    let parsed_legacy: ChartOptions = serde_json::from_value(legacy_options).unwrap();
    assert_eq!(parsed_legacy, ChartOptions::default());

    let obs = observer(55.7558, 37.6173, 150.0);
    assert_roundtrip(&obs);

    let engine = sample_engine_info();
    let models = sample_model_versions();
    let provenance = sample_provenance();
    assert_roundtrip(&engine);
    assert_roundtrip(&models);
    assert_roundtrip(&provenance);

    let jd = JulianDate::<Tt>::from_jd(2_451_545.0).unwrap();
    let value = serde_json::to_value(jd).unwrap();
    assert!(value.is_number());
    assert_roundtrip(&jd);
    for bad in ["\"NaN\"", "null", "1e400", "{}"] {
        assert_json_err::<JulianDate<Tt>>(bad);
    }

    for warning in [
        Warning::EstimatedDeltaT {
            seconds: 69.2,
            uncertainty_seconds: 0.5,
            source: DeltaTSource::PolynomialModel,
        },
        Warning::Pre1972CivilTimeApproximation { year: 1950 },
        Warning::HouseFallback {
            requested: HouseSystem::Placidus,
            used: HouseSystem::Porphyry,
            reason: HouseUndefinedReason::Circumpolar,
        },
    ] {
        assert_roundtrip(&warning);
    }
}

#[test]
fn core_serde_rejects_tampered_json() {
    // Houses: non-monotonic boundaries, madhya outside arc, wrong length.
    let houses = sample_houses();
    let mut value = serde_json::to_value(&houses).unwrap();
    value["boundaries"][1] = json!(0.0);
    assert_value_err::<Houses>(&value);
    let mut value = serde_json::to_value(&houses).unwrap();
    value["madhyas"][0] = json!(30.0);
    assert_value_err::<Houses>(&value);
    let mut value = serde_json::to_value(&houses).unwrap();
    value["boundaries"].as_array_mut().unwrap().pop();
    assert_value_err::<Houses>(&value);
    let mut value = serde_json::to_value(&houses).unwrap();
    value["system"] = json!("Unknown");
    assert_value_err::<Houses>(&value);
    let mut value = serde_json::to_value(&houses).unwrap();
    value["extra"] = json!(1);
    assert_value_err::<Houses>(&value);

    // Aspect: separation bounds, orb/exact mismatch, non-canonical pair, duplicates.
    let sun = ChartPoint::Body(Body::Sun);
    let moon = ChartPoint::Body(Body::Moon);
    let aspect = Aspect::new(sun, moon, AspectKind::Square, 85.0).unwrap();
    let base = serde_json::to_value(&aspect).unwrap();
    let mut value = base.clone();
    value["separation_degrees"] = json!(181.0);
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["separation_degrees"] = json!(-1.0);
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["orb_degrees"] = json!(-1.0);
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["exact_degrees"] = json!(60.0);
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["orb_degrees"] = json!(4.0);
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    let first = value["first"].clone();
    let second = value["second"].clone();
    value["first"] = second;
    value["second"] = first;
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["second"] = value["first"].clone();
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["kind"] = json!("QuindecileX");
    assert_value_err::<Aspect>(&value);
    let mut value = base.clone();
    value["extra"] = json!(1);
    assert_value_err::<Aspect>(&value);
    let mut value = base;
    value.as_object_mut().unwrap().remove("kind");
    assert_value_err::<Aspect>(&value);

    // AspectOptions: negative/out-of-range orb, wrong array length, extra fields.
    let options = AspectOptions::major();
    let base = serde_json::to_value(&options).unwrap();
    for orb in [-1.0, 180.1, 1e308] {
        let mut value = base.clone();
        value["orbs"][0] = json!(orb);
        assert_value_err::<AspectOptions>(&value);
    }
    let mut value = base.clone();
    value["orbs"].as_array_mut().unwrap().pop();
    assert_value_err::<AspectOptions>(&value);
    let mut value = base;
    value["extra"] = json!(true);
    assert_value_err::<AspectOptions>(&value);

    // Decan / Term ranges.
    assert_value_err::<Decan>(&json!({"sign":"Aries","index":0,"ruler":"Sun"}));
    assert_value_err::<Decan>(&json!({"sign":"Aries","index":4,"ruler":"Sun"}));
    assert_value_err::<Term>(
        &json!({"sign":"Aries","start_degree":12.0,"end_degree":6.0,"ruler":"Venus"}),
    );
    assert_value_err::<Term>(
        &json!({"sign":"Aries","start_degree":-1.0,"end_degree":6.0,"ruler":"Venus"}),
    );
    assert_value_err::<Term>(
        &json!({"sign":"Aries","start_degree":0.0,"end_degree":30.1,"ruler":"Venus"}),
    );
    assert_value_err::<Term>(
        &json!({"sign":"Aries","start_degree":"NaN","end_degree":6.0,"ruler":"Venus"}),
    );

    // PointSet: unknown variant, duplicates, non-canonical order, non-array.
    assert_json_err::<PointSet>(r#"[{"Body":"Chiron"}]"#);
    assert_json_err::<PointSet>(r#"["Sun"]"#);
    assert_json_err::<PointSet>(r#"[{"Body":"Sun"},{"Body":"Sun"}]"#);
    assert_json_err::<PointSet>(r#"[{"Body":"Moon"},{"Body":"Sun"}]"#);
    assert_json_err::<PointSet>(r#"[{"Lilith":"True"},{"Lilith":"Mean"}]"#);
    assert_json_err::<PointSet>(r#"["Selena",{"Body":"Sun"}]"#);
    assert_json_err::<PointSet>(r#"["Selena","Selena"]"#);
    assert_json_err::<PointSet>(r#"{}"#);

    // PointPosition / Positions.
    let position = sample_position(sun, 10.0, 1);
    let base = serde_json::to_value(&position).unwrap();
    let mut value = base.clone();
    value["latitude"] = json!(91.0);
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value["house"] = json!(0);
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value["longitude"] = json!(null);
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value["distance_au"] = json!(-1.0);
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value["longitude_speed_deg_per_day"] = json!("NaN");
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value["origin"] = json!("Bogus");
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value["extra"] = json!(1);
    assert_value_err::<PointPosition>(&value);
    let mut value = base.clone();
    value.as_object_mut().unwrap().remove("point");
    assert_value_err::<PointPosition>(&value);
    for field in ["distance_au", "longitude_speed_deg_per_day", "motion"] {
        let mut value = base.clone();
        value.as_object_mut().unwrap().remove(field);
        assert_value_err::<PointPosition>(&value);
    }

    assert_json_err::<Positions>(
        r#"[{"point":{"Body":"Sun"},"longitude":1.0,"latitude":0.0,"distance_au":null,"longitude_speed_deg_per_day":null,"motion":null,"house":1,"origin":"Derived"},{"point":{"Body":"Sun"},"longitude":2.0,"latitude":0.0,"distance_au":null,"longitude_speed_deg_per_day":null,"motion":null,"house":1,"origin":"Derived"}]"#,
    );
    let positions = Positions::new(vec![
        sample_position(moon, 20.0, 1),
        sample_position(sun, 30.0, 2),
    ])
    .unwrap();
    let mut value = serde_json::to_value(&positions).unwrap();
    value.as_array_mut().unwrap().reverse();
    assert_value_err::<Positions>(&value);

    // ChartOptions.
    let mut value = serde_json::to_value(ChartOptions::default()).unwrap();
    value.as_object_mut().unwrap().remove("zodiac");
    assert_value_err::<ChartOptions>(&value);
    let mut value = serde_json::to_value(ChartOptions::default()).unwrap();
    value["extra"] = json!(1);
    assert_value_err::<ChartOptions>(&value);
    let mut value = serde_json::to_value(ChartOptions::default()).unwrap();
    value["aspects"]["orbs"][0] = json!(-1.0);
    assert_value_err::<ChartOptions>(&value);
    let mut value = serde_json::to_value(ChartOptions::default()).unwrap();
    value["points"] = json!([{"Body":"Chiron"}]);
    assert_value_err::<ChartOptions>(&value);

    // Observer.
    let obs = observer(55.7558, 37.6173, 0.0);
    let base = serde_json::to_value(obs).unwrap();
    for (key, bad) in [
        ("latitude", json!(90.0)),
        ("latitude", json!(-90.0)),
        ("elevation_m", json!(1_000_001.0)),
        ("elevation_m", json!(-1_000_001.0)),
        ("elevation_m", json!("NaN")),
        ("extra", json!(0)),
    ] {
        let mut value = base.clone();
        value[key] = bad;
        assert_value_err::<Observer>(&value);
    }

    // Provenance strings.
    let engine = sample_engine_info();
    let base = serde_json::to_value(&engine).unwrap();
    for (key, bad) in [
        ("engine", json!("")),
        ("model", json!("")),
        ("revision", json!("")),
        ("raw_frame", json!("")),
        ("raw_time_scale", json!("")),
        ("engine", json!("x".repeat(257))),
        ("extra", json!("x")),
    ] {
        let mut value = base.clone();
        value[key] = bad;
        assert_value_err::<EphemerisInfo>(&value);
    }
    let mut value = base.clone();
    value.as_object_mut().unwrap().remove("revision");
    assert_value_err::<EphemerisInfo>(&value);
    let models = sample_model_versions();
    let base = serde_json::to_value(&models).unwrap();
    for key in [
        "precession",
        "nutation",
        "earth_rotation",
        "aberration",
        "frame_bias",
        "delta_t",
        "tzdb",
    ] {
        let mut value = base.clone();
        value[key] = json!("");
        assert_value_err::<ModelVersions>(&value);
    }
    let provenance = sample_provenance();
    let mut value = serde_json::to_value(&provenance).unwrap();
    value.as_object_mut().unwrap().remove("models");
    assert_value_err::<Provenance>(&value);

    // Warning.
    for bad in [
        r#"{"EstimatedDeltaT":{"seconds":1.0,"uncertainty_seconds":-0.1,"source":"ObservedEop"}}"#,
        r#"{"EstimatedDeltaT":{"seconds":"NaN","uncertainty_seconds":0.1,"source":"ObservedEop"}}"#,
        r#"{"Pre1972CivilTimeApproximation":{"year":2024}}"#,
        r#"{"HouseFallback":{"requested":"Placidus","used":"Placidus","reason":"NoSolution"}}"#,
        r#"{"HouseFallback":{"requested":"Placidus","used":"Porphyry","reason":"NoSolution","x":1}}"#,
        r#"{"Unknown":{}}"#,
    ] {
        assert_json_err::<Warning>(bad);
    }
}

#[test]
fn provenance_long_strings_roundtrip_and_limits() {
    let long = "x".repeat(256);
    let engine = EphemerisInfo::new(
        long.clone(),
        long.clone(),
        Some(&long),
        long.clone(),
        long.clone(),
    )
    .expect("256-byte provenance fields are valid");
    assert_eq!(engine.revision(), Some(long.as_str()));
    let models = ModelVersions::new(
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
    )
    .expect("256-byte model versions are valid");
    let provenance = Provenance::new(engine.clone(), models.clone());

    assert_roundtrip(&engine);
    assert_roundtrip(&models);
    assert_roundtrip(&provenance);
    let restored: Provenance = roundtrip(&provenance);
    assert_eq!(restored.engine().model(), long);
    assert_eq!(restored.engine().revision(), Some(long.as_str()));
    assert_eq!(restored.models().tzdb(), long);

    let engine_without_revision = EphemerisInfo::new(
        "octant",
        "VSOP87E+ELP2000-82B",
        None,
        "BarycentricEclipticJ2000",
        "TDB",
    )
    .expect("revision is optional");
    assert_roundtrip(&engine_without_revision);
    assert_eq!(roundtrip(&engine_without_revision).revision(), None);

    let too_long = "x".repeat(257);
    let engine_json = serde_json::to_value(&engine).unwrap();
    for key in ["engine", "model", "revision", "raw_frame", "raw_time_scale"] {
        let mut value = engine_json.clone();
        value[key] = json!("");
        assert_value_err::<EphemerisInfo>(&value);
        let mut value = engine_json.clone();
        value[key] = json!(too_long);
        assert_value_err::<EphemerisInfo>(&value);
    }
    let mut value = engine_json.clone();
    value["extra"] = json!("field");
    assert_value_err::<EphemerisInfo>(&value);
    let mut value = engine_json;
    value.as_object_mut().unwrap().remove("model");
    assert_value_err::<EphemerisInfo>(&value);

    let models_json = serde_json::to_value(&models).unwrap();
    for key in [
        "precession",
        "nutation",
        "earth_rotation",
        "aberration",
        "frame_bias",
        "delta_t",
        "tzdb",
    ] {
        let mut value = models_json.clone();
        value[key] = json!("");
        assert_value_err::<ModelVersions>(&value);
        let mut value = models_json.clone();
        value[key] = json!(too_long);
        assert_value_err::<ModelVersions>(&value);
    }
    let mut value = models_json.clone();
    value["extra"] = json!("field");
    assert_value_err::<ModelVersions>(&value);
    let mut value = models_json;
    value.as_object_mut().unwrap().remove("tzdb");
    assert_value_err::<ModelVersions>(&value);

    let provenance_json = serde_json::to_value(&provenance).unwrap();
    let mut value = provenance_json.clone();
    value["extra"] = json!(1);
    assert_value_err::<Provenance>(&value);
    let mut value = provenance_json;
    value.as_object_mut().unwrap().remove("engine");
    assert_value_err::<Provenance>(&value);
}

#[test]
fn time_types_roundtrip_and_validate() {
    let civil_time = CivilDateTime::new(2024, 2, 29, 23, 59, 59)
        .unwrap()
        .with_nanosecond(123_456_789)
        .unwrap();
    assert_roundtrip(&civil_time);
    assert_eq!(
        serde_json::from_str::<CivilDateTime>(
            r#"{"year":0,"month":1,"day":1,"hour":0,"minute":0,"second":0,"nanosecond":0}"#
        )
        .unwrap()
        .year(),
        0
    );
    for bad in [
        r#"{"year":1900,"month":2,"day":29,"hour":0,"minute":0,"second":0,"nanosecond":0}"#,
        r#"{"year":2024,"month":13,"day":1,"hour":0,"minute":0,"second":0,"nanosecond":0}"#,
        r#"{"year":2024,"month":1,"day":1,"hour":24,"minute":0,"second":0,"nanosecond":0}"#,
        r#"{"year":2024,"month":1,"day":1,"hour":0,"minute":60,"second":0,"nanosecond":0}"#,
        r#"{"year":2024,"month":1,"day":1,"hour":0,"minute":0,"second":60,"nanosecond":0}"#,
        r#"{"year":2024,"month":1,"day":1,"hour":0,"minute":0,"second":0,"nanosecond":1000000000}"#,
        r#"{"year":2024,"month":1,"day":1,"hour":0,"minute":0,"second":0}"#,
        r#"{"year":2024,"month":1,"day":1,"hour":0,"minute":0,"second":0,"nanosecond":0,"extra":1}"#,
        r#"{"year":10000,"month":1,"day":1,"hour":0,"minute":0,"second":0,"nanosecond":0}"#,
        r#"{"year":2024,"month":-1,"day":1,"hour":0,"minute":0,"second":0,"nanosecond":0}"#,
    ] {
        assert_json_err::<CivilDateTime>(bad);
    }

    let tz = TzId::new("Europe/Moscow").unwrap();
    assert_roundtrip(&tz);
    for bad in [
        r#""../etc/passwd""#,
        r#""europe/moscow""#,
        r#""Europe/Not_A_Zone""#,
        r#""""#,
        r#"5"#,
        r#"null"#,
    ] {
        assert_json_err::<TzId>(bad);
        if bad.starts_with('"') && bad.len() > 2 {
            let error = serde_json::from_str::<TzId>(bad).unwrap_err();
            assert!(!error.to_string().contains("etc/passwd"));
        }
    }
    let too_long = format!("\"{}\"", "A".repeat(65));
    assert_json_err::<TzId>(&too_long);

    for value in [
        FixedOffset::from_seconds(0).unwrap(),
        FixedOffset::from_seconds(86_399).unwrap(),
        FixedOffset::from_seconds(-86_399).unwrap(),
    ] {
        assert_roundtrip(&value);
    }
    for bad in ["86400", "-86400", "100000", "-100000", "\"3600\"", "null"] {
        assert_json_err::<FixedOffset>(bad);
    }

    for zone in [
        TimeZone::Utc,
        TimeZone::FixedOffset(FixedOffset::from_seconds(10800).unwrap()),
        iana("Europe/Moscow"),
        TimeZone::Lmt,
    ] {
        assert_roundtrip(&zone);
    }
    assert_json_err::<TimeZone>(r#""Mars""#);
    assert_json_err::<TimeZone>(r#"{"Iana":"Bad/Zone"}"#);

    for value in [FoldChoice::Reject, FoldChoice::Earlier, FoldChoice::Later] {
        assert_roundtrip(&value);
    }
    for value in [GapChoice::Reject, GapChoice::ShiftForward] {
        assert_roundtrip(&value);
    }
    assert_json_err::<FoldChoice>(r#""Other""#);
    assert_json_err::<GapChoice>(r#""Other""#);

    assert_roundtrip(&AmbiguityPolicy::default());
    let policy = AmbiguityPolicy::default()
        .on_fold(FoldChoice::Later)
        .on_gap(GapChoice::ShiftForward);
    assert_roundtrip(&policy);
    assert_json_err::<AmbiguityPolicy>(r#"{"fold":"Reject"}"#);
    assert_json_err::<AmbiguityPolicy>(r#"{"fold":"Reject","gap":"Other"}"#);
    assert_json_err::<AmbiguityPolicy>(r#"{"fold":"Reject","gap":"Reject","extra":1}"#);

    let delta_t = DeltaT::new(69.2, 0.02, DeltaTSource::ObservedEop).unwrap();
    assert_roundtrip(&delta_t);
    for bad in [
        r#"{"seconds":69.2,"uncertainty_seconds":-0.1,"source":"ObservedEop"}"#,
        r#"{"seconds":"NaN","uncertainty_seconds":0.1,"source":"ObservedEop"}"#,
        r#"{"seconds":69.2,"uncertainty_seconds":0.1}"#,
        r#"{"seconds":69.2,"uncertainty_seconds":0.1,"source":"ObservedEop","extra":1}"#,
    ] {
        assert_json_err::<DeltaT>(bad);
    }
}

#[test]
fn moment_roundtrip_preserves_resolution_and_warnings() {
    let utc = utc_moment(2_451_545.0);
    assert_moment_roundtrip(&utc, "utc j2000");
    assert_moment_roundtrip(
        &utc_moment(civil("1900-05-01T12:00:00").julian_date()),
        "utc pre-1972",
    );
    assert_moment_roundtrip(
        &utc_moment(civil("2100-01-01T00:00:00").julian_date()),
        "utc future polynomial",
    );

    let moscow_observer = observer(55.7558, 37.6173, 0.0);
    let moscow_zone = iana("Europe/Moscow");
    let local = civil("2024-07-15T12:30:00");
    let moscow = Moment::from_local(
        local,
        moscow_zone,
        Some(&moscow_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_moment_roundtrip(&moscow, "iana moscow");
    assert_eq!(
        roundtrip(&moscow).resolution().utc_offset_seconds(),
        Some(3 * 3600)
    );

    let pre = Moment::from_local(
        civil("1950-06-01T12:00:00"),
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_moment_roundtrip(&pre, "utc pre-1972 local");
    assert_eq!(pre.warnings().len(), 1);

    let fixed = Moment::from_local(
        civil("2024-07-15T12:30:00"),
        TimeZone::FixedOffset(FixedOffset::from_seconds(5 * 3600 + 30 * 60).unwrap()),
        None,
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_moment_roundtrip(&fixed, "fixed offset");

    let new_york = iana("America/New_York");
    let gap = Moment::from_local(
        civil("2021-03-14T02:30:00"),
        new_york.clone(),
        None,
        AmbiguityPolicy::default().on_gap(GapChoice::ShiftForward),
    )
    .unwrap();
    assert_eq!(gap.resolution().kind(), ResolutionKind::GapShiftedForward);
    assert_moment_roundtrip(&gap, "iana gap");

    let fold_later = Moment::from_local(
        civil("2021-11-07T01:30:00"),
        new_york.clone(),
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Later),
    )
    .unwrap();
    assert_eq!(fold_later.resolution().kind(), ResolutionKind::FoldLater);
    assert_moment_roundtrip(&fold_later, "iana fold later");

    let fold_earlier = Moment::from_local(
        civil("2021-11-07T01:30:00"),
        new_york,
        None,
        AmbiguityPolicy::default().on_fold(FoldChoice::Earlier),
    )
    .unwrap();
    assert_eq!(
        fold_earlier.resolution().kind(),
        ResolutionKind::FoldEarlier
    );
    assert_moment_roundtrip(&fold_earlier, "iana fold earlier");

    let lmt = Moment::from_local(
        civil("2024-07-15T12:30:00"),
        TimeZone::Lmt,
        Some(&moscow_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_moment_roundtrip(&lmt, "lmt observed");
    assert_eq!(roundtrip(&lmt).resolution().kind(), ResolutionKind::Lmt);
    assert_eq!(roundtrip(&lmt).resolution().utc_offset_seconds(), None);

    let lmt_pre = Moment::from_local(
        civil("1950-06-01T12:00:00"),
        TimeZone::Lmt,
        Some(&moscow_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert!(lmt_pre.warnings().is_empty());
    assert_moment_roundtrip(&lmt_pre, "lmt pre-1972");

    let lmt_future = Moment::from_local(
        civil("2150-06-01T12:00:00"),
        TimeZone::Lmt,
        Some(&moscow_observer),
        AmbiguityPolicy::default(),
    )
    .unwrap();
    assert_moment_roundtrip(&lmt_future, "lmt future");

    let resolution = roundtrip(moscow.resolution());
    assert_eq!(&resolution, moscow.resolution());
    assert_eq!(resolution.kind(), ResolutionKind::Unambiguous);
    assert_eq!(resolution.utc_offset_seconds(), Some(3 * 3600));
    let base_resolution = serde_json::to_value(moscow.resolution()).unwrap();
    let mut missing_offset = base_resolution.clone();
    missing_offset
        .as_object_mut()
        .unwrap()
        .remove("utc_offset_seconds");
    assert_value_err::<TimeResolution>(&missing_offset);
    for mut value in [
        {
            let mut v = base_resolution.clone();
            v["kind"] = json!("Utc");
            v["zone"] = json!("Utc");
            v["utc_offset_seconds"] = json!(5);
            v
        },
        {
            let mut v = base_resolution.clone();
            v["kind"] = json!("Lmt");
            v["zone"] = json!("Lmt");
            v["utc_offset_seconds"] = json!(0);
            v
        },
        {
            let mut v = base_resolution.clone();
            v["kind"] = json!("Unambiguous");
            v["zone"] = json!("Utc");
            v
        },
        {
            let mut v = base_resolution.clone();
            v["utc_offset_seconds"] = json!(100000);
            v
        },
        {
            let mut v = base_resolution.clone();
            v["kind"] = json!("Bogus");
            v
        },
        {
            let mut v = base_resolution.clone();
            v["extra"] = json!(1);
            v
        },
    ] {
        let _ = &mut value;
        assert_value_err::<TimeResolution>(&value);
    }

    // Moment schema/tamper checks.
    let utc_json = serde_json::to_value(&moscow).unwrap();
    for field in ["schema_version", "utc_jd", "resolution"] {
        let mut value = utc_json.clone();
        value.as_object_mut().unwrap().remove(field);
        assert_value_err::<Moment>(&value);
    }
    let mut value = utc_json.clone();
    value["ut1_jd"] = json!(2_460_506.0);
    assert_value_err::<Moment>(&value);
    assert_eq!(utc_json["schema_version"], json!(1));
    assert!(utc_json["utc_jd"].is_number());
    assert!(utc_json["resolution"].is_object());
    for mutate in [
        |v: &mut Value| v["schema_version"] = json!(2),
        |v: &mut Value| {
            v.as_object_mut().unwrap().remove("schema_version");
        },
        |v: &mut Value| v["utc_jd"] = json!(0.0),
        |v: &mut Value| v["utc_jd"] = json!("NaN"),
        |v: &mut Value| v["utc_jd"] = json!(null),
        |v: &mut Value| v["extra"] = json!(1),
        |v: &mut Value| v["resolution"]["kind"] = json!("Utc"),
        |v: &mut Value| v["resolution"]["zone"] = json!("Lmt"),
        |v: &mut Value| v["resolution"]["utc_offset_seconds"] = json!(0),
        |v: &mut Value| v["resolution"]["civil"]["hour"] = json!(13),
    ] {
        let mut value = utc_json.clone();
        mutate(&mut value);
        assert_value_err::<Moment>(&value);
    }

    // LMT civil too far from UT1 (longitude out of range).
    let lmt_json = serde_json::to_value(&lmt).unwrap();
    let mut value = lmt_json.clone();
    value["resolution"]["civil"]["day"] = json!(14);
    assert_value_err::<Moment>(&value);
    let mut value = lmt_json;
    value["resolution"]["utc_offset_seconds"] = json!(0);
    assert_value_err::<Moment>(&value);
}

#[test]
fn birth_data_and_angles_roundtrip_and_validate() {
    let obs = observer(55.7558, 37.6173, 0.0);
    let birth = BirthData::builder()
        .local(civil("2024-07-15T12:30:00"), iana("Europe/Moscow"))
        .observer(obs)
        .build()
        .unwrap();
    let restored = roundtrip(&birth);
    assert_eq!(restored, birth);
    assert_eq!(format!("{restored:?}"), "BirthData(<redacted>)");
    let value = serde_json::to_value(&birth).unwrap();
    assert_eq!(value["schema_version"], json!(1));
    assert!(value["moment"].is_object());
    assert!(value["observer"].is_object());

    for mutate in [
        |v: &mut Value| v["schema_version"] = json!(2),
        |v: &mut Value| {
            v.as_object_mut().unwrap().remove("schema_version");
        },
        |v: &mut Value| {
            v.as_object_mut().unwrap().remove("observer");
        },
        |v: &mut Value| v["extra"] = json!(1),
        |v: &mut Value| v["observer"]["latitude"] = json!(90.0),
        |v: &mut Value| v["observer"]["elevation_m"] = json!(1_000_001.0),
        |v: &mut Value| v["moment"]["schema_version"] = json!(2),
        |v: &mut Value| v["moment"]["utc_jd"] = json!(0.0),
    ] {
        let mut tampered = value.clone();
        mutate(&mut tampered);
        assert_value_err::<BirthData>(&tampered);
    }

    let moment = utc_moment(2_451_545.0);
    let areas = angles(&moment, &obs, Zodiac::Tropical).unwrap();
    assert_roundtrip(&areas);
    let mut value = serde_json::to_value(areas).unwrap();
    let descendant = value["descendant"].as_f64().unwrap();
    value["descendant"] = json!(descendant + 1.0);
    assert_value_err::<Angles>(&value);
    let mut value = serde_json::to_value(areas).unwrap();
    value.as_object_mut().unwrap().remove("vertex");
    assert_value_err::<Angles>(&value);
    let mut value = serde_json::to_value(areas).unwrap();
    value["extra"] = json!(1);
    assert_value_err::<Angles>(&value);
}

#[test]
fn astro_types_roundtrip_and_validate() {
    let position = ApparentPosition::new(
        EclipticLongitude::from_degrees(120.0).unwrap(),
        EclipticLatitude::from_degrees(-2.0).unwrap(),
        1.5,
        -0.25,
    )
    .unwrap();
    assert_roundtrip(&position);
    let base = serde_json::to_value(position).unwrap();
    for mutate in [
        |v: &mut Value| v["motion"] = json!("Direct"),
        |v: &mut Value| v["distance_au"] = json!(-1.0),
        |v: &mut Value| v["longitude_speed_deg_per_day"] = json!("NaN"),
        |v: &mut Value| v["extra"] = json!(1),
        |v: &mut Value| v["latitude"] = json!(91.0),
    ] {
        let mut value = base.clone();
        mutate(&mut value);
        assert_value_err::<ApparentPosition>(&value);
    }

    let derived = DerivedPosition::new(
        EclipticLongitude::from_degrees(45.0).unwrap(),
        EclipticLatitude::from_degrees(1.0).unwrap(),
        Some(-0.2),
        Some(Motion::Retrograde),
    )
    .unwrap();
    assert_roundtrip(&derived);
    let base = serde_json::to_value(derived).unwrap();
    for mutate in [
        |v: &mut Value| v["motion"] = json!("Direct"),
        |v: &mut Value| v["longitude_speed_deg_per_day"] = json!("NaN"),
        |v: &mut Value| v["extra"] = json!(1),
    ] {
        let mut value = base.clone();
        mutate(&mut value);
        assert_value_err::<DerivedPosition>(&value);
    }
    for field in ["longitude_speed_deg_per_day", "motion"] {
        let mut value = serde_json::to_value(derived).unwrap();
        value.as_object_mut().unwrap().remove(field);
        assert_value_err::<DerivedPosition>(&value);
    }

    let sidereal = SiderealTime::from_gast_radians(1.234).unwrap();
    assert_roundtrip(&sidereal);
    let wrapped: SiderealTime = serde_json::from_str(r#"{"gast_degrees":360.0}"#).unwrap();
    assert_eq!(wrapped.gast_degrees(), 0.0);
    for bad in [
        r#"{"gast_degrees":"NaN"}"#,
        r#"{"gast_degrees":null}"#,
        r#"{"gast_degrees":1e400}"#,
        r#"{"gast_degrees":0.0,"extra":1}"#,
        r#"{}"#,
    ] {
        assert_json_err::<SiderealTime>(bad);
    }

    let horizontal = HorizontalPosition::new(370.0, -0.0).unwrap();
    assert_roundtrip(&horizontal);
    for bad in [
        r#"{"azimuth_deg":10.0,"altitude_deg":91.0}"#,
        r#"{"azimuth_deg":10.0,"altitude_deg":-91.0}"#,
        r#"{"azimuth_deg":"NaN","altitude_deg":0.0}"#,
        r#"{"azimuth_deg":10.0,"altitude_deg":0.0,"extra":1}"#,
        r#"{"azimuth_deg":10.0}"#,
    ] {
        assert_json_err::<HorizontalPosition>(bad);
    }

    let horizon = HorizonOptions::new()
        .horizon_altitude_degrees(-0.8333)
        .unwrap();
    assert_roundtrip(&horizon);
    assert_roundtrip(&HorizonOptions::new());
    for bad in [
        r#"{"horizon_altitude_degrees":90.1}"#,
        r#"{"horizon_altitude_degrees":-90.1}"#,
        r#"{"horizon_altitude_degrees":"NaN"}"#,
        r#"{"horizon_altitude_degrees":0.0,"extra":1}"#,
        r#"{}"#,
    ] {
        assert_json_err::<HorizonOptions>(bad);
    }

    for kind in [
        HorizonEventKind::Rise,
        HorizonEventKind::Set,
        HorizonEventKind::UpperTransit,
        HorizonEventKind::LowerTransit,
    ] {
        assert_roundtrip(&kind);
    }
    assert_json_err::<HorizonEventKind>(r#""Bogus""#);

    let event = HorizonEvent::new(
        HorizonEventKind::Rise,
        JulianDate::<Utc>::from_jd(2_451_545.0).unwrap(),
    );
    assert_roundtrip(&event);
    for bad in [
        r#"{"kind":"Rise","utc_jd":1e400}"#,
        r#"{"kind":"Rise","utc_jd":null}"#,
        r#"{"kind":"Bogus","utc_jd":2451545.0}"#,
        r#"{"kind":"Rise"}"#,
        r#"{"kind":"Rise","utc_jd":2451545.0,"extra":1}"#,
    ] {
        assert_json_err::<HorizonEvent>(bad);
    }

    let with_warnings = WithWarnings::new(vec![event], vec![]);
    assert_roundtrip(&with_warnings);
    let simple = WithWarnings::new(42u32, vec![]);
    assert_roundtrip(&simple);
    assert_json_err::<WithWarnings<u32>>(r#"{"value":42,"extra":1}"#);
    assert_json_err::<WithWarnings<u32>>(r#"{"value":42}"#);
    assert_json_err::<WithWarnings<u32>>(
        r#"{"value":42,"warnings":[{"EstimatedDeltaT":{"seconds":1.0,"uncertainty_seconds":-1.0,"source":"ObservedEop"}}]}"#,
    );

    let epoch = Epoch::new(
        JulianDate::<Tt>::from_jd(2_451_545.0).unwrap(),
        JulianDate::<Tdb>::from_jd(2_451_545.0).unwrap(),
        JulianDate::<Ut1>::from_jd(2_451_544.9).unwrap(),
    )
    .unwrap();
    assert_roundtrip(&epoch);
    assert_json_err::<Epoch>(r#"{"tt_jd":0.0,"tdb_jd":0.0,"ut1_jd":0.0}"#);
    assert_json_err::<Epoch>(r#"{"tt_jd":2451545.0,"tdb_jd":2451545.0}"#);
}

#[cfg(feature = "octant")]
mod chart_serde {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDataDir {
        path: PathBuf,
    }

    impl TempDataDir {
        fn vendor_octant() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("genitura-serde-test-{}-{id}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temporary data directory");
            let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let files = [
                (
                    "vendor/octant/data/vsop87/octant/vsop87e.octant",
                    "vsop87e.octant",
                ),
                (
                    "vendor/octant/data/elp82b/octant/elp82b.octant",
                    "elp82b.octant",
                ),
            ];
            for (source, target) in files {
                fs::copy(workspace_root.join(source), path.join(target))
                    .expect("copy vendor Octant data file");
            }
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDataDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn vsop87_config_without_pluto() -> OctantConfig {
        let mut config = OctantConfig::default();
        for body in [
            Body::Mercury,
            Body::Venus,
            Body::Mars,
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
        ] {
            config
                .set_theory(body, PlanetTheory::Vsop87)
                .expect("VSOP87 theory is available for planet");
        }
        config
            .set_without_body(Body::Pluto)
            .expect("Pluto can be excluded");
        config.set_moon_theory(MoonTheory::Elp2000);
        config
    }

    fn open_vendor() -> (TempDataDir, OctantEphemeris) {
        let directory = TempDataDir::vendor_octant();
        let ephemeris =
            OctantEphemeris::open_with_config(directory.path(), &vsop87_config_without_pluto())
                .expect("open Octant with VSOP87-only configuration");
        (directory, ephemeris)
    }

    fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
        let civil_date = CivilDateTime::new(year, month, day, hour, minute, second).unwrap();
        Moment::from_local(civil_date, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap()
    }

    fn build_birth(lat: f64, lon: f64, zone: TimeZone) -> BirthData {
        BirthData::builder()
            .local(civil("2024-07-15T12:30:00"), zone)
            .observer(observer(lat, lon, 0.0))
            .build()
            .unwrap()
    }

    #[test]
    fn natal_chart_roundtrip_and_tamper_checks() {
        let (_directory, ephemeris) = open_vendor();
        let birth = build_birth(55.7558, 37.6173, iana("Europe/Moscow"));
        let chart = NatalChart::builder(&ephemeris, &birth).build().unwrap();
        let restored = roundtrip(&chart);
        assert_eq!(restored, chart);
        assert!(format!("{restored:?}").contains("<redacted>"));

        let value = serde_json::to_value(&chart).unwrap();
        assert_eq!(value["schema_version"], json!(1));
        for key in [
            "options",
            "birth",
            "ayanamsha",
            "angles",
            "positions",
            "houses",
            "aspects",
            "warnings",
            "provenance",
        ] {
            assert!(value.get(key).is_some(), "missing chart field {key}");
        }

        let mut tampered = value.clone();
        tampered["schema_version"] = json!(2);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered.as_object_mut().unwrap().remove("schema_version");
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["extra"] = json!(1);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered.as_object_mut().unwrap().remove("ayanamsha");
        assert_value_err::<NatalChart>(&tampered);

        // Tropical chart with ayanamsha is inconsistent.
        let mut tampered = value.clone();
        tampered["ayanamsha"] = json!({"model":"Lahiri","degrees":23.5});
        assert_value_err::<NatalChart>(&tampered);

        // Observer tampering.
        let mut tampered = value.clone();
        tampered["birth"]["observer"]["latitude"] = json!(90.0);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["birth"]["observer"]["elevation_m"] = json!(10_000_000.0);
        assert_value_err::<NatalChart>(&tampered);

        // Houses system tampering without recomputation.
        let mut tampered = value.clone();
        tampered["houses"]["system"] = json!("Porphyry");
        assert_value_err::<NatalChart>(&tampered);

        // Position point-set/house/origin tampering.
        let positions = tampered_positions(&value);
        let sun_index = positions
            .iter()
            .position(|p| p["point"] == json!({"Body":"Sun"}))
            .expect("Sun position present");
        let mut tampered = value.clone();
        tampered["positions"][sun_index]["house"] = json!(12);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["positions"][sun_index]["origin"] = json!("Derived");
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["positions"]
            .as_array_mut()
            .unwrap()
            .remove(sun_index);
        assert_value_err::<NatalChart>(&tampered);

        // Aspects: tampering and removal.
        if let Some(aspects) = value["aspects"].as_array() {
            assert!(!aspects.is_empty(), "sample chart should have aspects");
            let mut tampered = value.clone();
            tampered["aspects"][0]["separation_degrees"] = json!(181.0);
            assert_value_err::<NatalChart>(&tampered);
            let mut tampered = value.clone();
            tampered["aspects"][0]["orb_degrees"] = json!(179.0);
            assert_value_err::<NatalChart>(&tampered);
            let mut tampered = value.clone();
            tampered["aspects"].as_array_mut().unwrap().pop();
            assert_value_err::<NatalChart>(&tampered);
        }

        // Warnings not derived from moment/fallback are rejected.
        let mut tampered = value.clone();
        tampered["warnings"] = json!([{
            "HouseFallback": {
                "requested": "Placidus",
                "used": "Porphyry",
                "reason": "NoSolution"
            }
        }]);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["provenance"]["engine"]["engine"] = json!("");
        assert_value_err::<NatalChart>(&tampered);

        // Sidereal chart preserves ayanamsha and rejects substituted model/value.
        let sidereal_chart = NatalChart::builder(&ephemeris, &birth)
            .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
            .house_system(HouseSystem::WholeSign)
            .build()
            .unwrap();
        let restored = roundtrip(&sidereal_chart);
        assert_eq!(restored, sidereal_chart);
        assert!(restored.ayanamsha().is_some());
        let sidereal_value = serde_json::to_value(&sidereal_chart).unwrap();
        let mut tampered = sidereal_value.clone();
        tampered["ayanamsha"]["model"] = json!("Raman");
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = sidereal_value.clone();
        let degrees = tampered["ayanamsha"]["degrees"].as_f64().unwrap();
        tampered["ayanamsha"]["degrees"] = json!(degrees + 1.0);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = sidereal_value.clone();
        let sidereal_offset = tampered["zodiac_offset_degrees"].as_f64().unwrap();
        tampered["zodiac_offset_degrees"] = json!(sidereal_offset + 1.0);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = sidereal_value;
        tampered["ayanamsha"] = json!(null);
        assert_value_err::<NatalChart>(&tampered);

        // Draconic chart: ayanamsha is None, offset is required and structural
        // invariants are checked; node consistency is not recomputed without
        // an ephemeris.
        let draconic_chart = NatalChart::builder(&ephemeris, &birth)
            .zodiac(Zodiac::Draconic(DraconicNode::MeanNorth))
            .house_system(HouseSystem::WholeSign)
            .build()
            .unwrap();
        assert!(draconic_chart.ayanamsha().is_none());
        assert!(draconic_chart.zodiac_offset_degrees().is_some());
        let restored = roundtrip(&draconic_chart);
        assert_eq!(restored, draconic_chart);
        assert_eq!(restored.ayanamsha(), None);
        assert_eq!(
            restored.zodiac_offset_degrees(),
            draconic_chart.zodiac_offset_degrees()
        );
        let draconic_value = serde_json::to_value(&draconic_chart).unwrap();
        assert_eq!(
            draconic_value["options"]["zodiac"],
            json!({"Draconic": "MeanNorth"})
        );
        assert_eq!(draconic_value["ayanamsha"], json!(null));
        assert!(draconic_value["zodiac_offset_degrees"].is_number());
        let mut tampered = draconic_value.clone();
        tampered["ayanamsha"] = json!({"model": "Lahiri", "degrees": 23.5});
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = draconic_value.clone();
        tampered
            .as_object_mut()
            .unwrap()
            .remove("zodiac_offset_degrees");
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = draconic_value.clone();
        tampered["zodiac_offset_degrees"] = json!("NaN");
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = draconic_value;
        let current_house = tampered["positions"][0]["house"].as_u64().unwrap();
        tampered["positions"][0]["house"] = json!(if current_house == 12 { 11 } else { 12 });
        assert_value_err::<NatalChart>(&tampered);

        // Polar fallback chart preserves and validates HouseFallback warning.
        let polar_birth = build_birth(69.6492, 18.9553, TimeZone::Utc);
        let fallback_chart = NatalChart::builder(&ephemeris, &polar_birth)
            .house_system(HouseSystem::Placidus)
            .house_fallback(HouseFallback::Porphyry)
            .build()
            .unwrap();
        assert_eq!(fallback_chart.houses().system(), HouseSystem::Porphyry);
        assert!(
            fallback_chart
                .warnings()
                .iter()
                .any(|warning| matches!(warning, Warning::HouseFallback { .. }))
        );
        let restored = roundtrip(&fallback_chart);
        assert_eq!(restored, fallback_chart);
        let mut tampered = serde_json::to_value(&fallback_chart).unwrap();
        tampered["warnings"] = json!([]);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = serde_json::to_value(&fallback_chart).unwrap();
        tampered["houses"]["system"] = json!("Placidus");
        assert_value_err::<NatalChart>(&tampered);
    }

    fn tampered_positions(chart: &Value) -> &Vec<Value> {
        chart["positions"].as_array().expect("positions array")
    }

    #[test]
    fn draconic_predictive_charts_roundtrip() {
        let (_directory, ephemeris) = open_vendor();
        let birth = build_birth(55.7558, 37.6173, iana("Europe/Moscow"));
        let natal = NatalChart::builder(&ephemeris, &birth)
            .zodiac(Zodiac::Draconic(DraconicNode::TrueNorth))
            .build()
            .unwrap();
        let transit_moment = Moment::from_local(
            civil("2024-01-01T00:00:00"),
            TimeZone::Utc,
            None,
            AmbiguityPolicy::default(),
        )
        .unwrap();
        let transit = transit_chart(
            &ephemeris,
            &natal,
            &transit_moment,
            None,
            &TransitOptions::default(),
        )
        .unwrap();
        assert_roundtrip(&transit);
        let restored = roundtrip(&transit);
        assert_eq!(restored.zodiac(), Zodiac::Draconic(DraconicNode::TrueNorth));
        assert_eq!(restored.ayanamsha(), None);

        let target = JulianDate::<Utc>::from_jd(
            natal.moment().utc().to_jd() + 10.0 * ProgressionYearLength::Tropical.days(),
        )
        .unwrap();
        let progressed =
            secondary_progressions(&natal, &ephemeris, target, &ProgressionOptions::default())
                .unwrap();
        assert_roundtrip(&progressed);
        let restored = roundtrip(&progressed);
        assert_eq!(restored.zodiac(), Zodiac::Draconic(DraconicNode::TrueNorth));
        assert_eq!(restored.ayanamsha(), None);

        let solar = solar_return(&natal, &ephemeris, 2025, &ReturnOptions::default()).unwrap();
        assert_roundtrip(&solar);
        let restored = roundtrip(&solar);
        assert_eq!(restored.zodiac(), Zodiac::Draconic(DraconicNode::TrueNorth));

        // Драконический TransitChart с подменённой айанамшой отклоняется.
        let mut value = serde_json::to_value(&transit).unwrap();
        value["ayanamsha"] = json!({"model": "Lahiri", "degrees": 23.5});
        assert_value_err::<TransitChart>(&value);
    }
    #[test]
    fn selena_sabian_and_predictive_serde_roundtrip_and_tamper_checks() {
        // SabianDegree: round-trip и отклонение несогласованных полей.
        let sabian = sabian_degree(EclipticLongitude::from_degrees(359.5).unwrap());
        assert_eq!(sabian.index(), 360);
        assert_roundtrip(&sabian);
        let base = serde_json::to_value(sabian).unwrap();
        let mut tampered = base.clone();
        tampered["index"] = json!(359);
        assert_value_err::<SabianDegree>(&tampered);
        let mut tampered = base.clone();
        tampered["degree_in_sign"] = json!(30);
        assert_value_err::<SabianDegree>(&tampered);
        let mut tampered = base.clone();
        tampered["sign"] = json!("Aries");
        assert_value_err::<SabianDegree>(&tampered);
        let mut tampered = base;
        tampered["extra"] = json!(1);
        assert_value_err::<SabianDegree>(&tampered);

        let (_directory, ephemeris) = open_vendor();
        let birth = build_birth(55.7558, 37.6173, iana("Europe/Moscow"));
        let points = PointSet::default_chart().with(EphemerisPoint::Selena);
        let convention = SelenaConvention::mean_seven_year(2_453_500.0, 33.0).unwrap();
        let chart = NatalChart::builder(&ephemeris, &birth)
            .points(points)
            .selena_convention(convention)
            .build()
            .unwrap();
        let restored = roundtrip(&chart);
        assert_eq!(restored, chart);
        assert_eq!(restored.options().get_selena_convention(), convention);
        let selena = restored.position(ChartPoint::Selena).expect("Selena");
        assert_eq!(selena.origin(), PositionOrigin::Derived);
        assert_eq!(selena.latitude().degrees(), 0.0);

        let value = serde_json::to_value(&chart).unwrap();
        assert_eq!(
            value["options"]["selena_convention"]["period_days"],
            json!(7.0 * 365.25)
        );
        let positions = value["positions"].as_array().unwrap();
        let selena_index = positions
            .iter()
            .position(|position| position["point"] == json!("Selena"))
            .expect("Selena position present");

        let mut tampered = value.clone();
        tampered["positions"]
            .as_array_mut()
            .unwrap()
            .remove(selena_index);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["positions"][selena_index]["longitude"] =
            json!(positions[selena_index]["longitude"].as_f64().unwrap() + 1.0);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["positions"][selena_index]["latitude"] = json!(1.0);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["positions"][selena_index]["origin"] = json!("ApparentGeocentric");
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["positions"][selena_index]["longitude_speed_deg_per_day"] = json!(1.0);
        assert_value_err::<NatalChart>(&tampered);
        let mut tampered = value.clone();
        tampered["options"]["selena_convention"]["longitude_at_epoch_deg"] = json!(34.0);
        assert_value_err::<NatalChart>(&tampered);

        // Прогнозные карты: транзит с Селеной и дирекции с Селеной из натальной карты.
        let transit_moment = moment_utc(2024, 7, 15, 12, 30, 0);
        let transit = transit_chart(
            &ephemeris,
            &chart,
            &transit_moment,
            None,
            &TransitOptions::default().points(points),
        )
        .unwrap();
        assert!(transit.position(ChartPoint::Selena).is_some());
        let restored = roundtrip(&transit);
        assert_eq!(restored, transit);
        let selena_transit = transit
            .position(ChartPoint::Selena)
            .expect("transit Selena");
        let expected = selena_position(&transit_moment, &convention).unwrap();
        let offset = chart.zodiac_offset_degrees().unwrap_or(0.0);
        let expected_lon = (expected.longitude().degrees() - offset).rem_euclid(360.0);
        assert!(
            (selena_transit.longitude().degrees() - expected_lon).abs() < 1e-9,
            "transit Selena must use natal chart selena_convention"
        );

        let target = JulianDate::<Utc>::from_jd(
            chart.moment().utc().to_jd() + 10.0 * ProgressionYearLength::Tropical.days(),
        )
        .unwrap();
        let directed =
            solar_arc_directions(&chart, &ephemeris, target, &SolarArcOptions::default())
                .expect("directed chart with Selena");
        assert!(directed.position(ChartPoint::Selena).is_some());
        assert_roundtrip(&directed);
    }
}

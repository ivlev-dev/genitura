use super::*;

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn latitude(degrees: f64) -> EclipticLatitude {
    EclipticLatitude::from_degrees(degrees).expect("valid latitude")
}

fn assert_send_sync<T: Send + Sync>() {}
fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn key_types_are_send_sync_and_errors_are_std_errors() {
    assert_send_sync::<Error>();
    assert_send_sync::<Warning>();
    assert_send_sync::<Observer>();
    assert_send_sync::<Houses>();
    assert_send_sync::<Positions>();
    assert_send_sync::<ChartOptions>();
    assert_send_sync::<Provenance>();
    assert_send_sync::<JulianDate<Tdb>>();

    assert_error::<Error>();
    assert_error::<InputError>();
    assert_error::<ObserverError>();
    assert_error::<RangeError>();
    assert_error::<HouseError>();
    assert_error::<EphemerisError>();
    assert_error::<DataError>();
}

#[test]
fn ecliptic_longitude_normalizes_and_rejects_non_finite() {
    assert_eq!(longitude(0.0).degrees(), 0.0);
    assert_eq!(longitude(360.0).degrees(), 0.0);
    assert_eq!(longitude(720.5).degrees(), 0.5);
    assert_eq!(longitude(-90.0).degrees(), 270.0);
    assert_eq!(longitude(-360.0).degrees(), 0.0);

    let negative_zero = longitude(-0.0);
    assert_eq!(negative_zero.degrees(), 0.0);
    assert!(negative_zero.degrees().is_sign_positive());

    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            EclipticLongitude::from_degrees(invalid),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn huge_finite_angles_normalize_without_overflow() {
    for huge in [1e308, -1e308, f64::MAX, f64::MIN] {
        let ecliptic = longitude(huge);
        assert!(ecliptic.degrees().is_finite());
        assert!((0.0..360.0).contains(&ecliptic.degrees()));

        let geographic = GeographicLongitude::from_degrees(huge).expect("finite longitude");
        assert!(geographic.degrees().is_finite());
        assert!((-180.0..180.0).contains(&geographic.degrees()));
    }
}

#[test]
fn sign_and_degree_in_sign_boundaries() {
    let cases = [
        (0.0, Sign::Aries, 0.0),
        (29.5, Sign::Aries, 29.5),
        (30.0, Sign::Taurus, 0.0),
        (90.0, Sign::Cancer, 0.0),
        (180.0, Sign::Libra, 0.0),
        (359.999, Sign::Pisces, 29.999),
        (360.0, Sign::Aries, 0.0),
    ];
    for (degrees, expected_sign, expected_degree) in cases {
        let longitude = longitude(degrees);
        assert_eq!(longitude.sign(), expected_sign);
        assert!((longitude.degree_in_sign() - expected_degree).abs() < 1e-12);
        assert!((0.0..30.0).contains(&longitude.degree_in_sign()));
    }
}

#[test]
fn ecliptic_latitude_range_and_finiteness() {
    assert_eq!(latitude(-90.0).degrees(), -90.0);
    assert_eq!(latitude(90.0).degrees(), 90.0);
    assert_eq!(latitude(-0.0).degrees(), 0.0);
    assert!(latitude(-0.0).degrees().is_sign_positive());
    for invalid in [90.000_1, -90.000_1, 1e308, -1e308] {
        assert!(matches!(
            EclipticLatitude::from_degrees(invalid),
            Err(Error::Input(InputError::OutOfRange { .. }))
        ));
    }
    assert!(matches!(
        EclipticLatitude::from_degrees(f64::NAN),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));
    assert!(matches!(
        EclipticLatitude::from_degrees(f64::INFINITY),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));
}

#[test]
fn geographic_coordinates_validate_and_normalize() {
    assert_eq!(
        GeographicLatitude::from_degrees(45.0)
            .expect("valid latitude")
            .degrees(),
        45.0
    );
    for invalid in [90.0, -90.0, 90.5, 1e308, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            GeographicLatitude::from_degrees(invalid),
            Err(Error::Observer(ObserverError::LatitudeOutOfRange))
        ));
    }

    let longitude_cases = [
        (180.0, -180.0),
        (-180.0, -180.0),
        (540.0, -180.0),
        (359.0, -1.0),
        (270.0, -90.0),
        (-270.0, 90.0),
        (-0.0, 0.0),
    ];
    for (degrees, expected) in longitude_cases {
        let longitude = GeographicLongitude::from_degrees(degrees).expect("valid longitude");
        assert_eq!(longitude.degrees(), expected);
        assert!((-180.0..180.0).contains(&longitude.degrees()));
    }
    assert!(matches!(
        GeographicLongitude::from_degrees(f64::NAN),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));
}

#[test]
fn observer_elevation_validation_and_redacted_debug() {
    let lat = GeographicLatitude::from_degrees(55.75).expect("valid latitude");
    let lon = GeographicLongitude::from_degrees(37.62).expect("valid longitude");
    let observer = Observer::new(lat, lon, -0.0).expect("valid observer");
    assert_eq!(observer.latitude(), lat);
    assert_eq!(observer.longitude(), lon);
    assert_eq!(observer.elevation_m(), 0.0);
    assert!(observer.elevation_m().is_sign_positive());

    let rendered = format!("{observer:?}");
    assert!(rendered.contains("redacted"));
    assert!(!rendered.contains("55.75"));
    assert!(!rendered.contains("37.62"));

    assert!(Observer::new(lat, lon, 1_000_000.0).is_ok());
    assert!(Observer::new(lat, lon, -1_000_000.0).is_ok());
    for invalid in [
        1_000_000.1,
        -1_000_000.1,
        1e308,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(matches!(
            Observer::new(lat, lon, invalid),
            Err(Error::Observer(ObserverError::ElevationOutOfRange))
        ));
    }
}

#[test]
fn ayanamsha_value_normalizes_degrees() {
    let value = AyanamshaValue::new(Ayanamsha::Lahiri, -10.0).expect("valid ayanamsha");
    assert_eq!(value.model(), Ayanamsha::Lahiri);
    assert_eq!(value.degrees(), 350.0);

    let value = AyanamshaValue::new(Ayanamsha::Raman, -0.0).expect("valid ayanamsha");
    assert_eq!(value.degrees(), 0.0);
    assert!(value.degrees().is_sign_positive());

    assert!(matches!(
        AyanamshaValue::new(Ayanamsha::Lahiri, f64::NAN),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));
    assert!(matches!(
        AyanamshaValue::new(Ayanamsha::Lahiri, f64::INFINITY),
        Err(Error::Input(InputError::NonFinite { .. }))
    ));
}

#[test]
fn point_set_default_chart_and_all_bodies() {
    let default_points = PointSet::default_chart();
    assert!(default_points.contains(EphemerisPoint::Body(Body::Sun)));
    assert!(default_points.contains(EphemerisPoint::Body(Body::Moon)));
    assert!(default_points.contains(EphemerisPoint::Body(Body::Neptune)));
    assert!(!default_points.contains(EphemerisPoint::Body(Body::Pluto)));
    assert!(default_points.contains(EphemerisPoint::Node(Node::MeanNorth)));
    assert!(default_points.contains(EphemerisPoint::Node(Node::MeanSouth)));
    assert!(default_points.contains(EphemerisPoint::Node(Node::TrueNorth)));
    assert!(default_points.contains(EphemerisPoint::Node(Node::TrueSouth)));
    assert!(default_points.contains(EphemerisPoint::Lilith(LilithKind::Mean)));
    assert!(
        !default_points.contains(EphemerisPoint::Lilith(LilithKind::True)),
        "default chart must keep only Mean Lilith"
    );
    assert!(
        !default_points.contains(EphemerisPoint::Selena),
        "default chart must not include Selena"
    );

    let all_bodies = PointSet::all_bodies();
    for body in [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        assert!(all_bodies.contains(EphemerisPoint::Body(body)));
    }
    assert!(!all_bodies.contains(EphemerisPoint::Node(Node::MeanNorth)));
    assert!(!all_bodies.contains(EphemerisPoint::Lilith(LilithKind::Mean)));
    assert!(!all_bodies.contains(EphemerisPoint::Lilith(LilithKind::True)));
    assert!(!all_bodies.contains(EphemerisPoint::Selena));

    let with_pluto = default_points.with(EphemerisPoint::Body(Body::Pluto));
    assert!(with_pluto.contains(EphemerisPoint::Body(Body::Pluto)));
    assert_eq!(
        with_pluto.without(EphemerisPoint::Body(Body::Pluto)),
        default_points
    );

    // True Lilith занимает отдельный бит и не конфликтует с Mean и Pluto.
    let with_true = default_points.with(EphemerisPoint::Lilith(LilithKind::True));
    assert!(with_true.contains(EphemerisPoint::Lilith(LilithKind::Mean)));
    assert!(with_true.contains(EphemerisPoint::Lilith(LilithKind::True)));
    assert!(!with_true.contains(EphemerisPoint::Body(Body::Pluto)));
    assert_eq!(
        with_true.without(EphemerisPoint::Lilith(LilithKind::True)),
        default_points
    );

    // Selena занимает отдельный бит (17-й), не конфликтуя с остальными.
    let with_selena = default_points.with(EphemerisPoint::Selena);
    assert!(with_selena.contains(EphemerisPoint::Selena));
    assert!(with_selena.contains(EphemerisPoint::Lilith(LilithKind::Mean)));
    assert!(!with_selena.contains(EphemerisPoint::Body(Body::Pluto)));
    assert_eq!(with_selena.without(EphemerisPoint::Selena), default_points);
    assert_eq!(LilithKind::Mean.to_string(), "Mean");
    assert_eq!(LilithKind::True.to_string(), "True");
}

#[test]
fn ephemeris_point_converts_to_chart_point() {
    assert_eq!(
        ChartPoint::from(EphemerisPoint::Body(Body::Mars)),
        ChartPoint::Body(Body::Mars)
    );
    assert_eq!(
        ChartPoint::from(EphemerisPoint::Node(Node::TrueSouth)),
        ChartPoint::Node(Node::TrueSouth)
    );
    assert_eq!(
        ChartPoint::from(EphemerisPoint::Lilith(LilithKind::Mean)),
        ChartPoint::Lilith(LilithKind::Mean)
    );
    assert_eq!(
        ChartPoint::from(EphemerisPoint::Lilith(LilithKind::True)),
        ChartPoint::Lilith(LilithKind::True)
    );
    assert_eq!(ChartPoint::from(EphemerisPoint::Selena), ChartPoint::Selena);
}

#[test]
fn house_number_accepts_only_one_to_twelve() {
    for number in 1..=12 {
        let house = HouseNumber::new(number).expect("valid house number");
        assert_eq!(house.get(), number);
    }
    assert!(matches!(
        HouseNumber::new(0),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        HouseNumber::new(13),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
}

#[test]
fn house_options_defaults_and_fallback() {
    let default = HouseOptions::default();
    assert_eq!(default.system, HouseSystem::Placidus);
    assert_eq!(default.fallback, HouseFallback::Error);
    let custom = HouseOptions::new(HouseSystem::Sripati);
    assert_eq!(custom.system, HouseSystem::Sripati);
    assert_eq!(custom.fallback, HouseFallback::Error);
}

fn equal_houses() -> Houses {
    let boundaries = std::array::from_fn(|index| longitude(index as f64 * 30.0));
    let madhyas = std::array::from_fn(|index| longitude(index as f64 * 30.0 + 15.0));
    Houses::new(HouseSystem::EqualAsc, boundaries, madhyas).expect("valid houses")
}

#[test]
fn houses_house_of_uses_half_open_boundaries() {
    let houses = equal_houses();
    let expected = [
        (0.0, 1),
        (0.001, 1),
        (29.999, 1),
        (30.0, 2),
        (59.999, 2),
        (90.0, 4),
        (180.0, 7),
        (330.0, 12),
        (359.999, 12),
    ];
    for (degrees, house) in expected {
        assert_eq!(
            houses.house_of(longitude(degrees)),
            HouseNumber::new(house).expect("valid expected house")
        );
        assert_eq!(
            houses.house_of(longitude(degrees - 360.0)),
            HouseNumber::new(house).expect("valid expected house")
        );
    }
    assert_eq!(
        houses.house_of(longitude(-0.0)),
        HouseNumber::new(1).expect("valid expected house")
    );
    assert_eq!(
        houses
            .boundary(HouseNumber::new(1).expect("valid"))
            .degrees(),
        0.0
    );
    assert_eq!(
        houses.madhya(HouseNumber::new(1).expect("valid")).degrees(),
        15.0
    );
    assert_eq!(
        houses.span_degrees(HouseNumber::new(2).expect("valid")),
        30.0
    );
}

#[test]
fn houses_constructor_rejects_broken_invariants() {
    let boundaries = std::array::from_fn(|index| longitude(index as f64 * 30.0));
    let madhyas = std::array::from_fn(|index| longitude(index as f64 * 30.0 + 15.0));

    let mut duplicate = boundaries;
    duplicate[1] = duplicate[0];
    assert!(matches!(
        Houses::new(HouseSystem::EqualAsc, duplicate, madhyas),
        Err(Error::House(HouseError::DegenerateGeometry {
            reason: HouseUndefinedReason::NonMonotonicBoundaries,
            ..
        }))
    ));

    let mut madhya_on_boundary = madhyas;
    madhya_on_boundary[0] = boundaries[0];
    assert!(matches!(
        Houses::new(HouseSystem::EqualAsc, boundaries, madhya_on_boundary),
        Err(Error::House(HouseError::DegenerateGeometry {
            reason: HouseUndefinedReason::NoSolution,
            ..
        }))
    ));

    let mut madhya_in_wrong_house = madhyas;
    madhya_in_wrong_house[0] = longitude(45.0);
    assert!(matches!(
        Houses::new(HouseSystem::EqualAsc, boundaries, madhya_in_wrong_house),
        Err(Error::House(HouseError::DegenerateGeometry {
            reason: HouseUndefinedReason::NoSolution,
            ..
        }))
    ));

    let reversed = std::array::from_fn(|index| longitude(330.0 - index as f64 * 30.0));
    assert!(Houses::new(HouseSystem::EqualAsc, reversed, madhyas).is_err());
}

const MAJOR_ASPECT_KINDS: [AspectKind; 5] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
];

const MINOR_ASPECT_KINDS: [AspectKind; 6] = [
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

const HARMONIC_ASPECT_KINDS: [AspectKind; 2] = [AspectKind::Septile, AspectKind::Novile];

const EXTENDED_HARMONIC_ASPECT_KINDS: [AspectKind; 7] = [
    AspectKind::Semiseptile,
    AspectKind::Decile,
    AspectKind::Tredecile,
    AspectKind::Quindecile,
    AspectKind::Vigintile,
    AspectKind::Binovile,
    AspectKind::Triseptile,
];

const COMPLETE_ASPECT_KINDS: [AspectKind; 13] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
    AspectKind::Septile,
    AspectKind::Novile,
];

const ALL_ASPECT_KINDS: [AspectKind; 20] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
    AspectKind::Septile,
    AspectKind::Novile,
    AspectKind::Semiseptile,
    AspectKind::Decile,
    AspectKind::Tredecile,
    AspectKind::Quindecile,
    AspectKind::Vigintile,
    AspectKind::Binovile,
    AspectKind::Triseptile,
];

#[test]
fn aspect_options_major_orbs_and_validation() {
    let options = AspectOptions::default();
    assert_eq!(
        options.orb_degrees(AspectKind::Conjunction),
        Some(DEFAULT_ORB_CONJUNCTION_DEG)
    );
    assert_eq!(
        options.orb_degrees(AspectKind::Sextile),
        Some(DEFAULT_ORB_SEXTILE_DEG)
    );
    assert_eq!(
        options.orb_degrees(AspectKind::Square),
        Some(DEFAULT_ORB_SQUARE_DEG)
    );
    assert_eq!(
        options.orb_degrees(AspectKind::Trine),
        Some(DEFAULT_ORB_TRINE_DEG)
    );
    assert_eq!(
        options.orb_degrees(AspectKind::Opposition),
        Some(DEFAULT_ORB_OPPOSITION_DEG)
    );
    assert!(!options.includes_angles());
    assert!(!options.includes_nodes());
    assert!(!options.includes_lots());

    assert_eq!(AspectKind::Conjunction.exact_degrees(), 0.0);
    assert_eq!(AspectKind::Sextile.exact_degrees(), 60.0);
    assert_eq!(AspectKind::Square.exact_degrees(), 90.0);
    assert_eq!(AspectKind::Trine.exact_degrees(), 120.0);
    assert_eq!(AspectKind::Opposition.exact_degrees(), 180.0);
    assert!((AspectKind::Septile.exact_degrees() - 360.0 / 7.0).abs() < 1e-12);
    assert_eq!(AspectKind::Septile.exact_degrees(), 360.0 / 7.0);
    assert_eq!(AspectKind::Novile.exact_degrees(), 40.0);
    assert_eq!(AspectKind::Semiseptile.exact_degrees(), 360.0 / 14.0);
    assert!((AspectKind::Semiseptile.exact_degrees() - 25.714_285_714_285_715).abs() < 1e-12);
    assert_eq!(AspectKind::Decile.exact_degrees(), 36.0);
    assert_eq!(AspectKind::Tredecile.exact_degrees(), 108.0);
    assert_eq!(AspectKind::Quindecile.exact_degrees(), 24.0);
    assert_eq!(AspectKind::Vigintile.exact_degrees(), 18.0);
    assert_eq!(AspectKind::Binovile.exact_degrees(), 80.0);
    assert!((AspectKind::Triseptile.exact_degrees() - 3.0 * 360.0 / 7.0).abs() < 1e-12);
    assert!((AspectKind::Triseptile.exact_degrees() - 154.285_714_285_714_28).abs() < 1e-12);

    let custom = options
        .clone()
        .with_aspect(AspectKind::Trine, 5.5)
        .expect("valid orb")
        .include_angles(true)
        .include_nodes(true)
        .include_lots(true);
    assert_eq!(custom.orb_degrees(AspectKind::Trine), Some(5.5));
    assert_eq!(custom.orb_degrees(AspectKind::Square), Some(7.0));
    assert!(custom.includes_angles());
    assert!(custom.includes_nodes());
    assert!(custom.includes_lots());

    let none = AspectOptions::none();
    for kind in [
        AspectKind::Conjunction,
        AspectKind::Sextile,
        AspectKind::Square,
        AspectKind::Trine,
        AspectKind::Opposition,
    ] {
        assert_eq!(none.orb_degrees(kind), None);
    }
    assert_eq!(
        none.clone()
            .with_aspect(AspectKind::Square, -0.0)
            .expect("zero orb is valid")
            .orb_degrees(AspectKind::Square),
        Some(0.0)
    );
    assert_eq!(
        none.with_aspect(AspectKind::Square, 180.0)
            .expect("180 degree orb is valid")
            .orb_degrees(AspectKind::Square),
        Some(180.0)
    );

    for invalid in [-0.1, 180.1, 1e308] {
        assert!(matches!(
            options.clone().with_aspect(AspectKind::Square, invalid),
            Err(Error::Input(InputError::OutOfRange { .. }))
        ));
    }
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            options.clone().with_aspect(AspectKind::Square, invalid),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn aspect_kind_exact_degrees_cover_major_and_minor() {
    let expected = [
        (AspectKind::Conjunction, 0.0),
        (AspectKind::Sextile, 60.0),
        (AspectKind::Square, 90.0),
        (AspectKind::Trine, 120.0),
        (AspectKind::Opposition, 180.0),
        (AspectKind::Semisextile, 30.0),
        (AspectKind::Semisquare, 45.0),
        (AspectKind::Quintile, 72.0),
        (AspectKind::Sesquiquadrate, 135.0),
        (AspectKind::Biquintile, 144.0),
        (AspectKind::Quincunx, 150.0),
        (AspectKind::Septile, 360.0 / 7.0),
        (AspectKind::Novile, 40.0),
        (AspectKind::Semiseptile, 360.0 / 14.0),
        (AspectKind::Decile, 36.0),
        (AspectKind::Tredecile, 108.0),
        (AspectKind::Quindecile, 24.0),
        (AspectKind::Vigintile, 18.0),
        (AspectKind::Binovile, 80.0),
        (AspectKind::Triseptile, 3.0 * 360.0 / 7.0),
    ];
    assert_eq!(expected.len(), ALL_ASPECT_KINDS.len());
    for (kind, degrees) in expected {
        assert_eq!(kind.exact_degrees(), degrees, "{kind:?}");
    }
}

#[test]
fn aspect_options_minor_and_all_profiles() {
    let major = AspectOptions::major();
    for kind in MAJOR_ASPECT_KINDS {
        assert!(major.orb_degrees(kind).is_some(), "{kind:?}");
    }
    for kind in MINOR_ASPECT_KINDS
        .into_iter()
        .chain(HARMONIC_ASPECT_KINDS)
        .chain(EXTENDED_HARMONIC_ASPECT_KINDS)
    {
        assert_eq!(major.orb_degrees(kind), None, "{kind:?}");
    }
    assert_eq!(AspectOptions::default(), major);

    let minor = AspectOptions::minor();
    for kind in MAJOR_ASPECT_KINDS {
        assert_eq!(minor.orb_degrees(kind), None, "{kind:?}");
    }
    for (kind, orb) in [
        (AspectKind::Semisextile, DEFAULT_ORB_SEMISEXTILE_DEG),
        (AspectKind::Semisquare, DEFAULT_ORB_SEMISQUARE_DEG),
        (AspectKind::Quintile, DEFAULT_ORB_QUINTILE_DEG),
        (AspectKind::Sesquiquadrate, DEFAULT_ORB_SESQUIQUADRATE_DEG),
        (AspectKind::Biquintile, DEFAULT_ORB_BIQUINTILE_DEG),
        (AspectKind::Quincunx, DEFAULT_ORB_QUINCUNX_DEG),
    ] {
        assert_eq!(minor.orb_degrees(kind), Some(orb), "{kind:?}");
    }
    for kind in HARMONIC_ASPECT_KINDS
        .into_iter()
        .chain(EXTENDED_HARMONIC_ASPECT_KINDS)
    {
        assert_eq!(minor.orb_degrees(kind), None, "{kind:?}");
    }
    assert!(!minor.includes_angles());
    assert!(!minor.includes_nodes());
    assert!(!minor.includes_lots());

    let all = AspectOptions::all();
    for (kind, orb) in [
        (AspectKind::Conjunction, DEFAULT_ORB_CONJUNCTION_DEG),
        (AspectKind::Sextile, DEFAULT_ORB_SEXTILE_DEG),
        (AspectKind::Square, DEFAULT_ORB_SQUARE_DEG),
        (AspectKind::Trine, DEFAULT_ORB_TRINE_DEG),
        (AspectKind::Opposition, DEFAULT_ORB_OPPOSITION_DEG),
        (AspectKind::Semisextile, DEFAULT_ORB_SEMISEXTILE_DEG),
        (AspectKind::Semisquare, DEFAULT_ORB_SEMISQUARE_DEG),
        (AspectKind::Quintile, DEFAULT_ORB_QUINTILE_DEG),
        (AspectKind::Sesquiquadrate, DEFAULT_ORB_SESQUIQUADRATE_DEG),
        (AspectKind::Biquintile, DEFAULT_ORB_BIQUINTILE_DEG),
        (AspectKind::Quincunx, DEFAULT_ORB_QUINCUNX_DEG),
    ] {
        assert_eq!(all.orb_degrees(kind), Some(orb), "{kind:?}");
    }
    for kind in HARMONIC_ASPECT_KINDS
        .into_iter()
        .chain(EXTENDED_HARMONIC_ASPECT_KINDS)
    {
        assert_eq!(all.orb_degrees(kind), None, "{kind:?}");
    }
    assert!(!all.includes_angles());
    assert!(!all.includes_nodes());
    assert!(!all.includes_lots());

    let harmonics = AspectOptions::harmonics();
    for kind in MAJOR_ASPECT_KINDS
        .into_iter()
        .chain(MINOR_ASPECT_KINDS)
        .chain(EXTENDED_HARMONIC_ASPECT_KINDS)
    {
        assert_eq!(harmonics.orb_degrees(kind), None, "{kind:?}");
    }
    for (kind, orb) in [
        (AspectKind::Septile, DEFAULT_ORB_SEPTILE_DEG),
        (AspectKind::Novile, DEFAULT_ORB_NOVILE_DEG),
    ] {
        assert_eq!(harmonics.orb_degrees(kind), Some(orb), "{kind:?}");
    }
    assert!(!harmonics.includes_angles());
    assert!(!harmonics.includes_nodes());
    assert!(!harmonics.includes_lots());

    let complete = AspectOptions::complete();
    for (kind, orb) in [
        (AspectKind::Conjunction, DEFAULT_ORB_CONJUNCTION_DEG),
        (AspectKind::Sextile, DEFAULT_ORB_SEXTILE_DEG),
        (AspectKind::Square, DEFAULT_ORB_SQUARE_DEG),
        (AspectKind::Trine, DEFAULT_ORB_TRINE_DEG),
        (AspectKind::Opposition, DEFAULT_ORB_OPPOSITION_DEG),
        (AspectKind::Semisextile, DEFAULT_ORB_SEMISEXTILE_DEG),
        (AspectKind::Semisquare, DEFAULT_ORB_SEMISQUARE_DEG),
        (AspectKind::Quintile, DEFAULT_ORB_QUINTILE_DEG),
        (AspectKind::Sesquiquadrate, DEFAULT_ORB_SESQUIQUADRATE_DEG),
        (AspectKind::Biquintile, DEFAULT_ORB_BIQUINTILE_DEG),
        (AspectKind::Quincunx, DEFAULT_ORB_QUINCUNX_DEG),
        (AspectKind::Septile, DEFAULT_ORB_SEPTILE_DEG),
        (AspectKind::Novile, DEFAULT_ORB_NOVILE_DEG),
    ] {
        assert_eq!(complete.orb_degrees(kind), Some(orb), "{kind:?}");
    }
    for kind in COMPLETE_ASPECT_KINDS {
        assert!(complete.orb_degrees(kind).is_some(), "{kind:?}");
    }
    for kind in EXTENDED_HARMONIC_ASPECT_KINDS {
        assert_eq!(complete.orb_degrees(kind), None, "{kind:?}");
    }

    let extended = AspectOptions::extended_harmonics();
    for kind in MAJOR_ASPECT_KINDS
        .into_iter()
        .chain(MINOR_ASPECT_KINDS)
        .chain(HARMONIC_ASPECT_KINDS)
    {
        assert_eq!(extended.orb_degrees(kind), None, "{kind:?}");
    }
    for (kind, orb) in [
        (AspectKind::Semiseptile, DEFAULT_ORB_SEMISEPTILE_DEG),
        (AspectKind::Decile, DEFAULT_ORB_DECILE_DEG),
        (AspectKind::Tredecile, DEFAULT_ORB_TREDECILE_DEG),
        (AspectKind::Quindecile, DEFAULT_ORB_QUINDECILE_DEG),
        (AspectKind::Vigintile, DEFAULT_ORB_VIGINTILE_DEG),
        (AspectKind::Binovile, DEFAULT_ORB_BINOVILE_DEG),
        (AspectKind::Triseptile, DEFAULT_ORB_TRISEPTILE_DEG),
    ] {
        assert_eq!(extended.orb_degrees(kind), Some(orb), "{kind:?}");
    }
    assert_eq!(DEFAULT_ORB_SEMISEPTILE_DEG, 1.0);
    assert_eq!(DEFAULT_ORB_DECILE_DEG, 1.5);
    assert_eq!(DEFAULT_ORB_TREDECILE_DEG, 1.5);
    assert_eq!(DEFAULT_ORB_QUINDECILE_DEG, 1.5);
    assert_eq!(DEFAULT_ORB_VIGINTILE_DEG, 1.0);
    assert_eq!(DEFAULT_ORB_BINOVILE_DEG, 1.5);
    assert_eq!(DEFAULT_ORB_TRISEPTILE_DEG, 1.0);
    assert!(!extended.includes_angles());
    assert!(!extended.includes_nodes());
    assert!(!extended.includes_lots());

    let full = AspectOptions::full();
    for (kind, orb) in [
        (AspectKind::Conjunction, DEFAULT_ORB_CONJUNCTION_DEG),
        (AspectKind::Sextile, DEFAULT_ORB_SEXTILE_DEG),
        (AspectKind::Square, DEFAULT_ORB_SQUARE_DEG),
        (AspectKind::Trine, DEFAULT_ORB_TRINE_DEG),
        (AspectKind::Opposition, DEFAULT_ORB_OPPOSITION_DEG),
        (AspectKind::Semisextile, DEFAULT_ORB_SEMISEXTILE_DEG),
        (AspectKind::Semisquare, DEFAULT_ORB_SEMISQUARE_DEG),
        (AspectKind::Quintile, DEFAULT_ORB_QUINTILE_DEG),
        (AspectKind::Sesquiquadrate, DEFAULT_ORB_SESQUIQUADRATE_DEG),
        (AspectKind::Biquintile, DEFAULT_ORB_BIQUINTILE_DEG),
        (AspectKind::Quincunx, DEFAULT_ORB_QUINCUNX_DEG),
        (AspectKind::Septile, DEFAULT_ORB_SEPTILE_DEG),
        (AspectKind::Novile, DEFAULT_ORB_NOVILE_DEG),
        (AspectKind::Semiseptile, DEFAULT_ORB_SEMISEPTILE_DEG),
        (AspectKind::Decile, DEFAULT_ORB_DECILE_DEG),
        (AspectKind::Tredecile, DEFAULT_ORB_TREDECILE_DEG),
        (AspectKind::Quindecile, DEFAULT_ORB_QUINDECILE_DEG),
        (AspectKind::Vigintile, DEFAULT_ORB_VIGINTILE_DEG),
        (AspectKind::Binovile, DEFAULT_ORB_BINOVILE_DEG),
        (AspectKind::Triseptile, DEFAULT_ORB_TRISEPTILE_DEG),
    ] {
        assert_eq!(full.orb_degrees(kind), Some(orb), "{kind:?}");
    }
    for kind in ALL_ASPECT_KINDS {
        assert!(full.orb_degrees(kind).is_some(), "{kind:?}");
    }
    assert!(!full.includes_angles());
    assert!(!full.includes_nodes());
    assert!(!full.includes_lots());

    assert_eq!(AspectOptions::extended(), extended);
    assert_eq!(AspectOptions::all_with_harmonics(), full);

    let none = AspectOptions::none();
    for kind in ALL_ASPECT_KINDS {
        assert_eq!(none.orb_degrees(kind), None, "{kind:?}");
    }
}

#[test]
fn aspect_options_with_aspect_supports_every_kind_and_boundaries() {
    for kind in ALL_ASPECT_KINDS {
        let custom = AspectOptions::none()
            .with_aspect(kind, 3.25)
            .expect("valid orb");
        assert_eq!(custom.orb_degrees(kind), Some(3.25), "{kind:?}");
        for other in ALL_ASPECT_KINDS {
            if other != kind {
                assert_eq!(custom.orb_degrees(other), None, "{kind:?} vs {other:?}");
            }
        }

        let zero = AspectOptions::none()
            .with_aspect(kind, -0.0)
            .expect("zero orb is valid");
        assert_eq!(zero.orb_degrees(kind), Some(0.0), "{kind:?}");

        let max = AspectOptions::none()
            .with_aspect(kind, 180.0)
            .expect("180 degree orb is valid");
        assert_eq!(max.orb_degrees(kind), Some(180.0), "{kind:?}");

        for invalid in [-0.1, 180.1, 1e308] {
            assert!(
                matches!(
                    AspectOptions::none().with_aspect(kind, invalid),
                    Err(Error::Input(InputError::OutOfRange { .. }))
                ),
                "{kind:?} with {invalid}"
            );
        }
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                matches!(
                    AspectOptions::none().with_aspect(kind, invalid),
                    Err(Error::Input(InputError::NonFinite { .. }))
                ),
                "{kind:?} with {invalid}"
            );
        }
    }

    let flags = AspectOptions::minor()
        .include_angles(true)
        .include_nodes(true)
        .include_lots(true);
    assert!(flags.includes_angles());
    assert!(flags.includes_nodes());
    assert!(flags.includes_lots());
}

#[test]
fn aspect_accepts_minor_kinds_with_exact_and_orb_values() {
    let first = ChartPoint::Body(Body::Sun);
    let second = ChartPoint::Body(Body::Moon);
    for kind in MINOR_ASPECT_KINDS {
        let exact = kind.exact_degrees();
        let exact_aspect =
            Aspect::new(second, first, kind, exact).expect("exact minor aspect is valid");
        assert_eq!(exact_aspect.kind(), kind);
        assert_eq!(exact_aspect.first(), first);
        assert_eq!(exact_aspect.second(), second);
        assert_eq!(exact_aspect.exact_degrees(), exact);
        assert_eq!(exact_aspect.separation_degrees(), exact);
        assert_eq!(exact_aspect.orb_degrees(), 0.0);

        let shifted = exact + 2.5;
        let orb_aspect = Aspect::new(first, second, kind, shifted).expect("valid separation");
        assert_eq!(orb_aspect.exact_degrees(), exact);
        assert!((orb_aspect.orb_degrees() - 2.5).abs() < 1e-12, "{kind:?}");
    }
}

#[cfg(feature = "serde")]
#[test]
fn aspect_kind_and_options_serde_roundtrip() {
    for kind in ALL_ASPECT_KINDS {
        let json = serde_json::to_string(&kind).expect("serialize AspectKind");
        assert_eq!(json, format!("\"{kind:?}\""));
        let decoded: AspectKind = serde_json::from_str(&json).expect("deserialize AspectKind");
        assert_eq!(decoded, kind);
    }
    for options in [
        AspectOptions::major(),
        AspectOptions::minor(),
        AspectOptions::all(),
        AspectOptions::harmonics(),
        AspectOptions::extended_harmonics(),
        AspectOptions::complete(),
        AspectOptions::full(),
        AspectOptions::none(),
        AspectOptions::minor()
            .with_aspect(AspectKind::Quincunx, 4.0)
            .expect("valid custom orb")
            .include_angles(true)
            .include_nodes(true)
            .include_lots(true),
    ] {
        let json = serde_json::to_string(&options).expect("serialize AspectOptions");
        let decoded: AspectOptions =
            serde_json::from_str(&json).expect("deserialize AspectOptions");
        assert_eq!(decoded, options);
    }
    let invalid = serde_json::json!({
        "orbs": [null, null, null, null, null, null, null, null, null, null, null, null, -1.0],
        "include_angles": false,
        "include_nodes": false,
        "include_lots": false,
    });
    assert!(serde_json::from_value::<AspectOptions>(invalid).is_err());
    let mut wrong_length =
        serde_json::to_value(AspectOptions::full()).expect("serialize full options");
    wrong_length["orbs"]
        .as_array_mut()
        .expect("orbs array")
        .pop();
    assert!(serde_json::from_value::<AspectOptions>(wrong_length).is_err());
}

#[test]
fn aspect_validates_and_canonicalizes() {
    let sun = ChartPoint::Body(Body::Sun);
    let moon = ChartPoint::Body(Body::Moon);
    let aspect = Aspect::new(moon, sun, AspectKind::Square, 85.0).expect("valid aspect");
    assert_eq!(aspect.first(), sun);
    assert_eq!(aspect.second(), moon);
    assert_eq!(aspect.kind(), AspectKind::Square);
    assert_eq!(aspect.exact_degrees(), 90.0);
    assert_eq!(aspect.separation_degrees(), 85.0);
    assert_eq!(aspect.orb_degrees(), 5.0);

    let exact = Aspect::new(sun, moon, AspectKind::Conjunction, -0.0).expect("valid aspect");
    assert_eq!(exact.separation_degrees(), 0.0);
    assert!(exact.separation_degrees().is_sign_positive());
    assert_eq!(exact.orb_degrees(), 0.0);

    assert!(matches!(
        Aspect::new(sun, sun, AspectKind::Conjunction, 0.0),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    for invalid in [-0.1, 180.1, 1e308] {
        assert!(matches!(
            Aspect::new(sun, moon, AspectKind::Square, invalid),
            Err(Error::Input(InputError::OutOfRange { .. }))
        ));
    }
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Aspect::new(sun, moon, AspectKind::Square, invalid),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn decans_and_terms_validate_ranges() {
    for index in 1..=3 {
        let decan = Decan::new(Sign::Aries, index, ClassicalPlanet::Mars).expect("valid decan");
        assert_eq!(decan.sign(), Sign::Aries);
        assert_eq!(decan.index(), index);
        assert_eq!(decan.ruler(), ClassicalPlanet::Mars);
    }
    for invalid in [0, 4, u8::MAX] {
        assert!(matches!(
            Decan::new(Sign::Aries, invalid, ClassicalPlanet::Mars),
            Err(Error::Input(InputError::OutOfRange { .. }))
        ));
    }

    let term = Term::new(Sign::Aries, -0.0, 6.0, ClassicalPlanet::Jupiter).expect("valid term");
    assert_eq!(term.sign(), Sign::Aries);
    assert_eq!(term.start_degree(), 0.0);
    assert!(term.start_degree().is_sign_positive());
    assert_eq!(term.end_degree(), 6.0);
    assert_eq!(term.ruler(), ClassicalPlanet::Jupiter);

    assert!(Term::new(Sign::Aries, 0.0, 30.0, ClassicalPlanet::Jupiter).is_ok());
    assert!(matches!(
        Term::new(Sign::Aries, 6.0, 6.0, ClassicalPlanet::Jupiter),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        Term::new(Sign::Aries, 10.0, 6.0, ClassicalPlanet::Jupiter),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        Term::new(Sign::Aries, -1.0, 6.0, ClassicalPlanet::Jupiter),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        Term::new(Sign::Aries, 0.0, 30.1, ClassicalPlanet::Jupiter),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Term::new(Sign::Aries, invalid, 6.0, ClassicalPlanet::Jupiter),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            Term::new(Sign::Aries, 0.0, invalid, ClassicalPlanet::Jupiter),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn chart_options_default_and_builder() {
    let options = ChartOptions::default();
    assert_eq!(options.get_zodiac(), Zodiac::Tropical);
    assert_eq!(options.get_house_system(), HouseSystem::Placidus);
    assert_eq!(options.get_house_fallback(), HouseFallback::Error);
    assert_eq!(options.get_points(), PointSet::default_chart());
    assert_eq!(options.get_frame(), PositionFrame::ApparentGeocentric);
    assert_eq!(options.aspects_options(), &AspectOptions::major());
    assert_eq!(options.get_selena_convention(), SelenaConvention::default());
    assert_eq!(ChartOptions::new(), options);

    let custom_convention = SelenaConvention::mean_seven_year(2_451_545.0, 10.0).unwrap();
    let custom = ChartOptions::new()
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .house_system(HouseSystem::Sripati)
        .house_fallback(HouseFallback::WholeSign)
        .points(PointSet::all_bodies())
        .frame(PositionFrame::ApparentTopocentric)
        .aspects(AspectOptions::none())
        .selena_convention(custom_convention);
    assert_eq!(custom.get_zodiac(), Zodiac::Sidereal(Ayanamsha::Lahiri));
    assert_eq!(custom.get_house_system(), HouseSystem::Sripati);
    assert_eq!(custom.get_house_fallback(), HouseFallback::WholeSign);
    assert_eq!(custom.get_points(), PointSet::all_bodies());
    assert_eq!(custom.get_frame(), PositionFrame::ApparentTopocentric);
    assert_eq!(custom.aspects_options(), &AspectOptions::none());
    assert_eq!(custom.get_selena_convention(), custom_convention);
}

fn position(point: ChartPoint, longitude_degrees: f64, house: u8) -> PointPosition {
    PointPosition::new(
        point,
        longitude(longitude_degrees),
        latitude(0.0),
        HouseNumber::new(house).expect("valid house"),
        PositionOrigin::Derived,
    )
}

#[test]
fn point_position_validates_optional_values_and_exposes_getters() {
    let sun = ChartPoint::Body(Body::Sun);
    let base = PointPosition::new(
        sun,
        longitude(10.0),
        latitude(-0.0),
        HouseNumber::new(1).expect("valid house"),
        PositionOrigin::ApparentGeocentric,
    );
    assert_eq!(base.point(), sun);
    assert_eq!(base.longitude().degrees(), 10.0);
    assert_eq!(base.latitude().degrees(), 0.0);
    assert!(base.latitude().degrees().is_sign_positive());
    assert_eq!(base.house().get(), 1);
    assert_eq!(base.origin(), PositionOrigin::ApparentGeocentric);
    assert_eq!(base.distance_au(), None);
    assert_eq!(base.longitude_speed_deg_per_day(), None);
    assert_eq!(base.motion(), None);

    let full = base
        .clone()
        .with_distance_au(Some(1.5))
        .expect("valid distance")
        .with_longitude_speed_deg_per_day(Some(-0.0))
        .expect("valid speed")
        .with_motion(Some(Motion::Retrograde));
    assert_eq!(full.distance_au(), Some(1.5));
    assert_eq!(full.longitude_speed_deg_per_day(), Some(0.0));
    assert!(
        full.longitude_speed_deg_per_day()
            .expect("some")
            .is_sign_positive()
    );
    assert_eq!(full.motion(), Some(Motion::Retrograde));

    assert!(base.clone().with_distance_au(None).is_ok());
    assert!(base.clone().with_distance_au(Some(-0.0)).is_ok());
    assert!(matches!(
        base.clone().with_distance_au(Some(-1.0)),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            base.clone().with_distance_au(Some(invalid)),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            base.clone().with_longitude_speed_deg_per_day(Some(invalid)),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn positions_sort_canonically_and_reject_duplicates() {
    let sun = ChartPoint::Body(Body::Sun);
    let angle = ChartPoint::Angle(ChartAngle::Ascendant);
    let node = ChartPoint::Node(Node::MeanNorth);

    let positions = Positions::new(vec![
        position(angle, 10.0, 1),
        position(sun, 20.0, 1),
        position(node, 30.0, 1),
    ])
    .expect("unique points");
    let points: Vec<ChartPoint> = positions.iter().map(|position| position.point()).collect();
    assert_eq!(points, vec![sun, node, angle]);
    assert_eq!(positions.len(), 3);
    assert!(!positions.is_empty());
    assert_eq!(
        positions
            .get(node)
            .expect("node is present")
            .longitude()
            .degrees(),
        30.0
    );
    assert!(positions.get(ChartPoint::Body(Body::Moon)).is_none());

    let empty = Positions::new(Vec::new()).expect("empty positions");
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);

    assert!(matches!(
        Positions::new(vec![position(sun, 20.0, 1), position(sun, 21.0, 1),]),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
}

#[test]
fn provenance_exposes_metadata_through_getters() {
    let engine = EphemerisInfo::new(
        "octant",
        "VSOP87E+ELP2000-82B",
        None,
        "BarycentricEclipticJ2000",
        "TDB",
    )
    .expect("valid engine info");
    let models = ModelVersions::new(
        "IAU 2006",
        "IAU 2000B",
        "IAU 2006 GMST/GAST",
        "special-relativistic",
        "IAU 2006",
        "test",
        "test",
    )
    .expect("valid model versions");
    assert_eq!(engine.engine(), "octant");
    assert_eq!(engine.model(), "VSOP87E+ELP2000-82B");
    assert_eq!(engine.revision(), None);
    assert_eq!(engine.raw_frame(), "BarycentricEclipticJ2000");
    assert_eq!(engine.raw_time_scale(), "TDB");
    assert_eq!(models.precession(), "IAU 2006");
    assert_eq!(models.nutation(), "IAU 2000B");
    assert_eq!(models.earth_rotation(), "IAU 2006 GMST/GAST");
    assert_eq!(models.aberration(), "special-relativistic");
    assert_eq!(models.frame_bias(), "IAU 2006");
    assert_eq!(models.delta_t(), "test");
    assert_eq!(models.tzdb(), "test");

    let provenance = Provenance::new(engine.clone(), models.clone());
    assert_eq!(provenance.engine(), &engine);
    assert_eq!(provenance.models(), &models);

    assert!(matches!(
        EphemerisInfo::new("", "model", None, "frame", "TDB"),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    assert!(matches!(
        EphemerisInfo::new("engine", "model", Some(""), "frame", "TDB"),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    assert!(matches!(
        ModelVersions::new("", "b", "c", "d", "e", "f", "g"),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
}

#[test]
fn provenance_constructors_store_owned_strings_and_enforce_limits() {
    let long = "x".repeat(256);
    let engine = EphemerisInfo::new(
        long.clone(),
        long.clone(),
        Some(&long),
        long.clone(),
        long.clone(),
    )
    .expect("256-byte fields are accepted");
    assert_eq!(engine.engine(), long);
    assert_eq!(engine.model(), long);
    assert_eq!(engine.revision(), Some(long.as_str()));
    assert_eq!(engine.raw_frame(), long);
    assert_eq!(engine.raw_time_scale(), long);

    let models = ModelVersions::new(
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
        long.clone(),
    )
    .expect("256-byte fields are accepted");
    assert_eq!(models.precession(), long);
    assert_eq!(models.nutation(), long);
    assert_eq!(models.earth_rotation(), long);
    assert_eq!(models.aberration(), long);
    assert_eq!(models.frame_bias(), long);
    assert_eq!(models.delta_t(), long);
    assert_eq!(models.tzdb(), long);

    let too_long = "x".repeat(257);
    assert!(matches!(
        EphemerisInfo::new(too_long.clone(), "model", None, "frame", "TDB"),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    assert!(matches!(
        EphemerisInfo::new("engine", "model", Some(&too_long), "frame", "TDB"),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
    assert!(matches!(
        ModelVersions::new(too_long.clone(), "b", "c", "d", "e", "f", "g"),
        Err(Error::Input(InputError::InvalidValue { .. }))
    ));
}

#[test]
fn julian_date_requires_finite_value() {
    let jd = JulianDate::<Tdb>::from_jd(2_451_545.0).expect("finite JD");
    assert_eq!(jd.to_jd(), 2_451_545.0);
    assert!(jd < JulianDate::<Tdb>::from_jd(2_451_546.0).expect("finite JD"));
    let zero = JulianDate::<Tt>::from_jd(-0.0).expect("finite JD");
    assert_eq!(zero.to_jd(), 0.0);
    assert!(zero.to_jd().is_sign_positive());
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            JulianDate::<Tt>::from_jd(invalid),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
}

#[test]
fn warnings_and_errors_display_without_panicking() {
    let warning = Warning::HouseFallback {
        requested: HouseSystem::Placidus,
        used: HouseSystem::WholeSign,
        reason: HouseUndefinedReason::Circumpolar,
    };
    assert!(warning.to_string().contains("Placidus"));
    let error = Error::Ephemeris(EphemerisError::UnsupportedBody {
        body: Body::Pluto,
        engine: "octant".to_owned(),
    });
    assert!(error.to_string().contains("Pluto"));
    assert!(std::error::Error::source(&error).is_some());
    let range_error = RangeError::OutsideGuaranteedRange {
        requested_tt: JulianDate::<Tt>::from_jd(0.0).expect("finite"),
    };
    assert!(range_error.to_string().contains("outside"));
}

#[test]
fn extended_harmonic_aspects_match_exact_angles_and_orbits() {
    let first = ChartPoint::Body(Body::Sun);
    let second = ChartPoint::Body(Body::Moon);
    let cases = [
        (
            AspectKind::Semiseptile,
            360.0 / 14.0,
            DEFAULT_ORB_SEMISEPTILE_DEG,
        ),
        (AspectKind::Decile, 36.0, DEFAULT_ORB_DECILE_DEG),
        (AspectKind::Tredecile, 108.0, DEFAULT_ORB_TREDECILE_DEG),
        (AspectKind::Quindecile, 24.0, DEFAULT_ORB_QUINDECILE_DEG),
        (AspectKind::Vigintile, 18.0, DEFAULT_ORB_VIGINTILE_DEG),
        (AspectKind::Binovile, 80.0, DEFAULT_ORB_BINOVILE_DEG),
        (
            AspectKind::Triseptile,
            3.0 * 360.0 / 7.0,
            DEFAULT_ORB_TRISEPTILE_DEG,
        ),
    ];
    let full = AspectOptions::full();
    for (kind, exact, orb) in cases {
        assert_eq!(kind.exact_degrees(), exact, "{kind:?}");
        assert_eq!(full.orb_degrees(kind), Some(orb), "{kind:?}");
        assert_eq!(
            AspectOptions::extended_harmonics().orb_degrees(kind),
            Some(orb),
            "{kind:?}"
        );
        let exact_aspect = Aspect::new(second, first, kind, exact).expect("exact extended aspect");
        assert_eq!(exact_aspect.kind(), kind);
        assert_eq!(exact_aspect.exact_degrees(), exact);
        assert_eq!(exact_aspect.orb_degrees(), 0.0);
        let shifted =
            Aspect::new(first, second, kind, exact + orb).expect("extended aspect at orb boundary");
        assert!((shifted.orb_degrees() - orb).abs() < 1e-12, "{kind:?}");
    }
}

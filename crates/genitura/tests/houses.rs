use genitura::prelude::*;
use genitura::{Angles, Error, HouseError, HouseUndefinedReason, angles, houses};

const ALL_SYSTEMS: [HouseSystem; 10] = [
    HouseSystem::WholeSign,
    HouseSystem::EqualAsc,
    HouseSystem::EqualMc,
    HouseSystem::Porphyry,
    HouseSystem::Alcabitius,
    HouseSystem::Placidus,
    HouseSystem::Koch,
    HouseSystem::Regiomontanus,
    HouseSystem::Campanus,
    HouseSystem::Sripati,
];

type Cusps6 = [(i32, i32, f64); 6];
type SystemCusps = [(HouseSystem, Cusps6); 10];

fn dms(degrees: i32, minutes: i32, seconds: f64) -> f64 {
    f64::from(degrees) + f64::from(minutes) / 60.0 + seconds / 3600.0
}

fn angular_difference_arcsec(actual: f64, expected: f64) -> f64 {
    let diff = (actual - expected + 180.0).rem_euclid(360.0) - 180.0;
    diff * 3600.0
}

fn assert_within(actual: f64, expected: f64, tolerance_arcsec: f64, context: &str) {
    let diff = angular_difference_arcsec(actual, expected).abs();
    assert!(
        diff <= tolerance_arcsec,
        "{context}: actual {actual:.10} deg, expected {expected:.10} deg, diff {diff:.4}\" > {tolerance_arcsec}\""
    );
}

fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).unwrap();
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap()
}

fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).unwrap(),
        GeographicLongitude::from_degrees(longitude_deg).unwrap(),
        0.0,
    )
    .unwrap()
}

/// Допуск интеграционных сравнений с Swiss/примерами §5.3: модель ΔT/UT1
/// может отличаться от Swiss на DUT1 (до ~0.9 с ≈ 15″ по углам).
const MOMENT_TOLERANCE_ARCSEC: f64 = 15.0;

#[test]
fn greenwich_example_all_systems_and_angles() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let observer = observer(51.5, 0.0);

    let tropical_angles = angles(&moment, &observer, Zodiac::Tropical).expect("Greenwich angles");
    let asc_diff =
        angular_difference_arcsec(tropical_angles.ascendant().degrees(), dms(24, 17, 14.2983));
    let mc_diff =
        angular_difference_arcsec(tropical_angles.midheaven().degrees(), dms(279, 36, 39.9161));
    eprintln!("Greenwich ASC diff={asc_diff:.3}\" MC diff={mc_diff:.3}\"");
    assert!(
        asc_diff.abs() <= MOMENT_TOLERANCE_ARCSEC,
        "ASC diff {asc_diff}\""
    );
    assert!(
        mc_diff.abs() <= MOMENT_TOLERANCE_ARCSEC,
        "MC diff {mc_diff}\""
    );
    assert_within(
        tropical_angles.descendant().degrees(),
        tropical_angles.ascendant().degrees() + 180.0,
        1e-9,
        "DSC = ASC + 180",
    );
    assert_within(
        tropical_angles.imum_coeli().degrees(),
        tropical_angles.midheaven().degrees() + 180.0,
        1e-9,
        "IC = MC + 180",
    );
    assert_within(
        tropical_angles.anti_vertex().degrees(),
        tropical_angles.vertex().degrees() + 180.0,
        1e-9,
        "AntiVertex = Vertex + 180",
    );

    let expected: SystemCusps = [
        (
            HouseSystem::Placidus,
            [
                (24, 17, 14.30),
                (61, 9, 42.48),
                (82, 1, 48.04),
                (99, 36, 39.92),
                (119, 3, 12.14),
                (147, 41, 14.55),
            ],
        ),
        (
            HouseSystem::Koch,
            [
                (24, 17, 14.30),
                (58, 59, 59.49),
                (82, 9, 35.99),
                (99, 36, 39.92),
                (123, 32, 13.19),
                (159, 31, 4.39),
            ],
        ),
        (
            HouseSystem::Regiomontanus,
            [
                (24, 17, 14.30),
                (67, 46, 48.53),
                (86, 32, 42.82),
                (99, 36, 39.92),
                (114, 24, 36.94),
                (142, 13, 18.01),
            ],
        ),
        (
            HouseSystem::Campanus,
            [
                (24, 17, 14.30),
                (77, 14, 1.35),
                (91, 11, 59.90),
                (99, 36, 39.92),
                (108, 43, 1.11),
                (127, 18, 22.94),
            ],
        ),
        (
            HouseSystem::Porphyry,
            [
                (24, 17, 14.30),
                (49, 23, 42.84),
                (74, 30, 11.38),
                (99, 36, 39.92),
                (134, 30, 11.38),
                (169, 23, 42.84),
            ],
        ),
        (
            HouseSystem::Alcabitius,
            [
                (24, 17, 14.30),
                (50, 54, 44.61),
                (75, 41, 41.64),
                (99, 36, 39.92),
                (132, 0, 24.39),
                (167, 28, 29.13),
            ],
        ),
        (
            HouseSystem::EqualAsc,
            [
                (24, 17, 14.30),
                (54, 17, 14.30),
                (84, 17, 14.30),
                (114, 17, 14.30),
                (144, 17, 14.30),
                (174, 17, 14.30),
            ],
        ),
        (
            HouseSystem::EqualMc,
            [
                (9, 36, 39.92),
                (39, 36, 39.92),
                (69, 36, 39.92),
                (99, 36, 39.92),
                (129, 36, 39.92),
                (159, 36, 39.92),
            ],
        ),
        (
            HouseSystem::WholeSign,
            [
                (0, 0, 0.00),
                (30, 0, 0.00),
                (60, 0, 0.00),
                (90, 0, 0.00),
                (120, 0, 0.00),
                (150, 0, 0.00),
            ],
        ),
        (
            HouseSystem::Sripati,
            [
                (6, 50, 28.57),
                (36, 50, 28.57),
                (61, 56, 57.11),
                (87, 3, 25.65),
                (117, 3, 25.65),
                (151, 56, 57.11),
            ],
        ),
    ];

    for (system, expected_cusps) in expected {
        let result = houses(
            &moment,
            &observer,
            Zodiac::Tropical,
            &HouseOptions::new(system),
        )
        .unwrap_or_else(|error| panic!("{system}: {error}"));
        assert_eq!(result.value.system(), system);
        assert!(
            result.warnings.is_empty(),
            "{system}: {:?}",
            result.warnings
        );
        let boundaries = result.value.boundaries();
        let mut max_diff = 0.0_f64;
        for (index, (degrees, minutes, seconds)) in expected_cusps.into_iter().enumerate() {
            let diff = angular_difference_arcsec(
                boundaries[index].degrees(),
                dms(degrees, minutes, seconds),
            );
            max_diff = max_diff.max(diff.abs());
            assert!(
                diff.abs() <= MOMENT_TOLERANCE_ARCSEC,
                "{system} c{} diff {diff:.4}\"",
                index + 1
            );
            assert_within(
                boundaries[index + 6].degrees(),
                boundaries[index].degrees() + 180.0,
                1e-7,
                &format!("{system} opposite c{}", index + 1),
            );
        }
        eprintln!("Greenwich {system}: max cusp diff={max_diff:.4}\"");
        let mut total_span = 0.0;
        for index in 0..12 {
            let boundary = HouseNumber::new((index + 1) as u8).unwrap();
            let next = HouseNumber::new(((index + 1) % 12 + 1) as u8).unwrap();
            let span = result.value.span_degrees(boundary);
            let madhya = result.value.madhya(boundary).degrees();
            let start = result.value.boundary(boundary).degrees();
            let end = result.value.boundary(next).degrees();
            assert!(span > 0.0 && span < 360.0);
            let madhya_offset = (madhya - start).rem_euclid(360.0);
            assert!(madhya_offset > 0.0 && madhya_offset < span);
            assert!((end - start).rem_euclid(360.0) - span < 1e-9);
            total_span += span;
        }
        assert!((total_span - 360.0).abs() < 1e-9);
    }

    // Сидерическая проекция углов: единый сдвиг на −true-айанамшу.
    let sidereal =
        angles(&moment, &observer, Zodiac::Sidereal(Ayanamsha::Lahiri)).expect("sidereal angles");
    let ayanamsha = ayanamsha_value(Ayanamsha::Lahiri, moment.tt()).unwrap();
    assert_within(
        sidereal.ascendant().degrees(),
        tropical_angles.ascendant().degrees() - ayanamsha.degrees(),
        1e-7,
        "sidereal ASC projection",
    );
    assert_within(
        sidereal.midheaven().degrees(),
        tropical_angles.midheaven().degrees() - ayanamsha.degrees(),
        1e-7,
        "sidereal MC projection",
    );
    assert_within(
        sidereal.vertex().degrees(),
        tropical_angles.vertex().degrees() - ayanamsha.degrees(),
        1e-7,
        "sidereal Vertex projection",
    );
}

#[test]
fn sydney_south_hemisphere_example() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let observer = observer(-33.8688, 151.2093);
    let angles = angles(&moment, &observer, Zodiac::Tropical).expect("Sydney angles");
    let asc_diff = angular_difference_arcsec(angles.ascendant().degrees(), dms(152, 29, 20.0729));
    let mc_diff = angular_difference_arcsec(angles.midheaven().degrees(), dms(73, 5, 21.0726));
    eprintln!("Sydney ASC diff={asc_diff:.3}\" MC diff={mc_diff:.3}\"");
    assert!(asc_diff.abs() <= MOMENT_TOLERANCE_ARCSEC);
    assert!(mc_diff.abs() <= MOMENT_TOLERANCE_ARCSEC);

    let placidus = houses(
        &moment,
        &observer,
        Zodiac::Tropical,
        &HouseOptions::new(HouseSystem::Placidus),
    )
    .expect("Sydney Placidus");
    let placidus_expected = [
        (152, 29, 20.07),
        (195, 40, 39.24),
        (228, 7, 53.58),
        (253, 5, 21.07),
        (275, 33, 48.27),
        (299, 58, 45.98),
    ];
    for (index, (d, m, s)) in placidus_expected.into_iter().enumerate() {
        assert_within(
            placidus.value.boundaries()[index].degrees(),
            dms(d, m, s),
            MOMENT_TOLERANCE_ARCSEC,
            &format!("Sydney Placidus c{}", index + 1),
        );
    }

    let porphyry = houses(
        &moment,
        &observer,
        Zodiac::Tropical,
        &HouseOptions::new(HouseSystem::Porphyry),
    )
    .expect("Sydney Porphyry");
    let porphyry_expected = [
        (0usize, (152, 29, 20.07)),
        (1, (186, 1, 20.41)),
        (2, (219, 33, 20.74)),
        (3, (253, 5, 21.07)),
        (4, (279, 33, 20.74)),
        (5, (306, 1, 20.41)),
        (10, (99, 33, 20.74)),
        (11, (126, 1, 20.41)),
    ];
    for (index, (d, m, s)) in porphyry_expected {
        assert_within(
            porphyry.value.boundaries()[index].degrees(),
            dms(d, m, s),
            MOMENT_TOLERANCE_ARCSEC,
            &format!("Sydney Porphyry c{}", index + 1),
        );
    }
    // Южное полушарие: ASC — начало 1-го дома, MC — начало 10-го, номера не зеркалятся.
    assert_within(
        placidus.value.boundaries()[0].degrees(),
        angles.ascendant().degrees(),
        1e-7,
        "Sydney Placidus c1 = ASC",
    );
    assert_within(
        placidus.value.boundaries()[9].degrees(),
        angles.midheaven().degrees(),
        1e-7,
        "Sydney Placidus c10 = MC",
    );
    assert_eq!(
        placidus
            .value
            .house_of(EclipticLongitude::from_degrees(152.5).unwrap())
            .get(),
        1
    );
}

#[test]
fn tromso_polar_errors_and_fallbacks() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let observer = observer(69.6492, 18.9553);

    // Углы в полярной области остаются определёнными (с полярной
    // ориентацией ASC по правилу Swiss).
    let polar_angles =
        angles(&moment, &observer, Zodiac::Tropical).expect("polar angles remain finite");
    assert!(polar_angles.ascendant().degrees().is_finite());
    assert!(polar_angles.midheaven().degrees().is_finite());

    for system in [HouseSystem::Placidus, HouseSystem::Koch] {
        let error = houses(
            &moment,
            &observer,
            Zodiac::Tropical,
            &HouseOptions::new(system),
        )
        .expect_err("polar Placidus/Koch must error with HouseFallback::Error");
        match error {
            Error::House(HouseError::UndefinedAtLatitude {
                system: error_system,
                latitude_deg,
                reason,
            }) => {
                assert_eq!(error_system, system);
                assert!((latitude_deg - 69.6492).abs() < 1e-9);
                assert_eq!(reason, HouseUndefinedReason::Circumpolar);
            }
            other => panic!("unexpected error for {system}: {other:?}"),
        }

        for (fallback, used) in [
            (HouseFallback::Porphyry, HouseSystem::Porphyry),
            (HouseFallback::WholeSign, HouseSystem::WholeSign),
        ] {
            let options = HouseOptions { system, fallback };
            let result = houses(&moment, &observer, Zodiac::Tropical, &options)
                .unwrap_or_else(|error| panic!("{system} -> {used}: {error}"));
            assert_eq!(result.value.system(), used);
            assert_eq!(
                result.warnings,
                vec![Warning::HouseFallback {
                    requested: system,
                    used,
                    reason: HouseUndefinedReason::Circumpolar,
                }]
            );
        }
    }

    // Regiomontanus/Campanus в полярной области дают неупорядоченные
    // границы: при Error — DegenerateGeometry, при fallback — Porphyry с
    // предупреждением и причиной нарушения инвариантов.
    for system in [HouseSystem::Regiomontanus, HouseSystem::Campanus] {
        let error = houses(
            &moment,
            &observer,
            Zodiac::Tropical,
            &HouseOptions::new(system),
        )
        .expect_err("polar Regiomontanus/Campanus must fail invariants");
        let reason = match error {
            Error::House(HouseError::DegenerateGeometry {
                system: error_system,
                reason,
            }) => {
                assert_eq!(error_system, system);
                reason
            }
            other => panic!("unexpected error for {system}: {other:?}"),
        };
        assert_eq!(reason, HouseUndefinedReason::NonMonotonicBoundaries);
        let result = houses(
            &moment,
            &observer,
            Zodiac::Tropical,
            &HouseOptions {
                system,
                fallback: HouseFallback::Porphyry,
            },
        )
        .expect("explicit Porphyry fallback");
        assert_eq!(result.value.system(), HouseSystem::Porphyry);
        assert_eq!(
            result.warnings,
            vec![Warning::HouseFallback {
                requested: system,
                used: HouseSystem::Porphyry,
                reason,
            }]
        );
    }

    // Явно разрешённый fallback не срабатывает, если система определена.
    let porphyry = houses(
        &moment,
        &observer,
        Zodiac::Tropical,
        &HouseOptions {
            system: HouseSystem::Porphyry,
            fallback: HouseFallback::Porphyry,
        },
    )
    .expect("Porphyry is defined at Tromso");
    assert_eq!(porphyry.value.system(), HouseSystem::Porphyry);
    assert!(porphyry.warnings.is_empty());

    // Whole Sign в полярной области использует скорректированный ASC
    // (Swiss: c1 = 270° для этого примера).
    let whole_sign = houses(
        &moment,
        &observer,
        Zodiac::Tropical,
        &HouseOptions::new(HouseSystem::WholeSign),
    )
    .expect("polar WholeSign");
    assert_within(
        whole_sign.value.boundaries()[0].degrees(),
        270.0,
        MOMENT_TOLERANCE_ARCSEC,
        "Tromso WholeSign c1",
    );
}

#[test]
fn house_of_uses_half_open_boundaries() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let observer = observer(51.5, 0.0);
    let placidus = houses(
        &moment,
        &observer,
        Zodiac::Tropical,
        &HouseOptions::new(HouseSystem::Placidus),
    )
    .expect("Placidus")
    .value;
    for index in 0..12 {
        let boundary_deg = placidus.boundaries()[index].degrees();
        let boundary = EclipticLongitude::from_degrees(boundary_deg).unwrap();
        let house = HouseNumber::new((index + 1) as u8).unwrap();
        assert_eq!(placidus.house_of(boundary), house, "boundary {index}");

        let next_index = (index + 1) % 12;
        let next_deg = placidus.boundaries()[next_index].degrees();
        let span = (next_deg - boundary_deg).rem_euclid(360.0);
        let inside = EclipticLongitude::from_degrees(boundary_deg + span * 0.25).unwrap();
        assert_eq!(placidus.house_of(inside), house, "inside {index}");

        let before = EclipticLongitude::from_degrees(boundary_deg - 1e-6).unwrap();
        let previous = HouseNumber::new((((index + 11) % 12) + 1) as u8).unwrap();
        assert_eq!(placidus.house_of(before), previous, "before {index}");
    }

    let whole_sign = houses(
        &moment,
        &observer,
        Zodiac::Tropical,
        &HouseOptions::new(HouseSystem::WholeSign),
    )
    .expect("WholeSign")
    .value;
    let cases = [
        (0.0, 1),
        (29.999_999, 1),
        (30.0, 2),
        (59.999_999, 2),
        (90.0, 4),
        (180.0, 7),
        (270.0, 10),
        (330.0, 12),
        (359.999_999, 12),
        (-1.0, 12),
    ];
    for (degrees, expected) in cases {
        let longitude = EclipticLongitude::from_degrees(degrees).unwrap();
        assert_eq!(
            whole_sign.house_of(longitude).get(),
            expected,
            "WholeSign longitude {degrees}"
        );
    }
}

#[test]
fn sidereal_projection_and_swiss_sidereal_reference() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let observer = observer(51.5, 0.0);
    let ayanamsha = ayanamsha_value(Ayanamsha::Lahiri, moment.tt()).unwrap();
    let zodiac = Zodiac::Sidereal(Ayanamsha::Lahiri);

    // 9 систем, задающих границы формулами, проецируются единым сдвигом.
    // Whole Sign строится от начал знаков выбранного зодиака (D9).
    for system in ALL_SYSTEMS {
        let tropical = houses(
            &moment,
            &observer,
            Zodiac::Tropical,
            &HouseOptions::new(system),
        )
        .expect("tropical houses")
        .value;
        let sidereal = houses(&moment, &observer, zodiac, &HouseOptions::new(system))
            .expect("sidereal houses")
            .value;
        assert_eq!(sidereal.system(), system);
        if system == HouseSystem::WholeSign {
            for index in 0..12 {
                let boundary = sidereal.boundaries()[index].degrees();
                let remainder = boundary.rem_euclid(30.0);
                let distance_to_sign = remainder.min(30.0 - remainder);
                assert!(
                    distance_to_sign < 1e-8,
                    "sidereal WholeSign c{} = {boundary} is not a sign start",
                    index + 1
                );
                assert_within(
                    sidereal.madhyas()[index].degrees(),
                    boundary + 15.0,
                    1e-8,
                    "sidereal WholeSign madhya",
                );
            }
            let sidereal_asc = EclipticLongitude::from_degrees(
                angles(&moment, &observer, zodiac)
                    .unwrap()
                    .ascendant()
                    .degrees(),
            )
            .unwrap();
            assert_eq!(sidereal.house_of(sidereal_asc).get(), 1);
        } else {
            for index in 0..12 {
                assert_within(
                    sidereal.boundaries()[index].degrees(),
                    tropical.boundaries()[index].degrees() - ayanamsha.degrees(),
                    1e-7,
                    &format!("{system} sidereal boundary {index}"),
                );
                assert_within(
                    sidereal.madhyas()[index].degrees(),
                    tropical.madhyas()[index].degrees() - ayanamsha.degrees(),
                    1e-7,
                    &format!("{system} sidereal madhya {index}"),
                );
            }
        }
    }

    // Swiss Ephemeris 2.10.03, SIDM_LAHIRI, FLG_SIDEREAL, 2000-01-01 12:00 UT,
    // Greenwich (51.5, 0). Численные эталоны c1..c6.
    let swiss_sidereal: [(HouseSystem, [f64; 6]); 10] = [
        (
            HouseSystem::Placidus,
            [
                0.434_082_60,
                37.308_576_93,
                58.176_789_64,
                75.757_865_31,
                95.200_149_03,
                123.834_152_72,
            ],
        ),
        (
            HouseSystem::Koch,
            [
                0.434_082_60,
                35.146_636_86,
                58.306_775_00,
                75.757_865_31,
                99.683_775_28,
                135.664_662_88,
            ],
        ),
        (
            HouseSystem::Regiomontanus,
            [
                0.434_082_60,
                43.926_924_13,
                62.692_004_26,
                75.757_865_31,
                90.557_037_41,
                118.368_445_71,
            ],
        ),
        (
            HouseSystem::Campanus,
            [
                0.434_082_60,
                53.380_486_42,
                67.346_748_74,
                75.757_865_31,
                84.863_751_89,
                103.453_149_11,
            ],
        ),
        (
            HouseSystem::Porphyry,
            [
                0.434_082_60,
                25.542_010_17,
                50.649_937_74,
                75.757_865_31,
                110.649_937_74,
                145.542_010_17,
            ],
        ),
        (
            HouseSystem::Alcabitius,
            [
                0.434_082_60,
                27.059_169_61,
                51.841_677_78,
                75.757_865_31,
                108.153_553_22,
                143.621_535_28,
            ],
        ),
        (
            HouseSystem::EqualAsc,
            [
                0.434_082_60,
                30.434_082_60,
                60.434_082_60,
                90.434_082_60,
                120.434_082_60,
                150.434_082_60,
            ],
        ),
        (
            HouseSystem::EqualMc,
            [
                345.757_865_31,
                15.757_865_31,
                45.757_865_31,
                75.757_865_31,
                105.757_865_31,
                135.757_865_31,
            ],
        ),
        (
            HouseSystem::WholeSign,
            [0.0, 30.0, 60.0, 90.0, 120.0, 150.0],
        ),
        (
            HouseSystem::Sripati,
            [
                342.988_046_39,
                12.988_046_39,
                38.095_973_96,
                63.203_901_53,
                93.203_901_53,
                128.095_973_96,
            ],
        ),
    ];
    for (system, expected) in swiss_sidereal {
        let result = houses(&moment, &observer, zodiac, &HouseOptions::new(system))
            .expect("sidereal houses");
        let mut max_diff = 0.0_f64;
        for (index, expected_deg) in expected.into_iter().enumerate() {
            let diff =
                angular_difference_arcsec(result.value.boundaries()[index].degrees(), expected_deg);
            max_diff = max_diff.max(diff.abs());
            assert!(
                diff.abs() <= MOMENT_TOLERANCE_ARCSEC,
                "Swiss sidereal {system} c{} diff {diff:.4}\"",
                index + 1
            );
        }
        eprintln!("Swiss sidereal {system}: max diff={max_diff:.4}\"");
    }
}

#[test]
fn root_prelude_and_chart_module_exports_are_consistent() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let observer = observer(51.5, 0.0);

    let from_root: Angles =
        genitura::angles(&moment, &observer, Zodiac::Tropical).expect("root angles");
    let from_prelude = angles(&moment, &observer, Zodiac::Tropical).expect("prelude angles");
    let from_chart =
        genitura::chart::angles(&moment, &observer, Zodiac::Tropical).expect("chart angles");
    assert_eq!(from_root, from_prelude);
    assert_eq!(from_root, from_chart);

    let options = HouseOptions::new(HouseSystem::Placidus);
    let root_houses =
        genitura::houses(&moment, &observer, Zodiac::Tropical, &options).expect("root houses");
    let prelude_houses =
        houses(&moment, &observer, Zodiac::Tropical, &options).expect("prelude houses");
    let chart_houses = genitura::chart::houses(&moment, &observer, Zodiac::Tropical, &options)
        .expect("chart houses");
    assert_eq!(root_houses, prelude_houses);
    assert_eq!(root_houses, chart_houses);

    let _: WithWarnings<Houses> = root_houses;
}

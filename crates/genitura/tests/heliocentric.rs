#![cfg(feature = "octant")]

//! Интеграционные тесты гелиоцентрических геометрических положений:
//! реальные данные Octant (`vsop87e.octant` + `elp82b.octant`, остальные
//! планеты на теории VSOP87), фреймы J2000 / истинная эклиптика даты,
//! скорость и `Motion`, батч, границы диапазона и сверка с независимым
//! числовым оракулом Swiss Ephemeris (Moshier). Файлы данных копируются во
//! временный каталог, чтобы тест не зависел от `GENITURA_TEST_DATA_DIR`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::astro::{
    HeliocentricFrame, cartesian_to_spherical_degrees, ecliptic_j2000_to_ecliptic_of_date_matrix,
    heliocentric_position, heliocentric_positions, spherical_degrees_to_cartesian,
};
use genitura::prelude::*;
use genitura::{EphemerisError, Error};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-heliocentric-test-{}-{id}",
            std::process::id()
        ));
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
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn angular_difference_deg(actual_deg: f64, expected_deg: f64) -> f64 {
    ((actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0).abs()
}

fn angular_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    angular_difference_deg(actual_deg, expected_deg) * 3600.0
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn spherical_of(vector: [f64; 3]) -> (f64, f64, f64) {
    let radius = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    let longitude = vector[1].atan2(vector[0]).to_degrees().rem_euclid(360.0);
    let latitude = (vector[2] / radius).clamp(-1.0, 1.0).asin().to_degrees();
    (longitude, latitude, radius)
}

fn speed_of(r: [f64; 3], v: [f64; 3]) -> f64 {
    ((r[0] * v[1] - r[1] * v[0]) / (r[0] * r[0] + r[1] * r[1])).to_degrees()
}

#[test]
fn octant_heliocentric_planets_are_physical_and_frames_are_consistent() {
    let (_directory, ephemeris) = open_vendor();
    let distance_ranges = [
        (Body::Mercury, 0.30, 0.48),
        (Body::Venus, 0.71, 0.74),
        (Body::Mars, 1.37, 1.68),
        (Body::Jupiter, 4.9, 5.5),
        (Body::Saturn, 9.0, 10.1),
        (Body::Uranus, 18.2, 20.2),
        (Body::Neptune, 29.7, 30.4),
    ];
    for (year, month, day, hour) in [(2000, 1, 1, 12), (2026, 12, 19, 12)] {
        let moment = moment_utc(year, month, day, hour, 0, 0);
        let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(moment.tt()).unwrap();
        for (body, min_au, max_au) in distance_ranges {
            let j2000 =
                heliocentric_position(&ephemeris, &moment, body, HeliocentricFrame::EclipticJ2000)
                    .unwrap_or_else(|error| panic!("{year} {body:?} J2000 failed: {error}"));
            let of_date = heliocentric_position(
                &ephemeris,
                &moment,
                body,
                HeliocentricFrame::TrueEclipticOfDate,
            )
            .unwrap_or_else(|error| panic!("{year} {body:?} date failed: {error}"));
            for position in [j2000, of_date] {
                assert!((0.0..360.0).contains(&position.longitude().degrees()));
                assert!(position.longitude().degrees().is_finite());
                assert!((-90.0..=90.0).contains(&position.latitude().degrees()));
                assert!(position.latitude().degrees().is_finite());
                assert!(position.distance_au() >= min_au);
                assert!(position.distance_au() <= max_au);
                assert!(position.longitude_speed_deg_per_day().is_finite());
                assert!(position.longitude_speed_deg_per_day() > 0.0);
                assert!(position.longitude_speed_deg_per_day() < 10.0);
                assert_eq!(position.motion(), Motion::Direct);
            }
            assert_eq!(j2000.frame(), HeliocentricFrame::EclipticJ2000);
            assert_eq!(of_date.frame(), HeliocentricFrame::TrueEclipticOfDate);
            // Вращение матрицы фрейма ортогонально: расстояние и широта
            // (относительно плоскости) меняются лишь в пределах прецессии.
            assert!((j2000.distance_au() - of_date.distance_au()).abs() < 1.0e-12);
            assert!((j2000.latitude().degrees() - of_date.latitude().degrees()).abs() < 0.05);

            // Истинная эклиптика даты = та же матрица конвейера к вектору J2000.
            let cart = spherical_degrees_to_cartesian(
                j2000.distance_au(),
                j2000.longitude().degrees(),
                j2000.latitude().degrees(),
            )
            .unwrap();
            let rotated = matrix.mul_vec(cart).unwrap();
            let expected = cartesian_to_spherical_degrees(rotated).unwrap();
            assert!(
                angular_difference_arcsec(of_date.longitude().degrees(), expected.longitude_deg())
                    < 1.0e-6
            );
            assert!((of_date.latitude().degrees() - expected.latitude_deg()).abs() < 1.0e-7);

            let frame_separation =
                angular_difference_deg(j2000.longitude().degrees(), of_date.longitude().degrees());
            if year == 2000 {
                assert!(
                    frame_separation < 0.01,
                    "2000 separation={frame_separation}°"
                );
            } else {
                // ~26 лет прецессии ≈ 0.36°.
                assert!(
                    (0.25..0.5).contains(&frame_separation),
                    "2026 separation={frame_separation}°"
                );
            }
        }
    }
}

#[test]
fn octant_heliocentric_moon_sun_and_barycentric_relation() {
    let (_directory, ephemeris) = open_vendor();
    let moment = moment_utc(2024, 7, 15, 12, 30, 0);
    for frame in [
        HeliocentricFrame::EclipticJ2000,
        HeliocentricFrame::TrueEclipticOfDate,
    ] {
        let moon = heliocentric_position(&ephemeris, &moment, Body::Moon, frame).unwrap();
        assert!((0.95..1.05).contains(&moon.distance_au()));
        assert!(moon.longitude().degrees().is_finite());
        assert!(moon.latitude().degrees().abs() < 10.0);
        assert!(moon.longitude_speed_deg_per_day().is_finite());
        assert!(moon.longitude_speed_deg_per_day() > 0.0);
        assert_eq!(moon.motion(), Motion::Direct);

        match heliocentric_position(&ephemeris, &moment, Body::Sun, frame) {
            Err(Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine })) => {
                assert_eq!(body, Body::Sun);
                assert_eq!(engine, "octant");
            }
            other => panic!("expected UnsupportedBody for Sun, got {other:?}"),
        }
    }

    // Независимая сверка через публичные состояния движка:
    // helio(Moon) = state(Moon) − state(Sun) = earth_state + moon_geocentric − Sun.
    let j2000 = heliocentric_position(
        &ephemeris,
        &moment,
        Body::Moon,
        HeliocentricFrame::EclipticJ2000,
    )
    .unwrap();
    let tdb = moment.tdb();
    let sun = ephemeris.state(Body::Sun, tdb).unwrap().position_au();
    let earth = ephemeris.earth_state(tdb).unwrap().position_au();
    let moon_geo = ephemeris.moon_geocentric_state(tdb).unwrap().position_au();
    let expected = spherical_of(sub(
        [
            earth[0] + moon_geo[0],
            earth[1] + moon_geo[1],
            earth[2] + moon_geo[2],
        ],
        sun,
    ));
    assert!(angular_difference_arcsec(j2000.longitude().degrees(), expected.0) < 1.0e-6);
    assert!((j2000.latitude().degrees() - expected.1).abs() < 1.0e-8);
    assert!((j2000.distance_au() - expected.2).abs() < 1.0e-9);
}

#[test]
fn octant_matches_swiss_moshier_geometric_heliocentric_j2000_oracle() {
    let (_directory, ephemeris) = open_vendor();
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);

    // Swiss Ephemeris 2.10.03 (Moshier), 2000-01-01 12:00 UT1:
    // геометрические геоцентрические состояния в эклиптике J2000
    // (SEFLG_XYZ|SEFLG_J2000|SEFLG_TRUEPOS|SEFLG_NOABERR|SEFLG_NONUT|SEFLG_SPEED;
    // компактные числовые ожидания из `genitura-astro/src/tests.rs`).
    let sun_pos = [
        0.177_147_857_340_730_13,
        -0.967_239_315_625_321_8,
        3.986_633_383_254_979_5e-6,
    ];
    let sun_vel = [
        0.017_207_553_486_981_837,
        0.003_158_988_912_544_553_5,
        -1.116_996_542_165_290_1e-7,
    ];
    let oracle: [(Body, [f64; 3], [f64; 3]); 4] = [
        (
            Body::Moon,
            [
                -0.001_948_997_315_000_348_8,
                -0.001_838_430_453_035_168,
                0.000_242_455_377_611_746_73,
            ],
            [
                0.000_371_732_818_634_185_45,
                -0.000_422_109_631_914_693_25,
                -6.655_085_127_365_253e-6,
            ],
        ),
        (
            Body::Venus,
            [
                -0.541_153_735_725_091_4,
                -0.999_908_908_663_084_8,
                0.041_017_895_040_399_26,
            ],
            [
                0.018_006_063_650_114_684,
                -0.017_136_179_849_121_32,
                -0.000_323_578_825_710_596_6,
            ],
        ),
        (
            Body::Mars,
            [
                1.567_864_013_049_729_2,
                -0.980_643_842_667_668,
                -0.034_463_594_544_217_26,
            ],
            [
                0.017_878_936_768_974_056,
                0.018_346_226_329_038_97,
                0.000_301_545_449_479_939_2,
            ],
        ),
        (
            Body::Jupiter,
            [
                4.178_329_127_190_281,
                1.971_340_184_957_431_5,
                -0.101_780_148_946_146_83,
            ],
            [
                0.012_639_260_445_385_794,
                0.009_602_206_970_184_103,
                7.546_948_120_123_644e-5,
            ],
        ),
    ];
    for (body, geo_pos, geo_vel) in oracle {
        let helio_r = sub(geo_pos, sun_pos);
        let helio_v = sub(geo_vel, sun_vel);
        let (exp_lon, exp_lat, exp_dist) = spherical_of(helio_r);
        let exp_speed = speed_of(helio_r, helio_v);
        let actual =
            heliocentric_position(&ephemeris, &moment, body, HeliocentricFrame::EclipticJ2000)
                .unwrap();
        let dlon = angular_difference_arcsec(actual.longitude().degrees(), exp_lon);
        let dlat = (actual.latitude().degrees() - exp_lat).abs() * 3600.0;
        let ddist = (actual.distance_au() - exp_dist).abs();
        let dspeed = (actual.longitude_speed_deg_per_day() - exp_speed).abs();
        eprintln!(
            "Octant vs Swiss Moshier {body:?}: lon={:.9} exp_lon={exp_lon:.9} dlon={dlon:.3}\" dlat={dlat:.3}\" ddist={ddist:.3e}AU speed={:.6} exp_speed={exp_speed:.6} dspeed={dspeed:.3e}°/d",
            actual.longitude().degrees(),
            actual.longitude_speed_deg_per_day()
        );
        assert!(dlon < 5.0, "{body:?} dlon={dlon}\"");
        assert!(dlat < 5.0, "{body:?} dlat={dlat}\"");
        assert!(ddist < 2.0e-5, "{body:?} ddist={ddist} AU");
        assert!(dspeed < 1.0e-4, "{body:?} dspeed={dspeed}°/d");
    }
}

#[test]
fn octant_batch_matches_singles_and_boundaries_work() {
    let (_directory, ephemeris) = open_vendor();
    let moments = [
        moment_utc(2000, 1, 1, 12, 0, 0),
        moment_utc(2024, 7, 15, 12, 30, 0),
    ];
    let bodies = [Body::Venus, Body::Moon, Body::Mars];
    for frame in [
        HeliocentricFrame::EclipticJ2000,
        HeliocentricFrame::TrueEclipticOfDate,
    ] {
        let batch = heliocentric_positions(&ephemeris, &moments, &bodies, frame).unwrap();
        assert_eq!(batch.len(), moments.len() * bodies.len());
        let mut index = 0;
        for moment in &moments {
            for body in bodies {
                let single = heliocentric_position(&ephemeris, moment, body, frame).unwrap();
                assert_eq!(batch[index], single);
                index += 1;
            }
        }
        assert!(
            heliocentric_positions(&ephemeris, &[], &bodies, frame)
                .unwrap()
                .is_empty()
        );
        assert!(
            heliocentric_positions(&ephemeris, &moments, &[], frame)
                .unwrap()
                .is_empty()
        );

        match heliocentric_positions(
            &ephemeris,
            &[moments[0].clone()],
            &[Body::Venus, Body::Sun],
            frame,
        ) {
            Err(Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine })) => {
                assert_eq!(body, Body::Sun);
                assert_eq!(engine, "octant");
            }
            other => panic!("expected batch Sun error, got {other:?}"),
        }
    }

    // Границы гарантированного диапазона: скорость вычисляется из скоростей
    // состояний и не требует соседних моментов.
    for moment in [
        moment_utc(1600, 1, 1, 0, 0, 0),
        moment_utc(2400, 12, 31, 23, 58, 0),
    ] {
        for frame in [
            HeliocentricFrame::EclipticJ2000,
            HeliocentricFrame::TrueEclipticOfDate,
        ] {
            let venus = heliocentric_position(&ephemeris, &moment, Body::Venus, frame)
                .expect("heliocentric Venus at range boundary");
            assert!((0.7..0.75).contains(&venus.distance_au()));
            assert!(venus.longitude().degrees().is_finite());
            assert!(venus.longitude_speed_deg_per_day().is_finite());
            assert!(venus.longitude_speed_deg_per_day() > 0.0);
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_round_trip_validates_and_preserves_frame() {
    let (_directory, ephemeris) = open_vendor();
    let moment = moment_utc(2024, 7, 15, 12, 30, 0);
    let original = heliocentric_position(
        &ephemeris,
        &moment,
        Body::Venus,
        HeliocentricFrame::TrueEclipticOfDate,
    )
    .unwrap();
    let json = serde_json::to_string(&original).unwrap();
    let restored: genitura::astro::HeliocentricPosition = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, original);
    assert_eq!(restored.frame(), HeliocentricFrame::TrueEclipticOfDate);

    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let speed = original.longitude_speed_deg_per_day();
    value["longitude_speed_deg_per_day"] = serde_json::json!(-speed);
    value["motion"] = serde_json::json!("Direct");
    if speed != 0.0 {
        assert!(serde_json::from_value::<genitura::astro::HeliocentricPosition>(value).is_err());
    }
}

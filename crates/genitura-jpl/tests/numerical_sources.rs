//! Интеграционные тесты численных источников INPOP21a, EPM2021, EPM2021H и
//! сравнения DE440s/INPOP/EPM на 2024 год.
//!
//! Конвертированные контейнеры не коммитятся; отсутствие файла означает
//! аккуратный пропуск теста. Тяжёлый EPM2021H (11 ГиБ) запускается только при
//! явном `GENITURA_JPL_TEST_EPM2021H=/path/epm2021h.octant`.

mod common;

use genitura_astro::apparent_position;
use genitura_core::{Body, EphemerisError, JulianDate, Tdb};
use genitura_ephemeris::Ephemeris;
use genitura_jpl::{
    EPM2021_FILE_NAME, EPM2021H_FILE_NAME, INPOP21A_FILE_NAME, JplEphemeris, NumericalSource,
};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};

use common::{TempDir, find_de440s, find_epm2021, find_epm2021h, find_inpop21a};

const ALL_BODIES: [Body; 10] = [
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
];

fn jd(value: f64) -> JulianDate<Tdb> {
    JulianDate::<Tdb>::from_jd(value).expect("finite JD")
}

fn j2000() -> JulianDate<Tdb> {
    jd(2_451_545.0)
}

fn moment_utc(year: i32, month: u8, day: u8, hour: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, 0, 0).expect("valid civil time");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default())
        .expect("valid moment")
}

fn angular_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

fn check_body_set_and_geometry(ephemeris: &JplEphemeris, expected_source: &str) {
    for body in ALL_BODIES {
        let info = ephemeris
            .body_info(body)
            .unwrap_or_else(|| panic!("body {body} must be supported"));
        assert_eq!(info.source(), expected_source, "body {body}");
        assert!(ephemeris.supports(body));
        let window = info.validity();
        assert!(window.contains(j2000()));
        assert!(window.contains(jd(2_460_509.0)));
        let state = ephemeris
            .state(body, j2000())
            .unwrap_or_else(|error| panic!("state {body}: {error}"));
        assert!(state.position_au().iter().all(|value| value.is_finite()));
        assert!(
            state
                .velocity_au_per_day()
                .iter()
                .all(|value| value.is_finite())
        );
    }

    let earth = ephemeris.earth_state(j2000()).expect("earth state");
    let moon = ephemeris.state(Body::Moon, j2000()).expect("moon state");
    let moon_geo = ephemeris
        .moon_geocentric_state(j2000())
        .expect("moon geocentric state");
    for index in 0..3 {
        let expected = moon.position_au()[index] - earth.position_au()[index];
        assert!(
            (moon_geo.position_au()[index] - expected).abs() <= 1e-13,
            "moon geo position[{index}]"
        );
        let expected = moon.velocity_au_per_day()[index] - earth.velocity_au_per_day()[index];
        assert!(
            (moon_geo.velocity_au_per_day()[index] - expected).abs() <= 1e-14,
            "moon geo velocity[{index}]"
        );
    }
    let distance: f64 = moon_geo
        .position_au()
        .iter()
        .map(|component| component * component)
        .sum::<f64>()
        .sqrt();
    assert!(
        (0.0023..0.0028).contains(&distance),
        "moon distance {distance}"
    );

    // Граница окна и выход за неё.
    let window = ephemeris.validity(Body::Sun).expect("Sun window");
    let before = jd(window.start_tdb().to_jd() - 1.0);
    let after = jd(window.end_tdb().to_jd() + 1.0);
    for time in [before, after] {
        let error = ephemeris
            .state(Body::Sun, time)
            .expect_err("outside validity");
        assert!(matches!(
            error,
            EphemerisError::OutOfValidity {
                body: Body::Sun,
                ..
            }
        ));
    }
}

#[test]
fn inpop21a_is_a_full_numerical_source() {
    let Some(source) = find_inpop21a() else {
        eprintln!("skipping INPOP21a test: no converted inpop21a container found");
        return;
    };
    let dir = TempDir::new("inpop21a");
    dir.copy_from(&source, INPOP21A_FILE_NAME);

    let ephemeris = JplEphemeris::open_inpop21a(dir.path()).expect("open_inpop21a");
    assert_eq!(ephemeris.info().engine(), "octant-jpl");
    assert_eq!(ephemeris.info().raw_frame(), "BarycentricEclipticJ2000");
    assert_eq!(ephemeris.info().raw_time_scale(), "TDB");
    assert!(
        ephemeris.info().model().contains("INPOP21a"),
        "unexpected model: {}",
        ephemeris.info().model()
    );
    check_body_set_and_geometry(&ephemeris, "INPOP21a");

    let via_named = JplEphemeris::open_named(dir.path(), INPOP21A_FILE_NAME).expect("open_named");
    assert_eq!(via_named.info(), ephemeris.info());
    let via_source = JplEphemeris::open_source(dir.path(), &NumericalSource::Inpop21a)
        .expect("open_source INPOP21a");
    assert_eq!(via_source.info(), ephemeris.info());
    assert_eq!(
        via_named.state(Body::Mars, j2000()).expect("Mars"),
        ephemeris.state(Body::Mars, j2000()).expect("Mars")
    );
}

#[test]
fn epm2021_is_a_full_numerical_source() {
    let Some(source) = find_epm2021() else {
        eprintln!("skipping EPM2021 test: no converted epm2021 container found");
        return;
    };
    let dir = TempDir::new("epm2021");
    dir.copy_from(&source, EPM2021_FILE_NAME);

    let ephemeris = JplEphemeris::open_epm2021(dir.path()).expect("open_epm2021");
    assert!(
        ephemeris.info().model().contains("EPM2021"),
        "unexpected model: {}",
        ephemeris.info().model()
    );
    assert_eq!(
        ephemeris.body_info(Body::Moon).expect("Moon").source(),
        "EPM2021"
    );
    check_body_set_and_geometry(&ephemeris, "EPM2021");

    let via_named = JplEphemeris::open_named(dir.path(), EPM2021_FILE_NAME).expect("open_named");
    assert_eq!(via_named.info(), ephemeris.info());
}

#[test]
fn epm2021h_opens_when_heavy_gate_is_set() {
    let Some(path) = find_epm2021h() else {
        eprintln!(
            "skipping EPM2021H test: set GENITURA_JPL_TEST_EPM2021H to a converted epm2021h.octant"
        );
        return;
    };
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some(EPM2021H_FILE_NAME)
    );
    let dir = path.parent().expect("container parent directory");
    let ephemeris = JplEphemeris::open_epm2021h(dir).expect("open_epm2021h");
    assert!(
        ephemeris.info().model().contains("EPM2021H"),
        "unexpected model: {}",
        ephemeris.info().model()
    );
    for body in ALL_BODIES {
        let info = ephemeris
            .body_info(body)
            .unwrap_or_else(|| panic!("body {body} must be supported"));
        assert_eq!(info.source(), "EPM2021H");
        let window = info.validity();
        assert!(window.start_tdb().to_jd() < -2_000_000.0);
        assert!(window.end_tdb().to_jd() > 7_000_000.0);
        let state = ephemeris.state(body, j2000()).expect("state at J2000");
        assert!(state.position_au().iter().all(|value| value.is_finite()));
    }
    let earth = ephemeris.earth_state(j2000()).expect("earth");
    let moon_geo = ephemeris.moon_geocentric_state(j2000()).expect("moon geo");
    let moon = ephemeris.state(Body::Moon, j2000()).expect("moon");
    for index in 0..3 {
        let expected = moon.position_au()[index] - earth.position_au()[index];
        assert!((moon_geo.position_au()[index] - expected).abs() <= 1e-13);
    }

    // Сравнение геоцентрической Луны EPM2021H с DE440s, если он доступен.
    if let Some(de_source) = find_de440s() {
        let de_dir = TempDir::new("epm2021h-de440s");
        de_dir.copy_from(&de_source, "jpl_de.octant");
        let de = JplEphemeris::open(de_dir.path()).expect("open DE440s");
        let de_moon = de.moon_geocentric_state(j2000()).expect("de moon geo");
        let distance: f64 = moon_geo
            .position_au()
            .iter()
            .zip(de_moon.position_au())
            .map(|(a, b)| (a - b) * (a - b))
            .sum::<f64>()
            .sqrt();
        eprintln!("EPM2021H vs DE440s Moon J2000: {distance:.3e} AU");
        assert!(distance < 1.0e-7, "Moon distance diff {distance} AU");
    }
}

#[test]
fn de440s_agrees_with_inpop_and_epm_on_apparent_positions_2024() {
    let Some(de_source) = find_de440s() else {
        eprintln!("skipping 2024 cross-source test: no DE440s container found");
        return;
    };
    let sources: Vec<(&str, std::path::PathBuf)> =
        [("INPOP21a", find_inpop21a()), ("EPM2021", find_epm2021())]
            .into_iter()
            .filter_map(|(label, path)| path.map(|path| (label, path)))
            .collect();
    if sources.is_empty() {
        eprintln!("skipping 2024 cross-source test: neither INPOP21a nor EPM2021 available");
        return;
    }

    let de_dir = TempDir::new("compare-de440s");
    de_dir.copy_from(&de_source, "jpl_de.octant");
    let de = JplEphemeris::open(de_dir.path()).expect("open DE440s");
    let moment = moment_utc(2024, 7, 15, 12);
    let bodies = [Body::Sun, Body::Moon, Body::Mars, Body::Jupiter];

    for (label, source) in sources {
        let dir = TempDir::new(&format!("compare-{}", label.to_ascii_lowercase()));
        let name = if label == "INPOP21a" {
            INPOP21A_FILE_NAME
        } else {
            EPM2021_FILE_NAME
        };
        dir.copy_from(&source, name);
        let other = JplEphemeris::open_named(dir.path(), name).expect("open comparison source");
        for body in bodies {
            let reference = apparent_position(&de, &moment, None, body).expect("DE440s apparent");
            let actual = apparent_position(&other, &moment, None, body).expect("source apparent");
            let lon_diff = angular_difference_arcsec(
                actual.longitude().degrees(),
                reference.longitude().degrees(),
            );
            let lat_diff =
                (actual.latitude().degrees() - reference.latitude().degrees()).abs() * 3600.0;
            let dist_rel =
                (actual.distance_au() - reference.distance_au()).abs() / reference.distance_au();
            eprintln!(
                "{label} vs DE440s {body:?} 2024-07-15: dlon={lon_diff:.4}\" dlat={lat_diff:.4}\" ddist_rel={dist_rel:.3e}"
            );
            assert!(lon_diff < 0.5, "{label} {body:?} dlon={lon_diff}\"");
            assert!(lat_diff < 0.5, "{label} {body:?} dlat={lat_diff}\"");
            let dist_tolerance = if body == Body::Moon { 1.0e-4 } else { 1.0e-5 };
            assert!(
                dist_rel < dist_tolerance,
                "{label} {body:?} ddist_rel={dist_rel}"
            );
        }
    }
}

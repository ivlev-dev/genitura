//! Интеграционные тесты JPL DE440s/DE440 backend `JplEphemeris`.
//!
//! Данные ищутся локально (`local-data/octant`, кэши конвертации, env
//! `GENITURA_JPL_TEST_DE440S`/`GENITURA_JPL_TEST_DATA_DIR`); если файла нет,
//! тест аккуратно пропускается.

mod common;

use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};

use genitura_astro::apparent_position;
use genitura_core::{
    Body, DataError, EphemerisError, Error, GeographicLatitude, GeographicLongitude, Observer, Tdb,
};
use genitura_ephemeris::Ephemeris;
use genitura_jpl::{
    DE440S_FILE_NAME, DEFAULT_FILE_NAME, JplEphemeris, NumericalEphemeris, NumericalSource,
};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};

use common::{TempDir, find_de440s};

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

fn jd(value: f64) -> genitura_core::JulianDate<Tdb> {
    genitura_core::JulianDate::<Tdb>::from_jd(value).expect("finite JD")
}

fn j2000() -> genitura_core::JulianDate<Tdb> {
    jd(2_451_545.0)
}

fn sentinel_state() -> genitura_ephemeris::BarycentricState {
    genitura_ephemeris::BarycentricState::new([123.0, -456.0, 789.0], [0.5, 0.25, -0.125])
        .expect("valid sentinel state")
}

fn angular_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

fn moment_utc(year: i32, month: u8, day: u8, hour: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, 0, 0).expect("valid civil time");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default())
        .expect("valid moment")
}

fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("valid latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("valid longitude"),
        0.0,
    )
    .expect("valid observer")
}

fn open_error<T>(result: Result<T, Error>, message: &str) -> Error {
    match result {
        Ok(_) => panic!("{message}"),
        Err(error) => error,
    }
}

#[test]
fn open_de440s_supports_bodies_and_windows() {
    let Some(source) = find_de440s() else {
        eprintln!("skipping DE440s open test: no converted DE440s/DE440 container found");
        return;
    };
    let dir = TempDir::new("de440s-open");
    dir.copy_from(&source, DEFAULT_FILE_NAME);
    let ephemeris = JplEphemeris::open(dir.path()).expect("open canonical jpl_de.octant");
    let _alias_check: &NumericalEphemeris = &ephemeris;

    let info = ephemeris.info();
    assert_eq!(info.engine(), "octant-jpl");
    assert_eq!(info.raw_frame(), "BarycentricEclipticJ2000");
    assert_eq!(info.raw_time_scale(), "TDB");
    assert_eq!(info.revision(), None);
    assert!(
        info.model().contains("JPL DE440"),
        "unexpected model: {}",
        info.model()
    );

    for body in ALL_BODIES {
        let body_info = ephemeris
            .body_info(body)
            .unwrap_or_else(|| panic!("body {body} must be supported in DE440s"));
        assert_eq!(body_info.body(), body);
        assert!(
            body_info.source().starts_with("JPL-DE"),
            "unexpected source {} for {body}",
            body_info.source()
        );
        assert_eq!(ephemeris.validity(body), Some(body_info.validity()));
        assert!(ephemeris.supports(body));
        let window = body_info.validity();
        assert!(window.start_tdb().to_jd() < 2_451_545.0);
        assert!(window.end_tdb().to_jd() > 2_461_000.0);
        assert!(window.contains(j2000()));
        let state = ephemeris
            .state(body, j2000())
            .unwrap_or_else(|error| panic!("state {body} at J2000 failed: {error}"));
        assert!(state.position_au().iter().all(|value| value.is_finite()));
        assert!(
            state
                .velocity_au_per_day()
                .iter()
                .all(|value| value.is_finite())
        );
    }

    // Плутон в DE440s/DE440 представлен барицентром 9 — должен работать.
    let pluto = ephemeris.state(Body::Pluto, j2000()).expect("Pluto state");
    let radius: f64 = pluto
        .position_au()
        .iter()
        .map(|component| component * component)
        .sum::<f64>()
        .sqrt();
    assert!((25.0..55.0).contains(&radius), "Pluto radius {radius} AU");

    // Земля и геоцентрическая Луна.
    let earth = ephemeris.earth_state(j2000()).expect("earth state");
    assert!(earth.position_au().iter().all(|value| value.is_finite()));
    let moon = ephemeris.state(Body::Moon, j2000()).expect("moon state");
    let moon_geo = ephemeris
        .moon_geocentric_state(j2000())
        .expect("moon geocentric state");
    for index in 0..3 {
        let expected = moon.position_au()[index] - earth.position_au()[index];
        assert!(
            (moon_geo.position_au()[index] - expected).abs() <= 1e-13,
            "moon geo position[{index}]: {} vs {expected}",
            moon_geo.position_au()[index]
        );
        let expected = moon.velocity_au_per_day()[index] - earth.velocity_au_per_day()[index];
        assert!(
            (moon_geo.velocity_au_per_day()[index] - expected).abs() <= 1e-14,
            "moon geo velocity[{index}]: {} vs {expected}",
            moon_geo.velocity_au_per_day()[index]
        );
    }
    let moon_geo_distance: f64 = moon_geo
        .position_au()
        .iter()
        .map(|component| component * component)
        .sum::<f64>()
        .sqrt();
    assert!(
        (0.0023..0.0028).contains(&moon_geo_distance),
        "moon distance {moon_geo_distance} AU"
    );

    // send + sync
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<JplEphemeris>();

    // Включительные границы окна и выход за них.
    let window = ephemeris.validity(Body::Sun).expect("Sun window");
    let start = ephemeris
        .state(Body::Sun, window.start_tdb())
        .expect("Sun at start boundary");
    assert!(start.position_au()[0].is_finite());
    let end = ephemeris
        .state(Body::Sun, window.end_tdb())
        .expect("Sun at end boundary");
    assert!(end.position_au()[0].is_finite());
    let before = jd(window.start_tdb().to_jd() - 1.0);
    let after = jd(window.end_tdb().to_jd() + 1.0);
    for time in [before, after] {
        let error = ephemeris.state(Body::Sun, time).expect_err("out of window");
        assert!(matches!(
            error,
            EphemerisError::OutOfValidity {
                body: Body::Sun,
                valid_start_tdb,
                valid_end_tdb,
                ..
            } if valid_start_tdb == window.start_tdb() && valid_end_tdb == window.end_tdb()
        ));
    }
    let earth_error = ephemeris
        .earth_state(before)
        .expect_err("earth out of window");
    assert!(matches!(
        earth_error,
        EphemerisError::OutOfValidity {
            body: Body::Moon,
            ..
        }
    ));
    let moon_error = ephemeris
        .moon_geocentric_state(after)
        .expect_err("moon geo out of window");
    assert!(matches!(
        moon_error,
        EphemerisError::OutOfValidity {
            body: Body::Moon,
            ..
        }
    ));
}

#[test]
fn open_named_and_sources_work_for_de440s() {
    let Some(source) = find_de440s() else {
        eprintln!("skipping DE440s named test: no converted container found");
        return;
    };
    let dir = TempDir::new("de440s-named");
    dir.copy_from(&source, DE440S_FILE_NAME);

    let named = JplEphemeris::open_named(dir.path(), DE440S_FILE_NAME).expect("open_named");
    assert!(named.info().model().contains("DE440"));
    assert!(
        named
            .body_info(Body::Sun)
            .expect("Sun")
            .source()
            .starts_with("JPL-DE440")
    );

    let via_source = JplEphemeris::open_source(dir.path(), &NumericalSource::De440s)
        .expect("open_source De440s");
    assert_eq!(via_source.info(), named.info());
    let via_typed = JplEphemeris::open_de440s(dir.path()).expect("open_de440s");
    assert_eq!(via_typed.info(), named.info());

    let via_named_source = JplEphemeris::open_source(
        dir.path(),
        &NumericalSource::Named(DE440S_FILE_NAME.to_owned()),
    )
    .expect("open_source Named");
    assert_eq!(via_named_source.info(), named.info());

    let state_named = named.state(Body::Mars, j2000()).expect("Mars state");
    let state_typed = via_typed.state(Body::Mars, j2000()).expect("Mars state");
    assert_eq!(state_named, state_typed);

    // Отсутствие канонического файла jpl_de.octant в этом каталоге.
    let missing = open_error(JplEphemeris::open(dir.path()), "jpl_de.octant is absent");
    assert!(matches!(
        missing,
        Error::Data(DataError::NotFound { ref file }) if file == DEFAULT_FILE_NAME
    ));
    let display = format!("{missing}");
    assert!(!display.contains(&dir.path().display().to_string()));

    // Отсутствие произвольного известного имени.
    let missing_named = open_error(
        JplEphemeris::open_named(dir.path(), "de441.octant"),
        "de441 absent",
    );
    assert!(matches!(
        missing_named,
        Error::Data(DataError::NotFound { ref file }) if file == "de441.octant"
    ));

    // Недопустимые имена и traversal отклоняются до обращения к ФС.
    for invalid in [
        "",
        ".",
        "..",
        "../de440s.octant",
        "sub/de440s.octant",
        "sub\\de440s.octant",
        "/etc/passwd",
        "de440s.bsp",
        "de440s.octant.bak",
    ] {
        let error = open_error(
            JplEphemeris::open_named(dir.path(), invalid),
            "invalid name must be rejected",
        );
        assert!(
            matches!(
                error,
                Error::Input(genitura_core::InputError::InvalidValue {
                    field: "jpl.file_name",
                    ..
                })
            ),
            "unexpected error for {invalid:?}: {error:?}"
        );
        let rendered = format!("{error}");
        assert_eq!(
            rendered,
            "invalid jpl.file_name: must be a single .octant file name"
        );
    }
}

#[test]
fn open_errors_map_without_paths_or_octant_types() {
    let dir = TempDir::new("de440s-errors");
    let missing_dir = dir.path().join("does-not-exist");
    let error = open_error(JplEphemeris::open(&missing_dir), "missing data dir");
    assert!(matches!(
        error,
        Error::Data(DataError::NotFound { ref file }) if file == DEFAULT_FILE_NAME
    ));
    let rendered = format!("{error}");
    let debug = format!("{error:?}");
    assert!(!rendered.contains(&missing_dir.display().to_string()));
    assert!(!debug.contains(&missing_dir.display().to_string()));

    // Некорректный контейнер: invalid magic.
    std::fs::write(
        dir.path().join(DEFAULT_FILE_NAME),
        b"not an octant container",
    )
    .expect("write invalid container");
    let error = open_error(JplEphemeris::open(dir.path()), "invalid container");
    assert!(matches!(
        error,
        Error::Data(DataError::InvalidData { ref file, .. }) if file == DEFAULT_FILE_NAME
    ));
    let rendered = format!("{error}");
    assert!(!rendered.contains(&dir.path().display().to_string()));

    // Символическая ссылка отклоняется (если есть настоящий контейнер).
    let Some(source) = find_de440s() else {
        eprintln!("skipping symlink/checksum checks: no converted DE440s/DE440 container found");
        return;
    };
    let link_dir = TempDir::new("de440s-symlink");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&source, link_dir.path().join("de440s.octant"))
            .expect("create symlink");
        let error = open_error(
            JplEphemeris::open_named(link_dir.path(), "de440s.octant"),
            "symlink must be rejected",
        );
        assert!(matches!(error, Error::Data(DataError::Io { .. })));
        let rendered = format!("{error}");
        assert!(!rendered.contains(&link_dir.path().display().to_string()));
    }

    // Испорченный payload даёт Checksum без путей и типов Octant.
    let corrupt_dir = TempDir::new("de440s-corrupt");
    let target = corrupt_dir.copy_from(&source, "de440s.octant");
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&target)
        .expect("open copied container");
    let len = file.metadata().expect("metadata").len();
    file.seek(SeekFrom::Start(len / 2)).expect("seek");
    let mut byte = [0_u8; 1];
    file.read_exact(&mut byte).expect("read byte");
    byte[0] ^= 0x01;
    file.seek(SeekFrom::Start(len / 2)).expect("seek back");
    file.write_all(&byte).expect("write flipped byte");
    drop(file);
    let error = open_error(
        JplEphemeris::open_named(corrupt_dir.path(), "de440s.octant"),
        "corrupted payload must fail checksum",
    );
    assert!(matches!(
        error,
        Error::Data(DataError::Checksum { ref file }) if file == "de440s.octant"
    ));
    let rendered = format!("{error}");
    assert!(!rendered.contains(&corrupt_dir.path().display().to_string()));
    assert!(!rendered.contains("octant-data"));
}

#[test]
fn batches_match_single_and_are_atomic() {
    let Some(source) = find_de440s() else {
        eprintln!("skipping DE440s batch test: no converted container found");
        return;
    };
    let dir = TempDir::new("de440s-batch");
    dir.copy_from(&source, DEFAULT_FILE_NAME);
    let ephemeris = JplEphemeris::open(dir.path()).expect("open");
    let times = [
        jd(2_451_545.0),
        jd(2_451_600.25),
        jd(2_451_700.5),
        jd(2_460_000.0),
    ];
    let bodies = [Body::Sun, Body::Moon, Body::Mars, Body::Pluto, Body::Mars];

    for body in ALL_BODIES {
        let mut out = vec![sentinel_state(); times.len()];
        ephemeris
            .states_into(body, &times, &mut out)
            .expect("states_into");
        for (&time, state) in times.iter().zip(out.iter()) {
            assert_eq!(*state, ephemeris.state(body, time).expect("single state"));
        }
    }

    // Пустые батчи.
    ephemeris
        .states_into(Body::Sun, &[], &mut [])
        .expect("empty batch");
    ephemeris
        .states_for_bodies_into(&[], &times, &mut [])
        .expect("empty bodies");
    ephemeris
        .states_for_bodies_into(&bodies, &[], &mut [])
        .expect("empty times");

    // Ошибка длины не изменяет out.
    let mut short = vec![sentinel_state(); times.len() - 1];
    let error = ephemeris
        .states_into(Body::Sun, &times, &mut short)
        .expect_err("length mismatch");
    assert!(matches!(
        error,
        EphemerisError::LengthMismatch {
            expected: 4,
            found: 3
        }
    ));
    assert!(short.iter().all(|state| *state == sentinel_state()));

    // Ошибка диапазона в середине батча не изменяет out (атомарность).
    let window = ephemeris.validity(Body::Sun).expect("Sun window");
    let bad_times = [times[0], jd(window.end_tdb().to_jd() + 10.0), times[2]];
    let mut sentinel = vec![sentinel_state(); bad_times.len()];
    let error = ephemeris
        .states_into(Body::Sun, &bad_times, &mut sentinel)
        .expect_err("out of validity batch");
    assert!(matches!(
        error,
        EphemerisError::OutOfValidity {
            body: Body::Sun,
            ..
        }
    ));
    assert!(sentinel.iter().all(|state| *state == sentinel_state()));

    let expected = times.len() * bodies.len();
    let mut matrix = vec![sentinel_state(); expected];
    ephemeris
        .states_for_bodies_into(&bodies, &times, &mut matrix)
        .expect("states_for_bodies_into");
    for (time_index, &time) in times.iter().enumerate() {
        for (body_index, &body) in bodies.iter().enumerate() {
            assert_eq!(
                matrix[time_index * bodies.len() + body_index],
                ephemeris.state(body, time).expect("single state"),
                "date-major mismatch at t={time_index} b={body_index}"
            );
        }
    }

    // Неверная длина матрицы и ошибка диапазона не меняют out.
    let mut wrong = vec![sentinel_state(); expected - 1];
    let error = ephemeris
        .states_for_bodies_into(&bodies, &times, &mut wrong)
        .expect_err("matrix length mismatch");
    assert!(matches!(
        error,
        EphemerisError::LengthMismatch {
            expected: 20,
            found: 19
        }
    ));
    assert!(wrong.iter().all(|state| *state == sentinel_state()));

    let mut atomic = vec![sentinel_state(); bad_times.len() * 2];
    let error = ephemeris
        .states_for_bodies_into(&[Body::Mars, Body::Moon], &bad_times, &mut atomic)
        .expect_err("matrix out of validity");
    assert!(matches!(
        error,
        EphemerisError::OutOfValidity {
            body: Body::Mars | Body::Moon,
            ..
        }
    ));
    assert!(atomic.iter().all(|state| *state == sentinel_state()));
}

#[test]
fn apparent_positions_match_de440_reference_at_2000() {
    let Some(source) = find_de440s() else {
        eprintln!("skipping DE440s apparent test: no converted container found");
        return;
    };
    let dir = TempDir::new("de440s-apparent");
    dir.copy_from(&source, DEFAULT_FILE_NAME);
    let ephemeris = JplEphemeris::open(dir.path()).expect("open");

    let moment = moment_utc(2000, 1, 1, 12);
    // Эталонные видимые геоцентрические положения из калибровки
    // genitura-astro (Swiss 2.10.03, 2000-01-01 12:00 UT): (lon, lat, dist).
    let reference = [
        (
            Body::Sun,
            280.368_919_675_343_25,
            0.000_232_326_514_350_071_93,
            0.983_327_644_820_202_4,
        ),
        (
            Body::Moon,
            223.323_775_438_409_8,
            5.170_815_468_995_209,
            0.002_689_977_241_670_801,
        ),
        (
            Body::Venus,
            241.565_798_326_168_6,
            2.066_347_990_864_786_6,
            1.137_579_379_341_223_7,
        ),
        (
            Body::Mars,
            327.963_313_318_520_2,
            -1.067_782_948_274_173_4,
            1.849_687_433_307_343_6,
        ),
        (
            Body::Jupiter,
            25.253_030_309_419_174,
            -1.262_172_835_520_594_8,
            4.621_181_337_617_529,
        ),
    ];
    for (body, expected_lon, expected_lat, expected_dist) in reference {
        let actual = apparent_position(&ephemeris, &moment, None, body)
            .unwrap_or_else(|error| panic!("apparent {body}: {error}"));
        let lon_diff = angular_difference_arcsec(actual.longitude().degrees(), expected_lon);
        let lat_diff = (actual.latitude().degrees() - expected_lat).abs() * 3600.0;
        let dist_rel = (actual.distance_au() - expected_dist).abs() / expected_dist;
        eprintln!(
            "DE440s apparent {body:?}: dlon={lon_diff:.4}\" dlat={lat_diff:.4}\" ddist_rel={dist_rel:.3e}"
        );
        assert!(lon_diff < 1.0, "{body:?} dlon={lon_diff}\"");
        assert!(lat_diff < 1.0, "{body:?} dlat={lat_diff}\"");
        assert!(dist_rel < 1.0e-5, "{body:?} ddist_rel={dist_rel}");
    }

    // Топоцентрическая Луна и Солнце (Гринвич/Лондон, 51.5°, 0°).
    let site = observer(51.5, 0.0);
    let moon_geo = apparent_position(&ephemeris, &moment, None, Body::Moon).expect("Moon geo");
    let moon_topo =
        apparent_position(&ephemeris, &moment, Some(&site), Body::Moon).expect("Moon topo");
    let to_vec = |lon_deg: f64, lat_deg: f64| {
        let (sin_lat, cos_lat) = lat_deg.to_radians().sin_cos();
        let (sin_lon, cos_lon) = lon_deg.to_radians().sin_cos();
        [cos_lat * cos_lon, cos_lat * sin_lon, sin_lat]
    };
    let a = to_vec(
        moon_geo.longitude().degrees(),
        moon_geo.latitude().degrees(),
    );
    let b = to_vec(
        moon_topo.longitude().degrees(),
        moon_topo.latitude().degrees(),
    );
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let separation_deg = dot.acos().to_degrees();
    assert!(
        (0.5..1.2).contains(&separation_deg),
        "Moon parallax {separation_deg}°"
    );
    let topo_lon_diff =
        angular_difference_arcsec(moon_topo.longitude().degrees(), 223.084_836_011_722);
    let topo_lat_diff = (moon_topo.latitude().degrees() - 4.308_890_582_044).abs() * 3600.0;
    assert!(topo_lon_diff < 1.0, "Moon topo dlon={topo_lon_diff}\"");
    assert!(topo_lat_diff < 1.0, "Moon topo dlat={topo_lat_diff}\"");

    let sun_geo = apparent_position(&ephemeris, &moment, None, Body::Sun).expect("Sun geo");
    let sun_topo =
        apparent_position(&ephemeris, &moment, Some(&site), Body::Sun).expect("Sun topo");
    let sun_sep = {
        let a = to_vec(sun_geo.longitude().degrees(), sun_geo.latitude().degrees());
        let b = to_vec(
            sun_topo.longitude().degrees(),
            sun_topo.latitude().degrees(),
        );
        let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
        dot.acos().to_degrees() * 3600.0
    };
    assert!(sun_sep > 5.0 && sun_sep < 20.0, "Sun parallax {sun_sep}\"");
}

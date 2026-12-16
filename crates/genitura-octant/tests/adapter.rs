use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use genitura_core::{Body, DataError, EphemerisError, Error, JulianDate, Tdb};
use genitura_ephemeris::{BarycentricState, Ephemeris};
use genitura_octant::{OctantEphemeris, PlutoTheory};
use octant::AU_KM;

struct TestDataDir {
    path: PathBuf,
}

impl TestDataDir {
    fn empty(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-octant-{tag}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp data directory");
        Self { path }
    }

    fn with_standard(tag: &str) -> Self {
        let dir = Self::empty(tag);
        dir.copy_vendor("vsop87/octant/vsop87e.octant", "vsop87e.octant");
        dir.copy_vendor("elp82b/octant/elp82b.octant", "elp82b.octant");
        dir
    }

    fn copy_vendor(&self, relative: &str, target_name: &str) {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let source = manifest_dir.join("../../vendor/octant/data").join(relative);
        fs::copy(&source, self.path.join(target_name)).expect("copy vendored test container");
    }

    fn write(&self, name: &str, bytes: &[u8]) {
        fs::write(self.path.join(name), bytes).expect("write test container");
    }
}

impl Drop for TestDataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn genitura_jd(jd: f64) -> JulianDate<Tdb> {
    JulianDate::<Tdb>::from_jd(jd).expect("finite JD")
}

fn octant_jd(jd: f64) -> octant::JulianDate<octant::Tdb> {
    octant::JulianDate::from_jd(jd).expect("finite JD")
}

fn gregorian_jd(year: i64, month: i64, day: i64) -> f64 {
    let a = (14 - month) / 12;
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;
    let jdn = day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    jdn as f64 - 0.5
}

fn vsop_body(body: Body) -> Option<octant::vsop87::e::Body> {
    match body {
        Body::Sun => Some(octant::vsop87::e::Body::Sun),
        Body::Mercury => Some(octant::vsop87::e::Body::Mercury),
        Body::Venus => Some(octant::vsop87::e::Body::Venus),
        Body::Mars => Some(octant::vsop87::e::Body::Mars),
        Body::Jupiter => Some(octant::vsop87::e::Body::Jupiter),
        Body::Saturn => Some(octant::vsop87::e::Body::Saturn),
        Body::Uranus => Some(octant::vsop87::e::Body::Uranus),
        Body::Neptune => Some(octant::vsop87::e::Body::Neptune),
        _ => None,
    }
}

fn sentinel_state() -> BarycentricState {
    BarycentricState::new([123.0, -456.0, 789.0], [0.5, 0.25, -0.125])
        .expect("valid sentinel state")
}

fn assert_close_state(actual: BarycentricState, expected: BarycentricState) {
    for (a, e) in actual.position_au().into_iter().zip(expected.position_au()) {
        assert!(a.is_finite());
        assert!(
            (a - e).abs() <= 1e-9,
            "position component mismatch: {a} vs {e}"
        );
    }
    for (a, e) in actual
        .velocity_au_per_day()
        .into_iter()
        .zip(expected.velocity_au_per_day())
    {
        assert!(a.is_finite());
        assert!(
            (a - e).abs() <= 1e-9,
            "velocity component mismatch: {a} vs {e}"
        );
    }
}

fn expect_open_err(result: Result<OctantEphemeris, Error>) -> Error {
    match result {
        Ok(_) => panic!("expected open error"),
        Err(error) => error,
    }
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn open_reports_expected_bodies_windows_and_info() {
    let data = TestDataDir::with_standard("open-info");
    let ephemeris = OctantEphemeris::open(&data.path).expect("open adapter");

    let info = ephemeris.info();
    assert_eq!(info.engine(), "octant");
    assert_eq!(info.model(), "VSOP87E+ELP2000-82B");
    assert_eq!(info.revision(), None);
    assert_eq!(info.raw_frame(), "BarycentricEclipticJ2000");
    assert_eq!(info.raw_time_scale(), "TDB");

    let supported = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ];
    for body in supported {
        let body_info = ephemeris.body_info(body).expect("body is supported");
        assert_eq!(body_info.body(), body);
        assert_eq!(
            body_info.accuracy(),
            genitura_ephemeris::Accuracy::unspecified()
        );
        let expected_source = if body == Body::Moon {
            "ELP2000-82B"
        } else {
            "VSOP87E"
        };
        assert_eq!(body_info.source(), expected_source);
        let validity = body_info.validity();
        assert!(validity.start_tdb().to_jd().is_finite());
        assert!(validity.end_tdb().to_jd().is_finite());
        assert!(validity.start_tdb().to_jd() < validity.end_tdb().to_jd());
        assert!(validity.contains(genitura_jd(2_451_545.0)));
        assert!(ephemeris.supports(body));
        assert_eq!(ephemeris.validity(body), Some(validity));
    }

    assert!(!ephemeris.supports(Body::Pluto));
    assert!(ephemeris.body_info(Body::Pluto).is_none());
    assert!(ephemeris.validity(Body::Pluto).is_none());

    let root = octant::DataRoot::new(&data.path).expect("data root");
    let vsop_file = octant::vsop87::e::File::open(&root).expect("open vsop87e");
    let moon_file = octant::elp2000::File::open(&root).expect("open elp82b");
    let vsop_dataset = vsop_file.dataset().expect("vsop87e dataset");
    let moon_dataset = moon_file.dataset().expect("elp82b dataset");

    let sun_container = vsop_dataset
        .container()
        .body_validity(octant::vsop87::e::Body::Sun.body_id())
        .expect("Sun window");
    let sun_window = ephemeris.validity(Body::Sun).expect("Sun validity");
    assert_eq!(sun_window.start_tdb().to_jd(), sun_container.0);
    assert_eq!(sun_window.end_tdb().to_jd(), sun_container.1);

    let earth_container = vsop_dataset
        .container()
        .body_validity(octant::vsop87::e::Body::Earth.body_id())
        .expect("Earth window");
    let elp_window = moon_dataset.validity().expect("Moon ELP window");
    let expected_start = earth_container.0.max(elp_window.0);
    let expected_end = earth_container.1.min(elp_window.1);
    let moon_window = ephemeris.validity(Body::Moon).expect("Moon validity");
    assert_eq!(moon_window.start_tdb().to_jd(), expected_start);
    assert_eq!(moon_window.end_tdb().to_jd(), expected_end);
}

#[test]
fn states_match_direct_octant_calls() {
    let data = TestDataDir::with_standard("direct");
    let ephemeris = OctantEphemeris::open(&data.path).expect("open adapter");
    let root = octant::DataRoot::new(&data.path).expect("data root");
    let vsop_file = octant::vsop87::e::File::open(&root).expect("open vsop87e");
    let moon_file = octant::elp2000::File::open(&root).expect("open elp82b");
    let vsop_dataset = vsop_file.dataset().expect("vsop87e dataset");
    let moon_dataset = moon_file.dataset().expect("elp82b dataset");

    assert_eq!(gregorian_jd(2000, 1, 1), 2_451_544.5);
    let dates = [
        2_451_545.0,
        gregorian_jd(1990, 6, 15),
        gregorian_jd(2024, 1, 1),
        gregorian_jd(2400, 1, 1),
        gregorian_jd(1600, 1, 1),
    ];
    let bodies = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ];

    for &jd in &dates {
        let time = genitura_jd(jd);
        let ot = octant_jd(jd);
        for body in bodies {
            let actual = ephemeris.state(body, time).expect("adapter state");
            let (expected_position, expected_velocity) = if body == Body::Moon {
                let moon = moon_dataset
                    .state_cartesian(ot)
                    .expect("direct lunar state");
                let earth = vsop_dataset
                    .state(octant::vsop87::e::Body::Earth, ot)
                    .expect("direct Earth state");
                let moon_position = moon.position();
                let moon_velocity = moon.velocity();
                (
                    [
                        earth.position.x + moon_position[0] / AU_KM,
                        earth.position.y + moon_position[1] / AU_KM,
                        earth.position.z + moon_position[2] / AU_KM,
                    ],
                    [
                        earth.velocity.x + moon_velocity[0] / AU_KM,
                        earth.velocity.y + moon_velocity[1] / AU_KM,
                        earth.velocity.z + moon_velocity[2] / AU_KM,
                    ],
                )
            } else {
                let octant_body = vsop_body(body).expect("VSOP87E body");
                let direct = vsop_dataset
                    .state(octant_body, ot)
                    .expect("direct VSOP87E state");
                (
                    [direct.position.x, direct.position.y, direct.position.z],
                    [direct.velocity.x, direct.velocity.y, direct.velocity.z],
                )
            };
            let expected = BarycentricState::new(expected_position, expected_velocity)
                .expect("finite direct state");
            assert_close_state(actual, expected);
        }
    }
}

#[test]
fn batches_match_single_and_leave_output_untouched_on_errors() {
    let data = TestDataDir::with_standard("batches");
    let ephemeris = OctantEphemeris::open(&data.path).expect("open adapter");
    let sentinel = sentinel_state();
    let times = [
        genitura_jd(2_451_545.0),
        genitura_jd(gregorian_jd(1990, 6, 15)),
        genitura_jd(gregorian_jd(2024, 1, 1)),
    ];

    for body in [Body::Sun, Body::Moon, Body::Mars] {
        let mut out = vec![sentinel; times.len()];
        ephemeris
            .states_into(body, &times, &mut out)
            .expect("states_into");
        for (index, &time) in times.iter().enumerate() {
            let single = ephemeris.state(body, time).expect("single state");
            assert_close_state(out[index], single);
        }

        let mut empty: [BarycentricState; 0] = [];
        ephemeris
            .states_into(body, &[], &mut empty)
            .expect("empty states_into");

        let mut short = [sentinel; 2];
        assert!(matches!(
            ephemeris.states_into(body, &times, &mut short),
            Err(EphemerisError::LengthMismatch {
                expected: 3,
                found: 2
            })
        ));
        assert_eq!(short, [sentinel; 2]);

        let window = ephemeris.validity(body).expect("validity window");
        let outside = genitura_jd(window.end_tdb().to_jd() + 1.0);
        let mut guarded = [sentinel; 1];
        match ephemeris.states_into(body, &[outside], &mut guarded) {
            Err(EphemerisError::OutOfValidity {
                body: got_body,
                requested_tdb,
                valid_start_tdb,
                valid_end_tdb,
            }) => {
                assert_eq!(got_body, body);
                assert_eq!(requested_tdb, outside);
                assert_eq!(valid_start_tdb, window.start_tdb());
                assert_eq!(valid_end_tdb, window.end_tdb());
            }
            other => panic!("expected OutOfValidity, got {other:?}"),
        }
        assert_eq!(guarded, [sentinel]);
    }

    let mut guarded = [sentinel; 2];
    assert!(matches!(
        ephemeris.states_into(Body::Pluto, &times[..2], &mut guarded),
        Err(EphemerisError::UnsupportedBody {
            body: Body::Pluto,
            engine: "octant"
        })
    ));
    assert_eq!(guarded, [sentinel; 2]);

    let bodies = [Body::Moon, Body::Sun, Body::Mars, Body::Moon];
    let width = bodies.len();
    let mut matrix = vec![sentinel; times.len() * width];
    ephemeris
        .states_for_bodies_into(&bodies, &times, &mut matrix)
        .expect("states_for_bodies_into");
    for (time_index, &time) in times.iter().enumerate() {
        for (body_index, &body) in bodies.iter().enumerate() {
            let single = ephemeris.state(body, time).expect("single state");
            assert_close_state(matrix[time_index * width + body_index], single);
        }
        assert_eq!(matrix[time_index * width], matrix[time_index * width + 3]);
    }

    let mut guarded = vec![sentinel; 3];
    assert!(matches!(
        ephemeris.states_for_bodies_into(&bodies, &times, &mut guarded),
        Err(EphemerisError::LengthMismatch {
            expected: 12,
            found: 3
        })
    ));
    assert_eq!(guarded, vec![sentinel; 3]);

    let pluto_only = [Body::Pluto];
    let mut guarded = vec![sentinel; times.len()];
    assert!(matches!(
        ephemeris.states_for_bodies_into(&pluto_only, &times, &mut guarded),
        Err(EphemerisError::UnsupportedBody {
            body: Body::Pluto,
            engine: "octant"
        })
    ));
    assert_eq!(guarded, vec![sentinel; times.len()]);

    let moon_window = ephemeris.validity(Body::Moon).expect("Moon window");
    let outside_moon = genitura_jd(moon_window.end_tdb().to_jd() + 1.0);
    let moon_first = [Body::Moon, Body::Sun];
    let mut guarded = [sentinel; 2];
    match ephemeris.states_for_bodies_into(&moon_first, &[outside_moon], &mut guarded) {
        Err(EphemerisError::OutOfValidity {
            body: Body::Moon, ..
        }) => {}
        other => panic!("expected Moon OutOfValidity, got {other:?}"),
    }
    assert_eq!(guarded, [sentinel; 2]);

    let empty_bodies: [Body; 0] = [];
    let mut empty_out: [BarycentricState; 0] = [];
    ephemeris
        .states_for_bodies_into(&empty_bodies, &times, &mut empty_out)
        .expect("empty bodies");
    ephemeris
        .states_for_bodies_into(&bodies, &[], &mut empty_out)
        .expect("empty times");
    ephemeris
        .states_for_bodies_into(&pluto_only, &[], &mut empty_out)
        .expect("empty times with unsupported body");
}

#[test]
fn open_errors_are_typed_and_sanitized() {
    let missing_vsop_dir = TestDataDir::empty("missing-vsop");
    missing_vsop_dir.copy_vendor("elp82b/octant/elp82b.octant", "elp82b.octant");
    let error = expect_open_err(OctantEphemeris::open(&missing_vsop_dir.path));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop87e.octant"
    ));
    assert!(
        !error
            .to_string()
            .contains(&missing_vsop_dir.path.to_string_lossy().to_string())
    );

    let missing_elp_dir = TestDataDir::empty("missing-elp");
    missing_elp_dir.copy_vendor("vsop87/octant/vsop87e.octant", "vsop87e.octant");
    let error = expect_open_err(OctantEphemeris::open(&missing_elp_dir.path));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "elp82b.octant"
    ));

    let standard = TestDataDir::with_standard("missing-pluto");
    let error = expect_open_err(OctantEphemeris::open_with_pluto(&standard.path));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop2013.octant"
    ));
    assert!(
        !error
            .to_string()
            .contains(&standard.path.to_string_lossy().to_string())
    );

    let error = expect_open_err(OctantEphemeris::open_with_pluto_theory(
        &standard.path,
        PlutoTheory::Vsop2013,
    ));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop2013.octant"
    ));

    let error = expect_open_err(OctantEphemeris::open_with_pluto_theory(
        &standard.path,
        PlutoTheory::Top2013,
    ));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "top2013.octant"
    ));
    assert!(
        !error
            .to_string()
            .contains(&standard.path.to_string_lossy().to_string())
    );

    let corrupt_dir = TestDataDir::empty("corrupt");
    corrupt_dir.write("vsop87e.octant", b"not a container");
    corrupt_dir.copy_vendor("elp82b/octant/elp82b.octant", "elp82b.octant");
    let error = expect_open_err(OctantEphemeris::open(&corrupt_dir.path));
    assert!(matches!(
        &error,
        Error::Data(DataError::InvalidData { file, .. }) if file == "vsop87e.octant"
    ));
    assert!(
        !error
            .to_string()
            .contains(&corrupt_dir.path.to_string_lossy().to_string())
    );

    let checksum_dir = TestDataDir::with_standard("checksum");
    let path = checksum_dir.path.join("vsop87e.octant");
    let mut bytes = fs::read(&path).expect("read vendored container");
    let middle = bytes.len() / 2;
    let byte = bytes.get_mut(middle).expect("non-empty container");
    *byte ^= 0x01;
    fs::write(&path, bytes).expect("write corrupted container");
    let error = expect_open_err(OctantEphemeris::open(&checksum_dir.path));
    assert!(
        matches!(&error, Error::Data(DataError::Checksum { file }) if file == "vsop87e.octant"),
        "unexpected error: {error:?}"
    );
    assert!(
        !error
            .to_string()
            .contains(&checksum_dir.path.to_string_lossy().to_string())
    );

    let missing_dir = TestDataDir::empty("missing-dir");
    let missing_path = missing_dir.path.join("does-not-exist");
    let error = expect_open_err(OctantEphemeris::open(&missing_path));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop87e.octant"
    ));
}

#[test]
fn adapter_is_send_sync_and_object_safe() {
    assert_send_sync::<OctantEphemeris>();
    assert_send_sync::<PlutoTheory>();
    assert_eq!(PlutoTheory::default(), PlutoTheory::Vsop2013);
    assert_eq!(PlutoTheory::Vsop2013, PlutoTheory::Vsop2013.clone());
    assert_ne!(PlutoTheory::Vsop2013, PlutoTheory::Top2013);
    assert!(format!("{:?}", PlutoTheory::Top2013).contains("Top2013"));

    let data = TestDataDir::with_standard("send-sync");
    let ephemeris = OctantEphemeris::open(&data.path).expect("open adapter");
    let dynamic: &dyn Ephemeris = &ephemeris;
    assert_eq!(dynamic.info().engine(), "octant");
    assert!(dynamic.supports(Body::Moon));
}

#[test]
fn adapter_source_avoids_environment_paths_and_panics() {
    let full_source = include_str!("../src/lib.rs");
    let source = full_source
        .split_once("#[cfg(test)]")
        .map_or(full_source, |(production, _)| production);
    for token in [
        "open_from_env",
        "from_env",
        "std::env",
        "HeaderOnly",
        "OCTANT_DATA_DIR",
        "OCTANT_VSOP",
        "OCTANT_ELP",
        ".unwrap(",
        ".expect(",
        "todo!",
        "unimplemented!",
        "panic!",
    ] {
        assert!(
            !source.contains(token),
            "adapter source must not contain forbidden token {token:?}"
        );
    }
    assert!(!source.contains("pub use octant"));
}

#[test]
#[ignore = "manual performance smoke"]
fn timing_smoke() {
    let data = TestDataDir::with_standard("timing");
    let ephemeris = OctantEphemeris::open(&data.path).expect("open adapter");
    let j2000 = genitura_jd(2_451_545.0);

    for body in [Body::Sun, Body::Mars, Body::Moon] {
        let iterations = 10;
        let start = Instant::now();
        for _ in 0..iterations {
            let _ = ephemeris.state(body, j2000).expect("single state");
        }
        let single = start.elapsed() / iterations;
        let times: Vec<_> = (0..128)
            .map(|offset| genitura_jd(2_451_545.0 + f64::from(offset)))
            .collect();
        let mut out = vec![sentinel_state(); times.len()];
        let start = Instant::now();
        ephemeris
            .states_into(body, &times, &mut out)
            .expect("batch states");
        let batch = start.elapsed();
        println!(
            "{body}: single avg {:?}, batch(128) {:?} ({:?}/date)",
            single,
            batch,
            batch / u32::try_from(times.len()).expect("fits")
        );
    }
}

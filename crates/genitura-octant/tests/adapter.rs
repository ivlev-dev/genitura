use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use genitura_core::{Body, DataError, EphemerisError, Error, InputError, JulianDate, Tdb};
use genitura_ephemeris::{Accuracy, BarycentricState, Ephemeris};
use genitura_octant::{MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory};
use octant::AU_KM;

const PLANETARY_ENV: &str = "GENITURA_OCTANT_TEST_PLANETARY_DIR";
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

    fn with_planetary(tag: &str, planetary_dir: &Path, files: &[&str]) -> Self {
        let dir = Self::with_standard(tag);
        for file in files {
            fs::copy(planetary_dir.join(file), dir.path.join(file))
                .expect("copy planetary test container");
        }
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

fn planetary_test_dir() -> Option<PathBuf> {
    let raw = std::env::var_os(PLANETARY_ENV)?;
    let dir = PathBuf::from(raw);
    let files = [
        "vsop2010.octant",
        "vsop2013.octant",
        "top2010.octant",
        "top2013.octant",
        "elpmpp02-llr.octant",
        "elpmpp02-de405.octant",
    ];
    for file in files {
        if !dir.join(file).is_file() {
            eprintln!("skipping planetary test: {PLANETARY_ENV} does not contain {file}");
            return None;
        }
    }
    Some(dir)
}

fn vsop87_config() -> OctantConfig {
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
            .expect("VSOP87 is allowed for this body");
    }
    config
        .with_moon_theory(MoonTheory::Elp2000)
        .without_body(Body::Pluto)
        .expect("Pluto can be excluded")
}

fn all_vsop2010_config() -> OctantConfig {
    let mut config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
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
        config
            .set_theory(body, PlanetTheory::Vsop2010)
            .expect("VSOP2010 is allowed for this body");
    }
    config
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

fn planetary_body(body: Body) -> Option<octant::planetary::Body> {
    match body {
        Body::Mercury => Some(octant::planetary::Body::Mercury),
        Body::Venus => Some(octant::planetary::Body::Venus),
        Body::Mars => Some(octant::planetary::Body::Mars),
        Body::Jupiter => Some(octant::planetary::Body::Jupiter),
        Body::Saturn => Some(octant::planetary::Body::Saturn),
        Body::Uranus => Some(octant::planetary::Body::Uranus),
        Body::Neptune => Some(octant::planetary::Body::Neptune),
        Body::Pluto => Some(octant::planetary::Body::Pluto),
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

fn expected_planetary_state(
    planetary_state: BarycentricState,
    sun_state: BarycentricState,
) -> BarycentricState {
    let p = planetary_state.position_au();
    let v = planetary_state.velocity_au_per_day();
    let sp = sun_state.position_au();
    let sv = sun_state.velocity_au_per_day();
    BarycentricState::new(
        [p[0] + sp[0], p[1] + sp[1], p[2] + sp[2]],
        [v[0] + sv[0], v[1] + sv[1], v[2] + sv[2]],
    )
    .expect("finite summed state")
}

fn octant_state_to_barycentric(state: octant::State<octant::Cartesian>) -> BarycentricState {
    BarycentricState::new(state.position_array(), state.velocity_array())
        .expect("finite octant state")
}

fn expect_open_err(result: Result<OctantEphemeris, Error>) -> Error {
    match result {
        Ok(_) => panic!("expected open error"),
        Err(error) => error,
    }
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn config_defaults_validation_and_accessors() {
    let config = OctantConfig::new();
    assert_eq!(config, OctantConfig::default());
    assert_eq!(config.clone(), config);
    assert!(format!("{config:?}").contains("OctantConfig"));

    for body in [Body::Mercury, Body::Venus, Body::Mars] {
        assert_eq!(config.theory(body), Some(PlanetTheory::Vsop2013));
    }
    for body in [
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        assert_eq!(config.theory(body), Some(PlanetTheory::Top2013));
    }
    assert_eq!(config.theory(Body::Sun), None);
    assert_eq!(config.theory(Body::Moon), None);
    assert_eq!(config.moon_theory(), MoonTheory::ElpMpp02Llr);
    assert_eq!(MoonTheory::default(), MoonTheory::ElpMpp02Llr);

    for theory in [
        MoonTheory::ElpMpp02Llr,
        MoonTheory::ElpMpp02De405,
        MoonTheory::Elp2000,
    ] {
        let updated = config.clone().with_moon_theory(theory);
        assert_eq!(updated.moon_theory(), theory);
        for body in ALL_BODIES {
            assert_eq!(updated.theory(body), config.theory(body));
        }
        let mut mutable = config.clone();
        mutable.set_moon_theory(theory);
        assert_eq!(mutable.moon_theory(), theory);
        assert_eq!(mutable, updated);
    }

    let allowed: &[(Body, &[PlanetTheory])] = &[
        (
            Body::Mercury,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
            ],
        ),
        (
            Body::Venus,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
            ],
        ),
        (
            Body::Mars,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
            ],
        ),
        (
            Body::Jupiter,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
                PlanetTheory::Top2010,
                PlanetTheory::Top2013,
            ],
        ),
        (
            Body::Saturn,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
                PlanetTheory::Top2010,
                PlanetTheory::Top2013,
            ],
        ),
        (
            Body::Uranus,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
                PlanetTheory::Top2010,
                PlanetTheory::Top2013,
            ],
        ),
        (
            Body::Neptune,
            &[
                PlanetTheory::Vsop87,
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
                PlanetTheory::Top2010,
                PlanetTheory::Top2013,
            ],
        ),
        (
            Body::Pluto,
            &[
                PlanetTheory::Vsop2010,
                PlanetTheory::Vsop2013,
                PlanetTheory::Top2010,
                PlanetTheory::Top2013,
            ],
        ),
    ];
    for &(body, theories) in allowed {
        for &theory in theories {
            let updated = config
                .clone()
                .with_theory(body, theory)
                .expect("allowed theory");
            assert_eq!(updated.theory(body), Some(theory));
            for other in ALL_BODIES {
                if other != body {
                    assert_eq!(updated.theory(other), config.theory(other));
                }
            }
            let mut mutable = config.clone();
            mutable
                .set_theory(body, theory)
                .expect("allowed set_theory");
            assert_eq!(mutable, updated);
        }
    }

    let invalid = [
        (Body::Mercury, PlanetTheory::Top2013),
        (Body::Venus, PlanetTheory::Top2013),
        (Body::Mars, PlanetTheory::Top2013),
        (Body::Mercury, PlanetTheory::Top2010),
        (Body::Venus, PlanetTheory::Top2010),
        (Body::Mars, PlanetTheory::Top2010),
        (Body::Pluto, PlanetTheory::Vsop87),
        (Body::Sun, PlanetTheory::Vsop87),
        (Body::Sun, PlanetTheory::Vsop2013),
        (Body::Sun, PlanetTheory::Top2013),
        (Body::Moon, PlanetTheory::Vsop87),
        (Body::Moon, PlanetTheory::Vsop2010),
        (Body::Moon, PlanetTheory::Top2013),
        (Body::Moon, PlanetTheory::Top2010),
    ];
    for (body, theory) in invalid {
        let error = match config.clone().with_theory(body, theory) {
            Ok(_) => panic!("expected invalid theory {theory:?} for {body}"),
            Err(error) => error,
        };
        assert!(matches!(
            error,
            Error::Input(InputError::InvalidValue {
                field: "octant.theory",
                ..
            })
        ));
        let mut mutable = config.clone();
        let error = match mutable.set_theory(body, theory) {
            Ok(()) => panic!("expected invalid set_theory {theory:?} for {body}"),
            Err(error) => error,
        };
        assert!(matches!(
            error,
            Error::Input(InputError::InvalidValue {
                field: "octant.theory",
                ..
            })
        ));
        assert_eq!(mutable, config, "failed set_theory must not mutate config");
    }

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
        let excluded = config
            .clone()
            .without_body(body)
            .expect("planet can be excluded");
        assert_eq!(excluded.theory(body), None);
        for other in ALL_BODIES {
            if other != body {
                assert_eq!(excluded.theory(other), config.theory(other));
            }
        }
        let original_theory = config.theory(body).expect("planet is configured");
        let restored = excluded
            .clone()
            .with_theory(body, original_theory)
            .expect("planet can be re-enabled");
        assert_eq!(restored.theory(body), Some(original_theory));
        assert_eq!(restored, config);

        let mut mutable = config.clone();
        mutable
            .set_without_body(body)
            .expect("set_without_body succeeds");
        assert_eq!(mutable.theory(body), None);
        assert_eq!(mutable, excluded);
    }
    for body in [Body::Sun, Body::Moon] {
        let error = match config.clone().without_body(body) {
            Ok(_) => panic!("expected without_body error for {body}"),
            Err(error) => error,
        };
        assert!(matches!(
            error,
            Error::Input(InputError::InvalidValue {
                field: "octant.theory",
                ..
            })
        ));
        let mut mutable = config.clone();
        let error = match mutable.set_without_body(body) {
            Ok(()) => panic!("expected set_without_body error for {body}"),
            Err(error) => error,
        };
        assert!(matches!(
            error,
            Error::Input(InputError::InvalidValue {
                field: "octant.theory",
                ..
            })
        ));
        assert_eq!(mutable, config);
    }

    assert_send_sync::<OctantConfig>();
    assert_send_sync::<PlanetTheory>();
    assert_send_sync::<MoonTheory>();
    let mut theories = std::collections::HashSet::new();
    for theory in [
        PlanetTheory::Vsop87,
        PlanetTheory::Vsop2010,
        PlanetTheory::Vsop2013,
        PlanetTheory::Top2010,
        PlanetTheory::Top2013,
    ] {
        theories.insert(theory);
    }
    assert_eq!(theories.len(), 5);
    let mut moon_theories = std::collections::HashSet::new();
    for theory in [
        MoonTheory::ElpMpp02Llr,
        MoonTheory::ElpMpp02De405,
        MoonTheory::Elp2000,
    ] {
        moon_theories.insert(theory);
    }
    assert_eq!(moon_theories.len(), 3);
}

#[test]
fn open_reports_configured_vsop87_bodies_windows_and_info() {
    let data = TestDataDir::with_standard("open-info");
    let config = vsop87_config();
    let ephemeris = OctantEphemeris::open_with_config(&data.path, &config).expect("open adapter");

    let info = ephemeris.info();
    assert_eq!(info.engine(), "octant");
    assert_eq!(info.model(), "VSOP87E+configured Moon/planetary theories");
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
        assert_eq!(body_info.accuracy(), Accuracy::unspecified());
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

    // Pluto needs a planetary container; none is present for this config.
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

    let oct_time = octant_jd(2_451_545.0);
    let direct_earth = vsop_dataset
        .state(octant::vsop87::e::Body::Earth, oct_time)
        .expect("direct Earth");
    let adapter_earth = ephemeris
        .earth_state(genitura_jd(2_451_545.0))
        .expect("adapter Earth");
    assert_close_state(adapter_earth, octant_state_to_barycentric(direct_earth));

    let earth_outside = genitura_jd(earth_container.1 + 1.0);
    match ephemeris.earth_state(earth_outside) {
        Err(EphemerisError::OutOfValidity {
            requested_tdb,
            valid_start_tdb,
            valid_end_tdb,
            ..
        }) => {
            assert_eq!(requested_tdb, earth_outside);
            assert_eq!(valid_start_tdb.to_jd(), earth_container.0);
            assert_eq!(valid_end_tdb.to_jd(), earth_container.1);
        }
        other => panic!("expected Earth OutOfValidity, got {other:?}"),
    }
}

#[test]
fn states_match_direct_octant_calls() {
    let data = TestDataDir::with_standard("direct");
    let config = vsop87_config();
    let ephemeris = OctantEphemeris::open_with_config(&data.path, &config).expect("open adapter");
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
        let earth = vsop_dataset
            .state(octant::vsop87::e::Body::Earth, ot)
            .expect("direct Earth state");
        assert_close_state(
            ephemeris.earth_state(time).expect("adapter Earth state"),
            octant_state_to_barycentric(earth),
        );
        for body in bodies {
            let actual = ephemeris.state(body, time).expect("adapter state");
            let expected = if body == Body::Moon {
                let moon = moon_dataset
                    .state_cartesian(ot)
                    .expect("direct lunar state");
                let moon_position = moon.position();
                let moon_velocity = moon.velocity();
                BarycentricState::new(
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
                .expect("finite lunar state")
            } else {
                let octant_body = vsop_body(body).expect("VSOP87E body");
                let direct = vsop_dataset
                    .state(octant_body, ot)
                    .expect("direct VSOP87E state");
                octant_state_to_barycentric(direct)
            };
            assert_close_state(actual, expected);
        }
    }
}

#[test]
fn batches_match_single_and_leave_output_untouched_on_errors() {
    let data = TestDataDir::with_standard("batches");
    let config = vsop87_config();
    let ephemeris = OctantEphemeris::open_with_config(&data.path, &config).expect("open adapter");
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
            engine
        }) if engine == "octant"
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
            engine
        }) if engine == "octant"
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
fn open_loads_only_required_files_and_reports_first_missing() {
    let standard = TestDataDir::with_standard("required-files");

    // Default config needs the default lunar container first; no ELP/MPP02
    // file is present in the vendor-only directory.
    let error = expect_open_err(OctantEphemeris::open(&standard.path));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "elpmpp02-llr.octant"
    ));
    assert!(
        !error
            .to_string()
            .contains(&standard.path.to_string_lossy().to_string())
    );

    // With the vendor Moon theory, default planets need vsop2013 and top2013;
    // load order puts vsop2013 first.
    let vendor_config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
    let error = expect_open_err(OctantEphemeris::open_with_config(
        &standard.path,
        &vendor_config,
    ));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop2013.octant"
    ));

    // Only one planet switched to VSOP2010 still requires all default theories;
    // load order puts vsop2010 first.
    let mut config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
    config
        .set_theory(Body::Mars, PlanetTheory::Vsop2010)
        .expect("allowed");
    let error = expect_open_err(OctantEphemeris::open_with_config(&standard.path, &config));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop2010.octant"
    ));

    // Every body uses VSOP2010 -> only vsop2010 is required.
    let config = all_vsop2010_config();
    let error = expect_open_err(OctantEphemeris::open_with_config(&standard.path, &config));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "vsop2010.octant"
    ));

    // Inner planets VSOP87, outer planets TOP2013 -> only top2013 is required.
    let mut config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
    for body in [Body::Mercury, Body::Venus, Body::Mars] {
        config
            .set_theory(body, PlanetTheory::Vsop87)
            .expect("allowed");
    }
    let error = expect_open_err(OctantEphemeris::open_with_config(&standard.path, &config));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "top2013.octant"
    ));

    // Inner planets VSOP87, outer planets TOP2010 -> only top2010 is required.
    let mut top2010_config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
    for body in [Body::Mercury, Body::Venus, Body::Mars] {
        top2010_config
            .set_theory(body, PlanetTheory::Vsop87)
            .expect("allowed");
    }
    for body in [
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        top2010_config
            .set_theory(body, PlanetTheory::Top2010)
            .expect("allowed");
    }
    let error = expect_open_err(OctantEphemeris::open_with_config(
        &standard.path,
        &top2010_config,
    ));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "top2010.octant"
    ));

    // All non-Pluto planets on VSOP87 but Pluto left on TOP2013 still
    // requires top2013.octant.
    let mut config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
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
            .expect("allowed");
    }
    let error = expect_open_err(OctantEphemeris::open_with_config(&standard.path, &config));
    assert!(matches!(
        &error,
        Error::Data(DataError::NotFound { file }) if file == "top2013.octant"
    ));

    // Explicitly excluding Pluto removes the planetary container requirement.
    let config = config
        .without_body(Body::Pluto)
        .expect("Pluto can be excluded");
    let ephemeris =
        OctantEphemeris::open_with_config(&standard.path, &config).expect("no planetary files");
    assert!(ephemeris.supports(Body::Mars));
    assert!(!ephemeris.supports(Body::Pluto));
    assert!(ephemeris.body_info(Body::Pluto).is_none());

    let config = vsop87_config();
    let ephemeris =
        OctantEphemeris::open_with_config(&standard.path, &config).expect("no planetary files");
    assert!(ephemeris.supports(Body::Mars));
    assert!(!ephemeris.supports(Body::Pluto));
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
        Error::Data(DataError::NotFound { file }) if file == "elpmpp02-llr.octant"
    ));

    let config = vsop87_config();

    let corrupt_dir = TestDataDir::empty("corrupt");
    corrupt_dir.write("vsop87e.octant", b"not a container");
    corrupt_dir.copy_vendor("elp82b/octant/elp82b.octant", "elp82b.octant");
    let error = expect_open_err(OctantEphemeris::open_with_config(
        &corrupt_dir.path,
        &config,
    ));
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
    let error = expect_open_err(OctantEphemeris::open_with_config(
        &checksum_dir.path,
        &config,
    ));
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
    assert_send_sync::<OctantConfig>();
    assert_send_sync::<PlanetTheory>();

    let data = TestDataDir::with_standard("send-sync");
    let config = vsop87_config();
    let ephemeris = OctantEphemeris::open_with_config(&data.path, &config).expect("open adapter");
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
fn default_planetary_config_matches_direct_octant() {
    let Some(planetary_dir) = planetary_test_dir() else {
        eprintln!(
            "skipping planetary test: set {PLANETARY_ENV} to a directory with the six v5 containers"
        );
        return;
    };
    let data = TestDataDir::with_planetary(
        "planetary-default",
        &planetary_dir,
        &["vsop2013.octant", "top2013.octant", "elpmpp02-llr.octant"],
    );
    let ephemeris = OctantEphemeris::open(&data.path).expect("open default config");

    assert_eq!(
        ephemeris.info().model(),
        "VSOP87E+ELP/MPP02(LLR) + VSOP2013 (Mercury..Mars) + TOP2013 (Jupiter..Pluto)"
    );
    for body in ALL_BODIES {
        assert!(ephemeris.supports(body), "missing body {body}");
    }
    for body in [Body::Mercury, Body::Venus, Body::Mars] {
        assert_eq!(
            ephemeris.body_info(body).expect("supported").source(),
            "VSOP2013"
        );
    }
    for body in [
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        assert_eq!(
            ephemeris.body_info(body).expect("supported").source(),
            "TOP2013"
        );
    }
    assert_eq!(
        ephemeris.body_info(Body::Sun).expect("Sun").source(),
        "VSOP87E"
    );
    assert_eq!(
        ephemeris.body_info(Body::Moon).expect("Moon").source(),
        "ELP/MPP02 (LLR)"
    );

    let root = octant::DataRoot::new(&data.path).expect("data root");
    let vsop_file = octant::vsop87::e::File::open(&root).expect("open vsop87e");
    let moon_file = octant::elpmpp02::File::open_variant(&root, octant::elpmpp02::Variant::Llr)
        .expect("open elpmpp02 llr");
    let vsop2013_file = octant::planetary::File::open(&root, octant::planetary::Theory::Vsop2013)
        .expect("open vsop2013");
    let top2013_file = octant::planetary::File::open(&root, octant::planetary::Theory::Top2013)
        .expect("open top2013");
    let vsop_dataset = vsop_file.dataset().expect("vsop87e dataset");
    let moon_dataset = moon_file.dataset().expect("elpmpp02 dataset");
    assert_eq!(moon_dataset.variant(), octant::elpmpp02::Variant::Llr);
    let vsop2013_dataset = vsop2013_file.dataset().expect("vsop2013 dataset");
    let top2013_dataset = top2013_file.dataset().expect("top2013 dataset");

    let moon_elp_window = moon_dataset.validity().expect("ELP/MPP02 window");
    let earth_container = vsop_dataset
        .container()
        .body_validity(octant::vsop87::e::Body::Earth.body_id())
        .expect("Earth window");
    let moon_window = ephemeris.validity(Body::Moon).expect("Moon window");
    assert_eq!(
        moon_window.start_tdb().to_jd(),
        f64::max(moon_elp_window.0, earth_container.0)
    );
    assert_eq!(
        moon_window.end_tdb().to_jd(),
        f64::min(moon_elp_window.1, earth_container.1)
    );

    let sun_window = ephemeris.validity(Body::Sun).expect("Sun window");
    for body in [Body::Mercury, Body::Venus, Body::Mars] {
        let planetary = vsop2013_dataset
            .validity(planetary_body(body).expect("planetary body"))
            .expect("planetary window");
        let adapter = ephemeris.validity(body).expect("adapter window");
        assert_eq!(
            adapter.start_tdb().to_jd(),
            f64::max(planetary.0, sun_window.start_tdb().to_jd())
        );
        assert_eq!(
            adapter.end_tdb().to_jd(),
            f64::min(planetary.1, sun_window.end_tdb().to_jd())
        );
    }
    for body in [
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        let planetary = top2013_dataset
            .validity(planetary_body(body).expect("planetary body"))
            .expect("planetary window");
        let adapter = ephemeris.validity(body).expect("adapter window");
        assert_eq!(
            adapter.start_tdb().to_jd(),
            f64::max(planetary.0, sun_window.start_tdb().to_jd())
        );
        assert_eq!(
            adapter.end_tdb().to_jd(),
            f64::min(planetary.1, sun_window.end_tdb().to_jd())
        );
    }
    let pluto_window = ephemeris.validity(Body::Pluto).expect("Pluto window");
    assert!(pluto_window.start_tdb().to_jd() < 2_268_921.0);
    assert!(pluto_window.end_tdb().to_jd() > 2_816_794.0);
    assert!(pluto_window.contains(genitura_jd(2_451_545.0)));

    let dates = [
        2_451_545.0,
        gregorian_jd(1990, 6, 15),
        gregorian_jd(2024, 1, 1),
        gregorian_jd(1600, 1, 1),
        gregorian_jd(2400, 1, 1),
    ];
    for &jd in &dates {
        let time = genitura_jd(jd);
        let ot = octant_jd(jd);
        let sun = vsop_dataset
            .state(octant::vsop87::e::Body::Sun, ot)
            .expect("direct Sun");
        let sun_state = octant_state_to_barycentric(sun);
        let earth = vsop_dataset
            .state(octant::vsop87::e::Body::Earth, ot)
            .expect("direct Earth");
        let earth_state = octant_state_to_barycentric(earth);
        assert_close_state(
            ephemeris.earth_state(time).expect("adapter Earth"),
            earth_state,
        );

        for body in ALL_BODIES {
            let actual = ephemeris.state(body, time).expect("adapter state");
            let expected = match body {
                Body::Sun => sun_state,
                Body::Moon => {
                    let moon = moon_dataset
                        .state_cartesian(ot)
                        .expect("direct lunar state");
                    let moon_position = moon.position();
                    let moon_velocity = moon.velocity();
                    let ep = earth_state.position_au();
                    let ev = earth_state.velocity_au_per_day();
                    BarycentricState::new(
                        [
                            ep[0] + moon_position[0] / AU_KM,
                            ep[1] + moon_position[1] / AU_KM,
                            ep[2] + moon_position[2] / AU_KM,
                        ],
                        [
                            ev[0] + moon_velocity[0] / AU_KM,
                            ev[1] + moon_velocity[1] / AU_KM,
                            ev[2] + moon_velocity[2] / AU_KM,
                        ],
                    )
                    .expect("finite Moon state")
                }
                Body::Mercury | Body::Venus | Body::Mars => {
                    let helio = octant_state_to_barycentric(
                        vsop2013_dataset
                            .state(planetary_body(body).expect("planetary body"), ot)
                            .expect("direct VSOP2013"),
                    );
                    expected_planetary_state(helio, sun_state)
                }
                Body::Jupiter | Body::Saturn | Body::Uranus | Body::Neptune | Body::Pluto => {
                    let helio = octant_state_to_barycentric(
                        top2013_dataset
                            .state(planetary_body(body).expect("planetary body"), ot)
                            .expect("direct TOP2013"),
                    );
                    expected_planetary_state(helio, sun_state)
                }
                _ => panic!("unexpected body in ALL_BODIES"),
            };
            assert_close_state(actual, expected);
        }
    }

    let times = [
        genitura_jd(2_451_545.0),
        genitura_jd(gregorian_jd(1990, 6, 15)),
        genitura_jd(gregorian_jd(2024, 1, 1)),
    ];
    for body in [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Jupiter,
        Body::Pluto,
    ] {
        let mut out = vec![sentinel_state(); times.len()];
        ephemeris
            .states_into(body, &times, &mut out)
            .expect("states_into");
        for (index, &time) in times.iter().enumerate() {
            let single = ephemeris.state(body, time).expect("single state");
            assert_close_state(out[index], single);
        }
    }

    let bodies = [
        Body::Mercury,
        Body::Jupiter,
        Body::Moon,
        Body::Pluto,
        Body::Mercury,
    ];
    let width = bodies.len();
    let mut matrix = vec![sentinel_state(); times.len() * width];
    ephemeris
        .states_for_bodies_into(&bodies, &times, &mut matrix)
        .expect("states_for_bodies_into");
    for (time_index, &time) in times.iter().enumerate() {
        for (body_index, &body) in bodies.iter().enumerate() {
            let single = ephemeris.state(body, time).expect("single state");
            assert_close_state(matrix[time_index * width + body_index], single);
        }
        assert_eq!(matrix[time_index * width], matrix[time_index * width + 4]);
    }

    let sentinel = sentinel_state();
    let outside_pluto = genitura_jd(pluto_window.end_tdb().to_jd() + 1.0);
    let mut guarded = [sentinel; 1];
    match ephemeris.state(Body::Pluto, outside_pluto) {
        Err(EphemerisError::OutOfValidity {
            body: Body::Pluto,
            requested_tdb,
            valid_start_tdb,
            valid_end_tdb,
        }) => {
            assert_eq!(requested_tdb, outside_pluto);
            assert_eq!(valid_start_tdb, pluto_window.start_tdb());
            assert_eq!(valid_end_tdb, pluto_window.end_tdb());
        }
        other => panic!("expected Pluto OutOfValidity, got {other:?}"),
    }
    match ephemeris.states_into(Body::Pluto, &[outside_pluto], &mut guarded) {
        Err(EphemerisError::OutOfValidity {
            body: Body::Pluto, ..
        }) => {}
        other => panic!("expected Pluto OutOfValidity, got {other:?}"),
    }
    assert_eq!(guarded, [sentinel]);

    let pluto_only = [Body::Pluto];
    let mut guarded = [sentinel; 1];
    assert!(matches!(
        ephemeris.states_for_bodies_into(&pluto_only, &[outside_pluto], &mut guarded),
        Err(EphemerisError::OutOfValidity {
            body: Body::Pluto,
            ..
        })
    ));
    assert_eq!(guarded, [sentinel]);

    let mut guarded = [sentinel; 1];
    assert!(matches!(
        ephemeris.states_into(Body::Pluto, &times, &mut guarded),
        Err(EphemerisError::LengthMismatch {
            expected: 3,
            found: 1
        })
    ));
    assert_eq!(guarded, [sentinel]);

    let earth_container = vsop_dataset
        .container()
        .body_validity(octant::vsop87::e::Body::Earth.body_id())
        .expect("Earth window");
    let outside_earth = genitura_jd(earth_container.1 + 1.0);
    assert!(matches!(
        ephemeris.earth_state(outside_earth),
        Err(EphemerisError::OutOfValidity { .. })
    ));
}

#[test]
fn configured_theory_switching_and_pluto_containers_match_direct_octant() {
    let Some(planetary_dir) = planetary_test_dir() else {
        eprintln!(
            "skipping planetary test: set {PLANETARY_ENV} to a directory with the six v5 containers"
        );
        return;
    };
    let data = TestDataDir::with_planetary(
        "planetary-switch",
        &planetary_dir,
        &["vsop2010.octant", "vsop2013.octant", "top2013.octant"],
    );
    let mut config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
    config
        .set_theory(Body::Mars, PlanetTheory::Vsop87)
        .expect("Mars VSOP87");
    config
        .set_theory(Body::Jupiter, PlanetTheory::Vsop2010)
        .expect("Jupiter VSOP2010");
    config
        .set_theory(Body::Neptune, PlanetTheory::Vsop2013)
        .expect("Neptune VSOP2013");
    config
        .set_theory(Body::Pluto, PlanetTheory::Vsop2010)
        .expect("Pluto VSOP2010");
    let ephemeris =
        OctantEphemeris::open_with_config(&data.path, &config).expect("open custom config");
    assert_eq!(
        ephemeris.info().model(),
        "VSOP87E+configured Moon/planetary theories"
    );
    assert_eq!(
        ephemeris.body_info(Body::Mars).expect("Mars").source(),
        "VSOP87E"
    );
    assert_eq!(
        ephemeris
            .body_info(Body::Jupiter)
            .expect("Jupiter")
            .source(),
        "VSOP2010"
    );
    assert_eq!(
        ephemeris
            .body_info(Body::Neptune)
            .expect("Neptune")
            .source(),
        "VSOP2013"
    );
    assert_eq!(
        ephemeris.body_info(Body::Pluto).expect("Pluto").source(),
        "VSOP2010"
    );
    assert_eq!(
        ephemeris
            .body_info(Body::Mercury)
            .expect("Mercury")
            .source(),
        "VSOP2013"
    );
    assert_eq!(
        ephemeris.body_info(Body::Saturn).expect("Saturn").source(),
        "TOP2013"
    );

    let root = octant::DataRoot::new(&data.path).expect("data root");
    let vsop_file = octant::vsop87::e::File::open(&root).expect("open vsop87e");
    let vsop2010_file = octant::planetary::File::open(&root, octant::planetary::Theory::Vsop2010)
        .expect("open vsop2010");
    let vsop2013_file = octant::planetary::File::open(&root, octant::planetary::Theory::Vsop2013)
        .expect("open vsop2013");
    let vsop_dataset = vsop_file.dataset().expect("vsop87e dataset");
    let vsop2010_dataset = vsop2010_file.dataset().expect("vsop2010 dataset");
    let vsop2013_dataset = vsop2013_file.dataset().expect("vsop2013 dataset");

    let sun_window = ephemeris.validity(Body::Sun).expect("Sun window");
    let pluto_window = ephemeris.validity(Body::Pluto).expect("Pluto window");
    let pluto_planetary = vsop2010_dataset
        .validity(octant::planetary::Body::Pluto)
        .expect("VSOP2010 Pluto window");
    assert_eq!(
        pluto_window.start_tdb().to_jd(),
        f64::max(pluto_planetary.0, sun_window.start_tdb().to_jd())
    );
    assert_eq!(
        pluto_window.end_tdb().to_jd(),
        f64::min(pluto_planetary.1, sun_window.end_tdb().to_jd())
    );

    let dates = [2_451_545.0, gregorian_jd(2024, 1, 1)];
    for &jd in &dates {
        let time = genitura_jd(jd);
        let ot = octant_jd(jd);
        let sun_state = octant_state_to_barycentric(
            vsop_dataset
                .state(octant::vsop87::e::Body::Sun, ot)
                .expect("direct Sun"),
        );
        let mars_state = octant_state_to_barycentric(
            vsop_dataset
                .state(octant::vsop87::e::Body::Mars, ot)
                .expect("direct Mars"),
        );
        assert_close_state(ephemeris.state(Body::Mars, time).expect("Mars"), mars_state);
        let jupiter_state = expected_planetary_state(
            octant_state_to_barycentric(
                vsop2010_dataset
                    .state(octant::planetary::Body::Jupiter, ot)
                    .expect("direct VSOP2010 Jupiter"),
            ),
            sun_state,
        );
        assert_close_state(
            ephemeris.state(Body::Jupiter, time).expect("Jupiter"),
            jupiter_state,
        );
        let neptune_state = expected_planetary_state(
            octant_state_to_barycentric(
                vsop2013_dataset
                    .state(octant::planetary::Body::Neptune, ot)
                    .expect("direct VSOP2013 Neptune"),
            ),
            sun_state,
        );
        assert_close_state(
            ephemeris.state(Body::Neptune, time).expect("Neptune"),
            neptune_state,
        );
        let pluto_state = expected_planetary_state(
            octant_state_to_barycentric(
                vsop2010_dataset
                    .state(octant::planetary::Body::Pluto, ot)
                    .expect("direct VSOP2010 Pluto"),
            ),
            sun_state,
        );
        assert_close_state(
            ephemeris.state(Body::Pluto, time).expect("Pluto"),
            pluto_state,
        );
    }

    let config_pluto_vsop2013 = OctantConfig::default()
        .with_moon_theory(MoonTheory::Elp2000)
        .with_theory(Body::Pluto, PlanetTheory::Vsop2013)
        .expect("Pluto VSOP2013");
    let ephemeris_vsop2013 = OctantEphemeris::open_with_config(&data.path, &config_pluto_vsop2013)
        .expect("open Pluto VSOP2013");
    assert_eq!(
        ephemeris_vsop2013
            .body_info(Body::Pluto)
            .expect("Pluto")
            .source(),
        "VSOP2013"
    );
    let ot = octant_jd(2_451_545.0);
    let sun_state = octant_state_to_barycentric(
        vsop_dataset
            .state(octant::vsop87::e::Body::Sun, ot)
            .expect("direct Sun"),
    );
    let pluto_state = expected_planetary_state(
        octant_state_to_barycentric(
            vsop2013_dataset
                .state(octant::planetary::Body::Pluto, ot)
                .expect("direct VSOP2013 Pluto"),
        ),
        sun_state,
    );
    assert_close_state(
        ephemeris_vsop2013
            .state(Body::Pluto, genitura_jd(2_451_545.0))
            .expect("Pluto VSOP2013"),
        pluto_state,
    );
}

#[test]
fn moon_theories_and_top2010_match_direct_octant() {
    let Some(planetary_dir) = planetary_test_dir() else {
        eprintln!(
            "skipping planetary test: set {PLANETARY_ENV} to a directory with the six v5 containers"
        );
        return;
    };
    let data = TestDataDir::with_planetary(
        "moon-and-top2010",
        &planetary_dir,
        &["vsop2013.octant", "top2010.octant", "elpmpp02-de405.octant"],
    );
    let mut config = OctantConfig::default().with_moon_theory(MoonTheory::ElpMpp02De405);
    for body in [
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ] {
        config
            .set_theory(body, PlanetTheory::Top2010)
            .expect("TOP2010 allowed");
    }
    let ephemeris =
        OctantEphemeris::open_with_config(&data.path, &config).expect("open custom moon/TOP2010");
    assert_eq!(
        ephemeris.info().model(),
        "VSOP87E+configured Moon/planetary theories"
    );
    assert_eq!(
        ephemeris
            .body_info(Body::Moon)
            .expect("Moon supported")
            .source(),
        "ELP/MPP02 (DE405)"
    );
    assert_eq!(
        ephemeris
            .body_info(Body::Jupiter)
            .expect("Jupiter supported")
            .source(),
        "TOP2010"
    );
    assert_eq!(
        ephemeris
            .body_info(Body::Pluto)
            .expect("Pluto supported")
            .source(),
        "TOP2010"
    );

    let root = octant::DataRoot::new(&data.path).expect("data root");
    let vsop_file = octant::vsop87::e::File::open(&root).expect("open vsop87e");
    let moon_file = octant::elpmpp02::File::open_variant(&root, octant::elpmpp02::Variant::De405)
        .expect("open elpmpp02 de405");
    let top2010_file = octant::planetary::File::open(&root, octant::planetary::Theory::Top2010)
        .expect("open top2010");
    let vsop_dataset = vsop_file.dataset().expect("vsop87e dataset");
    let moon_dataset = moon_file.dataset().expect("elpmpp02 de405 dataset");
    assert_eq!(moon_dataset.variant(), octant::elpmpp02::Variant::De405);
    let top2010_dataset = top2010_file.dataset().expect("top2010 dataset");

    let time = genitura_jd(2_451_545.0);
    let ot = octant_jd(2_451_545.0);
    let earth = vsop_dataset
        .state(octant::vsop87::e::Body::Earth, ot)
        .expect("direct Earth");
    let moon = moon_dataset
        .state_cartesian(ot)
        .expect("direct ELP/MPP02 DE405 Moon");
    let mp = moon.position();
    let mv = moon.velocity();
    let expected_moon = BarycentricState::new(
        [
            earth.position.x + mp[0] / AU_KM,
            earth.position.y + mp[1] / AU_KM,
            earth.position.z + mp[2] / AU_KM,
        ],
        [
            earth.velocity.x + mv[0] / AU_KM,
            earth.velocity.y + mv[1] / AU_KM,
            earth.velocity.z + mv[2] / AU_KM,
        ],
    )
    .expect("finite Moon state");
    assert_close_state(
        ephemeris.state(Body::Moon, time).expect("adapter Moon"),
        expected_moon,
    );
    let geocentric = Ephemeris::moon_geocentric_state(&ephemeris, time).expect("geocentric Moon");
    let expected_geocentric = BarycentricState::new(
        [mp[0] / AU_KM, mp[1] / AU_KM, mp[2] / AU_KM],
        [mv[0] / AU_KM, mv[1] / AU_KM, mv[2] / AU_KM],
    )
    .expect("finite geocentric Moon");
    assert_close_state(geocentric, expected_geocentric);

    let sun = octant_state_to_barycentric(
        vsop_dataset
            .state(octant::vsop87::e::Body::Sun, ot)
            .expect("direct Sun"),
    );
    for (body, planetary_body) in [
        (Body::Jupiter, octant::planetary::Body::Jupiter),
        (Body::Pluto, octant::planetary::Body::Pluto),
    ] {
        let helio = octant_state_to_barycentric(
            top2010_dataset
                .state(planetary_body, ot)
                .expect("direct TOP2010"),
        );
        let expected = expected_planetary_state(helio, sun);
        assert_close_state(
            ephemeris.state(body, time).expect("adapter TOP2010"),
            expected,
        );
    }

    // Batch path matches the single-state path for the ELP/MPP02 Moon.
    let times = [time, genitura_jd(gregorian_jd(2024, 1, 1))];
    let mut out = vec![sentinel_state(); times.len()];
    ephemeris
        .states_into(Body::Moon, &times, &mut out)
        .expect("Moon batch");
    for (index, &single_time) in times.iter().enumerate() {
        assert_close_state(
            out[index],
            ephemeris.state(Body::Moon, single_time).expect("single"),
        );
    }
}

#[test]
fn trait_earth_and_moon_geocentric_states_match_direct_sources() {
    let data = TestDataDir::with_standard("earth-moon-trait");
    let config = vsop87_config();
    let ephemeris = OctantEphemeris::open_with_config(&data.path, &config).expect("open adapter");
    let time = genitura_jd(2_451_545.0);

    let inherent_earth = ephemeris.earth_state(time).expect("inherent Earth state");
    let trait_earth = Ephemeris::earth_state(&ephemeris, time).expect("trait Earth state");
    assert_close_state(trait_earth, inherent_earth);

    let moon_geocentric =
        Ephemeris::moon_geocentric_state(&ephemeris, time).expect("trait Moon geocentric state");
    let moon_barycentric = ephemeris.state(Body::Moon, time).expect("Moon barycentric");
    let mp = moon_barycentric.position_au();
    let ep = trait_earth.position_au();
    let mv = moon_barycentric.velocity_au_per_day();
    let ev = trait_earth.velocity_au_per_day();
    let expected = BarycentricState::new(
        [mp[0] - ep[0], mp[1] - ep[1], mp[2] - ep[2]],
        [mv[0] - ev[0], mv[1] - ev[1], mv[2] - ev[2]],
    )
    .expect("finite difference state");
    assert_close_state(moon_geocentric, expected);
}

#[test]
#[ignore = "manual performance smoke"]
fn timing_smoke() {
    let data = TestDataDir::with_standard("timing");
    let config = vsop87_config();
    let ephemeris = OctantEphemeris::open_with_config(&data.path, &config).expect("open adapter");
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

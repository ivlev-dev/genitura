//! Бенчмарки лунных backend'ов на локальных данных Octant v5.
//!
//! Сравниваются `OctantEphemeris` с разными [`MoonTheory`] (ELP/MPP02 LLR —
//! дефолт, ELP/MPP02 DE405, ELP2000-82B) и, при фиче `jpl`, численный
//! `JplEphemeris` DE440s. Замеряются:
//! - одиночные `state(Body::Moon, t)`, `moon_geocentric_state(t)`;
//! - батчи 64 и 256 моментов через `states_into`;
//! - видимое геоцентрическое положение Луны (`apparent_position`) для дефолта
//!   и JPL DE440s;
//! - `NatalChart::compute` для карты с дефолтной Луной (ELP/MPP02 LLR) и
//!   `MoonTheory::Elp2000`.
//!
//! Если `local-data/octant` или нужные контейнеры отсутствуют, соответствующие
//! группы/ветки пропускаются с сообщением в stderr, без падения. Запуск с
//! JPL-сравнением:
//! `cargo bench -p genitura --features jpl --bench moon_backends`.

#![forbid(unsafe_code)]

mod common;

use std::hint::black_box;
use std::path::{Path, PathBuf};

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use genitura::prelude::*;

#[cfg(feature = "jpl")]
use genitura::jpl::DE440S_FILE_NAME;

const DEFAULT_FILES: [&str; 4] = [
    "vsop87e.octant",
    "elpmpp02-llr.octant",
    "vsop2013.octant",
    "top2013.octant",
];
const BATCH_64: usize = 64;
const BATCH_256: usize = 256;

fn local_octant_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../local-data/octant");
    dir.is_dir().then_some(dir)
}

fn has_files(dir: &Path, files: &[&str]) -> bool {
    files.iter().all(|name| dir.join(name).is_file())
}

fn tdb(jd: f64) -> JulianDate<Tdb> {
    JulianDate::<Tdb>::from_jd(jd).expect("finite TDB JD")
}

fn sample_times(count: usize) -> Vec<JulianDate<Tdb>> {
    (0..count)
        .map(|index| tdb(common::J2000_JD + 1234.5 + index as f64 * 0.37))
        .collect()
}

fn zero_state() -> BarycentricState {
    BarycentricState::new([0.0; 3], [0.0; 3]).expect("zero state")
}

fn bench_moon_backends(c: &mut Criterion) {
    let Some(dir) = local_octant_dir() else {
        eprintln!("skipping moon_backends: local-data/octant is not available");
        return;
    };

    let default_octant = if has_files(&dir, &DEFAULT_FILES) {
        match OctantEphemeris::open(&dir) {
            Ok(ephemeris) => Some(ephemeris),
            Err(error) => {
                eprintln!("skipping default Octant (ELP/MPP02 LLR): {error}");
                None
            }
        }
    } else {
        eprintln!("skipping default Octant (ELP/MPP02 LLR): required containers are unavailable");
        None
    };

    let de405_octant =
        if has_files(&dir, &DEFAULT_FILES) && dir.join("elpmpp02-de405.octant").is_file() {
            let config = OctantConfig::default().with_moon_theory(MoonTheory::ElpMpp02De405);
            match OctantEphemeris::open_with_config(&dir, &config) {
                Ok(ephemeris) => Some(ephemeris),
                Err(error) => {
                    eprintln!("skipping Octant (ELP/MPP02 DE405): {error}");
                    None
                }
            }
        } else {
            eprintln!("skipping Octant (ELP/MPP02 DE405): required containers are unavailable");
            None
        };

    let elp2000_octant = if has_files(&dir, &DEFAULT_FILES) && dir.join("elp82b.octant").is_file() {
        let config = OctantConfig::default().with_moon_theory(MoonTheory::Elp2000);
        match OctantEphemeris::open_with_config(&dir, &config) {
            Ok(ephemeris) => Some(ephemeris),
            Err(error) => {
                eprintln!("skipping Octant (ELP2000-82B): {error}");
                None
            }
        }
    } else {
        eprintln!("skipping Octant (ELP2000-82B): required containers are unavailable");
        None
    };

    #[cfg(feature = "jpl")]
    let jpl_de440s = if dir.join(DE440S_FILE_NAME).is_file() {
        match JplEphemeris::open_de440s(&dir) {
            Ok(ephemeris) => Some(ephemeris),
            Err(error) => {
                eprintln!("skipping JplEphemeris (DE440s): {error}");
                None
            }
        }
    } else {
        eprintln!("skipping JplEphemeris (DE440s): de440s.octant is unavailable");
        None
    };

    let mut backends: Vec<(&str, &dyn Ephemeris)> = Vec::new();
    if let Some(ephemeris) = default_octant.as_ref() {
        backends.push(("octant_elp_mpp02_llr", ephemeris));
    }
    if let Some(ephemeris) = de405_octant.as_ref() {
        backends.push(("octant_elp_mpp02_de405", ephemeris));
    }
    if let Some(ephemeris) = elp2000_octant.as_ref() {
        backends.push(("octant_elp2000", ephemeris));
    }
    #[cfg(feature = "jpl")]
    if let Some(ephemeris) = jpl_de440s.as_ref() {
        backends.push(("jpl_de440s", ephemeris));
    }

    if backends.is_empty() {
        eprintln!("skipping moon_backends: no ephemeris containers could be opened");
        return;
    }

    let single_time = tdb(common::J2000_JD + 1234.5);
    let times_64 = sample_times(BATCH_64);
    let times_256 = sample_times(BATCH_256);

    let mut group = c.benchmark_group("moon_backends/state");
    for &(name, ephemeris) in &backends {
        group.throughput(Throughput::Elements(1));
        group.bench_function(format!("{name}/state_moon"), |b| {
            b.iter(|| {
                let state = ephemeris
                    .state(Body::Moon, black_box(single_time))
                    .expect("Moon state");
                black_box(state);
            });
        });
        group.throughput(Throughput::Elements(1));
        group.bench_function(format!("{name}/moon_geocentric_state"), |b| {
            b.iter(|| {
                let state =
                    Ephemeris::moon_geocentric_state(black_box(ephemeris), black_box(single_time))
                        .expect("Moon geocentric state");
                black_box(state);
            });
        });

        group.throughput(Throughput::Elements(BATCH_64 as u64));
        let mut out_64 = vec![zero_state(); BATCH_64];
        group.bench_function(format!("{name}/states_into_64"), |b| {
            b.iter(|| {
                Ephemeris::states_into(
                    black_box(ephemeris),
                    Body::Moon,
                    black_box(&times_64),
                    black_box(&mut out_64),
                )
                .expect("Moon states_into 64");
                black_box(&out_64);
            });
        });

        group.throughput(Throughput::Elements(BATCH_256 as u64));
        let mut out_256 = vec![zero_state(); BATCH_256];
        group.bench_function(format!("{name}/states_into_256"), |b| {
            b.iter(|| {
                Ephemeris::states_into(
                    black_box(ephemeris),
                    Body::Moon,
                    black_box(&times_256),
                    black_box(&mut out_256),
                )
                .expect("Moon states_into 256");
                black_box(&out_256);
            });
        });
    }
    group.finish();

    let moment = common::moment_from_utc_jd(common::J2000_JD + 1234.5);
    let mut apparent_backends: Vec<(&str, &dyn Ephemeris)> = Vec::new();
    if let Some(ephemeris) = default_octant.as_ref() {
        apparent_backends.push(("octant_elp_mpp02_llr", ephemeris));
    }
    #[cfg(feature = "jpl")]
    if let Some(ephemeris) = jpl_de440s.as_ref() {
        apparent_backends.push(("jpl_de440s", ephemeris));
    }
    if !apparent_backends.is_empty() {
        let mut group = c.benchmark_group("moon_backends/apparent_position");
        for (name, ephemeris) in apparent_backends {
            group.bench_function(format!("{name}/moon"), |b| {
                b.iter(|| {
                    let position = apparent_position(
                        black_box(ephemeris),
                        black_box(&moment),
                        None,
                        Body::Moon,
                    )
                    .expect("apparent Moon position");
                    black_box(position);
                });
            });
        }
        group.finish();
    }

    if let (Some(default_ephemeris), Some(elp2000_ephemeris)) =
        (default_octant.as_ref(), elp2000_octant.as_ref())
    {
        let birth = common::birth_at_utc_jd(common::J2000_JD + 1234.5, 51.5, 0.0);
        let options = ChartOptions::default();
        let default_ref: &dyn Ephemeris = default_ephemeris;
        let elp2000_ref: &dyn Ephemeris = elp2000_ephemeris;
        let mut group = c.benchmark_group("moon_backends/natal_chart");
        group.bench_function("elp_mpp02_llr_default", |b| {
            b.iter(|| {
                let chart = NatalChart::compute(
                    black_box(default_ref),
                    black_box(&birth),
                    black_box(&options),
                )
                .expect("natal chart with default Moon");
                black_box(chart);
            });
        });
        group.bench_function("elp2000", |b| {
            b.iter(|| {
                let chart = NatalChart::compute(
                    black_box(elp2000_ref),
                    black_box(&birth),
                    black_box(&options),
                )
                .expect("natal chart with ELP2000 Moon");
                black_box(chart);
            });
        });
        group.finish();
    }
}

criterion_group!(moon_backends, bench_moon_backends);
criterion_main!(moon_backends);

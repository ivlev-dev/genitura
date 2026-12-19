//! Бенчмарки астрономического слоя и пакетных ядер на синтетическом движке.
//!
//! Используется runtime-dispatch ядер (`Kernels::detect`). Для сравнения со
//! скалярным путём запускайте бенч с фичей `force-scalar`:
//! `cargo bench -p genitura --features force-scalar --bench astro`.

#![forbid(unsafe_code)]

mod common;

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use genitura::astro::{
    Epoch, Matrix3, Nutation, apparent_positions_at, heliocentric_position, heliocentric_positions,
    nutation_iau2000b, nutations_iau2000b, precession_nutation_matrices,
    precession_nutation_matrix,
};
use genitura::prelude::*;

const BATCH: usize = 256;
const EPOCHS: usize = 8;
const TIMES_STEP_DAYS: f64 = 7.3;

const BODIES: [Body; 9] = [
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

fn tt_times(count: usize) -> Vec<JulianDate<Tt>> {
    (0..count)
        .map(|index| {
            JulianDate::<Tt>::from_jd(common::J2000_JD + index as f64 * TIMES_STEP_DAYS)
                .expect("valid TT JD")
        })
        .collect()
}

fn bench_nutations(c: &mut Criterion) {
    let mut group = c.benchmark_group("astro/nutations_iau2000b");
    let times = tt_times(BATCH);
    let mut out = vec![Nutation::new(0.0, 0.0).expect("zero nutation"); BATCH];
    group.throughput(criterion::Throughput::Elements(BATCH as u64));
    group.bench_function("batch_256", |b| {
        b.iter(|| {
            nutations_iau2000b(black_box(&times), &mut out).expect("nutations");
            black_box(&out);
        });
    });
    group.bench_function("single_x256", |b| {
        b.iter(|| {
            let mut sum = 0.0;
            for &time in black_box(&times) {
                let nutation = nutation_iau2000b(time).expect("nutation");
                sum += nutation.delta_psi_rad() + nutation.delta_eps_rad();
            }
            black_box(sum);
        });
    });
    group.finish();
}

fn bench_precession_nutation(c: &mut Criterion) {
    let mut group = c.benchmark_group("astro/precession_nutation");
    let times = tt_times(BATCH);
    let mut matrices = vec![
        Matrix3::from_rows([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
            .expect("identity");
        BATCH
    ];
    group.throughput(criterion::Throughput::Elements(BATCH as u64));
    group.bench_function("batch_256", |b| {
        b.iter(|| {
            precession_nutation_matrices(black_box(&times), &mut matrices).expect("matrices");
            black_box(&matrices);
        });
    });
    group.bench_function("single_x256", |b| {
        b.iter(|| {
            let mut last = None;
            for &time in black_box(&times) {
                last = Some(precession_nutation_matrix(time).expect("matrix"));
            }
            black_box(last);
        });
    });
    group.finish();
}

fn bench_apparent_positions(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let epochs: Vec<Epoch> = (0..EPOCHS)
        .map(|index| {
            let moment = common::moment_from_utc_jd(common::J2000_JD + index as f64 * 123.4);
            Epoch::from_moment(&moment).expect("epoch")
        })
        .collect();
    let observer = common::observer(51.5, 0.0);

    let mut group = c.benchmark_group("astro/apparent_positions");
    group.throughput(criterion::Throughput::Elements(
        (EPOCHS * BODIES.len()) as u64,
    ));
    group.bench_function("batch_8_epochs_x_9_bodies", |b| {
        b.iter(|| {
            let positions =
                apparent_positions_at(black_box(&ephemeris), black_box(&epochs), &BODIES, None)
                    .expect("apparent positions");
            black_box(positions);
        });
    });
    group.bench_function("batch_topocentric", |b| {
        b.iter(|| {
            let positions = apparent_positions_at(
                black_box(&ephemeris),
                black_box(&epochs),
                &BODIES,
                Some(&observer),
            )
            .expect("apparent positions");
            black_box(positions);
        });
    });
    group.finish();
}

const HELIOCENTRIC_BODIES: [Body; 8] = [
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
];

fn bench_heliocentric(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let moments: Vec<Moment> = (0..EPOCHS)
        .map(|index| common::moment_from_utc_jd(common::J2000_JD + index as f64 * 123.4))
        .collect();
    let mut group = c.benchmark_group("astro/heliocentric");
    group.throughput(criterion::Throughput::Elements(
        (EPOCHS * HELIOCENTRIC_BODIES.len()) as u64,
    ));
    group.bench_function("batch_8_epochs_x_8_bodies_j2000", |b| {
        b.iter(|| {
            let positions = heliocentric_positions(
                black_box(&ephemeris),
                black_box(&moments),
                &HELIOCENTRIC_BODIES,
                HeliocentricFrame::EclipticJ2000,
            )
            .expect("heliocentric J2000 positions");
            black_box(positions);
        });
    });
    group.bench_function("batch_8_epochs_x_8_bodies_of_date", |b| {
        b.iter(|| {
            let positions = heliocentric_positions(
                black_box(&ephemeris),
                black_box(&moments),
                &HELIOCENTRIC_BODIES,
                HeliocentricFrame::TrueEclipticOfDate,
            )
            .expect("heliocentric of-date positions");
            black_box(positions);
        });
    });
    group.throughput(criterion::Throughput::Elements(EPOCHS as u64));
    group.bench_function("single_mars_of_date_x8", |b| {
        b.iter(|| {
            let mut last = None;
            for moment in black_box(&moments) {
                last = Some(
                    heliocentric_position(
                        black_box(&ephemeris),
                        moment,
                        Body::Mars,
                        HeliocentricFrame::TrueEclipticOfDate,
                    )
                    .expect("heliocentric position"),
                );
            }
            black_box(last);
        });
    });
    group.finish();
}

criterion_group!(
    astro_benches,
    bench_nutations,
    bench_precession_nutation,
    bench_apparent_positions,
    bench_heliocentric
);
criterion_main!(astro_benches);

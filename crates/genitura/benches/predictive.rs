//! Бенчмарки западного прогнозного слоя на синтетическом движке:
//! транзиты, вторичные прогрессии и солнечные дуги.

#![forbid(unsafe_code)]

mod common;

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use genitura::prelude::*;

fn bench_predictive(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let birth = common::birth_at_utc_jd(common::J2000_JD, 51.5, 0.0);
    let natal =
        NatalChart::compute(&ephemeris, &birth, &ChartOptions::default()).expect("natal chart");
    let birth_jd = natal.moment().utc().to_jd();
    let transit_moment = common::moment_from_utc_jd(birth_jd + 10_000.0);
    let target =
        JulianDate::<Utc>::from_jd(birth_jd + 30.0 * ProgressionYearLength::Tropical.days())
            .expect("target JD");
    let transit_options = TransitOptions::new();
    let progression_options = ProgressionOptions::new();
    let arc_options = SolarArcOptions::new();

    let mut group = c.benchmark_group("predictive");
    group.bench_function("transit_chart", |b| {
        b.iter(|| {
            let chart = transit_chart(
                black_box(&ephemeris),
                black_box(&natal),
                black_box(&transit_moment),
                None,
                &transit_options,
            )
            .expect("transit chart");
            black_box(chart);
        });
    });
    group.bench_function("secondary_progressions_30y", |b| {
        b.iter(|| {
            let chart = secondary_progressions(
                black_box(&natal),
                black_box(&ephemeris),
                black_box(target),
                &progression_options,
            )
            .expect("progressions");
            black_box(chart);
        });
    });
    group.bench_function("solar_arc_directions_30y", |b| {
        b.iter(|| {
            let chart = solar_arc_directions(
                black_box(&natal),
                black_box(&ephemeris),
                black_box(target),
                &arc_options,
            )
            .expect("solar arc");
            black_box(chart);
        });
    });
    group.finish();
}

criterion_group!(predictive_benches, bench_predictive);
criterion_main!(predictive_benches);

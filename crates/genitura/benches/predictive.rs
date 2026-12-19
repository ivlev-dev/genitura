//! Бенчмарки западного прогнозного слоя на синтетическом движке:
//! транзиты, вторичные прогрессии, солнечные дуги, профекции, первичные
//! дирекции, соляры и лунары.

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

fn bench_predictive_advanced(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let birth = common::birth_at_utc_jd(common::J2000_JD, 51.5, 0.0);
    let natal =
        NatalChart::compute(&ephemeris, &birth, &ChartOptions::default()).expect("natal chart");
    let birth_jd = natal.moment().utc().to_jd();
    let profection_target =
        JulianDate::<Utc>::from_jd(birth_jd + 30.0 * ProgressionYearLength::Tropical.days())
            .expect("profection target");
    let profection_options = ProfectionOptions::new();
    let direction_options = PrimaryDirectionOptions::default();
    let ptolemy_options = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("valid max age");

    let mut group = c.benchmark_group("predictive/profections_directions");
    group.bench_function("annual_profection_30y", |b| {
        b.iter(|| {
            let profection = annual_profection(
                black_box(&natal),
                black_box(profection_target),
                black_box(&profection_options),
            )
            .expect("annual profection");
            black_box(profection);
        });
    });
    group.bench_function("monthly_profection_30y", |b| {
        b.iter(|| {
            let profection = monthly_profection(
                black_box(&natal),
                black_box(profection_target),
                black_box(&profection_options),
            )
            .expect("monthly profection");
            black_box(profection);
        });
    });
    group.bench_function("primary_directions_default", |b| {
        b.iter(|| {
            let directions = primary_directions(black_box(&natal), black_box(&direction_options))
                .expect("primary directions");
            black_box(directions);
        });
    });
    group.bench_function("primary_directions_ptolemy_all", |b| {
        b.iter(|| {
            let directions = primary_directions(black_box(&natal), black_box(&ptolemy_options))
                .expect("primary directions");
            black_box(directions);
        });
    });
    group.finish();

    let return_options = ReturnOptions::new();
    let solar_target = JulianDate::<Utc>::from_jd(birth_jd + 350.0).expect("solar return target");
    let lunar_target = JulianDate::<Utc>::from_jd(birth_jd + 20.0).expect("lunar return target");
    let mut group = c.benchmark_group("predictive/returns");
    group.bench_function("solar_return_1y", |b| {
        b.iter(|| {
            let result = solar_return_after(
                black_box(&natal),
                black_box(&ephemeris),
                black_box(solar_target),
                black_box(&return_options),
            )
            .expect("solar return");
            black_box(result);
        });
    });
    group.bench_function("lunar_return_1m", |b| {
        b.iter(|| {
            let result = lunar_return(
                black_box(&natal),
                black_box(&ephemeris),
                black_box(lunar_target),
                black_box(&return_options),
            )
            .expect("lunar return");
            black_box(result);
        });
    });
    group.finish();
}

criterion_group!(
    predictive_benches,
    bench_predictive,
    bench_predictive_advanced
);
criterion_main!(predictive_benches);

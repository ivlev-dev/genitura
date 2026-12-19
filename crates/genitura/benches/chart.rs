//! Бенчмарки сборки натальной карты: одиночная карта, `NatalChart::batch`
//! и профили аспектов (мажорные/минорные/все, с семью жребиями и без).
//!
//! Эфемерида синтетическая (круговые орбиты), поэтому время не включает
//! чтение контейнеров Octant. С фичей `parallel` батч из 100 карт идёт через
//! `rayon` (порог 64), без неё — последовательно.

#![forbid(unsafe_code)]

mod common;

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use genitura::prelude::*;

const BATCH_SIZE: usize = 100;

fn births(count: usize) -> Vec<BirthData> {
    (0..count)
        .map(|index| {
            let jd = common::J2000_JD + index as f64 * 13.7;
            common::birth_at_utc_jd(jd, 51.5, 0.0)
        })
        .collect()
}

fn bench_chart(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let options = ChartOptions::default();
    let birth = common::birth_at_utc_jd(common::J2000_JD, 51.5, 0.0);
    let batch = births(BATCH_SIZE);

    let mut group = c.benchmark_group("chart");
    group.bench_function("compute_single", |b| {
        b.iter(|| {
            let chart = NatalChart::compute(
                black_box(&ephemeris),
                black_box(&birth),
                black_box(&options),
            )
            .expect("single chart");
            black_box(chart);
        });
    });
    group.throughput(Throughput::Elements(BATCH_SIZE as u64));
    group.bench_function("batch_100", |b| {
        b.iter(|| {
            let charts = NatalChart::batch(
                black_box(&ephemeris),
                black_box(&batch),
                black_box(&options),
            )
            .expect("batch charts");
            black_box(charts);
        });
    });
    group.finish();
}

fn bench_chart_aspect_profiles(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let birth = common::birth_at_utc_jd(common::J2000_JD + 1_234.5, 51.5, 0.0);
    let profiles = [
        ("major", AspectOptions::major()),
        ("minor", AspectOptions::minor()),
        ("all", AspectOptions::all()),
        ("major_with_lots", AspectOptions::major().include_lots(true)),
        ("all_with_lots", AspectOptions::all().include_lots(true)),
    ];
    let mut group = c.benchmark_group("chart/aspect_profiles");
    for (name, aspects) in profiles {
        let options = ChartOptions::default().aspects(aspects);
        group.bench_function(name, |b| {
            b.iter(|| {
                let chart = NatalChart::compute(
                    black_box(&ephemeris),
                    black_box(&birth),
                    black_box(&options),
                )
                .expect("chart with aspect profile");
                black_box(chart);
            });
        });
    }
    group.finish();
}

criterion_group!(chart_benches, bench_chart, bench_chart_aspect_profiles);
criterion_main!(chart_benches);

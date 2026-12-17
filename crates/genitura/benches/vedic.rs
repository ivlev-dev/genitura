//! Бенчмарки ведического слоя поверх синтетической сидерической карты.

#![forbid(unsafe_code)]

mod common;

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use genitura::prelude::*;
use genitura::vedic::{
    CharaDashaOptions, GocharaOptions, VimshottariOptions, YoginiOptions, ashtakavarga,
    chara_dasha, gochara, vimshottari_dasha, yogini_dasha,
};

fn bench_vedic(c: &mut Criterion) {
    let ephemeris = common::SyntheticEphemeris::new();
    let birth = common::birth_at_utc_jd(common::J2000_JD + 1234.5, 51.5, 0.0);
    let options = ChartOptions::new()
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .house_system(HouseSystem::WholeSign);
    let natal = NatalChart::compute(&ephemeris, &birth, &options).expect("sidereal natal chart");
    let vedic = VedicChart::from_natal(&natal, VedicOptions::default()).expect("vedic chart");
    let vim_options = VimshottariOptions::new().with_levels(3);
    let yogini_options = YoginiOptions::new().with_levels(3);
    let chara_options = CharaDashaOptions::new().with_levels(2);
    let gochara_options = GocharaOptions::new();

    let mut group = c.benchmark_group("vedic");
    group.bench_function("from_natal", |b| {
        b.iter(|| {
            let chart = VedicChart::from_natal(black_box(&natal), VedicOptions::default())
                .expect("vedic chart");
            black_box(chart);
        });
    });
    group.bench_function("vimshottari_l3", |b| {
        b.iter(|| {
            let tree = vimshottari_dasha(black_box(&vedic), &vim_options).expect("dasha");
            black_box(tree);
        });
    });
    group.bench_function("yogini_l3", |b| {
        b.iter(|| {
            let tree = yogini_dasha(black_box(&vedic), &yogini_options).expect("dasha");
            black_box(tree);
        });
    });
    group.bench_function("chara_l2", |b| {
        b.iter(|| {
            let tree = chara_dasha(black_box(&vedic), &chara_options).expect("dasha");
            black_box(tree);
        });
    });
    group.bench_function("ashtakavarga", |b| {
        b.iter(|| {
            let av = ashtakavarga(black_box(&vedic)).expect("ashtakavarga");
            black_box(av);
        });
    });
    group.bench_function("gochara", |b| {
        b.iter(|| {
            let result =
                gochara(black_box(&vedic), black_box(&vedic), &gochara_options).expect("gochara");
            black_box(result);
        });
    });
    group.finish();
}

criterion_group!(vedic_benches, bench_vedic);
criterion_main!(vedic_benches);

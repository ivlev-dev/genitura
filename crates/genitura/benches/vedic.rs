//! Бенчмарки ведического слоя поверх синтетической сидерической карты.

#![forbid(unsafe_code)]

mod common;

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use genitura::prelude::*;
use genitura::vedic::{
    AshtakavargaOptions, AshtakavargaPlanet, CharaDashaOptions, GocharaOptions, ShodhanaOptions,
    VimshottariOptions, YoginiOptions, ashtakavarga, ashtakavarga_with_shodhana, chara_dasha,
    co_lord_strength, gochara, graha_strength, shodhya_pinda, shodhya_pindas, vimshottari_dasha,
    yogini_dasha,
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

    let av_options = AshtakavargaOptions::default();
    let shodhana_options = ShodhanaOptions::new();
    let shodhana_pinda_options = ShodhanaOptions::new().with_pinda(true);
    let shodhana_result = ashtakavarga_with_shodhana(&vedic, &av_options, &shodhana_pinda_options)
        .expect("shodhana with pinda");
    let mut group = c.benchmark_group("vedic/advanced");
    group.bench_function("ashtakavarga_with_shodhana", |b| {
        b.iter(|| {
            let result = ashtakavarga_with_shodhana(
                black_box(&vedic),
                black_box(&av_options),
                black_box(&shodhana_options),
            )
            .expect("shodhana");
            black_box(result);
        });
    });
    group.bench_function("ashtakavarga_with_shodhana_pinda", |b| {
        b.iter(|| {
            let result = ashtakavarga_with_shodhana(
                black_box(&vedic),
                black_box(&av_options),
                black_box(&shodhana_pinda_options),
            )
            .expect("shodhana with pinda");
            black_box(result);
        });
    });
    group.bench_function("shodhya_pinda_sun", |b| {
        b.iter(|| {
            let pinda = shodhya_pinda(black_box(&shodhana_result), AshtakavargaPlanet::Sun)
                .expect("shodhya pinda");
            black_box(pinda);
        });
    });
    group.bench_function("shodhya_pindas", |b| {
        b.iter(|| {
            let pindas = shodhya_pindas(black_box(&shodhana_result)).expect("shodhya pindas");
            black_box(pindas);
        });
    });
    group.bench_function("graha_strength", |b| {
        b.iter(|| {
            let strength = graha_strength(black_box(&vedic), Graha::Mars).expect("strength");
            black_box(strength);
        });
    });
    group.bench_function("co_lord_strength", |b| {
        b.iter(|| {
            let strength =
                co_lord_strength(black_box(&vedic), Sign::Scorpio).expect("co-lord strength");
            black_box(strength);
        });
    });
    group.finish();
}

criterion_group!(vedic_benches, bench_vedic);
criterion_main!(vedic_benches);

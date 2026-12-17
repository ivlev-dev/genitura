//! Интеграционные тесты шодханы и шодхья-пинды Аштакаварги
//! (`docs/conventions/vedic.md` §10.6).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError, Node, Sign};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    AshtakavargaOptions, AshtakavargaPlanet, Graha, SHODHYA_GRAHA_MULTIPLIERS,
    SHODHYA_RASI_MULTIPLIERS, ShodhanaOptions, TrikonaZeroRule, VedicChart, VedicOptions,
    ashtakavarga, ashtakavarga_with_shodhana, ekadhipati_shodhana_row, graha_signs_from_chart,
    occupied_signs_from_chart, shodhana, shodhana_from_chart, shodhya_pinda, shodhya_pindas,
    trikona_shodhana_row,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment(iso: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(iso).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn point_for(graha: Graha) -> ChartPoint {
    match graha {
        Graha::Sun => ChartPoint::Body(Body::Sun),
        Graha::Moon => ChartPoint::Body(Body::Moon),
        Graha::Mercury => ChartPoint::Body(Body::Mercury),
        Graha::Venus => ChartPoint::Body(Body::Venus),
        Graha::Mars => ChartPoint::Body(Body::Mars),
        Graha::Jupiter => ChartPoint::Body(Body::Jupiter),
        Graha::Saturn => ChartPoint::Body(Body::Saturn),
        Graha::Rahu => ChartPoint::Node(Node::MeanNorth),
        Graha::Ketu => ChartPoint::Node(Node::MeanSouth),
        _ => panic!("unknown graha"),
    }
}

fn chart_from_sign_map(lagna: Sign, signs: &[(Graha, Sign)]) -> VedicChart {
    let placements: Vec<(ChartPoint, EclipticLongitude)> = signs
        .iter()
        .map(|&(graha, sign)| {
            (
                point_for(graha),
                longitude(f64::from(u8::from(sign)) * 30.0 + 3.0),
            )
        })
        .collect();
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(f64::from(u8::from(lagna)) * 30.0 + 3.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

fn all_in_aries_signs() -> [(Graha, Sign); 9] {
    [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Aries),
        (Graha::Mars, Sign::Aries),
        (Graha::Mercury, Sign::Aries),
        (Graha::Jupiter, Sign::Aries),
        (Graha::Venus, Sign::Aries),
        (Graha::Saturn, Sign::Aries),
        (Graha::Rahu, Sign::Taurus),
        (Graha::Ketu, Sign::Scorpio),
    ]
}

fn all_in_aries_chart() -> VedicChart {
    chart_from_sign_map(Sign::Aries, &all_in_aries_signs())
}

fn assert_invalid_field(error: Error, expected: &str) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => {
            assert_eq!(field, expected);
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

fn expected_pinda(row: &[u8; 12], graha_signs: &[Sign; 7]) -> (u16, u16, u16) {
    let rasi: u16 = row
        .iter()
        .enumerate()
        .map(|(index, &value)| u16::from(value) * SHODHYA_RASI_MULTIPLIERS[index])
        .sum();
    let graha: u16 = graha_signs
        .iter()
        .enumerate()
        .map(|(index, sign)| {
            let sign_index = usize::from(u8::from(*sign));
            u16::from(row[sign_index]) * SHODHYA_GRAHA_MULTIPLIERS[index]
        })
        .sum();
    (rasi, graha, rasi + graha)
}

#[test]
fn trikona_shodhana_row_rules_and_variants() {
    // Все нули: без изменений.
    assert_eq!(
        trikona_shodhana_row(&[0; 12], TrikonaZeroRule::PreserveIfAnyZero),
        [0; 12]
    );

    // Тройка (Ar, Le, Sg) = (5, 2, 0): есть ноль — не меняется.
    let row = [5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0];
    let preserved = trikona_shodhana_row(&row, TrikonaZeroRule::PreserveIfAnyZero);
    assert_eq!((preserved[0], preserved[4], preserved[8]), (5, 2, 0));

    // Вариант ZeroThirdIfTwoZeros: два нуля в тройке обнуляют третий знак.
    let two_zeros = [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let zeroed = trikona_shodhana_row(&two_zeros, TrikonaZeroRule::ZeroThirdIfTwoZeros);
    assert_eq!((zeroed[0], zeroed[4], zeroed[8]), (0, 0, 0));
    // При одном нуле (Le=2, Sg=0) тройка не меняется.
    let one_zero_preserved = trikona_shodhana_row(&row, TrikonaZeroRule::ZeroThirdIfTwoZeros);
    assert_eq!(
        (
            one_zero_preserved[0],
            one_zero_preserved[4],
            one_zero_preserved[8]
        ),
        (5, 2, 0)
    );

    // Ровно один ноль в варианте ZeroThirdIfTwoZeros — тройка не меняется.
    let one_zero = [5, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0];
    let out = trikona_shodhana_row(&one_zero, TrikonaZeroRule::ZeroThirdIfTwoZeros);
    assert_eq!((out[0], out[4], out[8]), (5, 0, 3));

    // Все три > 0: вычитается минимум. (Ar,Le,Sg) = (5,2,3) → (3,0,1).
    let row = [5, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0];
    let out = trikona_shodhana_row(&row, TrikonaZeroRule::PreserveIfAnyZero);
    assert_eq!((out[0], out[4], out[8]), (3, 0, 1));

    // Равные значения: (Ta,Vi,Cp) = (4,4,4) → (0,0,0).
    let row = [0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0];
    let out = trikona_shodhana_row(&row, TrikonaZeroRule::PreserveIfAnyZero);
    assert_eq!((out[1], out[5], out[9]), (0, 0, 0));

    // Все четыре тройки обрабатываются независимо: в каждой
    // (6, 3, 2) → вычитается 2 → (4, 1, 0).
    let row = [6, 6, 6, 6, 3, 3, 3, 3, 2, 2, 2, 2];
    let out = trikona_shodhana_row(&row, TrikonaZeroRule::PreserveIfAnyZero);
    assert_eq!(out, [4, 4, 4, 4, 1, 1, 1, 1, 0, 0, 0, 0]);
}

#[test]
fn ekadhipati_shodhana_row_rules() {
    let make = |ar: u8, sc: u8, occupied: [bool; 12]| {
        let mut row = [0_u8; 12];
        row[0] = ar;
        row[7] = sc;
        ekadhipati_shodhana_row(&row, &occupied)
    };

    // 1. Один знак пары равен 0 — без изменений.
    let empty = [false; 12];
    let out = make(5, 0, empty);
    assert_eq!((out[0], out[7]), (5, 0));
    let out = make(0, 5, empty);
    assert_eq!((out[0], out[7]), (0, 5));

    // 2. Оба заняты — без изменений.
    let mut both = [false; 12];
    both[0] = true;
    both[7] = true;
    let out = make(5, 2, both);
    assert_eq!((out[0], out[7]), (5, 2));

    // 3a. Овен занят (5), Скорпион пуст (3 < 5) — пустой обнуляется.
    let mut ar_occupied = [false; 12];
    ar_occupied[0] = true;
    let out = make(5, 3, ar_occupied);
    assert_eq!((out[0], out[7]), (5, 0));

    // 3b. Овен занят (5), Скорпион пуст (8 > 5) — пустой становится 5.
    let out = make(5, 8, ar_occupied);
    assert_eq!((out[0], out[7]), (5, 5));

    // 3c. Скорпион занят (5), Овен пуст (3 < 5) — пустой обнуляется.
    let mut sc_occupied = [false; 12];
    sc_occupied[7] = true;
    let out = make(3, 5, sc_occupied);
    assert_eq!((out[0], out[7]), (0, 5));

    // 3d. Скорпион занят (5), Овен пуст (8 > 5) — пустой становится 5.
    let out = make(8, 5, sc_occupied);
    assert_eq!((out[0], out[7]), (5, 5));

    // 3e. Значения равны, занят один — без изменений.
    let out = make(5, 5, ar_occupied);
    assert_eq!((out[0], out[7]), (5, 5));

    // 4a. Оба пусты и равны: оба обнуляются.
    let out = make(4, 4, empty);
    assert_eq!((out[0], out[7]), (0, 0));

    // 4b. Оба пусты и различны: оба равны меньшему.
    let out = make(5, 2, empty);
    assert_eq!((out[0], out[7]), (2, 2));
    let out = make(2, 6, empty);
    assert_eq!((out[0], out[7]), (2, 2));

    // Все пять пар применяются.
    let pairs = [(0_usize, 7_usize), (1, 6), (2, 5), (8, 11), (9, 10)];
    for (first, second) in pairs {
        let mut row = [0_u8; 12];
        row[first] = 1;
        row[second] = 1;
        let out = ekadhipati_shodhana_row(&row, &empty);
        assert_eq!(out[first], 0, "pair {first}/{second}");
        assert_eq!(out[second], 0, "pair {first}/{second}");
    }
}

#[test]
fn shodhana_pipeline_on_synthetic_chart_and_manual_sun_pinda() {
    let chart = all_in_aries_chart();
    let source = ashtakavarga(&chart).expect("source ashtakavarga");
    assert!(source.checks().valid());
    // Известные значения из эталонной карты all_in_aries (см. тесты
    // Аштакаварги): BAV Солнца в Ar..Pi.
    assert_eq!(
        *source.bav(AshtakavargaPlanet::Sun),
        [3, 3, 3, 4, 2, 5, 4, 3, 5, 6, 7, 3]
    );

    let occupied = occupied_signs_from_chart(&chart, true);
    // Все 7 планет в Овне, Раху в Тельце, Кету в Скорпионе.
    let expected_occupied = [
        true, true, false, false, false, false, false, true, false, false, false, false,
    ];
    assert_eq!(occupied, expected_occupied);
    // Без узлов остаётся только Овен.
    let mut only_aries = [false; 12];
    only_aries[0] = true;
    assert_eq!(occupied_signs_from_chart(&chart, false), only_aries);
    assert_eq!(
        occupied_signs_from_chart(&chart, false),
        ShodhanaOptions::new()
            .with_occupied_signs_mask(1)
            .occupied_signs()
    );

    let graha_signs = graha_signs_from_chart(&chart).expect("graha signs");
    assert_eq!(graha_signs, [Sign::Aries; 7]);

    let options = ShodhanaOptions::new()
        .with_occupied_signs(occupied)
        .with_graha_signs(graha_signs)
        .with_pinda(true);
    assert_eq!(options.occupied_signs_mask(), 0x0083);
    let options_mask = ShodhanaOptions::new().with_occupied_signs_mask(0x0083);
    assert_eq!(options_mask.occupied_signs(), occupied);
    assert_eq!(
        ShodhanaOptions::new()
            .with_graha_signs(graha_signs)
            .graha_signs(),
        Some(graha_signs)
    );

    let result = shodhana(&source, &options).expect("shodhana");
    assert_eq!(result.source(), &source);
    assert_eq!(result.options(), options);
    assert!(result.checks().valid());
    assert_eq!(
        result.checks().source_totals(),
        [48, 49, 39, 54, 56, 52, 39, 49]
    );
    assert_eq!(
        result.checks().trikona_totals(),
        [15, 22, 21, 15, 17, 28, 24, 25]
    );

    // Ручной расчёт для Солнца:
    // исходно [3,3,3,4,2,5,4,3,5,6,7,3];
    // трикона (Ar/Le/Sg: 3,2,5 → −2; Ta/Vi/Cp: 3,5,6 → −3;
    // Ge/Li/Aq: 3,4,7 → −3; Cn/Sc/Pi: 4,3,3 → −3)
    // → [1,0,0,1,0,2,1,0,3,3,4,0];
    // экадхипати (все пары с нулём кроме Cp/Aq; Cp/Aq оба пусты, различны
    // 3 и 4 → оба 3) → [1,0,0,1,0,2,1,0,3,3,3,0].
    let sun_soav = [1, 0, 0, 1, 0, 2, 1, 0, 3, 3, 4, 0];
    let sun_final = [1, 0, 0, 1, 0, 2, 1, 0, 3, 3, 3, 0];
    assert_eq!(*result.soav(AshtakavargaPlanet::Sun), sun_soav);
    assert_eq!(*result.rav(AshtakavargaPlanet::Sun), sun_soav);
    assert_eq!(*result.ekadhipati(AshtakavargaPlanet::Sun), sun_final);

    // Раши-пинда Солнца вручную: 1*7 + 1*4 + 2*6 + 1*7 + 3*9 + 3*5 + 3*11
    // = 7+4+12+7+27+15+33 = 105. Все 7 планет в Овне, row[Ar]=1 → граха-пинда
    // = 1 * (5+5+8+5+10+7+5) = 45; итого 150.
    let sun_pinda = result
        .pinda(AshtakavargaPlanet::Sun)
        .expect("sun pinda stored");
    assert_eq!(sun_pinda.rasi_pinda(), 105);
    assert_eq!(sun_pinda.graha_pinda(), 45);
    assert_eq!(sun_pinda.total(), 150);
    assert_eq!(
        shodhya_pinda(&result, AshtakavargaPlanet::Sun).unwrap(),
        sun_pinda
    );

    // Все 7 планет: строки совпадают с независимой композицией правил,
    // пинды — с формулой и сохранёнными checks.
    let stored_pindas = *result.pindas().expect("stored pindas");
    assert_eq!(shodhya_pindas(&result).unwrap(), stored_pindas);
    let mut expected_trikona_totals = [0_u16; 8];
    let mut expected_ekadhipati_totals = [0_u16; 8];
    for planet in AshtakavargaPlanet::ALL {
        let source_row = *source.bav(planet);
        let trikona = trikona_shodhana_row(&source_row, TrikonaZeroRule::PreserveIfAnyZero);
        let final_row = ekadhipati_shodhana_row(&trikona, &occupied);
        assert_eq!(*result.soav(planet), trikona, "{}", planet.name());
        assert_eq!(*result.ekadhipati(planet), final_row, "{}", planet.name());
        let index = planet.index();
        expected_trikona_totals[index] = trikona.iter().map(|&v| u16::from(v)).sum();
        expected_ekadhipati_totals[index] = final_row.iter().map(|&v| u16::from(v)).sum();
        for (source_value, final_value) in source_row.iter().zip(final_row.iter()) {
            assert!(final_value <= source_value);
        }
    }
    assert_eq!(result.checks().trikona_totals(), expected_trikona_totals);
    assert_eq!(
        result.checks().ekadhipati_totals(),
        expected_ekadhipati_totals
    );
    for planet in AshtakavargaPlanet::ALL.into_iter().take(7) {
        let row = result.ekadhipati(planet);
        let expected = expected_pinda(row, &graha_signs);
        let pinda = stored_pindas[planet.index()];
        assert_eq!(
            (pinda.rasi_pinda(), pinda.graha_pinda(), pinda.total()),
            expected,
            "{}",
            planet.name()
        );
        assert_eq!(result.shodhya_pinda(planet).unwrap(), pinda);
    }
    assert_eq!(
        result.checks().pinda_totals(),
        Some([
            stored_pindas[0].total(),
            stored_pindas[1].total(),
            stored_pindas[2].total(),
            stored_pindas[3].total(),
            stored_pindas[4].total(),
            stored_pindas[5].total(),
            stored_pindas[6].total(),
        ])
    );

    // Итераторы покрывают 8 целей.
    assert_eq!(result.iter().count(), 8);
    assert_eq!(result.iter_soav().count(), 8);
    let final_from_iter: Vec<_> = result.iter().collect();
    assert_eq!(final_from_iter[0].0, AshtakavargaPlanet::Sun);
    assert_eq!(*final_from_iter[0].1, sun_final);
    assert_eq!(final_from_iter[7].0, AshtakavargaPlanet::Lagna);
}

#[test]
fn shodhana_from_chart_matches_explicit_options_and_disables_stages() {
    let chart = all_in_aries_chart();
    let source = ashtakavarga(&chart).expect("source");
    let options = ShodhanaOptions::new().with_pinda(true);
    let from_chart = shodhana_from_chart(&chart, &source, &options).expect("from chart");
    let with_shodhana =
        ashtakavarga_with_shodhana(&chart, &AshtakavargaOptions::default(), &options)
            .expect("with shodhana");
    assert_eq!(from_chart, with_shodhana);
    assert_eq!(from_chart.source(), &source);
    assert!(from_chart.checks().valid());
    assert_eq!(
        from_chart.options().occupied_signs(),
        occupied_signs_from_chart(&chart, true)
    );
    assert_eq!(
        from_chart.options().graha_signs(),
        Some(graha_signs_from_chart(&chart).unwrap())
    );

    // Узлы не считаются занимающими знаки, если флаг выключен.
    let no_nodes = shodhana_from_chart(
        &chart,
        &source,
        &ShodhanaOptions::new()
            .with_nodes_occupy_signs(false)
            .with_graha_signs(graha_signs_from_chart(&chart).unwrap())
            .with_pinda(true),
    )
    .expect("no nodes");
    assert!(no_nodes.checks().valid());
    assert!(!no_nodes.options().occupied_signs()[1]);
    assert!(from_chart.options().occupied_signs()[1]);

    // Отключение экадхипати: итог равен строке после триконы.
    let trikona_only = shodhana(
        &source,
        &ShodhanaOptions::new().with_ekadhipati_shodhana(false),
    )
    .expect("trikona only");
    assert!(trikona_only.checks().valid());
    assert_eq!(
        *trikona_only.soav(AshtakavargaPlanet::Sun),
        [1, 0, 0, 1, 0, 2, 1, 0, 3, 3, 4, 0]
    );
    assert_eq!(
        trikona_only.ekadhipati(AshtakavargaPlanet::Sun),
        trikona_only.soav(AshtakavargaPlanet::Sun)
    );
    assert!(trikona_only.pindas().is_none());
    assert_eq!(trikona_only.checks().pinda_totals(), None);

    // Отключение триконы: soav совпадает с исходной BAV.
    let ekadhipati_only = shodhana(
        &source,
        &ShodhanaOptions::new()
            .with_trikona_shodhana(false)
            .with_ekadhipati_shodhana(false),
    )
    .expect("no reductions");
    assert!(ekadhipati_only.checks().valid());
    for planet in AshtakavargaPlanet::ALL {
        assert_eq!(
            ekadhipati_only.soav(planet),
            source.bav(planet),
            "{}",
            planet.name()
        );
        assert_eq!(
            ekadhipati_only.ekadhipati(planet),
            source.bav(planet),
            "{}",
            planet.name()
        );
    }
}

#[test]
fn shodhana_options_defaults_and_errors() {
    let options = ShodhanaOptions::default();
    assert_eq!(options, ShodhanaOptions::new());
    assert!(options.trikona_shodhana());
    assert!(options.ekadhipati_shodhana());
    assert!(!options.pinda());
    assert_eq!(
        options.trikona_zero_rule(),
        TrikonaZeroRule::PreserveIfAnyZero
    );
    assert_eq!(options.occupied_signs(), [false; 12]);
    assert_eq!(options.occupied_signs_mask(), 0);
    assert_eq!(options.graha_signs(), None);
    assert!(options.nodes_occupy_signs());

    let configured = options
        .with_trikona_shodhana(false)
        .with_ekadhipati_shodhana(false)
        .with_pinda(true)
        .with_trikona_zero_rule(TrikonaZeroRule::ZeroThirdIfTwoZeros)
        .with_occupied_signs_mask(0x0ABC)
        .with_graha_signs([Sign::Pisces; 7])
        .with_nodes_occupy_signs(false);
    assert!(!configured.trikona_shodhana());
    assert!(!configured.ekadhipati_shodhana());
    assert!(configured.pinda());
    assert_eq!(
        configured.trikona_zero_rule(),
        TrikonaZeroRule::ZeroThirdIfTwoZeros
    );
    assert_eq!(configured.occupied_signs_mask(), 0x0ABC);
    assert_eq!(configured.graha_signs(), Some([Sign::Pisces; 7]));
    assert!(!configured.nodes_occupy_signs());

    let chart = all_in_aries_chart();
    let source = ashtakavarga(&chart).expect("source");

    // Пинда без знаков грах — ошибка.
    let error = shodhana(&source, &ShodhanaOptions::new().with_pinda(true))
        .expect_err("pinda requires signs");
    assert_invalid_field(error, "ashtakavarga_shodhana.options");

    // Пинда для Лагны не определяется.
    let result = shodhana_from_chart(&chart, &source, &ShodhanaOptions::new().with_pinda(true))
        .expect("with pinda");
    let error = result
        .shodhya_pinda(AshtakavargaPlanet::Lagna)
        .expect_err("lagna pinda");
    assert_invalid_field(error, "ashtakavarga_shodhana.pinda");
    assert_eq!(result.pinda(AshtakavargaPlanet::Lagna), None);

    // Без сохранённых знаков грах свободная функция пинды даёт ошибку.
    let no_signs = shodhana(&source, &ShodhanaOptions::new()).expect("no signs");
    let error = shodhya_pinda(&no_signs, AshtakavargaPlanet::Sun).expect_err("no signs pinda");
    assert_invalid_field(error, "ashtakavarga_shodhana.options");

    // Граха-пинда зависит от знаков грах (не только от строки SoAV).
    let signs_aries = [Sign::Aries; 7];
    let mut signs_other = [Sign::Scorpio; 7];
    signs_other[0] = Sign::Sagittarius;
    let pinda_aries = shodhya_pinda(
        &shodhana(
            &source,
            &ShodhanaOptions::new()
                .with_occupied_signs(options.occupied_signs())
                .with_graha_signs(signs_aries),
        )
        .unwrap(),
        AshtakavargaPlanet::Sun,
    )
    .unwrap();
    let pinda_other = shodhya_pinda(
        &shodhana(
            &source,
            &ShodhanaOptions::new()
                .with_occupied_signs(options.occupied_signs())
                .with_graha_signs(signs_other),
        )
        .unwrap(),
        AshtakavargaPlanet::Sun,
    )
    .unwrap();
    assert_eq!(pinda_aries.rasi_pinda(), pinda_other.rasi_pinda());
    assert_eq!(pinda_aries.graha_pinda(), 45);
    // Солнце в Стрельце: 3 бинду * 5 = 15; остальные в Скорпионе (0 бинду).
    assert_eq!(pinda_other.graha_pinda(), 15);
    assert_eq!(pinda_other.total(), pinda_other.rasi_pinda() + 15);

    // Отсутствие 7 планет в карте — ошибка graha_signs_from_chart.
    let partial = VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(3.0),
        &[(ChartPoint::Body(Body::Sun), longitude(3.0))],
        VedicOptions::default(),
    )
    .expect("partial chart");
    let error = graha_signs_from_chart(&partial).expect_err("missing planets");
    assert_invalid_field(error, "ashtakavarga_shodhana.graha_signs");
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use genitura_vedic::{ShodhanaAshtakavarga, ShodhanaChecks, ShodhyaPinda};
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
    }

    fn assert_value_err<T: DeserializeOwned>(value: &Value) {
        let text = serde_json::to_string(value).expect("serialize tampered");
        assert!(
            serde_json::from_str::<T>(&text).is_err(),
            "expected deserialization error for {text}"
        );
    }

    #[test]
    fn shodhana_serde_roundtrip_and_validation() {
        let chart = all_in_aries_chart();
        let source = ashtakavarga(&chart).expect("source");
        let options = ShodhanaOptions::new()
            .with_occupied_signs(occupied_signs_from_chart(&chart, true))
            .with_graha_signs(graha_signs_from_chart(&chart).expect("signs"))
            .with_pinda(true)
            .with_trikona_zero_rule(TrikonaZeroRule::ZeroThirdIfTwoZeros);
        assert_roundtrip(&options);
        assert_roundtrip(&TrikonaZeroRule::PreserveIfAnyZero);
        assert_roundtrip(&TrikonaZeroRule::ZeroThirdIfTwoZeros);
        assert_roundtrip(&source);

        let result = shodhana(&source, &options).expect("shodhana");
        assert_roundtrip(&result);
        assert_roundtrip(&result.checks());
        let pindas = result.pindas().expect("pindas");
        assert_roundtrip(&pindas[0]);
        assert!(serde_json::from_str::<ShodhanaOptions>(r#"{"extra":1}"#).is_err());
        let mut value = serde_json::to_value(options).unwrap();
        value["extra"] = json!(1);
        assert_value_err::<ShodhanaOptions>(&value);

        let base: Value = serde_json::to_value(&result).expect("json");
        assert_eq!(base["schema_version"], 1);

        let mut value = base.clone();
        value["schema_version"] = json!(2);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value["soav"][0][1] = json!(9);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value["ekadhipati"][0][10] = json!(0);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value["pindas"][0]["total"] = json!(1);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value["checks"]["valid"] = json!(false);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value["checks"]["source_totals"][0] = json!(0);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value["extra"] = json!(1);
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        let mut value = base.clone();
        value.as_object_mut().unwrap().remove("pindas");
        assert_value_err::<ShodhanaAshtakavarga>(&value);

        // Отдельные типы: проверка total пинды и флага valid.
        let mut pinda_json = serde_json::to_value(pindas[0]).unwrap();
        pinda_json["total"] = json!(pindas[0].total() + 1);
        assert_value_err::<ShodhyaPinda>(&pinda_json);
        assert!(
            serde_json::from_str::<ShodhyaPinda>(r#"{"rasi_pinda":1,"graha_pinda":2}"#).is_err()
        );

        let mut checks_json = serde_json::to_value(result.checks()).unwrap();
        checks_json["valid"] = json!(false);
        assert_value_err::<ShodhanaChecks>(&checks_json);

        // Неизвестный вариант enum правила нулей.
        assert!(serde_json::from_str::<TrikonaZeroRule>(r#""Bogus""#).is_err());
    }
}

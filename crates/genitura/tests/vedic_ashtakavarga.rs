//! Интеграционные тесты Аштакаварги v0.3 (`docs/conventions/vedic.md` §10).

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::{
    ASHTAKAVARGA_BAV_TOTALS, ASHTAKAVARGA_LAGNA_CONTRIBUTIONS, ASHTAKAVARGA_SAV_TOTAL,
    ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL, AshtakavargaOptions, AshtakavargaPlanet, AshtakavargaTables,
    AshtakavargaTradition, ashtakavarga, ashtakavarga_from_signs, ashtakavarga_with_options,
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

fn all_in_aries_chart() -> VedicChart {
    chart_from_sign_map(
        Sign::Aries,
        &[
            (Graha::Sun, Sign::Aries),
            (Graha::Moon, Sign::Aries),
            (Graha::Mars, Sign::Aries),
            (Graha::Mercury, Sign::Aries),
            (Graha::Jupiter, Sign::Aries),
            (Graha::Venus, Sign::Aries),
            (Graha::Saturn, Sign::Aries),
            (Graha::Rahu, Sign::Taurus),
            (Graha::Ketu, Sign::Scorpio),
        ],
    )
}

fn base_planet_signs(offset: u8) -> Vec<(Graha, Sign)> {
    let signs = [
        Sign::Aries,
        Sign::Taurus,
        Sign::Gemini,
        Sign::Cancer,
        Sign::Leo,
        Sign::Virgo,
        Sign::Libra,
        Sign::Scorpio,
        Sign::Sagittarius,
        Sign::Capricorn,
        Sign::Aquarius,
        Sign::Pisces,
    ];
    [
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
        Graha::Rahu,
        Graha::Ketu,
    ]
    .into_iter()
    .enumerate()
    .map(|(index, graha)| {
        let sign = signs[(index + usize::from(offset)) % 12];
        (graha, sign)
    })
    .collect()
}

#[test]
fn parashara_table_checksums_and_row_sums() {
    let tables = AshtakavargaTables::parashara_bphs();
    assert_eq!(tables.tradition(), AshtakavargaTradition::ParasharaBphs);
    let masks = tables.masks();
    let expected_row_sums: [[u16; 8]; 8] = [
        [8, 4, 8, 7, 4, 3, 8, 6], // Sun
        [6, 7, 6, 8, 7, 7, 4, 4], // Moon
        [5, 3, 7, 4, 4, 4, 7, 5], // Mars
        [5, 6, 8, 8, 4, 8, 8, 7], // Mercury
        [9, 5, 7, 8, 8, 6, 4, 9], // Jupiter
        [3, 9, 6, 5, 5, 9, 7, 8], // Venus
        [7, 3, 6, 6, 4, 3, 4, 6], // Saturn
        [6, 5, 5, 7, 9, 7, 6, 4], // Lagna
    ];
    for target in 0..8_usize {
        let mut target_total = 0_u16;
        for contributor in 0..8_usize {
            let mask = masks[target][contributor];
            assert_eq!(mask & !0x0FFF, 0);
            let row_sum = u16::from(mask.count_ones() as u8);
            assert_eq!(
                row_sum,
                expected_row_sums[target][contributor],
                "{} / {}",
                AshtakavargaPlanet::ALL[target].name(),
                AshtakavargaPlanet::ALL[contributor].name()
            );
            target_total += row_sum;
        }
        assert_eq!(target_total, ASHTAKAVARGA_BAV_TOTALS[target]);
    }
    // Несколько контрольных строк из §10.2.
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Sun, AshtakavargaPlanet::Sun),
        0x7CB
    );
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Moon, AshtakavargaPlanet::Lagna),
        0x624
    );
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Jupiter, AshtakavargaPlanet::Sun),
        0x7CF
    );
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Venus, AshtakavargaPlanet::Moon),
        0xD9F
    );
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Saturn, AshtakavargaPlanet::Mars),
        0xE34
    );
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Lagna, AshtakavargaPlanet::Venus),
        0x19F
    );
    assert_eq!(
        tables.mask(AshtakavargaPlanet::Lagna, AshtakavargaPlanet::Lagna),
        0x624
    );
}

#[test]
fn parashara_all_contributors_in_aries_matches_documented_tables() {
    let chart = all_in_aries_chart();
    let av = ashtakavarga(&chart).expect("ashtakavarga");
    assert_eq!(av.tradition(), AshtakavargaTradition::ParasharaBphs);
    assert_eq!(av.options(), AshtakavargaOptions::default());
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Sun),
        [3, 3, 3, 4, 2, 5, 4, 3, 5, 6, 7, 3]
    );
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Moon),
        [3, 2, 7, 3, 4, 5, 5, 3, 2, 7, 8, 0]
    );
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Mars),
        [3, 1, 4, 2, 2, 6, 2, 3, 1, 5, 8, 2]
    );
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Mercury),
        [5, 5, 2, 5, 3, 5, 2, 6, 5, 5, 8, 3]
    );
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Jupiter),
        [5, 7, 3, 5, 5, 4, 5, 3, 5, 6, 7, 1]
    );
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Venus),
        [3, 3, 6, 5, 6, 2, 0, 6, 7, 3, 8, 3]
    );
    assert_eq!(
        *av.bav(AshtakavargaPlanet::Saturn),
        [2, 1, 4, 2, 3, 7, 1, 2, 1, 4, 8, 4]
    );
    assert_eq!(*av.lagna_bav(), [5, 3, 6, 5, 2, 7, 1, 2, 2, 7, 7, 2]);
    assert_eq!(av.bav(AshtakavargaPlanet::Lagna), av.lagna_bav());
    assert_eq!(
        av.bav_for_graha(Graha::Moon),
        Some(av.bav(AshtakavargaPlanet::Moon))
    );
    assert_eq!(av.bav_for_graha(Graha::Rahu), None);
    assert_eq!(av.bindus(AshtakavargaPlanet::Sun, Sign::Aries), 3);
    assert_eq!(av.bindus(AshtakavargaPlanet::Lagna, Sign::Aries), 5);
    assert_eq!(av.sav_bindus(Sign::Aries), 3 + 3 + 3 + 5 + 5 + 3 + 2);
    assert_eq!(av.sav_bindus(Sign::Aries), 24);

    // SAV = сумма семи BAV, без BAV Лагны; суммы инвариантны.
    for sign in 0..12_usize {
        let sum: u16 = (0..7_usize)
            .map(|target| u16::from(av.bav(AshtakavargaPlanet::ALL[target])[sign]))
            .sum();
        assert_eq!(av.sav()[sign], sum);
    }
    let checks = av.checks();
    assert!(checks.valid());
    assert_eq!(checks.bav_totals(), ASHTAKAVARGA_BAV_TOTALS);
    assert_eq!(checks.sav_total(), ASHTAKAVARGA_SAV_TOTAL);
    assert_eq!(checks.sav_without_lagna_total(), ASHTAKAVARGA_SAV_TOTAL);
    assert_eq!(checks.expected_sav_total(), ASHTAKAVARGA_SAV_TOTAL);
    assert_eq!(
        checks.lagna_contributor_bindus(),
        ASHTAKAVARGA_LAGNA_CONTRIBUTIONS
    );
    assert_eq!(av.sav().iter().copied().sum::<u16>(), 337);

    // PAV согласован с BAV: для каждого знака сумма PAV по 8 вкладчикам
    // равна BAV цели.
    for target in AshtakavargaPlanet::ALL {
        for contributor in AshtakavargaPlanet::ALL {
            for sign in 0..12_usize {
                let sign_value = match sign {
                    0 => Sign::Aries,
                    1 => Sign::Taurus,
                    2 => Sign::Gemini,
                    3 => Sign::Cancer,
                    4 => Sign::Leo,
                    5 => Sign::Virgo,
                    6 => Sign::Libra,
                    7 => Sign::Scorpio,
                    8 => Sign::Sagittarius,
                    9 => Sign::Capricorn,
                    10 => Sign::Aquarius,
                    _ => Sign::Pisces,
                };
                let bit = av.pav_bit(target, contributor, sign_value);
                assert_eq!(bit, av.pav(target, contributor)[sign]);
            }
        }
    }
    // Для каждого знака PAV суммируется в BAV.
    for target_index in 0..8_usize {
        for sign in 0..12_usize {
            let sum: u8 = (0..8_usize)
                .map(|contributor| av.pav_all()[target_index][contributor][sign])
                .sum();
            assert_eq!(sum, av.bav(AshtakavargaPlanet::ALL[target_index])[sign]);
        }
    }
}

#[test]
fn bav_sums_are_invariant_and_relative_houses_work() {
    let mut previous: Option<[u16; 8]> = None;
    for offset in 0..12_u8 {
        let chart = chart_from_sign_map(Sign::Aries, &base_planet_signs(offset));
        let av = ashtakavarga(&chart).expect("av");
        let checks = av.checks();
        assert!(checks.valid(), "offset {offset}: {checks:?}");
        assert_eq!(checks.bav_totals(), ASHTAKAVARGA_BAV_TOTALS);
        assert_eq!(checks.sav_total(), 337);
        if let Some(expected) = previous {
            assert_eq!(checks.bav_totals(), expected);
        }
        previous = Some(checks.bav_totals());
        assert_eq!(
            av.sav().iter().copied().sum::<u16>(),
            ASHTAKAVARGA_SAV_TOTAL
        );
        assert_eq!(
            av.lagna_bav().iter().map(|v| u16::from(*v)).sum::<u16>(),
            49
        );
    }

    // Ручная проверка конкретных клеток: Лагна Овен, Солнце в Овне,
    // Луна в Тельце, Марс в Близнецах, Меркурий в Раке, Юпитер во Льве,
    // Венера в Деве, Сатурн в Весах.
    let signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mars, Sign::Gemini),
        (Graha::Mercury, Sign::Cancer),
        (Graha::Jupiter, Sign::Leo),
        (Graha::Venus, Sign::Virgo),
        (Graha::Saturn, Sign::Libra),
        (Graha::Rahu, Sign::Scorpio),
        (Graha::Ketu, Sign::Taurus),
    ];
    let chart = chart_from_sign_map(Sign::Aries, &signs);
    let av = ashtakavarga(&chart).expect("av");
    // BAV Солнца в Овне: вкладчики Sun (Ar, 1-й дом: 1), Moon (Ta, 12-й: 0),
    // Mars (Ge, 11-й: 1), Mercury (Cn, 10-й: 1), Jupiter (Le, 9-й: 1),
    // Venus (Vi, 8-й: 0), Saturn (Li, 7-й: 1), Lagna (Ar, 1-й: 0) = 5.
    assert_eq!(av.bindus(AshtakavargaPlanet::Sun, Sign::Aries), 5);
    // BAV Солнца в Весах: Sun(Li,7:1), Moon(Li,6:0), Mars(Li,5:0),
    // Mercury(Li,4:1), Jupiter(Li,3:0), Venus(Li,2:0), Saturn(Li,1:1),
    // Lagna(Li,7:0) = 3.
    assert_eq!(av.bindus(AshtakavargaPlanet::Sun, Sign::Libra), 3);
    // BAV Лагны в Овне: Moon(Ta,12:1), Mars(Ge,11:1), Mercury(Cn,10:1),
    // Jupiter(Le,9:1), Venus(Vi,8:1), остальные 0 => 5.
    assert_eq!(av.bindus(AshtakavargaPlanet::Lagna, Sign::Aries), 5);
}

#[test]
fn varahamihira_tradition_differs_in_four_rows_with_same_checksums() {
    let parashara = AshtakavargaTables::parashara_bphs();
    let varahamihira = AshtakavargaTables::varahamihira_brihat_jataka();
    assert_eq!(
        varahamihira.tradition(),
        AshtakavargaTradition::VarahamihiraBrihatJataka
    );
    let mut differences = Vec::new();
    for target in 0..8_usize {
        for contributor in 0..8_usize {
            if parashara.masks()[target][contributor] != varahamihira.masks()[target][contributor] {
                differences.push((target, contributor));
            }
        }
    }
    let expected_pairs = [
        (
            AshtakavargaPlanet::Moon.index(),
            AshtakavargaPlanet::Moon.index(),
        ),
        (
            AshtakavargaPlanet::Moon.index(),
            AshtakavargaPlanet::Mars.index(),
        ),
        (
            AshtakavargaPlanet::Moon.index(),
            AshtakavargaPlanet::Jupiter.index(),
        ),
        (
            AshtakavargaPlanet::Venus.index(),
            AshtakavargaPlanet::Mars.index(),
        ),
    ];
    assert_eq!(differences, expected_pairs);

    let chart = all_in_aries_chart();
    let av_p = ashtakavarga(&chart).expect("parashara");
    let options =
        AshtakavargaOptions::new().with_tradition(AshtakavargaTradition::VarahamihiraBrihatJataka);
    let av_v = ashtakavarga_with_options(&chart, &options).expect("varahamihira");
    assert_eq!(
        av_v.tradition(),
        AshtakavargaTradition::VarahamihiraBrihatJataka
    );
    assert_eq!(av_v.checks().bav_totals(), ASHTAKAVARGA_BAV_TOTALS);
    assert_eq!(av_v.checks().sav_total(), 337);
    // Moon/Jupiter: дом 2 (Taurus) -> дом 12 (Pisces) для цели Moon.
    assert_eq!(av_p.bindus(AshtakavargaPlanet::Moon, Sign::Pisces), 0);
    assert_eq!(av_v.bindus(AshtakavargaPlanet::Moon, Sign::Pisces), 1);
    assert_eq!(av_p.bindus(AshtakavargaPlanet::Moon, Sign::Taurus), 2);
    assert_eq!(av_v.bindus(AshtakavargaPlanet::Moon, Sign::Taurus), 1);
    // Venus/Mars: дом 4 (Cancer) -> дом 5 (Leo) для цели Venus.
    assert_eq!(av_p.bindus(AshtakavargaPlanet::Venus, Sign::Cancer), 5);
    assert_eq!(av_v.bindus(AshtakavargaPlanet::Venus, Sign::Cancer), 4);
    assert_eq!(av_p.bindus(AshtakavargaPlanet::Venus, Sign::Leo), 6);
    assert_eq!(av_v.bindus(AshtakavargaPlanet::Venus, Sign::Leo), 7);
    // SAВ меняется по знакам, но сумма остаётся 337.
    assert_ne!(av_p.sav(), av_v.sav());
    assert_eq!(av_v.sav().iter().copied().sum::<u16>(), 337);
}

#[test]
fn lagna_bav_in_sav_flag_and_custom_tables() {
    let chart = all_in_aries_chart();
    let options = AshtakavargaOptions::new().with_lagna_bav_in_sav(true);
    let av = ashtakavarga_with_options(&chart, &options).expect("with lagna");
    assert_eq!(av.checks().sav_total(), ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL);
    assert_eq!(av.checks().sav_without_lagna_total(), 337);
    assert_eq!(
        av.checks().expected_sav_total(),
        ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL
    );
    assert!(av.checks().valid());
    for sign in 0..12_usize {
        let planet_sum: u16 = (0..7_usize)
            .map(|target| u16::from(av.bav(AshtakavargaPlanet::ALL[target])[sign]))
            .sum();
        assert_eq!(av.sav()[sign], planet_sum + u16::from(av.lagna_bav()[sign]));
    }

    // Пользовательские таблицы: валидация и метка Custom.
    let mut masks = *AshtakavargaTables::parashara_bphs().masks();
    let custom = AshtakavargaTables::new(masks, AshtakavargaTradition::Custom).expect("custom");
    assert_eq!(custom.tradition(), AshtakavargaTradition::Custom);
    let custom_options = AshtakavargaOptions::new().with_tables(custom);
    let av_custom = ashtakavarga_with_options(&chart, &custom_options).expect("custom av");
    assert_eq!(av_custom.tradition(), AshtakavargaTradition::Custom);
    masks[0][0] ^= 1 << 11;
    let error = AshtakavargaTables::new(masks, AshtakavargaTradition::Custom)
        .expect_err("checksum mismatch");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.tables",
            ..
        })
    ));
    masks[0][0] = 0xFFFF;
    let error =
        AshtakavargaTables::new(masks, AshtakavargaTradition::Custom).expect_err("too many bits");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.tables",
            ..
        })
    ));

    let labels = AshtakavargaOptions::new().with_tradition(AshtakavargaTradition::Custom);
    assert_eq!(labels.tradition(), AshtakavargaTradition::Custom);
    assert_eq!(
        labels.tables().masks(),
        AshtakavargaTables::parashara_bphs().masks()
    );
}

#[test]
fn missing_and_duplicate_planets_are_errors() {
    let chart = chart_from_sign_map(
        Sign::Aries,
        &[(Graha::Moon, Sign::Aries), (Graha::Rahu, Sign::Scorpio)],
    );
    let error = ashtakavarga(&chart).expect_err("missing planets");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.graha_signs",
            ..
        })
    ));

    let signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mars, Sign::Gemini),
        (Graha::Mercury, Sign::Cancer),
        (Graha::Jupiter, Sign::Leo),
        (Graha::Venus, Sign::Virgo),
        (Graha::Saturn, Sign::Libra),
        (Graha::Rahu, Sign::Scorpio),
        (Graha::Ketu, Sign::Pisces),
    ];
    let av = ashtakavarga_from_signs(Sign::Aries, &signs, &AshtakavargaOptions::default())
        .expect("from signs");
    assert!(av.checks().valid());

    let mut duplicate = signs.to_vec();
    duplicate.push((Graha::Sun, Sign::Pisces));
    let error = ashtakavarga_from_signs(Sign::Aries, &duplicate, &AshtakavargaOptions::default())
        .expect_err("duplicate");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.graha_signs",
            ..
        })
    ));
    let error = ashtakavarga_from_signs(Sign::Aries, &signs[..3], &AshtakavargaOptions::default())
        .expect_err("missing");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "ashtakavarga.graha_signs",
            ..
        })
    ));
    let _ = AshtakavargaPlanet::Sun.name();
    assert!(AshtakavargaPlanet::Lagna.is_lagna());
    assert_eq!(AshtakavargaPlanet::from_graha(Graha::Rahu), None);
    assert_eq!(
        AshtakavargaPlanet::from_graha(Graha::Mars),
        Some(AshtakavargaPlanet::Mars)
    );
    assert_eq!(AshtakavargaPlanet::Mars.as_graha(), Some(Graha::Mars));
}

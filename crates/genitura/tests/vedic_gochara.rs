//! Интеграционные тесты гочары v0.3 (`docs/conventions/vedic.md` §9).

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::{
    AshtakavargaPlanet, GocharaOptions, GocharaReference, NodeGocharaScheme, VedhaReference,
    ashtakavarga, gochara, gochara_with_ashtakavarga,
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

const SIGNS: [Sign; 12] = [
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

fn chart_from_signs(lagna: Sign, signs: &[(Graha, Sign)]) -> VedicChart {
    let placements: Vec<(ChartPoint, EclipticLongitude)> = signs
        .iter()
        .map(|&(graha, sign)| {
            (
                point_for(graha),
                longitude(f64::from(u8::from(sign)) * 30.0 + 5.0),
            )
        })
        .collect();
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(f64::from(u8::from(lagna)) * 30.0 + 5.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

fn full_transit(assignments: &[(Graha, Sign)]) -> VedicChart {
    let mut signs: Vec<(Graha, Sign)> = Graha::ALL
        .into_iter()
        .map(|graha| (graha, Sign::Taurus))
        .collect();
    for &(graha, sign) in assignments {
        for item in &mut signs {
            if item.0 == graha {
                item.1 = sign;
            }
        }
    }
    chart_from_signs(Sign::Aries, &signs)
}

fn natal_moon_aries() -> VedicChart {
    chart_from_signs(Sign::Gemini, &[(Graha::Moon, Sign::Aries)])
}

const SUN_FAV: [u8; 4] = [3, 6, 10, 11];
const MOON_FAV: [u8; 6] = [1, 3, 6, 7, 10, 11];
const MARS_FAV: [u8; 3] = [3, 6, 11];
const MERCURY_FAV: [u8; 6] = [2, 4, 6, 8, 10, 11];
const JUPITER_FAV: [u8; 5] = [2, 5, 7, 9, 11];
const VENUS_FAV: [u8; 9] = [1, 2, 3, 4, 5, 8, 9, 11, 12];
const SATURN_FAV: [u8; 3] = [3, 6, 11];

fn favourites(graha: Graha) -> &'static [u8] {
    match graha {
        Graha::Sun => &SUN_FAV,
        Graha::Moon => &MOON_FAV,
        Graha::Mars => &MARS_FAV,
        Graha::Mercury => &MERCURY_FAV,
        Graha::Jupiter => &JUPITER_FAV,
        Graha::Venus => &VENUS_FAV,
        Graha::Saturn => &SATURN_FAV,
        _ => &SATURN_FAV,
    }
}

#[test]
fn default_options_match_documented_school_choices() {
    let options = GocharaOptions::default();
    assert_eq!(options.reference(), GocharaReference::Moon);
    assert_eq!(options.node_scheme(), NodeGocharaScheme::SaturnMarsLike);
    assert!(options.vedha());
    assert!(options.exceptions());
    assert!(!options.include_viparita_vedha());
    assert_eq!(options.vedha_reference(), VedhaReference::NatalMoon);
    let _ = GocharaOptions::new()
        .with_reference(GocharaReference::Both)
        .with_node_scheme(NodeGocharaScheme::SunLike)
        .with_vedha(false)
        .with_exceptions(false)
        .with_viparita_vedha(true)
        .with_vedha_reference(VedhaReference::TransitingPlanetSign);
}

#[test]
fn all_planets_and_houses_from_moon() {
    let natal = natal_moon_aries();
    let options = GocharaOptions::new().with_vedha(false);
    for graha in [
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
    ] {
        for house in 1..=12_u8 {
            let transit_sign = SIGNS[usize::from(house - 1)];
            let transit = full_transit(&[(graha, transit_sign)]);
            let result = gochara(&transit, &natal, &options).expect("gochara");
            assert_eq!(result.natal_moon_sign(), Sign::Aries);
            assert_eq!(result.natal_lagna_sign(), Sign::Gemini);
            assert_eq!(result.transits().len(), 9);
            let entry = result.get(graha).expect("entry");
            assert_eq!(entry.graha(), graha);
            assert_eq!(entry.transit_sign(), transit_sign);
            assert_eq!(entry.house_from_moon().get(), house);
            assert_eq!(entry.house_from_lagna(), None);
            let expected = favourites(graha).contains(&house);
            assert_eq!(
                entry.in_favourable_house(),
                expected,
                "{graha:?} in house {house}"
            );
            assert_eq!(entry.favourable(), expected);
            assert_eq!(entry.is_favourable(), expected);
            assert!(entry.vedha().is_empty());
            assert!(!entry.is_vedha());
            assert!(entry.viparita_vedha().is_none());
            assert!(entry.bindus().is_none());
            assert!(entry.sav_bindus().is_none());
        }
    }
    // Явные контрольные точки таблицы §9.1:
    // Mercury благоприятен в 10-м (часто пропускают); Venus — все кроме 6,7,10.
    for (graha, house, expected) in [
        (Graha::Mercury, 10_u8, true),
        (Graha::Mercury, 2, true),
        (Graha::Mercury, 12, false),
        (Graha::Venus, 12, true),
        (Graha::Venus, 6, false),
        (Graha::Venus, 7, false),
        (Graha::Venus, 10, false),
        (Graha::Jupiter, 7, true),
        (Graha::Sun, 5, false),
    ] {
        let transit = full_transit(&[(graha, SIGNS[usize::from(house - 1)])]);
        let result = gochara(&transit, &natal, &options).expect("gochara");
        assert_eq!(
            result.get(graha).unwrap().in_favourable_house(),
            expected,
            "{graha:?} house {house}"
        );
    }
}

#[test]
fn node_schemes_and_entries() {
    let natal = natal_moon_aries();
    for (scheme, expected_len) in [
        (NodeGocharaScheme::SaturnMarsLike, 9),
        (NodeGocharaScheme::SunLike, 9),
        (NodeGocharaScheme::None, 7),
    ] {
        let transit = full_transit(&[(Graha::Rahu, Sign::Gemini), (Graha::Ketu, Sign::Gemini)]);
        let options = GocharaOptions::new()
            .with_node_scheme(scheme)
            .with_vedha(false);
        let result = gochara(&transit, &natal, &options).expect("gochara");
        assert_eq!(result.transits().len(), expected_len);
        if scheme == NodeGocharaScheme::None {
            assert!(result.get(Graha::Rahu).is_none());
            assert!(result.get(Graha::Ketu).is_none());
            continue;
        }
        // Rahu/Ketu в Близнецах = 3-й дом от Овна: благоприятен в обеих схемах.
        assert!(result.get(Graha::Rahu).unwrap().in_favourable_house());
        assert!(result.get(Graha::Ketu).unwrap().in_favourable_house());
    }

    // 10-й дом (Козерог): SunLike благоприятен, SaturnMarsLike нет.
    let transit = full_transit(&[(Graha::Rahu, Sign::Capricorn)]);
    let saturn_like = gochara(
        &transit,
        &natal,
        &GocharaOptions::new()
            .with_node_scheme(NodeGocharaScheme::SaturnMarsLike)
            .with_vedha(false),
    )
    .expect("saturn-like");
    assert!(!saturn_like.get(Graha::Rahu).unwrap().in_favourable_house());
    let sun_like = gochara(
        &transit,
        &natal,
        &GocharaOptions::new()
            .with_node_scheme(NodeGocharaScheme::SunLike)
            .with_vedha(false),
    )
    .expect("sun-like");
    assert!(sun_like.get(Graha::Rahu).unwrap().in_favourable_house());
}

#[test]
fn vedha_pairs_exceptions_and_multiple_blockers() {
    let natal = natal_moon_aries();
    // Mars (3-й дом, благоприятен) в Близнецах; Venus и Moon в Рыбах (12-й
    // дом, ведха-партнёр для дома 3) — оба блокируют Mars.
    let transit = full_transit(&[
        (Graha::Mars, Sign::Gemini),
        (Graha::Venus, Sign::Pisces),
        (Graha::Moon, Sign::Pisces),
        (Graha::Sun, Sign::Taurus),
        (Graha::Mercury, Sign::Taurus),
        (Graha::Jupiter, Sign::Taurus),
        (Graha::Saturn, Sign::Taurus),
        (Graha::Rahu, Sign::Taurus),
        (Graha::Ketu, Sign::Taurus),
    ]);
    let result = gochara(&transit, &natal, &GocharaOptions::new()).expect("gochara");
    let mars = result.get(Graha::Mars).unwrap();
    assert!(mars.in_favourable_house());
    assert!(!mars.favourable());
    assert!(mars.is_vedha());
    assert_eq!(mars.vedha().len(), 2);
    let blockers: Vec<Graha> = mars.vedha_planets();
    assert!(blockers.contains(&Graha::Venus));
    assert!(blockers.contains(&Graha::Moon));
    for cause in mars.vedha() {
        assert_eq!(cause.house().get(), 12);
        assert_eq!(cause.reference(), GocharaReference::Moon);
    }

    // Исключение Sun↔Saturn: Сатурн в 9-м не блокирует Солнце в 3-м.
    let transit = full_transit(&[
        (Graha::Sun, Sign::Gemini),
        (Graha::Saturn, Sign::Sagittarius),
    ]);
    let with_exceptions = gochara(&transit, &natal, &GocharaOptions::new()).expect("gochara");
    let sun = with_exceptions.get(Graha::Sun).unwrap();
    assert!(sun.in_favourable_house());
    assert!(!sun.is_vedha());
    assert!(sun.favourable());
    // Без исключений тот же транзит блокируется Сатурном.
    let without_exceptions = gochara(
        &transit,
        &natal,
        &GocharaOptions::new().with_exceptions(false),
    )
    .expect("gochara");
    let sun = without_exceptions.get(Graha::Sun).unwrap();
    assert!(sun.is_vedha());
    assert_eq!(sun.vedha()[0].by(), Graha::Saturn);
    assert!(!sun.favourable());

    // Исключение Moon↔Mercury: Меркурий в 5-м не блокирует Луну в 1-м.
    let transit = full_transit(&[(Graha::Moon, Sign::Aries), (Graha::Mercury, Sign::Leo)]);
    let result = gochara(&transit, &natal, &GocharaOptions::new()).expect("gochara");
    let moon = result.get(Graha::Moon).unwrap();
    assert!(moon.in_favourable_house());
    assert!(!moon.is_vedha());
    let result = gochara(
        &transit,
        &natal,
        &GocharaOptions::new().with_exceptions(false),
    )
    .expect("gochara");
    let moon = result.get(Graha::Moon).unwrap();
    assert!(moon.is_vedha());
    assert_eq!(moon.vedha()[0].by(), Graha::Mercury);

    // Ведха отключается опцией.
    let transit = full_transit(&[(Graha::Mars, Sign::Gemini), (Graha::Venus, Sign::Pisces)]);
    let result =
        gochara(&transit, &natal, &GocharaOptions::new().with_vedha(false)).expect("no vedha");
    let mars = result.get(Graha::Mars).unwrap();
    assert!(mars.favourable());
    assert!(mars.vedha().is_empty());
}

#[test]
fn viparita_vedha_neutralizes_negative_transit() {
    let natal = natal_moon_aries();
    // Saturn в 12-м (неблагоприятно), Jupiter в 3-м (благоприятный партнёр).
    let transit = full_transit(&[
        (Graha::Saturn, Sign::Pisces),
        (Graha::Jupiter, Sign::Gemini),
        (Graha::Sun, Sign::Taurus),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mars, Sign::Taurus),
        (Graha::Mercury, Sign::Taurus),
        (Graha::Venus, Sign::Taurus),
        (Graha::Rahu, Sign::Taurus),
        (Graha::Ketu, Sign::Taurus),
    ]);
    let off = gochara(&transit, &natal, &GocharaOptions::new()).expect("off");
    let saturn = off.get(Graha::Saturn).unwrap();
    assert!(!saturn.in_favourable_house());
    assert!(saturn.viparita_vedha().is_none());
    assert!(!saturn.favourable());

    let on = gochara(
        &transit,
        &natal,
        &GocharaOptions::new().with_viparita_vedha(true),
    )
    .expect("on");
    let saturn = on.get(Graha::Saturn).unwrap();
    assert!(!saturn.in_favourable_house());
    assert!(saturn.is_viparita());
    assert!(saturn.favourable());
    let cause = saturn.viparita_vedha().unwrap();
    assert_eq!(cause.by(), Graha::Jupiter);
    assert_eq!(cause.house().get(), 3);
    assert_eq!(cause.target_house().get(), 12);
    assert_eq!(saturn.prativedha(), saturn.viparita_vedha());

    // Исключение Sun↔Saturn: Солнце в 3-м не даёт випарита-ведху Сатурну.
    let transit_sun = full_transit(&[(Graha::Saturn, Sign::Pisces), (Graha::Sun, Sign::Gemini)]);
    let result = gochara(
        &transit_sun,
        &natal,
        &GocharaOptions::new().with_viparita_vedha(true),
    )
    .expect("sun exception");
    let saturn = result.get(Graha::Saturn).unwrap();
    assert!(saturn.viparita_vedha().is_none());
    assert!(!saturn.favourable());
}

#[test]
fn forward_house_counting_and_lagna_reference() {
    // Натальная Луна в Рыбах, Лагна в Водолее.
    let natal = chart_from_signs(
        Sign::Aquarius,
        &[
            (Graha::Moon, Sign::Pisces),
            (Graha::Sun, Sign::Aries),
            (Graha::Mercury, Sign::Aries),
            (Graha::Venus, Sign::Aries),
            (Graha::Mars, Sign::Aries),
            (Graha::Jupiter, Sign::Aries),
            (Graha::Saturn, Sign::Aries),
            (Graha::Rahu, Sign::Taurus),
            (Graha::Ketu, Sign::Scorpio),
        ],
    );
    // Марс в Овне: от Луны (Рыбы) это 2-й дом (неблагоприятен),
    // от Лагны (Водолей) — 3-й дом (благоприятен).
    let transit = full_transit(&[(Graha::Mars, Sign::Aries)]);
    let moon_only =
        gochara(&transit, &natal, &GocharaOptions::new().with_vedha(false)).expect("moon");
    let entry = moon_only.get(Graha::Mars).unwrap();
    assert_eq!(entry.house_from_moon().get(), 2);
    assert_eq!(entry.house_from_lagna(), None);
    assert!(!entry.in_favourable_house());
    assert!(!entry.favourable());

    let lagna_only = gochara(
        &transit,
        &natal,
        &GocharaOptions::new()
            .with_reference(GocharaReference::Lagna)
            .with_vedha(false),
    )
    .expect("lagna");
    let entry = lagna_only.get(Graha::Mars).unwrap();
    assert_eq!(entry.house_from_moon().get(), 2);
    assert_eq!(entry.house_from_lagna().map(HouseNumber::get), Some(3));
    assert!(entry.in_favourable_house());
    assert!(entry.favourable());

    let both = gochara(
        &transit,
        &natal,
        &GocharaOptions::new()
            .with_reference(GocharaReference::Both)
            .with_vedha(false),
    )
    .expect("both");
    let entry = both.get(Graha::Mars).unwrap();
    assert_eq!(entry.house_from_moon().get(), 2);
    assert_eq!(entry.house_from_lagna().map(HouseNumber::get), Some(3));
    assert!(!entry.in_favourable_house());
    assert!(!entry.favourable());
}

#[test]
fn bindus_from_ashtakavarga_and_errors() {
    let natal = chart_from_signs(
        Sign::Aries,
        &[
            (Graha::Sun, Sign::Aries),
            (Graha::Moon, Sign::Taurus),
            (Graha::Mars, Sign::Gemini),
            (Graha::Mercury, Sign::Cancer),
            (Graha::Jupiter, Sign::Leo),
            (Graha::Venus, Sign::Virgo),
            (Graha::Saturn, Sign::Libra),
            (Graha::Rahu, Sign::Scorpio),
            (Graha::Ketu, Sign::Pisces),
        ],
    );
    let av = ashtakavarga(&natal).expect("av");
    let transit = full_transit(&[
        (Graha::Sun, Sign::Leo),
        (Graha::Mars, Sign::Scorpio),
        (Graha::Moon, Sign::Aries),
    ]);
    let options = GocharaOptions::new().with_vedha(false);
    let plain = gochara(&transit, &natal, &options).expect("plain");
    assert!(plain.get(Graha::Sun).unwrap().bindus().is_none());
    let with_av = gochara_with_ashtakavarga(&transit, &natal, &options, &av).expect("with av");
    let sun = with_av.get(Graha::Sun).unwrap();
    assert_eq!(
        sun.bindus(),
        Some(av.bindus(AshtakavargaPlanet::Sun, Sign::Leo))
    );
    assert_eq!(sun.sav_bindus(), Some(av.sav_bindus(Sign::Leo)));
    let mars = with_av.get(Graha::Mars).unwrap();
    assert_eq!(
        mars.bindus(),
        Some(av.bindus(AshtakavargaPlanet::Mars, Sign::Scorpio))
    );
    let rahu = with_av.get(Graha::Rahu).expect("node entry");
    assert_eq!(rahu.bindus(), None);
    assert_eq!(rahu.sav_bindus(), Some(av.sav_bindus(Sign::Taurus)));

    // Ошибки: нет натальной Луны / нет транзитной грахи.
    let no_moon = chart_from_signs(Sign::Aries, &[(Graha::Sun, Sign::Aries)]);
    let error = gochara(&transit, &no_moon, &options).expect_err("no natal moon");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "gochara.natal",
            ..
        })
    ));
    let incomplete = chart_from_signs(Sign::Aries, &[(Graha::Sun, Sign::Aries)]);
    let error = gochara(&incomplete, &natal, &options).expect_err("no transit planets");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "gochara.transit",
            ..
        })
    ));
    // При node_scheme = None узлы в транзитной карте не нужны.
    let no_nodes = chart_from_signs(
        Sign::Aries,
        &[
            (Graha::Sun, Sign::Aries),
            (Graha::Moon, Sign::Aries),
            (Graha::Mars, Sign::Aries),
            (Graha::Mercury, Sign::Aries),
            (Graha::Jupiter, Sign::Aries),
            (Graha::Venus, Sign::Aries),
            (Graha::Saturn, Sign::Aries),
        ],
    );
    let result = gochara(
        &no_nodes,
        &natal,
        &GocharaOptions::new().with_node_scheme(NodeGocharaScheme::None),
    )
    .expect("no nodes needed");
    assert_eq!(result.transits().len(), 7);
}

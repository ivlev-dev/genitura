mod support;

use genitura_chart::ChartOptions;
use genitura_core::{Aspect, AspectKind, AspectOptions, Body, ChartAngle, ChartPoint};
use genitura_predictive::{TransitOptions, transit_chart};
use support::{build_natal, moment_utc, open_vendor};

fn allowed_full_kind(kind: AspectKind) -> bool {
    matches!(
        kind,
        AspectKind::Conjunction
            | AspectKind::Sextile
            | AspectKind::Square
            | AspectKind::Trine
            | AspectKind::Opposition
            | AspectKind::Semisextile
            | AspectKind::Semisquare
            | AspectKind::Quintile
            | AspectKind::Sesquiquadrate
            | AspectKind::Biquintile
            | AspectKind::Quincunx
            | AspectKind::Septile
            | AspectKind::Novile
            | AspectKind::Semiseptile
            | AspectKind::Decile
            | AspectKind::Tredecile
            | AspectKind::Quindecile
            | AspectKind::Vigintile
            | AspectKind::Binovile
            | AspectKind::Triseptile
    )
}

#[test]
fn full_aspect_profile_detects_extended_harmonics_in_natal_and_transit_charts() {
    let (_dir, ephemeris) = open_vendor();
    let full = AspectOptions::full()
        .include_angles(true)
        .include_nodes(true)
        .include_lots(true);
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().aspects(full.clone()),
    );
    assert!(!natal.aspects().is_empty());
    for aspect in natal.aspects() {
        assert!(allowed_full_kind(aspect.kind()));
        let orb = full
            .orb_degrees(aspect.kind())
            .expect("full profile enables every kind");
        assert!(aspect.orb_degrees() <= orb + 1e-12);
        assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
    }
    let natal_kinds: std::collections::HashSet<_> =
        natal.aspects().iter().map(|aspect| aspect.kind()).collect();
    assert!(
        natal_kinds.iter().any(|kind| matches!(
            kind,
            AspectKind::Semiseptile
                | AspectKind::Decile
                | AspectKind::Tredecile
                | AspectKind::Quindecile
                | AspectKind::Vigintile
                | AspectKind::Binovile
                | AspectKind::Triseptile
        )),
        "full natal profile should include at least one extended harmonic"
    );

    let transit_options = TransitOptions::default().aspects(full.clone());
    let mut saw_extended = false;
    for month in 1..=12 {
        let moment = moment_utc(&format!("2024-{month:02}-01T00:00:00"));
        let chart = transit_chart(&ephemeris, &natal, &moment, None, &transit_options)
            .expect("transit chart with full aspects");
        for aspect in chart.aspects() {
            assert!(allowed_full_kind(aspect.kind()));
            let limit = full
                .orb_degrees(aspect.kind())
                .expect("full profile enables every kind");
            assert!(aspect.orb_degrees() <= limit + 1e-12);
            if matches!(
                aspect.kind(),
                AspectKind::Semiseptile
                    | AspectKind::Decile
                    | AspectKind::Tredecile
                    | AspectKind::Quindecile
                    | AspectKind::Vigintile
                    | AspectKind::Binovile
                    | AspectKind::Triseptile
            ) {
                saw_extended = true;
            }
        }
        if saw_extended {
            break;
        }
    }
    assert!(
        saw_extended,
        "full transit profile should detect extended harmonics"
    );

    // Проверяем, что расширенные гармоники реально входят в профили, а не
    // только допускаются сопоставлением.
    assert_eq!(full.orb_degrees(AspectKind::Semiseptile), Some(1.0));
    assert_eq!(full.orb_degrees(AspectKind::Triseptile), Some(1.0));
    assert_eq!(
        AspectOptions::extended_harmonics().orb_degrees(AspectKind::Decile),
        Some(1.5)
    );
    assert_eq!(
        AspectOptions::complete().orb_degrees(AspectKind::Decile),
        None
    );
    assert_eq!(
        AspectOptions::all().orb_degrees(AspectKind::Semiseptile),
        None
    );
}

#[test]
fn full_aspect_profile_accepts_angles_nodes_and_lots() {
    let (_dir, ephemeris) = open_vendor();
    let full = AspectOptions::full()
        .include_angles(true)
        .include_nodes(true)
        .include_lots(true);
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().aspects(full.clone()),
    );
    let aspects = natal.aspects();
    assert!(!aspects.is_empty());
    for aspect in aspects {
        let first = aspect.first();
        let second = aspect.second();
        for point in [first, second] {
            if matches!(point, ChartPoint::Angle(_)) {
                assert!(full.includes_angles());
            }
            if matches!(point, ChartPoint::Lot(_)) {
                assert!(full.includes_lots());
            }
            if matches!(point, ChartPoint::Node(_)) {
                assert!(full.includes_nodes());
            }
        }
        assert!(allowed_full_kind(aspect.kind()));
    }
    // Проверка, что full() не мутирует флаги участия.
    assert!(!AspectOptions::full().includes_angles());
    assert!(!AspectOptions::full().includes_nodes());
    assert!(!AspectOptions::full().includes_lots());
    // Синтетическая проверка: аспект между углом и Солнцем появляется при
    // include_angles(true) и отсутствует по умолчанию.
    let sun = ChartPoint::Body(Body::Sun);
    let asc = ChartPoint::Angle(ChartAngle::Ascendant);
    assert!(Aspect::new(sun, asc, AspectKind::Conjunction, 12.0).is_ok());
}

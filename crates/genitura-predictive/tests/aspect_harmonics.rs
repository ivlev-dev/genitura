mod support;

use genitura_chart::ChartOptions;
use genitura_core::{AspectKind, AspectOptions};
use genitura_predictive::{TransitOptions, transit_chart};
use support::{build_natal, moment_utc, open_vendor};

#[test]
fn complete_aspect_profile_includes_septile_and_novile_in_transit_chart() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = TransitOptions::default().aspects(AspectOptions::complete());

    let mut saw_septile = false;
    let mut saw_novile = false;
    for month in 1..=12 {
        let moment = moment_utc(&format!("2024-{month:02}-01T00:00:00"));
        let chart = transit_chart(&ephemeris, &natal, &moment, None, &options)
            .expect("transit chart with complete aspects");
        for aspect in chart.aspects() {
            assert!(options.get_aspects().orb_degrees(aspect.kind()).is_some());
            assert!(matches!(
                aspect.kind(),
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
            ));
            assert!(aspect.orb_degrees() <= 8.0 + 1e-12);
            match aspect.kind() {
                AspectKind::Septile => {
                    saw_septile = true;
                    assert!(aspect.orb_degrees() <= 1.5 + 1e-12);
                }
                AspectKind::Novile => {
                    saw_novile = true;
                    assert!(aspect.orb_degrees() <= 1.5 + 1e-12);
                }
                _ => {}
            }
        }
        if saw_septile && saw_novile {
            break;
        }
    }
    assert!(
        saw_septile,
        "complete profile must detect at least one septile"
    );
    assert!(
        saw_novile,
        "complete profile must detect at least one novile"
    );

    // `all()` сохраняет классический набор из 11 видов и не включает
    // септиль/новиль; `harmonics()` — только их.
    let all = AspectOptions::all();
    assert_eq!(all.orb_degrees(AspectKind::Septile), None);
    assert_eq!(all.orb_degrees(AspectKind::Novile), None);
    let harmonics = AspectOptions::harmonics();
    assert_eq!(harmonics.orb_degrees(AspectKind::Septile), Some(1.5));
    assert_eq!(harmonics.orb_degrees(AspectKind::Novile), Some(1.5));
    assert_eq!(harmonics.orb_degrees(AspectKind::Conjunction), None);
    assert!((AspectKind::Septile.exact_degrees() - 360.0 / 7.0).abs() < 1e-12);
    assert_eq!(AspectKind::Novile.exact_degrees(), 40.0);
}

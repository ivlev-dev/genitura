use genitura::prelude::*;
use genitura::{
    Ayanamsha, AyanamshaValue, ClassicalPlanet, Decan, Error, JulianDate, Term, TermsScheme, Tt,
    ayanamsha_value, decan_at, mean_ayanamsha_value, term_at,
};

fn tt(jd: f64) -> JulianDate<Tt> {
    JulianDate::from_jd(jd).expect("valid TT JD")
}

#[test]
fn ayanamsha_reexports_and_true_mean_semantics() {
    let j2000 = tt(2_451_545.0);
    let mean: AyanamshaValue =
        mean_ayanamsha_value(Ayanamsha::Lahiri, j2000).expect("in guaranteed range");
    let true_value: AyanamshaValue =
        ayanamsha_value(Ayanamsha::Lahiri, j2000).expect("in guaranteed range");

    // Значения из docs/conventions/astronomy.md §4.2 на J2000 TT.
    assert!((mean.degrees() - (23.0 + 51.0 / 60.0 + 25.5324 / 3600.0)).abs() < 1e-6);
    assert!((true_value.degrees() - (23.0 + 51.0 / 60.0 + 11.6008 / 3600.0)).abs() < 1e-4);
    assert!(true_value.degrees() < mean.degrees());
    assert_eq!(true_value.model(), Ayanamsha::Lahiri);
    for model in [
        Ayanamsha::Lahiri,
        Ayanamsha::Raman,
        Ayanamsha::Krishnamurti,
        Ayanamsha::FaganBradley,
        Ayanamsha::Yukteshwar,
    ] {
        let value = ayanamsha_value(model, j2000).expect("in guaranteed range");
        assert!((0.0..360.0).contains(&value.degrees()));
        assert!(value.degrees().is_finite());
    }
}

#[test]
fn ayanamsha_outside_range_is_error() {
    let before = tt(2_305_447.5 - 1.0);
    let at_end = tt(2_598_007.5);
    assert!(matches!(
        ayanamsha_value(Ayanamsha::Lahiri, before),
        Err(Error::Range(_))
    ));
    assert!(matches!(
        mean_ayanamsha_value(Ayanamsha::Lahiri, at_end),
        Err(Error::Range(_))
    ));
}

#[test]
fn decan_and_term_reexports_work_across_boundaries() {
    let cases = [
        (0.0, Sign::Aries, 1, ClassicalPlanet::Mars),
        (9.999, Sign::Aries, 1, ClassicalPlanet::Mars),
        (10.0, Sign::Aries, 2, ClassicalPlanet::Sun),
        (20.0, Sign::Aries, 3, ClassicalPlanet::Venus),
        (29.999, Sign::Aries, 3, ClassicalPlanet::Venus),
        (30.0, Sign::Taurus, 1, ClassicalPlanet::Mercury),
        (359.999, Sign::Pisces, 3, ClassicalPlanet::Mars),
    ];
    for (degrees, sign, index, ruler) in cases {
        let longitude = EclipticLongitude::from_degrees(degrees).expect("valid longitude");
        let decan: Decan = decan_at(longitude);
        assert_eq!(decan.sign(), sign);
        assert_eq!(decan.index(), index);
        assert_eq!(decan.ruler(), ruler);
    }

    let longitude = EclipticLongitude::from_degrees(20.0).expect("valid longitude");
    let egyptian: Term = term_at(longitude, TermsScheme::Egyptian);
    assert_eq!(egyptian.sign(), Sign::Aries);
    assert_eq!(egyptian.start_degree(), 20.0);
    assert_eq!(egyptian.end_degree(), 25.0);
    assert_eq!(egyptian.ruler(), ClassicalPlanet::Mars);

    let ptolemaic: Term = term_at(longitude, TermsScheme::Ptolemaic);
    assert_eq!(ptolemaic.sign(), Sign::Aries);
    assert_eq!(ptolemaic.start_degree(), 14.0);
    assert_eq!(ptolemaic.end_degree(), 21.0);
    assert_eq!(ptolemaic.ruler(), ClassicalPlanet::Mercury);
}

#[test]
fn root_and_prelude_exports_are_consistent() {
    let j2000 = genitura::JulianDate::<genitura::Tt>::from_jd(2_451_545.0).unwrap();
    let from_root = genitura::mean_ayanamsha_value(genitura::Ayanamsha::Raman, j2000).unwrap();
    let from_prelude = mean_ayanamsha_value(Ayanamsha::Raman, j2000).unwrap();
    assert_eq!(from_root.degrees(), from_prelude.degrees());

    let longitude = EclipticLongitude::from_degrees(12.5).unwrap();
    assert_eq!(
        genitura::decan_at(longitude).ruler(),
        decan_at(longitude).ruler()
    );
    assert_eq!(
        genitura::term_at(longitude, TermsScheme::Egyptian).ruler(),
        term_at(longitude, TermsScheme::Egyptian).ruler()
    );
}

//! Тесты расширений Шадбалы (Ишта/Каштха, сожжение, Балади-авастха,
//! средняя долгота/сигхрочча) и варга-Аштакаварги.

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError, Node};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    AshtakavargaOptions, BaladiAvastha, BaladiAvasthaRule, CheshtaSource, CombustionPolicy, Graha,
    ShadbalaOptions, Varga, VedicChart, VedicOptions, ashtakavarga_for_varga,
    ashtakavarga_for_varga_with_options, ashtakavarga_from_signs, shadbala,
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

fn chart() -> VedicChart {
    let placements = [
        (point_for(Graha::Sun), longitude(10.0)),
        (point_for(Graha::Moon), longitude(20.0)),
        (point_for(Graha::Mars), longitude(40.0)),
        (point_for(Graha::Mercury), longitude(22.0)),
        (point_for(Graha::Jupiter), longitude(20.0)),
        (point_for(Graha::Venus), longitude(35.0)),
        (point_for(Graha::Saturn), longitude(10.0)),
    ];
    VedicChart::from_placements(
        moment("2000-01-01T12:00:00"),
        longitude(0.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("chart")
}

fn assert_close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b} (tol {tolerance})");
}

#[test]
fn shadbala_ishta_kashta_combustion_baladi_and_kendra_from_mean() {
    let chart = chart();
    let options = ShadbalaOptions::new()
        .with_mean_longitude_and_sighrochcha(Graha::Mars, 100.0, 40.0)
        .with_baladi_rule(BaladiAvasthaRule::Direct);
    let result = shadbala(&chart, &options).expect("shadbala");

    // Чешта Марса из средней долготы и сигхроччи: (100 - 40) = 60 -> 20.
    let mars = result.planet(Graha::Mars).unwrap();
    assert_eq!(mars.cheshta().source(), CheshtaSource::Kendra);
    assert_close(mars.cheshta().virupas(), 20.0, 1e-9);

    // Ишта/Каштха по формуле из учча-балы и чешта-балы (clamp 0..60).
    for planet in result.iter() {
        let u = planet.sthana().uchcha_bala().clamp(0.0, 60.0);
        let c = planet.cheshta().virupas().clamp(0.0, 60.0);
        let ishta = planet.ishta_kashta();
        assert_close(ishta.ishta_virupas(), (u * c).sqrt(), 1e-9);
        assert_close(
            ishta.kashta_virupas(),
            ((60.0 - u) * (60.0 - c)).sqrt(),
            1e-9,
        );
        assert_close(ishta.ishta_rupas(), ishta.ishta_virupas() / 60.0, 1e-12);
    }

    // Сожжение: стандартные орбисы; Солнце — None.
    assert!(result.planet(Graha::Sun).unwrap().combustion().is_none());
    let moon = result.planet(Graha::Moon).unwrap().combustion().unwrap();
    assert!(moon.is_combust());
    assert_close(moon.separation_deg(), 10.0, 1e-9);
    assert_close(moon.orb_deg(), 12.0, 1e-9);
    let mars_comb = result.planet(Graha::Mars).unwrap().combustion().unwrap();
    assert!(!mars_comb.is_combust());
    assert_close(mars_comb.separation_deg(), 30.0, 1e-9);
    assert_close(mars_comb.orb_deg(), 17.0, 1e-9);
    let mercury = result.planet(Graha::Mercury).unwrap().combustion().unwrap();
    assert!(mercury.is_combust());
    assert_close(mercury.separation_deg(), 12.0, 1e-9);
    assert_close(mercury.orb_deg(), 14.0, 1e-9);
    let jupiter = result.planet(Graha::Jupiter).unwrap().combustion().unwrap();
    assert!(jupiter.is_combust());
    assert_close(jupiter.orb_deg(), 11.0, 1e-9);
    let venus = result.planet(Graha::Venus).unwrap().combustion().unwrap();
    assert!(!venus.is_combust());
    assert_close(venus.orb_deg(), 10.0, 1e-9);
    let saturn = result.planet(Graha::Saturn).unwrap().combustion().unwrap();
    assert!(saturn.is_combust());
    assert_close(saturn.orb_deg(), 15.0, 1e-9);

    // Отключение сожжения.
    let disabled = shadbala(
        &chart,
        &options.with_combustion_policy(CombustionPolicy::Disabled),
    )
    .expect("disabled combustion");
    for planet in disabled.iter() {
        assert!(planet.combustion().is_none(), "{:?}", planet.graha());
    }

    // Балади-авастха: Sun 10° Aries = Kumara; Moon 20° Aries = Vriddha.
    assert_eq!(
        result.planet(Graha::Sun).unwrap().baladi_avastha(),
        BaladiAvastha::Kumara
    );
    assert_eq!(
        result.planet(Graha::Moon).unwrap().baladi_avastha(),
        BaladiAvastha::Vriddha
    );
    // Венера 35° = 5° Тельца (чётный): Direct -> Bala, reverse -> Mrita.
    assert_eq!(
        result.planet(Graha::Venus).unwrap().baladi_avastha(),
        BaladiAvastha::Bala
    );
    let reversed = shadbala(
        &chart,
        &options.with_baladi_rule(BaladiAvasthaRule::OddForwardEvenReverse),
    )
    .expect("reversed baladi");
    assert_eq!(
        reversed.planet(Graha::Venus).unwrap().baladi_avastha(),
        BaladiAvastha::Mrita
    );
    // Овен (нечётный) не меняется.
    assert_eq!(
        reversed.planet(Graha::Sun).unwrap().baladi_avastha(),
        BaladiAvastha::Kumara
    );

    // Отрицательная свёртка кендры: (10 - 350) mod 360 = 20 -> 20/3.
    let wrapped =
        ShadbalaOptions::new().with_mean_longitude_and_sighrochcha(Graha::Saturn, 10.0, 350.0);
    let wrapped_result = shadbala(&chart, &wrapped).expect("wrapped kendra");
    let saturn = wrapped_result.planet(Graha::Saturn).unwrap();
    assert_eq!(saturn.cheshta().source(), CheshtaSource::Kendra);
    assert_close(saturn.cheshta().virupas(), 20.0 / 3.0, 1e-9);

    // Неконечные значения средней долготы отклоняются при вызове.
    let nan =
        ShadbalaOptions::new().with_mean_longitude_and_sighrochcha(Graha::Mars, f64::NAN, 0.0);
    let error = shadbala(&chart, &nan).expect_err("nan kendra");
    match error {
        Error::Input(InputError::NonFinite { field }) => {
            assert_eq!(field, "shadbala.cheshta_kendra");
        }
        other => panic!("expected non-finite error, got {other:?}"),
    }
}

#[test]
fn varga_ashtakavarga_d9_matches_explicit_varga_signs() {
    let chart = chart();
    let options = AshtakavargaOptions::default();
    let d1 = genitura_vedic::ashtakavarga_with_options(&chart, &options).expect("d1");
    let d9 = ashtakavarga_for_varga_with_options(&chart, Varga::D9Navamsa, &options)
        .expect("d9 ashtakavarga");
    assert!(d9.checks().valid());
    assert_eq!(
        ashtakavarga_for_varga(&chart, Varga::D9Navamsa).expect("default d9"),
        d9
    );

    let mut graha_signs = Vec::new();
    for planet in [
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
    ] {
        let point = chart
            .points()
            .iter()
            .find(|point| point.graha() == Some(planet))
            .unwrap();
        graha_signs.push((planet, point.varga_sign(Varga::D9Navamsa)));
    }
    let explicit = ashtakavarga_from_signs(
        chart.lagna_varga_sign(Varga::D9Navamsa),
        &graha_signs,
        &options,
    )
    .expect("explicit d9 signs");
    let sun_planet = genitura_vedic::AshtakavargaPlanet::Sun;
    assert_eq!(d9.bav(sun_planet), explicit.bav(sun_planet));
    assert_eq!(d9.sav(), explicit.sav());
    // D1 и D9 различаются на выбранных градусах.
    assert_ne!(d1.sav(), d9.sav());
    assert_eq!(d9.sav().iter().sum::<u16>(), 337);
}

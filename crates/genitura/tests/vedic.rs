//! Интеграционные тесты фасада `genitura::vedic` (v0.2-A): накшатры, варги,
//! дришти и реэкспорты.

use genitura::prelude::*;
use genitura::vedic::{
    Graha, HoraScheme, NakshatraScheme, NodeAspectScheme, ShashtiamsaScheme, VargaLongitudeMode,
    VargaOptions, VargaScheme, graha_drishti_for_graha, graha_drishti_signs,
    graha_drishti_signs_for_graha, nakshatra_position_with_scheme, rashi_drishti_signs,
    varga_position_with_options, varga_sign_with_options,
};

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

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

#[test]
fn facade_reexports_and_prelude_are_available() {
    let longitude = longitude(0.0);
    let position = nakshatra_position(longitude);
    assert_eq!(position.nakshatra(), Nakshatra::Ashvini);
    assert_eq!(position.pada(), 1);
    assert_eq!(position.pada_sign(), Sign::Aries);
    assert_eq!(position.lord(), NakshatraLord::Ketu);
    assert_eq!(position.scheme(), NakshatraScheme::Nakshatra27);
    assert_eq!(Nakshatra::Ashvini.name(), "Ashvini");
    assert_eq!(Nakshatra::Ashvini.number(), 1);
    assert_eq!(Nakshatra::from_number(27), Some(Nakshatra::Revati));
    assert_eq!(NakshatraLord::Ketu.name(), "Ketu");

    // Корневые реэкспорты и модуль `genitura::vedic`.
    let _: genitura::Nakshatra = genitura::Nakshatra::Revati;
    let _: genitura::Varga = genitura::Varga::D9Navamsa;
    let _: genitura::VedicOptions = genitura::vedic::VedicOptions::default();
    assert_eq!(Varga::D9, Varga::D9Navamsa);
    assert_eq!(Varga::D1, Varga::D1Rasi);
    assert_eq!(Varga::ALL.len(), 16);
}

#[test]
fn nakshatra_control_points_and_padas_through_facade() {
    let p = nakshatra_position_with_scheme(longitude(0.0), NakshatraScheme::Nakshatra27);
    assert_eq!(p.nakshatra(), Nakshatra::Ashvini);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.degrees_into_nakshatra(), 0.0);
    assert_eq!(p.remaining_fraction(), 1.0);

    // 13°20′ -> Бхарани; 26°40′ -> Криттика.
    let p = nakshatra_position(longitude(13.0 + 20.0 / 60.0));
    assert_eq!(p.nakshatra(), Nakshatra::Bharani);
    assert_eq!(p.pada(), 1);
    assert_eq!(p.pada_sign(), Sign::Leo);
    assert_eq!(p.lord(), NakshatraLord::Venus);

    let p = nakshatra_position(longitude(26.0 + 40.0 / 60.0));
    assert_eq!(p.nakshatra(), Nakshatra::Krittika);
    assert_eq!(p.pada_sign(), Sign::Sagittarius);
    assert_eq!(p.lord(), NakshatraLord::Sun);

    // 360° нормализуется в 0°.
    let wrapped = longitude(360.0);
    assert_eq!(wrapped.degrees(), 0.0);
    let p = nakshatra_position(wrapped);
    assert_eq!(p.nakshatra(), Nakshatra::Ashvini);
    assert_eq!(p.pada(), 1);

    // 359.999° -> Ревати, пада 4, Рыбы.
    let p = nakshatra_position(longitude(359.999));
    assert_eq!(p.nakshatra(), Nakshatra::Revati);
    assert_eq!(p.pada(), 4);
    assert_eq!(p.pada_sign(), Sign::Pisces);
    assert_eq!(p.lord(), NakshatraLord::Mercury);
}

#[test]
fn varga_public_api_all_16_vargas() {
    assert_eq!(Varga::ALL.len(), 16);
    for varga in Varga::ALL {
        let position = varga_position(varga, longitude(123.45));
        assert_eq!(position.varga(), varga);
        assert_eq!(position.options(), VargaOptions::default());
        assert_eq!(position.scheme(), VargaOptions::default());
        assert_eq!(varga_sign(varga, longitude(123.45)), position.sign());
        assert_eq!(position.sign(), position.longitude().sign());
    }

    // D9: 0° Овна -> Овен, 3°20′ -> Телец.
    assert_eq!(varga_sign(Varga::D9Navamsa, longitude(0.0)), Sign::Aries);
    assert_eq!(
        varga_sign(Varga::D9Navamsa, longitude(3.0 + 20.0 / 60.0)),
        Sign::Taurus
    );
    // D10: 0–3° Овна -> Овен, 3–6° -> Телец.
    assert_eq!(varga_sign(Varga::D10Dasamsa, longitude(1.0)), Sign::Aries);
    assert_eq!(varga_sign(Varga::D10Dasamsa, longitude(4.0)), Sign::Taurus);
    // D2 Parashara: нечётный 0–15° -> Лев, 15–30° -> Рак.
    assert_eq!(varga_sign(Varga::D2Hora, longitude(5.0)), Sign::Leo);
    assert_eq!(varga_sign(Varga::D2Hora, longitude(20.0)), Sign::Cancer);
    // D30: 0–5° Овна -> Овен, 5–10° -> Водолей.
    assert_eq!(varga_sign(Varga::D30Trimsamsa, longitude(2.0)), Sign::Aries);
    assert_eq!(
        varga_sign(Varga::D30Trimsamsa, longitude(7.0)),
        Sign::Aquarius
    );
    // D60 default: от своего знака вперёд.
    assert_eq!(
        varga_sign(Varga::D60Shashtiamsa, longitude(30.5)),
        Sign::Gemini
    );

    // Долгота в варге: D9 гармонична (9 * λ mod 360).
    let pos = varga_position(Varga::D9Navamsa, longitude(17.25));
    assert!((pos.longitude().degrees() - (9.0 * 17.25) % 360.0).abs() < 1e-9);
    let _ = varga_longitude(Varga::D9Navamsa, longitude(17.25));
}

#[test]
fn varga_options_are_extensible_and_documented() {
    let options = VargaOptions::new()
        .with_hora(HoraScheme::ParivrittiDvaya)
        .with_shashtiamsa(ShashtiamsaScheme::FromAries)
        .with_longitude_mode(VargaLongitudeMode::ProportionalForward);
    assert_eq!(options.hora(), HoraScheme::ParivrittiDvaya);
    assert_eq!(options.shashtiamsa(), ShashtiamsaScheme::FromAries);
    assert_eq!(
        options.longitude_mode(),
        VargaLongitudeMode::ProportionalForward
    );
    let scheme: VargaScheme = options;
    assert_eq!(scheme, options);

    assert_eq!(
        varga_sign_with_options(Varga::D2Hora, longitude(15.0), options),
        Sign::Taurus
    );
    assert_eq!(
        varga_sign_with_options(Varga::D60Shashtiamsa, longitude(30.5), options),
        Sign::Taurus
    );
    let position = varga_position_with_options(Varga::D2Hora, longitude(30.0), options);
    assert_eq!(position.options(), options);
    assert_eq!(position.sign(), Sign::Gemini);
}

#[test]
fn drishti_public_api_and_node_schemes() {
    let options = VedicAspectOptions::default();
    assert_eq!(options.node_aspects(), NodeAspectScheme::SeventhOnly);
    assert!(!options.include_rashi());

    // Все грахи: 7-й дом; Марс 4/7/8; Юпитер 5/7/9; Сатурн 3/7/10.
    assert!(graha_drishti(Body::Sun, Sign::Aries, Sign::Libra, options));
    assert!(!graha_drishti(
        Body::Sun,
        Sign::Aries,
        Sign::Cancer,
        options
    ));
    assert!(graha_drishti(
        Body::Mars,
        Sign::Aries,
        Sign::Cancer,
        options
    ));
    assert!(graha_drishti(
        Body::Mars,
        Sign::Aries,
        Sign::Scorpio,
        options
    ));
    assert!(graha_drishti(
        Body::Jupiter,
        Sign::Aries,
        Sign::Leo,
        options
    ));
    assert!(graha_drishti(
        Body::Jupiter,
        Sign::Aries,
        Sign::Sagittarius,
        options
    ));
    assert!(graha_drishti(
        Body::Saturn,
        Sign::Aries,
        Sign::Gemini,
        options
    ));
    assert!(graha_drishti(
        Body::Saturn,
        Sign::Aries,
        Sign::Capricorn,
        options
    ));

    // Узлы через Graha и схему.
    let jupiter_like =
        VedicAspectOptions::default().with_node_aspects(NodeAspectScheme::JupiterLike5_7_9);
    assert!(graha_drishti_for_graha(
        Graha::Rahu,
        Sign::Aries,
        Sign::Leo,
        jupiter_like
    ));
    assert!(graha_drishti_for_graha(
        Graha::Ketu,
        Sign::Aries,
        Sign::Sagittarius,
        jupiter_like
    ));
    let masks = graha_drishti_signs_for_graha(Graha::Rahu, Sign::Aries, jupiter_like);
    for (index, expected) in masks.iter().enumerate() {
        let sign = SIGNS[index];
        assert_eq!(
            *expected,
            matches!(sign, Sign::Leo | Sign::Libra | Sign::Sagittarius),
            "Rahu JupiterLike from Aries at {sign:?}"
        );
    }

    // Внешние планеты не являются грахами джйотиша.
    assert_eq!(Graha::from_body(Body::Pluto), None);
    assert_eq!(
        graha_drishti_signs(Body::Pluto, Sign::Aries, options),
        [false; 12]
    );

    // Раши-дришти: таблица и исключение соседнего.
    assert!(rashi_drishti(Sign::Aries, Sign::Leo));
    assert!(rashi_drishti(Sign::Aries, Sign::Scorpio));
    assert!(rashi_drishti(Sign::Aries, Sign::Aquarius));
    assert!(!rashi_drishti(Sign::Aries, Sign::Taurus));
    assert!(!rashi_drishti(Sign::Taurus, Sign::Aries));
    assert!(rashi_drishti(Sign::Taurus, Sign::Cancer));
    assert!(rashi_drishti(Sign::Gemini, Sign::Pisces));
    assert!(!rashi_drishti(Sign::Gemini, Sign::Aries));
    let mask = rashi_drishti_signs(Sign::Aries);
    assert!(mask[4] && mask[7] && mask[10]);
    assert!(!mask[1]);
}

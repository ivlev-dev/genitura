#![cfg(feature = "serde")]

use std::fmt::Debug;

use genitura::vedic::*;
use genitura::{
    AmbiguityPolicy, ChartPoint, CivilDateTime, EclipticLongitude, JulianDate, Moment, PointSet,
    Sign, TimeZone, Utc, VargaOptions,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn roundtrip<T: Serialize + DeserializeOwned>(value: &T) -> T {
    let text = serde_json::to_string(value).expect("serialize");
    serde_json::from_str(&text).expect("deserialize")
}

fn assert_roundtrip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) {
    let restored = roundtrip(value);
    assert_eq!(&restored, value);
}

fn assert_json_err<T: DeserializeOwned>(text: &str) {
    assert!(
        serde_json::from_str::<T>(text).is_err(),
        "expected deserialization error for {text}"
    );
}

fn assert_value_err<T: DeserializeOwned>(value: &Value) {
    let text = serde_json::to_string(value).expect("serialize tampered value");
    assert!(
        serde_json::from_str::<T>(&text).is_err(),
        "expected deserialization error for {text}"
    );
}

fn utc_moment(text: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(text).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("longitude")
}

fn point_for_graha(graha: Graha) -> ChartPoint {
    match graha {
        Graha::Sun => ChartPoint::Body(genitura::Body::Sun),
        Graha::Moon => ChartPoint::Body(genitura::Body::Moon),
        Graha::Mercury => ChartPoint::Body(genitura::Body::Mercury),
        Graha::Venus => ChartPoint::Body(genitura::Body::Venus),
        Graha::Mars => ChartPoint::Body(genitura::Body::Mars),
        Graha::Jupiter => ChartPoint::Body(genitura::Body::Jupiter),
        Graha::Saturn => ChartPoint::Body(genitura::Body::Saturn),
        Graha::Rahu => ChartPoint::Node(genitura::Node::MeanNorth),
        Graha::Ketu => ChartPoint::Node(genitura::Node::MeanSouth),
        _ => panic!("unsupported graha"),
    }
}

fn synthetic_chart(
    lagna_degrees: f64,
    placements: &[(Graha, f64)],
    options: VedicOptions,
) -> VedicChart {
    let pairs: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, degrees)| (point_for_graha(graha), longitude(degrees)))
        .collect();
    VedicChart::from_placements(
        utc_moment("2000-01-01T12:00:00"),
        longitude(lagna_degrees),
        &pairs,
        options,
    )
    .expect("synthetic VedicChart")
}

fn full_placements() -> Vec<(Graha, f64)> {
    vec![
        (Graha::Sun, 15.0),
        (Graha::Moon, 45.0),
        (Graha::Mercury, 75.0),
        (Graha::Venus, 105.0),
        (Graha::Mars, 135.0),
        (Graha::Jupiter, 165.0),
        (Graha::Saturn, 195.0),
        (Graha::Rahu, 225.0),
        (Graha::Ketu, 255.0),
    ]
}

fn synthetic_chart_by_signs(lagna: Sign, signs: &[(Graha, Sign)]) -> VedicChart {
    let placements: Vec<(Graha, f64)> = signs
        .iter()
        .map(|&(graha, sign)| (graha, f64::from(u8::from(sign)) * 30.0 + 5.0))
        .collect();
    synthetic_chart(
        f64::from(u8::from(lagna)) * 30.0 + 3.0,
        &placements,
        VedicOptions::default(),
    )
}

fn graha_signs_all(
    moon: Sign,
    sun: Sign,
    mars: Sign,
    jupiter: Sign,
    saturn: Sign,
) -> Vec<(Graha, Sign)> {
    vec![
        (Graha::Sun, sun),
        (Graha::Moon, moon),
        (Graha::Mercury, Sign::Gemini),
        (Graha::Venus, Sign::Taurus),
        (Graha::Mars, mars),
        (Graha::Jupiter, jupiter),
        (Graha::Saturn, saturn),
        (Graha::Rahu, Sign::Cancer),
        (Graha::Ketu, Sign::Capricorn),
    ]
}

#[test]
fn vedic_simple_enums_and_options_roundtrip_and_reject_unknown() {
    for value in [Nakshatra::Ashvini, Nakshatra::Revati] {
        assert_roundtrip(&value);
    }
    for value in [NakshatraLord::Ketu, NakshatraLord::Mercury] {
        assert_roundtrip(&value);
    }
    assert_roundtrip(&NakshatraScheme::Nakshatra27);
    for value in Varga::ALL {
        assert_roundtrip(&value);
    }
    for value in [
        HoraScheme::ParasharaTwoSigns,
        HoraScheme::ParivrittiDvaya,
        HoraScheme::Kashinatha,
    ] {
        assert_roundtrip(&value);
    }
    assert_roundtrip(&TrimsamsaScheme::ParasharaUnequal);
    for value in [
        ShashtiamsaScheme::OwnSignForward,
        ShashtiamsaScheme::FromAries,
        ShashtiamsaScheme::EvenReverse,
    ] {
        assert_roundtrip(&value);
    }
    assert_roundtrip(&VargaLongitudeMode::ProportionalForward);
    assert_json_err::<Varga>(r#""D100""#);
    assert_json_err::<HoraScheme>(r#""Bogus""#);

    let varga_options = VargaOptions::new()
        .with_hora(HoraScheme::Kashinatha)
        .with_trimsamsa(TrimsamsaScheme::ParasharaUnequal)
        .with_shashtiamsa(ShashtiamsaScheme::EvenReverse)
        .with_longitude_mode(VargaLongitudeMode::ProportionalForward);
    assert_roundtrip(&varga_options);
    let mut value = serde_json::to_value(varga_options).unwrap();
    value["extra"] = json!(1);
    assert_value_err::<VargaOptions>(&value);

    for value in Graha::ALL {
        assert_roundtrip(&value);
    }
    for value in [
        NodeAspectScheme::None,
        NodeAspectScheme::SeventhOnly,
        NodeAspectScheme::JupiterLike5_7_9,
        NodeAspectScheme::JupiterLike5_7_9_12,
        NodeAspectScheme::SaturnLike3_7_10,
    ] {
        assert_roundtrip(&value);
    }
    let aspect_options = VedicAspectOptions::new()
        .with_node_aspects(NodeAspectScheme::JupiterLike5_7_9_12)
        .with_rashi_aspects(true);
    assert_roundtrip(&aspect_options);

    for value in [ArudhaMode::Sign, ArudhaMode::ExactLongitude] {
        assert_roundtrip(&value);
    }
    for value in [
        CoLordPolicy::PrimaryOnly,
        CoLordPolicy::KetuRahu,
        CoLordPolicy::Explicit {
            scorpio: Graha::Ketu,
            aquarius: Graha::Rahu,
        },
        CoLordPolicy::Stronger,
    ] {
        assert_roundtrip(&value);
    }
    let arudha_options = ArudhaOptions::new()
        .with_mode(ArudhaMode::Sign)
        .with_co_lord_policy(CoLordPolicy::Explicit {
            scorpio: Graha::Ketu,
            aquarius: Graha::Rahu,
        })
        .with_exception(false);
    assert_roundtrip(&arudha_options);
    assert_json_err::<CoLordPolicy>(r#""Unknown""#);

    for value in (0..7).map(|index| Vara::ALL[index]) {
        assert_roundtrip(&value);
    }
    for value in Upagraha::ALL {
        assert_roundtrip(&value);
    }
    for value in [
        SunriseDefinition::VisibleUpperLimb,
        SunriseDefinition::UpperLimbWithoutRefraction,
        SunriseDefinition::CenterWithoutRefraction,
        SunriseDefinition::ApparentCenter,
    ] {
        assert_roundtrip(&value);
    }
    for value in [WeekdayBoundary::AtSunrise, WeekdayBoundary::AtMidnight] {
        assert_roundtrip(&value);
    }
    for value in [PartForGulika::SaturnPart, PartForGulika::EighthPart] {
        assert_roundtrip(&value);
    }
    for value in [VelaMoment::Start, VelaMoment::Middle, VelaMoment::End] {
        assert_roundtrip(&value);
    }
    for value in [
        MandiScheme::SeparateMiddle,
        MandiScheme::SameAsGulika,
        MandiScheme::FixedGhati,
    ] {
        assert_roundtrip(&value);
    }
    for value in [PolarFallback::Unavailable, PolarFallback::EqualDayNight] {
        assert_roundtrip(&value);
    }
    assert_roundtrip(&UpagrahaUnavailable::NoSunriseOrSunset);
    let upagraha_options = UpagrahaOptions::new()
        .with_sunrise_definition(SunriseDefinition::CenterWithoutRefraction)
        .with_weekday_boundary(WeekdayBoundary::AtMidnight)
        .with_vara(Some(Vara::Thursday))
        .with_part_for_gulika(PartForGulika::EighthPart)
        .with_other_velas_moment(VelaMoment::End)
        .with_gulika_moment(VelaMoment::Middle)
        .with_mandi_moment(VelaMoment::Start)
        .with_mandi_scheme(MandiScheme::FixedGhati)
        .with_polar_fallback(PolarFallback::EqualDayNight);
    assert_roundtrip(&upagraha_options);
    let mut value = serde_json::to_value(upagraha_options).unwrap();
    value["vara_override"] = json!("Funday");
    assert_value_err::<UpagrahaOptions>(&value);
    let mut value = serde_json::to_value(upagraha_options).unwrap();
    value.as_object_mut().unwrap().remove("vara_override");
    assert_value_err::<UpagrahaOptions>(&value);

    for value in [
        SudarshanaWheel::Lagna,
        SudarshanaWheel::Moon,
        SudarshanaWheel::Sun,
    ] {
        assert_roundtrip(&value);
    }

    let vedic_options = VedicOptions::new()
        .with_nakshatra(NakshatraScheme::Nakshatra27)
        .with_varga(varga_options)
        .with_aspects(aspect_options);
    assert_roundtrip(&vedic_options);
}

#[test]
fn vedic_positions_and_chart_roundtrip() {
    for degrees in [0.0, 13.0 + 20.0 / 60.0, 123.456, 359.9] {
        let position = nakshatra_position(longitude(degrees));
        assert_roundtrip(&position);
    }
    for varga in Varga::ALL {
        for degrees in [0.0, 7.5, 29.999, 123.456, 359.9] {
            let position = varga_position_with_options(
                varga,
                longitude(degrees),
                VargaOptions::new()
                    .with_hora(HoraScheme::ParivrittiDvaya)
                    .with_shashtiamsa(ShashtiamsaScheme::FromAries),
            );
            assert_roundtrip(&position);
        }
    }

    let graha_signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mercury, Sign::Gemini),
        (Graha::Venus, Sign::Cancer),
        (Graha::Mars, Sign::Leo),
        (Graha::Jupiter, Sign::Virgo),
        (Graha::Saturn, Sign::Libra),
        (Graha::Rahu, Sign::Scorpio),
        (Graha::Ketu, Sign::Sagittarius),
    ];
    let arudhas = arudha_padas_from_graha_signs(
        Sign::Virgo,
        &graha_signs,
        &ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::Explicit {
            scorpio: Graha::Ketu,
            aquarius: Graha::Rahu,
        }),
    )
    .expect("arudhas");
    assert_roundtrip(&arudhas);

    let solar = solar_upagrahas(longitude(10.0));
    assert_roundtrip(&solar);

    let options = VedicOptions::new()
        .with_varga(
            VargaOptions::new()
                .with_hora(HoraScheme::ParivrittiDvaya)
                .with_shashtiamsa(ShashtiamsaScheme::EvenReverse),
        )
        .with_aspects(
            VedicAspectOptions::new()
                .with_node_aspects(NodeAspectScheme::SaturnLike3_7_10)
                .with_rashi_aspects(true),
        );
    let chart = synthetic_chart(0.0, &full_placements(), options);
    let text = serde_json::to_string(&chart).expect("serialize chart");
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 1);
    assert_roundtrip(&chart);
    for point in chart.points() {
        assert_roundtrip(point);
        assert_roundtrip(&point.nakshatra());
        for varga in Varga::ALL {
            assert_roundtrip(&point.varga_position(varga));
        }
    }

    let sudarshana = SudarshanaChart::from_vedic(&chart).expect("sudarshana");
    assert_roundtrip(&sudarshana);
    for point in sudarshana.points() {
        assert_roundtrip(point);
    }
}

#[test]
fn upagraha_window_and_temporal_roundtrip() {
    let base = utc_moment("2024-03-20T06:00:00");
    let base_jd = base.utc().to_jd();
    let sunrise = base.clone();
    let sunset = Moment::from_utc(JulianDate::<Utc>::from_jd(base_jd + 0.5).unwrap()).unwrap();
    let next_sunrise =
        Moment::from_utc(JulianDate::<Utc>::from_jd(base_jd + 1.0).unwrap()).unwrap();
    let window = DayWindow::new(sunrise, sunset, next_sunrise, Vara::Wednesday).expect("window");
    assert_roundtrip(&window);

    let birth = Moment::from_utc(JulianDate::<Utc>::from_jd(base_jd + 0.25).unwrap()).unwrap();
    let options = UpagrahaOptions::new();
    let temporal = temporal_upagrahas(&window, &birth, Sign::Aries, &options, |moment| {
        Ok(longitude((moment.utc().to_jd() - base_jd) * 30.0))
    })
    .expect("temporal upagrahas");
    assert_roundtrip(&temporal);
    for position in temporal.positions() {
        assert_roundtrip(position);
    }

    // Tampered DayWindow order.
    let mut value = serde_json::to_value(&window).unwrap();
    let sunrise_value = value["sunrise"].clone();
    value["sunrise"] = value["sunset"].clone();
    value["sunset"] = sunrise_value;
    assert_value_err::<DayWindow>(&value);

    // Tampered temporal ordering and position invariants.
    let mut value = serde_json::to_value(&temporal).unwrap();
    let first = value["positions"][0].clone();
    let second = value["positions"][1].clone();
    value["positions"][0] = second;
    value["positions"][1] = first;
    assert_value_err::<TemporalUpagrahas>(&value);

    let mut value = serde_json::to_value(temporal.kaala()).unwrap();
    value["sign"] = json!("Taurus");
    assert_value_err::<UpagrahaPosition>(&value);
    let mut value = serde_json::to_value(temporal.kaala()).unwrap();
    value["part_index"] = json!(8);
    assert_value_err::<UpagrahaPosition>(&value);
    let mut value = serde_json::to_value(temporal.kaala()).unwrap();
    value["moment"] = json!(null);
    assert_value_err::<UpagrahaPosition>(&value);
    let mut value = serde_json::to_value(temporal.kaala()).unwrap();
    value.as_object_mut().unwrap().remove("part_lord");
    assert_value_err::<UpagrahaPosition>(&value);

    // Solar relation tamper.
    let solar = solar_upagrahas(longitude(10.0));
    let mut value = serde_json::to_value(solar).unwrap();
    let current = value["upaketu"].as_f64().unwrap();
    value["upaketu"] = json!((current + 10.0).rem_euclid(360.0));
    assert_value_err::<SolarUpagrahas>(&value);
}

#[test]
fn dashas_and_ashtakavarga_roundtrip() {
    let chart = synthetic_chart(0.0, &full_placements(), VedicOptions::default());

    let vim_options = VimshottariOptions::new()
        .with_seed(VimshottariSeed::Moon4Kshema)
        .with_levels(2)
        .with_first_period_mode(FirstPeriodMode::ClipAtBirth)
        .with_year_length(YearLength::FixedDays(360.0))
        .with_cycles(2);
    assert_roundtrip(&vim_options);
    let yogini_options = YoginiOptions::new()
        .with_start_rule(YoginiStartRule::NoOffset)
        .with_levels(2)
        .with_year_length(YearLength::FixedDays(360.0))
        .with_cycles(2)
        .with_first_period_mode(FirstPeriodMode::ClipAtBirth);
    assert_roundtrip(&yogini_options);
    let chara_options = CharaDashaOptions::new()
        .with_scheme(CharaScheme::BphsClassical)
        .with_duration_rule(CharaDurationRule::Inclusive)
        .with_dignity_adjustment(DignityAdjustment::BphsPlusMinusOne)
        .with_co_lord_rule(CharaCoLordRule::KnRao)
        .with_antardasha_scheme(CharaAntardashaScheme::Bphs51)
        .with_second_cycle_rule(SecondCycleRule::Complement12)
        .with_cycles(2)
        .with_levels(2)
        .with_year_length(YearLength::FixedDays(360.0));
    assert_roundtrip(&chara_options);
    for yogini in Yogini::ALL {
        assert_roundtrip(&yogini);
    }

    let vim_default = vimshottari_dasha(&chart, &VimshottariOptions::new()).expect("vimshottari");
    assert_roundtrip(&vim_default);
    let raw: Value = serde_json::to_value(&vim_default).unwrap();
    assert_eq!(raw["schema_version"], 1);

    let vim_clip = vimshottari_dasha(
        &chart,
        &VimshottariOptions::new()
            .with_levels(2)
            .with_first_period_mode(FirstPeriodMode::ClipAtBirth),
    )
    .expect("clipped vimshottari");
    assert!(vim_clip.clip_to_birth());
    assert_roundtrip(&vim_clip);

    let yogini = yogini_dasha(&chart, &YoginiOptions::new().with_levels(2)).expect("yogini");
    assert_roundtrip(&yogini);

    let chara = chara_dasha(
        &chart,
        &CharaDashaOptions::new().with_levels(2).with_cycles(2),
    )
    .expect("chara");
    assert_roundtrip(&chara);

    assert_roundtrip(&vim_default.roots()[0]);
    assert_roundtrip(&vim_default.checks());

    let dasha_options = DashaOptions::new()
        .with_year_length(YearLength::FixedDays(360.0))
        .with_vimshottari(VimshottariOptions::new().with_levels(2))
        .with_yogini(YoginiOptions::new().with_levels(2))
        .with_chara(CharaDashaOptions::new().with_levels(2));
    assert_roundtrip(&dasha_options);

    for enum_value in [SolarYearFrame::Sidereal, SolarYearFrame::Tropical] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [SolarYearMode::Mean, SolarYearMode::True] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [
        VimshottariSeed::MoonJanma,
        VimshottariSeed::Moon4Kshema,
        VimshottariSeed::Moon5Utpanna,
        VimshottariSeed::Moon8Adhana,
        VimshottariSeed::Lagna,
    ] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [FirstPeriodMode::FullPeriod, FirstPeriodMode::ClipAtBirth] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [YoginiStartRule::AddThreeModEight, YoginiStartRule::NoOffset] {
        assert_roundtrip(&enum_value);
    }
    assert_roundtrip(&SankataLords::Rahu);
    for enum_value in [
        CharaDurationRule::CountMinusOne,
        CharaDurationRule::Inclusive,
    ] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [DignityAdjustment::None, DignityAdjustment::BphsPlusMinusOne] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [CharaCoLordRule::BphsStrongerSign, CharaCoLordRule::KnRao] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [
        CharaAntardashaScheme::KnRaoNextSignLastOwn,
        CharaAntardashaScheme::Bphs51,
    ] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [SecondCycleRule::Repeat, SecondCycleRule::Complement12] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [
        CharaScheme::KnRao,
        CharaScheme::BphsClassical,
        CharaScheme::Custom,
    ] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [CoLordReason::Explicit, CoLordReason::DefaultPrimary] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [
        DashaSystem::Vimshottari,
        DashaSystem::Yogini,
        DashaSystem::Chara,
    ] {
        assert_roundtrip(&enum_value);
    }
    for enum_value in [
        DashaLord::Graha(Graha::Sun),
        DashaLord::Yogini(Yogini::Sankata),
        DashaLord::Sign(Sign::Scorpio),
    ] {
        assert_roundtrip(&enum_value);
    }
    for year_length in [
        YearLength::FixedDays(360.0),
        YearLength::SolarReturn {
            frame: SolarYearFrame::Sidereal,
            mean_or_true: SolarYearMode::True,
        },
        YearLength::SolarLongitude360,
        YearLength::Tithi360,
    ] {
        assert_roundtrip(&year_length);
    }

    let av = ashtakavarga(&chart).expect("ashtakavarga");
    let raw: Value = serde_json::to_value(&av).unwrap();
    assert_eq!(raw["schema_version"], 1);
    assert_roundtrip(&av);
    assert_roundtrip(&av.checks());
    assert_roundtrip(&av.options());
    assert_roundtrip(&av.tables());
    for value in [AshtakavargaPlanet::Sun, AshtakavargaPlanet::Lagna] {
        assert_roundtrip(&value);
    }
    for value in [
        AshtakavargaTradition::ParasharaBphs,
        AshtakavargaTradition::VarahamihiraBrihatJataka,
        AshtakavargaTradition::Custom,
    ] {
        assert_roundtrip(&value);
    }
    let av_varahamihira = ashtakavarga_with_options(
        &chart,
        &AshtakavargaOptions::new()
            .with_tradition(AshtakavargaTradition::VarahamihiraBrihatJataka)
            .with_lagna_bav_in_sav(true),
    )
    .expect("varahamihira ashtakavarga");
    assert_roundtrip(&av_varahamihira);
}

#[test]
fn gochara_roundtrip_with_vedha_and_viparita() {
    // Natal Moon Aries. Transit Sun Gemini (3rd from Moon) is opposed by Mars
    // in Sagittarius (9th) -> direct vedha.
    let natal = synthetic_chart_by_signs(
        Sign::Aries,
        &graha_signs_all(
            Sign::Aries,
            Sign::Leo,
            Sign::Scorpio,
            Sign::Sagittarius,
            Sign::Pisces,
        ),
    );
    let transit = synthetic_chart_by_signs(
        Sign::Aries,
        &graha_signs_all(
            Sign::Aries,
            Sign::Gemini,
            Sign::Sagittarius,
            Sign::Cancer,
            Sign::Libra,
        ),
    );
    let result = gochara(&transit, &natal, &GocharaOptions::new()).expect("gochara");
    assert!(result.get(Graha::Sun).unwrap().is_vedha());
    assert_roundtrip(&result);
    let raw: Value = serde_json::to_value(&result).unwrap();
    assert_eq!(raw["schema_version"], 1);
    assert_roundtrip(result.get(Graha::Sun).unwrap());
    if let Some(cause) = result.get(Graha::Sun).unwrap().vedha().first() {
        assert_roundtrip(cause);
    }

    let with_av = gochara_with_ashtakavarga(
        &transit,
        &natal,
        &GocharaOptions::new(),
        &ashtakavarga(&natal).expect("natal av"),
    )
    .expect("gochara with av");
    assert!(with_av.get(Graha::Sun).unwrap().bindus().is_some());
    assert_roundtrip(&with_av);

    // Viparita vedha: natal Moon Aries, Sun in Sagittarius (9th, vedha house
    // whose partner is 3rd), Mars in Gemini (3rd) -> neutralised and favourable.
    let transit_viparita = synthetic_chart_by_signs(
        Sign::Aries,
        &graha_signs_all(
            Sign::Aries,
            Sign::Sagittarius,
            Sign::Gemini,
            Sign::Cancer,
            Sign::Libra,
        ),
    );
    let viparita = gochara(
        &transit_viparita,
        &natal,
        &GocharaOptions::new().with_viparita_vedha(true),
    )
    .expect("viparita gochara");
    let sun_entry = viparita.get(Graha::Sun).unwrap();
    let viparita_cause = sun_entry
        .viparita_vedha()
        .expect("viparita vedha cause is present");
    assert_roundtrip(viparita_cause);
    assert_roundtrip(&viparita);

    for options in [
        GocharaOptions::new(),
        GocharaOptions::new()
            .with_reference(GocharaReference::Both)
            .with_node_scheme(NodeGocharaScheme::SunLike)
            .with_vedha(false)
            .with_exceptions(false)
            .with_viparita_vedha(true)
            .with_vedha_reference(VedhaReference::TransitingPlanetSign),
    ] {
        assert_roundtrip(&options);
    }
    for value in [
        GocharaReference::Moon,
        GocharaReference::Lagna,
        GocharaReference::Both,
    ] {
        assert_roundtrip(&value);
    }
    for value in [
        NodeGocharaScheme::SaturnMarsLike,
        NodeGocharaScheme::SunLike,
        NodeGocharaScheme::None,
    ] {
        assert_roundtrip(&value);
    }
    assert_roundtrip(&VedhaReference::NatalMoon);
    assert_roundtrip(&VedhaReference::TransitingPlanetSign);
}

#[test]
fn vedic_negative_cases() {
    // NakshatraPosition.
    let position = nakshatra_position(longitude(123.456));
    let base = serde_json::to_value(position).unwrap();
    for (key, bad) in [
        ("pada", json!(0)),
        ("pada", json!(5)),
        ("pada_sign", json!("Pisces")),
        ("lord", json!("Sun")),
        ("elapsed_fraction", json!(-0.1)),
        ("elapsed_fraction", json!(1.1)),
        ("remaining_fraction", json!(-0.1)),
        ("degrees_into_nakshatra", json!(14.0)),
        ("degrees_into_nakshatra", json!("NaN")),
        ("scheme", json!("Nakshatra28")),
        ("extra", json!(1)),
    ] {
        let mut value = base.clone();
        value[key] = bad;
        assert_value_err::<NakshatraPosition>(&value);
    }
    let mut value = base.clone();
    value.as_object_mut().unwrap().remove("pada");
    assert_value_err::<NakshatraPosition>(&value);

    // VargaPosition.
    let varga_position = varga_position(Varga::D2Hora, longitude(7.5));
    let base = serde_json::to_value(varga_position).unwrap();
    for (key, bad) in [
        ("sign", json!("Cancer")),
        ("degree_in_sign", json!(31.0)),
        ("degree_in_sign", json!("NaN")),
        ("longitude", json!("NaN")),
        ("part_index", json!(2)),
        ("part_fraction", json!(1.0)),
        ("part_fraction", json!(-0.1)),
        ("part_fraction", json!("Infinity")),
        ("varga", json!("D100")),
        ("extra", json!(1)),
    ] {
        let mut value = base.clone();
        value[key] = bad;
        assert_value_err::<VargaPosition>(&value);
    }
    let mut value = base.clone();
    value.as_object_mut().unwrap().remove("longitude");
    assert_value_err::<VargaPosition>(&value);

    // ArudhaPadas co-lord count.
    let graha_signs = [
        (Graha::Sun, Sign::Aries),
        (Graha::Moon, Sign::Taurus),
        (Graha::Mercury, Sign::Gemini),
        (Graha::Venus, Sign::Cancer),
        (Graha::Mars, Sign::Leo),
        (Graha::Jupiter, Sign::Virgo),
        (Graha::Saturn, Sign::Libra),
        (Graha::Rahu, Sign::Scorpio),
        (Graha::Ketu, Sign::Sagittarius),
    ];
    let arudhas =
        arudha_padas_from_graha_signs(Sign::Virgo, &graha_signs, &ArudhaOptions::new()).unwrap();
    let mut value = serde_json::to_value(arudhas).unwrap();
    let nulls: Vec<Value> = vec![Value::Null; 12];
    value["co_lord_used"] = json!(nulls);
    assert_value_err::<ArudhaPadas>(&value);
    let mut value = serde_json::to_value(arudhas).unwrap();
    value["co_lord_used"][0] = json!("Pluto");
    assert_value_err::<ArudhaPadas>(&value);

    // SudarshanaChart.
    let chart = synthetic_chart(0.0, &full_placements(), VedicOptions::new());
    let sudarshana = SudarshanaChart::from_vedic(&chart).unwrap();
    let base = serde_json::to_value(&sudarshana).unwrap();
    let mut value = base.clone();
    value["wheels"][0][0] = json!("Taurus");
    assert_value_err::<SudarshanaChart>(&value);
    let mut value = base.clone();
    value["points"][0]["houses"][0] = json!(12);
    assert_value_err::<SudarshanaChart>(&value);
    let mut value = base.clone();
    let last = value["points"].as_array().unwrap().last().unwrap().clone();
    value["points"].as_array_mut().unwrap().push(last);
    assert_value_err::<SudarshanaChart>(&value);
    let mut value = base.clone();
    value["extra"] = json!(1);
    assert_value_err::<SudarshanaChart>(&value);

    // VedicPoint and VedicChart.
    let point = chart.points()[0];
    let base_point = serde_json::to_value(point).unwrap();
    for (key, bad) in [
        ("sign", json!("Pisces")),
        ("house", json!(0)),
        ("house", json!(13)),
        ("graha", json!("Rahu")),
        ("graha_drishti", json!(vec![true; 12])),
        ("rashi_drishti", json!(vec![true; 12])),
        ("extra", json!(1)),
    ] {
        let mut value = base_point.clone();
        value[key] = bad;
        assert_value_err::<VedicPoint>(&value);
    }
    let mut value = base_point.clone();
    value["vargas"][0]["varga"] = json!("D9Navamsa");
    assert_value_err::<VedicPoint>(&value);
    let mut value = base_point.clone();
    value["vargas"].as_array_mut().unwrap().pop();
    assert_value_err::<VedicPoint>(&value);
    let mut value = base_point.clone();
    value.as_object_mut().unwrap().remove("nakshatra");
    assert_value_err::<VedicPoint>(&value);

    let base_chart = serde_json::to_value(&chart).unwrap();
    let mut value = base_chart.clone();
    value["schema_version"] = json!(2);
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value["lagna_sign"] = json!("Taurus");
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value["lagna_vargas"].as_array_mut().unwrap().pop();
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value["points"].as_array_mut().unwrap().reverse();
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value["points"][0]["house"] = json!(12);
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value["options"]["varga"]["hora"] = json!("Bogus");
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value["extra"] = json!(1);
    assert_value_err::<VedicChart>(&value);
    let mut value = base_chart.clone();
    value.as_object_mut().unwrap().remove("options");
    assert_value_err::<VedicChart>(&value);

    // DashaPeriod / DashaChecks / DashaTree.
    let tree = vimshottari_dasha(&chart, &VimshottariOptions::new().with_levels(2)).unwrap();
    let root = tree.roots()[0].clone();
    let base_root = serde_json::to_value(&root).unwrap();
    for (key, bad) in [
        ("level", json!(0)),
        ("fraction", json!(0.0)),
        ("fraction", json!(-1.0)),
        ("fraction", json!("NaN")),
        ("co_lord", json!("Mars")),
        ("extra", json!(1)),
    ] {
        let mut value = base_root.clone();
        value[key] = bad;
        assert_value_err::<DashaPeriod>(&value);
    }
    let mut value = base_root.clone();
    value["end"] = value["start"].clone();
    assert_value_err::<DashaPeriod>(&value);
    let mut value = base_root.clone();
    value["children"][0]["level"] = json!(3);
    assert_value_err::<DashaPeriod>(&value);
    let mut value = base_root.clone();
    value.as_object_mut().unwrap().remove("co_lord");
    assert_value_err::<DashaPeriod>(&value);

    let base_tree = serde_json::to_value(&tree).unwrap();
    let mut value = base_tree.clone();
    value["schema_version"] = json!(2);
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["roots"][0]["end"] = value["roots"][0]["start"].clone();
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["roots"][0]["children"]
        .as_array_mut()
        .unwrap()
        .clear();
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["roots"][0]["children"][0]["end"] = value["roots"][0]["children"][0]["start"].clone();
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["checks"]["valid"] = json!(false);
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["levels"] = json!(0);
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["roots"].as_array_mut().unwrap().pop();
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value["extra"] = json!(1);
    assert_value_err::<DashaTree>(&value);
    let mut value = base_tree.clone();
    value.as_object_mut().unwrap().remove("checks");
    assert_value_err::<DashaTree>(&value);

    let base_checks = serde_json::to_value(tree.checks()).unwrap();
    for (key, bad) in [
        ("valid", json!(false)),
        ("root_count", json!(0)),
        ("period_count", json!(0)),
        ("clip_prebirth_days", json!(-1.0)),
        ("root_total_days", json!("NaN")),
        ("nominal_root_days", json!(-1.0)),
        ("extra", json!(1)),
    ] {
        let mut value = base_checks.clone();
        value[key] = bad;
        assert_value_err::<DashaChecks>(&value);
    }

    for bad in ["0.0", "-1.0", "\"NaN\"", "\"Infinity\""] {
        assert_json_err::<YearLength>(bad);
    }
    assert_json_err::<YearLength>(r#"{"Unknown":0}"#);

    // Ashtakavarga tables / checks / result.
    let av = ashtakavarga(&chart).unwrap();
    let base_av = serde_json::to_value(&av).unwrap();
    let mut value = base_av.clone();
    value["schema_version"] = json!(2);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    let sav0 = value["sav"][0].as_u64().unwrap() + 1;
    value["sav"][0] = json!(sav0);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["sav"].as_array_mut().unwrap().pop();
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["bav"][0][0] = json!(9);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["pav"][0][0][0] = json!(2);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["options"]["include_lagna_bav_in_sav"] = json!(true);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["checks"]["sav_without_lagna_total"] = json!(336);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["checks"]["lagna_contributor_bindus"] = json!(44);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value["extra"] = json!(1);
    assert_value_err::<Ashtakavarga>(&value);
    let mut value = base_av.clone();
    value.as_object_mut().unwrap().remove("checks");
    assert_value_err::<Ashtakavarga>(&value);

    let base_checks = serde_json::to_value(av.checks()).unwrap();
    for (key, bad) in [
        ("bav_totals", json!([48, 49, 39, 54, 56, 52, 39, 48])),
        ("sav_total", json!(338)),
        ("sav_without_lagna_total", json!(336)),
        ("lagna_contributor_bindus", json!(44)),
        ("expected_sav_total", json!(300)),
        ("valid", json!(false)),
        ("extra", json!(1)),
    ] {
        let mut value = base_checks.clone();
        value[key] = bad;
        assert_value_err::<AshtakavargaChecks>(&value);
    }
    let tables = av.tables();
    let mut value = serde_json::to_value(tables).unwrap();
    let mask00 = value["masks"][0][0].as_u64().unwrap() ^ 1;
    value["masks"][0][0] = json!(mask00);
    assert_value_err::<AshtakavargaTables>(&value);
    let mut value = serde_json::to_value(tables).unwrap();
    value["masks"][0][0] = json!(0x1000);
    assert_value_err::<AshtakavargaTables>(&value);

    // Gochara result tampering.
    let natal = synthetic_chart_by_signs(
        Sign::Aries,
        &graha_signs_all(
            Sign::Aries,
            Sign::Leo,
            Sign::Scorpio,
            Sign::Sagittarius,
            Sign::Pisces,
        ),
    );
    let transit = synthetic_chart_by_signs(
        Sign::Aries,
        &graha_signs_all(
            Sign::Aries,
            Sign::Gemini,
            Sign::Sagittarius,
            Sign::Cancer,
            Sign::Libra,
        ),
    );
    let gochara_result =
        gochara_with_ashtakavarga(&transit, &natal, &GocharaOptions::new(), &av).unwrap();
    let base_gochara = serde_json::to_value(&gochara_result).unwrap();
    let mut value = base_gochara.clone();
    value["schema_version"] = json!(2);
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"][0]["house_from_moon"] = json!(12);
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"][0]["favourable"] =
        json!(!value["transits"][0]["favourable"].as_bool().unwrap());
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"].as_array_mut().unwrap().reverse();
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"][0]["bindus"] = json!(9);
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"][0]["sav_bindus"] = json!(65);
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"][0]["bindus"] = json!(3);
    value["transits"][0]["sav_bindus"] = json!(null);
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["transits"][0]
        .as_object_mut()
        .unwrap()
        .remove("viparita");
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["options"]["node_scheme"] = json!("Bogus");
    assert_value_err::<GocharaResult>(&value);
    let mut value = base_gochara.clone();
    value["extra"] = json!(1);
    assert_value_err::<GocharaResult>(&value);

    // VedhaCause / ViparitaCause direct JSON.
    for bad in [
        r#"{"by":"Sun","transit_sign":"Aries","house":1,"reference":"Both"}"#,
        r#"{"by":"Sun","transit_sign":"Aries","house":0,"reference":"Moon"}"#,
        r#"{"by":"Sun","transit_sign":"Ophiuchus","house":1,"reference":"Moon"}"#,
        r#"{"by":"Sun","transit_sign":"Aries","reference":"Moon"}"#,
    ] {
        assert_json_err::<VedhaCause>(bad);
    }
    for bad in [
        r#"{"by":"Mars","transit_sign":"Aries","house":1,"target_house":2,"reference":"Both"}"#,
        r#"{"by":"Mars","transit_sign":"Aries","house":13,"target_house":2,"reference":"Moon"}"#,
    ] {
        assert_json_err::<ViparitaCause>(bad);
    }
}

#[cfg(feature = "octant")]
mod predictive_and_vendor {
    use super::*;

    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use genitura::predictive::*;
    use genitura::{
        AspectKind, AspectOptions, BirthData, Body, ChartOptions, HouseSystem, MoonTheory,
        Observer, OctantConfig, OctantEphemeris, PlanetTheory, PositionFrame, Zodiac,
    };
    use genitura::{Ayanamsha, GeographicLatitude, GeographicLongitude};

    struct TempDataDir {
        path: PathBuf,
    }

    impl TempDataDir {
        fn vendor_octant() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "genitura-serde-vedic-predictive-test-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temporary data directory");
            let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            for (source, target) in [
                (
                    "vendor/octant/data/vsop87/octant/vsop87e.octant",
                    "vsop87e.octant",
                ),
                (
                    "vendor/octant/data/elp82b/octant/elp82b.octant",
                    "elp82b.octant",
                ),
            ] {
                fs::copy(workspace_root.join(source), path.join(target))
                    .expect("copy vendor Octant data file");
            }
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDataDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn vsop87_config_without_pluto() -> OctantConfig {
        let mut config = OctantConfig::default();
        for body in [
            Body::Mercury,
            Body::Venus,
            Body::Mars,
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
        ] {
            config
                .set_theory(body, PlanetTheory::Vsop87)
                .expect("VSOP87 theory is available for planet");
        }
        config
            .set_without_body(Body::Pluto)
            .expect("Pluto can be excluded");
        config.set_moon_theory(MoonTheory::Elp2000);
        config
    }

    fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
        Observer::new(
            GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
            GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
            0.0,
        )
        .expect("observer")
    }

    fn utc_moment_text(text: &str) -> Moment {
        super::utc_moment(text)
    }

    fn vendor_natal() -> (TempDataDir, OctantEphemeris, genitura::NatalChart) {
        let directory = TempDataDir::vendor_octant();
        let ephemeris =
            OctantEphemeris::open_with_config(directory.path(), &vsop87_config_without_pluto())
                .expect("open Octant");
        let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil");
        let birth = BirthData::builder()
            .local(civil, TimeZone::Utc)
            .observer(observer(51.5, 0.0))
            .build()
            .expect("birth");
        let natal = genitura::NatalChart::compute(&ephemeris, &birth, &ChartOptions::new())
            .expect("natal chart");
        (directory, ephemeris, natal)
    }

    fn progressed_target(natal: &genitura::NatalChart, years: f64) -> JulianDate<Utc> {
        JulianDate::<Utc>::from_jd(
            natal.moment().utc().to_jd() + years * ProgressionYearLength::Tropical.days(),
        )
        .expect("target")
    }

    #[test]
    fn predictive_options_and_enums_roundtrip_and_validate() {
        for value in [
            ApplyingState::Applying,
            ApplyingState::Separating,
            ApplyingState::Unknown,
        ] {
            assert_roundtrip(&value);
        }
        for value in [ReturnKind::Solar, ReturnKind::Lunar] {
            assert_roundtrip(&value);
        }
        for value in [
            ProgressionYearLength::Tropical,
            ProgressionYearLength::Julian,
        ] {
            assert_roundtrip(&value);
        }
        for value in [
            ProgressedAngles::None,
            ProgressedAngles::SolarArc,
            ProgressedAngles::Naibod,
            ProgressedAngles::DailyHouses,
        ] {
            assert_roundtrip(&value);
        }
        assert_json_err::<ApplyingState>(r#""Bogus""#);

        let transit_options = TransitOptions::new()
            .points(PointSet::default_chart())
            .aspects(
                AspectOptions::major()
                    .with_aspect(AspectKind::Conjunction, 10.0)
                    .unwrap(),
            )
            .frame(PositionFrame::ApparentTopocentric);
        assert_roundtrip(&transit_options);
        let mut value = serde_json::to_value(&transit_options).unwrap();
        value["frame"] = json!("Bogus");
        assert_value_err::<TransitOptions>(&value);
        let mut value = serde_json::to_value(&transit_options).unwrap();
        value.as_object_mut().unwrap().remove("frame");
        assert_value_err::<TransitOptions>(&value);
        let mut value = serde_json::to_value(&transit_options).unwrap();
        value["points"] = json!([{"Body":"Sun"},{"Body":"Sun"}]);
        assert_value_err::<TransitOptions>(&value);
        let mut value = serde_json::to_value(&transit_options).unwrap();
        value["extra"] = json!(1);
        assert_value_err::<TransitOptions>(&value);

        let progression_options = ProgressionOptions::new()
            .year_length(ProgressionYearLength::Julian)
            .points(PointSet::default_chart())
            .frame(PositionFrame::ApparentGeocentric)
            .angles(ProgressedAngles::Naibod);
        assert_roundtrip(&progression_options);
        let mut value = serde_json::to_value(&progression_options).unwrap();
        value["angles"] = json!("Bogus");
        assert_value_err::<ProgressionOptions>(&value);
        let mut value = serde_json::to_value(&progression_options).unwrap();
        value["extra"] = json!(1);
        assert_value_err::<ProgressionOptions>(&value);

        let solar_arc_options = SolarArcOptions::new()
            .year_length(ProgressionYearLength::Julian)
            .aspects(
                AspectOptions::major()
                    .with_aspect(AspectKind::Trine, 6.0)
                    .unwrap(),
            );
        assert_roundtrip(&solar_arc_options);
        let mut value = serde_json::to_value(&solar_arc_options).unwrap();
        value["year_length"] = json!("Bogus");
        assert_value_err::<SolarArcOptions>(&value);

        let return_options = ReturnOptions::new()
            .observer(observer(51.5, 0.0))
            .chart_options(ChartOptions::new().zodiac(Zodiac::Tropical))
            .tolerance_seconds(1.0)
            .unwrap();
        assert_roundtrip(&return_options);
        for bad in [0.0, -1.0, 3600.1, f64::NAN, f64::INFINITY] {
            let mut value = serde_json::to_value(&return_options).unwrap();
            value["tolerance_seconds"] = if bad.is_nan() {
                json!("NaN")
            } else if bad.is_infinite() {
                json!("Infinity")
            } else {
                json!(bad)
            };
            assert_value_err::<ReturnOptions>(&value);
        }
        let mut value = serde_json::to_value(&return_options).unwrap();
        value.as_object_mut().unwrap().remove("observer");
        assert_value_err::<ReturnOptions>(&value);
        let mut value = serde_json::to_value(&return_options).unwrap();
        value["extra"] = json!(1);
        assert_value_err::<ReturnOptions>(&value);
    }

    #[test]
    fn predictive_charts_roundtrip_with_vendor_data() {
        let (_directory, ephemeris, natal) = vendor_natal();
        let transit_moment = utc_moment_text("2024-01-01T00:00:00");
        let transit = transit_chart(
            &ephemeris,
            &natal,
            &transit_moment,
            None,
            &TransitOptions::default(),
        )
        .expect("transit");
        let raw: Value = serde_json::to_value(&transit).unwrap();
        assert_eq!(raw["schema_version"], 1);
        assert_roundtrip(&transit);
        let transit_position = transit.positions()[0].clone();
        assert_roundtrip(&transit_position);
        let transit_aspect = transit.aspects()[0].clone();
        assert_roundtrip(&transit_aspect);

        let target = progressed_target(&natal, 10.0);
        let progressed =
            secondary_progressions(&natal, &ephemeris, target, &ProgressionOptions::default())
                .expect("progressed");
        let raw: Value = serde_json::to_value(&progressed).unwrap();
        assert_eq!(raw["schema_version"], 1);
        assert_roundtrip(&progressed);

        let progressed_daily = secondary_progressions(
            &natal,
            &ephemeris,
            target,
            &ProgressionOptions::new().angles(ProgressedAngles::DailyHouses),
        )
        .expect("progressed daily houses");
        assert_roundtrip(&progressed_daily);
        let angle_values = progressed_daily.angles().expect("angles");
        assert_roundtrip(&angle_values);

        let progressed_naibod = secondary_progressions(
            &natal,
            &ephemeris,
            target,
            &ProgressionOptions::new().angles(ProgressedAngles::Naibod),
        )
        .expect("progressed naibod");
        assert_roundtrip(&progressed_naibod);

        let directed = solar_arc_directions(&natal, &ephemeris, target, &SolarArcOptions::new())
            .expect("directed");
        let raw: Value = serde_json::to_value(&directed).unwrap();
        assert_eq!(raw["schema_version"], 1);
        assert_roundtrip(&directed);

        let solar =
            solar_return(&natal, &ephemeris, 2024, &ReturnOptions::new()).expect("solar return");
        let raw: Value = serde_json::to_value(&solar).unwrap();
        assert_eq!(raw["schema_version"], 1);
        assert_roundtrip(&solar);

        let lunar = lunar_return(
            &natal,
            &ephemeris,
            utc_moment_text("2024-01-01T00:00:00").utc(),
            &ReturnOptions::new(),
        )
        .expect("lunar return");
        assert_roundtrip(&lunar);

        // Sidereal VedicChart and Upagrahas from the same vendor data.
        let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").unwrap();
        let birth = BirthData::builder()
            .local(civil, TimeZone::Utc)
            .observer(observer(51.5, 0.0))
            .build()
            .unwrap();
        let sidereal = genitura::NatalChart::builder(&ephemeris, &birth)
            .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
            .house_system(HouseSystem::WholeSign)
            .build()
            .expect("sidereal natal");
        let vedic = VedicChart::from_natal(
            &sidereal,
            VedicOptions::new()
                .with_varga(VargaOptions::new().with_hora(HoraScheme::ParivrittiDvaya))
                .with_aspects(
                    VedicAspectOptions::new()
                        .with_node_aspects(NodeAspectScheme::JupiterLike5_7_9)
                        .with_rashi_aspects(true),
                ),
        )
        .expect("vedic real");
        assert_roundtrip(&vedic);

        let upagrahas_result =
            upagrahas(&sidereal, &ephemeris, &UpagrahaOptions::new()).expect("upagrahas");
        assert_roundtrip(&upagrahas_result);
        if let Some(window) = upagrahas_result.day_window() {
            assert_roundtrip(window);
        }
        if let Some(position) = upagrahas_result.get(Upagraha::Dhuma) {
            assert_roundtrip(position);
        }
        if let Some(position) = upagrahas_result.get(Upagraha::Gulika) {
            assert_roundtrip(position);
        }
    }

    #[test]
    fn predictive_negative_cases() {
        let (_directory, ephemeris, natal) = vendor_natal();
        let transit_moment = utc_moment_text("2024-01-01T00:00:00");
        let transit = transit_chart(
            &ephemeris,
            &natal,
            &transit_moment,
            None,
            &TransitOptions::default(),
        )
        .unwrap();

        // TransitAspect.
        let aspect = transit.aspects()[0].clone();
        let base_aspect = serde_json::to_value(&aspect).unwrap();
        for (key, bad) in [
            ("separation_degrees", json!(181.0)),
            ("separation_degrees", json!(-0.1)),
            ("separation_degrees", json!("NaN")),
            ("separation_degrees", json!(1e308)),
            ("orb_degrees", json!(-0.1)),
            ("orb_degrees", json!(1.0)),
            ("exact_degrees", json!(123.0)),
            ("kind", json!("Bogus")),
            ("applying", json!("Bogus")),
            ("extra", json!(1)),
        ] {
            let mut value = base_aspect.clone();
            value[key] = bad;
            assert_value_err::<TransitAspect>(&value);
        }
        let mut value = base_aspect.clone();
        value.as_object_mut().unwrap().remove("kind");
        assert_value_err::<TransitAspect>(&value);

        // PredictivePosition.
        let position = transit.positions()[0].clone();
        let base_position = serde_json::to_value(&position).unwrap();
        for (key, bad) in [
            ("distance_au", json!(-1.0)),
            ("distance_au", json!("NaN")),
            ("distance_au", json!("Infinity")),
            ("longitude_speed_deg_per_day", json!("Infinity")),
            ("longitude", json!("NaN")),
            ("latitude", json!(91.0)),
            ("origin", json!("Bogus")),
            ("point", json!({"Body":"Chiron"})),
            ("extra", json!(1)),
        ] {
            let mut value = base_position.clone();
            value[key] = bad;
            assert_value_err::<PredictivePosition>(&value);
        }
        let mut value = base_position.clone();
        value.as_object_mut().unwrap().remove("distance_au");
        assert_value_err::<PredictivePosition>(&value);

        // TransitChart.
        let base_transit = serde_json::to_value(&transit).unwrap();
        let mut value = base_transit.clone();
        value["schema_version"] = json!(2);
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        value["ayanamsha"] = json!({"model":"Lahiri","degrees":23.0});
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        value["positions"].as_array_mut().unwrap().reverse();
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        value["positions"][0]["origin"] = json!("Derived");
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        value["positions"] = json!([]);
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        value["aspects"][0]["transit_point"] = json!({"Body":"Pluto"});
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        if value["aspects"].as_array().unwrap().len() > 1 {
            value["aspects"].as_array_mut().unwrap().swap(0, 1);
            assert_value_err::<TransitChart>(&value);
        }
        let mut value = base_transit.clone();
        value["extra"] = json!(1);
        assert_value_err::<TransitChart>(&value);
        let mut value = base_transit.clone();
        value.as_object_mut().unwrap().remove("positions");
        assert_value_err::<TransitChart>(&value);

        let target = progressed_target(&natal, 10.0);
        let progressed = secondary_progressions(
            &natal,
            &ephemeris,
            target,
            &ProgressionOptions::new().angles(ProgressedAngles::DailyHouses),
        )
        .unwrap();
        let base_progressed = serde_json::to_value(&progressed).unwrap();
        let mut value = base_progressed.clone();
        value["schema_version"] = json!(2);
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value["age_years"] = json!("NaN");
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value["ayanamsha"] = json!({"model":"Lahiri","degrees":23.0});
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value["angles_mode"] = json!("None");
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value["houses"] = json!(null);
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value["positions"].as_array_mut().unwrap().reverse();
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value["extra"] = json!(1);
        assert_value_err::<ProgressedChart>(&value);
        let mut value = base_progressed.clone();
        value.as_object_mut().unwrap().remove("angles");
        assert_value_err::<ProgressedChart>(&value);

        let angle_values = progressed.angles().unwrap();
        let mut value = serde_json::to_value(angle_values).unwrap();
        value["descendant"] = json!(1.0);
        assert_value_err::<ProgressedAngleValues>(&value);
        let mut value = serde_json::to_value(angle_values).unwrap();
        value.as_object_mut().unwrap().remove("imum_coeli");
        assert_value_err::<ProgressedAngleValues>(&value);

        let directed =
            solar_arc_directions(&natal, &ephemeris, target, &SolarArcOptions::new()).unwrap();
        let base_directed = serde_json::to_value(&directed).unwrap();
        for (key, bad) in [
            ("schema_version", json!(2)),
            ("arc_degrees", json!(360.0)),
            ("arc_degrees", json!(-1.0)),
            ("arc_degrees", json!("NaN")),
            ("extra", json!(1)),
        ] {
            let mut value = base_directed.clone();
            value[key] = bad;
            assert_value_err::<DirectedChart>(&value);
        }
        let mut value = base_directed.clone();
        value["positions"].as_array_mut().unwrap().reverse();
        assert_value_err::<DirectedChart>(&value);
        let mut value = base_directed.clone();
        value["positions"][0]["origin"] = json!("Derived");
        value["positions"][0]["motion"] = json!("Direct");
        assert_value_err::<DirectedChart>(&value);
        let mut value = base_directed.clone();
        if !value["aspects"].as_array().unwrap().is_empty() {
            value["aspects"][0]["separation_degrees"] = json!(
                (value["aspects"][0]["separation_degrees"].as_f64().unwrap() + 1.0)
                    .rem_euclid(180.0)
            );
            assert_value_err::<DirectedChart>(&value);
            let mut value = base_directed.clone();
            value["aspects"][0]["first"] = json!({"Body":"Pluto"});
            assert_value_err::<DirectedChart>(&value);
        }
        let mut value = base_directed.clone();
        value.as_object_mut().unwrap().remove("positions");
        assert_value_err::<DirectedChart>(&value);

        let solar = solar_return(&natal, &ephemeris, 2024, &ReturnOptions::new()).unwrap();
        let base_return = serde_json::to_value(&solar).unwrap();
        for (key, bad) in [
            ("schema_version", json!(2)),
            ("deviation_arcsec", json!(648_001.0)),
            ("deviation_arcsec", json!("NaN")),
            ("kind", json!("Bogus")),
            ("extra", json!(1)),
        ] {
            let mut value = base_return.clone();
            value[key] = bad;
            assert_value_err::<ReturnChart>(&value);
        }
        let mut value = base_return.clone();
        value.as_object_mut().unwrap().remove("chart");
        assert_value_err::<ReturnChart>(&value);
        // Tampered embedded NatalChart must be rejected by its own serde.
        let mut value = base_return.clone();
        value["chart"]["schema_version"] = json!(2);
        assert_value_err::<ReturnChart>(&value);
        let mut value = base_return.clone();
        value["chart"]["ayanamsha"] = json!({"model":"Lahiri","degrees":23.0});
        assert_value_err::<ReturnChart>(&value);
        let mut value = base_return.clone();
        value["chart"]["aspects"][0]["orb_degrees"] = json!(-1.0);
        assert_value_err::<ReturnChart>(&value);
    }
}

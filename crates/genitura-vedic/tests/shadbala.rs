//! Интеграционные тесты Шадбалы и Дрик-балы (`docs/conventions/vedic.md`
//! §4.3–4.4, §6, §11; BPHS гл. 27).

use genitura_core::{
    Body, ChartPoint, EclipticLatitude, EclipticLongitude, Error, InputError, Motion, Node, Sign,
};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    CheshtaMotion, CheshtaSource, DrikBalaScheme, Graha, MissingCheshtaPolicy, MoolatrikonaScope,
    PointEphemeris, SaptavargajaDignity, SaptavargajaScheme, ShadbalaOptions, Vara, VedicChart,
    VedicOptions, YuddhaRule, shadbala,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn latitude(degrees: f64) -> EclipticLatitude {
    EclipticLatitude::from_degrees(degrees).expect("valid latitude")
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

const ALL_SEVEN: [Graha; 7] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
];

fn chart_from(lagna: f64, moment_iso: &str, placements: &[(Graha, f64)]) -> VedicChart {
    let points: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, degrees)| (point_for(graha), longitude(degrees)))
        .collect();
    VedicChart::from_placements(
        moment(moment_iso),
        longitude(lagna),
        &points,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

/// Контрольная карта: Лагна 0° Овна, все семь грах в точках экзальтации,
/// полдень субботы 2000-01-01 (UTC), окно дня 06:00–18:00, айанамша 0.
fn control_chart() -> VedicChart {
    chart_from(
        0.0,
        "2000-01-01T12:00:00",
        &[
            (Graha::Sun, 10.0),      // Aries 10 — exaltation
            (Graha::Moon, 33.0),     // Taurus 3 — exaltation
            (Graha::Mars, 298.0),    // Capricorn 28 — exaltation
            (Graha::Mercury, 165.0), // Virgo 15 — exaltation
            (Graha::Jupiter, 95.0),  // Cancer 5 — exaltation
            (Graha::Venus, 357.0),   // Pisces 27 — exaltation
            (Graha::Saturn, 200.0),  // Libra 20 — exaltation
        ],
    )
}

fn assert_close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{label}: expected {expected}, got {actual}"
    );
}

fn assert_invalid_field(error: Error, expected: &str) {
    match error {
        Error::Input(InputError::InvalidValue { field, .. })
        | Error::Input(InputError::NonFinite { field })
        | Error::Input(InputError::OutOfRange { field }) => assert_eq!(field, expected),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn control_chart_manual_sun_moon_mars_components_and_totals() {
    let chart = control_chart();
    let result = shadbala(&chart, &ShadbalaOptions::default()).expect("shadbala");
    assert_eq!(result.planets().len(), 7);
    for (index, graha) in ALL_SEVEN.iter().enumerate() {
        assert_eq!(result.planets()[index].graha(), *graha);
        assert_eq!(result.iter().nth(index).map(|p| p.graha()), Some(*graha));
    }
    // Узлы не входят в Шадбалу.
    assert!(result.planet(Graha::Rahu).is_none());
    assert!(result.planet(Graha::Ketu).is_none());
    assert!(result.yuddha_events().is_empty());

    // --- Солнце: ручной расчёт всех компонентов ---
    let sun = result.planet(Graha::Sun).expect("sun");
    assert_eq!(sun.sign(), Sign::Aries);
    assert_eq!(sun.house().get(), 1);
    assert_close(sun.sthana().uchcha_bala(), 60.0, "sun uchcha");
    // Саптаваргаджа: D1 Aries (great friend 20), D2/D3/D12 Leo (own 30),
    // D7 Gemini (enemy 4), D9 Cancer (great friend 20), D30 Sagittarius
    // (great friend 20) => 154.
    assert_close(sun.sthana().saptavargaja_bala(), 154.0, "sun saptavargaja");
    let parts = sun.sthana().saptavargaja_parts();
    assert_eq!(parts.len(), 7);
    let expected_parts = [
        (Sign::Aries, SaptavargajaDignity::GreatFriend, 20.0),
        (Sign::Leo, SaptavargajaDignity::OwnSign, 30.0),
        (Sign::Leo, SaptavargajaDignity::OwnSign, 30.0),
        (Sign::Gemini, SaptavargajaDignity::Enemy, 4.0),
        (Sign::Cancer, SaptavargajaDignity::GreatFriend, 20.0),
        (Sign::Leo, SaptavargajaDignity::OwnSign, 30.0),
        (Sign::Sagittarius, SaptavargajaDignity::GreatFriend, 20.0),
    ];
    for (part, (sign, dignity, virupas)) in parts.iter().zip(expected_parts) {
        assert_eq!(part.sign(), sign);
        assert_eq!(part.dignity(), dignity);
        assert_close(part.virupas(), virupas, "sun saptavargaja part");
    }
    assert_close(sun.sthana().ojayugmarasyamsa_bala(), 15.0, "sun ojayugma");
    assert_close(sun.sthana().kendradi_bala(), 60.0, "sun kendradi");
    assert_close(sun.sthana().drekkana_bala(), 0.0, "sun drekkana");
    assert_close(sun.sthana().total_virupas(), 289.0, "sun sthana total");
    assert_close(sun.sthana().total_rupas(), 289.0 / 60.0, "sun sthana rupas");

    // Диг-бала: слабейшая точка — середина 4-го знака (Рак 15° = 105°).
    assert_close(sun.dig_bala_virupas(), 95.0 / 3.0, "sun dig");

    // Кала: натхоннатха 60 (полдень), пакша 60-23/3=52.3333 (вредитель),
    // трибхага 60 (вторая треть дня), варша/маса 0, дина 0 (суббота —
    // Сатурн), хора 0 (хора Луны), аяна 70 (10° Овна, Солнце ×2).
    let kala = sun.kala();
    assert_close(kala.nathonnatha_bala(), 60.0, "sun nathonnatha");
    assert_close(kala.paksha_bala(), 60.0 - 23.0 / 3.0, "sun paksha");
    assert_close(kala.tribhaga_bala(), 60.0, "sun tribhaga");
    let vmdh = kala.varsha_masa_dina_hora();
    assert_close(vmdh.varsha_bala(), 0.0, "sun varsha");
    assert_close(vmdh.masa_bala(), 0.0, "sun masa");
    assert_close(vmdh.dina_bala(), 0.0, "sun dina");
    assert_close(vmdh.hora_bala(), 0.0, "sun hora");
    assert_eq!(vmdh.dina_lord(), Graha::Saturn);
    assert_eq!(vmdh.hora_lord(), Graha::Moon);
    assert_close(kala.ayana_bala(), 70.0, "sun ayana");
    assert_close(kala.yuddha_bala(), 0.0, "sun yuddha");
    assert_close(
        kala.total_virupas(),
        60.0 + (60.0 - 23.0 / 3.0) + 60.0 + 70.0,
        "sun kala total",
    );

    // Чешта Солнца = его аяна-бала.
    assert_close(sun.cheshta().virupas(), 70.0, "sun cheshta");
    assert_eq!(sun.cheshta().source(), CheshtaSource::SunAyana);

    assert_close(sun.naisargika_bala_virupas(), 60.0, "sun naisargika");

    // Дрик-бала Солнца (схема Bphs27_19): Марс -6.75, Меркурий +59.375,
    // Юпитер +15.625, Сатурн -10 => benefic 15, malefic 16.75, bonus 60,
    // итог 58.25.
    let drik = sun.drik();
    assert_close(drik.benefic_virupas(), 15.0, "sun drik benefic");
    assert_close(drik.malefic_virupas(), 16.75, "sun drik malefic");
    assert_close(drik.full_bonus_virupas(), 60.0, "sun drik bonus");
    assert_close(drik.total_virupas(), 58.25, "sun drik total");
    assert_close(drik.total_rupas(), 58.25 / 60.0, "sun drik rupas");
    assert_eq!(drik.aspects().len(), 4);
    let mars_aspect = drik
        .aspects()
        .iter()
        .find(|aspect| aspect.aspector() == Graha::Mars)
        .expect("mars aspect");
    assert!(!mars_aspect.benefic());
    assert_close(mars_aspect.sphuta_drishti_virupas(), 27.0, "mars aspect");
    assert_close(
        mars_aspect.contribution_virupas(),
        -6.75,
        "mars contribution",
    );
    let mercury_aspect = drik
        .aspects()
        .iter()
        .find(|aspect| aspect.aspector() == Graha::Mercury)
        .expect("mercury aspect");
    assert!(mercury_aspect.benefic());
    assert_close(
        mercury_aspect.sphuta_drishti_virupas(),
        47.5,
        "mercury aspect",
    );
    assert_close(
        mercury_aspect.contribution_virupas(),
        47.5 / 4.0 + 47.5,
        "mercury contribution",
    );

    // Итог Солнца: 289 + 95/3 + (60 + 157/3 + 60 + 70) + 70 + 60 + 58.25
    // = 751.25.
    assert_close(sun.total_virupas(), 751.25, "sun total");
    assert_close(sun.total_rupas(), 751.25 / 60.0, "sun total rupas");
    assert_close(sun.required_minimum_virupas(), 390.0, "sun required");
    assert_close(sun.required_minimum_rupas(), 6.5, "sun required rupas");
    assert_close(sun.ratio(), 751.25 / 390.0, "sun ratio");
    assert!(sun.is_strong());

    // --- Луна (частичный ручной контроль) ---
    let moon = result.planet(Graha::Moon).expect("moon");
    assert_close(moon.sthana().uchcha_bala(), 60.0, "moon uchcha");
    assert_close(moon.sthana().ojayugmarasyamsa_bala(), 30.0, "moon ojayugma");
    assert_close(moon.sthana().kendradi_bala(), 30.0, "moon kendradi");
    assert_close(moon.dig_bala_virupas(), 36.0, "moon dig");
    assert_close(moon.kala().nathonnatha_bala(), 0.0, "moon nathonnatha");
    assert_close(moon.kala().paksha_bala(), 46.0 / 3.0, "moon paksha");
    assert_close(moon.kala().tribhaga_bala(), 0.0, "moon tribhaga");
    assert_close(
        moon.kala().varsha_masa_dina_hora().hora_bala(),
        60.0,
        "moon hora",
    );
    assert_close(moon.kala().ayana_bala(), 13.9, "moon ayana");
    assert_close(moon.cheshta().virupas(), 46.0 / 3.0, "moon cheshta");
    assert_eq!(moon.cheshta().source(), CheshtaSource::MoonPaksha);
    assert_close(
        moon.naisargika_bala_virupas(),
        360.0 / 7.0,
        "moon naisargika",
    );

    // --- Марс (частичный ручной контроль) ---
    let mars = result.planet(Graha::Mars).expect("mars");
    assert_close(mars.sthana().uchcha_bala(), 60.0, "mars uchcha");
    assert_close(mars.sthana().kendradi_bala(), 60.0, "mars kendradi");
    assert_close(mars.sthana().drekkana_bala(), 0.0, "mars drekkana");
    assert_close(mars.dig_bala_virupas(), 167.0 / 3.0, "mars dig");
    assert_close(mars.kala().paksha_bala(), 60.0 - 23.0 / 3.0, "mars paksha");
    assert_close(mars.kala().ayana_bala(), 56.0 / 15.0, "mars ayana");
    // Данных о скорости нет — явный ноль и источник Missing.
    assert_close(mars.cheshta().virupas(), 0.0, "mars cheshta");
    assert_eq!(mars.cheshta().source(), CheshtaSource::Missing);
    assert_close(
        mars.naisargika_bala_virupas(),
        120.0 / 7.0,
        "mars naisargika",
    );

    // Инвариант сумм для всех семи грах.
    for planet in result.iter() {
        let expected = planet.sthana().total_virupas()
            + planet.dig_bala_virupas()
            + planet.kala().total_virupas()
            + planet.cheshta().virupas()
            + planet.naisargika_bala_virupas()
            + planet.drik().total_virupas();
        assert_close(planet.total_virupas(), expected, "component sum");
        let kala_expected = planet.kala().nathonnatha_bala()
            + planet.kala().paksha_bala()
            + planet.kala().tribhaga_bala()
            + planet.kala().varsha_masa_dina_hora().total_virupas()
            + planet.kala().ayana_bala()
            + planet.kala().yuddha_bala();
        assert_close(planet.kala().total_virupas(), kala_expected, "kala sum");
        let sthana_expected = planet.sthana().uchcha_bala()
            + planet.sthana().saptavargaja_bala()
            + planet.sthana().ojayugmarasyamsa_bala()
            + planet.sthana().kendradi_bala()
            + planet.sthana().drekkana_bala();
        assert_close(
            planet.sthana().total_virupas(),
            sthana_expected,
            "sthana sum",
        );
        let saptavargaja_parts_sum: f64 = planet
            .sthana()
            .saptavargaja_parts()
            .iter()
            .map(|part| part.virupas())
            .sum();
        assert_close(
            planet.sthana().saptavargaja_bala(),
            saptavargaja_parts_sum,
            "saptavargaja sum",
        );
        let drik = planet.drik();
        assert_close(
            drik.total_virupas(),
            drik.benefic_virupas() - drik.malefic_virupas() + drik.full_bonus_virupas(),
            "drik sum",
        );
    }
}

#[test]
fn saptavargaja_schemes_and_moolatrikona_scope() {
    let chart = control_chart();
    let sun_bphs = shadbala(&chart, &ShadbalaOptions::default())
        .expect("shadbala")
        .planet(Graha::Sun)
        .expect("sun")
        .sthana()
        .saptavargaja_bala();
    assert_close(sun_bphs, 154.0, "sun bphs ladder");

    let sripati_options =
        ShadbalaOptions::new().with_saptavargaja_scheme(SaptavargajaScheme::Sripati);
    let sun_sripati = shadbala(&chart, &sripati_options)
        .expect("shadbala")
        .planet(Graha::Sun)
        .expect("sun")
        .sthana()
        .saptavargaja_bala();
    assert_close(sun_sripati, 161.25, "sun sripati ladder");

    let all_vargas = ShadbalaOptions::new()
        .with_saptavargaja_scheme(SaptavargajaScheme::BphsSanthanam)
        .with_moolatrikona_scope(MoolatrikonaScope::AllVargas);
    let sun_all = shadbala(&chart, &all_vargas)
        .expect("shadbala")
        .planet(Graha::Sun)
        .expect("sun")
        .sthana()
        .saptavargaja_bala();
    assert_close(sun_all, 199.0, "sun moolatrikona in all vargas");
}

#[test]
fn dig_bala_at_strong_and_weak_houses() {
    // Лагна Овен; 4-й дом — Рак (середина 105°), 10-й — Козерог (середина 285°).
    // Солнце: сильно в 10-м, слабо в 4-м.
    let chart_weak = chart_from(
        0.0,
        "2000-01-01T12:00:00",
        &[
            (Graha::Sun, 105.0),
            (Graha::Moon, 33.0),
            (Graha::Mars, 298.0),
            (Graha::Mercury, 165.0),
            (Graha::Jupiter, 95.0),
            (Graha::Venus, 357.0),
            (Graha::Saturn, 200.0),
        ],
    );
    let weak = shadbala(&chart_weak, &ShadbalaOptions::default()).expect("shadbala");
    assert_close(
        weak.planet(Graha::Sun).unwrap().dig_bala_virupas(),
        0.0,
        "sun at weak house midpoint",
    );

    let chart_strong = chart_from(
        0.0,
        "2000-01-01T12:00:00",
        &[
            (Graha::Sun, 285.0),
            (Graha::Moon, 33.0),
            (Graha::Mars, 298.0),
            (Graha::Mercury, 165.0),
            (Graha::Jupiter, 95.0),
            (Graha::Venus, 357.0),
            (Graha::Saturn, 200.0),
        ],
    );
    let strong = shadbala(&chart_strong, &ShadbalaOptions::default()).expect("shadbala");
    assert_close(
        strong.planet(Graha::Sun).unwrap().dig_bala_virupas(),
        60.0,
        "sun at strong house midpoint",
    );

    // Юпитер сильнее всего в 1-м (Овен, середина 15°), слабее в 7-м (Весы 195°).
    let chart_jupiter_strong = chart_from(
        0.0,
        "2000-01-01T12:00:00",
        &[
            (Graha::Sun, 10.0),
            (Graha::Moon, 33.0),
            (Graha::Mars, 298.0),
            (Graha::Mercury, 165.0),
            (Graha::Jupiter, 15.0),
            (Graha::Venus, 357.0),
            (Graha::Saturn, 200.0),
        ],
    );
    let jupiter_strong =
        shadbala(&chart_jupiter_strong, &ShadbalaOptions::default()).expect("shadbala");
    assert_close(
        jupiter_strong
            .planet(Graha::Jupiter)
            .unwrap()
            .dig_bala_virupas(),
        60.0,
        "jupiter at 1st midpoint",
    );
}

#[test]
fn cheshta_sources_kendra_speed_grade_and_missing_policy() {
    let chart = control_chart();
    let default_result = shadbala(&chart, &ShadbalaOptions::default()).expect("shadbala");
    assert_eq!(
        default_result
            .planet(Graha::Sun)
            .unwrap()
            .cheshta()
            .source(),
        CheshtaSource::SunAyana
    );
    assert_eq!(
        default_result
            .planet(Graha::Moon)
            .unwrap()
            .cheshta()
            .source(),
        CheshtaSource::MoonPaksha
    );
    for graha in [
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
    ] {
        let cheshta = default_result.planet(graha).unwrap().cheshta();
        assert_close(cheshta.virupas(), 0.0, "missing cheshta");
        assert_eq!(cheshta.source(), CheshtaSource::Missing);
        assert!(cheshta.motion_state().is_none());
    }

    let strict = ShadbalaOptions::new().with_missing_cheshta(MissingCheshtaPolicy::Error);
    let error = shadbala(&chart, &strict).expect_err("missing cheshta error");
    assert_invalid_field(error, "shadbala.cheshta");

    // Точная формула по заданной кендре: 120 / 3 = 40.
    let kendra_options = ShadbalaOptions::new().with_cheshta_kendra(Graha::Mars, 120.0);
    let kendra_result = shadbala(&chart, &kendra_options).expect("shadbala");
    let mars = kendra_result.planet(Graha::Mars).unwrap();
    assert_close(mars.cheshta().virupas(), 40.0, "kendra cheshta");
    assert_eq!(mars.cheshta().source(), CheshtaSource::Kendra);
    assert!(mars.cheshta().motion_state().is_none());

    // Шкала движения по скорости и направлению.
    let chart = chart
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new()
                .with_speed_deg_per_day(Some(-0.3))
                .with_motion(Some(Motion::Retrograde)),
        )
        .unwrap()
        .with_point_ephemeris(
            point_for(Graha::Mercury),
            PointEphemeris::new()
                .with_speed_deg_per_day(Some(1.8))
                .with_motion(Some(Motion::Direct)),
        )
        .unwrap()
        .with_point_ephemeris(
            point_for(Graha::Jupiter),
            PointEphemeris::new()
                .with_speed_deg_per_day(Some(0.04))
                .with_motion(Some(Motion::Direct)),
        )
        .unwrap()
        .with_point_ephemeris(
            point_for(Graha::Venus),
            PointEphemeris::new()
                .with_speed_deg_per_day(Some(0.0))
                .with_motion(Some(Motion::Direct)),
        )
        .unwrap();
    let moved = shadbala(&chart, &ShadbalaOptions::default()).expect("shadbala");
    let mars = moved.planet(Graha::Mars).unwrap().cheshta();
    assert_eq!(mars.source(), CheshtaSource::SpeedGrade);
    assert_eq!(mars.motion_state(), Some(CheshtaMotion::Vakra));
    assert_close(mars.virupas(), 60.0, "mars retrograde");
    let mercury = moved.planet(Graha::Mercury).unwrap().cheshta();
    assert_eq!(mercury.motion_state(), Some(CheshtaMotion::Chara));
    assert_close(mercury.virupas(), 45.0, "mercury fast");
    let jupiter = moved.planet(Graha::Jupiter).unwrap().cheshta();
    assert_eq!(jupiter.motion_state(), Some(CheshtaMotion::Manda));
    assert_close(jupiter.virupas(), 30.0, "jupiter slow");
    let venus = moved.planet(Graha::Venus).unwrap().cheshta();
    assert_eq!(venus.motion_state(), Some(CheshtaMotion::Vikala));
    assert_close(venus.virupas(), 15.0, "venus stationary");
    let saturn = moved.planet(Graha::Saturn).unwrap().cheshta();
    assert_eq!(saturn.source(), CheshtaSource::Missing);
    assert_close(saturn.virupas(), 0.0, "saturn missing");

    // Явная кендра имеет приоритет над скоростью.
    let kendra_priority = shadbala(&chart, &kendra_options).expect("shadbala");
    let mars = kendra_priority.planet(Graha::Mars).unwrap().cheshta();
    assert_eq!(mars.source(), CheshtaSource::Kendra);
    assert_close(mars.virupas(), 40.0, "kendra priority");
}

#[test]
fn drik_bala_schemes_and_benefic_sign() {
    let chart = control_chart();
    let default = shadbala(&chart, &ShadbalaOptions::default()).expect("shadbala");
    let sun_default = default.planet(Graha::Sun).unwrap().drik();
    assert_close(sun_default.total_virupas(), 58.25, "drik default");

    let quarter_options = ShadbalaOptions::new().with_drik_scheme(DrikBalaScheme::QuarterOnly);
    let quarter = shadbala(&chart, &quarter_options).expect("shadbala");
    let sun_quarter = quarter.planet(Graha::Sun).unwrap().drik();
    assert_close(sun_quarter.full_bonus_virupas(), 0.0, "quarter no bonus");
    assert_close(sun_quarter.benefic_virupas(), 15.0, "quarter benefic");
    assert_close(sun_quarter.malefic_virupas(), 16.75, "quarter malefic");
    assert_close(
        sun_quarter.total_virupas(),
        -1.75,
        "quarter total can be negative",
    );
    assert_eq!(sun_quarter.aspects().len(), 4);

    // Меркурий как вредитель: четверть его аспекта уходит в минус,
    // но полный аспект по Bphs27_19 остаётся добавкой.
    let mercury_malefic = ShadbalaOptions::new().with_mercury_benefic(false);
    let result = shadbala(&chart, &mercury_malefic).expect("shadbala");
    let drik = result.planet(Graha::Sun).unwrap().drik();
    assert_close(drik.benefic_virupas(), 3.125, "mercury malefic benefic");
    assert_close(drik.malefic_virupas(), 28.625, "mercury malefic malefic");
    assert_close(drik.full_bonus_virupas(), 60.0, "mercury malefic bonus");
    assert_close(drik.total_virupas(), 34.5, "mercury malefic total");
}

#[test]
fn yuddha_bala_rules_and_conservation() {
    // Марс 10.0° Овна и Сатурн 10.5° Овна — в пределах 1°, остальные далеко.
    let base_placements = |mars: f64, saturn: f64, venus: f64| {
        vec![
            (Graha::Sun, 45.0),
            (Graha::Moon, 75.0),
            (Graha::Mars, mars),
            (Graha::Mercury, 135.0),
            (Graha::Jupiter, 165.0),
            (Graha::Venus, venus),
            (Graha::Saturn, saturn),
        ]
    };
    let chart = |placements: &[(Graha, f64)]| chart_from(0.0, "2000-01-01T12:00:00", placements);

    // Без широт и с выключенной юддхой поправок нет.
    let placements = base_placements(10.0, 10.5, 225.0);
    let no_lat_chart = chart(&placements);
    let default_result = shadbala(&no_lat_chart, &ShadbalaOptions::default()).expect("shadbala");
    assert!(default_result.yuddha_events().is_empty());
    for planet in default_result.iter() {
        assert_close(planet.kala().yuddha_bala(), 0.0, "no latitude no war");
    }

    let disabled_options = ShadbalaOptions::new().with_yuddha_rule(YuddhaRule::Disabled);
    let disabled = shadbala(&no_lat_chart, &disabled_options).expect("shadbala");
    assert!(disabled.yuddha_events().is_empty());

    // Сатурн севернее Марса — побеждает Сатурн; разница предварительных
    // Шадбал переносится победителю и вычитается у побеждённого.
    let war_chart = no_lat_chart
        .clone()
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new().with_latitude(Some(latitude(1.0))),
        )
        .unwrap()
        .with_point_ephemeris(
            point_for(Graha::Saturn),
            PointEphemeris::new().with_latitude(Some(latitude(2.0))),
        )
        .unwrap();
    let war = shadbala(&war_chart, &ShadbalaOptions::default()).expect("shadbala");
    assert_eq!(war.yuddha_events().len(), 1);
    let event = war.yuddha_events()[0];
    assert_eq!(event.first(), Graha::Mars);
    assert_eq!(event.second(), Graha::Saturn);
    assert_eq!(event.winner(), Graha::Saturn);
    let mars_before = disabled.planet(Graha::Mars).unwrap().total_virupas();
    let saturn_before = disabled.planet(Graha::Saturn).unwrap().total_virupas();
    let diff = (mars_before - saturn_before).abs();
    assert_close(event.adjustment_virupas(), diff, "yuddha difference");
    assert_close(
        war.planet(Graha::Mars).unwrap().total_virupas(),
        mars_before - diff,
        "loser total",
    );
    assert_close(
        war.planet(Graha::Saturn).unwrap().total_virupas(),
        saturn_before + diff,
        "winner total",
    );
    assert_close(
        war.planet(Graha::Mars).unwrap().kala().yuddha_bala(),
        -diff,
        "loser kala yuddha",
    );
    assert_close(
        war.planet(Graha::Saturn).unwrap().kala().yuddha_bala(),
        diff,
        "winner kala yuddha",
    );
    // Сумма итогов сохраняется (поправки взаимно гасятся).
    let sum_before: f64 = disabled.iter().map(|p| p.total_virupas()).sum();
    let sum_after: f64 = war.iter().map(|p| p.total_virupas()).sum();
    assert_close(sum_after, sum_before, "yuddha conserves total");

    // Венера побеждает, даже будучи южнее.
    let venus_placements = base_placements(10.0, 10.5, 10.7);
    let venus_chart = chart(&venus_placements)
        .with_point_ephemeris(
            point_for(Graha::Venus),
            PointEphemeris::new().with_latitude(Some(latitude(-2.0))),
        )
        .unwrap()
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new().with_latitude(Some(latitude(5.0))),
        )
        .unwrap()
        .with_point_ephemeris(
            point_for(Graha::Saturn),
            PointEphemeris::new().with_latitude(Some(latitude(4.0))),
        )
        .unwrap();
    let venus_result = shadbala(&venus_chart, &ShadbalaOptions::default()).expect("shadbala");
    assert_eq!(venus_result.yuddha_events().len(), 3);
    for event in venus_result.yuddha_events() {
        let involves_venus = event.first() == Graha::Venus || event.second() == Graha::Venus;
        if involves_venus {
            assert_eq!(event.winner(), Graha::Venus);
        } else {
            assert_eq!(event.first(), Graha::Mars);
            assert_eq!(event.second(), Graha::Saturn);
            // Mars 5°N севернее Saturn 4°N.
            assert_eq!(event.winner(), Graha::Mars);
        }
    }

    // Упрощённое правило по долготе: меньшая долгота побеждает.
    let lower_options = ShadbalaOptions::new().with_yuddha_rule(YuddhaRule::LowerLongitude);
    let lower = shadbala(&no_lat_chart, &lower_options).expect("shadbala");
    assert_eq!(lower.yuddha_events().len(), 1);
    assert_eq!(lower.yuddha_events()[0].winner(), Graha::Mars);
}

#[test]
fn time_context_overrides_dina_hora_tribhaga_and_varsha_masa() {
    let chart = control_chart();
    // Полночь: Солнце 0 натхоннатхи, Луна 60; ночь, вторая треть — Венера
    // получает трибхагу; хора Венеры (18-я от восхода в субботу).
    let midnight = ShadbalaOptions::new().with_hours_from_midnight(0.0);
    let result = shadbala(&chart, &midnight).expect("shadbala");
    let sun = result.planet(Graha::Sun).unwrap();
    assert_close(sun.kala().nathonnatha_bala(), 0.0, "midnight sun");
    assert_close(sun.kala().tribhaga_bala(), 0.0, "midnight sun tribhaga");
    let moon = result.planet(Graha::Moon).unwrap();
    assert_close(moon.kala().nathonnatha_bala(), 60.0, "midnight moon");
    let venus = result.planet(Graha::Venus).unwrap();
    assert_close(
        venus.kala().tribhaga_bala(),
        60.0,
        "night second third Venus",
    );
    // До восхода субботы вар-день ещё пятничный (Венера), а хора — Юпитера.
    assert_eq!(
        venus.kala().varsha_masa_dina_hora().dina_lord(),
        Graha::Venus
    );
    assert_close(
        venus.kala().varsha_masa_dina_hora().dina_bala(),
        45.0,
        "friday venus dina",
    );
    let jupiter_vmdh = result
        .planet(Graha::Jupiter)
        .unwrap()
        .kala()
        .varsha_masa_dina_hora();
    assert_eq!(jupiter_vmdh.hora_lord(), Graha::Jupiter);
    assert_close(jupiter_vmdh.hora_bala(), 60.0, "jupiter hora");
    assert_eq!(
        result
            .planet(Graha::Saturn)
            .unwrap()
            .kala()
            .varsha_masa_dina_hora()
            .dina_lord(),
        Graha::Venus
    );

    // Явный вар-день понедельник: дина-бала 45 у Луны, хора Меркурия.
    let monday = ShadbalaOptions::new()
        .with_hours_from_midnight(12.0)
        .with_vara(Vara::Monday)
        .with_varsha_lord(Some(Graha::Sun))
        .with_masa_lord(Some(Graha::Moon));
    let result = shadbala(&chart, &monday).expect("shadbala");
    let moon_vmdh = result
        .planet(Graha::Moon)
        .unwrap()
        .kala()
        .varsha_masa_dina_hora();
    assert_eq!(moon_vmdh.dina_lord(), Graha::Moon);
    assert_close(moon_vmdh.dina_bala(), 45.0, "monday moon dina");
    assert_close(moon_vmdh.masa_bala(), 30.0, "moon masa");
    assert_eq!(moon_vmdh.varsha_lord(), Some(Graha::Sun));
    assert_close(moon_vmdh.hora_bala(), 0.0, "moon hora monday noon");
    let mercury_vmdh = result
        .planet(Graha::Mercury)
        .unwrap()
        .kala()
        .varsha_masa_dina_hora();
    assert_eq!(mercury_vmdh.hora_lord(), Graha::Mercury);
    assert_close(mercury_vmdh.hora_bala(), 60.0, "mercury hora monday noon");
    let sun_vmdh = result
        .planet(Graha::Sun)
        .unwrap()
        .kala()
        .varsha_masa_dina_hora();
    assert_close(sun_vmdh.varsha_bala(), 15.0, "sun varsha");
    assert_close(sun_vmdh.masa_bala(), 0.0, "sun masa");

    // Восход в 06:00, рождение в 07:00 — первая треть дня (Меркурий).
    let early = ShadbalaOptions::new().with_hours_from_midnight(7.0);
    let result = shadbala(&chart, &early).expect("shadbala");
    assert_close(
        result
            .planet(Graha::Mercury)
            .unwrap()
            .kala()
            .tribhaga_bala(),
        60.0,
        "mercury first third",
    );
    assert_close(
        result.planet(Graha::Sun).unwrap().kala().tribhaga_bala(),
        0.0,
        "sun first third",
    );
}

#[test]
fn missing_graha_and_invalid_options_and_ephemeris_errors() {
    let chart = control_chart();

    // Отсутствующая граха — ошибка shadbala.graha.
    let partial = chart_from(
        0.0,
        "2000-01-01T12:00:00",
        &[(Graha::Sun, 10.0), (Graha::Moon, 33.0)],
    );
    let error = shadbala(&partial, &ShadbalaOptions::default()).expect_err("missing graha");
    assert_invalid_field(error, "shadbala.graha");

    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_hours_from_midnight(24.0),
    )
    .expect_err("hours 24");
    assert_invalid_field(error, "shadbala.hours_from_midnight");
    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_hours_from_midnight(f64::NAN),
    )
    .expect_err("hours NaN");
    assert_invalid_field(error, "shadbala.hours_from_midnight");
    let error = shadbala(&chart, &ShadbalaOptions::new().with_day_window(18.0, 6.0))
        .expect_err("reversed day window");
    assert_invalid_field(error, "shadbala.sunrise_hour");
    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_ayanamsa_deg(f64::INFINITY),
    )
    .expect_err("infinite ayanamsa");
    assert_invalid_field(error, "shadbala.ayanamsa_deg");
    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_cheshta_kendra(Graha::Mars, 360.0),
    )
    .expect_err("kendra 360");
    assert_invalid_field(error, "shadbala.cheshta_kendra");
    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_cheshta_kendra(Graha::Rahu, 120.0),
    )
    .expect_err("node kendra");
    assert_invalid_field(error, "shadbala.cheshta_kendra");
    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_varsha_lord(Some(Graha::Rahu)),
    )
    .expect_err("node varsha lord");
    assert_invalid_field(error, "shadbala.varsha_lord");
    let error = shadbala(
        &chart,
        &ShadbalaOptions::new().with_masa_lord(Some(Graha::Ketu)),
    )
    .expect_err("node masa lord");
    assert_invalid_field(error, "shadbala.masa_lord");

    // Негативные кейсы эфемеридных сведений.
    let error = chart
        .clone()
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new().with_distance_au(Some(-1.0)),
        )
        .expect_err("negative distance");
    assert_invalid_field(error, "vedic_point.distance_au");
    let error = chart
        .clone()
        .with_point_ephemeris(
            point_for(Graha::Mars),
            PointEphemeris::new().with_speed_deg_per_day(Some(f64::NAN)),
        )
        .expect_err("NaN speed");
    assert_invalid_field(error, "vedic_point.speed_deg_per_day");
    let error = chart
        .clone()
        .with_point_ephemeris(point_for(Graha::Rahu), PointEphemeris::new())
        .expect_err("point not in chart");
    assert_invalid_field(error, "vedic_chart.point");
    let error = chart
        .clone()
        .with_zodiac_offset_degrees(Some(f64::NAN))
        .expect_err("NaN offset");
    assert_invalid_field(error, "vedic_chart.zodiac_offset_deg");

    // Явный сдвиг зодиака карты участвует в аяна-бале.
    let chart_with_offset = chart
        .with_zodiac_offset_degrees(Some(80.0))
        .expect("offset");
    assert_eq!(chart_with_offset.zodiac_offset_degrees(), Some(80.0));
    let result = shadbala(&chart_with_offset, &ShadbalaOptions::default()).expect("shadbala");
    // 10° сидерического Овна + 80° = 90° тропических: летнее солнцестояние.
    assert_close(
        result.planet(Graha::Sun).unwrap().kala().ayana_bala(),
        120.0,
        "sun ayana with chart offset",
    );
    // Явная опция переопределяет сдвиг карты.
    let overridden = shadbala(
        &chart_with_offset,
        &ShadbalaOptions::new().with_ayanamsa_deg(0.0),
    )
    .expect("shadbala");
    assert_close(
        overridden.planet(Graha::Sun).unwrap().kala().ayana_bala(),
        70.0,
        "sun ayana override",
    );
}

#[test]
fn existing_strength_engine_unchanged_by_shadbala() {
    let chart = control_chart();
    let mars = genitura_vedic::graha_strength(&chart, Graha::Mars).expect("mars strength");
    assert_eq!(mars.dignity(), genitura_vedic::GrahaDignity::Exalted);
    assert_eq!(
        mars.factor_points(genitura_vedic::StrengthFactorKind::House),
        Some(3)
    );
    assert_eq!(
        mars.total(),
        mars.factors()
            .iter()
            .map(|factor| factor.points())
            .sum::<i32>()
    );
    let arudhas = genitura_vedic::arudha_padas(
        &chart,
        &genitura_vedic::ArudhaOptions::new()
            .with_co_lord_policy(genitura_vedic::CoLordPolicy::PrimaryOnly),
    )
    .expect("arudhas");
    assert_eq!(arudhas.signs().len(), 12);
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let json = serde_json::to_string(value).expect("serialize");
        let back: T = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(&back, value);
    }

    #[test]
    fn shadbala_options_and_result_serde_roundtrip() {
        assert_roundtrip(&ShadbalaOptions::default());
        let options = ShadbalaOptions::new()
            .with_hours_from_midnight(15.5)
            .with_day_window(5.5, 19.0)
            .with_vara(Vara::Thursday)
            .with_varsha_lord(Some(Graha::Jupiter))
            .with_masa_lord(Some(Graha::Venus))
            .with_ayanamsa_deg(23.85)
            .with_cheshta_kendra(Graha::Mars, 100.0)
            .with_mercury_benefic(false)
            .with_saptavargaja_scheme(SaptavargajaScheme::Sripati)
            .with_moolatrikona_scope(MoolatrikonaScope::AllVargas)
            .with_missing_cheshta(MissingCheshtaPolicy::Error)
            .with_yuddha_rule(YuddhaRule::LowerLongitude)
            .with_drik_scheme(DrikBalaScheme::QuarterOnly);
        assert_roundtrip(&options);

        let chart = control_chart();
        let result_options = options.with_missing_cheshta(MissingCheshtaPolicy::Zero);
        let result = shadbala(&chart, &result_options).expect("shadbala");
        assert_roundtrip(&result);
        assert_roundtrip(&result.options());
        for planet in result.iter() {
            assert_roundtrip(planet);
            assert_roundtrip(planet.sthana());
            assert_roundtrip(planet.kala());
            assert_roundtrip(planet.cheshta());
            assert_roundtrip(planet.drik());
            assert_roundtrip(planet.kala().varsha_masa_dina_hora());
            for part in planet.sthana().saptavargaja_parts() {
                assert_roundtrip(part);
            }
            for aspect in planet.drik().aspects() {
                assert_roundtrip(aspect);
            }
        }
        for value in [
            SaptavargajaScheme::BphsSanthanam,
            SaptavargajaScheme::Sripati,
        ] {
            assert_roundtrip(&value);
        }
        for value in [MoolatrikonaScope::D1Only, MoolatrikonaScope::AllVargas] {
            assert_roundtrip(&value);
        }
        for value in [MissingCheshtaPolicy::Zero, MissingCheshtaPolicy::Error] {
            assert_roundtrip(&value);
        }
        for value in [
            YuddhaRule::Disabled,
            YuddhaRule::NorthernLatitudeWithVenus,
            YuddhaRule::LowerLongitude,
        ] {
            assert_roundtrip(&value);
        }
        for value in [DrikBalaScheme::Bphs27_19, DrikBalaScheme::QuarterOnly] {
            assert_roundtrip(&value);
        }
        assert_roundtrip(&CheshtaMotion::Vakra);
        assert_roundtrip(&CheshtaSource::Missing);
        assert_roundtrip(&SaptavargajaDignity::GreatEnemy);
    }

    #[test]
    fn shadbala_options_and_result_negative_serde_cases() {
        let base = serde_json::to_value(ShadbalaOptions::default()).unwrap();
        for (key, bad) in [
            ("hours_from_midnight", json!(24.0)),
            ("hours_from_midnight", json!(-1.0)),
            ("sunrise_hour", json!(18.0)),
            ("sunset_hour", json!(6.0)),
            ("ayanamsa_deg", json!("NaN")),
            ("extra", json!(1)),
        ] {
            let mut value = base.clone();
            value[key] = bad;
            assert!(
                serde_json::from_value::<ShadbalaOptions>(value).is_err(),
                "field {key} should be rejected"
            );
        }
        let mut value = base.clone();
        value["varsha_lord"] = json!("Rahu");
        assert!(serde_json::from_value::<ShadbalaOptions>(value).is_err());
        let mut value = base.clone();
        value["cheshta_kendra_deg"][4] = json!(400.0);
        assert!(serde_json::from_value::<ShadbalaOptions>(value).is_err());
        let mut value = base.clone();
        value["cheshta_kendra_deg"][7] = json!(120.0);
        assert!(serde_json::from_value::<ShadbalaOptions>(value).is_err());
        let mut value = base;
        value["saptavargaja_scheme"] = json!("Unknown");
        assert!(serde_json::from_value::<ShadbalaOptions>(value).is_err());

        let chart = control_chart();
        let result = shadbala(&chart, &ShadbalaOptions::default()).expect("shadbala");
        let mut value = serde_json::to_value(&result).unwrap();
        value["extra"] = json!(1);
        assert!(serde_json::from_value::<genitura_vedic::Shadbala>(value).is_err());
        let mut value: Value = serde_json::to_value(&result).unwrap();
        value.as_object_mut().unwrap().remove("planets");
        assert!(serde_json::from_value::<genitura_vedic::Shadbala>(value).is_err());
    }

    #[test]
    fn vedic_chart_ephemeris_serde_roundtrip_and_backward_compatibility() {
        let chart = control_chart()
            .with_point_ephemeris(
                point_for(Graha::Mars),
                PointEphemeris::new()
                    .with_latitude(Some(latitude(1.5)))
                    .with_distance_au(Some(1.6))
                    .with_speed_deg_per_day(Some(-0.2))
                    .with_motion(Some(Motion::Retrograde)),
            )
            .unwrap()
            .with_zodiac_offset_degrees(Some(24.0))
            .unwrap();
        let mars = chart.point(point_for(Graha::Mars)).expect("mars point");
        assert_eq!(mars.latitude(), Some(latitude(1.5)));
        assert_eq!(mars.distance_au(), Some(1.6));
        assert_eq!(mars.speed_deg_per_day(), Some(-0.2));
        assert_eq!(mars.motion(), Some(Motion::Retrograde));
        assert_eq!(chart.zodiac_offset_degrees(), Some(24.0));
        let ephemeris = mars.ephemeris();
        assert_roundtrip(&ephemeris);
        assert_roundtrip(&chart);

        // Старый JSON без новых полей читается (serde default).
        let plain = control_chart();
        let mut value = serde_json::to_value(&plain).unwrap();
        for point in value["points"].as_array_mut().expect("points array") {
            let object = point.as_object_mut().expect("point object");
            object.remove("latitude");
            object.remove("distance_au");
            object.remove("speed_deg_per_day");
            object.remove("motion");
        }
        value.as_object_mut().unwrap().remove("zodiac_offset_deg");
        let restored: VedicChart = serde_json::from_value(value).expect("old json");
        assert_eq!(restored, plain);

        // Некорректные новые поля отклоняются.
        let mut value = serde_json::to_value(&plain).unwrap();
        value["points"][0]["speed_deg_per_day"] = json!("NaN");
        assert!(serde_json::from_value::<VedicChart>(value).is_err());
        let mut value = serde_json::to_value(&plain).unwrap();
        value["points"][0]["distance_au"] = json!(-1.0);
        assert!(serde_json::from_value::<VedicChart>(value).is_err());
        let mut value = serde_json::to_value(&plain).unwrap();
        value["zodiac_offset_deg"] = json!("NaN");
        assert!(serde_json::from_value::<VedicChart>(value).is_err());
    }
}

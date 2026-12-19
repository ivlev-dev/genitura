mod support;

use genitura_astro::apparent_position;
use genitura_chart::ChartOptions;
use genitura_core::{Body, ChartPoint, EphemerisError, Error};
use genitura_predictive::{
    ReturnKind, ReturnOptions, lunar_return, planetary_return, planetary_return_after,
    solar_return_after,
};
use support::{assert_within_arcsec, build_natal, moment_utc, open_vendor};

#[test]
fn planetary_returns_for_mars_jupiter_and_saturn_match_natal_longitude() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );

    // target выбран заведомо раньше соответствующего сидерического возврата,
    // чтобы поиск не проходил полный цикл до следующей петли.
    for (body, target_text, max_days) in [
        (Body::Mars, "2001-01-01T00:00:00", 1700.0),
        (Body::Jupiter, "2011-01-01T00:00:00", 4400.0),
        (Body::Saturn, "2028-01-01T00:00:00", 11000.0),
    ] {
        let target = moment_utc(target_text).utc();
        let natal_longitude = apparent_position(&ephemeris, natal.moment(), None, body)
            .expect("natal planet position")
            .longitude()
            .degrees();
        let result = planetary_return(&natal, &ephemeris, body, target, &ReturnOptions::default())
            .unwrap_or_else(|error| panic!("planetary return {body:?}: {error}"));

        assert_eq!(result.kind(), ReturnKind::Planetary(body));
        assert!(result.moment().utc().to_jd() >= target.to_jd() - 1e-9);
        let elapsed_days = result.moment().utc().to_jd() - target.to_jd();
        assert!(
            elapsed_days > 0.0 && elapsed_days < max_days,
            "{body:?} return elapsed {elapsed_days} days"
        );
        assert!(
            result.deviation_arcsec().abs() < 1.0,
            "{body:?} deviation {:.4}\"",
            result.deviation_arcsec()
        );

        let return_longitude = apparent_position(&ephemeris, result.moment(), None, body)
            .expect("return planet position")
            .longitude()
            .degrees();
        assert_within_arcsec(
            return_longitude,
            natal_longitude,
            1.0,
            "planetary return matches natal tropical longitude",
        );
        let return_chart_longitude = result
            .chart()
            .position(ChartPoint::Body(body))
            .expect("return chart contains body")
            .longitude()
            .degrees();
        assert_within_arcsec(
            return_chart_longitude,
            natal_longitude,
            1.0,
            "geocentric return chart longitude matches natal longitude",
        );

        let alias =
            planetary_return_after(&natal, &ephemeris, body, target, &ReturnOptions::default())
                .expect("alias planetary_return_after");
        assert_eq!(alias, result);
    }
}

#[test]
fn planetary_return_finds_first_crossing_even_when_retrograde() {
    let (_dir, ephemeris) = open_vendor();
    // Марс вблизи противостояния 28.08.2003 ретрограден: его долгота в
    // натальный момент пересекается обратным ходом. target взят раньше
    // этого пересечения (после станции 30.07.2003), поэтому первый возврат
    // после target — ретроградное пересечение ровно в натальный момент.
    let natal = build_natal(
        &ephemeris,
        "2003-08-28T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let target = moment_utc("2003-08-01T00:00:00").utc();
    let natal_speed = apparent_position(&ephemeris, natal.moment(), None, Body::Mars)
        .expect("natal Mars")
        .longitude_speed_deg_per_day();
    assert!(
        natal_speed < 0.0,
        "test requires retrograde Mars at natal moment"
    );

    let result = planetary_return(
        &natal,
        &ephemeris,
        Body::Mars,
        target,
        &ReturnOptions::default(),
    )
    .expect("retrograde Mars return");
    assert_eq!(result.kind(), ReturnKind::Planetary(Body::Mars));
    assert!(result.moment().utc().to_jd() >= target.to_jd());
    let delta_seconds =
        (result.moment().utc().to_jd() - natal.moment().utc().to_jd()).abs() * 86_400.0;
    assert!(
        delta_seconds < 2.0,
        "first crossing after target must be the retrograde crossing at natal moment, delta = {delta_seconds} s"
    );
    let speed = apparent_position(&ephemeris, result.moment(), None, Body::Mars)
        .expect("return Mars")
        .longitude_speed_deg_per_day();
    assert!(speed < 0.0, "expected retrograde crossing, speed = {speed}");
    assert!(result.deviation_arcsec().abs() < 1.0);
}

#[test]
fn planetary_return_delegates_sun_and_moon_and_reports_unavailable_body() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let target = moment_utc("2024-01-01T00:00:00").utc();

    let sun = planetary_return(
        &natal,
        &ephemeris,
        Body::Sun,
        target,
        &ReturnOptions::default(),
    )
    .expect("Sun return via planetary_return");
    let direct_sun = solar_return_after(&natal, &ephemeris, target, &ReturnOptions::default())
        .expect("solar_return_after");
    assert_eq!(sun.kind(), ReturnKind::Solar);
    assert_eq!(sun, direct_sun);

    let moon = planetary_return(
        &natal,
        &ephemeris,
        Body::Moon,
        target,
        &ReturnOptions::default(),
    )
    .expect("Moon return via planetary_return");
    let direct_moon =
        lunar_return(&natal, &ephemeris, target, &ReturnOptions::default()).expect("lunar_return");
    assert_eq!(moon.kind(), ReturnKind::Lunar);
    assert_eq!(moon, direct_moon);

    // Pluto исключён из конфигурации тестовой эфемериды.
    let error = planetary_return(
        &natal,
        &ephemeris,
        Body::Pluto,
        target,
        &ReturnOptions::default(),
    )
    .expect_err("Pluto must be unavailable");
    assert!(matches!(
        error,
        Error::Ephemeris(EphemerisError::UnsupportedBody {
            body: Body::Pluto,
            ..
        })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn planetary_return_kind_and_chart_serde_roundtrip_and_validation() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "2000-01-01T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let target = moment_utc("2001-01-01T00:00:00").utc();

    for kind in [
        ReturnKind::Solar,
        ReturnKind::Lunar,
        ReturnKind::Planetary(Body::Mars),
        ReturnKind::Planetary(Body::Pluto),
    ] {
        let json = serde_json::to_string(&kind).expect("serialize ReturnKind");
        let decoded: ReturnKind = serde_json::from_str(&json).expect("deserialize ReturnKind");
        assert_eq!(decoded, kind);
    }
    assert!(serde_json::from_str::<ReturnKind>(r#""Bogus""#).is_err());
    assert!(serde_json::from_str::<ReturnKind>(r#"{"Planetary":"Chiron"}"#).is_err());
    assert!(serde_json::from_str::<ReturnKind>(r#"{"Planetary":"Sun"}"#).is_err());
    assert!(serde_json::from_str::<ReturnKind>(r#"{"Planetary":"Moon"}"#).is_err());

    let mars = planetary_return(
        &natal,
        &ephemeris,
        Body::Mars,
        target,
        &ReturnOptions::default(),
    )
    .expect("Mars return");
    let value = serde_json::to_value(&mars).expect("serialize Mars return");
    let decoded: genitura_predictive::ReturnChart =
        serde_json::from_value(value.clone()).expect("deserialize Mars return");
    assert_eq!(decoded, mars);
    assert_eq!(decoded.kind(), ReturnKind::Planetary(Body::Mars));

    // Планетарный вид для Солнца/Луны не создаётся API и отвергается serde.
    for invalid_body in ["Sun", "Moon"] {
        let mut bad = value.clone();
        bad["kind"] = serde_json::json!({"Planetary": invalid_body});
        assert!(serde_json::from_value::<genitura_predictive::ReturnChart>(bad).is_err());
    }
    let mut bad = value;
    bad["kind"] = serde_json::json!({"Planetary": "Chiron"});
    assert!(serde_json::from_value::<genitura_predictive::ReturnChart>(bad).is_err());
}

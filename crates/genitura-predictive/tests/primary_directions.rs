mod support;

use std::collections::BTreeSet;

use genitura_astro::{
    armc, cartesian_to_spherical_degrees, ecliptic_to_equatorial, spherical_degrees_to_cartesian,
    true_obliquity_iau2006,
};
use genitura_chart::ChartOptions;
use genitura_core::{
    Ayanamsha, Body, ChartAngle, ChartPoint, DraconicNode, EphemerisPoint, Error, HouseSystem,
    InputError, LilithKind, PointSet, Zodiac,
};
use genitura_predictive::{
    DirectionKey, NAIBOD_DEGREES_PER_YEAR, PTOLEMY_DEGREES_PER_YEAR, PrimaryDirectionMethod,
    PrimaryDirectionOptions, TROPICAL_PROGRESSION_YEAR_DAYS, primary_directions,
};
use support::{assert_close, assert_within_arcsec, build_natal, normalize_360, open_vendor};

#[test]
fn default_directions_are_sorted_valid_and_dated() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = PrimaryDirectionOptions::default();
    assert_eq!(
        options.get_method(),
        PrimaryDirectionMethod::PlacidusSemiArc
    );
    assert_eq!(options.get_key(), DirectionKey::Naibod);
    let directions = primary_directions(&natal, &options).expect("default directions");
    assert!(!directions.is_empty());

    let birth_jd = natal.moment().utc().to_jd();
    for direction in &directions {
        assert_ne!(direction.promissor(), direction.significator());
        assert!(matches!(
            direction.significator(),
            ChartPoint::Angle(ChartAngle::Ascendant) | ChartPoint::Angle(ChartAngle::Midheaven)
        ));
        assert!(matches!(direction.promissor(), ChartPoint::Body(_)));
        assert_eq!(direction.method(), PrimaryDirectionMethod::PlacidusSemiArc);
        assert_eq!(direction.key(), DirectionKey::Naibod);
        assert!(direction.arc_degrees().is_finite());
        assert!((0.0..360.0).contains(&direction.arc_degrees()));
        assert!(direction.years().is_finite());
        assert!(direction.years() >= 0.0);
        assert!(direction.years() <= 100.0 + 1e-9);
        assert_close(
            direction.years(),
            direction.arc_degrees() / NAIBOD_DEGREES_PER_YEAR,
            1e-12,
            "years = arc / Naibod key",
        );
        assert_close(
            direction.date_utc().to_jd(),
            birth_jd + direction.years() * TROPICAL_PROGRESSION_YEAR_DAYS,
            1e-9,
            "date = birth + years * tropical year",
        );
        let debug = format!("{direction:?}");
        assert!(debug.contains("<redacted>"));
        assert!(!debug.contains("245"));
    }

    for pair in directions.windows(2) {
        let left = &pair[0];
        let right = &pair[1];
        let left_key = (
            left.date_utc().to_jd(),
            left.promissor(),
            left.significator(),
        );
        let right_key = (
            right.date_utc().to_jd(),
            right.promissor(),
            right.significator(),
        );
        assert!(left_key <= right_key, "directions must be sorted by date");
    }
}

#[test]
fn direction_keys_max_age_and_all_pairs() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );

    let all_options = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age");
    let all = primary_directions(&natal, &all_options).expect("all directions");
    assert_eq!(all.len(), 2 * 7);
    assert_eq!(PTOLEMY_DEGREES_PER_YEAR, 1.0);
    let mut pairs = BTreeSet::new();
    for direction in &all {
        assert_eq!(direction.key(), DirectionKey::Ptolemy);
        assert!(direction.years() <= 361.0);
        assert_close(
            direction.years(),
            direction.arc_degrees(),
            1e-12,
            "Ptolemy years = arc",
        );
        assert!(
            pairs.insert((direction.promissor(), direction.significator())),
            "each pair occurs once"
        );
    }

    let ptolemy_30 = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(30.0)
        .expect("max age");
    let naibod_30 = PrimaryDirectionOptions::default()
        .key(DirectionKey::Naibod)
        .max_age_years(30.0)
        .expect("max age");
    let dirs_pt = primary_directions(&natal, &ptolemy_30).expect("Ptolemy 30y");
    let dirs_naibod = primary_directions(&natal, &naibod_30).expect("Naibod 30y");
    assert!(!dirs_pt.is_empty());
    assert!(!dirs_naibod.is_empty());
    assert!(dirs_pt.len() >= dirs_naibod.len());
    for direction in &dirs_pt {
        assert!(direction.years() <= 30.0 + 1e-9);
        let Some(naibod_match) = dirs_naibod.iter().find(|candidate| {
            candidate.promissor() == direction.promissor()
                && candidate.significator() == direction.significator()
        }) else {
            // Пара с дугой > 30° по Птолемею отсутствует в Naibod-выборке.
            assert!(direction.arc_degrees() / NAIBOD_DEGREES_PER_YEAR > 30.0 - 1e-9);
            continue;
        };
        assert_close(
            naibod_match.arc_degrees(),
            direction.arc_degrees(),
            1e-9,
            "key does not change arc",
        );
        assert_close(
            direction.years(),
            naibod_match.years() * NAIBOD_DEGREES_PER_YEAR,
            1e-10,
            "Ptolemy years = Naibod years * Naibod rate",
        );
    }
    for direction in &dirs_naibod {
        assert!(direction.years() <= 30.0 + 1e-9);
    }

    let small_limit = PrimaryDirectionOptions::default()
        .max_age_years(5.0)
        .expect("max age");
    let dirs_small = primary_directions(&natal, &small_limit).expect("small filter");
    assert!(dirs_small.len() < dirs_naibod.len());
    assert!(
        dirs_small
            .iter()
            .all(|direction| direction.years() <= 5.0 + 1e-9)
    );
}

#[test]
fn directions_to_mc_and_asc_match_spherical_formulas_and_ignore_zodiac() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age");
    let directions = primary_directions(&natal, &options).expect("directions");
    let sun_to_mc = directions
        .iter()
        .find(|direction| {
            direction.promissor() == ChartPoint::Body(Body::Sun)
                && direction.significator() == ChartPoint::Angle(ChartAngle::Midheaven)
        })
        .expect("Sun to MC");
    let sun_to_asc = directions
        .iter()
        .find(|direction| {
            direction.promissor() == ChartPoint::Body(Body::Sun)
                && direction.significator() == ChartPoint::Angle(ChartAngle::Ascendant)
        })
        .expect("Sun to ASC");

    let phi_deg = natal.birth().observer().latitude().degrees();
    let ramc_deg = armc(natal.moment(), natal.birth().observer()).expect("ARMC");
    let obliquity = true_obliquity_iau2006(natal.moment().tt()).expect("obliquity");
    let sun = natal
        .position(ChartPoint::Body(Body::Sun))
        .expect("natal Sun");
    let tropical_longitude =
        sun.longitude().degrees() + natal.zodiac_offset_degrees().unwrap_or(0.0);
    let cartesian =
        spherical_degrees_to_cartesian(1.0, tropical_longitude, sun.latitude().degrees())
            .expect("spherical to cartesian");
    let equatorial = ecliptic_to_equatorial(cartesian, obliquity).expect("to equator");
    let spherical = cartesian_to_spherical_degrees(equatorial).expect("to spherical");
    let ra_deg = spherical.longitude_deg();
    let dec_deg = spherical.latitude_deg();
    let expected_mc = normalize_360(ra_deg - ramc_deg);
    let sin_ad = phi_deg.to_radians().tan() * dec_deg.to_radians().tan();
    let dsa = 90.0 + sin_ad.asin().to_degrees();
    let expected_asc = normalize_360(ra_deg - ramc_deg - dsa);
    assert_within_arcsec(
        sun_to_mc.arc_degrees(),
        expected_mc,
        1e-5,
        "Sun→MC equals RA(Sun) − ARMC",
    );
    assert_within_arcsec(
        sun_to_asc.arc_degrees(),
        expected_asc,
        1e-5,
        "Sun→ASC equals RA(Sun) − ARMC − DSA(Sun)",
    );

    // Тот же расчёт на сидерической и драконической карте даёт те же дуги:
    // тропическая долгота восстанавливается из позиции добавлением сдвига зодиака.
    for zodiac in [
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::TrueNorth),
    ] {
        let other = build_natal(
            &ephemeris,
            "1990-06-15T12:00:00",
            51.5,
            0.0,
            ChartOptions::new().zodiac(zodiac),
        );
        let other_directions = primary_directions(&other, &options).expect("zodiac directions");
        assert_eq!(other_directions.len(), directions.len());
        for (expected, actual) in directions.iter().zip(other_directions.iter()) {
            assert_eq!(expected.promissor(), actual.promissor());
            assert_eq!(expected.significator(), actual.significator());
            assert_close(
                actual.arc_degrees(),
                expected.arc_degrees(),
                1e-8,
                "zodiac must not change primary direction arc",
            );
            assert_close(
                actual.years(),
                expected.years(),
                1e-10,
                "zodiac must not change primary direction years",
            );
        }
    }
}

#[test]
fn custom_points_planet_to_planet_and_errors() {
    let (_dir, ephemeris) = open_vendor();
    let natal_points = PointSet::default_chart().with(EphemerisPoint::Lilith(LilithKind::True));
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().points(natal_points),
    );
    let options = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age")
        .significators(vec![
            ChartPoint::Angle(ChartAngle::Ascendant),
            ChartPoint::Angle(ChartAngle::Midheaven),
            ChartPoint::Body(Body::Moon),
        ])
        .expect("significators")
        .promissors(vec![
            ChartPoint::Body(Body::Mars),
            ChartPoint::Body(Body::Saturn),
            ChartPoint::Lilith(LilithKind::True),
        ])
        .expect("promissors");
    let directions = primary_directions(&natal, &options).expect("custom directions");
    assert_eq!(directions.len(), 9);
    assert!(directions.iter().any(|direction| {
        direction.promissor() == ChartPoint::Body(Body::Mars)
            && direction.significator() == ChartPoint::Body(Body::Moon)
    }));
    assert!(directions.iter().any(|direction| {
        direction.promissor() == ChartPoint::Lilith(LilithKind::True)
            && direction.significator() == ChartPoint::Body(Body::Moon)
    }));
    for direction in &directions {
        assert!(direction.arc_degrees().is_finite());
        assert!((0.0..360.0).contains(&direction.arc_degrees()));
    }

    // Отсутствующая в карте точка — типизированная ошибка Input.
    let default_natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let missing_options = PrimaryDirectionOptions::default()
        .promissors(vec![ChartPoint::Lilith(LilithKind::True)])
        .expect("promissors");
    let error = primary_directions(&default_natal, &missing_options)
        .expect_err("missing true Lilith must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "primary_directions.points",
            ..
        })
    ));

    // Циркумполярное Солнце на широте 70° вблизи летнего солнцестояния:
    // полудуга Плацида не определена.
    let polar = build_natal(
        &ephemeris,
        "1990-06-21T12:00:00",
        70.0,
        0.0,
        ChartOptions::new().house_system(HouseSystem::WholeSign),
    );
    let polar_order = PrimaryDirectionOptions::default()
        .promissors(vec![ChartPoint::Body(Body::Sun)])
        .expect("promissors");
    let error = primary_directions(&polar, &polar_order).expect_err("circumpolar point must fail");
    assert!(matches!(
        error,
        Error::Input(InputError::InvalidValue {
            field: "primary_directions.geometry",
            ..
        })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn primary_direction_serde_roundtrip_and_validation() {
    use genitura_predictive::{PrimaryDirection, PrimaryDirectionOptions};

    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let options = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age");
    let directions = primary_directions(&natal, &options).expect("directions");
    let direction = directions.first().expect("at least one direction");

    let value = serde_json::to_value(direction).expect("direction json");
    assert_eq!(value["schema_version"], 1);
    let back: PrimaryDirection = serde_json::from_value(value.clone()).expect("roundtrip");
    assert_eq!(&back, direction);

    let mut bad = value.clone();
    bad["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());

    let mut bad = value.clone();
    bad["arc_degrees"] = serde_json::json!(360.0);
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());

    let mut bad = value.clone();
    bad["years"] = serde_json::json!(123.0);
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());

    let mut bad = value.clone();
    bad["promissor"] = bad["significator"].clone();
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());

    let options_value = serde_json::to_value(&options).expect("options json");
    let options_back: PrimaryDirectionOptions =
        serde_json::from_value(options_value.clone()).expect("options roundtrip");
    assert_eq!(options_back, options);

    let mut bad = options_value.clone();
    bad["max_age_years"] = serde_json::json!(0.0);
    assert!(serde_json::from_value::<PrimaryDirectionOptions>(bad).is_err());

    let mut bad = options_value.clone();
    bad["promissors"] = serde_json::json!([]);
    assert!(serde_json::from_value::<PrimaryDirectionOptions>(bad).is_err());

    let mut bad = options_value;
    bad["unknown"] = serde_json::json!(true);
    assert!(serde_json::from_value::<PrimaryDirectionOptions>(bad).is_err());

    // Значения enum-ключей сериализуются строками и проверяются.
    assert_eq!(
        serde_json::to_value(DirectionKey::Naibod).expect("key json"),
        serde_json::json!("Naibod")
    );
    assert_eq!(
        serde_json::to_value(PrimaryDirectionMethod::PlacidusSemiArc).expect("method json"),
        serde_json::json!("PlacidusSemiArc")
    );

    // Новые опции (converse + аспектные лучи + орбис) и поля результата.
    let extended_options = options
        .clone()
        .direction_mode(genitura_predictive::DirectionMode::Both)
        .aspects(vec![
            genitura_predictive::DirectionAspect::Opposition,
            genitura_predictive::DirectionAspect::Square,
        ])
        .expect("aspects")
        .max_orb_degrees(Some(12.5))
        .expect("orb");
    let extended_value = serde_json::to_value(&extended_options).expect("extended json");
    let extended_back: PrimaryDirectionOptions =
        serde_json::from_value(extended_value.clone()).expect("extended roundtrip");
    assert_eq!(extended_back, extended_options);
    assert_eq!(
        serde_json::to_value(genitura_predictive::DirectionMode::Both).expect("mode json"),
        serde_json::json!("Both")
    );
    assert_eq!(
        serde_json::to_value(genitura_predictive::DirectionAspect::Trine).expect("aspect json"),
        serde_json::json!("Trine")
    );

    let extended_directions =
        primary_directions(&natal, &extended_options).expect("extended directions");
    let ray_direction = extended_directions
        .iter()
        .find(|direction| {
            direction.aspect() == genitura_predictive::DirectionAspect::Square
                && direction.direction_mode() == genitura_predictive::DirectionMode::Converse
        })
        .expect("square converse direction");
    let ray_value = serde_json::to_value(ray_direction).expect("ray direction json");
    let ray_back: PrimaryDirection =
        serde_json::from_value(ray_value.clone()).expect("ray direction roundtrip");
    assert_eq!(&ray_back, ray_direction);
    let mut bad = ray_value.clone();
    bad["aspect"] = serde_json::json!("Septile");
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());
    let mut bad = ray_value.clone();
    bad["ray_degrees"] = serde_json::json!(60.0);
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());
    let mut bad = ray_value;
    bad["direction_mode"] = serde_json::json!("Bogus");
    assert!(serde_json::from_value::<PrimaryDirection>(bad).is_err());

    for (key, bad_value) in [
        ("max_orb_degrees", serde_json::json!(-1.0)),
        ("max_orb_degrees", serde_json::json!(180.1)),
        ("max_orb_degrees", serde_json::json!("NaN")),
        ("aspects", serde_json::json!([])),
        ("aspects", serde_json::json!(["Square", "Square"])),
        ("aspects", serde_json::json!(["Novile"])),
        ("direction_mode", serde_json::json!("Bogus")),
    ] {
        let mut bad = extended_value.clone();
        bad[key] = bad_value;
        assert!(
            serde_json::from_value::<PrimaryDirectionOptions>(bad).is_err(),
            "invalid {key} must fail"
        );
    }
}

#[test]
fn converse_and_both_directions_are_complementary() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let base = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age");
    let direct = primary_directions(&natal, &base).expect("direct directions");
    assert_eq!(direct.len(), 14);
    assert!(direct.iter().all(|direction| {
        direction.direction_mode() == genitura_predictive::DirectionMode::Direct
            && direction.aspect() == genitura_predictive::DirectionAspect::Conjunction
            && direction.ray_degrees() == 0.0
    }));

    let converse_options = base
        .clone()
        .direction_mode(genitura_predictive::DirectionMode::Converse);
    let converse = primary_directions(&natal, &converse_options).expect("converse directions");
    assert_eq!(converse.len(), direct.len());
    for direction in &converse {
        assert_eq!(
            direction.direction_mode(),
            genitura_predictive::DirectionMode::Converse
        );
        let direct_match = direct
            .iter()
            .find(|candidate| {
                candidate.promissor() == direction.promissor()
                    && candidate.significator() == direction.significator()
                    && candidate.aspect() == direction.aspect()
                    && candidate.ray_degrees() == direction.ray_degrees()
            })
            .expect("converse matches a direct direction");
        let expected = if direct_match.arc_degrees() == 0.0 {
            0.0
        } else {
            360.0 - direct_match.arc_degrees()
        };
        assert_close(
            direction.arc_degrees(),
            expected,
            1e-9,
            "converse arc complements direct arc",
        );
        if direct_match.arc_degrees() > 0.0 {
            assert_close(
                direction.arc_degrees() + direct_match.arc_degrees(),
                360.0,
                1e-9,
                "direct + converse = 360",
            );
        }
    }

    let both_options = base
        .clone()
        .direction_mode(genitura_predictive::DirectionMode::Both);
    let both = primary_directions(&natal, &both_options).expect("both directions");
    assert_eq!(both.len(), direct.len() + converse.len());
    for expected in direct.iter().chain(converse.iter()) {
        assert!(
            both.iter().any(|candidate| candidate == expected),
            "Both must contain direct and converse entries"
        );
    }
}

#[test]
fn aspect_rays_include_both_symmetric_rays_and_orb_filter_is_monotone() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    let base = PrimaryDirectionOptions::default()
        .key(DirectionKey::Ptolemy)
        .max_age_years(361.0)
        .expect("max age");

    // Солнце к двум углам для четырёх аспектных лучей:
    // секстиль/квадрат/трин дают по два луча, оппозиция — один.
    let aspects = vec![
        genitura_predictive::DirectionAspect::Sextile,
        genitura_predictive::DirectionAspect::Square,
        genitura_predictive::DirectionAspect::Trine,
        genitura_predictive::DirectionAspect::Opposition,
    ];
    let ray_options = base
        .clone()
        .promissors(vec![ChartPoint::Body(Body::Sun)])
        .expect("promissors")
        .aspects(aspects)
        .expect("aspects");
    let rays = primary_directions(&natal, &ray_options).expect("ray directions");
    assert_eq!(rays.len(), 2 * (2 + 2 + 2 + 1));
    for direction in &rays {
        assert_ne!(
            direction.aspect(),
            genitura_predictive::DirectionAspect::Conjunction
        );
        match direction.aspect() {
            genitura_predictive::DirectionAspect::Opposition => {
                assert_eq!(direction.ray_degrees(), 180.0);
            }
            genitura_predictive::DirectionAspect::Sextile
            | genitura_predictive::DirectionAspect::Square
            | genitura_predictive::DirectionAspect::Trine => {
                assert_close(
                    direction.ray_degrees().abs(),
                    direction.aspect().exact_degrees(),
                    1e-12,
                    "ray magnitude matches aspect",
                );
            }
            _ => panic!("unexpected conjunction in ray-only options"),
        }
    }
    for aspect in [
        genitura_predictive::DirectionAspect::Sextile,
        genitura_predictive::DirectionAspect::Square,
        genitura_predictive::DirectionAspect::Trine,
    ] {
        assert!(rays.iter().any(|direction| direction.aspect() == aspect
            && direction.ray_degrees() == aspect.exact_degrees()));
        assert!(rays.iter().any(|direction| direction.aspect() == aspect
            && direction.ray_degrees() == -aspect.exact_degrees()));
    }

    let mixed = base
        .clone()
        .direction_mode(genitura_predictive::DirectionMode::Direct)
        .aspects(vec![
            genitura_predictive::DirectionAspect::Conjunction,
            genitura_predictive::DirectionAspect::Square,
            genitura_predictive::DirectionAspect::Opposition,
        ])
        .expect("mixed aspects");
    let unfiltered = primary_directions(&natal, &mixed).expect("unfiltered");
    assert_eq!(unfiltered.len(), 2 * 7 * (1 + 2 + 1));
    let full_orb = primary_directions(
        &natal,
        &mixed
            .clone()
            .max_orb_degrees(Some(180.0))
            .expect("valid full orb"),
    )
    .expect("full orb");
    assert_eq!(full_orb.len(), unfiltered.len());
    for direction in &full_orb {
        assert!(unfiltered.contains(direction));
    }
    let zero_orb = primary_directions(
        &natal,
        &mixed
            .clone()
            .max_orb_degrees(Some(0.0))
            .expect("valid zero orb"),
    )
    .expect("zero orb");
    assert!(zero_orb.len() <= unfiltered.len());
    for direction in &zero_orb {
        assert!(unfiltered.contains(direction));
    }
    assert!(mixed.clone().max_orb_degrees(Some(-0.001)).is_err());
}

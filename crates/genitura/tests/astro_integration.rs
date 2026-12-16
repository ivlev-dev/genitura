#![cfg(feature = "octant")]

use genitura::prelude::*;
use genitura::{armc, local_sidereal_time};

fn moment_utc(year: i32, month: u8, day: u8, hour: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, 0, 0).unwrap();
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap()
}

fn longitude_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

fn angular_separation_deg(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    let to_vec = |lon_deg: f64, lat_deg: f64| {
        let (sin_lat, cos_lat) = lat_deg.to_radians().sin_cos();
        let (sin_lon, cos_lon) = lon_deg.to_radians().sin_cos();
        [cos_lat * cos_lon, cos_lat * sin_lon, sin_lat]
    };
    let a = to_vec(lon1, lat1);
    let b = to_vec(lon2, lat2);
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos().to_degrees()
}

#[test]
fn full_astro_pipeline_with_octant_data() {
    let Some(data_dir) = std::env::var_os("GENITURA_TEST_DATA_DIR") else {
        eprintln!("skipping: GENITURA_TEST_DATA_DIR is not set");
        return;
    };
    let data_dir = std::path::PathBuf::from(data_dir);
    if !data_dir.is_dir() {
        eprintln!(
            "skipping: GENITURA_TEST_DATA_DIR does not point to a directory: {}",
            data_dir.display()
        );
        return;
    }

    let ephemeris = match OctantEphemeris::open(&data_dir) {
        Ok(ephemeris) => ephemeris,
        Err(error) => {
            eprintln!(
                "skipping: cannot open Octant data in {}: {error}",
                data_dir.display()
            );
            return;
        }
    };

    let moment = moment_utc(2000, 1, 1, 12);
    let latitude = GeographicLatitude::from_degrees(51.5).unwrap();
    let longitude = GeographicLongitude::from_degrees(0.0).unwrap();
    let observer = Observer::new(latitude, longitude, 0.0).unwrap();

    // Геоцентрическое видимое Солнце (Swiss 2.10.03: 280°22′08.11″).
    let sun_geo = apparent_position(&ephemeris, &moment, None, Body::Sun).unwrap();
    let sun_swiss = 280.368_919_675_343_25;
    let sun_diff = longitude_difference_arcsec(sun_geo.longitude().degrees(), sun_swiss);
    eprintln!(
        "Sun geocentric: lon={:.9} lat={:.9} dist={:.9} speed={:.9} motion={:?} diff={sun_diff:.3}\"",
        sun_geo.longitude().degrees(),
        sun_geo.latitude().degrees(),
        sun_geo.distance_au(),
        sun_geo.longitude_speed_deg_per_day(),
        sun_geo.motion()
    );
    assert!(sun_diff < 1.0, "Sun geocentric diff={sun_diff}\"");

    // Топоцентрическая Луна: параллакс ~0.5–1.2° относительно геоцентрической.
    let moon_geo = apparent_position(&ephemeris, &moment, None, Body::Moon).unwrap();
    let moon_topo = apparent_position(&ephemeris, &moment, Some(&observer), Body::Moon).unwrap();
    let separation = angular_separation_deg(
        moon_geo.longitude().degrees(),
        moon_geo.latitude().degrees(),
        moon_topo.longitude().degrees(),
        moon_topo.latitude().degrees(),
    );
    eprintln!(
        "Moon geocentric lon={:.9} topocentric lon={:.9} lat={:.9} parallax_sep={separation:.6}°",
        moon_geo.longitude().degrees(),
        moon_topo.longitude().degrees(),
        moon_topo.latitude().degrees()
    );
    assert!(moon_topo.longitude().degrees().is_finite());
    assert!((0.5..1.2).contains(&separation));

    // Звёздное время Гринвича на том же UT1 (Swiss sidtime при
    // UT1 = UTC + DUT1, DUT1 = +0.355097651 с): 280.4585560625…°.
    let sidereal = sidereal_time(&moment).unwrap();
    let gast_swiss = 280.458_556_062_519_5;
    let sid_diff = longitude_difference_arcsec(sidereal.gast_degrees(), gast_swiss);
    eprintln!(
        "GAST={:.9}° gast_diff={sid_diff:.3}\" lst_151={:.9}°",
        sidereal.gast_degrees(),
        local_sidereal_time(&moment, 151.2093).unwrap()
    );
    assert!(sid_diff < 0.1, "GAST diff={sid_diff}\"");
    assert!((0.0..360.0).contains(&sidereal.gast_degrees()));
    let sydney = Observer::new(
        GeographicLatitude::from_degrees(-33.8688).unwrap(),
        GeographicLongitude::from_degrees(151.2093).unwrap(),
        0.0,
    )
    .unwrap();
    let sydney_armc = armc(&moment, &sydney).unwrap();
    let sydney_lst = local_sidereal_time(&moment, 151.2093).unwrap();
    assert!((sydney_armc - sydney_lst).abs() < 1.0e-12);

    // Средний узел: Swiss 125.040646° на 2000-01-01 12:00 UT; истинный узел
    // (ELP2000-82B Octant vs Swiss Moshier) — в пределах нескольких угловых секунд.
    let mean_node = node_position(&ephemeris, &moment, Node::MeanNorth).unwrap();
    let mean_node_diff =
        longitude_difference_arcsec(mean_node.longitude().degrees(), 125.040_646_056_616_08);
    eprintln!(
        "Mean node: lon={:.9} speed={:.9} motion={:?} diff={mean_node_diff:.3}\"",
        mean_node.longitude().degrees(),
        mean_node.longitude_speed_deg_per_day().unwrap(),
        mean_node.motion()
    );
    assert!(mean_node_diff < 1.0, "mean node diff={mean_node_diff}\"");
    assert_eq!(mean_node.latitude().degrees(), 0.0);
    assert_eq!(mean_node.motion(), Some(Motion::Retrograde));

    let true_node = node_position(&ephemeris, &moment, Node::TrueNorth).unwrap();
    let true_node_swiss = 123.952_895_413_906_9;
    let true_node_diff =
        longitude_difference_arcsec(true_node.longitude().degrees(), true_node_swiss);
    eprintln!(
        "True node: lon={:.9} speed={:.9} motion={:?} diff={true_node_diff:.3}\"",
        true_node.longitude().degrees(),
        true_node.longitude_speed_deg_per_day().unwrap(),
        true_node.motion()
    );
    assert!(true_node_diff < 15.0, "true node diff={true_node_diff}\"");
    let true_south = node_position(&ephemeris, &moment, Node::TrueSouth).unwrap();
    assert!(
        longitude_difference_arcsec(
            true_south.longitude().degrees(),
            true_node.longitude().degrees() + 180.0
        ) < 1.0e-6
    );

    // Средняя Лилит: Swiss MEAN_APOG 263.4643327° на 2000-01-01 12:00 UT.
    let lilith = mean_lilith(&moment).unwrap();
    let lilith_diff =
        longitude_difference_arcsec(lilith.longitude().degrees(), 263.464_332_723_582_23);
    eprintln!(
        "Mean Lilith: lon={:.9} lat={:.9} speed={:.9} diff={lilith_diff:.3}\"",
        lilith.longitude().degrees(),
        lilith.latitude().degrees(),
        lilith.longitude_speed_deg_per_day().unwrap()
    );
    assert!(lilith_diff < 2.0, "mean Lilith diff={lilith_diff}\"");
    assert_eq!(lilith.motion(), Some(Motion::Direct));

    // Горизонтальные координаты Солнца при фактическом UT1 = UTC + DUT1
    // (Swiss azalt: az=179.217124429°, alt=15.461701059°; при UT1=UTC было
    // az=179.215712185°, alt=15.461688141°).
    let horizontal = horizontal_position(&ephemeris, &moment, &observer, Body::Sun).unwrap();
    let horizontal_az_diff =
        longitude_difference_arcsec(horizontal.azimuth_deg(), 179.217_124_428_559_37);
    let horizontal_alt_diff = (horizontal.altitude_deg() - 15.461_701_058_729_1).abs() * 3600.0;
    eprintln!(
        "Sun horizontal: az={:.9}° alt={:.9}° daz={horizontal_az_diff:.4}\" dalt={horizontal_alt_diff:.4}\"",
        horizontal.azimuth_deg(),
        horizontal.altitude_deg()
    );
    assert!(horizontal_az_diff < 1.0);
    assert!(horizontal_alt_diff < 1.0);

    // События горизонта за сутки 2000-01-01 в Гринвиче.
    let start = moment_utc(2000, 1, 1, 0).utc();
    let end = JulianDate::<Utc>::from_jd(start.to_jd() + 1.0).unwrap();
    let events = horizon_events(
        &ephemeris,
        &observer,
        Body::Sun,
        start,
        end,
        &HorizonOptions::default(),
    )
    .unwrap();
    eprintln!("Sun horizon events ({:?} warnings):", events.warnings.len());
    for event in &events.value {
        eprintln!("  {:?} jd_utc={:.8}", event.kind(), event.utc().to_jd());
    }
    let kinds: Vec<HorizonEventKind> = events.value.iter().map(|event| event.kind()).collect();
    assert!(kinds.contains(&HorizonEventKind::Rise));
    assert!(kinds.contains(&HorizonEventKind::Set));
    assert!(kinds.contains(&HorizonEventKind::UpperTransit));
    assert!(kinds.contains(&HorizonEventKind::LowerTransit));
    for window in events.value.windows(2) {
        assert!(window[0].utc().to_jd() <= window[1].utc().to_jd());
    }
    let find_kind = |kind: HorizonEventKind| {
        events
            .value
            .iter()
            .find(|event| event.kind() == kind)
            .map(|event| event.utc().to_jd())
            .unwrap()
    };
    // Swiss rise_trans (UT1) переведён в UTC вычитанием DUT1 = +0.3551 с:
    // rise≈2451544.83702556, set≈2451545.16765519. Отклонение rise/set ~24 с
    // из-за конвенционального порога −0.8333° против эффективного −0.883° Swiss.
    const DUT1_DAYS: f64 = 0.355_097_651 / 86_400.0;
    assert!(
        (find_kind(HorizonEventKind::Rise) - (2_451_544.837_029_67 - DUT1_DAYS)).abs() * 86_400.0
            < 60.0
    );
    assert!(
        (find_kind(HorizonEventKind::Set) - (2_451_545.167_659_30 - DUT1_DAYS)).abs() * 86_400.0
            < 60.0
    );
    assert!(
        (find_kind(HorizonEventKind::UpperTransit) - (2_451_545.002_282_35 - DUT1_DAYS)).abs()
            * 86_400.0
            < 2.0
    );
    assert!(
        (find_kind(HorizonEventKind::LowerTransit) - (2_451_544.502_116_65 - DUT1_DAYS)).abs()
            * 86_400.0
            < 2.0
    );
}

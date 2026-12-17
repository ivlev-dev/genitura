mod support;

use genitura_astro::{lilith_position, mean_lilith};
use genitura_chart::{ChartOptions, zodiac_offset_degrees};
use genitura_core::{
    Ayanamsha, ChartPoint, DraconicNode, EclipticLongitude, EphemerisPoint, LilithKind, PointSet,
    PositionOrigin, Zodiac,
};
use genitura_predictive::{
    ProgressionOptions, ReturnOptions, SolarArcOptions, TROPICAL_PROGRESSION_YEAR_DAYS,
    TransitOptions, secondary_progressions, solar_arc_directions, solar_return, transit_chart,
};
use genitura_time::Moment;
use support::{
    assert_within_arcsec, bodies_with_both_lilith, build_natal, default_body_points, moment_utc,
    normalize_360, open_vendor,
};

fn expected_lilith_longitude(
    ephemeris: &genitura_octant::OctantEphemeris,
    moment: &Moment,
    zodiac: Zodiac,
    kind: LilithKind,
) -> f64 {
    let position = lilith_position(ephemeris, moment, kind).expect("lilith position");
    let offset = zodiac_offset_degrees(ephemeris, moment, zodiac).expect("zodiac offset");
    normalize_360(position.longitude().degrees() - offset)
}

#[test]
fn transit_supports_true_lilith_in_all_zodiacs() {
    let (_dir, ephemeris) = open_vendor();
    let transit_moment = moment_utc("2000-01-01T12:00:00");
    let points = bodies_with_both_lilith();
    let aspect_options = genitura_core::AspectOptions::major()
        .include_angles(true)
        .include_lots(true)
        .include_nodes(true);

    let zodiacs = [
        Zodiac::Tropical,
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::TrueNorth),
    ];
    for zodiac in zodiacs {
        let natal = build_natal(
            &ephemeris,
            "1990-06-15T12:00:00",
            51.5,
            0.0,
            ChartOptions::new().zodiac(zodiac),
        );
        let options = TransitOptions::default()
            .points(points)
            .aspects(aspect_options.clone());
        let chart = transit_chart(&ephemeris, &natal, &transit_moment, None, &options)
            .expect("transit chart with true Lilith");

        let mean = chart
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .expect("transit mean Lilith");
        let true_lilith = chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("transit true Lilith");
        assert_eq!(mean.point(), ChartPoint::Lilith(LilithKind::Mean));
        assert_eq!(true_lilith.point(), ChartPoint::Lilith(LilithKind::True));
        assert_eq!(true_lilith.origin(), PositionOrigin::Derived);
        assert!(true_lilith.distance_au().is_none());

        let expected_mean =
            expected_lilith_longitude(&ephemeris, &transit_moment, zodiac, LilithKind::Mean);
        let expected_true =
            expected_lilith_longitude(&ephemeris, &transit_moment, zodiac, LilithKind::True);
        assert_within_arcsec(
            mean.longitude().degrees(),
            expected_mean,
            1e-6,
            "transit mean Lilith longitude",
        );
        assert_within_arcsec(
            true_lilith.longitude().degrees(),
            expected_true,
            1e-6,
            "transit true Lilith longitude",
        );
        assert!(mean.longitude().degrees().is_finite());
        assert!(true_lilith.longitude().degrees().is_finite());
        assert!(true_lilith.latitude().degrees().is_finite());
        assert!(
            true_lilith
                .longitude_speed_deg_per_day()
                .expect("speed")
                .is_finite()
        );
        assert!(true_lilith.motion().is_some());

        let separation = (true_lilith.longitude().degrees() - mean.longitude().degrees()).abs();
        let separation = separation.min(360.0 - separation);
        assert!(
            separation > 1e-6,
            "true Lilith must differ from mean Lilith: {separation} deg"
        );

        // Истинная Лилит участвует в аспектах как обычная точка.
        let true_aspects: Vec<_> = chart
            .aspects()
            .iter()
            .filter(|aspect| aspect.transit_point() == ChartPoint::Lilith(LilithKind::True))
            .collect();
        assert!(
            !true_aspects.is_empty(),
            "true Lilith should form at least one major aspect in {zodiac:?}"
        );
        for aspect in true_aspects {
            assert!(aspect.orb_degrees().is_finite());
            assert!(aspect.orb_degrees() >= 0.0);
            let Some(limit) = aspect_options.orb_degrees(aspect.kind()) else {
                panic!("aspect kind must be configured");
            };
            assert!(aspect.orb_degrees() <= limit + 1e-12);
        }
    }
}

#[test]
fn progressions_support_true_lilith_and_default_behaviour_is_unchanged() {
    let (_dir, ephemeris) = open_vendor();
    let birth = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );
    assert!(
        birth
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .is_some()
    );
    assert!(
        birth
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_none()
    );

    let target_jd = birth.moment().utc().to_jd() + 30.0 * TROPICAL_PROGRESSION_YEAR_DAYS;
    let target =
        genitura_core::JulianDate::<genitura_core::Utc>::from_jd(target_jd).expect("target");
    let zodiacs = [
        Zodiac::Tropical,
        Zodiac::Sidereal(Ayanamsha::Lahiri),
        Zodiac::Draconic(DraconicNode::MeanNorth),
    ];
    for zodiac in zodiacs {
        let natal = build_natal(
            &ephemeris,
            "1990-06-15T12:00:00",
            51.5,
            0.0,
            ChartOptions::new().zodiac(zodiac),
        );
        let options = ProgressionOptions::default().points(bodies_with_both_lilith());
        let progressed = secondary_progressions(&natal, &ephemeris, target, &options)
            .expect("progression with true Lilith");
        let mean = progressed
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .expect("progressed mean Lilith");
        let true_lilith = progressed
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("progressed true Lilith");
        let expected_mean =
            expected_lilith_longitude(&ephemeris, progressed.moment(), zodiac, LilithKind::Mean);
        let expected_true =
            expected_lilith_longitude(&ephemeris, progressed.moment(), zodiac, LilithKind::True);
        assert_within_arcsec(
            mean.longitude().degrees(),
            expected_mean,
            1e-6,
            "progressed mean Lilith longitude",
        );
        assert_within_arcsec(
            true_lilith.longitude().degrees(),
            expected_true,
            1e-6,
            "progressed true Lilith longitude",
        );
        assert!(true_lilith.latitude().degrees().is_finite());
        assert!(
            true_lilith
                .longitude_speed_deg_per_day()
                .expect("speed")
                .is_finite()
        );
        assert!(true_lilith.motion().is_some());
        let separation = (true_lilith.longitude().degrees() - mean.longitude().degrees()).abs();
        let separation = separation.min(360.0 - separation);
        assert!(separation > 1e-6);
    }

    // Без True набор позиций и поведение не изменились.
    let mean_points = default_body_points().with(EphemerisPoint::Lilith(LilithKind::Mean));
    let mean_options = TransitOptions::default()
        .points(mean_points)
        .aspects(genitura_core::AspectOptions::none());
    let transit_moment = moment_utc("2000-01-01T12:00:00");
    let chart = transit_chart(&ephemeris, &birth, &transit_moment, None, &mean_options)
        .expect("mean-only transit");
    assert_eq!(chart.positions().len(), 10);
    assert!(
        chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_none()
    );
    let mean = chart
        .position(ChartPoint::Lilith(LilithKind::Mean))
        .expect("mean Lilith");
    let expected_mean = mean_lilith(&transit_moment)
        .expect("mean_lilith")
        .longitude()
        .degrees();
    assert_within_arcsec(
        mean.longitude().degrees(),
        expected_mean,
        1e-6,
        "mean-only transit matches mean_lilith",
    );

    // Набор по умолчанию не содержит ни одной Лилит.
    let default_chart = transit_chart(
        &ephemeris,
        &birth,
        &transit_moment,
        None,
        &TransitOptions::default(),
    )
    .expect("default transit");
    assert_eq!(default_chart.positions().len(), 9);
    assert!(
        !default_chart
            .positions()
            .iter()
            .any(|position| matches!(position.point(), ChartPoint::Lilith(_)))
    );
}

#[test]
fn solar_return_and_solar_arc_shift_true_lilith() {
    let (_dir, ephemeris) = open_vendor();
    let natal = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new(),
    );

    // Solar return: PointSet из ReturnOptions::chart_options передаётся в
    // NatalChart и поддерживает истинную Лилит.
    let points = PointSet::default_chart().with(EphemerisPoint::Lilith(LilithKind::True));
    let options = ReturnOptions::default().chart_options(ChartOptions::new().points(points));
    let solar = solar_return(&natal, &ephemeris, 2024, &options).expect("solar return");
    let chart = solar.chart();
    assert!(
        chart
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .is_some()
    );
    let return_true = chart
        .position(ChartPoint::Lilith(LilithKind::True))
        .expect("solar return true Lilith");
    assert_eq!(return_true.origin(), PositionOrigin::Derived);
    assert!((1..=12).contains(&return_true.house().get()));
    assert!(return_true.longitude_speed_deg_per_day().is_some());
    assert!(return_true.motion().is_some());
    let expected =
        expected_lilith_longitude(&ephemeris, chart.moment(), chart.zodiac(), LilithKind::True);
    assert_within_arcsec(
        return_true.longitude().degrees(),
        expected,
        1e-6,
        "solar return true Lilith longitude",
    );

    // По умолчанию (без явного PointSet) True в карте возврата отсутствует.
    let default_return = solar_return(&natal, &ephemeris, 2024, &ReturnOptions::default())
        .expect("default solar return");
    assert!(
        default_return
            .chart()
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_none()
    );
    assert!(
        default_return
            .chart()
            .position(ChartPoint::Lilith(LilithKind::Mean))
            .is_some()
    );

    // Солнечные дирекции сдвигают натальную истинную Лилит вместе со всеми
    // позициями.
    let natal_with_true = build_natal(
        &ephemeris,
        "1990-06-15T12:00:00",
        51.5,
        0.0,
        ChartOptions::new().points(points),
    );
    let target = genitura_core::JulianDate::<genitura_core::Utc>::from_jd(
        natal_with_true.moment().utc().to_jd() + 30.0 * TROPICAL_PROGRESSION_YEAR_DAYS,
    )
    .expect("target");
    let directed = solar_arc_directions(
        &natal_with_true,
        &ephemeris,
        target,
        &SolarArcOptions::default(),
    )
    .expect("solar arc directions");
    assert_eq!(
        directed.positions().len(),
        natal_with_true.positions().len()
    );
    for kind in [LilithKind::Mean, LilithKind::True] {
        let point = ChartPoint::Lilith(kind);
        let original = natal_with_true.position(point).expect("natal Lilith");
        let shifted = directed.position(point).expect("directed Lilith");
        let expected_longitude = EclipticLongitude::from_degrees(
            original.longitude().degrees() + directed.arc_degrees(),
        )
        .expect("shifted longitude");
        assert_within_arcsec(
            shifted.longitude().degrees(),
            expected_longitude.degrees(),
            1e-9,
            "solar arc shifted Lilith longitude",
        );
        assert_eq!(shifted.latitude(), original.latitude());
        assert!(shifted.longitude_speed_deg_per_day().is_none());
        assert!(shifted.motion().is_none());
        assert!(shifted.distance_au().is_none());
        assert_eq!(shifted.origin(), PositionOrigin::Derived);
    }
    let shifted_true = directed
        .position(ChartPoint::Lilith(LilithKind::True))
        .expect("directed true");
    let shifted_mean = directed
        .position(ChartPoint::Lilith(LilithKind::Mean))
        .expect("directed mean");
    let separation = (shifted_true.longitude().degrees() - shifted_mean.longitude().degrees())
        .abs()
        .min(
            360.0 - (shifted_true.longitude().degrees() - shifted_mean.longitude().degrees()).abs(),
        );
    assert!(separation > 1e-6);
    // Натальные позиции не мутируют.
    assert!(
        natal_with_true
            .position(ChartPoint::Lilith(LilithKind::True))
            .is_some()
    );
}

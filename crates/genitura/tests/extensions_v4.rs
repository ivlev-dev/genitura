//! Интеграционные тесты фасада расширений v0.4: экспорт гелиоцентрических
//! положений через корень/prelude, профили минорных аспектов и константы
//! орбисов, семь герметических жребиев и лимит `Positions` (30).
//!
//! Не требует файлов Octant и `GENITURA_TEST_DATA_DIR`: гелиоцентрический
//! сценарий использует маленькую синтетическую эфемериду.

#![forbid(unsafe_code)]

use genitura::prelude::*;
use genitura::{
    Accuracy, BarycentricState, BodyInfo, EphemerisError, EphemerisInfo, Error, Tdb, ValidityWindow,
};

const ALL_LOTS: [LotKind; 7] = [
    LotKind::Fortune,
    LotKind::Spirit,
    LotKind::Eros,
    LotKind::Victory,
    LotKind::Necessity,
    LotKind::Courage,
    LotKind::Nemesis,
];

const ALL_ASPECTS: [AspectKind; 11] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

const MINOR_ASPECTS: [AspectKind; 6] = [
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

struct SyntheticHeliocentric {
    info: EphemerisInfo,
    infos: Vec<BodyInfo>,
    base_tdb: f64,
    sun: BarycentricState,
    venus: BarycentricState,
}

impl SyntheticHeliocentric {
    fn new(base_tdb: f64) -> Self {
        let validity = ValidityWindow::new(
            JulianDate::<Tdb>::from_jd(base_tdb - 100.0).expect("finite"),
            JulianDate::<Tdb>::from_jd(base_tdb + 100.0).expect("finite"),
        )
        .expect("validity");
        let sun = BarycentricState::new([10.0, -2.0, 0.5], [0.01, 0.02, -0.005]).expect("sun");
        let venus = BarycentricState::new([11.0, -1.5, 0.6], [0.02, 0.25, -0.005]).expect("venus");
        let infos = [Body::Sun, Body::Venus]
            .into_iter()
            .map(|body| {
                BodyInfo::new(body, "SYNTHETIC_TEST", validity, Accuracy::unspecified())
                    .expect("body info")
            })
            .collect();
        let info = EphemerisInfo::new(
            "synthetic",
            "facade extensions test ephemeris",
            None,
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("info");
        Self {
            info,
            infos,
            base_tdb,
            sun,
            venus,
        }
    }

    fn propagate(state: BarycentricState, dt: f64) -> BarycentricState {
        let position = state.position_au();
        let velocity = state.velocity_au_per_day();
        BarycentricState::new(
            [
                position[0] + velocity[0] * dt,
                position[1] + velocity[1] * dt,
                position[2] + velocity[2] * dt,
            ],
            velocity,
        )
        .expect("propagated state")
    }
}

impl Ephemeris for SyntheticHeliocentric {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.infos.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, _time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        Err(EphemerisError::UnsupportedBody {
            body: Body::Moon,
            engine: self.info.engine().to_owned(),
        })
    }

    fn moon_geocentric_state(
        &self,
        _time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        Err(EphemerisError::UnsupportedBody {
            body: Body::Moon,
            engine: self.info.engine().to_owned(),
        })
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let dt = time.to_jd() - self.base_tdb;
        match body {
            Body::Sun => Ok(Self::propagate(self.sun, dt)),
            Body::Venus => Ok(Self::propagate(self.venus, dt)),
            _ => Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            }),
        }
    }

    fn states_into(
        &self,
        body: Body,
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        if out.len() != times.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: times.len(),
                found: out.len(),
            });
        }
        for (slot, &time) in out.iter_mut().zip(times) {
            *slot = self.state(body, time)?;
        }
        Ok(())
    }

    fn states_for_bodies_into(
        &self,
        bodies: &[Body],
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        let expected =
            times
                .len()
                .checked_mul(bodies.len())
                .ok_or(EphemerisError::LengthMismatch {
                    expected: usize::MAX,
                    found: out.len(),
                })?;
        if out.len() != expected {
            return Err(EphemerisError::LengthMismatch {
                expected,
                found: out.len(),
            });
        }
        for (time_index, &time) in times.iter().enumerate() {
            for (body_index, &body) in bodies.iter().enumerate() {
                out[time_index * bodies.len() + body_index] = self.state(body, time)?;
            }
        }
        Ok(())
    }
}

type HeliocentricFn =
    fn(&dyn Ephemeris, &Moment, Body, HeliocentricFrame) -> Result<HeliocentricPosition, Error>;
type HeliocentricBatchFn = fn(
    &dyn Ephemeris,
    &[Moment],
    &[Body],
    HeliocentricFrame,
) -> Result<Vec<HeliocentricPosition>, Error>;

#[test]
fn heliocentric_types_and_functions_are_exported_from_root_and_prelude() {
    let from_root: HeliocentricFn = genitura::heliocentric_position;
    let from_prelude: HeliocentricFn = heliocentric_position;
    assert!(std::ptr::fn_addr_eq(from_root, from_prelude));

    let batch_root: HeliocentricBatchFn = genitura::heliocentric_positions;
    let batch_prelude: HeliocentricBatchFn = heliocentric_positions;
    assert!(std::ptr::fn_addr_eq(batch_root, batch_prelude));

    let root_frame: HeliocentricFrame = genitura::HeliocentricFrame::EclipticJ2000;
    let prelude_frame: HeliocentricFrame = HeliocentricFrame::TrueEclipticOfDate;
    assert_ne!(root_frame, prelude_frame);

    let position: HeliocentricPosition = genitura::prelude::HeliocentricPosition::new(
        EclipticLongitude::from_degrees(45.0).expect("longitude"),
        EclipticLatitude::from_degrees(1.0).expect("latitude"),
        0.72,
        1.6,
        root_frame,
    )
    .expect("valid heliocentric position");
    assert_eq!(position.motion(), Motion::Direct);
    assert_eq!(position.frame(), HeliocentricFrame::EclipticJ2000);
    assert_eq!(position.distance_au(), 0.72);
}

#[test]
fn synthetic_heliocentric_geometry_via_facade() {
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let ephemeris = SyntheticHeliocentric::new(moment.tdb().to_jd());

    let j2000 = heliocentric_position(
        &ephemeris,
        &moment,
        Body::Venus,
        HeliocentricFrame::EclipticJ2000,
    )
    .expect("heliocentric Venus");
    // r = venus - sun = [1.0, 0.5, 0.1]; v = [0.01, 0.23, 0.0].
    let expected_lon = 0.5_f64.atan2(1.0).to_degrees();
    let expected_lat = (0.1_f64 / (1.0_f64 + 0.25 + 0.01).sqrt())
        .asin()
        .to_degrees();
    let expected_dist = (1.0_f64 + 0.25 + 0.01).sqrt();
    assert!((j2000.longitude().degrees() - expected_lon).abs() < 1e-12);
    assert!((j2000.latitude().degrees() - expected_lat).abs() < 1e-12);
    assert!((j2000.distance_au() - expected_dist).abs() < 1e-12);
    assert_eq!(j2000.frame(), HeliocentricFrame::EclipticJ2000);
    assert_eq!(j2000.motion(), Motion::Direct);

    let of_date = heliocentric_position(
        &ephemeris,
        &moment,
        Body::Venus,
        HeliocentricFrame::TrueEclipticOfDate,
    )
    .expect("heliocentric Venus of date");
    assert_eq!(of_date.frame(), HeliocentricFrame::TrueEclipticOfDate);
    assert!((of_date.distance_au() - expected_dist).abs() < 1e-12);

    let batch = heliocentric_positions(
        &ephemeris,
        std::slice::from_ref(&moment),
        &[Body::Venus],
        HeliocentricFrame::EclipticJ2000,
    )
    .expect("heliocentric batch");
    assert_eq!(batch, vec![j2000]);

    match heliocentric_position(
        &ephemeris,
        &moment,
        Body::Sun,
        HeliocentricFrame::EclipticJ2000,
    ) {
        Err(Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine })) => {
            assert_eq!(body, Body::Sun);
            assert_eq!(engine, "synthetic");
        }
        other => panic!("expected UnsupportedBody for Sun, got {other:?}"),
    }
}

#[test]
fn aspect_profiles_and_default_orb_constants_are_available_from_prelude() {
    let default = AspectOptions::default();
    let major = AspectOptions::major();
    assert_eq!(default, major);

    let expected = [
        (AspectKind::Conjunction, DEFAULT_ORB_CONJUNCTION_DEG, 8.0),
        (AspectKind::Sextile, DEFAULT_ORB_SEXTILE_DEG, 5.0),
        (AspectKind::Square, DEFAULT_ORB_SQUARE_DEG, 7.0),
        (AspectKind::Trine, DEFAULT_ORB_TRINE_DEG, 7.0),
        (AspectKind::Opposition, DEFAULT_ORB_OPPOSITION_DEG, 8.0),
        (AspectKind::Semisextile, DEFAULT_ORB_SEMISEXTILE_DEG, 2.0),
        (AspectKind::Semisquare, DEFAULT_ORB_SEMISQUARE_DEG, 2.0),
        (AspectKind::Quintile, DEFAULT_ORB_QUINTILE_DEG, 1.5),
        (
            AspectKind::Sesquiquadrate,
            DEFAULT_ORB_SESQUIQUADRATE_DEG,
            2.0,
        ),
        (AspectKind::Biquintile, DEFAULT_ORB_BIQUINTILE_DEG, 1.5),
        (AspectKind::Quincunx, DEFAULT_ORB_QUINCUNX_DEG, 3.0),
    ];
    assert_eq!(expected.len(), ALL_ASPECTS.len());

    let minor = AspectOptions::minor();
    let all = AspectOptions::all();
    let none = AspectOptions::none();
    for (kind, constant, value) in expected {
        assert_eq!(constant, value, "{kind:?}");
        assert_eq!(default.orb_degrees(kind), major.orb_degrees(kind));
        if MINOR_ASPECTS.contains(&kind) {
            assert_eq!(default.orb_degrees(kind), None, "{kind:?}");
            assert_eq!(minor.orb_degrees(kind), Some(value), "{kind:?}");
        } else {
            assert_eq!(default.orb_degrees(kind), Some(value), "{kind:?}");
            assert_eq!(minor.orb_degrees(kind), None, "{kind:?}");
        }
        assert_eq!(all.orb_degrees(kind), Some(value), "{kind:?}");
        assert_eq!(none.orb_degrees(kind), None, "{kind:?}");
    }
    assert_eq!(AspectOptions::default(), major);
    // Профили включают ровно заявленные виды аспектов: minor() — 6 минорных,
    // all() — 11 (мажорные + минорные), default остаётся major().
    assert_eq!(
        ALL_ASPECTS
            .iter()
            .filter(|kind| minor.orb_degrees(**kind).is_some())
            .count(),
        MINOR_ASPECTS.len()
    );
    assert_eq!(
        ALL_ASPECTS
            .iter()
            .filter(|kind| major.orb_degrees(**kind).is_some())
            .count(),
        5
    );
    assert_eq!(
        ALL_ASPECTS
            .iter()
            .filter(|kind| all.orb_degrees(**kind).is_some())
            .count(),
        ALL_ASPECTS.len()
    );
    for options in [&default, &minor, &all] {
        assert!(!options.includes_angles());
        assert!(!options.includes_nodes());
        assert!(!options.includes_lots());
    }
}

#[test]
fn seven_hermetic_lots_are_exported_and_canonically_ordered() {
    let mut sorted = ALL_LOTS;
    sorted.sort();
    assert_eq!(sorted, ALL_LOTS);
    let points: Vec<ChartPoint> = ALL_LOTS.iter().map(|&lot| ChartPoint::Lot(lot)).collect();
    assert!(points.windows(2).all(|pair| pair[0] < pair[1]));

    for lot in ALL_LOTS {
        let root_point = genitura::ChartPoint::Lot(lot);
        let prelude_point = ChartPoint::Lot(lot);
        assert_eq!(root_point, prelude_point);
        assert!(!format!("{lot:?}").is_empty());
    }
}

#[test]
fn positions_limit_allows_all_thirty_chart_points() {
    let longitude = EclipticLongitude::from_degrees(15.0).expect("longitude");
    let latitude = EclipticLatitude::from_degrees(0.0).expect("latitude");
    let house = HouseNumber::new(1).expect("house");
    let bodies = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ];
    let nodes = [
        Node::MeanNorth,
        Node::MeanSouth,
        Node::TrueNorth,
        Node::TrueSouth,
    ];
    let angles = [
        ChartAngle::Ascendant,
        ChartAngle::Midheaven,
        ChartAngle::Descendant,
        ChartAngle::ImumCoeli,
        ChartAngle::Vertex,
        ChartAngle::AntiVertex,
    ];
    let mut points = Vec::with_capacity(30);
    points.extend(bodies.into_iter().map(ChartPoint::Body));
    points.extend(nodes.into_iter().map(ChartPoint::Node));
    points.push(ChartPoint::Lilith(LilithKind::Mean));
    points.push(ChartPoint::Lilith(LilithKind::True));
    points.push(ChartPoint::Selena);
    points.extend(angles.into_iter().map(ChartPoint::Angle));
    points.extend(ALL_LOTS.into_iter().map(ChartPoint::Lot));
    assert_eq!(points.len(), 30);

    let positions: Vec<PointPosition> = points
        .into_iter()
        .map(|point| PointPosition::new(point, longitude, latitude, house, PositionOrigin::Derived))
        .collect();
    let canonical = Positions::new(positions).expect("30 positions are accepted");
    assert_eq!(canonical.len(), 30);
}

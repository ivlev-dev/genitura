//! Тесты детерминированного батчевого расчёта [`NatalChart::batch`].
//!
//! Используется синтетический `Ephemeris` с круговыми орбитами: он быстрый
//! и не зависит от вендоренных данных Octant. Тесты не зависят от фичи
//! `parallel`: без неё они проверяют последовательный путь, а с ней —
//! параллельный путь для батчей из 64 и более рождений (порог 64, см.
//! ADR-0001 §9.1 и D13) и последовательный путь для меньших батчей.

use genitura::prelude::*;
use genitura::{EphemerisError, EphemerisInfo, HouseError};

const VALID_START_JD: f64 = 0.0;
const VALID_END_JD: f64 = 3_000_000.0;
const J2000_JD: f64 = 2_451_545.0;

const SUPPORTED_BODIES: [Body; 9] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
];

struct SyntheticEphemeris {
    info: EphemerisInfo,
    bodies: Vec<BodyInfo>,
}

impl SyntheticEphemeris {
    fn new() -> Self {
        let validity = ValidityWindow::new(
            JulianDate::<Tdb>::from_jd(VALID_START_JD).expect("valid start"),
            JulianDate::<Tdb>::from_jd(VALID_END_JD).expect("valid end"),
        )
        .expect("valid window");
        let bodies = SUPPORTED_BODIES
            .iter()
            .map(|&body| {
                BodyInfo::new(body, "SYNTHETIC", validity, Accuracy::unspecified())
                    .expect("valid body info")
            })
            .collect();
        let info = EphemerisInfo::new(
            "synthetic",
            "circular-orbits",
            None,
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("valid ephemeris info");
        Self { info, bodies }
    }

    fn state_for(&self, body: Body, time: JulianDate<Tdb>) -> BarycentricState {
        let jd = time.to_jd();
        let position_velocity = match body {
            Body::Sun => ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
            Body::Moon => {
                let earth = orbit(1.0, 365.256, jd);
                let moon = orbit(0.00257, 27.321_66, jd);
                (
                    [
                        earth.0[0] + moon.0[0],
                        earth.0[1] + moon.0[1],
                        earth.0[2] + moon.0[2],
                    ],
                    [
                        earth.1[0] + moon.1[0],
                        earth.1[1] + moon.1[1],
                        earth.1[2] + moon.1[2],
                    ],
                )
            }
            Body::Mercury => orbit(0.387, 87.969, jd),
            Body::Venus => orbit(0.723, 224.701, jd),
            Body::Mars => orbit(1.524, 686.98, jd),
            Body::Jupiter => orbit(5.203, 4_332.59, jd),
            Body::Saturn => orbit(9.537, 10_759.22, jd),
            Body::Uranus => orbit(19.191, 30_688.5, jd),
            Body::Neptune => orbit(30.069, 60_182.0, jd),
            _ => unreachable!("unsupported body must not reach state construction"),
        };
        BarycentricState::new(position_velocity.0, position_velocity.1)
            .expect("finite synthetic state")
    }
}

fn orbit(radius: f64, period_days: f64, jd: f64) -> ([f64; 3], [f64; 3]) {
    let angular_speed = std::f64::consts::TAU / period_days;
    let angle = angular_speed * (jd - J2000_JD);
    let (sin, cos) = angle.sin_cos();
    (
        [radius * cos, radius * sin, 0.0],
        [
            -radius * angular_speed * sin,
            radius * angular_speed * cos,
            0.0,
        ],
    )
}

fn synthetic_error(ephemeris: &SyntheticEphemeris, body: Body) -> EphemerisError {
    EphemerisError::InvalidOutput {
        body,
        engine: ephemeris.info.engine().to_owned(),
    }
}

impl Ephemeris for SyntheticEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.bodies.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let state = orbit(1.0, 365.256, time.to_jd());
        BarycentricState::new(state.0, state.1).map_err(|_| synthetic_error(self, Body::Moon))
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let Some(info) = self.body_info(body) else {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        };
        let validity = info.validity();
        if !validity.contains(time) {
            return Err(EphemerisError::OutOfValidity {
                body,
                requested_tdb: time,
                valid_start_tdb: validity.start_tdb(),
                valid_end_tdb: validity.end_tdb(),
            });
        }
        Ok(self.state_for(body, time))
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
        if self.body_info(body).is_none() {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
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
        for &body in bodies {
            if self.body_info(body).is_none() {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: self.info.engine().to_owned(),
                });
            }
        }
        for (time_index, &time) in times.iter().enumerate() {
            for (body_index, &body) in bodies.iter().enumerate() {
                out[time_index * bodies.len() + body_index] = self.state(body, time)?;
            }
        }
        Ok(())
    }
}

fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
        0.0,
    )
    .expect("observer")
}

fn birth_at(index: usize, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let hour = 12 + index / 60;
    let minute = index % 60;
    let second = (index * 7) % 60;
    let civil = CivilDateTime::parse_iso(&format!("2000-01-01T{hour:02}:{minute:02}:{second:02}"))
        .expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn greenwich_births(count: usize) -> Vec<BirthData> {
    (0..count).map(|index| birth_at(index, 51.5, 0.0)).collect()
}

fn sun_only() -> PointSet {
    let mut set = PointSet::default_chart();
    for point in [
        EphemerisPoint::Body(Body::Moon),
        EphemerisPoint::Body(Body::Mercury),
        EphemerisPoint::Body(Body::Venus),
        EphemerisPoint::Body(Body::Mars),
        EphemerisPoint::Body(Body::Jupiter),
        EphemerisPoint::Body(Body::Saturn),
        EphemerisPoint::Body(Body::Uranus),
        EphemerisPoint::Body(Body::Neptune),
        EphemerisPoint::Body(Body::Pluto),
        EphemerisPoint::Node(Node::MeanNorth),
        EphemerisPoint::Node(Node::MeanSouth),
        EphemerisPoint::Node(Node::TrueNorth),
        EphemerisPoint::Node(Node::TrueSouth),
        EphemerisPoint::Lilith(LilithKind::Mean),
    ] {
        set = set.without(point);
    }
    set.with(EphemerisPoint::Body(Body::Sun))
}

fn test_options() -> ChartOptions {
    ChartOptions::new()
        .points(sun_only())
        .house_system(HouseSystem::WholeSign)
        .aspects(AspectOptions::none())
}

fn assert_matches_single(
    ephemeris: &SyntheticEphemeris,
    births: &[BirthData],
    options: &ChartOptions,
) {
    assert!(
        NatalChart::batch(ephemeris, &[], options)
            .expect("empty batch")
            .is_empty()
    );
    let batch = NatalChart::batch(ephemeris, births, options).expect("batch");
    assert_eq!(batch.len(), births.len());
    for (index, (chart, birth)) in batch.iter().zip(births).enumerate() {
        assert_eq!(chart.birth(), birth, "birth mismatch at index {index}");
        let single = NatalChart::compute(ephemeris, birth, options)
            .unwrap_or_else(|error| panic!("single chart {index} failed: {error:?}"));
        assert_eq!(chart, &single, "batch/single mismatch at index {index}");
    }
}

#[test]
fn batch_below_parallel_threshold_matches_single() {
    let ephemeris = SyntheticEphemeris::new();
    let births = greenwich_births(63);
    let options = test_options();
    assert_matches_single(&ephemeris, &births, &options);
}

#[test]
fn batch_at_or_above_parallel_threshold_is_deterministic() {
    let ephemeris = SyntheticEphemeris::new();
    let births = greenwich_births(80);
    let options = test_options();
    assert_matches_single(&ephemeris, &births, &options);

    let first = NatalChart::batch(&ephemeris, &births, &options).expect("first batch");
    let second = NatalChart::batch(&ephemeris, &births, &options).expect("second batch");
    assert_eq!(first, second, "batch must be deterministic");
}

#[test]
fn batch_with_one_invalid_element_returns_error_without_partial_result() {
    let ephemeris = SyntheticEphemeris::new();
    let mut births = greenwich_births(80);
    births[37] = birth_at(37, 69.6492, 18.9553);

    let options = ChartOptions::new()
        .points(sun_only())
        .aspects(AspectOptions::none());
    let error = NatalChart::batch(&ephemeris, &births, &options)
        .expect_err("circumpolar Placidus birth must fail the whole batch");
    assert!(
        matches!(error, Error::House(HouseError::UndefinedAtLatitude { .. })),
        "unexpected error: {error:?}"
    );
}

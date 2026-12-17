//! Общий синтетический `Ephemeris` для бенчмарков фасада.
//!
//! Круговые орбиты в эклиптике J2000: движок не читает файлы и не зависит
//! от вендоренных данных Octant, поэтому бенчмарки изолируют вычислительный
//! пайплайн библиотеки, а не парсинг/загрузку контейнеров.

#![allow(dead_code)]

use genitura::prelude::*;
use genitura::{
    Accuracy, BarycentricState, BodyInfo, EphemerisError, EphemerisInfo, ValidityWindow,
};

pub const J2000_JD: f64 = 2_451_545.0;
const VALID_START_JD: f64 = 0.0;
const VALID_END_JD: f64 = 3_000_000.0;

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

pub struct SyntheticEphemeris {
    info: EphemerisInfo,
    bodies: Vec<BodyInfo>,
}

impl SyntheticEphemeris {
    pub fn new() -> Self {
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
        let (position, velocity) = match body {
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
        BarycentricState::new(position, velocity).expect("finite synthetic state")
    }

    fn synthetic_error(&self, body: Body) -> EphemerisError {
        EphemerisError::InvalidOutput {
            body,
            engine: self.info.engine().to_owned(),
        }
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

impl Ephemeris for SyntheticEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.bodies.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let state = orbit(1.0, 365.256, time.to_jd());
        BarycentricState::new(state.0, state.1).map_err(|_| self.synthetic_error(Body::Sun))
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

pub fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
        0.0,
    )
    .expect("observer")
}

pub fn moment_from_utc_jd(jd: f64) -> Moment {
    let utc = JulianDate::<Utc>::from_jd(jd).expect("valid UTC JD");
    Moment::from_utc(utc).expect("valid moment")
}

pub fn birth_at_utc_jd(jd: f64, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    BirthData::builder()
        .utc(JulianDate::<Utc>::from_jd(jd).expect("valid UTC JD"))
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("valid birth data")
}

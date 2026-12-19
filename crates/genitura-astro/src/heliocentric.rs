//! Гелиоцентрические геометрические положения тел.
//!
//! Гелиоцентрический вектор тела — разность барицентрических состояний:
//!
//! ```text
//! r_helio(body) = r_bary(body) − r_bary(Sun)
//! v_helio(body) = v_bary(body) − v_bary(Sun)
//! ```
//!
//! Оба состояния берутся из [`Ephemeris::state`] на момент TDB
//! ([`Epoch::tdb`]); [`Ephemeris::earth_state`] и
//! [`Ephemeris::moon_geocentric_state`] не используются. Для Луны
//! [`Ephemeris::state`] уже возвращает барицентрическое состояние central
//! Луны, поэтому вычитание Солнца даёт гелиоцентрическую Луну на расстоянии
//! около 1 а.е. Для Солнца гелиоцентрическое положение не определено:
//! возвращается [`EphemerisError::UnsupportedBody`] с `body = Body::Sun`.
//!
//! # Фреймы
//!
//! * [`HeliocentricFrame::EclipticJ2000`] — сырая барицентрическая
//!   эклиптика J2000 контракта [`Ephemeris`] (та же система, что у
//!   `BarycentricState`).
//! * [`HeliocentricFrame::TrueEclipticOfDate`] — геометрическая истинная
//!   эклиптика/равноденствие даты: вектор J2000 поворачивается уже
//!   используемой в конвейере матрицей
//!   [`crate::ecliptic_j2000_to_ecliptic_of_date_matrix`] (frame bias
//!   IAU 2006, прецессия P03, нутация IAU 2000B, истинная наклонность
//!   даты). Нутация в долготе, таким образом, включена; световое время и
//!   аберрация — нет, это чисто геометрическое направление из центра
//!   Солнца.
//!
//! # Скорость долготы
//!
//! Скорость — мгновенная производная долготы в выбранном фрейме по
//! времени из скоростей состояний [`Ephemeris::state`], а не конечная
//! разность: для J2000 это `(x·v_y − y·v_x)/(x² + y²)`, для истинной
//! эклиптики даты добавляется производная матрицы фрейма
//! (прецессия–нутация), вычисляемая центральной разностью матрицы по TT
//! (у границ гарантированного диапазона — односторонней). Поэтому скорость
//! определена и у самых границ диапазона/окна валидности эфемериды.
//!
//! [`Motion`] — просто знак этой производной. Это **не** геоцентрическая
//! ретроградность: у планет гелиоцентрическая долгота в первом приближении
//! растёт монотонно, а видимая петля возникает из-за геоцентрической
//! перспективы. Поле оставлено для единообразия с [`crate::ApparentPosition`].

use genitura_core::{
    Body, EclipticLatitude, EclipticLongitude, EphemerisError, Error, InputError, JulianDate,
    Motion, Tt,
};
use genitura_ephemeris::{BarycentricState, Ephemeris};
use genitura_time::Moment;

use crate::epoch::Epoch;
use crate::frames::{cartesian_to_spherical_degrees, ecliptic_j2000_to_ecliptic_of_date_matrix};
use crate::math::{Matrix3, RAD_TO_DEG, clear_negative_zero, require_finite_value, vector_sub};

/// Шаг конечной разности матрицы «J2000 → истинная эклиптика даты» по TT,
/// суток (для производной скорости долготы в [`HeliocentricFrame::TrueEclipticOfDate`]).
const FRAME_MATRIX_STEP_DAYS: f64 = 0.01;

/// Фрейм гелиоцентрического положения.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HeliocentricFrame {
    /// Сырая эклиптика J2000 контракта [`Ephemeris`] (без прецессии,
    /// нутации, аберрации и светового времени).
    EclipticJ2000,
    /// Геометрическая истинная эклиптика/равноденствие даты: та же разность
    /// барицентрических векторов, повёрнутая матрицей
    /// [`crate::ecliptic_j2000_to_ecliptic_of_date_matrix`] (frame bias
    /// IAU 2006, прецессия P03, нутация IAU 2000B, истинная наклонность).
    /// Без светового времени и аберрации.
    TrueEclipticOfDate,
}

/// Геометрическое гелиоцентрическое положение тела в выбранном фрейме.
///
/// Инварианты: долгота нормализована в `[0, 360)`, широта в `[-90, 90]`,
/// расстояние строго положительно и конечно, скорость конечна; `motion`
/// согласован со знаком скорости (`< 0` — `Retrograde`, иначе `Direct`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "HeliocentricPositionRaw", into = "HeliocentricPositionRaw")
)]
pub struct HeliocentricPosition {
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: f64,
    longitude_speed_deg_per_day: f64,
    motion: Motion,
    frame: HeliocentricFrame,
}

impl HeliocentricPosition {
    /// Создаёт гелиоцентрическое положение, проверяя конечность и
    /// положительность расстояния, конечность скорости и согласованность
    /// `motion` со знаком скорости.
    pub fn new(
        longitude: EclipticLongitude,
        latitude: EclipticLatitude,
        distance_au: f64,
        longitude_speed_deg_per_day: f64,
        frame: HeliocentricFrame,
    ) -> Result<Self, Error> {
        require_finite_value(distance_au, "heliocentric_position.distance_au")?;
        require_finite_value(
            longitude_speed_deg_per_day,
            "heliocentric_position.longitude_speed_deg_per_day",
        )?;
        if distance_au <= 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "heliocentric_position.distance_au",
            }));
        }
        let motion = if longitude_speed_deg_per_day < 0.0 {
            Motion::Retrograde
        } else {
            Motion::Direct
        };
        Ok(Self {
            longitude,
            latitude,
            distance_au: clear_negative_zero(distance_au),
            longitude_speed_deg_per_day: clear_negative_zero(longitude_speed_deg_per_day),
            motion,
            frame,
        })
    }

    /// Долгота в выбранном [`HeliocentricFrame`].
    #[must_use]
    pub fn longitude(self) -> EclipticLongitude {
        self.longitude
    }

    /// Широта в выбранном [`HeliocentricFrame`].
    #[must_use]
    pub fn latitude(self) -> EclipticLatitude {
        self.latitude
    }

    /// Гелиоцентрическое расстояние, AU.
    #[must_use]
    pub fn distance_au(self) -> f64 {
        self.distance_au
    }

    /// Скорость гелиоцентрической долготы, градусы/сутки.
    #[must_use]
    pub fn longitude_speed_deg_per_day(self) -> f64 {
        self.longitude_speed_deg_per_day
    }

    /// Направление движения по гелиоцентрической долготе: знак её скорости.
    ///
    /// Это не геоцентрическая ретроградность; см. документацию модуля.
    #[must_use]
    pub fn motion(self) -> Motion {
        self.motion
    }

    /// Фрейм, в котором выражены долгота и широта.
    #[must_use]
    pub fn frame(self) -> HeliocentricFrame {
        self.frame
    }
}

fn invalid_output(ephemeris: &dyn Ephemeris, body: Body) -> Error {
    Error::Ephemeris(EphemerisError::InvalidOutput {
        body,
        engine: ephemeris.info().engine().to_owned(),
    })
}

fn unsupported_sun(ephemeris: &dyn Ephemeris) -> Error {
    Error::Ephemeris(EphemerisError::UnsupportedBody {
        body: Body::Sun,
        engine: ephemeris.info().engine().to_owned(),
    })
}

fn matrix_at_jd(jd: f64) -> Result<Option<Matrix3>, Error> {
    let tt = JulianDate::<Tt>::from_jd(jd)?;
    match ecliptic_j2000_to_ecliptic_of_date_matrix(tt) {
        Ok(matrix) => Ok(Some(matrix)),
        Err(Error::Range(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Матрица «J2000 → истинная эклиптика даты» и её производная по суткам TT
/// на одну эпоху.
#[derive(Clone, Copy)]
struct FrameTransform {
    matrix: Matrix3,
    derivative: [[f64; 3]; 3],
}

/// Вычисляет матрицу фрейма и её производную за один проход по эпохе:
/// базовая матрица используется и для поворота, и для конечной разности.
///
/// Производная — центральная разность по матрице; у границ гарантированного
/// диапазона — односторонняя.
fn frame_transform_at(tt: JulianDate<Tt>) -> Result<FrameTransform, Error> {
    let jd = tt.to_jd();
    let h = FRAME_MATRIX_STEP_DAYS;
    let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(tt)?;
    let base = matrix.rows();
    let plus = matrix_at_jd(jd + h)?;
    let minus = matrix_at_jd(jd - h)?;
    let mut derivative = [[0.0_f64; 3]; 3];
    match (plus, minus) {
        (Some(plus), Some(minus)) => {
            let plus = plus.rows();
            let minus = minus.rows();
            for row in 0..3 {
                for column in 0..3 {
                    derivative[row][column] = (plus[row][column] - minus[row][column]) / (2.0 * h);
                }
            }
        }
        (Some(plus), None) => {
            let plus = plus.rows();
            for row in 0..3 {
                for column in 0..3 {
                    derivative[row][column] = (plus[row][column] - base[row][column]) / h;
                }
            }
        }
        (None, Some(minus)) => {
            let minus = minus.rows();
            for row in 0..3 {
                for column in 0..3 {
                    derivative[row][column] = (base[row][column] - minus[row][column]) / h;
                }
            }
        }
        (None, None) => {
            return Err(Error::Input(InputError::InvalidValue {
                field: "heliocentric.frame_derivative",
                message: "cannot evaluate frame derivative outside guaranteed range",
            }));
        }
    }
    if derivative
        .iter()
        .any(|row| row.iter().any(|component| !component.is_finite()))
    {
        return Err(Error::Input(InputError::NonFinite {
            field: "heliocentric.frame_derivative",
        }));
    }
    Ok(FrameTransform { matrix, derivative })
}

fn mul_rows(rows: [[f64; 3]; 3], vector: [f64; 3]) -> [f64; 3] {
    [
        rows[0][0] * vector[0] + rows[0][1] * vector[1] + rows[0][2] * vector[2],
        rows[1][0] * vector[0] + rows[1][1] * vector[1] + rows[1][2] * vector[2],
        rows[2][0] * vector[0] + rows[2][1] * vector[1] + rows[2][2] * vector[2],
    ]
}

fn heliocentric_position_from_states(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    body: Body,
    frame: HeliocentricFrame,
    target: BarycentricState,
    sun: BarycentricState,
    frame_transform: &mut Option<FrameTransform>,
) -> Result<HeliocentricPosition, Error> {
    let r_j2000 = vector_sub(target.position_au(), sun.position_au());
    let v_j2000 = vector_sub(target.velocity_au_per_day(), sun.velocity_au_per_day());
    if r_j2000.iter().any(|component| !component.is_finite())
        || v_j2000.iter().any(|component| !component.is_finite())
    {
        return Err(invalid_output(ephemeris, body));
    }

    let (position, velocity) = match frame {
        HeliocentricFrame::EclipticJ2000 => (r_j2000, v_j2000),
        HeliocentricFrame::TrueEclipticOfDate => {
            if frame_transform.is_none() {
                *frame_transform = Some(frame_transform_at(epoch.tt())?);
            }
            let transform = frame_transform.expect("frame transform was just computed");
            let matrix = transform.matrix;
            let position = matrix
                .mul_vec(r_j2000)
                .map_err(|_| invalid_output(ephemeris, body))?;
            let rotated_velocity = matrix
                .mul_vec(v_j2000)
                .map_err(|_| invalid_output(ephemeris, body))?;
            let frame_velocity = mul_rows(transform.derivative, r_j2000);
            let velocity = [
                rotated_velocity[0] + frame_velocity[0],
                rotated_velocity[1] + frame_velocity[1],
                rotated_velocity[2] + frame_velocity[2],
            ];
            (position, velocity)
        }
    };
    if position.iter().any(|component| !component.is_finite())
        || velocity.iter().any(|component| !component.is_finite())
    {
        return Err(invalid_output(ephemeris, body));
    }

    let spherical =
        cartesian_to_spherical_degrees(position).map_err(|_| invalid_output(ephemeris, body))?;
    let xy_squared = position[0] * position[0] + position[1] * position[1];
    if !xy_squared.is_finite() || xy_squared == 0.0 {
        return Err(invalid_output(ephemeris, body));
    }
    let speed_deg_per_day =
        ((position[0] * velocity[1] - position[1] * velocity[0]) / xy_squared) * RAD_TO_DEG;
    if !speed_deg_per_day.is_finite() {
        return Err(invalid_output(ephemeris, body));
    }

    HeliocentricPosition::new(
        spherical.longitude()?,
        spherical.latitude()?,
        spherical.radius(),
        speed_deg_per_day,
        frame,
    )
}

fn heliocentric_positions_for_epochs(
    ephemeris: &dyn Ephemeris,
    epochs: &[Epoch],
    bodies: &[Body],
    frame: HeliocentricFrame,
) -> Result<Vec<HeliocentricPosition>, Error> {
    let expected =
        epochs
            .len()
            .checked_mul(bodies.len())
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "heliocentric_positions",
                message: "batch size overflow",
            }))?;
    if expected == 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::with_capacity(expected);
    for &epoch in epochs {
        let mut sun_state: Option<BarycentricState> = None;
        let mut frame_transform: Option<FrameTransform> = None;
        for &body in bodies {
            if body == Body::Sun {
                return Err(unsupported_sun(ephemeris));
            }
            let target = ephemeris
                .state(body, epoch.tdb())
                .map_err(Error::Ephemeris)?;
            let sun = match sun_state {
                Some(state) => state,
                None => {
                    let state = ephemeris
                        .state(Body::Sun, epoch.tdb())
                        .map_err(Error::Ephemeris)?;
                    sun_state = Some(state);
                    state
                }
            };
            out.push(heliocentric_position_from_states(
                ephemeris,
                epoch,
                body,
                frame,
                target,
                sun,
                &mut frame_transform,
            )?);
        }
    }
    Ok(out)
}

/// Геометрическое гелиоцентрическое положение тела на момент [`Moment`] в
/// выбранном фрейме.
///
/// Вычисляется как `r_bary(body) − r_bary(Sun)` (и скорость аналогично) по
/// [`Ephemeris::state`] в шкале TDB; световое время, аберрация и
/// топоцентрика не применяются. [`Ephemeris::earth_state`] не требуется.
///
/// # Ошибки
///
/// * `Body::Sun` — [`EphemerisError::UnsupportedBody`] (`body = Body::Sun`);
/// * момент вне `[1600-01-01, 2401-01-01)` TT — [`Error::Range`];
/// * ошибки/неконечный вывод движка (включая `OutOfValidity` и
///   `UnsupportedBody` для неподдерживаемого тела) пробрасываются.
pub fn heliocentric_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    body: Body,
    frame: HeliocentricFrame,
) -> Result<HeliocentricPosition, Error> {
    let epoch = Epoch::from_moment(moment)?;
    let mut positions = heliocentric_positions_for_epochs(ephemeris, &[epoch], &[body], frame)?;
    positions
        .pop()
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "heliocentric_position",
            message: "empty result",
        }))
}

/// Пакетно вычисляет геометрические гелиоцентрические положения
/// (дата-мажорно: результат имеет длину `moments.len() * bodies.len()`,
/// индекс `moment * bodies.len() + body`).
///
/// Пустой список моментов или тел даёт пустой результат. Для `Body::Sun` в
/// любом из тел возвращается [`EphemerisError::UnsupportedBody`]. Во время
/// расчёта состояние Солнца на каждый момент запрашивается один раз и
/// переиспользуется для всех тел этого момента.
pub fn heliocentric_positions(
    ephemeris: &dyn Ephemeris,
    moments: &[Moment],
    bodies: &[Body],
    frame: HeliocentricFrame,
) -> Result<Vec<HeliocentricPosition>, Error> {
    let mut epochs = Vec::with_capacity(moments.len());
    for moment in moments {
        epochs.push(Epoch::from_moment(moment)?);
    }
    heliocentric_positions_for_epochs(ephemeris, &epochs, bodies, frame)
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HeliocentricPositionRaw {
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: f64,
    longitude_speed_deg_per_day: f64,
    motion: Motion,
    frame: HeliocentricFrame,
}

#[cfg(feature = "serde")]
impl From<HeliocentricPosition> for HeliocentricPositionRaw {
    fn from(position: HeliocentricPosition) -> Self {
        Self {
            longitude: position.longitude,
            latitude: position.latitude,
            distance_au: position.distance_au,
            longitude_speed_deg_per_day: position.longitude_speed_deg_per_day,
            motion: position.motion,
            frame: position.frame,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<HeliocentricPositionRaw> for HeliocentricPosition {
    type Error = Error;

    fn try_from(raw: HeliocentricPositionRaw) -> Result<Self, Self::Error> {
        let position = HeliocentricPosition::new(
            raw.longitude,
            raw.latitude,
            raw.distance_au,
            raw.longitude_speed_deg_per_day,
            raw.frame,
        )?;
        if position.motion != raw.motion {
            return Err(Error::Input(InputError::InvalidValue {
                field: "heliocentric_position.motion",
                message: "motion must match the sign of longitude speed",
            }));
        }
        Ok(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_core::{EphemerisError, EphemerisInfo, Tdb, Tt};
    use genitura_ephemeris::{Accuracy, BodyInfo, ValidityWindow};
    use genitura_time::{AmbiguityPolicy, CivilDateTime, TimeZone};

    use crate::math::wrap_degrees_180;

    struct LinearEphemeris {
        info: EphemerisInfo,
        body_infos: Vec<BodyInfo>,
        base_tdb: f64,
        states: Vec<(Body, BarycentricState)>,
    }

    impl LinearEphemeris {
        fn new(base_tdb: f64, states: Vec<(Body, BarycentricState)>) -> Self {
            let validity = ValidityWindow::new(
                JulianDate::<Tdb>::from_jd(2_305_447.5).expect("finite"),
                JulianDate::<Tdb>::from_jd(2_598_007.5).expect("finite"),
            )
            .expect("valid window");
            Self::with_validity(base_tdb, states, validity)
        }

        fn with_validity(
            base_tdb: f64,
            states: Vec<(Body, BarycentricState)>,
            validity: ValidityWindow,
        ) -> Self {
            let body_infos = states
                .iter()
                .map(|(body, _)| {
                    BodyInfo::new(*body, "SYNTHETIC_TEST", validity, Accuracy::unspecified())
                        .expect("body info")
                })
                .collect();
            let info = EphemerisInfo::new(
                "synthetic",
                "linear synthetic test ephemeris",
                None,
                "BarycentricEclipticJ2000",
                "TDB",
            )
            .expect("info");
            Self {
                info,
                body_infos,
                base_tdb,
                states,
            }
        }

        fn propagate(&self, state: BarycentricState, time: JulianDate<Tdb>) -> BarycentricState {
            let dt = time.to_jd() - self.base_tdb;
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
            .expect("finite propagated state")
        }
    }

    impl Ephemeris for LinearEphemeris {
        fn info(&self) -> &EphemerisInfo {
            &self.info
        }

        fn body_info(&self, body: Body) -> Option<&BodyInfo> {
            self.body_infos.iter().find(|info| info.body() == body)
        }

        fn earth_state(&self, _time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
            Err(EphemerisError::Backend {
                engine: self.info.engine().to_owned(),
                message: "earth_state must not be called".to_string(),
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

        fn state(
            &self,
            body: Body,
            time: JulianDate<Tdb>,
        ) -> Result<BarycentricState, EphemerisError> {
            let info = self
                .body_info(body)
                .ok_or_else(|| EphemerisError::UnsupportedBody {
                    body,
                    engine: self.info.engine().to_owned(),
                })?;
            let validity = info.validity();
            if !validity.contains(time) {
                return Err(EphemerisError::OutOfValidity {
                    body,
                    requested_tdb: time,
                    valid_start_tdb: validity.start_tdb(),
                    valid_end_tdb: validity.end_tdb(),
                });
            }
            let (_, state) = self
                .states
                .iter()
                .find(|(candidate, _)| *candidate == body)
                .ok_or_else(|| EphemerisError::UnsupportedBody {
                    body,
                    engine: self.info.engine().to_owned(),
                })?;
            Ok(self.propagate(*state, time))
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
            for (slot, &time) in out.iter_mut().zip(times.iter()) {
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

    fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
        let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil");
        Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
    }

    fn vector_norm_local(vector: [f64; 3]) -> f64 {
        (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt()
    }

    fn expected_spherical(vector: [f64; 3]) -> (f64, f64, f64) {
        let radius = vector_norm_local(vector);
        let mut longitude = vector[1].atan2(vector[0]).to_degrees();
        if longitude < 0.0 {
            longitude += 360.0;
        }
        if longitude >= 360.0 {
            longitude -= 360.0;
        }
        let latitude = (vector[2] / radius).clamp(-1.0, 1.0).asin().to_degrees();
        (longitude, latitude, radius)
    }

    fn expected_speed(r: [f64; 3], v: [f64; 3]) -> f64 {
        ((r[0] * v[1] - r[1] * v[0]) / (r[0] * r[0] + r[1] * r[1])) * RAD_TO_DEG
    }

    #[test]
    fn constructor_validates_and_derives_motion() {
        let lon = EclipticLongitude::from_degrees(10.0).unwrap();
        let lat = EclipticLatitude::from_degrees(-1.0).unwrap();
        let direct =
            HeliocentricPosition::new(lon, lat, 1.0, 0.5, HeliocentricFrame::EclipticJ2000)
                .unwrap();
        assert_eq!(direct.motion(), Motion::Direct);
        assert_eq!(direct.frame(), HeliocentricFrame::EclipticJ2000);
        assert_eq!(direct.distance_au(), 1.0);
        assert_eq!(direct.longitude_speed_deg_per_day(), 0.5);

        let retro =
            HeliocentricPosition::new(lon, lat, 1.0, -0.001, HeliocentricFrame::TrueEclipticOfDate)
                .unwrap();
        assert_eq!(retro.motion(), Motion::Retrograde);
        assert_eq!(retro.frame(), HeliocentricFrame::TrueEclipticOfDate);

        let zero = HeliocentricPosition::new(lon, lat, 1.0, -0.0, HeliocentricFrame::EclipticJ2000)
            .unwrap();
        assert_eq!(zero.motion(), Motion::Direct);
        assert_eq!(zero.longitude_speed_deg_per_day(), 0.0);
        assert!(zero.longitude_speed_deg_per_day().is_sign_positive());

        assert!(
            HeliocentricPosition::new(lon, lat, 0.0, 0.1, HeliocentricFrame::EclipticJ2000)
                .is_err()
        );
        assert!(
            HeliocentricPosition::new(lon, lat, -1.0, 0.1, HeliocentricFrame::EclipticJ2000)
                .is_err()
        );
        assert!(
            HeliocentricPosition::new(lon, lat, f64::NAN, 0.1, HeliocentricFrame::EclipticJ2000)
                .is_err()
        );
        assert!(
            HeliocentricPosition::new(
                lon,
                lat,
                1.0,
                f64::INFINITY,
                HeliocentricFrame::EclipticJ2000
            )
            .is_err()
        );
    }

    #[test]
    fn synthetic_heliocentric_geometry_speed_and_frames() {
        let moment = moment_utc(2000, 1, 1, 12, 0, 0);
        let base_tdb = moment.tdb().to_jd();
        let sun_pos = [10.0, -2.0, 0.5];
        let sun_vel = [0.01, 0.02, -0.005];
        let r0 = [1.0, 0.5, 0.1];
        let v0 = [-0.1, 0.25, 0.02];
        let sun_state = BarycentricState::new(sun_pos, sun_vel).unwrap();
        let venus_state = BarycentricState::new(
            [sun_pos[0] + r0[0], sun_pos[1] + r0[1], sun_pos[2] + r0[2]],
            [sun_vel[0] + v0[0], sun_vel[1] + v0[1], sun_vel[2] + v0[2]],
        )
        .unwrap();
        let mars_v = [0.1, -0.25, 0.0];
        let mars_state = BarycentricState::new(
            [sun_pos[0] + r0[0], sun_pos[1] + r0[1], sun_pos[2] + r0[2]],
            [
                sun_vel[0] + mars_v[0],
                sun_vel[1] + mars_v[1],
                sun_vel[2] + mars_v[2],
            ],
        )
        .unwrap();
        let ephemeris = LinearEphemeris::new(
            base_tdb,
            vec![
                (Body::Sun, sun_state),
                (Body::Venus, venus_state),
                (Body::Mars, mars_state),
            ],
        );

        let position = heliocentric_position(
            &ephemeris,
            &moment,
            Body::Venus,
            HeliocentricFrame::EclipticJ2000,
        )
        .unwrap();
        let (lon, lat, dist) = expected_spherical(r0);
        let speed = expected_speed(r0, v0);
        assert!((position.longitude().degrees() - lon).abs() < 1.0e-12);
        assert!((position.latitude().degrees() - lat).abs() < 1.0e-12);
        assert!((position.distance_au() - dist).abs() < 1.0e-12);
        assert!((position.longitude_speed_deg_per_day() - speed).abs() < 1.0e-12);
        assert_eq!(position.motion(), Motion::Direct);
        assert_eq!(position.frame(), HeliocentricFrame::EclipticJ2000);

        let mars = heliocentric_position(
            &ephemeris,
            &moment,
            Body::Mars,
            HeliocentricFrame::EclipticJ2000,
        )
        .unwrap();
        assert!(mars.longitude_speed_deg_per_day() < 0.0);
        assert_eq!(mars.motion(), Motion::Retrograde);
        let mars_expected_speed = expected_speed(r0, mars_v);
        assert!((mars.longitude_speed_deg_per_day() - mars_expected_speed).abs() < 1.0e-12);

        // Линейное распространение состояния меняет вектор и скорость долготы.
        let later = moment_utc(2000, 1, 1, 18, 0, 0);
        let dt = later.tdb().to_jd() - base_tdb;
        let r_later = [r0[0] + v0[0] * dt, r0[1] + v0[1] * dt, r0[2] + v0[2] * dt];
        let later_position = heliocentric_position(
            &ephemeris,
            &later,
            Body::Venus,
            HeliocentricFrame::EclipticJ2000,
        )
        .unwrap();
        let (lon_later, lat_later, dist_later) = expected_spherical(r_later);
        let speed_later = expected_speed(r_later, v0);
        assert!((later_position.longitude().degrees() - lon_later).abs() < 1.0e-12);
        assert!((later_position.latitude().degrees() - lat_later).abs() < 1.0e-12);
        assert!((later_position.distance_au() - dist_later).abs() < 1.0e-12);
        assert!((later_position.longitude_speed_deg_per_day() - speed_later).abs() < 1.0e-12);

        // Истинная эклиптика даты: та же матрица, что в конвейере; норма
        // сохраняется. В J2000 отличие от J2000-фрейма мало (нутация и
        // frame bias).
        let of_date = heliocentric_position(
            &ephemeris,
            &moment,
            Body::Venus,
            HeliocentricFrame::TrueEclipticOfDate,
        )
        .unwrap();
        assert_eq!(of_date.frame(), HeliocentricFrame::TrueEclipticOfDate);
        let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(moment.tt()).unwrap();
        let transformed = matrix.mul_vec(r0).unwrap();
        let spherical = cartesian_to_spherical_degrees(transformed).unwrap();
        assert!((of_date.longitude().degrees() - spherical.longitude_deg()).abs() < 1.0e-9);
        assert!((of_date.latitude().degrees() - spherical.latitude_deg()).abs() < 1.0e-9);
        assert!((of_date.distance_au() - dist).abs() < 1.0e-12);
        let j2000_minus_date = (position.longitude().degrees() - of_date.longitude().degrees()
            + 180.0)
            .rem_euclid(360.0)
            - 180.0;
        assert!(j2000_minus_date.abs() < 0.01);

        // Скорость в истинной эклиптике даты равна численной производной
        // полной цепочки (включая производную матрицы прецессии–нутации).
        let h = 0.005;
        let tt = moment.tt().to_jd();
        let lon_at = |jd: f64| -> f64 {
            let tt_value = JulianDate::<Tt>::from_jd(jd).unwrap();
            let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(tt_value).unwrap();
            let r = [
                r0[0] + v0[0] * (jd - base_tdb),
                r0[1] + v0[1] * (jd - base_tdb),
                r0[2] + v0[2] * (jd - base_tdb),
            ];
            cartesian_to_spherical_degrees(matrix.mul_vec(r).unwrap())
                .unwrap()
                .longitude_deg()
        };
        let plus = lon_at(tt + h);
        let minus = lon_at(tt - h);
        let numeric_speed = wrap_degrees_180(plus - minus).unwrap() / (2.0 * h);
        assert!(
            (of_date.longitude_speed_deg_per_day() - numeric_speed).abs() < 1.0e-5,
            "of-date speed={} numeric={}",
            of_date.longitude_speed_deg_per_day(),
            numeric_speed
        );

        // На 2026 год отличие фреймов ~прецессия (~0.36°), расстояние то же.
        let moment_2026 = moment_utc(2026, 7, 15, 12, 0, 0);
        let ephemeris_2026 = LinearEphemeris::new(
            moment_2026.tdb().to_jd(),
            vec![(Body::Sun, sun_state), (Body::Venus, venus_state)],
        );
        let j2000 = heliocentric_position(
            &ephemeris_2026,
            &moment_2026,
            Body::Venus,
            HeliocentricFrame::EclipticJ2000,
        )
        .unwrap();
        let date = heliocentric_position(
            &ephemeris_2026,
            &moment_2026,
            Body::Venus,
            HeliocentricFrame::TrueEclipticOfDate,
        )
        .unwrap();
        let separation = ((j2000.longitude().degrees() - date.longitude().degrees() + 180.0)
            .rem_euclid(360.0)
            - 180.0)
            .abs();
        assert!(
            (0.3..0.45).contains(&separation),
            "frame separation at 2026 = {separation}°"
        );
        assert!((j2000.distance_au() - date.distance_au()).abs() < 1.0e-12);
        assert!(date.longitude_speed_deg_per_day() > 0.0);
    }

    #[test]
    fn moon_works_without_earth_and_errors_are_propagated() {
        let moment = moment_utc(2000, 1, 1, 12, 0, 0);
        let base_tdb = moment.tdb().to_jd();
        let sun_pos = [5.0, 4.0, -1.0];
        let sun_vel = [0.002, -0.001, 0.0];
        let r_moon = [0.99, 0.2, 0.01];
        let v_moon = [0.001, 0.05, 0.001];
        let sun_state = BarycentricState::new(sun_pos, sun_vel).unwrap();
        let moon_state = BarycentricState::new(
            [
                sun_pos[0] + r_moon[0],
                sun_pos[1] + r_moon[1],
                sun_pos[2] + r_moon[2],
            ],
            [
                sun_vel[0] + v_moon[0],
                sun_vel[1] + v_moon[1],
                sun_vel[2] + v_moon[2],
            ],
        )
        .unwrap();
        let ephemeris = LinearEphemeris::new(
            base_tdb,
            vec![(Body::Sun, sun_state), (Body::Moon, moon_state)],
        );

        let moon = heliocentric_position(
            &ephemeris,
            &moment,
            Body::Moon,
            HeliocentricFrame::EclipticJ2000,
        )
        .unwrap();
        let (lon, lat, dist) = expected_spherical(r_moon);
        assert!((moon.longitude().degrees() - lon).abs() < 1.0e-12);
        assert!((moon.latitude().degrees() - lat).abs() < 1.0e-12);
        assert!((moon.distance_au() - dist).abs() < 1.0e-12);
        assert!((0.9..1.1).contains(&moon.distance_au()));

        for frame in [
            HeliocentricFrame::EclipticJ2000,
            HeliocentricFrame::TrueEclipticOfDate,
        ] {
            match heliocentric_position(&ephemeris, &moment, Body::Sun, frame) {
                Err(Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine })) => {
                    assert_eq!(body, Body::Sun);
                    assert_eq!(engine, "synthetic");
                }
                other => panic!("expected Sun UnsupportedBody, got {other:?}"),
            }
        }

        match heliocentric_position(
            &ephemeris,
            &moment,
            Body::Pluto,
            HeliocentricFrame::EclipticJ2000,
        ) {
            Err(Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine })) => {
                assert_eq!(body, Body::Pluto);
                assert_eq!(engine, "synthetic");
            }
            other => panic!("expected Pluto UnsupportedBody, got {other:?}"),
        }

        // Узкое окно валидности: OutOfValidity пробрасывается без изменений.
        let narrow = ValidityWindow::new(
            JulianDate::<Tdb>::from_jd(2_460_000.0).unwrap(),
            JulianDate::<Tdb>::from_jd(2_470_000.0).unwrap(),
        )
        .unwrap();
        let narrow_ephemeris = LinearEphemeris::with_validity(
            base_tdb,
            vec![(Body::Sun, sun_state), (Body::Moon, moon_state)],
            narrow,
        );
        match heliocentric_position(
            &narrow_ephemeris,
            &moment,
            Body::Moon,
            HeliocentricFrame::EclipticJ2000,
        ) {
            Err(Error::Ephemeris(EphemerisError::OutOfValidity { body, .. })) => {
                assert_eq!(body, Body::Moon);
            }
            other => panic!("expected OutOfValidity, got {other:?}"),
        }

        // Моменты у границ гарантированного диапазона работают: скорость не
        // требует соседних моментов.
        for boundary in [
            moment_utc(1600, 1, 1, 0, 0, 0),
            moment_utc(2400, 12, 31, 23, 58, 0),
        ] {
            let position = heliocentric_position(
                &ephemeris,
                &boundary,
                Body::Moon,
                HeliocentricFrame::TrueEclipticOfDate,
            )
            .expect("boundary position");
            assert!(position.longitude().degrees().is_finite());
            assert!(position.latitude().degrees().is_finite());
            assert!(position.distance_au() > 0.0);
            assert!(position.longitude_speed_deg_per_day().is_finite());
        }
    }

    #[test]
    fn batch_is_date_major_matches_singles_and_handles_empty() {
        let moment_a = moment_utc(2000, 1, 1, 12, 0, 0);
        let moment_b = moment_utc(2000, 1, 2, 6, 0, 0);
        let base_tdb = moment_a.tdb().to_jd();
        let sun_state = BarycentricState::new([3.0, -1.0, 0.2], [0.001, 0.002, 0.0]).unwrap();
        let venus_state = BarycentricState::new([3.7, -0.9, 0.25], [0.02, 0.05, 0.001]).unwrap();
        let mars_state = BarycentricState::new([2.0, 0.5, 0.15], [-0.01, 0.03, 0.0]).unwrap();
        let moon_state = BarycentricState::new([3.99, -0.85, 0.21], [0.002, 0.055, 0.001]).unwrap();
        let ephemeris = LinearEphemeris::new(
            base_tdb,
            vec![
                (Body::Sun, sun_state),
                (Body::Venus, venus_state),
                (Body::Mars, mars_state),
                (Body::Moon, moon_state),
            ],
        );
        let moments = [moment_a.clone(), moment_b];
        let bodies = [Body::Venus, Body::Moon, Body::Mars];

        for frame in [
            HeliocentricFrame::EclipticJ2000,
            HeliocentricFrame::TrueEclipticOfDate,
        ] {
            let batch = heliocentric_positions(&ephemeris, &moments, &bodies, frame).unwrap();
            assert_eq!(batch.len(), moments.len() * bodies.len());
            let mut index = 0;
            for moment in &moments {
                for body in bodies {
                    let single = heliocentric_position(&ephemeris, moment, body, frame).unwrap();
                    assert_eq!(batch[index], single);
                    assert_eq!(batch[index].frame(), frame);
                    index += 1;
                }
            }
            assert!(
                heliocentric_positions(&ephemeris, &[], &bodies, frame)
                    .unwrap()
                    .is_empty()
            );
            assert!(
                heliocentric_positions(&ephemeris, &moments, &[], frame)
                    .unwrap()
                    .is_empty()
            );
            assert!(
                heliocentric_positions(&ephemeris, &[], &[], frame)
                    .unwrap()
                    .is_empty()
            );
        }

        match heliocentric_positions(
            &ephemeris,
            &[moment_a],
            &[Body::Venus, Body::Sun],
            HeliocentricFrame::EclipticJ2000,
        ) {
            Err(Error::Ephemeris(EphemerisError::UnsupportedBody { body, engine })) => {
                assert_eq!(body, Body::Sun);
                assert_eq!(engine, "synthetic");
            }
            other => panic!("expected batch Sun error, got {other:?}"),
        }
    }

    #[test]
    fn batch_of_date_reuses_per_epoch_frame_transform_and_matches_singles_at_boundaries() {
        // Разные эпохи с разными матрицами фрейма и границы гарантированного
        // диапазона (односторонняя производная): батч обязан совпадать с
        // одиночными вызовами бит-в-бит.
        let moments = [
            moment_utc(1600, 1, 1, 0, 0, 0),
            moment_utc(2000, 1, 1, 12, 0, 0),
            moment_utc(2026, 7, 15, 12, 0, 0),
            moment_utc(2400, 12, 31, 23, 58, 0),
        ];
        let base_tdb = moments[1].tdb().to_jd();
        let sun_state = BarycentricState::new([2.0, -0.5, 0.1], [0.001, 0.002, 0.0]).unwrap();
        let venus_state = BarycentricState::new([2.7, -0.4, 0.15], [0.02, 0.05, 0.001]).unwrap();
        let mars_state = BarycentricState::new([1.0, 0.8, 0.05], [-0.01, 0.03, 0.0]).unwrap();
        let moon_state = BarycentricState::new([2.99, -0.35, 0.11], [0.002, 0.055, 0.001]).unwrap();
        let ephemeris = LinearEphemeris::new(
            base_tdb,
            vec![
                (Body::Sun, sun_state),
                (Body::Venus, venus_state),
                (Body::Mars, mars_state),
                (Body::Moon, moon_state),
            ],
        );
        let bodies = [Body::Venus, Body::Moon, Body::Mars];
        for frame in [
            HeliocentricFrame::EclipticJ2000,
            HeliocentricFrame::TrueEclipticOfDate,
        ] {
            let batch = heliocentric_positions(&ephemeris, &moments, &bodies, frame).unwrap();
            let repeated = heliocentric_positions(&ephemeris, &moments, &bodies, frame).unwrap();
            assert_eq!(batch, repeated);
            assert_eq!(batch.len(), moments.len() * bodies.len());
            let mut index = 0;
            for moment in &moments {
                for body in bodies {
                    let single = heliocentric_position(&ephemeris, moment, body, frame).unwrap();
                    assert_eq!(batch[index], single, "{frame:?} {body:?} at index {index}");
                    index += 1;
                }
            }
        }
    }
}

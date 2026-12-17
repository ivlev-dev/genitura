//! Видимое геоцентрическое/топоцентрическое положение: сборка барицентрических
//! состояний, световое время, аберрация, frame bias/прецессия/нутация,
//! переход в истинную эклиптику даты и скорость долготы.
//!
//! # Контракт источника состояний
//!
//! Источник состояний — [`Ephemeris`] с обязательным
//! [`Ephemeris::earth_state`] и [`Ephemeris::moon_geocentric_state`]:
//! [`Body`] не содержит `Earth`/`EMB`, поэтому центр Земли передаётся
//! отдельным методом. Геоцентрические положения планет и Солнца требуют
//! вычитания барицентрического состояния Земли; геоцентрическая Луна
//! берётся напрямую методом `moon_geocentric_state` (для движка, отдающего
//! EMB, `earth_state` строится через [`crate::topocentric::earth_from_emb`]).
//!
//! # Точность
//!
//! * световое время — итеративное решение `t_emit = t_obs − |r_target −
//!   r_obs|/c`, допуск `1e-9` суток (~0.086 мс), не более 12 итераций;
//! * аберрация — специально-релятивистская формула по барицентрической
//!   скорости наблюдателя (годовая + суточная скорость площадки);
//! * топоцентрика — WGS84, вращение площадки на GAST, высота над
//!   эллипсоидом; полярное движение не моделируется;
//! * гравитационное отклонение света не моделируется (v0.1, D7);
//! * скорость видимой долготы — центральная разность по времени с шагом
//!   `0.01` суток (пересчёт всего конвейера на `t ± h`).

use genitura_core::{
    Body, EclipticLatitude, EclipticLongitude, Error, InputError, JulianDate, Motion, Observer,
    Tdb, Tt,
};
use genitura_ephemeris::{BarycentricState, Ephemeris, EphemerisError};
use genitura_kernels::Kernels;
use genitura_time::Moment;

use crate::aberration::aberrate_direction;
use crate::epoch::Epoch;
use crate::frames::{
    ecliptic_j2000_to_true_equatorial_matrix_from_parts, true_equatorial_to_true_ecliptic_matrix,
};
use crate::kernel_error;
use crate::math::{
    RAD_TO_DEG, SPEED_OF_LIGHT_AU_PER_DAY, cartesian_to_spherical, clear_negative_zero,
    require_finite_value, require_finite_vec, vector_add, vector_norm, vector_scale, vector_sub,
    wrap_radians_pi,
};
use crate::nutation::{Nutation, nutations_iau2000b};
use crate::precession::{fw2m, precession_angles_iau2006};
use crate::sidereal::{gast_from_parts, gmst_iau2006};
use crate::topocentric::{SiteState, site_state_ecliptic_j2000, validate_observer};

/// Шаг центральной разности для скорости долготы, суток.
pub const LONGITUDE_SPEED_STEP_DAYS: f64 = 0.01;
/// Максимальное число итераций светового времени.
pub const MAX_LIGHT_TIME_ITERATIONS: usize = 12;
/// Допуск сходимости светового времени, суток (~0.086 мс).
pub const LIGHT_TIME_TOLERANCE_DAYS: f64 = 1.0e-9;

/// Видимое положение тела в истинной эклиптике даты (тропическое).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ApparentPositionRaw", into = "ApparentPositionRaw")
)]
pub struct ApparentPosition {
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: f64,
    longitude_speed_deg_per_day: f64,
    motion: Motion,
}

impl ApparentPosition {
    /// Создаёт видимое положение, проверяя конечность расстояния и скорости.
    ///
    /// `Motion` определяется по знаку скорости долготы: отрицательная —
    /// `Retrograde`, неотрицательная — `Direct` (ADR §3.6).
    pub fn new(
        longitude: EclipticLongitude,
        latitude: EclipticLatitude,
        distance_au: f64,
        longitude_speed_deg_per_day: f64,
    ) -> Result<Self, Error> {
        require_finite_value(distance_au, "apparent_position.distance_au")?;
        require_finite_value(
            longitude_speed_deg_per_day,
            "apparent_position.longitude_speed_deg_per_day",
        )?;
        if distance_au < 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "apparent_position.distance_au",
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
        })
    }

    /// Тропическая эклиптическая долгота даты.
    #[must_use]
    pub fn longitude(self) -> EclipticLongitude {
        self.longitude
    }

    /// Эклиптическая широта даты.
    #[must_use]
    pub fn latitude(self) -> EclipticLatitude {
        self.latitude
    }

    /// Гео-/топоцентрическое расстояние, AU.
    #[must_use]
    pub fn distance_au(self) -> f64 {
        self.distance_au
    }

    /// Скорость видимой долготы, градусы/сутки.
    #[must_use]
    pub fn longitude_speed_deg_per_day(self) -> f64 {
        self.longitude_speed_deg_per_day
    }

    /// Направление движения по долготе.
    #[must_use]
    pub fn motion(self) -> Motion {
        self.motion
    }
}

#[derive(Clone, Copy, Debug)]
struct RawPosition {
    longitude_rad: f64,
    latitude_rad: f64,
    distance_au: f64,
}

struct EpochGeometry {
    earth_state: BarycentricState,
    observer_position: [f64; 3],
    observer_velocity: [f64; 3],
}

fn map_ephemeris(error: EphemerisError) -> Error {
    Error::Ephemeris(error)
}

fn invalid_output(ephemeris: &dyn Ephemeris, body: Body) -> Error {
    Error::Ephemeris(EphemerisError::InvalidOutput {
        body,
        engine: ephemeris.info().engine().to_owned(),
    })
}

fn state_to_parts(state: BarycentricState) -> ([f64; 3], [f64; 3]) {
    (state.position_au(), state.velocity_au_per_day())
}

fn solve_light_time(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    body: Body,
    geometry: &EpochGeometry,
) -> Result<([f64; 3], f64), Error> {
    let (earth_position, earth_velocity) = state_to_parts(geometry.earth_state);

    if body == Body::Moon {
        // Геоцентрическая Луна + центр Земли на момент испускания
        // (линейное приближение по скорости Земли на интервале τ ~1.3 с).
        let mut tau_days = 0.0_f64;
        for _ in 0..MAX_LIGHT_TIME_ITERATIONS {
            let emit_jd = epoch.tdb().to_jd() - tau_days;
            let emit_time = JulianDate::<Tdb>::from_jd(emit_jd)?;
            let moon_geo = ephemeris
                .moon_geocentric_state(emit_time)
                .map_err(map_ephemeris)?;
            let earth_at_emit = vector_add(earth_position, vector_scale(earth_velocity, -tau_days));
            let target_bary = vector_add(earth_at_emit, moon_geo.position_au());
            let r = vector_sub(target_bary, geometry.observer_position);
            let distance = vector_norm(r);
            if !distance.is_finite() || distance == 0.0 {
                return Err(invalid_output(ephemeris, body));
            }
            let new_tau = distance / SPEED_OF_LIGHT_AU_PER_DAY;
            if (new_tau - tau_days).abs() <= LIGHT_TIME_TOLERANCE_DAYS {
                return Ok((r, distance));
            }
            tau_days = new_tau;
        }
    } else {
        let target_pos = ephemeris
            .state(body, epoch.tdb())
            .map_err(map_ephemeris)?
            .position_au();
        let r = vector_sub(target_pos, geometry.observer_position);
        let distance = vector_norm(r);
        if !distance.is_finite() || distance == 0.0 {
            return Err(invalid_output(ephemeris, body));
        }
        let mut tau_days = distance / SPEED_OF_LIGHT_AU_PER_DAY;
        for _ in 0..MAX_LIGHT_TIME_ITERATIONS {
            let emit_jd = epoch.tdb().to_jd() - tau_days;
            let emit_time = JulianDate::<Tdb>::from_jd(emit_jd)?;
            let target_pos = ephemeris
                .state(body, emit_time)
                .map_err(map_ephemeris)?
                .position_au();
            let r = vector_sub(target_pos, geometry.observer_position);
            let distance = vector_norm(r);
            if !distance.is_finite() || distance == 0.0 {
                return Err(invalid_output(ephemeris, body));
            }
            let new_tau = distance / SPEED_OF_LIGHT_AU_PER_DAY;
            if (new_tau - tau_days).abs() <= LIGHT_TIME_TOLERANCE_DAYS {
                return Ok((r, distance));
            }
            tau_days = new_tau;
        }
    }
    // Если заданное число итераций не сошлось, возвращаем ошибку бэкенда
    // (не выдаём частичный результат за валидный).
    Err(Error::Ephemeris(EphemerisError::Backend {
        engine: ephemeris.info().engine().to_owned(),
        message: "light-time iteration did not converge".to_string(),
    }))
}

fn compute_raw_positions(
    ephemeris: &dyn Ephemeris,
    epochs: &[Epoch],
    bodies: &[Body],
    observer: Option<&Observer>,
    kernels: Kernels,
) -> Result<Vec<RawPosition>, Error> {
    let epoch_count = epochs.len();
    let body_count = bodies.len();
    if epoch_count == 0 || body_count == 0 {
        return Ok(Vec::new());
    }
    let total =
        epoch_count
            .checked_mul(body_count)
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "apparent_positions",
                message: "batch size overflow",
            }))?;
    if let Some(observer) = observer {
        validate_observer(observer)?;
    }

    // Пакетная нутация (SIMD-ядра) для всех моментов.
    let tt_times: Vec<JulianDate<Tt>> = epochs.iter().map(|epoch| epoch.tt()).collect();
    let mut nutations = vec![Nutation::new(0.0, 0.0)?; epoch_count];
    nutations_iau2000b(&tt_times, &mut nutations)?;

    let mut raw_out = vec![
        RawPosition {
            longitude_rad: 0.0,
            latitude_rad: 0.0,
            distance_au: 0.0,
        };
        total
    ];

    let mut directions_x = vec![0.0_f64; body_count];
    let mut directions_y = vec![0.0_f64; body_count];
    let mut directions_z = vec![0.0_f64; body_count];
    let mut rotated_x = vec![0.0_f64; body_count];
    let mut rotated_y = vec![0.0_f64; body_count];
    let mut rotated_z = vec![0.0_f64; body_count];
    let mut distances = vec![0.0_f64; body_count];

    for (epoch_index, &epoch) in epochs.iter().enumerate() {
        let tt = epoch.tt();
        let ut1 = epoch.ut1();
        let tdb = epoch.tdb();
        let angles = precession_angles_iau2006(tt)?;
        let nutation = nutations[epoch_index];
        let eps_true = angles.epsa() + nutation.delta_eps_rad();
        let pn = fw2m(
            angles.gamb(),
            angles.phib(),
            angles.psib() + nutation.delta_psi_rad(),
            angles.epsa() + nutation.delta_eps_rad(),
        );
        let tod_from_ecliptic_j2000 = ecliptic_j2000_to_true_equatorial_matrix_from_parts(&pn);
        let ecliptic_of_date_from_ecliptic_j2000 =
            true_equatorial_to_true_ecliptic_matrix(eps_true).mul_mat(tod_from_ecliptic_j2000);
        let gmst = gmst_iau2006(ut1, tt)?;
        let gast = gast_from_parts(gmst, nutation, eps_true)?;

        let earth_state = ephemeris.earth_state(tdb).map_err(map_ephemeris)?;
        let (earth_pos, earth_vel) = state_to_parts(earth_state);
        require_finite_vec(earth_pos, "earth_state.position_au")?;
        require_finite_vec(earth_vel, "earth_state.velocity_au_per_day")?;

        let (observer_position, observer_velocity) = if let Some(observer) = observer {
            let site: SiteState =
                site_state_ecliptic_j2000(observer, gast, &tod_from_ecliptic_j2000)?;
            (
                vector_add(earth_pos, site.position),
                vector_add(earth_vel, site.velocity),
            )
        } else {
            (earth_pos, earth_vel)
        };

        let geometry = EpochGeometry {
            earth_state,
            observer_position,
            observer_velocity,
        };

        for (body_index, &body) in bodies.iter().enumerate() {
            let (r, distance) = solve_light_time(ephemeris, epoch, body, &geometry)?;
            let norm = vector_norm(r);
            if !norm.is_finite() || norm == 0.0 {
                return Err(invalid_output(ephemeris, body));
            }
            let unit = [r[0] / norm, r[1] / norm, r[2] / norm];
            let aberrated = aberrate_direction(unit, geometry.observer_velocity)?;
            directions_x[body_index] = aberrated[0];
            directions_y[body_index] = aberrated[1];
            directions_z[body_index] = aberrated[2];
            distances[body_index] = distance;
        }

        kernels
            .mul_mat3_vec3_soa(
                &ecliptic_of_date_from_ecliptic_j2000.rows(),
                &directions_x,
                &directions_y,
                &directions_z,
                &mut rotated_x,
                &mut rotated_y,
                &mut rotated_z,
            )
            .map_err(kernel_error)?;

        for body_index in 0..body_count {
            let vector = [
                rotated_x[body_index],
                rotated_y[body_index],
                rotated_z[body_index],
            ];
            let spherical = cartesian_to_spherical(vector)?;
            let out_index = epoch_index * body_count + body_index;
            raw_out[out_index] = RawPosition {
                longitude_rad: spherical.longitude_rad(),
                latitude_rad: spherical.latitude_rad(),
                distance_au: distances[body_index],
            };
        }
    }

    Ok(raw_out)
}

/// Видимое положение одного тела для разрешённого [`Moment`]
/// (геоцентрическое при `observer = None`, топоцентрическое при `Some`).
pub fn apparent_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    observer: Option<&Observer>,
    body: Body,
) -> Result<ApparentPosition, Error> {
    let epoch = Epoch::from_moment(moment)?;
    apparent_position_at(ephemeris, epoch, observer, body)
}

/// Пакетно вычисляет видимые положения для набора [`Moment`] (дата-мажорно:
/// индекс `moment * bodies.len() + body`).
pub fn apparent_positions(
    ephemeris: &dyn Ephemeris,
    moments: &[Moment],
    bodies: &[Body],
    observer: Option<&Observer>,
) -> Result<Vec<ApparentPosition>, Error> {
    let mut epochs = Vec::with_capacity(moments.len());
    for moment in moments {
        epochs.push(Epoch::from_moment(moment)?);
    }
    apparent_positions_at(ephemeris, &epochs, bodies, observer)
}

/// Видимое положение без вычисления скорости долготы (для внутренних
/// итерационных поисков, где нужны только направление и расстояние).
pub(crate) fn apparent_ecliptic_instant(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    observer: Option<&Observer>,
    body: Body,
) -> Result<(EclipticLongitude, EclipticLatitude, f64), Error> {
    let raw = compute_raw_positions(ephemeris, &[epoch], &[body], observer, Kernels::detect())?;
    let entry = raw.first().ok_or(Error::Input(InputError::InvalidValue {
        field: "apparent_position_instant",
        message: "empty result",
    }))?;
    let longitude = EclipticLongitude::from_degrees(entry.longitude_rad * RAD_TO_DEG)?;
    let latitude =
        EclipticLatitude::from_degrees((entry.latitude_rad * RAD_TO_DEG).clamp(-90.0, 90.0))?;
    Ok((longitude, latitude, entry.distance_au))
}

/// Видимое положение одного тела на момент `epoch` (геоцентрическое при
/// `observer = None`, топоцентрическое при `Some`).
pub fn apparent_position_at(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    observer: Option<&Observer>,
    body: Body,
) -> Result<ApparentPosition, Error> {
    let positions = apparent_positions_at(ephemeris, &[epoch], &[body], observer)?;
    positions
        .into_iter()
        .next()
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "apparent_position_at",
            message: "empty result",
        }))
}

/// Видимое геоцентрическое положение одного тела.
pub fn apparent_position_geocentric(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    body: Body,
) -> Result<ApparentPosition, Error> {
    apparent_position_at(ephemeris, epoch, None, body)
}

/// Видимое топоцентрическое положение одного тела.
pub fn apparent_position_topocentric(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    observer: &Observer,
    body: Body,
) -> Result<ApparentPosition, Error> {
    apparent_position_at(ephemeris, epoch, Some(observer), body)
}

/// Пакетно вычисляет видимые положения (дата-мажорно: результат
/// `epochs.len() * bodies.len()`, индекс `epoch * bodies.len() + body`).
pub fn apparent_positions_at(
    ephemeris: &dyn Ephemeris,
    epochs: &[Epoch],
    bodies: &[Body],
    observer: Option<&Observer>,
) -> Result<Vec<ApparentPosition>, Error> {
    apparent_positions_at_with_kernels(ephemeris, epochs, bodies, observer, Kernels::detect())
}

/// Внутренняя версия пакетного расчёта с явно выбранным набором ядер
/// (используется тестами паритета scalar/SIMD).
#[allow(clippy::too_many_arguments)]
pub(crate) fn apparent_positions_at_with_kernels(
    ephemeris: &dyn Ephemeris,
    epochs: &[Epoch],
    bodies: &[Body],
    observer: Option<&Observer>,
    kernels: Kernels,
) -> Result<Vec<ApparentPosition>, Error> {
    let expected =
        epochs
            .len()
            .checked_mul(bodies.len())
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "apparent_positions",
                message: "batch size overflow",
            }))?;
    if expected == 0 {
        return Ok(Vec::new());
    }

    let base = compute_raw_positions(ephemeris, epochs, bodies, observer, kernels)?;

    let mut minus_epochs = Vec::with_capacity(epochs.len());
    let mut plus_epochs = Vec::with_capacity(epochs.len());
    for &epoch in epochs {
        minus_epochs.push(epoch.shifted(-LONGITUDE_SPEED_STEP_DAYS)?);
        plus_epochs.push(epoch.shifted(LONGITUDE_SPEED_STEP_DAYS)?);
    }
    let minus = compute_raw_positions(ephemeris, &minus_epochs, bodies, observer, kernels)?;
    let plus = compute_raw_positions(ephemeris, &plus_epochs, bodies, observer, kernels)?;

    let mut out = Vec::with_capacity(expected);
    for index in 0..expected {
        let lon_deg = base[index].longitude_rad * RAD_TO_DEG;
        let lat_deg = (base[index].latitude_rad * RAD_TO_DEG).clamp(-90.0, 90.0);
        let delta_rad = wrap_radians_pi(plus[index].longitude_rad - minus[index].longitude_rad)?;
        let speed_deg_per_day = delta_rad * RAD_TO_DEG / (2.0 * LONGITUDE_SPEED_STEP_DAYS);
        let longitude = EclipticLongitude::from_degrees(lon_deg)?;
        let latitude = EclipticLatitude::from_degrees(lat_deg)?;
        let position = ApparentPosition::new(
            longitude,
            latitude,
            base[index].distance_au,
            speed_deg_per_day,
        )?;
        out.push(position);
    }
    Ok(out)
}

/// Записывает пакетные видимые положения в `out` (дата-мажорный порядок).
///
/// Длина `out` проверяется до первой записи; при ошибке `out` не изменяется.
pub fn apparent_positions_at_into(
    ephemeris: &dyn Ephemeris,
    epochs: &[Epoch],
    bodies: &[Body],
    observer: Option<&Observer>,
    out: &mut [ApparentPosition],
) -> Result<(), Error> {
    let expected =
        epochs
            .len()
            .checked_mul(bodies.len())
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "apparent_positions",
                message: "batch size overflow",
            }))?;
    if out.len() != expected {
        return Err(Error::Input(InputError::InvalidValue {
            field: "apparent_positions.out",
            message: "out length must equal epochs * bodies",
        }));
    }
    if expected == 0 {
        return Ok(());
    }
    let positions = apparent_positions_at(ephemeris, epochs, bodies, observer)?;
    out.copy_from_slice(&positions);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apparent_position_new_validates_and_sets_motion() {
        let lon = EclipticLongitude::from_degrees(10.0).unwrap();
        let lat = EclipticLatitude::from_degrees(-1.0).unwrap();
        let direct = ApparentPosition::new(lon, lat, 1.0, 0.5).unwrap();
        assert_eq!(direct.motion(), Motion::Direct);
        let retro = ApparentPosition::new(lon, lat, 1.0, -0.001).unwrap();
        assert_eq!(retro.motion(), Motion::Retrograde);
        let zero = ApparentPosition::new(lon, lat, 1.0, 0.0).unwrap();
        assert_eq!(zero.motion(), Motion::Direct);
        assert!(zero.longitude_speed_deg_per_day().is_sign_positive());
        assert!(ApparentPosition::new(lon, lat, f64::NAN, 0.0).is_err());
        assert!(ApparentPosition::new(lon, lat, 1.0, f64::INFINITY).is_err());
        assert!(ApparentPosition::new(lon, lat, -1.0, 0.0).is_err());
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ApparentPositionRaw {
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: f64,
    longitude_speed_deg_per_day: f64,
    motion: Motion,
}

#[cfg(feature = "serde")]
impl From<ApparentPosition> for ApparentPositionRaw {
    fn from(position: ApparentPosition) -> Self {
        Self {
            longitude: position.longitude,
            latitude: position.latitude,
            distance_au: position.distance_au,
            longitude_speed_deg_per_day: position.longitude_speed_deg_per_day,
            motion: position.motion,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ApparentPositionRaw> for ApparentPosition {
    type Error = Error;

    fn try_from(raw: ApparentPositionRaw) -> Result<Self, Self::Error> {
        let position = ApparentPosition::new(
            raw.longitude,
            raw.latitude,
            raw.distance_au,
            raw.longitude_speed_deg_per_day,
        )?;
        if position.motion != raw.motion {
            return Err(Error::Input(InputError::InvalidValue {
                field: "apparent_position.motion",
                message: "motion must match the sign of longitude speed",
            }));
        }
        Ok(position)
    }
}

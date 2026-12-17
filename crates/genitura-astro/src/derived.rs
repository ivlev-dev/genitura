//! Производные точки: средние/истинные узлы Луны, средняя/истинная
//! (оскулирующая) Лилит и фиктивная Селена (Белая Луна).
//!
//! Все долготы и широты публикуются в истинной эклиптике даты (с нутацией
//! в долготе, согласованно с видимыми положениями тел). Средние элементы
//! заданы в средней эклиптике/равноденствии даты и переводятся в истинную
//! эклиптику даты добавлением `Δψ` к долготе (широта не меняется), как это
//! делает Swiss Ephemeris для `SE_MEAN_NODE`/`SE_MEAN_APOG`.
//!
//! * Средний узел — полином Meeus, *Astronomical Algorithms*, 2nd ed., ch. 47
//!   (`docs/conventions/astronomy.md` §6.1).
//! * Средняя Лилит — средний апогей лунной орбиты: проекция направления
//!   `L' − M' + 180°` на среднюю орбиту с наклонностью `I = 5.145396°` и
//!   долготой восходящего узла `Ω` (`docs/conventions/astronomy.md` §6.2).
//!   Проекция даёт ненулевую эклиптическую широту (до ~±5°).
//! * Истинный узел — оскулирующий узел по геоцентрическим положению и
//!   скорости Луны: `h = r × v`, `Ω = atan2(h_x, −h_y)`, с поворотом `h` в
//!   истинную эклиптику даты.
//! * Истинная (оскулирующая) Лилит — апогей мгновенной оскулирующей орбиты
//!   Луны: вектор эксцентриситета `e = (v × h)/μ − r/|r|`, апогей `−e`,
//!   с поворотом в истинную эклиптику даты. Оскулирующий апогей колеблется
//!   вокруг средней Лилит с амплитудой порядка ±30° и месячным периодом из-за
//!   солнечных возмущений; это свойство определения, а не ошибка.
//!
//! * Селена (Белая Луна) — фиктивная символическая точка без общепринятой
//!   астрономической эфемериды. Долгота задаётся явной конвенцией
//!   [`SelenaConvention`] (равномерное движение в тропическом зодиаке даты,
//!   без прецессии/нутации/светового времени), широта `0°`, скорость
//!   постоянна. Это не астрономический объект; см. [`selena_position`] и
//!   документацию [`SelenaConvention`].
//!
//! Скорость долготы узлов/Лилит вычисляется центральной разностью с шагом
//! `0.01` суток (у границ гарантированного диапазона/валидности —
//! односторонней разностью). Знак скорости определяет [`Motion`].

use genitura_core::{
    Body, EclipticLatitude, EclipticLongitude, EphemerisError, Error, InputError, JulianDate,
    LilithKind, Motion, Node, SelenaConvention, Tt,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::epoch::{Epoch, validate_tt_range};
use crate::frames::{cartesian_to_spherical_degrees, ecliptic_j2000_to_ecliptic_of_date_matrix};
use crate::math::{
    DEG_TO_RAD, JD_GUARANTEED_END, JD_GUARANTEED_START, RAD_TO_DEG, cross_product_inner,
    normalize_degrees_360, require_finite_value, require_finite_vec, vector_norm, wrap_degrees_180,
};
use crate::nutation::nutation_iau2000b;

/// Шаг центральной разности для производных долготы, суток.
const DERIVATIVE_STEP_DAYS: f64 = 0.01;
/// Средняя наклонность лунной орбиты к эклиптике, градусы.
const MEAN_LUNAR_INCLINATION_DEG: f64 = 5.145_396;
/// Гравитационный параметр Земли `GM_Земля`, км³/с² (Park et al., 2021,
/// JPL DE440 header).
const GM_EARTH_KM3_PER_S2_DE440: f64 = 398_600.435_507;
/// Гравитационный параметр Луны `GM_Луна`, км³/с² (Park et al., 2021,
/// JPL DE440 header).
const GM_MOON_KM3_PER_S2_DE440: f64 = 4_902.800_118;
/// Астрономическая единица, км (МАС 2012, точно).
const AU_KM: f64 = 149_597_870.7;
/// Секунд в сутках.
const SECONDS_PER_DAY: f64 = 86_400.0;

/// Гравитационный параметр системы Земля–Луна
/// `μ = G(M_Земля + M_Луна)`, AU³/сут².
///
/// Вычислен из `GM_Земля + GM_Луна` DE440 (`398600.435507 + 4902.800118`
/// км³/с²) с переводом `1 км³/с² = (86400²)/(AU_км³)` AU³/сут². Для
/// относительного движения Луны в геоцентрической системе центральное тело —
/// объединённая масса Земли и Луны: замена на `GM_Земля` без массы Луны
/// смещает оскулирующий апогей примерно на 7°. Сверка с Swiss Ephemeris
/// (`SE_OSCU_APOG`) на 1650–2100 гг.: расхождение <0.1″ по долготе/широте
/// (в основном за счёт точности лунной теории и самих GM).
const EARTH_MOON_GM_AU3_PER_DAY2: f64 =
    (GM_EARTH_KM3_PER_S2_DE440 + GM_MOON_KM3_PER_S2_DE440) * SECONDS_PER_DAY * SECONDS_PER_DAY
        / (AU_KM * AU_KM * AU_KM);

/// Производная точка (узел или Лилит) в истинной эклиптике даты.
///
/// Поля приватны; инвариант — конечные значения, нормализованная долгота и
/// отсутствие `-0.0`. `motion` согласован со знаком скорости, если обе
/// величины заданы.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "DerivedPositionRaw", into = "DerivedPositionRaw")
)]
pub struct DerivedPosition {
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    longitude_speed_deg_per_day: Option<f64>,
    motion: Option<Motion>,
}

impl DerivedPosition {
    /// Создаёт производную точку, проверяя конечность скорости и
    /// согласованность `motion` со знаком скорости.
    ///
    /// Если скорость задана, а `motion == None`, направление движения
    /// выводится из знака скорости. Если заданы оба, они должны
    /// соответствовать друг другу (`speed < 0` ↔ `Retrograde`).
    pub fn new(
        longitude: EclipticLongitude,
        latitude: EclipticLatitude,
        longitude_speed_deg_per_day: Option<f64>,
        motion: Option<Motion>,
    ) -> Result<Self, Error> {
        let longitude_speed_deg_per_day = match longitude_speed_deg_per_day {
            Some(speed) => {
                require_finite_value(speed, "derived_position.longitude_speed_deg_per_day")?;
                Some(if speed == 0.0 { 0.0 } else { speed })
            }
            None => None,
        };
        let motion = match (longitude_speed_deg_per_day, motion) {
            (Some(speed), Some(motion)) => {
                let expected = motion_from_speed(speed);
                if motion != expected {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "derived_position.motion",
                        message: "motion must match the sign of longitude speed",
                    }));
                }
                Some(motion)
            }
            (Some(speed), None) => Some(motion_from_speed(speed)),
            (None, motion) => motion,
        };
        Ok(Self {
            longitude,
            latitude,
            longitude_speed_deg_per_day,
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

    /// Скорость видимой долготы, градусы/сутки, если определена.
    #[must_use]
    pub fn longitude_speed_deg_per_day(self) -> Option<f64> {
        self.longitude_speed_deg_per_day
    }

    /// Направление движения по долготе, если скорость определена.
    #[must_use]
    pub fn motion(self) -> Option<Motion> {
        self.motion
    }
}

fn motion_from_speed(speed: f64) -> Motion {
    if speed < 0.0 {
        Motion::Retrograde
    } else {
        Motion::Direct
    }
}

fn centuries_from_j2000(tt: JulianDate<Tt>) -> f64 {
    (tt.to_jd() - crate::math::JD_J2000) / crate::math::DAYS_PER_JULIAN_CENTURY
}

/// Полином средней долготы восходящего узла Луны (Meeus, ch. 47), градусы в
/// средней эклиптике/равноденствии даты.
fn mean_node_mean_equinox_deg(tt: JulianDate<Tt>) -> f64 {
    let t = centuries_from_j2000(tt);
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t2 * t2;
    125.044_547_9 - 1_934.136_289_1 * t + 0.002_075_4 * t2 + t3 / 467_441.0 - t4 / 60_616_000.0
}

/// Средний узел в истинной эклиптике даты (с добавлением `Δψ` к долготе).
fn mean_node_true_longitude_deg(tt: JulianDate<Tt>) -> Result<f64, Error> {
    let mean = mean_node_mean_equinox_deg(tt);
    let nutation = nutation_iau2000b(tt)?;
    let delta_psi_deg = nutation.delta_psi_rad() * RAD_TO_DEG;
    normalize_degrees_360(mean + delta_psi_deg)
}

/// Скорость долготы по значениям `value_at` с центральной разностью и
/// односторонним fallback у границ гарантированного диапазона.
fn longitude_speed_from_values<F>(
    tt: JulianDate<Tt>,
    base_value_deg: f64,
    value_at: F,
) -> Result<Option<f64>, Error>
where
    F: Fn(JulianDate<Tt>) -> Result<f64, Error>,
{
    let jd = tt.to_jd();
    let plus = if jd + DERIVATIVE_STEP_DAYS < JD_GUARANTEED_END {
        let shifted = JulianDate::<Tt>::from_jd(jd + DERIVATIVE_STEP_DAYS)?;
        Some(value_at(shifted)?)
    } else {
        None
    };
    let minus = if jd - DERIVATIVE_STEP_DAYS >= JD_GUARANTEED_START {
        let shifted = JulianDate::<Tt>::from_jd(jd - DERIVATIVE_STEP_DAYS)?;
        Some(value_at(shifted)?)
    } else {
        None
    };
    let speed = match (minus, plus) {
        (Some(minus), Some(plus)) => wrap_degrees_180(plus - minus)? / (2.0 * DERIVATIVE_STEP_DAYS),
        (None, Some(plus)) => wrap_degrees_180(plus - base_value_deg)? / DERIVATIVE_STEP_DAYS,
        (Some(minus), None) => wrap_degrees_180(base_value_deg - minus)? / DERIVATIVE_STEP_DAYS,
        (None, None) => return Ok(None),
    };
    if !speed.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "derived_position.longitude_speed_deg_per_day",
        }));
    }
    Ok(Some(if speed == 0.0 { 0.0 } else { speed }))
}

/// Средняя Лилит (средний апогей лунной орбиты) в средней эклиптике даты:
/// долгота и широта, градусы.
fn mean_lilith_mean_equinox_deg(tt: JulianDate<Tt>) -> Result<(f64, f64), Error> {
    let t = centuries_from_j2000(tt);
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t2 * t2;
    let mean_longitude = 218.316_447_7 + 481_267.881_234_21 * t - 0.001_578_6 * t2 + t3 / 538_841.0
        - t4 / 65_194_000.0;
    let mean_anomaly = 134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t2 + t3 / 69_699.0
        - t4 / 14_712_000.0;
    let node_deg = mean_node_mean_equinox_deg(tt);
    let perigee_deg = mean_longitude - mean_anomaly;
    let apogee_argument = (perigee_deg - node_deg + 180.0) * DEG_TO_RAD;
    let node_rad = node_deg * DEG_TO_RAD;
    let inclination_rad = MEAN_LUNAR_INCLINATION_DEG * DEG_TO_RAD;

    let (sin_u, cos_u) = apogee_argument.sin_cos();
    let (sin_node, cos_node) = node_rad.sin_cos();
    let cos_inc = inclination_rad.cos();
    let sin_inc = inclination_rad.sin();
    let x = cos_node * cos_u - sin_node * sin_u * cos_inc;
    let y = sin_node * cos_u + cos_node * sin_u * cos_inc;
    let z = sin_u * sin_inc;

    let longitude = normalize_degrees_360(y.atan2(x) * RAD_TO_DEG)?;
    let latitude = z.clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
    if !latitude.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "derived_position.latitude",
        }));
    }
    Ok((longitude, if latitude == 0.0 { 0.0 } else { latitude }))
}

/// Средняя Лилит в истинной эклиптике даты (долгота с `Δψ`, широта без
/// изменения).
fn mean_lilith_true_position_deg(tt: JulianDate<Tt>) -> Result<(f64, f64), Error> {
    let (longitude, latitude) = mean_lilith_mean_equinox_deg(tt)?;
    let nutation = nutation_iau2000b(tt)?;
    let delta_psi_deg = nutation.delta_psi_rad() * RAD_TO_DEG;
    Ok((normalize_degrees_360(longitude + delta_psi_deg)?, latitude))
}

fn mean_node_position(moment: &Moment, south: bool) -> Result<DerivedPosition, Error> {
    let tt = moment.tt();
    validate_tt_range(tt)?;
    let base = mean_node_true_longitude_deg(tt)?;
    let speed = longitude_speed_from_values(tt, base, mean_node_true_longitude_deg)?;
    let longitude = if south {
        normalize_degrees_360(base + 180.0)?
    } else {
        base
    };
    let motion = speed.map(motion_from_speed);
    DerivedPosition::new(
        EclipticLongitude::from_degrees(longitude)?,
        EclipticLatitude::from_degrees(0.0)?,
        speed,
        motion,
    )
}

fn true_node_longitude_deg(ephemeris: &dyn Ephemeris, epoch: Epoch) -> Result<f64, Error> {
    let state = ephemeris
        .moon_geocentric_state(epoch.tdb())
        .map_err(Error::Ephemeris)?;
    let position = state.position_au();
    let velocity = state.velocity_au_per_day();
    require_finite_vec(position, "moon_geocentric_state.position_au")?;
    require_finite_vec(velocity, "moon_geocentric_state.velocity_au_per_day")?;
    let angular_momentum = cross_product_inner(position, velocity);
    if !angular_momentum.iter().all(|value| value.is_finite())
        || vector_norm(angular_momentum) == 0.0
    {
        return Err(Error::Ephemeris(EphemerisError::InvalidOutput {
            body: Body::Moon,
            engine: ephemeris.info().engine().to_owned(),
        }));
    }
    let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(epoch.tt())?;
    let h_date = matrix.mul_vec(angular_momentum)?;
    // n = z × h = (−h_y, h_x, 0); Ω = atan2(n_y, n_x) = atan2(h_x, −h_y).
    let node_rad = h_date[0].atan2(-h_date[1]);
    normalize_degrees_360(node_rad * RAD_TO_DEG)
}

fn true_node_shifted_longitude(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    shift_days: f64,
) -> Result<Option<f64>, Error> {
    let shifted = match epoch.shifted(shift_days) {
        Ok(shifted) => shifted,
        Err(Error::Range(_)) => return Ok(None),
        Err(error) => return Err(error),
    };
    match true_node_longitude_deg(ephemeris, shifted) {
        Ok(longitude) => Ok(Some(longitude)),
        Err(Error::Ephemeris(EphemerisError::OutOfValidity { .. })) => Ok(None),
        Err(Error::Range(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

fn true_node_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
) -> Result<DerivedPosition, Error> {
    let epoch = Epoch::from_moment(moment)?;
    let base = true_node_longitude_deg(ephemeris, epoch)?;
    let plus = true_node_shifted_longitude(ephemeris, epoch, DERIVATIVE_STEP_DAYS)?;
    let minus = true_node_shifted_longitude(ephemeris, epoch, -DERIVATIVE_STEP_DAYS)?;
    let speed = match (minus, plus) {
        (Some(minus), Some(plus)) => {
            Some(wrap_degrees_180(plus - minus)? / (2.0 * DERIVATIVE_STEP_DAYS))
        }
        (None, Some(plus)) => Some(wrap_degrees_180(plus - base)? / DERIVATIVE_STEP_DAYS),
        (Some(minus), None) => Some(wrap_degrees_180(base - minus)? / DERIVATIVE_STEP_DAYS),
        (None, None) => None,
    }
    .map(|speed| if speed == 0.0 { 0.0 } else { speed });
    let motion = speed.map(motion_from_speed);
    DerivedPosition::new(
        EclipticLongitude::from_degrees(base)?,
        EclipticLatitude::from_degrees(0.0)?,
        speed,
        motion,
    )
}

fn invalid_moon_output(ephemeris: &dyn Ephemeris) -> Error {
    Error::Ephemeris(EphemerisError::InvalidOutput {
        body: Body::Moon,
        engine: ephemeris.info().engine().to_owned(),
    })
}

/// Направление апогея оскулирующей орбиты Луны в истинной эклиптике даты:
/// долгота и широта, градусы.
///
/// В эклиптике J2000 вычисляется вектор эксцентриситета
/// `e = (v × h)/μ − r/|r|`, `h = r × v`, `μ = G(M_Земля + M_Луна)`
/// (`EARTH_MOON_GM_AU3_PER_DAY2`). Апогей — направление `−e`; вектор
/// переводится в истинную эклиптику даты той же матрицей, что и истинный
/// узел (`ecliptic_j2000_to_ecliptic_of_date_matrix`).
fn true_lilith_position_deg(ephemeris: &dyn Ephemeris, epoch: Epoch) -> Result<(f64, f64), Error> {
    let state = ephemeris
        .moon_geocentric_state(epoch.tdb())
        .map_err(Error::Ephemeris)?;
    let position = state.position_au();
    let velocity = state.velocity_au_per_day();
    require_finite_vec(position, "moon_geocentric_state.position_au")?;
    require_finite_vec(velocity, "moon_geocentric_state.velocity_au_per_day")?;
    let position_norm = vector_norm(position);
    if !position_norm.is_finite() || position_norm == 0.0 {
        return Err(invalid_moon_output(ephemeris));
    }
    let angular_momentum = cross_product_inner(position, velocity);
    if !angular_momentum.iter().all(|value| value.is_finite())
        || vector_norm(angular_momentum) == 0.0
    {
        return Err(invalid_moon_output(ephemeris));
    }
    let velocity_cross_h = cross_product_inner(velocity, angular_momentum);
    let eccentricity = [
        velocity_cross_h[0] / EARTH_MOON_GM_AU3_PER_DAY2 - position[0] / position_norm,
        velocity_cross_h[1] / EARTH_MOON_GM_AU3_PER_DAY2 - position[1] / position_norm,
        velocity_cross_h[2] / EARTH_MOON_GM_AU3_PER_DAY2 - position[2] / position_norm,
    ];
    let eccentricity_norm = vector_norm(eccentricity);
    if !eccentricity.iter().all(|value| value.is_finite())
        || !eccentricity_norm.is_finite()
        || eccentricity_norm == 0.0
    {
        return Err(invalid_moon_output(ephemeris));
    }
    let apogee_j2000 = [
        -eccentricity[0] / eccentricity_norm,
        -eccentricity[1] / eccentricity_norm,
        -eccentricity[2] / eccentricity_norm,
    ];
    let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(epoch.tt())?;
    let apogee_date = matrix.mul_vec(apogee_j2000)?;
    require_finite_vec(apogee_date, "true_lilith.apogee_vector")?;
    let spherical = cartesian_to_spherical_degrees(apogee_date)?;
    Ok((spherical.longitude_deg(), spherical.latitude_deg()))
}

fn true_lilith_shifted_longitude(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    shift_days: f64,
) -> Result<Option<f64>, Error> {
    let shifted = match epoch.shifted(shift_days) {
        Ok(shifted) => shifted,
        Err(Error::Range(_)) => return Ok(None),
        Err(error) => return Err(error),
    };
    match true_lilith_position_deg(ephemeris, shifted) {
        Ok((longitude, _)) => Ok(Some(longitude)),
        Err(Error::Ephemeris(EphemerisError::OutOfValidity { .. })) => Ok(None),
        Err(Error::Range(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

fn true_lilith_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
) -> Result<DerivedPosition, Error> {
    let epoch = Epoch::from_moment(moment)?;
    let (longitude, latitude) = true_lilith_position_deg(ephemeris, epoch)?;
    let plus = true_lilith_shifted_longitude(ephemeris, epoch, DERIVATIVE_STEP_DAYS)?;
    let minus = true_lilith_shifted_longitude(ephemeris, epoch, -DERIVATIVE_STEP_DAYS)?;
    let speed = match (minus, plus) {
        (Some(minus), Some(plus)) => {
            Some(wrap_degrees_180(plus - minus)? / (2.0 * DERIVATIVE_STEP_DAYS))
        }
        (None, Some(plus)) => Some(wrap_degrees_180(plus - longitude)? / DERIVATIVE_STEP_DAYS),
        (Some(minus), None) => Some(wrap_degrees_180(longitude - minus)? / DERIVATIVE_STEP_DAYS),
        (None, None) => None,
    }
    .map(|speed| if speed == 0.0 { 0.0 } else { speed });
    let motion = speed.map(motion_from_speed);
    DerivedPosition::new(
        EclipticLongitude::from_degrees(longitude)?,
        EclipticLatitude::from_degrees(latitude)?,
        speed,
        motion,
    )
}

/// Положение лунного узла на момент [`Moment`].
///
/// * `MeanNorth`/`MeanSouth` — средний узел по средним элементам
///   (`docs/conventions/astronomy.md` §6.1), приведённый в истинную
///   эклиптику даты; `ephemeris` не используется.
/// * `TrueNorth`/`TrueSouth` — оскулирующий узел по состоянию Луны
///   `moon_geocentric_state`; скорость — центральная разность.
///
/// Южный узел = северный + 180° по долготе; широта 0; скорость та же.
pub fn node_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    node: Node,
) -> Result<DerivedPosition, Error> {
    match node {
        Node::MeanNorth => mean_node_position(moment, false),
        Node::MeanSouth => mean_node_position(moment, true),
        Node::TrueNorth => true_node_position(ephemeris, moment),
        Node::TrueSouth => {
            let north = true_node_position(ephemeris, moment)?;
            let longitude = normalize_degrees_360(north.longitude().degrees() + 180.0)?;
            DerivedPosition::new(
                EclipticLongitude::from_degrees(longitude)?,
                north.latitude(),
                north.longitude_speed_deg_per_day(),
                north.motion(),
            )
        }
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "node",
            message: "unsupported node variant",
        })),
    }
}

/// Средняя Лилит (средний апогей лунной орбиты) на момент [`Moment`] в
/// истинной эклиптике даты; скорость долготы — центральная разность.
///
/// `ephemeris` не требуется. Истинная (оскулирующая) Лилит — [`true_lilith`];
/// явный выбор режима — [`lilith_position`].
pub fn mean_lilith(moment: &Moment) -> Result<DerivedPosition, Error> {
    let tt = moment.tt();
    validate_tt_range(tt)?;
    let (longitude, latitude) = mean_lilith_true_position_deg(tt)?;
    let speed = longitude_speed_from_values(tt, longitude, |shifted| {
        Ok(mean_lilith_true_position_deg(shifted)?.0)
    })?;
    let motion = speed.map(motion_from_speed);
    DerivedPosition::new(
        EclipticLongitude::from_degrees(longitude)?,
        EclipticLatitude::from_degrees(latitude)?,
        speed,
        motion,
    )
}

/// Истинная (оскулирующая) Лилит на момент [`Moment`] в истинной эклиптике
/// даты.
///
/// Это апогей мгновенной оскулирующей орбиты Луны по геоцентрическим
/// положению и скорости из [`Ephemeris::moon_geocentric_state`]
/// (`docs/conventions/astronomy.md` §6.2, Swiss `SE_OSCU_APOG`). Термин
/// «истинная» здесь означает именно *osculating*; это не «натуральная» /
/// интерполированная Лилит. Из-за солнечных возмущений оскулирующий апогей
/// колеблется вокруг средней Лилит с амплитудой порядка ±30° и месячным
/// периодом — это нормальное свойство определения.
///
/// Скорость долготы — центральная разность с шагом 0.01 суток по полному
/// расчёту (у границ диапазона/валидности эфемериды — односторонняя);
/// знак задаёт [`Motion`].
///
/// # Ошибки
///
/// Ошибки диапазона/эфемериды (включая `OutOfValidity`) и неконечный или
/// вырожденный вывод состояния Луны пробрасываются как [`Error`].
pub fn true_lilith(ephemeris: &dyn Ephemeris, moment: &Moment) -> Result<DerivedPosition, Error> {
    true_lilith_position(ephemeris, moment)
}

/// Положение фиктивной точки Селена (Белая Луна) на момент [`Moment`].
///
/// Селена — не астрономический объект: у неё нет общепринятой эфемериды,
/// поэтому долгота целиком определяется переданной конвенцией
/// [`SelenaConvention`] (по умолчанию — условное равномерное движение за 7
/// юлианских лет, `242.22°` на `2000-01-01T00:00:00 TT`; см.
/// [`SelenaConvention::default`]). Долгота возвращается непосредственно в
/// тропическом зодиаке даты (без прецессии/нутации/аберрации), широта `0°`,
/// скорость постоянна (`360 / period_days`), движение всегда `Direct`.
///
/// `ephemeris` не требуется. Момент должен лежать в гарантированном
/// диапазоне TT `[1600-01-01, 2401-01-01)`; иначе возвращается
/// [`Error::Range`]. Если параметры конвенции невалидны (например, созданы
/// через десериализацию в обход конструктора), возвращается
/// [`Error::Input`].
pub fn selena_position(
    moment: &Moment,
    convention: &SelenaConvention,
) -> Result<DerivedPosition, Error> {
    let tt = moment.tt();
    validate_tt_range(tt)?;
    let longitude = convention.longitude_at(tt.to_jd())?;
    let speed = convention.speed_deg_per_day();
    if !speed.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "selena.longitude_speed_deg_per_day",
        }));
    }
    let latitude = EclipticLatitude::from_degrees(0.0)?;
    let motion = motion_from_speed(speed);
    DerivedPosition::new(longitude, latitude, Some(speed), Some(motion))
}

/// Положение Лилит выбранного вида на момент [`Moment`] в истинной
/// эклиптике даты.
///
/// * [`LilithKind::Mean`] — средняя Лилит ([`mean_lilith`], эфемерида не
///   используется);
/// * [`LilithKind::True`] — истинная/оскулирующая Лилит ([`true_lilith`]).
pub fn lilith_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    kind: LilithKind,
) -> Result<DerivedPosition, Error> {
    match kind {
        LilithKind::Mean => mean_lilith(moment),
        LilithKind::True => true_lilith(ephemeris, moment),
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "lilith_kind",
            message: "unsupported Lilith kind",
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn derived_position_constructor_validates() {
        let lon = EclipticLongitude::from_degrees(10.0).unwrap();
        let lat = EclipticLatitude::from_degrees(3.0).unwrap();
        let direct = DerivedPosition::new(lon, lat, Some(0.5), Some(Motion::Direct)).unwrap();
        assert_eq!(direct.motion(), Some(Motion::Direct));
        let derived = DerivedPosition::new(lon, lat, Some(-0.5), None).unwrap();
        assert_eq!(derived.motion(), Some(Motion::Retrograde));
        assert!(DerivedPosition::new(lon, lat, Some(0.5), Some(Motion::Retrograde)).is_err());
        assert!(DerivedPosition::new(lon, lat, Some(f64::NAN), None).is_err());
        let zero = DerivedPosition::new(lon, lat, Some(-0.0), None).unwrap();
        assert_eq!(zero.longitude_speed_deg_per_day(), Some(0.0));
        assert!(
            zero.longitude_speed_deg_per_day()
                .unwrap()
                .is_sign_positive()
        );
        assert_eq!(zero.motion(), Some(Motion::Direct));
    }

    #[test]
    fn run_constructor_test() {
        derived_position_constructor_validates();
    }

    fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
        use genitura_time::{AmbiguityPolicy, CivilDateTime, TimeZone};
        let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil");
        Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
    }

    #[test]
    fn selena_default_convention_matches_documented_linear_model() {
        let convention = SelenaConvention::default();
        for (year, month, day, hour, minute, second) in [
            (2000, 1, 1, 0, 0, 0),
            (2010, 6, 15, 12, 0, 0),
            (2024, 7, 15, 12, 30, 0),
            (1600, 1, 1, 0, 0, 0),
            (2400, 12, 31, 22, 0, 0),
        ] {
            let moment = moment_utc(year, month, day, hour, minute, second);
            let position = selena_position(&moment, &convention).expect("Selena position");
            let expected = convention
                .longitude_at(moment.tt().to_jd())
                .expect("convention longitude");
            assert_eq!(position.longitude().degrees(), expected.degrees());
            assert_eq!(position.latitude().degrees(), 0.0);
            assert!(position.latitude().degrees().is_sign_positive());
            assert_eq!(
                position.longitude_speed_deg_per_day(),
                Some(convention.speed_deg_per_day())
            );
            assert_eq!(position.motion(), Some(Motion::Direct));
            assert!((0.0..360.0).contains(&position.longitude().degrees()));
        }
    }

    #[test]
    fn selena_custom_convention_and_general_member_behavior() {
        let moment = moment_utc(2024, 7, 15, 12, 30, 0);
        let default = selena_position(&moment, &SelenaConvention::default()).expect("default");
        let custom =
            SelenaConvention::mean_seven_year(2_451_545.0, 0.0).expect("custom convention");
        let custom_position = selena_position(&moment, &custom).expect("custom Selena");
        assert_ne!(default.longitude(), custom_position.longitude());
        assert_eq!(
            custom_position.longitude().degrees(),
            custom.longitude_at(moment.tt().to_jd()).unwrap().degrees()
        );
        let slow = SelenaConvention::uniform(2_451_545.0, 15.0, 365.25).expect("uniform");
        let slow_position = selena_position(&moment, &slow).expect("uniform Selena");
        assert!(
            (slow_position.longitude_speed_deg_per_day().unwrap() - 360.0 / 365.25).abs() < 1e-12
        );
        assert_eq!(slow_position.motion(), Some(Motion::Direct));

        // Валидация параметров конвенции.
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(SelenaConvention::mean_seven_year(bad, 0.0).is_err());
            assert!(SelenaConvention::mean_seven_year(0.0, bad).is_err());
            assert!(SelenaConvention::uniform(0.0, 0.0, bad).is_err());
        }
        assert!(SelenaConvention::uniform(0.0, 0.0, 0.0).is_err());
        assert!(SelenaConvention::uniform(0.0, 0.0, -1.0).is_err());

        // Полный оборот за период возвращает ту же долготу.
        let convention = SelenaConvention::default();
        let start = 2_451_545.0;
        let end = start + convention.period_days();
        let start_lon = convention.longitude_at(start).unwrap().degrees();
        let end_lon = convention.longitude_at(end).unwrap().degrees();
        let mut delta = (end_lon - start_lon).abs();
        delta = delta.min(360.0 - delta);
        assert!(delta < 1e-9, "delta after one period = {delta}");
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DerivedPositionRaw {
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    longitude_speed_deg_per_day: genitura_core::serde_helpers::RequiredOption<f64>,
    motion: genitura_core::serde_helpers::RequiredOption<Motion>,
}

#[cfg(feature = "serde")]
impl From<DerivedPosition> for DerivedPositionRaw {
    fn from(position: DerivedPosition) -> Self {
        Self {
            longitude: position.longitude,
            latitude: position.latitude,
            longitude_speed_deg_per_day: genitura_core::serde_helpers::RequiredOption(
                position.longitude_speed_deg_per_day,
            ),
            motion: genitura_core::serde_helpers::RequiredOption(position.motion),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DerivedPositionRaw> for DerivedPosition {
    type Error = Error;

    fn try_from(raw: DerivedPositionRaw) -> Result<Self, Self::Error> {
        DerivedPosition::new(
            raw.longitude,
            raw.latitude,
            raw.longitude_speed_deg_per_day.0,
            raw.motion.0,
        )
    }
}

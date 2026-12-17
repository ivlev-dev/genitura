//! Горизонтные события: восходы, закаты и верхние/нижние кульминации.
//!
//! Высота тела вычисляется по видимому **топоцентрическому** положению
//! (`docs/adr/0001-architecture.md` §7.3) и является геометрической: рефракция
//! в `horizontal_position` не добавляется. Для событий по умолчанию
//! используется эффективный порог высоты центра тела:
//!
//! * Солнце: `−0.8333°` (стандартная рефракция у горизонта ~34′ +
//!   полудиаметр ~16′);
//! * Луна: `−0.8333°` по топоцентрической высоте. В классической формуле
//!   Meeus порог `+0.125°` задан для **геоцентрической** высоты и включает
//!   горизонтальный параллакс (~57′); поскольку здесь положение уже
//!   топоцентрическое, параллакс применён векторно, а на геометрической
//!   топоцентрической высоте остаётся эффективный порог рефракции и
//!   полудиаметра (`+0.125° − ~57′ ≈ −0.83°`);
//! * остальные тела: `0°` (геометрический центр на горизонте).
//!
//! Явно заданный [`HorizonOptions::horizon_altitude_degrees`] применяется без
//! рефракции и без поправки на полудиаметр: событие происходит при
//! пересечении геометрической топоцентрической высотой центра тела заданного
//! значения.
//!
//! Интервал поиска `(start, end]` ограничен `0 < end − start ≤ 366` суток.
//! Все моменты времени — UTC (`JulianDate<Utc>`); перевод в TT/TDB/UT1 и
//! учёт ΔT/високосных секунд выполняет `genitura-time::Moment`. Поиск
//! детерминирован: фиксированная сетка выборки, бисекция с лимитом итераций
//! и лимит числа событий; бесконечных циклов и паник нет.

use genitura_core::{Body, Error, InputError, JulianDate, Utc, Warning};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::epoch::Epoch;
use crate::horizontal::horizontal_geometry_at;
use crate::math::{PI, wrap_radians_pi};
use crate::topocentric::validate_observer;
use crate::with_warnings::WithWarnings;

/// Эффективный порог высоты центра Солнца по умолчанию (градусы):
/// стандартная рефракция у горизонта + полудиаметр.
pub const DEFAULT_SUN_HORIZON_ALTITUDE_DEG: f64 = -0.8333;
/// Эффективный топоцентрический порог высоты центра Луны по умолчанию
/// (градусы): рефракция + полудиаметр; горизонтальный параллакс уже учтён
/// топоцентрическим положением.
pub const DEFAULT_MOON_HORIZON_ALTITUDE_DEG: f64 = -0.8333;

/// Точность уточнения времени события, суток (~0.86 мс).
const ROOT_TOLERANCE_DAYS: f64 = 1.0e-8;
/// Максимальное число итераций бисекции на одно событие.
const MAX_ROOT_ITERATIONS: usize = 64;
/// Максимальное число событий на запрос (защита от патологических входов).
const MAX_EVENTS: usize = 20_000;
/// Максимальная длина интервала поиска, суток.
const MAX_INTERVAL_DAYS: f64 = 366.0;

/// Параметры поиска горизонтных событий.
///
/// Поля приватны; `HorizonOptions::new()`/`Default` используют стандартные
/// пороги для Sun/Moon/остальных тел. Явный порог применяется без рефракции.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "HorizonOptionsRaw", into = "HorizonOptionsRaw")
)]
pub struct HorizonOptions {
    horizon_altitude_degrees: Option<f64>,
}

impl HorizonOptions {
    /// Создаёт параметры со стандартными порогами.
    pub const fn new() -> Self {
        Self {
            horizon_altitude_degrees: None,
        }
    }

    /// Задаёт явный порог геометрической высоты центра тела, градусы
    /// (`[-90, 90]`, конечное значение).
    pub fn horizon_altitude_degrees(self, deg: f64) -> Result<Self, Error> {
        if !deg.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "horizon_options.horizon_altitude_degrees",
            }));
        }
        if !(-90.0..=90.0).contains(&deg) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "horizon_options.horizon_altitude_degrees",
            }));
        }
        Ok(Self {
            horizon_altitude_degrees: Some(if deg == 0.0 { 0.0 } else { deg }),
        })
    }

    /// Явно заданный порог, если он был установлен.
    #[must_use]
    pub fn explicit_altitude_degrees(self) -> Option<f64> {
        self.horizon_altitude_degrees
    }
}

impl Default for HorizonOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Вид горизонтного события.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HorizonEventKind {
    /// Восход: пересечение порога снизу вверх.
    Rise,
    /// Закат: пересечение порога сверху вниз.
    Set,
    /// Верхняя кульминация (прохождение местного меридиана, `H = 0`).
    UpperTransit,
    /// Нижняя кульминация (противостояние меридиана, `H = 180°`).
    LowerTransit,
}

/// Горизонтное событие в шкале UTC.
///
/// Поля приватны; доступны геттеры. Момент события лежит в полуинтервале
/// `(start_utc, end_utc]` запроса.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "HorizonEventRaw", into = "HorizonEventRaw")
)]
pub struct HorizonEvent {
    kind: HorizonEventKind,
    utc: JulianDate<Utc>,
}

impl HorizonEvent {
    /// Создаёт событие заданного вида на момент UTC.
    pub fn new(kind: HorizonEventKind, utc: JulianDate<Utc>) -> Self {
        Self { kind, utc }
    }

    /// Вид события.
    #[must_use]
    pub fn kind(self) -> HorizonEventKind {
        self.kind
    }

    /// Момент события в UTC.
    #[must_use]
    pub fn utc(self) -> JulianDate<Utc> {
        self.utc
    }
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    altitude_deg: f64,
    hour_angle_rad: f64,
}

fn sample_at(
    ephemeris: &dyn Ephemeris,
    observer: &genitura_core::Observer,
    body: Body,
    jd_utc: f64,
) -> Result<Sample, Error> {
    let utc = JulianDate::<Utc>::from_jd(jd_utc)?;
    let moment = Moment::from_utc(utc)?;
    sample_from_moment(ephemeris, observer, body, &moment)
}

fn sample_from_moment(
    ephemeris: &dyn Ephemeris,
    observer: &genitura_core::Observer,
    body: Body,
    moment: &Moment,
) -> Result<Sample, Error> {
    let epoch = Epoch::from_moment(moment)?;
    let geometry = horizontal_geometry_at(ephemeris, epoch, observer, body)?;
    Ok(Sample {
        altitude_deg: geometry.position.altitude_deg(),
        hour_angle_rad: geometry.hour_angle_rad,
    })
}

fn phase_for_transit(hour_angle_rad: f64, upper: bool) -> Result<f64, Error> {
    if upper {
        wrap_radians_pi(hour_angle_rad)
    } else {
        wrap_radians_pi(hour_angle_rad - PI)
    }
}

fn bisect<F>(
    mut left: f64,
    mut right: f64,
    mut f_left: f64,
    f_right: f64,
    mut eval: F,
) -> Result<f64, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    if f_left == 0.0 {
        return Ok(left);
    }
    if f_right == 0.0 {
        return Ok(right);
    }
    if !(f_left.is_finite() && f_right.is_finite()) {
        return Err(Error::Input(InputError::NonFinite {
            field: "horizon_events.altitude",
        }));
    }
    if (f_left < 0.0) == (f_right < 0.0) {
        return Err(Error::Input(InputError::InvalidValue {
            field: "horizon_events",
            message: "event bracket has no sign change",
        }));
    }
    for _ in 0..MAX_ROOT_ITERATIONS {
        let mid = 0.5 * (left + right);
        if (right - left).abs() <= ROOT_TOLERANCE_DAYS {
            return Ok(mid);
        }
        let f_mid = eval(mid)?;
        if !f_mid.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "horizon_events.altitude",
            }));
        }
        if f_mid == 0.0 {
            return Ok(mid);
        }
        if (f_left < 0.0) == (f_mid < 0.0) {
            left = mid;
            f_left = f_mid;
        } else {
            right = mid;
        }
    }
    Err(Error::Input(InputError::InvalidValue {
        field: "horizon_events",
        message: "event root did not converge",
    }))
}

fn push_event(
    events: &mut Vec<HorizonEvent>,
    kind: HorizonEventKind,
    jd: f64,
    start_jd: f64,
) -> Result<(), Error> {
    if jd > start_jd {
        if events.len() >= MAX_EVENTS {
            return Err(Error::Input(InputError::InvalidValue {
                field: "horizon_events",
                message: "too many horizon events",
            }));
        }
        events.push(HorizonEvent::new(kind, JulianDate::<Utc>::from_jd(jd)?));
    }
    Ok(())
}

fn kind_rank(kind: HorizonEventKind) -> u8 {
    match kind {
        HorizonEventKind::Rise => 0,
        HorizonEventKind::Set => 1,
        HorizonEventKind::UpperTransit => 2,
        HorizonEventKind::LowerTransit => 3,
    }
}

/// Находит восходы, закаты и кульминации тела на интервале `(start_utc, end_utc]`.
///
/// Интервал должен удовлетворять `0 < end_utc − start_utc ≤ 366` суток; иначе
/// возвращается [`Error::Input`]. События возвращаются в хронологическом
/// порядке. В полярный день/ночь восходы и закаты отсутствуют (это не
/// ошибка), а кульминации возвращаются, если тело определено.
///
/// Предупреждения результата — временные предупреждения [`Moment`] на
/// границах интервала (например, `EstimatedDeltaT`/`Pre1972CivilTimeApproximation`),
/// без дубликатов.
pub fn horizon_events(
    ephemeris: &dyn Ephemeris,
    observer: &genitura_core::Observer,
    body: Body,
    start_utc: JulianDate<Utc>,
    end_utc: JulianDate<Utc>,
    options: &HorizonOptions,
) -> Result<WithWarnings<Vec<HorizonEvent>>, Error> {
    validate_observer(observer)?;
    let start_jd = start_utc.to_jd();
    let end_jd = end_utc.to_jd();
    let span = end_jd - start_jd;
    if !span.is_finite() || span <= 0.0 || span > MAX_INTERVAL_DAYS {
        return Err(Error::Input(InputError::InvalidValue {
            field: "horizon_events.interval",
            message: "require 0 < end_utc - start_utc <= 366 days",
        }));
    }

    let start_moment = Moment::from_utc(start_utc)?;
    let end_moment = Moment::from_utc(end_utc)?;
    let mut warnings: Vec<Warning> = Vec::new();
    for warning in start_moment.warnings().iter().chain(end_moment.warnings()) {
        if !warnings.contains(warning) {
            warnings.push(warning.clone());
        }
    }

    let threshold_deg = match options.horizon_altitude_degrees {
        Some(value) => value,
        None => match body {
            Body::Sun => DEFAULT_SUN_HORIZON_ALTITUDE_DEG,
            Body::Moon => DEFAULT_MOON_HORIZON_ALTITUDE_DEG,
            _ => 0.0,
        },
    };

    // Шаг выборки: достаточно малый, чтобы не пропускать пересечения порога
    // и кульминации, и при этом ограниченный сверху числом шагов.
    let step_days = match body {
        Body::Moon => 1.0 / 96.0,
        Body::Sun => 1.0 / 48.0,
        _ => 1.0 / 24.0,
    };
    let segments = ((span / step_days).ceil() as usize).max(1);

    let mut events: Vec<HorizonEvent> = Vec::new();
    let mut previous_time = start_jd;
    let mut previous = sample_from_moment(ephemeris, observer, body, &start_moment)?;

    for index in 1..=segments {
        let current_time = if index == segments {
            end_jd
        } else {
            start_jd + span * (index as f64 / segments as f64)
        };
        let current = sample_at(ephemeris, observer, body, current_time)?;

        let f0 = previous.altitude_deg - threshold_deg;
        let f1 = current.altitude_deg - threshold_deg;
        if f0 < 0.0 && f1 >= 0.0 {
            let root = if f1 == 0.0 {
                current_time
            } else {
                bisect(previous_time, current_time, f0, f1, |t| {
                    Ok(sample_at(ephemeris, observer, body, t)?.altitude_deg - threshold_deg)
                })?
            };
            push_event(&mut events, HorizonEventKind::Rise, root, start_jd)?;
        } else if f0 > 0.0 && f1 <= 0.0 {
            let root = if f1 == 0.0 {
                current_time
            } else {
                bisect(previous_time, current_time, f0, f1, |t| {
                    Ok(sample_at(ephemeris, observer, body, t)?.altitude_deg - threshold_deg)
                })?
            };
            push_event(&mut events, HorizonEventKind::Set, root, start_jd)?;
        }

        for (upper, kind) in [
            (true, HorizonEventKind::UpperTransit),
            (false, HorizonEventKind::LowerTransit),
        ] {
            let p0 = phase_for_transit(previous.hour_angle_rad, upper)?;
            let p1 = phase_for_transit(current.hour_angle_rad, upper)?;
            if p0 < 0.0 && p1 >= 0.0 && (p1 - p0) < PI {
                let root = if p1 == 0.0 {
                    current_time
                } else {
                    bisect(previous_time, current_time, p0, p1, |t| {
                        let sample = sample_at(ephemeris, observer, body, t)?;
                        phase_for_transit(sample.hour_angle_rad, upper)
                    })?
                };
                push_event(&mut events, kind, root, start_jd)?;
            }
        }

        previous_time = current_time;
        previous = current;
    }

    // Если из-за точности выборки/бисекции корень оказался чуть позже конца
    // интервала — отбрасываем его; фильтр по `(start, end]` применяется и тут.
    events.retain(|event| {
        let jd = event.utc().to_jd();
        jd > start_jd && jd <= end_jd
    });
    events.sort_by(|a, b| {
        a.utc()
            .to_jd()
            .total_cmp(&b.utc().to_jd())
            .then_with(|| kind_rank(a.kind()).cmp(&kind_rank(b.kind())))
    });

    Ok(WithWarnings::new(events, warnings))
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HorizonOptionsRaw {
    horizon_altitude_degrees: genitura_core::serde_helpers::RequiredOption<f64>,
}

#[cfg(feature = "serde")]
impl From<HorizonOptions> for HorizonOptionsRaw {
    fn from(options: HorizonOptions) -> Self {
        Self {
            horizon_altitude_degrees: genitura_core::serde_helpers::RequiredOption(
                options.horizon_altitude_degrees,
            ),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<HorizonOptionsRaw> for HorizonOptions {
    type Error = Error;

    fn try_from(raw: HorizonOptionsRaw) -> Result<Self, Self::Error> {
        let options = HorizonOptions::new();
        match raw.horizon_altitude_degrees.0 {
            Some(degrees) => options.horizon_altitude_degrees(degrees),
            None => Ok(options),
        }
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HorizonEventRaw {
    kind: HorizonEventKind,
    utc_jd: f64,
}

#[cfg(feature = "serde")]
impl From<HorizonEvent> for HorizonEventRaw {
    fn from(event: HorizonEvent) -> Self {
        Self {
            kind: event.kind,
            utc_jd: event.utc.to_jd(),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<HorizonEventRaw> for HorizonEvent {
    type Error = Error;

    fn try_from(raw: HorizonEventRaw) -> Result<Self, Self::Error> {
        let utc = JulianDate::<Utc>::from_jd(raw.utc_jd)?;
        Ok(HorizonEvent::new(raw.kind, utc))
    }
}

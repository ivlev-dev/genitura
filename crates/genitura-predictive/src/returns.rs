//! Соляры (солнечные возвраты), лунары (лунные возвраты) и планетарные
//! возвраты.
//!
//! # Определение возврата
//!
//! Возврат ищется по видимой **геоцентрической тропической** долготе:
//! момент `t` (UTC) является солнечным (лунным/планетарным) возвратом, если
//! `apparent_position(ephemeris, t, None, body)` равен натальной
//! тропической геоцентрической долготе того же тела. Натальная долгота
//! восстанавливается из геоцентрической [`NatalChart`] как
//! `зодиакальная + сдвиг зодиака натального момента` (`NatalChart::zodiac_offset_degrees`:
//! айанамша для сидерической карты, долгота Северного узла для драконической,
//! `0` для тропической); для топоцентрической натальной карты либо при
//! отсутствии тела в позициях она пересчитывается геоцентрически на
//! натальный момент.
//!
//! Карта возврата всегда строится в зодиаке натальной карты: для
//! сидерической или драконической натальной карты возврат всё равно
//! находится по видимой геоцентрической тропической долготе, а карта
//! возврата проецируется на айанамшу или долготу Северного узла **момента
//! возврата** (поэтому долгота Солнца/Луны в карте возврата может отличаться
//! от натальной — это ожидаемо).
//!
//! # Параметр `year` у [`solar_return`]
//!
//! `year` — григорианский год **годовщины** (приблизительной даты дня
//! рождения в UTC): якорь берётся по UTC-гражданской дате натального момента
//! в году `year` (29 февраля в невисокосный год заменяется на 28 февраля), и
//! корень ищется в окне `±10` суток вокруг якоря. Поэтому для рождения около
//! полуночи 1 января точный момент возврата может попасть в соседний
//! григорианский год (например, для 2000-01-01 12:00 UTC возврат «за 2025
//! год» происходит 2024-12-31 13:32 UTC). Для поиска по точному моменту
//! используйте [`solar_return_after`].
//!
//! # Поиск корня и допуск
//!
//! Используется гибридный метод секущих с бисекцией (bracketed secant) по
//! знаковой разности долгот с контролем ширины интервала по времени
//! [`ReturnOptions::get_tolerance_seconds`] (по умолчанию 0.5 с; при скорости
//! Солнца ~1°/сутки это <0.03″ по долготе, для Луны ~0.55″/с — <0.3″).
//! Выход за гарантированный диапазон/окно валидности эфемериды и отсутствие
//! корня в окне поиска дают типизированные ошибки.
//!
//! [`solar_return_after`] возвращает первый солнечный возврат не раньше
//! `target` (окно поиска 370 суток), [`lunar_return`] — первый лунный возврат
//! не раньше `target` (окно поиска 32 суток, период Луны ~27.3 суток).
//!
//! # Планетарные возвраты
//!
//! [`planetary_return`] (и синоним [`planetary_return_after`]) находит первый
//! момент `t >= target`, когда видимая геоцентрическая тропическая долгота
//! планеты равна её натальной тропической геоцентрической долготе.
//! Возврат — **первое пересечение** целевой долготы после `target` в любом
//! направлении (при ретроградной петле планета может пересечь целевую
//! долготу до трёх раз подряд; берётся самое раннее пересечение, не раньше
//! `target`). Поиск идёт с фиксированным шагом по времени, поэтому шаг
//! выбран так, чтобы максимальное видимое перемещение планеты за шаг было
//! заведомо меньше `180°`; пересечения ищутся по смене знака знаковой разности
//! долгот с отбрасыванием разрывов `±180°` и уточняются бисекцией.
//!
//! Окно поиска (сутки от `target`) и шаг сканирования:
//!
//! | Тело | Окно, сут | Шаг, сут |
//! |---|---:|---:|
//! | Меркурий | 240 | 3 |
//! | Венера | 1200 | 5 |
//! | Марс | 1700 | 8 |
//! | Юпитер | 4400 | 20 |
//! | Сатурн | 11000 | 35 |
//! | Уран | 31000 | 60 |
//! | Нептун | 61000 | 90 |
//! | Плутон | 92000 | 120 |
//!
//! Окна покрывают сидерический период тела с запасом (возврат долготы может
//! произойти в пределах ретроградной петли около сидерического возврата).
//! Для Солнца и Луны [`planetary_return`] делегирует [`solar_return_after`]
//! и [`lunar_return`] соответственно (`kind()` результата — `Solar`/`Lunar`);
//! для остальных планет `kind()` — [`ReturnKind::Planetary`].

use std::fmt;

use genitura_astro::apparent_position;
use genitura_chart::{BirthData, NatalChart};
use genitura_core::{
    Body, ChartOptions, EclipticLongitude, Error, InputError, JulianDate, Observer, Utc, Zodiac,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::{
    CivilDateTime, Moment, civil_from_julian_date, days_in_month, julian_date_from_civil,
};

use crate::util::{natal_tropical_geocentric_longitude, wrap_degrees_180};

/// Допуск поиска корня по умолчанию, секунды времени.
pub const DEFAULT_RETURN_TOLERANCE_SECONDS: f64 = 0.5;
/// Максимально допустимый пользовательский допуск поиска корня, секунды.
pub const MAX_RETURN_TOLERANCE_SECONDS: f64 = 3600.0;
/// Максимальное число итераций бисекции.
const MAX_ROOT_ITERATIONS: usize = 80;

/// Вид возврата.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReturnKind {
    /// Солнечный возврат (соляр).
    Solar,
    /// Лунный возврат (лунар).
    Lunar,
    /// Планетарный возврат указанного тела (кроме Солнца и Луны).
    Planetary(Body),
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
enum ReturnKindSerde {
    Solar,
    Lunar,
    Planetary(Body),
}

#[cfg(feature = "serde")]
impl serde::Serialize for ReturnKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let raw = match *self {
            Self::Solar => ReturnKindSerde::Solar,
            Self::Lunar => ReturnKindSerde::Lunar,
            Self::Planetary(body) => {
                if matches!(body, Body::Sun | Body::Moon) {
                    return Err(serde::ser::Error::custom(
                        "planetary return kind requires a body other than Sun or Moon",
                    ));
                }
                ReturnKindSerde::Planetary(body)
            }
        };
        serde::Serialize::serialize(&raw, serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ReturnKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = <ReturnKindSerde as serde::Deserialize>::deserialize(deserializer)?;
        match raw {
            ReturnKindSerde::Solar => Ok(Self::Solar),
            ReturnKindSerde::Lunar => Ok(Self::Lunar),
            ReturnKindSerde::Planetary(body) => {
                if matches!(body, Body::Sun | Body::Moon) {
                    return Err(serde::de::Error::custom(
                        "planetary return kind requires a body other than Sun or Moon",
                    ));
                }
                Ok(Self::Planetary(body))
            }
        }
    }
}

/// Опции расчёта солнечного или лунного возврата.
///
/// Поля приватны; доступны builder-методы и геттеры. `Debug` безопасен:
/// [`Observer`] и [`ChartOptions`] редактируют/не содержат персональных данных.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ReturnOptionsRaw", into = "ReturnOptionsRaw")
)]
pub struct ReturnOptions {
    observer: Option<Observer>,
    chart_options: Option<ChartOptions>,
    tolerance_seconds: f64,
}

impl ReturnOptions {
    /// Опции по умолчанию: место возврата — место рождения (наблюдатель
    /// натальной карты), опции карты возврата — опции натальной карты с
    /// зодиаком натальной карты, допуск поиска 0.5 с.
    pub fn new() -> Self {
        Self::default()
    }

    /// Явно задаёт место расчёта карты возврата.
    pub fn observer(mut self, observer: Observer) -> Self {
        self.observer = Some(observer);
        self
    }

    /// Задаёт опции карты возврата.
    ///
    /// Зодиак переопределяется на зодиак натальной карты при построении
    /// карты возврата.
    pub fn chart_options(mut self, chart_options: ChartOptions) -> Self {
        self.chart_options = Some(chart_options);
        self
    }

    /// Задаёт допуск поиска корня по времени в секундах.
    ///
    /// Допустимый диапазон: конечное значение в `(0, 3600]` секунд.
    pub fn tolerance_seconds(mut self, seconds: f64) -> Result<Self, Error> {
        validate_tolerance_seconds(seconds)?;
        self.tolerance_seconds = seconds;
        Ok(self)
    }

    /// Явно заданное место возврата, если оно есть.
    pub fn get_observer(&self) -> Option<Observer> {
        self.observer
    }

    /// Явно заданные опции карты возврата, если они есть.
    pub fn get_chart_options(&self) -> Option<&ChartOptions> {
        self.chart_options.as_ref()
    }

    /// Допуск поиска корня по времени в секундах.
    pub fn get_tolerance_seconds(&self) -> f64 {
        self.tolerance_seconds
    }
}

impl Default for ReturnOptions {
    fn default() -> Self {
        Self {
            observer: None,
            chart_options: None,
            tolerance_seconds: DEFAULT_RETURN_TOLERANCE_SECONDS,
        }
    }
}

/// Результат расчёта возврата: карта возврата и отклонение по долготе.
///
/// [`Debug`] не раскрывает данные рождения: вложенная [`NatalChart`] имеет
/// редактированный `Debug`.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ReturnChartRaw", into = "ReturnChartRaw")
)]
pub struct ReturnChart {
    kind: ReturnKind,
    chart: NatalChart,
    deviation_arcsec: f64,
}

/// Синоним [`ReturnChart`] для солнечного возврата.
pub type SolarReturn = ReturnChart;
/// Синоним [`ReturnChart`] для лунного возврата.
pub type LunarReturn = ReturnChart;

impl fmt::Debug for ReturnChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReturnChart")
            .field("kind", &self.kind)
            .field("deviation_arcsec", &self.deviation_arcsec)
            .field("chart", &self.chart)
            .finish()
    }
}

impl ReturnChart {
    /// Вид возврата.
    pub fn kind(&self) -> ReturnKind {
        self.kind
    }

    /// Карта возврата, построенная на момент возврата.
    pub fn chart(&self) -> &NatalChart {
        &self.chart
    }

    /// Извлекает карту возврата, отбрасывая метаданные возврата.
    pub fn into_chart(self) -> NatalChart {
        self.chart
    }

    /// Момент возврата (из карты возврата).
    pub fn moment(&self) -> &Moment {
        self.chart.moment()
    }

    /// Зодиак карты возврата (совпадает с зодиаком натальной карты).
    pub fn zodiac(&self) -> Zodiac {
        self.chart.zodiac()
    }

    /// Отклонение фактической геоцентрической тропической долготы тела в
    /// момент возврата от натальной целевой долготы:
    /// `wrap180(actual − target) × 3600`, угловые секунды.
    pub fn deviation_arcsec(&self) -> f64 {
        self.deviation_arcsec
    }
}

fn validate_tolerance_seconds(seconds: f64) -> Result<f64, Error> {
    if !seconds.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "return_tolerance_seconds",
        }));
    }
    if seconds <= 0.0 || seconds > MAX_RETURN_TOLERANCE_SECONDS {
        return Err(Error::Input(InputError::OutOfRange {
            field: "return_tolerance_seconds",
        }));
    }
    Ok(seconds)
}

fn body_longitude_diff(
    ephemeris: &dyn Ephemeris,
    jd_utc: f64,
    body: Body,
    target: EclipticLongitude,
) -> Result<f64, Error> {
    let utc = JulianDate::<Utc>::from_jd(jd_utc)?;
    let moment = Moment::from_utc(utc)?;
    let actual = apparent_position(ephemeris, &moment, None, body)?.longitude();
    let difference = wrap_degrees_180(actual.degrees() - target.degrees());
    if !difference.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "return_longitude_difference",
        }));
    }
    Ok(difference)
}

fn bisect_crossing<F>(
    f: &mut F,
    mut lo: f64,
    mut hi: f64,
    tolerance_days: f64,
    field: &'static str,
) -> Result<f64, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    if !lo.is_finite() || !hi.is_finite() || hi <= lo {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "invalid search bracket",
        }));
    }
    let mut f_lo = f(lo)?;
    let mut f_hi = f(hi)?;
    if f_lo > 0.0 || f_hi < 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "return is not bracketed",
        }));
    }
    if f_lo == 0.0 {
        return Ok(lo);
    }
    if f_hi == 0.0 {
        return Ok(hi);
    }
    let mut iterations = 0usize;
    while hi - lo > tolerance_days {
        if iterations >= MAX_ROOT_ITERATIONS {
            return Err(Error::Input(InputError::InvalidValue {
                field,
                message: "return root search did not converge",
            }));
        }
        // Секущая по концам интервала; каждый четвёртый шаг и случаи
        // выхода кандидата за скобку — обычная бисекция.
        let candidate = if iterations % 4 == 3 {
            lo + 0.5 * (hi - lo)
        } else {
            let denominator = f_hi - f_lo;
            if denominator.is_finite() && denominator > 0.0 {
                let secant = lo - f_lo * (hi - lo) / denominator;
                if secant > lo && secant < hi {
                    secant
                } else {
                    lo + 0.5 * (hi - lo)
                }
            } else {
                lo + 0.5 * (hi - lo)
            }
        };
        let f_candidate = f(candidate)?;
        if f_candidate == 0.0 {
            return Ok(candidate);
        }
        if f_candidate < 0.0 {
            lo = candidate;
            f_lo = f_candidate;
        } else {
            hi = candidate;
            f_hi = f_candidate;
        }
        iterations += 1;
    }
    Ok(lo + 0.5 * (hi - lo))
}

fn find_crossing_up<F>(
    f: &mut F,
    start: f64,
    span_days: f64,
    step_days: f64,
    tolerance_days: f64,
    field: &'static str,
) -> Result<f64, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    if !start.is_finite() || !span_days.is_finite() || !step_days.is_finite() || step_days <= 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "invalid search window",
        }));
    }
    let first_value = f(start)?;
    if first_value == 0.0 {
        return Ok(start);
    }
    let max_steps = (span_days / step_days).ceil();
    if !max_steps.is_finite() || max_steps <= 0.0 || max_steps > 1_000_000.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "invalid search window",
        }));
    }
    let max_steps = max_steps as u64;
    let mut previous_t = start;
    let mut previous_value = first_value;
    for index in 1..=max_steps {
        let current_t = start + index as f64 * step_days;
        let current_value = f(current_t)?;
        if previous_value <= 0.0 && current_value >= 0.0 && current_value > previous_value {
            return bisect_crossing(f, previous_t, current_t, tolerance_days, field);
        }
        previous_t = current_t;
        previous_value = current_value;
    }
    Err(Error::Input(InputError::InvalidValue {
        field,
        message: "no return found in search window",
    }))
}

fn bisect_sign_change<F>(
    f: &mut F,
    mut lo: f64,
    mut hi: f64,
    mut f_lo: f64,
    mut f_hi: f64,
    tolerance_days: f64,
    field: &'static str,
) -> Result<f64, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    if !lo.is_finite() || !hi.is_finite() || hi <= lo || !tolerance_days.is_finite() {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "invalid search bracket",
        }));
    }
    if f_lo == 0.0 {
        return Ok(lo);
    }
    if f_hi == 0.0 {
        return Ok(hi);
    }
    if f_lo * f_hi > 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "return is not bracketed",
        }));
    }
    let mut iterations = 0usize;
    while hi - lo > tolerance_days {
        if iterations >= MAX_ROOT_ITERATIONS {
            return Err(Error::Input(InputError::InvalidValue {
                field,
                message: "return root search did not converge",
            }));
        }
        let mid = lo + 0.5 * (hi - lo);
        let candidate = if iterations % 4 == 3 {
            mid
        } else {
            let denominator = f_hi - f_lo;
            if denominator.is_finite() && denominator != 0.0 {
                let secant = lo - f_lo * (hi - lo) / denominator;
                if secant > lo && secant < hi {
                    secant
                } else {
                    mid
                }
            } else {
                mid
            }
        };
        let f_candidate = f(candidate)?;
        if f_candidate == 0.0 {
            return Ok(candidate);
        }
        if f_lo.signum() == f_candidate.signum() {
            lo = candidate;
            f_lo = f_candidate;
        } else {
            hi = candidate;
            f_hi = f_candidate;
        }
        iterations += 1;
    }
    Ok(lo + 0.5 * (hi - lo))
}

/// Ищет первое пересечение нуля функции `f` на `[start, start + span_days]`
/// в любом направлении, отбрасывая разрывы `±180°` знаковой разности долгот.
fn find_first_crossing<F>(
    f: &mut F,
    start: f64,
    span_days: f64,
    step_days: f64,
    tolerance_days: f64,
    field: &'static str,
) -> Result<f64, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    if !start.is_finite() || !span_days.is_finite() || !step_days.is_finite() || step_days <= 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "invalid search window",
        }));
    }
    let max_steps = (span_days / step_days).ceil();
    if !max_steps.is_finite() || max_steps <= 0.0 || max_steps > 1_000_000.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "invalid search window",
        }));
    }
    let max_steps = max_steps as u64;
    let mut previous_t = start;
    let mut previous_value = f(previous_t)?;
    if previous_value == 0.0 {
        return Ok(start);
    }
    for index in 1..=max_steps {
        let current_t = start + index as f64 * step_days;
        let current_value = f(current_t)?;
        if current_value == 0.0 {
            return Ok(current_t);
        }
        if previous_value.signum() != current_value.signum()
            && (current_value - previous_value).abs() < 180.0
        {
            return bisect_sign_change(
                f,
                previous_t,
                current_t,
                previous_value,
                current_value,
                tolerance_days,
                field,
            );
        }
        previous_t = current_t;
        previous_value = current_value;
    }
    Err(Error::Input(InputError::InvalidValue {
        field,
        message: "no return found in search window",
    }))
}

fn planetary_search_window(body: Body) -> Result<(f64, f64), Error> {
    let (span_days, step_days) = match body {
        Body::Mercury => (240.0, 3.0),
        Body::Venus => (1200.0, 5.0),
        Body::Mars => (1700.0, 8.0),
        Body::Jupiter => (4400.0, 20.0),
        Body::Saturn => (11000.0, 35.0),
        Body::Uranus => (31000.0, 60.0),
        Body::Neptune => (61000.0, 90.0),
        Body::Pluto => (92000.0, 120.0),
        _ => {
            return Err(Error::Input(InputError::InvalidValue {
                field: "planetary_return.body",
                message: "unsupported body for a planetary return",
            }));
        }
    };
    Ok((span_days, step_days))
}

fn solar_anchor_jd(natal: &NatalChart, year: i32) -> Result<f64, Error> {
    let natal_civil = civil_from_julian_date(natal.moment().utc().to_jd())?;
    let month = natal_civil.month();
    let max_day = days_in_month(year, month).ok_or(Error::Input(InputError::InvalidValue {
        field: "solar_return.year",
        message: "invalid anniversary date",
    }))?;
    let day = natal_civil.day().min(max_day);
    let civil = CivilDateTime::new(
        year,
        month,
        day,
        natal_civil.hour(),
        natal_civil.minute(),
        natal_civil.second(),
    )?
    .with_nanosecond(natal_civil.nanosecond())?;
    Ok(julian_date_from_civil(&civil))
}

fn build_return_chart(
    ephemeris: &dyn Ephemeris,
    natal: &NatalChart,
    kind: ReturnKind,
    root_jd: f64,
    body: Body,
    target: EclipticLongitude,
    options: &ReturnOptions,
) -> Result<ReturnChart, Error> {
    let utc = JulianDate::<Utc>::from_jd(root_jd)?;
    let moment = Moment::from_utc(utc)?;
    let actual = apparent_position(ephemeris, &moment, None, body)?.longitude();
    let deviation_deg = wrap_degrees_180(actual.degrees() - target.degrees());
    let deviation_arcsec = deviation_deg * 3600.0;
    if !deviation_arcsec.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "return_deviation_arcsec",
        }));
    }

    let observer = options
        .get_observer()
        .unwrap_or_else(|| *natal.birth().observer());
    let birth = BirthData::builder()
        .utc(moment.utc())
        .observer(observer)
        .build()?;
    let mut chart_options = options
        .get_chart_options()
        .cloned()
        .unwrap_or_else(|| natal.options().clone());
    chart_options = chart_options.zodiac(natal.zodiac());
    let chart = NatalChart::compute(ephemeris, &birth, &chart_options)?;

    Ok(ReturnChart {
        kind,
        chart,
        deviation_arcsec,
    })
}

#[cfg(feature = "serde")]
const RETURN_CHART_SCHEMA_VERSION: u32 = 1;
#[cfg(feature = "serde")]
const MAX_DEVIATION_ARCSEC: f64 = 648_000.0;

#[cfg(feature = "serde")]
fn invalid_return(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ReturnOptionsRaw {
    observer: genitura_core::serde_helpers::RequiredOption<Observer>,
    chart_options: genitura_core::serde_helpers::RequiredOption<ChartOptions>,
    tolerance_seconds: f64,
}

#[cfg(feature = "serde")]
impl From<ReturnOptions> for ReturnOptionsRaw {
    fn from(options: ReturnOptions) -> Self {
        Self {
            observer: genitura_core::serde_helpers::RequiredOption(options.observer),
            chart_options: genitura_core::serde_helpers::RequiredOption(options.chart_options),
            tolerance_seconds: options.tolerance_seconds,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ReturnOptionsRaw> for ReturnOptions {
    type Error = Error;

    fn try_from(raw: ReturnOptionsRaw) -> Result<Self, Self::Error> {
        let tolerance_seconds = validate_tolerance_seconds(raw.tolerance_seconds)?;
        Ok(ReturnOptions {
            observer: raw.observer.0,
            chart_options: raw.chart_options.0,
            tolerance_seconds,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ReturnChartRaw {
    schema_version: u32,
    kind: ReturnKind,
    chart: NatalChart,
    deviation_arcsec: f64,
}

#[cfg(feature = "serde")]
impl From<ReturnChart> for ReturnChartRaw {
    fn from(chart: ReturnChart) -> Self {
        Self {
            schema_version: RETURN_CHART_SCHEMA_VERSION,
            kind: chart.kind,
            chart: chart.chart,
            deviation_arcsec: chart.deviation_arcsec,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ReturnChartRaw> for ReturnChart {
    type Error = Error;

    fn try_from(raw: ReturnChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != RETURN_CHART_SCHEMA_VERSION {
            return Err(invalid_return("return_chart", "unsupported schema_version"));
        }
        if let ReturnKind::Planetary(body) = raw.kind {
            if matches!(body, Body::Sun | Body::Moon) {
                return Err(invalid_return(
                    "return_chart.kind",
                    "planetary return kind requires a body other than Sun or Moon",
                ));
            }
        }
        if !raw.deviation_arcsec.is_finite()
            || raw.deviation_arcsec.abs() > MAX_DEVIATION_ARCSEC + 1e-6
        {
            return Err(invalid_return(
                "return_chart.deviation_arcsec",
                "deviation must be finite and within ±180 degrees",
            ));
        }
        Ok(ReturnChart {
            kind: raw.kind,
            chart: raw.chart,
            deviation_arcsec: if raw.deviation_arcsec == 0.0 {
                0.0
            } else {
                raw.deviation_arcsec
            },
        })
    }
}

/// Ищет солнечный возврат, ближайший к дню рождения в григорианском году
/// `year` (см. соглашение о `year` в документации модуля).
///
/// # Ошибки
///
/// * [`Error::Range`]/[`Error::Time`] — якорь или момент возврата вне
///   гарантированного диапазона.
/// * [`Error::Ephemeris`] — ошибка движка (включая `OutOfValidity`,
///   `UnsupportedBody`, `Backend`).
/// * [`Error::Input`] — недопустимый допуск, некорректный год или корень не
///   найден в окне `±10` суток.
pub fn solar_return(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    year: i32,
    options: &ReturnOptions,
) -> Result<ReturnChart, Error> {
    let tolerance_seconds = validate_tolerance_seconds(options.get_tolerance_seconds())?;
    let tolerance_days = tolerance_seconds / 86_400.0;
    let target = natal_tropical_geocentric_longitude(natal, ephemeris, Body::Sun)?;
    let anchor_jd = solar_anchor_jd(natal, year)?;
    let window_days = 10.0;
    let lo = anchor_jd - window_days;
    let hi = anchor_jd + window_days;
    let mut f = |jd: f64| body_longitude_diff(ephemeris, jd, Body::Sun, target);
    let f_lo = f(lo)?;
    let f_hi = f(hi)?;
    let root_jd = if f_lo <= 0.0 && f_hi >= 0.0 && f_hi > f_lo {
        bisect_crossing(&mut f, lo, hi, tolerance_days, "solar_return")?
    } else {
        find_crossing_up(
            &mut f,
            lo,
            window_days * 2.0,
            0.5,
            tolerance_days,
            "solar_return",
        )?
    };
    build_return_chart(
        ephemeris,
        natal,
        ReturnKind::Solar,
        root_jd,
        Body::Sun,
        target,
        options,
    )
}

/// Ищет первый солнечный возврат не раньше `target` (окно поиска 370 суток).
///
/// # Ошибки
///
/// Те же, что у [`solar_return`], включая отсутствие возврата в окне поиска.
pub fn solar_return_after(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    target: JulianDate<Utc>,
    options: &ReturnOptions,
) -> Result<ReturnChart, Error> {
    let tolerance_seconds = validate_tolerance_seconds(options.get_tolerance_seconds())?;
    let tolerance_days = tolerance_seconds / 86_400.0;
    let natal_sun = natal_tropical_geocentric_longitude(natal, ephemeris, Body::Sun)?;
    let mut f = |jd: f64| body_longitude_diff(ephemeris, jd, Body::Sun, natal_sun);
    let root_jd = find_crossing_up(
        &mut f,
        target.to_jd(),
        370.0,
        30.0,
        tolerance_days,
        "solar_return_after",
    )?;
    build_return_chart(
        ephemeris,
        natal,
        ReturnKind::Solar,
        root_jd,
        Body::Sun,
        natal_sun,
        options,
    )
}

/// Ищет первый лунный возврат не раньше `target` (окно поиска 32 суток).
///
/// Момент возврата — первый момент `t >= target`, когда видимая
/// геоцентрическая тропическая долгота Луны равна натальной тропической
/// геоцентрической долготе Луны.
///
/// # Ошибки
///
/// Те же, что у [`solar_return`], включая отсутствие возврата в окне поиска.
pub fn lunar_return(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    target: JulianDate<Utc>,
    options: &ReturnOptions,
) -> Result<ReturnChart, Error> {
    let tolerance_seconds = validate_tolerance_seconds(options.get_tolerance_seconds())?;
    let tolerance_days = tolerance_seconds / 86_400.0;
    let natal_moon = natal_tropical_geocentric_longitude(natal, ephemeris, Body::Moon)?;
    let mut f = |jd: f64| body_longitude_diff(ephemeris, jd, Body::Moon, natal_moon);
    let root_jd = find_crossing_up(
        &mut f,
        target.to_jd(),
        32.0,
        5.0,
        tolerance_days,
        "lunar_return",
    )?;
    build_return_chart(
        ephemeris,
        natal,
        ReturnKind::Lunar,
        root_jd,
        Body::Moon,
        natal_moon,
        options,
    )
}

/// Ищет первый планетарный возврат не раньше `target`.
///
/// Возврат — первый момент `t >= target`, когда видимая геоцентрическая
/// тропическая долгота `body` равна натальной тропической геоцентрической
/// долготе этого тела (см. таблицу окон и шагов в документации модуля).
/// Для ретроградных планет это **первое пересечение** целевой долготы после
/// `target` в любом направлении; при петле около цели возможны несколько
/// последовательных пересечений.
///
/// Для `Body::Sun` и `Body::Moon` функция делегирует [`solar_return_after`]
/// и [`lunar_return`] (результат имеет вид `Solar`/`Lunar`); для остальных
/// тел `kind()` равна [`ReturnKind::Planetary`].
///
/// # Ошибки
///
/// * [`Error::Range`]/[`Error::Time`] — моменты вне гарантированного
///   диапазона.
/// * [`Error::Ephemeris`] — ошибка движка (включая `UnsupportedBody` для
///   недоступного тела).
/// * [`Error::Input`] — недопустимый допуск или отсутствие возврата в окне
///   поиска.
pub fn planetary_return(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    body: Body,
    target: JulianDate<Utc>,
    options: &ReturnOptions,
) -> Result<ReturnChart, Error> {
    match body {
        Body::Sun => return solar_return_after(natal, ephemeris, target, options),
        Body::Moon => return lunar_return(natal, ephemeris, target, options),
        _ => {}
    }
    let tolerance_seconds = validate_tolerance_seconds(options.get_tolerance_seconds())?;
    let tolerance_days = tolerance_seconds / 86_400.0;
    let natal_longitude = natal_tropical_geocentric_longitude(natal, ephemeris, body)?;
    let (span_days, step_days) = planetary_search_window(body)?;
    let mut f = |jd: f64| body_longitude_diff(ephemeris, jd, body, natal_longitude);
    let root_jd = find_first_crossing(
        &mut f,
        target.to_jd(),
        span_days,
        step_days,
        tolerance_days,
        "planetary_return",
    )?;
    build_return_chart(
        ephemeris,
        natal,
        ReturnKind::Planetary(body),
        root_jd,
        body,
        natal_longitude,
        options,
    )
}

/// Синоним [`planetary_return`] с явным именем семантики «не раньше `target`».
pub fn planetary_return_after(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    body: Body,
    target: JulianDate<Utc>,
    options: &ReturnOptions,
) -> Result<ReturnChart, Error> {
    planetary_return(natal, ephemeris, body, target, options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_options_default_and_validation() {
        let options = ReturnOptions::default();
        assert!(options.get_observer().is_none());
        assert!(options.get_chart_options().is_none());
        assert_eq!(
            options.get_tolerance_seconds(),
            DEFAULT_RETURN_TOLERANCE_SECONDS
        );

        assert!(options.clone().tolerance_seconds(1.0).is_ok());
        assert!(options.clone().tolerance_seconds(0.0).is_err());
        assert!(options.clone().tolerance_seconds(-1.0).is_err());
        assert!(options.clone().tolerance_seconds(f64::NAN).is_err());
        assert!(
            options
                .clone()
                .tolerance_seconds(MAX_RETURN_TOLERANCE_SECONDS + 1.0)
                .is_err()
        );
    }

    #[test]
    fn bisection_handles_simple_linear_crossing() {
        let mut f = |x: f64| Ok(x - 2.5);
        let root = bisect_crossing(&mut f, 0.0, 10.0, 1e-9, "test").expect("root");
        assert!((root - 2.5).abs() < 1e-8);

        let mut increasing = |x: f64| Ok(x - 5.0);
        let root =
            find_crossing_up(&mut increasing, 0.0, 10.0, 1.0, 1e-9, "test").expect("crossing");
        assert!((root - 5.0).abs() < 1e-8);

        let mut no_crossing = |x: f64| Ok(x.abs() + 1.0);
        assert!(find_crossing_up(&mut no_crossing, -5.0, 10.0, 1.0, 1e-9, "test").is_err());
    }
}

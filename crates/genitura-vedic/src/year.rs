//! Арифметика переменной длины даша-года (`docs/conventions/vedic.md` §8.6).
//!
//! Модели [`YearLength::SolarReturn`], [`YearLength::SolarLongitude360`] и
//! [`YearLength::Tithi360`] не сводятся к постоянному числу суток. Для них
//! дерево даш строится через [`YearArithmetic`]: календарь отображает
//! дробное смещение в «годах» от якоря (момента рождения) в абсолютный
//! момент [`JulianDate<Utc>`].
//!
//! # Соглашения
//!
//! * Граница года `0` — якорь (рождение). Граница `k` (`k > 0`) — момент
//!   следующего прохождения годового цикла, `k < 0` — симметрично назад.
//! * Внутри года смещение интерполируется линейно между соседними
//!   границами: `instant(k + f) = boundary(k) + f · (boundary(k + 1) −
//!   boundary(k))`, `0 ≤ f < 1`.
//! * **Солнечные модели** (`SolarReturn`, `SolarLongitude360`): год — время,
//!   за которое долгота Солнца продвигается на `360°` от позиции на границе
//!   года. Для истинного Солнца это видимая геоцентрическая тропическая
//!   долгота (`genitura_astro::apparent_position_geocentric`); для
//!   [`SolarYearMode::Mean`][crate::dasha::SolarYearMode::Mean] —
//!   аналитическая средняя тропическая долгота
//!   Солнца (Meeus, *Astronomical Algorithms*, 2-е изд., 25.2:
//!   `L0 = 280.46646° + 36000.76983°·T + 0.0003032°·T²`, `T` — юлианские
//!   века от J2000.0). `365.2422` суток — только стартовая догадка
//!   численного поиска, а не подмена модели.
//! * **[`SolarYearFrame`][crate::dasha::SolarYearFrame]**: в слое карты
//!   доступна только постоянная
//!   айанамша (`VedicChart::zodiac_offset_degrees`), а постоянный сдвиг
//!   долготы сокращается при подсчёте дуги `360°` и возврата. Поэтому
//!   `Sidereal` и `Tropical` при текущих входных данных дают одинаковые
//!   границы; различие потребовало бы модели айанамши как функции времени.
//!   Это ограничение задокументировано, а не замаскировано.
//! * **[`YearLength::Tithi360`]**: год — время, за которое элонгация
//!   `Луна − Солнце` (видимая геоцентрическая тропическая, развёрнутая)
//!   возрастает на `360 · 12° = 4320°`, то есть 360 полных титхи. Средняя
//!   длина ≈ `12 · 29.53059 = 354.367` суток; фактическая переменна.
//!   Стартовая догадка `354.3671` суток используется только для поиска
//!   скобки корня.
//! * Границы находятся численно (бисекция по развёрнутой разности с
//!   допуском `1e-9` суток ≈ 0.086 мс) и кэшируются в календаре.
//!
//! # Пример
//!
//! [`VariableYearCalendar::from_ephemeris`] строит календарь по
//! [`VedicChart`] и `&dyn Ephemeris`; затем он передаётся в
//! [`crate::dasha::vimshottari_dasha_with_calendar`] и аналогичные функции.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;

use genitura_astro::{Epoch, apparent_position_geocentric};
use genitura_core::{Body, Error, InputError, JulianDate, Utc};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::chart::VedicChart;
use crate::dasha::YearLength;

const ROOT_TOLERANCE_DAYS: f64 = 1e-9;
const SOLAR_MEAN_YEAR_GUESS_DAYS: f64 = 365.242_2;
const TITHI_MEAN_YEAR_GUESS_DAYS: f64 = 354.367_1;
const SOLAR_ARC_DEGREES: f64 = 360.0;
const TITHI_YEAR_ARC_DEGREES: f64 = 4320.0;
const MAX_BISECTION_STEPS: usize = 96;

/// Источник тропических долгот Солнца и Луны для переменных моделей года.
///
/// Реализации могут быть эфемеридными ([`VariableYearCalendar::from_ephemeris`])
/// или синтетическими (тесты). Долгота возвращается в градусах без
/// нормализации — нормализация выполняется внутри поиска границ.
pub trait YearLongitudeProvider {
    /// Тропическая долгота тела (`Body::Sun` или `Body::Moon`) на момент
    /// `jd_utc` (юлианская дата UTC), в градусах.
    fn tropical_longitude(&self, jd_utc: f64, body: Body) -> Result<f64, Error>;
}

/// Арифметика даша-года: отображение смещений в годах от якоря в моменты.
///
/// Реализации обязаны быть монотонными: `year_start(k) < year_start(k + 1)`.
/// Для [`YearLength::FixedDays`] деревья используют линейную арифметику без
/// календаря; этот трейт нужен для переменных моделей.
pub trait YearArithmetic {
    /// Модель длины года, которую реализует календарь.
    fn year_length(&self) -> YearLength;

    /// Начало года с индексом `year_index` (`0` — якорь, индексы могут быть
    /// отрицательными), юлианская дата UTC.
    ///
    /// # Ошибки
    ///
    /// Ошибки провайдера/времени или [`Error::Input`] с полем
    /// `year_length`, если граница не найдена.
    fn year_start(&self, anchor: JulianDate<Utc>, year_index: i64) -> Result<f64, Error>;

    /// Момент для дробного смещения `years` от `anchor` (может быть
    /// отрицательным). Внутри года — линейная интерполяция между границами.
    ///
    /// # Ошибки
    ///
    /// [`Error::Input`] для не-конечного/огромного смещения и ошибки
    /// [`Self::year_start`].
    fn instant_at(&self, anchor: JulianDate<Utc>, years: f64) -> Result<JulianDate<Utc>, Error> {
        if !years.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "dasha.year_offset",
            }));
        }
        let floor = years.floor();
        if floor < i64::MIN as f64 || floor >= i64::MAX as f64 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "dasha.year_offset",
            }));
        }
        #[allow(clippy::cast_possible_truncation)]
        let index = floor as i64;
        let fraction = years - floor;
        let start = self.year_start(anchor, index)?;
        if fraction == 0.0 {
            return JulianDate::<Utc>::from_jd(start);
        }
        let end = self.year_start(anchor, index + 1)?;
        let moment = start + (end - start) * fraction;
        JulianDate::<Utc>::from_jd(moment)
    }
}

enum LongitudeSource<'a> {
    Ephemeris(&'a dyn Ephemeris),
    Provider(&'a dyn YearLongitudeProvider),
}

impl LongitudeSource<'_> {
    fn tropical_longitude(&self, jd_utc: f64, body: Body) -> Result<f64, Error> {
        match self {
            Self::Ephemeris(ephemeris) => {
                let utc = JulianDate::<Utc>::from_jd(jd_utc)?;
                let moment = Moment::from_utc(utc)?;
                let epoch = Epoch::from_moment(&moment)?;
                let position = apparent_position_geocentric(*ephemeris, epoch, body)?;
                Ok(position.longitude().degrees())
            }
            Self::Provider(provider) => provider.tropical_longitude(jd_utc, body),
        }
    }
}

/// Эфемеридный календарь переменной длины года, привязанный к натальной карте.
///
/// Создаётся через [`VariableYearCalendar::from_ephemeris`] или
/// [`VariableYearCalendar::from_provider`]. Реализует [`YearArithmetic`];
/// границы лет вычисляются лениво и кэшируются.
///
/// Календарь держит заимствование эфемериды/провайдера и внутренний кэш,
/// поэтому не является `Sync`/`Clone`; создавайте его на время расчёта
/// дерева.
pub struct VariableYearCalendar<'a> {
    model: YearLength,
    anchor_jd: f64,
    source: LongitudeSource<'a>,
    boundaries: RefCell<BTreeMap<i64, f64>>,
}

impl fmt::Debug for VariableYearCalendar<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VariableYearCalendar")
            .field("model", &self.model)
            .field("anchor_jd", &self.anchor_jd)
            .finish_non_exhaustive()
    }
}

impl<'a> VariableYearCalendar<'a> {
    /// Строит календарь по сидерической карте и `Ephemeris`.
    ///
    /// # Ошибки
    ///
    /// * [`Error::Input`] с полем `year_length` — модель фиксированная
    ///   (`FixedDays`): переменный календарь для неё не нужен.
    pub fn from_ephemeris(
        chart: &VedicChart,
        ephemeris: &'a dyn Ephemeris,
        year_length: YearLength,
    ) -> Result<Self, Error> {
        Self::build(chart, LongitudeSource::Ephemeris(ephemeris), year_length)
    }

    /// Строит календарь по сидерической карте и явному провайдеру долгот
    /// (синтетические тесты, внешние эфемериды).
    ///
    /// # Ошибки
    ///
    /// См. [`Self::from_ephemeris`].
    pub fn from_provider(
        chart: &VedicChart,
        provider: &'a dyn YearLongitudeProvider,
        year_length: YearLength,
    ) -> Result<Self, Error> {
        Self::build(chart, LongitudeSource::Provider(provider), year_length)
    }

    fn build(
        chart: &VedicChart,
        source: LongitudeSource<'a>,
        year_length: YearLength,
    ) -> Result<Self, Error> {
        if matches!(year_length, YearLength::FixedDays(_)) {
            return Err(Error::Input(InputError::InvalidValue {
                field: "year_length",
                message: "variable year calendar requires a variable YearLength",
            }));
        }
        let anchor_jd = chart.moment().utc().to_jd();
        let mut boundaries = BTreeMap::new();
        boundaries.insert(0, anchor_jd);
        Ok(Self {
            model: year_length,
            anchor_jd,
            source,
            boundaries: RefCell::new(boundaries),
        })
    }

    /// Модель длины года календаря.
    #[must_use]
    pub fn year_length(&self) -> YearLength {
        self.model
    }

    /// Юлианская дата UTC момента рождения (якорь сетки лет).
    #[must_use]
    pub fn anchor_jd(&self) -> f64 {
        self.anchor_jd
    }

    fn longitude(&self, jd_utc: f64) -> Result<f64, Error> {
        match self.model {
            YearLength::Tithi360 => {
                let sun = self.source.tropical_longitude(jd_utc, Body::Sun)?;
                let moon = self.source.tropical_longitude(jd_utc, Body::Moon)?;
                Ok(moon - sun)
            }
            YearLength::SolarReturn {
                mean_or_true: crate::dasha::SolarYearMode::Mean,
                ..
            } => Ok(mean_solar_longitude(jd_utc)),
            _ => self.source.tropical_longitude(jd_utc, Body::Sun),
        }
    }

    fn step_days_and_arc(&self) -> (f64, f64) {
        match self.model {
            YearLength::Tithi360 => (TITHI_MEAN_YEAR_GUESS_DAYS, TITHI_YEAR_ARC_DEGREES),
            _ => (SOLAR_MEAN_YEAR_GUESS_DAYS, SOLAR_ARC_DEGREES),
        }
    }

    fn find_boundary(&self, previous_jd: f64, direction: i64) -> Result<f64, Error> {
        let (mean_days, arc) = self.step_days_and_arc();
        let expected = if direction >= 0 { arc } else { -arc };
        let guess = previous_jd + expected / arc * mean_days;
        let previous_longitude = self.longitude(previous_jd)?;
        let eval = |jd: f64| -> Result<f64, Error> {
            let current = self.longitude(jd)?;
            let raw = current - previous_longitude - expected;
            Ok(wrap_degrees_180(raw))
        };
        let step = if self.model == YearLength::Tithi360 {
            2.0
        } else {
            5.0
        };
        let max_steps = 40_i32;
        let guess_value = eval(guess)?;
        let (mut low, mut high) = if guess_value == 0.0 {
            return Ok(guess);
        } else if guess_value < 0.0 {
            let mut low = guess;
            let mut low_val = guess_value;
            let mut found = None;
            for step_index in 1..=max_steps {
                let point = guess + f64::from(step_index) * step;
                let value = eval(point)?;
                if (0.0..180.0).contains(&value) && low_val > -180.0 {
                    found = Some((low, point));
                    break;
                }
                low = point;
                low_val = value;
            }
            found.ok_or_else(boundary_error)?
        } else {
            let mut high = guess;
            let mut high_val = guess_value;
            let mut found = None;
            for step_index in 1..=max_steps {
                let point = guess - f64::from(step_index) * step;
                let value = eval(point)?;
                if value <= 0.0 && value > -180.0 && high_val < 180.0 {
                    found = Some((point, high));
                    break;
                }
                high = point;
                high_val = value;
            }
            found.ok_or_else(boundary_error)?
        };

        let low_value = eval(low)?;
        let high_value = eval(high)?;
        if low_value == 0.0 {
            return Ok(low);
        }
        if high_value == 0.0 {
            return Ok(high);
        }
        if !(low_value < 0.0 && high_value > 0.0) {
            return Err(boundary_error());
        }
        for _ in 0..MAX_BISECTION_STEPS {
            let mid = 0.5 * (low + high);
            if high - low <= ROOT_TOLERANCE_DAYS {
                return Ok(mid);
            }
            let value = eval(mid)?;
            if value == 0.0 {
                return Ok(mid);
            }
            if value < 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        Ok(0.5 * (low + high))
    }
}

fn boundary_error() -> Error {
    Error::Input(InputError::InvalidValue {
        field: "year_length",
        message: "failed to locate variable year boundary in search window",
    })
}

fn wrap_degrees_180(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    if remainder > 180.0 {
        remainder - 360.0
    } else if remainder == 0.0 {
        0.0
    } else {
        remainder
    }
}

/// Средняя тропическая долгота Солнца (Meeus 25.2) в градусах `[0, 360)`.
fn mean_solar_longitude(jd: f64) -> f64 {
    let t = (jd - 2_451_545.0) / 36_525.0;
    let l0 = 280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t * t;
    l0.rem_euclid(360.0)
}

impl YearArithmetic for VariableYearCalendar<'_> {
    fn year_length(&self) -> YearLength {
        self.model
    }

    fn year_start(&self, anchor: JulianDate<Utc>, year_index: i64) -> Result<f64, Error> {
        let anchor_jd = anchor.to_jd();
        if !anchor_jd.is_finite() || (anchor_jd - self.anchor_jd).abs() > 1e-9 {
            return Err(Error::Input(InputError::InvalidValue {
                field: "dasha.year_calendar",
                message: "variable year calendar anchor does not match chart moment",
            }));
        }
        if let Some(value) = self.boundaries.borrow().get(&year_index).copied() {
            return Ok(value);
        }
        let (mut current_index, mut current_jd) = {
            let cache = self.boundaries.borrow();
            let (&index, &jd) = cache
                .iter()
                .min_by_key(|(index, _)| (**index - year_index).abs())
                .expect("cache always contains year 0");
            (index, jd)
        };
        while current_index != year_index {
            let direction = if year_index > current_index { 1 } else { -1 };
            let next_jd = self.find_boundary(current_jd, direction)?;
            let next_index = current_index + direction;
            if direction > 0 {
                if next_jd <= current_jd {
                    return Err(boundary_error());
                }
            } else if next_jd >= current_jd {
                return Err(boundary_error());
            }
            self.boundaries.borrow_mut().insert(next_index, next_jd);
            current_index = next_index;
            current_jd = next_jd;
        }
        Ok(current_jd)
    }
}

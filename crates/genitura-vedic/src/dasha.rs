//! Даши (прогнозный слой, `docs/conventions/vedic.md` §8):
//! Вимшоттари, Йогини и Чара-даша.
//!
//! # Общая модель
//!
//! * Все интервалы полуоткрытые `[start, end)`; `end` одного периода равен
//!   `start` следующего.
//! * Дерево возвращается целиком, включая часть первого махадаша до
//!   рождения ([`FirstPeriodMode::FullPeriod`], по умолчанию). Опция
//!   [`FirstPeriodMode::ClipAtBirth`] обрезает дерево по моменту рождения.
//! * Внутренние границы считаются от якоря (рождения) и долей года без
//!   накопления округлений по уровням; `start`/`end` — абсолютные
//!   [`JulianDate<Utc>`].
//! * Длительность «года» задаётся [`YearLength`]. По умолчанию —
//!   `FixedDays(365.25)` (юлианский год, `vedic.md` §8.6/§13). Переменные
//!   модели (`SolarReturn`, `SolarLongitude360`, `Tithi360`) требуют
//!   календаря [`crate::year::YearArithmetic`] и передаются в функции
//!   `*_with_calendar` (`vimshottari_dasha_with_calendar`,
//!   `yogini_dasha_with_calendar`, `chara_dasha_with_calendar`); без
//!   календаря они по-прежнему возвращают явную [`Error::Input`] с
//!   `field = "year_length"` (без тихой подмены 365.25). В деревьях с
//!   переменным годом `year_days` — средняя длина года за номинальный
//!   пролёт дерева, а границы корней/циклов берутся из календаря;
//!   подпериоды внутри периода делят его фактический интервал
//!   пропорционально долям лет.
//! * Узлы считаются по средним узлам, если в карте присутствуют и средние, и
//!   истинные (тот же приоритет, что у [`crate::arudha`]).
//! * Все системы даш всегда используют 27-накшатровую схему для Луны и
//!   Лагны, даже если [`VedicChart`] построена с
//!   [`NakshatraScheme::WithAbhijit`] (Абхиджит не участвует в Вимшоттари,
//!   Йогини и Чара-даше).
//!
//! # Школы и дефолты
//!
//! * **Вимшоттари**: цикл 120 лет, порядок Ketu → Venus → Sun → Moon → Mars →
//!   Rahu → Jupiter → Saturn → Mercury; старт по джанма-накшатре Луны
//!   ([`VimshottariSeed::MoonJanma`]), альтернативные seed — по §8.2/§11.
//!   Уровни `1..=6`, по умолчанию 3.
//! * **Йогини**: 8 йогинь с длительностями 1..8 лет (цикл 36 лет), старт
//!   `r = (nak_number + 3) mod 8` (0 → 8), по умолчанию Санката = Rahu.
//!   При [`SankataLords::RahuFirstHalfKetuSecond`] 8-летняя Санката
//!   раскладывается на два последовательных 4-летних корневых периода:
//!   сначала `Graha(Rahu)`, затем `Graha(Ketu)`; у каждого свои антардаши по
//!   стандартному циклу йогинь от слота Санкаты с длительностями
//!   `4 · w / 36` лет. Уровни `1..=3`, по умолчанию 3.
//! * **Чара-даша**: по умолчанию школа K.N. Rao — `CountMinusOne` (собственный
//!   знак = 12), без коррекции достоинства, антардаши
//!   `KnRaoNextSignLastOwn`, повтор длительностей во втором цикле.
//!   Направление последовательности/длительности определяется «падами» из
//!   групп по три знака (§8.4.1), а не наивной чётностью знака.
//!   Соуправители Скорпиона/Водолея выбираются детерминированно по правилу
//!   сильнейшего знака (§8.4.3/§13); выбор и причина сохраняются в периоде.
//!   Антардаша-схема `Bphs51` — классическая BPHS 51.5–12: 12 равных
//!   частей; старт от более занятого из MD-знака и 7-го от него; направление
//!   вперёд для нечётного знака, назад для чётного; порядок зависит от типа
//!   знака: подвижный — подряд, фиксированный — каждый 6-й знак (шаг 5),
//!   двойственный — сам знак, кендры от него, кендры от 5-го и от 9-го.

use std::array;
use std::fmt;

use genitura_core::{Error, InputError, JulianDate, Sign, Utc};

use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::nakshatra::{
    Nakshatra, NakshatraPosition, NakshatraScheme, nakshatra_position,
    nakshatra_position_with_scheme,
};
use crate::year::YearArithmetic;
use crate::{sign_from_index, sign_index};

/// Минимальная длина юлианского года в сутках (`vedic.md` §8.6).
pub const JULIAN_YEAR_DAYS: f64 = 365.25;
/// Средний тропический / григорианский год в сутках.
pub const TROPICAL_YEAR_DAYS: f64 = 365.2425;
/// Савана-год (360 дней).
pub const SAVANA_YEAR_DAYS: f64 = 360.0;

const DAYS_TOLERANCE: f64 = 1e-6;
const VIMSHOTTARI_TOTAL_YEARS: u16 = 120;
const YOGINI_TOTAL_YEARS: u16 = 36;

/// Система отсчёта длины года для возвратных моделей.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SolarYearFrame {
    /// Сидерический (нираяна) солнечный возврат.
    Sidereal,
    /// Тропический солнечный возврат.
    Tropical,
}

/// Средний или истинный солнечный год.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SolarYearMode {
    /// Средний солнечный год.
    Mean,
    /// Истинный солнечный год.
    True,
}

/// Модель длины года в дашах (`vedic.md` §8.6).
///
/// По умолчанию — [`YearLength::FixedDays`] с 365.25 сутками.
/// Переменные варианты требуют [`crate::year::YearArithmetic`] и
/// поддерживаются функциями `*_with_calendar`; без календаря они возвращают
/// явную ошибку (`field = "year_length"`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "YearLengthRaw", into = "YearLengthRaw")
)]
pub enum YearLength {
    /// Фиксированная длина года в сутках (`365.25`, `365.2425`, `360.0`, …).
    FixedDays(f64),
    /// Солнечный возврат (требует эфемерид).
    SolarReturn {
        /// Сидерический или тропический зодиак.
        frame: SolarYearFrame,
        /// Средний или истинный солнечный год.
        mean_or_true: SolarYearMode,
    },
    /// Год = время прохождения Солнцем 360° от натальной долготы.
    SolarLongitude360,
    /// 360 лунных дней (титхи).
    Tithi360,
}

impl Default for YearLength {
    fn default() -> Self {
        Self::FixedDays(JULIAN_YEAR_DAYS)
    }
}

impl YearLength {
    /// Фиксированная длина года в сутках, если вариант фиксированный и
    /// корректный (`> 0`, конечное число).
    #[must_use]
    pub fn fixed_days(self) -> Option<f64> {
        match self {
            Self::FixedDays(days) if days.is_finite() && days > 0.0 => Some(days),
            _ => None,
        }
    }

    /// Поддерживается ли модель линейной арифметикой без календаря.
    #[must_use]
    pub fn is_supported(self) -> bool {
        matches!(self, Self::FixedDays(_))
    }

    /// Длина года в сутках или явная ошибка для неподдерживаемых моделей.
    ///
    /// # Ошибки
    ///
    /// [`Error::Input`] с `field = "year_length"` для не-конечных/неположительных
    /// `FixedDays` и для переменных моделей, требующих эфемерид.
    pub fn days(self) -> Result<f64, Error> {
        match self {
            Self::FixedDays(days) => {
                if !days.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "year_length",
                    }));
                }
                if days <= 0.0 {
                    return Err(Error::Input(InputError::OutOfRange {
                        field: "year_length",
                    }));
                }
                Ok(days)
            }
            _ => Err(Error::Input(InputError::InvalidValue {
                field: "year_length",
                message: "variable year length requires an ephemeris/YearArithmetic",
            })),
        }
    }
}

pub(crate) enum YearScale<'a> {
    Fixed {
        anchor_jd: f64,
        year_days: f64,
    },
    Variable {
        anchor: JulianDate<Utc>,
        calendar: &'a dyn YearArithmetic,
    },
}

pub(crate) struct ResolvedYear<'a> {
    pub(crate) scale: YearScale<'a>,
    pub(crate) is_variable: bool,
}

impl<'a> ResolvedYear<'a> {
    pub(crate) fn resolve(
        year_length: YearLength,
        anchor: JulianDate<Utc>,
        calendar: Option<&'a dyn YearArithmetic>,
    ) -> Result<Self, Error> {
        match year_length {
            YearLength::FixedDays(_) => {
                let year_days = year_length.days()?;
                Ok(Self {
                    scale: YearScale::Fixed {
                        anchor_jd: anchor.to_jd(),
                        year_days,
                    },
                    is_variable: false,
                })
            }
            _ => {
                let Some(calendar) = calendar else {
                    return Err(year_length
                        .days()
                        .expect_err("variable year length requires a calendar"));
                };
                if calendar.year_length() != year_length {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "dasha.year_calendar",
                        message: "calendar year_length does not match options year_length",
                    }));
                }
                Ok(Self {
                    scale: YearScale::Variable { anchor, calendar },
                    is_variable: true,
                })
            }
        }
    }
}

impl YearScale<'_> {
    pub(crate) fn instant_at(&self, years: f64) -> Result<JulianDate<Utc>, Error> {
        match self {
            Self::Fixed {
                anchor_jd,
                year_days,
            } => jd_from(anchor_jd + years * year_days),
            Self::Variable {
                anchor, calendar, ..
            } => calendar.instant_at(*anchor, years),
        }
    }

    pub(crate) fn span_days(&self, start_years: f64, end_years: f64) -> Result<f64, Error> {
        let start = self.instant_at(start_years)?.to_jd();
        let end = self.instant_at(end_years)?.to_jd();
        Ok(end - start)
    }
}

/// Точка/накшатра, от которой начинается Вимшоттари (`vedic.md` §8.2, §11).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VimshottariSeed {
    /// Джанма-накшатра Луны (по умолчанию).
    #[default]
    MoonJanma,
    /// 4-я накшатра от джанма-накшатры Луны (кшема).
    Moon4Kshema,
    /// 5-я накшатра от джанма-накшатры Луны (утпанна).
    Moon5Utpanna,
    /// 8-я накшатра от джанма-накшатры Луны (адхана).
    Moon8Adhana,
    /// Накшатра Лагны.
    Lagna,
}

impl VimshottariSeed {
    /// Каноническое имя seed.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::MoonJanma => "MoonJanma",
            Self::Moon4Kshema => "Moon4Kshema",
            Self::Moon5Utpanna => "Moon5Utpanna",
            Self::Moon8Adhana => "Moon8Adhana",
            Self::Lagna => "Lagna",
        }
    }
}

/// Режим первого периода (`vedic.md` §8.1, §11).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FirstPeriodMode {
    /// Полное дерево, включая часть первого махадаша до рождения (default).
    #[default]
    FullPeriod,
    /// Обрезать дерево по моменту рождения.
    ClipAtBirth,
}

/// Опции Вимшоттари-даши (`vedic.md` §8.2, §11.1).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VimshottariOptionsRaw", into = "VimshottariOptionsRaw")
)]
pub struct VimshottariOptions {
    seed: VimshottariSeed,
    levels: u8,
    first_period_mode: FirstPeriodMode,
    year_length_override: Option<YearLength>,
    cycles: u8,
}

impl Default for VimshottariOptions {
    fn default() -> Self {
        Self {
            seed: VimshottariSeed::MoonJanma,
            levels: 3,
            first_period_mode: FirstPeriodMode::FullPeriod,
            year_length_override: None,
            cycles: 1,
        }
    }
}

impl VimshottariOptions {
    /// Опции по умолчанию: `MoonJanma`, 3 уровня, полный первый период,
    /// длина года — общая (365.25), один цикл.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Seed стартовой накшатры.
    #[must_use]
    pub fn seed(self) -> VimshottariSeed {
        self.seed
    }

    /// Заменяет seed.
    #[must_use]
    pub fn with_seed(mut self, seed: VimshottariSeed) -> Self {
        self.seed = seed;
        self
    }

    /// Число уровней `1..=6`.
    #[must_use]
    pub fn levels(self) -> u8 {
        self.levels
    }

    /// Заменяет число уровней.
    #[must_use]
    pub fn with_levels(mut self, levels: u8) -> Self {
        self.levels = levels;
        self
    }

    /// Режим первого периода.
    #[must_use]
    pub fn first_period_mode(self) -> FirstPeriodMode {
        self.first_period_mode
    }

    /// Заменяет режим первого периода.
    #[must_use]
    pub fn with_first_period_mode(mut self, mode: FirstPeriodMode) -> Self {
        self.first_period_mode = mode;
        self
    }

    /// Переопределение длины года; `None` — использовать общую/365.25.
    #[must_use]
    pub fn year_length_override(self) -> Option<YearLength> {
        self.year_length_override
    }

    /// Задаёт переопределение длины года (`Some`/`None`).
    #[must_use]
    pub fn with_year_length_override(mut self, year_length: Option<YearLength>) -> Self {
        self.year_length_override = year_length;
        self
    }

    /// Задаёт фиксированную длину года.
    #[must_use]
    pub fn with_year_length(mut self, year_length: YearLength) -> Self {
        self.year_length_override = Some(year_length);
        self
    }

    /// Число циклов (по умолчанию 1).
    #[must_use]
    pub fn cycles(self) -> u8 {
        self.cycles
    }

    /// Заменяет число циклов.
    #[must_use]
    pub fn with_cycles(mut self, cycles: u8) -> Self {
        self.cycles = cycles;
        self
    }

    /// Эффективная длина года с учётом базового значения.
    #[must_use]
    pub fn effective_year_length(self, base: YearLength) -> YearLength {
        self.year_length_override.unwrap_or(base)
    }
}

/// Одна из 8 йогинь (`vedic.md` §8.3).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Yogini {
    /// Мангала (Луна, 1 год).
    Mangala,
    /// Пингала (Солнце, 2 года).
    Pingala,
    /// Дханья (Юпитер, 3 года).
    Dhanya,
    /// Бхрамари (Марс, 4 года).
    Bhramari,
    /// Бхадрика (Меркурий, 5 лет).
    Bhadrika,
    /// Улка (Сатурн, 6 лет).
    Ulka,
    /// Сиддха (Венера, 7 лет).
    Siddha,
    /// Санката (Раху, 8 лет).
    Sankata,
}

impl Yogini {
    /// Все йогини в каноническом порядке.
    pub const ALL: [Yogini; 8] = [
        Self::Mangala,
        Self::Pingala,
        Self::Dhanya,
        Self::Bhramari,
        Self::Bhadrika,
        Self::Ulka,
        Self::Siddha,
        Self::Sankata,
    ];

    /// Индекс `0..8`.
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Mangala => 0,
            Self::Pingala => 1,
            Self::Dhanya => 2,
            Self::Bhramari => 3,
            Self::Bhadrika => 4,
            Self::Ulka => 5,
            Self::Siddha => 6,
            Self::Sankata => 7,
        }
    }

    /// Номер `1..=8`.
    #[must_use]
    pub fn number(self) -> u8 {
        self.index() + 1
    }

    /// Йогиня по индексу `0..8`.
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// Каноническое имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Mangala => "Mangala",
            Self::Pingala => "Pingala",
            Self::Dhanya => "Dhanya",
            Self::Bhramari => "Bhramari",
            Self::Bhadrika => "Bhadrika",
            Self::Ulka => "Ulka",
            Self::Siddha => "Siddha",
            Self::Sankata => "Sankata",
        }
    }

    /// Планета-управитель йогини.
    #[must_use]
    pub fn graha(self) -> Graha {
        match self {
            Self::Mangala => Graha::Moon,
            Self::Pingala => Graha::Sun,
            Self::Dhanya => Graha::Jupiter,
            Self::Bhramari => Graha::Mars,
            Self::Bhadrika => Graha::Mercury,
            Self::Ulka => Graha::Saturn,
            Self::Siddha => Graha::Venus,
            Self::Sankata => Graha::Rahu,
        }
    }

    /// Длительность в годах (`1..=8`).
    #[must_use]
    pub fn years(self) -> u8 {
        self.index() + 1
    }
}

impl fmt::Display for Yogini {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Правило старта Йогини-даши.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum YoginiStartRule {
    /// Классическое `r = (nak_number + 3) mod 8`, `0 → 8` (default).
    #[default]
    AddThreeModEight,
    /// Альтернатива без `+3`: `r = nak_number mod 8`, `0 → 8` (не BPHS).
    NoOffset,
}

/// Трактовка Санкаты.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SankataLords {
    /// Санката управляется Раху (default, BPHS).
    #[default]
    Rahu,
    /// Санката (8 лет) делится на две последовательные половины по 4 года:
    /// первая — Раху, вторая — Кету. В дереве это два корневых периода
    /// уровня 1 — [`DashaLord::Graha`] с `Graha::Rahu` и [`DashaLord::Graha`] с
    /// `Graha::Ketu`; у каждого свои антардаши по
    /// стандартному циклу йогинь от слота Санкаты с длительностями
    /// `4 · w / 36` лет на йогиню.
    RahuFirstHalfKetuSecond,
}

/// Опции Йогини-даши (`vedic.md` §8.3).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "YoginiOptionsRaw", into = "YoginiOptionsRaw")
)]
pub struct YoginiOptions {
    start_rule: YoginiStartRule,
    sankata_lords: SankataLords,
    levels: u8,
    year_length: YearLength,
    cycles: u8,
    first_period_mode: FirstPeriodMode,
}

impl Default for YoginiOptions {
    fn default() -> Self {
        Self {
            start_rule: YoginiStartRule::AddThreeModEight,
            sankata_lords: SankataLords::Rahu,
            levels: 3,
            year_length: YearLength::default(),
            cycles: 1,
            first_period_mode: FirstPeriodMode::FullPeriod,
        }
    }
}

impl YoginiOptions {
    /// Опции по умолчанию: классический старт, Санката = Раху, 3 уровня,
    /// 365.25 дня, один цикл, полный первый период.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Правило старта.
    #[must_use]
    pub fn start_rule(self) -> YoginiStartRule {
        self.start_rule
    }

    /// Заменяет правило старта.
    #[must_use]
    pub fn with_start_rule(mut self, rule: YoginiStartRule) -> Self {
        self.start_rule = rule;
        self
    }

    /// Трактовка Санкаты.
    #[must_use]
    pub fn sankata_lords(self) -> SankataLords {
        self.sankata_lords
    }

    /// Заменяет трактовку Санкаты.
    #[must_use]
    pub fn with_sankata_lords(mut self, sankata_lords: SankataLords) -> Self {
        self.sankata_lords = sankata_lords;
        self
    }

    /// Число уровней `1..=3` (по умолчанию 3).
    #[must_use]
    pub fn levels(self) -> u8 {
        self.levels
    }

    /// Заменяет число уровней.
    #[must_use]
    pub fn with_levels(mut self, levels: u8) -> Self {
        self.levels = levels;
        self
    }

    /// Длина года.
    #[must_use]
    pub fn year_length(self) -> YearLength {
        self.year_length
    }

    /// Заменяет длину года.
    #[must_use]
    pub fn with_year_length(mut self, year_length: YearLength) -> Self {
        self.year_length = year_length;
        self
    }

    /// Число циклов (по умолчанию 1).
    #[must_use]
    pub fn cycles(self) -> u8 {
        self.cycles
    }

    /// Заменяет число циклов.
    #[must_use]
    pub fn with_cycles(mut self, cycles: u8) -> Self {
        self.cycles = cycles;
        self
    }

    /// Режим первого периода.
    #[must_use]
    pub fn first_period_mode(self) -> FirstPeriodMode {
        self.first_period_mode
    }

    /// Заменяет режим первого периода.
    #[must_use]
    pub fn with_first_period_mode(mut self, mode: FirstPeriodMode) -> Self {
        self.first_period_mode = mode;
        self
    }
}

/// Правило подсчёта длительности знака в Чара-даше (`vedic.md` §8.4.3).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CharaDurationRule {
    /// `years = max(1, count - 1)`; собственный знак = 12 (default, K.N. Rao).
    #[default]
    CountMinusOne,
    /// `years = count`; собственный знак = 12 (буквальное чтение BPHS/Jaimini).
    Inclusive,
}

/// Коррекция достоинства управителя (`±1` год).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DignityAdjustment {
    /// Без коррекции (default, K.N. Rao).
    #[default]
    None,
    /// `+1` за экзальтацию, `−1` за дебитацию, ограничение `1..=12`
    /// (BPHS 46.158–166; для узлов не применяется).
    BphsPlusMinusOne,
}

/// Школа выбора соуправителя Скорпиона/Водолея (`vedic.md` §8.4.3).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CharaCoLordRule {
    /// Детерминированное правило сильнейшего знака BPHS (default, §13):
    /// занятость → число планет → тип знака → больший счёт → экзальтация.
    #[default]
    BphsStrongerSign,
    /// Вариант K.N. Rao: те же шаги, кроме шага экзальтации.
    KnRao,
    /// Явный выбор соуправителей для Скорпиона и Водолея.
    Explicit {
        /// Управитель Скорпиона.
        scorpio: Graha,
        /// Управитель Водолея.
        aquarius: Graha,
    },
}

/// Школа антардаш Чара-даши.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CharaAntardashaScheme {
    /// K.N. Rao: 12 равных частей; порядок начинается со следующего знака в
    /// направлении от знака MD, сам знак MD — последний (default).
    #[default]
    KnRaoNextSignLastOwn,
    /// Классический BPHS 51.5–12: 12 равных частей. Старт — сама MD-раша
    /// или 7-я от неё, что сильнее по занятости (при равенстве — MD-раша).
    /// Направление: вперёд для нечётного знака, назад для чётного.
    /// Порядок: подвижный знак — все 12 подряд; фиксированный — шаг через
    /// 5 знаков (каждый 6-й включительно); двойственный — сам знак, кендры
    /// от него, кендры от 5-го от него, кендры от 9-го от него.
    Bphs51,
}

/// Правило второго и последующих циклов Чара-даши.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SecondCycleRule {
    /// Повтор тех же длительностей (default).
    #[default]
    Repeat,
    /// Дополнение до 12: `12 − duration`, ограничено `1..=12`.
    Complement12,
}

/// Метка школы Чара-даши (метаданные; конкретные правила задаются
/// отдельными полями [`CharaDashaOptions`]).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CharaScheme {
    /// Школа K.N. Rao (default).
    #[default]
    KnRao,
    /// Классический BPHS с ±1 и антардашами BPHS 51.
    BphsClassical,
    /// Пользовательская комбинация опций.
    Custom,
}

/// Опции Чара-даши (`vedic.md` §8.4).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "CharaDashaOptionsRaw", into = "CharaDashaOptionsRaw")
)]
pub struct CharaDashaOptions {
    scheme: CharaScheme,
    duration_rule: CharaDurationRule,
    dignity_adjustment: DignityAdjustment,
    co_lord_rule: CharaCoLordRule,
    antardasha_scheme: CharaAntardashaScheme,
    second_cycle_rule: SecondCycleRule,
    cycles: u8,
    levels: u8,
    year_length: YearLength,
}

impl Default for CharaDashaOptions {
    fn default() -> Self {
        Self {
            scheme: CharaScheme::KnRao,
            duration_rule: CharaDurationRule::CountMinusOne,
            dignity_adjustment: DignityAdjustment::None,
            co_lord_rule: CharaCoLordRule::BphsStrongerSign,
            antardasha_scheme: CharaAntardashaScheme::KnRaoNextSignLastOwn,
            second_cycle_rule: SecondCycleRule::Repeat,
            cycles: 1,
            levels: 3,
            year_length: YearLength::default(),
        }
    }
}

impl CharaDashaOptions {
    /// Опции по умолчанию: K.N. Rao, `CountMinusOne`, без `±1`,
    /// `KnRaoNextSignLastOwn`, повтор второго цикла, 1 цикл, 3 уровня.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Пресет классического BPHS: `CountMinusOne`, `±1`, BPHS 51.
    #[must_use]
    pub fn bphs_classical() -> Self {
        Self {
            scheme: CharaScheme::BphsClassical,
            duration_rule: CharaDurationRule::CountMinusOne,
            dignity_adjustment: DignityAdjustment::BphsPlusMinusOne,
            co_lord_rule: CharaCoLordRule::BphsStrongerSign,
            antardasha_scheme: CharaAntardashaScheme::Bphs51,
            ..Self::default()
        }
    }

    /// Метка школы.
    #[must_use]
    pub fn scheme(self) -> CharaScheme {
        self.scheme
    }

    /// Заменяет метку школы.
    #[must_use]
    pub fn with_scheme(mut self, scheme: CharaScheme) -> Self {
        self.scheme = scheme;
        self
    }

    /// Правило подсчёта длительности.
    #[must_use]
    pub fn duration_rule(self) -> CharaDurationRule {
        self.duration_rule
    }

    /// Заменяет правило подсчёта длительности.
    #[must_use]
    pub fn with_duration_rule(mut self, rule: CharaDurationRule) -> Self {
        self.duration_rule = rule;
        self
    }

    /// Коррекция достоинства.
    #[must_use]
    pub fn dignity_adjustment(self) -> DignityAdjustment {
        self.dignity_adjustment
    }

    /// Заменяет коррекцию достоинства.
    #[must_use]
    pub fn with_dignity_adjustment(mut self, adjustment: DignityAdjustment) -> Self {
        self.dignity_adjustment = adjustment;
        self
    }

    /// Правило соуправителей Скорпиона/Водолея.
    #[must_use]
    pub fn co_lord_rule(self) -> CharaCoLordRule {
        self.co_lord_rule
    }

    /// Заменяет правило соуправителей.
    #[must_use]
    pub fn with_co_lord_rule(mut self, rule: CharaCoLordRule) -> Self {
        self.co_lord_rule = rule;
        self
    }

    /// Схема антардаш.
    #[must_use]
    pub fn antardasha_scheme(self) -> CharaAntardashaScheme {
        self.antardasha_scheme
    }

    /// Заменяет схему антардаш.
    #[must_use]
    pub fn with_antardasha_scheme(mut self, scheme: CharaAntardashaScheme) -> Self {
        self.antardasha_scheme = scheme;
        self
    }

    /// Правило второго цикла.
    #[must_use]
    pub fn second_cycle_rule(self) -> SecondCycleRule {
        self.second_cycle_rule
    }

    /// Заменяет правило второго цикла.
    #[must_use]
    pub fn with_second_cycle_rule(mut self, rule: SecondCycleRule) -> Self {
        self.second_cycle_rule = rule;
        self
    }

    /// Число циклов (по умолчанию 1).
    #[must_use]
    pub fn cycles(self) -> u8 {
        self.cycles
    }

    /// Заменяет число циклов.
    #[must_use]
    pub fn with_cycles(mut self, cycles: u8) -> Self {
        self.cycles = cycles;
        self
    }

    /// Число уровней `1..=3`.
    #[must_use]
    pub fn levels(self) -> u8 {
        self.levels
    }

    /// Заменяет число уровней.
    #[must_use]
    pub fn with_levels(mut self, levels: u8) -> Self {
        self.levels = levels;
        self
    }

    /// Длина года.
    #[must_use]
    pub fn year_length(self) -> YearLength {
        self.year_length
    }

    /// Заменяет длину года.
    #[must_use]
    pub fn with_year_length(mut self, year_length: YearLength) -> Self {
        self.year_length = year_length;
        self
    }
}

/// Корневой контейнер школьных опций даш (`vedic.md` §11.1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct DashaOptions {
    year_length: YearLength,
    vimshottari: VimshottariOptions,
    yogini: YoginiOptions,
    chara: CharaDashaOptions,
}

impl DashaOptions {
    /// Опции по умолчанию для всех систем (длина года 365.25).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Общая длина года.
    #[must_use]
    pub fn year_length(self) -> YearLength {
        self.year_length
    }

    /// Заменяет общую длину года и синхронизирует подопции.
    #[must_use]
    pub fn with_year_length(mut self, year_length: YearLength) -> Self {
        self.year_length = year_length;
        self.vimshottari = self
            .vimshottari
            .with_year_length_override(Some(year_length));
        self.yogini = self.yogini.with_year_length(year_length);
        self.chara = self.chara.with_year_length(year_length);
        self
    }

    /// Опции Вимшоттари.
    #[must_use]
    pub fn vimshottari(self) -> VimshottariOptions {
        self.vimshottari
    }

    /// Заменяет опции Вимшоттари.
    #[must_use]
    pub fn with_vimshottari(mut self, options: VimshottariOptions) -> Self {
        self.vimshottari = options;
        self
    }

    /// Опции Йогини.
    #[must_use]
    pub fn yogini(self) -> YoginiOptions {
        self.yogini
    }

    /// Заменяет опции Йогини.
    #[must_use]
    pub fn with_yogini(mut self, options: YoginiOptions) -> Self {
        self.yogini = options;
        self
    }

    /// Опции Чара-даши.
    #[must_use]
    pub fn chara(self) -> CharaDashaOptions {
        self.chara
    }

    /// Заменяет опции Чара-даши.
    #[must_use]
    pub fn with_chara(mut self, options: CharaDashaOptions) -> Self {
        self.chara = options;
        self
    }

    /// Строит Вимшоттари-дерево с этими опциями.
    ///
    /// # Ошибки
    ///
    /// См. [`vimshottari_dasha`].
    pub fn vimshottari_dasha(&self, chart: &VedicChart) -> Result<DashaTree, Error> {
        let options = self.vimshottari.with_year_length_override(Some(
            self.vimshottari.effective_year_length(self.year_length),
        ));
        vimshottari_dasha(chart, &options)
    }

    /// Строит Йогини-дерево с этими опциями.
    ///
    /// # Ошибки
    ///
    /// См. [`yogini_dasha`].
    pub fn yogini_dasha(&self, chart: &VedicChart) -> Result<DashaTree, Error> {
        let options = self.yogini.with_year_length(self.year_length);
        yogini_dasha(chart, &options)
    }

    /// Строит Чара-дерево с этими опциями.
    ///
    /// # Ошибки
    ///
    /// См. [`chara_dasha`].
    pub fn chara_dasha(&self, chart: &VedicChart) -> Result<DashaTree, Error> {
        let options = self.chara.with_year_length(self.year_length);
        chara_dasha(chart, &options)
    }

    /// Строит Вимшоттари-дерево с календарём переменной длины года.
    ///
    /// # Ошибки
    ///
    /// См. [`vimshottari_dasha_with_calendar`].
    pub fn vimshottari_dasha_with_calendar(
        &self,
        chart: &VedicChart,
        calendar: &dyn YearArithmetic,
    ) -> Result<DashaTree, Error> {
        let options = self.vimshottari.with_year_length_override(Some(
            self.vimshottari.effective_year_length(self.year_length),
        ));
        vimshottari_dasha_with_calendar(chart, &options, calendar)
    }

    /// Строит Йогини-дерево с календарём переменной длины года.
    ///
    /// # Ошибки
    ///
    /// См. [`yogini_dasha_with_calendar`].
    pub fn yogini_dasha_with_calendar(
        &self,
        chart: &VedicChart,
        calendar: &dyn YearArithmetic,
    ) -> Result<DashaTree, Error> {
        let options = self.yogini.with_year_length(self.year_length);
        yogini_dasha_with_calendar(chart, &options, calendar)
    }

    /// Строит Чара-дерево с календарём переменной длины года.
    ///
    /// # Ошибки
    ///
    /// См. [`chara_dasha_with_calendar`].
    pub fn chara_dasha_with_calendar(
        &self,
        chart: &VedicChart,
        calendar: &dyn YearArithmetic,
    ) -> Result<DashaTree, Error> {
        let options = self.chara.with_year_length(self.year_length);
        chara_dasha_with_calendar(chart, &options, calendar)
    }
}

/// Управитель периода даши: граха, йогиня или знак.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DashaLord {
    /// Планета (Вимшоттари).
    Graha(Graha),
    /// Йогиня (Йогини-даша).
    Yogini(Yogini),
    /// Знак зодиака (Чара-даша).
    Sign(Sign),
}

impl DashaLord {
    /// Планета-управитель: для грахи — она сама, для йогини — её
    /// планета-управитель; для знака — `None`.
    #[must_use]
    pub fn graha(self) -> Option<Graha> {
        match self {
            Self::Graha(graha) => Some(graha),
            Self::Yogini(yogini) => Some(yogini.graha()),
            Self::Sign(_) => None,
        }
    }

    /// Йогиня, если управитель — йогиня.
    #[must_use]
    pub fn yogini(self) -> Option<Yogini> {
        match self {
            Self::Yogini(yogini) => Some(yogini),
            _ => None,
        }
    }

    /// Знак, если управитель — знак.
    #[must_use]
    pub fn sign(self) -> Option<Sign> {
        match self {
            Self::Sign(sign) => Some(sign),
            _ => None,
        }
    }

    /// Каноническое имя управителя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Graha(graha) => graha_name(graha),
            Self::Yogini(yogini) => yogini.name(),
            Self::Sign(sign) => sign_name(sign),
        }
    }
}

impl fmt::Display for DashaLord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Причина выбора соуправителя Скорпиона/Водолея в Чара-даше.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoLordReason {
    /// Явный выбор (`Explicit`).
    Explicit,
    /// Оба соуправителя в собственном знаке (12 лет).
    BothInOwnSign,
    /// Один в собственном знаке, выбран другой.
    OtherThanOwnSign,
    /// Оба соуправителя в одном и том же другом знаке.
    SameSign,
    /// Более занятый знак (планета против пустого).
    SignOccupied,
    /// Большее число планет в знаке.
    MorePlanets,
    /// Приоритет типа знака: двойственный > фиксированный > подвижный.
    SignTypePriority,
    /// Больший счёт лет до знака.
    MoreYears,
    /// В знаке есть экзальтированная планета.
    ExaltedPlanet,
    /// Детерминированный fallback на основного соуправителя.
    DefaultPrimary,
}

/// Система даш.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DashaSystem {
    /// Вимшоттари.
    Vimshottari,
    /// Йогини.
    Yogini,
    /// Чара-даша (джаймини).
    Chara,
}

/// Seed, от которого построено дерево.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DashaSeed {
    /// Вимшоттари: накшатра и правило seed.
    Vimshottari {
        /// Стартовая накшатра.
        nakshatra: Nakshatra,
        /// Выбранный seed.
        seed: VimshottariSeed,
    },
    /// Йогини: накшатра Луны и правило старта.
    Yogini {
        /// Джанма-накшатра Луны.
        nakshatra: Nakshatra,
        /// Правило старта.
        rule: YoginiStartRule,
    },
    /// Чара-даша: знак Лагны.
    Chara {
        /// Знак Лагны (первая махадаша).
        lagna_sign: Sign,
    },
}

/// Один период дерева даш.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "DashaPeriodRaw", into = "DashaPeriodRaw")
)]
pub struct DashaPeriod {
    lord: DashaLord,
    level: u8,
    start: JulianDate<Utc>,
    end: JulianDate<Utc>,
    fraction: f64,
    children: Vec<DashaPeriod>,
    co_lord: Option<Graha>,
    co_lord_reason: Option<CoLordReason>,
}

impl DashaPeriod {
    /// Управитель периода.
    #[must_use]
    pub fn lord(&self) -> DashaLord {
        self.lord
    }

    /// Граха-управитель, если применимо.
    #[must_use]
    pub fn graha(&self) -> Option<Graha> {
        self.lord.graha()
    }

    /// Йогиня-управитель, если применимо.
    #[must_use]
    pub fn yogini(&self) -> Option<Yogini> {
        self.lord.yogini()
    }

    /// Знак-управитель, если применимо.
    #[must_use]
    pub fn sign(&self) -> Option<Sign> {
        self.lord.sign()
    }

    /// Уровень: 1 — махадаша, 2 — антардаша, 3 — пратьянтардаша, …
    #[must_use]
    pub fn level(&self) -> u8 {
        self.level
    }

    /// Начало периода (включительно), UTC.
    #[must_use]
    pub fn start(&self) -> JulianDate<Utc> {
        self.start
    }

    /// Конец периода (исключительно), UTC.
    #[must_use]
    pub fn end(&self) -> JulianDate<Utc> {
        self.end
    }

    /// Фактическая длительность периода в сутках (`end − start`).
    #[must_use]
    pub fn duration_days(&self) -> f64 {
        self.end.to_jd() - self.start.to_jd()
    }

    /// Доля родительского периода (для корней — доля полного цикла
    /// системы/цикла Чара-даши), использованная при построении.
    #[must_use]
    pub fn fraction(&self) -> f64 {
        self.fraction
    }

    /// Вложенные подпериоды.
    #[must_use]
    pub fn children(&self) -> &[DashaPeriod] {
        &self.children
    }

    /// Выбранный соуправитель знака (только для MD Скорпиона/Водолея в
    /// Чара-даше).
    #[must_use]
    pub fn co_lord(&self) -> Option<Graha> {
        self.co_lord
    }

    /// Причина выбора соуправителя.
    #[must_use]
    pub fn co_lord_reason(&self) -> Option<CoLordReason> {
        self.co_lord_reason
    }

    /// Попадает ли момент `instant` в полуоткрытый интервал `[start, end)`.
    #[must_use]
    pub fn contains(&self, instant: JulianDate<Utc>) -> bool {
        self.start <= instant && instant < self.end
    }
}

/// Проверки инвариантов дерева даш.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "DashaChecksRaw", into = "DashaChecksRaw")
)]
pub struct DashaChecks {
    period_count: usize,
    root_count: usize,
    levels: u8,
    continuous: bool,
    children_sum_ok: bool,
    bounds_valid: bool,
    root_span_ok: bool,
    root_total_days: f64,
    nominal_root_days: f64,
    clip_prebirth_days: f64,
    valid: bool,
}

impl DashaChecks {
    /// Общее число периодов в дереве (все уровни).
    #[must_use]
    pub fn period_count(self) -> usize {
        self.period_count
    }

    /// Число корневых (махадаша) периодов.
    #[must_use]
    pub fn root_count(self) -> usize {
        self.root_count
    }

    /// Число уровней дерева.
    #[must_use]
    pub fn levels(self) -> u8 {
        self.levels
    }

    /// Непрерывны ли корневые периоды (`end[i] == start[i+1]`).
    #[must_use]
    pub fn continuous(self) -> bool {
        self.continuous
    }

    /// Покрывают ли дети каждого периода его интервал без зазоров/перекрытий.
    #[must_use]
    pub fn children_sum_ok(self) -> bool {
        self.children_sum_ok
    }

    /// Корректны ли границы (`start < end`, конечность, уровни `1..=levels`).
    #[must_use]
    pub fn bounds_valid(self) -> bool {
        self.bounds_valid
    }

    /// Совпадает ли суммарная длительность корней с номинальной (с учётом
    /// допустимой обрезки до рождения).
    #[must_use]
    pub fn root_span_ok(self) -> bool {
        self.root_span_ok
    }

    /// Сумма фактических длительностей корневых периодов, сутки.
    #[must_use]
    pub fn root_total_days(self) -> f64 {
        self.root_total_days
    }

    /// Номинальная сумма корневых периодов (циклы/полный цикл), сутки.
    #[must_use]
    pub fn nominal_root_days(self) -> f64 {
        self.nominal_root_days
    }

    /// Сколько суток первого периода отрезано при `ClipAtBirth`.
    #[must_use]
    pub fn clip_prebirth_days(self) -> f64 {
        self.clip_prebirth_days
    }

    /// Все инварианты выполнены.
    #[must_use]
    pub fn valid(self) -> bool {
        self.valid
    }
}

/// Дерево периодов даши.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "DashaTreeRaw", into = "DashaTreeRaw")
)]
pub struct DashaTree {
    system: DashaSystem,
    seed: DashaSeed,
    options: DashaOptions,
    year_length: YearLength,
    year_days: f64,
    anchor: JulianDate<Utc>,
    levels: u8,
    roots: Vec<DashaPeriod>,
    clip_to_birth: bool,
    checks: DashaChecks,
    cycle_durations_days: Option<Vec<f64>>,
}

impl DashaTree {
    /// Система даш.
    #[must_use]
    pub fn system(&self) -> DashaSystem {
        self.system
    }

    /// Seed дерева.
    #[must_use]
    pub fn seed(&self) -> DashaSeed {
        self.seed
    }

    /// Опции, с которыми построено дерево.
    #[must_use]
    pub fn options(&self) -> &DashaOptions {
        &self.options
    }

    /// Эффективная длина года.
    #[must_use]
    pub fn year_length(&self) -> YearLength {
        self.year_length
    }

    /// Длина года в сутках.
    ///
    /// Для `FixedDays` — точная длина года. Для переменных моделей — средняя
    /// длина года за номинальный пролёт дерева (`nominal_root_days /
    /// суммарные годы`). Точные границы периодов — в `start`/`end`.
    #[must_use]
    pub fn year_days(&self) -> f64 {
        self.year_days
    }

    /// Момент рождения — якорь дерева, UTC.
    #[must_use]
    pub fn anchor(&self) -> JulianDate<Utc> {
        self.anchor
    }

    /// Число уровней.
    #[must_use]
    pub fn levels(&self) -> u8 {
        self.levels
    }

    /// Корневые (махадаша) периоды.
    #[must_use]
    pub fn roots(&self) -> &[DashaPeriod] {
        &self.roots
    }

    /// Обрезано ли дерево по рождению.
    #[must_use]
    pub fn clip_to_birth(&self) -> bool {
        self.clip_to_birth
    }

    /// Плоский список всех периодов дерева (в порядке обхода).
    #[must_use]
    pub fn periods(&self) -> Vec<&DashaPeriod> {
        let mut out = Vec::new();
        for root in &self.roots {
            collect_periods(root, &mut out);
        }
        out
    }

    /// Итератор по всем периодам дерева.
    pub fn iter(&self) -> impl Iterator<Item = &DashaPeriod> {
        self.periods().into_iter()
    }

    /// Цепочка активных периодов в момент `instant`: от махадаша к текущему
    /// уровню. Вне покрытия дерева — пустой вектор. Точка на границе
    /// принадлежит следующему периоду (`[start, end)`).
    #[must_use]
    pub fn active_periods_at(&self, instant: JulianDate<Utc>) -> Vec<&DashaPeriod> {
        let mut out = Vec::new();
        let mut level = self.roots.as_slice();
        while let Some(found) = level.iter().find(|period| period.contains(instant)) {
            out.push(found);
            level = found.children.as_slice();
        }
        out
    }

    /// Проверки инвариантов дерева.
    #[must_use]
    pub fn checks(&self) -> DashaChecks {
        self.checks
    }

    /// Сумма длительностей корневых периодов, сутки.
    #[must_use]
    pub fn total_root_days(&self) -> f64 {
        self.checks.root_total_days
    }
}

fn collect_periods<'a>(period: &'a DashaPeriod, out: &mut Vec<&'a DashaPeriod>) {
    out.push(period);
    for child in &period.children {
        collect_periods(child, out);
    }
}

fn graha_name(graha: Graha) -> &'static str {
    match graha {
        Graha::Sun => "Sun",
        Graha::Moon => "Moon",
        Graha::Mercury => "Mercury",
        Graha::Venus => "Venus",
        Graha::Mars => "Mars",
        Graha::Jupiter => "Jupiter",
        Graha::Saturn => "Saturn",
        Graha::Rahu => "Rahu",
        Graha::Ketu => "Ketu",
    }
}

fn sign_name(sign: Sign) -> &'static str {
    match sign {
        Sign::Aries => "Aries",
        Sign::Taurus => "Taurus",
        Sign::Gemini => "Gemini",
        Sign::Cancer => "Cancer",
        Sign::Leo => "Leo",
        Sign::Virgo => "Virgo",
        Sign::Libra => "Libra",
        Sign::Scorpio => "Scorpio",
        Sign::Sagittarius => "Sagittarius",
        Sign::Capricorn => "Capricorn",
        Sign::Aquarius => "Aquarius",
        Sign::Pisces => "Pisces",
        _ => "Unknown",
    }
}

fn graha_index(graha: Graha) -> usize {
    match graha {
        Graha::Sun => 0,
        Graha::Moon => 1,
        Graha::Mercury => 2,
        Graha::Venus => 3,
        Graha::Mars => 4,
        Graha::Jupiter => 5,
        Graha::Saturn => 6,
        Graha::Rahu => 7,
        Graha::Ketu => 8,
    }
}

const VIMSHOTTARI_ORDER: [Graha; 9] = [
    Graha::Ketu,
    Graha::Venus,
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Rahu,
    Graha::Jupiter,
    Graha::Saturn,
    Graha::Mercury,
];

const VIMSHOTTARI_YEARS: [u16; 9] = [7, 20, 6, 10, 7, 18, 16, 19, 17];

fn graha_from_nakshatra_lord(lord: crate::nakshatra::NakshatraLord) -> Graha {
    use crate::nakshatra::NakshatraLord;
    match lord {
        NakshatraLord::Ketu => Graha::Ketu,
        NakshatraLord::Venus => Graha::Venus,
        NakshatraLord::Sun => Graha::Sun,
        NakshatraLord::Moon => Graha::Moon,
        NakshatraLord::Mars => Graha::Mars,
        NakshatraLord::Rahu => Graha::Rahu,
        NakshatraLord::Jupiter => Graha::Jupiter,
        NakshatraLord::Saturn => Graha::Saturn,
        NakshatraLord::Mercury => Graha::Mercury,
    }
}

fn validate_levels(levels: u8, max: u8) -> Result<(), Error> {
    if levels == 0 || levels > max {
        return Err(Error::Input(InputError::InvalidValue {
            field: "dasha.levels",
            message: "levels must be >= 1 and within supported range",
        }));
    }
    Ok(())
}

fn validate_cycles(cycles: u8) -> Result<(), Error> {
    if cycles == 0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "dasha.cycles",
            message: "cycles must be >= 1",
        }));
    }
    Ok(())
}

fn jd_from(value: f64) -> Result<JulianDate<Utc>, Error> {
    JulianDate::<Utc>::from_jd(value)
}

#[allow(clippy::too_many_arguments)]
fn build_period_sequence(
    lords: &[DashaLord],
    years: &[u16],
    start_index: usize,
    total_years: f64,
    bounds_start: JulianDate<Utc>,
    bounds_end: JulianDate<Utc>,
    level: u8,
    max_level: u8,
) -> Result<Vec<DashaPeriod>, Error> {
    let count = lords.len();
    let start_jd = bounds_start.to_jd();
    let end_jd = bounds_end.to_jd();
    let duration = end_jd - start_jd;
    let mut prefix: u32 = 0;
    let mut out = Vec::with_capacity(count);
    for step in 0..count {
        let index = (start_index + step) % count;
        let years_value = u32::from(years[index]);
        let child_start_jd = if step == 0 {
            start_jd
        } else {
            start_jd + duration * (f64::from(prefix) / total_years)
        };
        let next_prefix = prefix + years_value;
        let child_end_jd = if step + 1 == count {
            end_jd
        } else {
            start_jd + duration * (f64::from(next_prefix) / total_years)
        };
        let start = jd_from(child_start_jd)?;
        let end = jd_from(child_end_jd)?;
        let children = if level < max_level {
            build_period_sequence(
                lords,
                years,
                index,
                total_years,
                start,
                end,
                level + 1,
                max_level,
            )?
        } else {
            Vec::new()
        };
        out.push(DashaPeriod {
            lord: lords[index],
            level,
            start,
            end,
            fraction: f64::from(years_value) / total_years,
            children,
            co_lord: None,
            co_lord_reason: None,
        });
        prefix = next_prefix;
    }
    Ok(out)
}

fn clip_period(period: &mut DashaPeriod, birth_jd: f64) -> Result<bool, Error> {
    if period.end.to_jd() <= birth_jd {
        return Ok(false);
    }
    if period.start.to_jd() < birth_jd {
        period.start = jd_from(birth_jd)?;
    }
    let mut kept = Vec::new();
    for mut child in std::mem::take(&mut period.children) {
        if clip_period(&mut child, birth_jd)? {
            kept.push(child);
        }
    }
    period.children = kept;
    Ok(true)
}

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() <= DAYS_TOLERANCE
}

fn validate_period_bounds(period: &DashaPeriod, levels: u8) -> bool {
    if period.level == 0 || period.level > levels {
        return false;
    }
    let start = period.start.to_jd();
    let end = period.end.to_jd();
    if !start.is_finite() || !end.is_finite() || start >= end {
        return false;
    }
    if !period.fraction.is_finite() || period.fraction <= 0.0 {
        return false;
    }
    period
        .children
        .iter()
        .all(|child| child.level == period.level + 1 && validate_period_bounds(child, levels))
}

fn siblings_continuous(periods: &[DashaPeriod]) -> bool {
    periods
        .windows(2)
        .all(|pair| approx_eq(pair[0].end.to_jd(), pair[1].start.to_jd()))
}

fn children_cover_parent(period: &DashaPeriod) -> bool {
    if period.children.is_empty() {
        return true;
    }
    let first = &period.children[0];
    let last = &period.children[period.children.len() - 1];
    if !approx_eq(first.start.to_jd(), period.start.to_jd()) {
        return false;
    }
    if !approx_eq(last.end.to_jd(), period.end.to_jd()) {
        return false;
    }
    if !siblings_continuous(&period.children) {
        return false;
    }
    period.children.iter().all(children_cover_parent)
}

fn count_periods(periods: &[DashaPeriod]) -> usize {
    periods
        .iter()
        .map(|period| 1 + count_periods(&period.children))
        .sum()
}

#[allow(clippy::too_many_arguments)]
fn finalize_tree(
    system: DashaSystem,
    seed: DashaSeed,
    options: DashaOptions,
    year_length: YearLength,
    year_days: f64,
    anchor: JulianDate<Utc>,
    levels: u8,
    mut roots: Vec<DashaPeriod>,
    clip: bool,
    nominal_root_days: f64,
    cycle_durations_days: Option<Vec<f64>>,
) -> Result<DashaTree, Error> {
    let birth_jd = anchor.to_jd();
    if clip {
        let mut kept = Vec::new();
        for mut root in std::mem::take(&mut roots) {
            if clip_period(&mut root, birth_jd)? {
                kept.push(root);
            }
        }
        roots = kept;
    }
    let root_total_days: f64 = roots.iter().map(DashaPeriod::duration_days).sum();
    let continuous = siblings_continuous(&roots);
    let children_sum_ok = roots.iter().all(children_cover_parent);
    let bounds_valid = !roots.is_empty()
        && roots
            .iter()
            .all(|root| root.level == 1 && validate_period_bounds(root, levels));
    let root_span_ok = if clip {
        root_total_days > 0.0 && root_total_days <= nominal_root_days + DAYS_TOLERANCE
    } else {
        approx_eq(root_total_days, nominal_root_days)
    };
    let valid = continuous && children_sum_ok && bounds_valid && root_span_ok;
    let checks = DashaChecks {
        period_count: count_periods(&roots),
        root_count: roots.len(),
        levels,
        continuous,
        children_sum_ok,
        bounds_valid,
        root_span_ok,
        root_total_days,
        nominal_root_days,
        clip_prebirth_days: (nominal_root_days - root_total_days).max(0.0),
        valid,
    };
    Ok(DashaTree {
        system,
        seed,
        options,
        year_length,
        year_days,
        anchor,
        levels,
        roots,
        clip_to_birth: clip,
        checks,
        cycle_durations_days,
    })
}

/// Положение Луны в **27-накшатровой схеме** (даши всегда используют 27
/// накшатр, независимо от схемы накшатр, выбранной в [`VedicChart`]).
fn chart_moon(chart: &VedicChart) -> Result<NakshatraPosition, Error> {
    let point = chart
        .point(genitura_core::ChartPoint::Body(genitura_core::Body::Moon))
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "dasha.moon",
            message: "Moon is required for dasha calculation",
        }))?;
    let position = point.nakshatra();
    if position.scheme() == NakshatraScheme::Nakshatra27 {
        Ok(position)
    } else {
        Ok(nakshatra_position(point.longitude()))
    }
}

fn lagna_position_27(chart: &VedicChart) -> NakshatraPosition {
    let position = chart.lagna_nakshatra();
    if position.scheme() == NakshatraScheme::Nakshatra27 {
        position
    } else {
        nakshatra_position_with_scheme(chart.lagna_longitude(), NakshatraScheme::Nakshatra27)
    }
}

/// Длина года: `options.year_length_override()`, иначе [`YearLength::default`]
/// (365.25 суток). Переменные модели требуют календаря — см.
/// [`vimshottari_dasha_with_calendar`].
///
/// # Ошибки
///
/// * [`Error::Input`] с `field = "dasha.moon"` — в карте нет Луны (для
///   seed-ов от Луны; для `VimshottariSeed::Lagna` Луна не нужна).
/// * [`Error::Input`] с `field = "dasha.levels"` — уровни вне `1..=6`.
/// * [`Error::Input`] с `field = "dasha.cycles"` — `cycles == 0`.
/// * [`Error::Input`] с `field = "year_length"` — неподдерживаемая модель года.
pub fn vimshottari_dasha(
    chart: &VedicChart,
    options: &VimshottariOptions,
) -> Result<DashaTree, Error> {
    vimshottari_dasha_inner(chart, options, None)
}

/// Строит дерево Вимшоттари-даши с календарём переменной длины года
/// (`vedic.md` §8.6).
///
/// Для [`YearLength::FixedDays`] календарь не используется (линейная
/// арифметика, как в [`vimshottari_dasha`]); для переменных моделей
/// `calendar.year_length()` обязан совпадать с эффективной длиной года
/// опций. Календарь создаётся через
/// [`crate::year::VariableYearCalendar::from_ephemeris`] или
/// [`crate::year::VariableYearCalendar::from_provider`].
///
/// # Ошибки
///
/// Те же, что у [`vimshottari_dasha`], плюс [`Error::Input`] с полем
/// `dasha.year_calendar` при несовпадении модели/якоря календаря.
pub fn vimshottari_dasha_with_calendar(
    chart: &VedicChart,
    options: &VimshottariOptions,
    calendar: &dyn YearArithmetic,
) -> Result<DashaTree, Error> {
    vimshottari_dasha_inner(chart, options, Some(calendar))
}

fn vimshottari_dasha_inner(
    chart: &VedicChart,
    options: &VimshottariOptions,
    calendar: Option<&dyn YearArithmetic>,
) -> Result<DashaTree, Error> {
    validate_levels(options.levels, 6)?;
    validate_cycles(options.cycles)?;
    let year_length = options.effective_year_length(YearLength::default());

    let (nakshatra, remaining_fraction) = match options.seed {
        VimshottariSeed::Lagna => {
            let position = lagna_position_27(chart);
            (position.nakshatra(), position.remaining_fraction())
        }
        seed => {
            let moon = chart_moon(chart)?;
            let offset: u8 = match seed {
                VimshottariSeed::MoonJanma => 0,
                VimshottariSeed::Moon4Kshema => 3,
                VimshottariSeed::Moon5Utpanna => 4,
                VimshottariSeed::Moon8Adhana => 7,
                VimshottariSeed::Lagna => 0,
            };
            let index = (moon.nakshatra().index() + offset) % 27;
            let seed_nakshatra =
                Nakshatra::from_index(index).expect("nakshatra index is normalized to 0..27");
            (seed_nakshatra, moon.remaining_fraction())
        }
    };

    let first_lord = graha_from_nakshatra_lord(nakshatra.lord());
    let first_index = VIMSHOTTARI_ORDER
        .iter()
        .position(|graha| *graha == first_lord)
        .expect("nakshatra lord belongs to Vimshottari order");

    let anchor = chart.moment().utc();
    let resolved = ResolvedYear::resolve(year_length, anchor, calendar)?;
    let first_years = f64::from(VIMSHOTTARI_YEARS[first_index]);
    let elapsed = (1.0 - remaining_fraction).clamp(0.0, 1.0);
    let first_start_offset = -elapsed * first_years;
    let cycle_years = f64::from(VIMSHOTTARI_TOTAL_YEARS);

    let lords: Vec<DashaLord> = VIMSHOTTARI_ORDER
        .iter()
        .copied()
        .map(DashaLord::Graha)
        .collect();
    let years: Vec<u16> = VIMSHOTTARI_YEARS.to_vec();

    let mut roots = Vec::new();
    let mut cycle_durations = Vec::new();
    for cycle in 0..options.cycles {
        let cycle_start_offset = first_start_offset + f64::from(cycle) * cycle_years;
        let cycle_end_offset = cycle_start_offset + cycle_years;
        let cycle_start = resolved.scale.instant_at(cycle_start_offset)?;
        let cycle_end = resolved.scale.instant_at(cycle_end_offset)?;
        let cycle_days = cycle_end.to_jd() - cycle_start.to_jd();
        let mut cursor: u32 = 0;
        let mut previous_end = cycle_start;
        for step in 0..VIMSHOTTARI_ORDER.len() {
            let index = (first_index + step) % VIMSHOTTARI_ORDER.len();
            let years_value = u32::from(years[index]);
            let start = if step == 0 { cycle_start } else { previous_end };
            let end_offset = cycle_start_offset + f64::from(cursor + years_value);
            let end = if step + 1 == VIMSHOTTARI_ORDER.len() {
                cycle_end
            } else {
                resolved.scale.instant_at(end_offset)?
            };
            let fraction = (end.to_jd() - start.to_jd()) / cycle_days;
            let children = if options.levels >= 2 {
                build_period_sequence(
                    &lords,
                    &years,
                    index,
                    cycle_years,
                    start,
                    end,
                    2,
                    options.levels,
                )?
            } else {
                Vec::new()
            };
            roots.push(DashaPeriod {
                lord: lords[index],
                level: 1,
                start,
                end,
                fraction,
                children,
                co_lord: None,
                co_lord_reason: None,
            });
            cursor += years_value;
            previous_end = end;
        }
        cycle_durations.push(cycle_days);
    }

    let clip = options.first_period_mode == FirstPeriodMode::ClipAtBirth;
    let nominal_root_days: f64 = cycle_durations.iter().sum();
    let nominal_years = f64::from(options.cycles) * cycle_years;
    let year_days = nominal_root_days / nominal_years;
    let mut dasha_options = DashaOptions::default().with_year_length(year_length);
    dasha_options.vimshottari = *options;

    finalize_tree(
        DashaSystem::Vimshottari,
        DashaSeed::Vimshottari {
            nakshatra,
            seed: options.seed,
        },
        dasha_options,
        year_length,
        year_days,
        anchor,
        options.levels,
        roots,
        clip,
        nominal_root_days,
        resolved.is_variable.then_some(cycle_durations),
    )
}

fn yogini_start_index(nakshatra: Nakshatra, rule: YoginiStartRule) -> usize {
    let number = u16::from(nakshatra.number());
    let raw = match rule {
        YoginiStartRule::AddThreeModEight => (number + 3) % 8,
        YoginiStartRule::NoOffset => number % 8,
    };
    let one_based = if raw == 0 { 8 } else { raw };
    usize::from(one_based - 1)
}

/// Строит дерево Йогини-даши (`vedic.md` §8.3).
///
/// Поддерживаются оба варианта [`SankataLords`]: `Rahu` (обычный период
/// Санкаты 8 лет) и `RahuFirstHalfKetuSecond` (два корневых периода по 4
/// года: Раху, затем Кету, с собственными антардашами).
///
/// # Ошибки
///
/// * [`Error::Input`] с `field = "dasha.moon"` — нет Луны в карте.
/// * [`Error::Input`] с `field = "dasha.levels"` — уровни вне `1..=3`.
/// * [`Error::Input`] с `field = "dasha.cycles"` — `cycles == 0`.
/// * [`Error::Input`] с `field = "year_length"` — неподдерживаемая модель года.
///
/// Длина года: `options.year_length`; для переменных моделей используйте
/// [`yogini_dasha_with_calendar`].
pub fn yogini_dasha(chart: &VedicChart, options: &YoginiOptions) -> Result<DashaTree, Error> {
    yogini_dasha_inner(chart, options, None)
}

/// Строит дерево Йогини-даши с календарём переменной длины года
/// (`vedic.md` §8.3, §8.6).
///
/// # Ошибки
///
/// См. [`yogini_dasha`]; плюс [`Error::Input`] с полем `dasha.year_calendar`
/// при несовпадении модели/якоря календаря.
pub fn yogini_dasha_with_calendar(
    chart: &VedicChart,
    options: &YoginiOptions,
    calendar: &dyn YearArithmetic,
) -> Result<DashaTree, Error> {
    yogini_dasha_inner(chart, options, Some(calendar))
}

fn yogini_dasha_inner(
    chart: &VedicChart,
    options: &YoginiOptions,
    calendar: Option<&dyn YearArithmetic>,
) -> Result<DashaTree, Error> {
    validate_levels(options.levels, 3)?;
    validate_cycles(options.cycles)?;
    let moon = chart_moon(chart)?;
    let nakshatra = moon.nakshatra();
    let remaining_fraction = moon.remaining_fraction();
    let start_index = yogini_start_index(nakshatra, options.start_rule);

    let anchor = chart.moment().utc();
    let resolved = ResolvedYear::resolve(options.year_length, anchor, calendar)?;
    let first_years = f64::from(Yogini::ALL[start_index].years());
    let elapsed = (1.0 - remaining_fraction).clamp(0.0, 1.0);
    let first_start_offset = -elapsed * first_years;
    let total_years = f64::from(YOGINI_TOTAL_YEARS);

    let lords: Vec<DashaLord> = Yogini::ALL.iter().copied().map(DashaLord::Yogini).collect();
    let years: Vec<u16> = Yogini::ALL
        .iter()
        .map(|yogini| u16::from(yogini.years()))
        .collect();

    let split_sankata = options.sankata_lords == SankataLords::RahuFirstHalfKetuSecond;
    let mut roots = Vec::new();
    let mut cycle_durations = Vec::new();
    for cycle in 0..options.cycles {
        let cycle_start_offset = first_start_offset + f64::from(cycle) * total_years;
        let cycle_end_offset = cycle_start_offset + total_years;
        let cycle_start = resolved.scale.instant_at(cycle_start_offset)?;
        let cycle_end = resolved.scale.instant_at(cycle_end_offset)?;
        let cycle_days = cycle_end.to_jd() - cycle_start.to_jd();
        let mut cursor: u32 = 0;
        let mut previous_end = cycle_start;
        for offset in 0..Yogini::ALL.len() {
            let index = (start_index + offset) % Yogini::ALL.len();
            let segments: [(DashaLord, u32); 2] =
                if split_sankata && Yogini::ALL[index] == Yogini::Sankata {
                    let half = u32::from(Yogini::ALL[index].years()) / 2;
                    [
                        (DashaLord::Graha(Graha::Rahu), half),
                        (DashaLord::Graha(Graha::Ketu), half),
                    ]
                } else {
                    [(lords[index], u32::from(years[index])), (lords[index], 0)]
                };
            let last_segment_end = cursor + u32::from(years[index]);
            for (lord, segment_years) in segments {
                if segment_years == 0 {
                    continue;
                }
                let start = previous_end;
                let end_offset = cycle_start_offset + f64::from(cursor + segment_years);
                let end = if last_segment_end == u32::from(YOGINI_TOTAL_YEARS) {
                    cycle_end
                } else {
                    resolved.scale.instant_at(end_offset)?
                };
                let children = if options.levels >= 2 {
                    build_period_sequence(
                        &lords,
                        &years,
                        index,
                        total_years,
                        start,
                        end,
                        2,
                        options.levels,
                    )?
                } else {
                    Vec::new()
                };
                let fraction = (end.to_jd() - start.to_jd()) / cycle_days;
                roots.push(DashaPeriod {
                    lord,
                    level: 1,
                    start,
                    end,
                    fraction,
                    children,
                    co_lord: None,
                    co_lord_reason: None,
                });
                cursor += segment_years;
                previous_end = end;
            }
        }
        cycle_durations.push(cycle_days);
    }

    let clip = options.first_period_mode == FirstPeriodMode::ClipAtBirth;
    let nominal_root_days: f64 = cycle_durations.iter().sum();
    let nominal_years = f64::from(options.cycles) * total_years;
    let year_days = nominal_root_days / nominal_years;
    let mut dasha_options = DashaOptions::default().with_year_length(options.year_length);
    dasha_options.yogini = *options;

    finalize_tree(
        DashaSystem::Yogini,
        DashaSeed::Yogini {
            nakshatra,
            rule: options.start_rule,
        },
        dasha_options,
        options.year_length,
        year_days,
        anchor,
        options.levels,
        roots,
        clip,
        nominal_root_days,
        resolved.is_variable.then_some(cycle_durations),
    )
}

fn is_savya(sign: Sign) -> bool {
    // Группы «пад» BPHS 46.155–156: Ar–Ge и Li–Sg вперёд; Cn–Vi и Cp–Pi назад.
    let index = sign_index(sign);
    (index / 3) % 2 == 0
}

fn chara_sequence_direction(reference: Sign) -> i16 {
    let ninth_index = (sign_index(reference) + 8) % 12;
    if is_savya(sign_from_index(ninth_index)) {
        1
    } else {
        -1
    }
}

fn chara_count(sign: Sign, lord_sign: Sign) -> u8 {
    let direction = if is_savya(sign) { 1_i16 } else { -1_i16 };
    let s = i16::from(sign_index(sign));
    let l = i16::from(sign_index(lord_sign));
    let diff = ((l - s) * direction).rem_euclid(12);
    u8::try_from(diff + 1).expect("count fits in 1..=12")
}

fn primary_sign_lord(sign: Sign) -> Graha {
    match sign {
        Sign::Aries => Graha::Mars,
        Sign::Taurus => Graha::Venus,
        Sign::Gemini => Graha::Mercury,
        Sign::Cancer => Graha::Moon,
        Sign::Leo => Graha::Sun,
        Sign::Virgo => Graha::Mercury,
        Sign::Libra => Graha::Venus,
        Sign::Scorpio => Graha::Mars,
        Sign::Sagittarius => Graha::Jupiter,
        Sign::Capricorn => Graha::Saturn,
        Sign::Aquarius => Graha::Saturn,
        Sign::Pisces => Graha::Jupiter,
        _ => Graha::Sun,
    }
}

fn exaltation_sign(graha: Graha) -> Option<Sign> {
    match graha {
        Graha::Sun => Some(Sign::Aries),
        Graha::Moon => Some(Sign::Taurus),
        Graha::Mars => Some(Sign::Capricorn),
        Graha::Mercury => Some(Sign::Virgo),
        Graha::Jupiter => Some(Sign::Cancer),
        Graha::Venus => Some(Sign::Pisces),
        Graha::Saturn => Some(Sign::Libra),
        Graha::Rahu | Graha::Ketu => None,
    }
}

fn sign_has_exalted_planet(sign: Sign, graha_signs: &[Option<Sign>; 9]) -> bool {
    [
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
    ]
    .into_iter()
    .any(|planet| {
        graha_signs[graha_index(planet)] == Some(sign) && exaltation_sign(planet) == Some(sign)
    })
}

fn sign_type_rank(sign: Sign) -> u8 {
    match sign_index(sign) % 3 {
        2 => 3, // двойственный
        1 => 2, // фиксированный
        _ => 1, // подвижный
    }
}

struct CharaLordChoice {
    lord: Graha,
    co_lord: Option<Graha>,
    reason: Option<CoLordReason>,
    fixed_years: Option<u8>,
}

fn choose_chara_co_lord(
    sign: Sign,
    graha_signs: &[Option<Sign>; 9],
    occupancy: &[u8; 12],
    rule: CharaCoLordRule,
) -> CharaLordChoice {
    let (primary, secondary) = match sign {
        Sign::Scorpio => (Graha::Mars, Graha::Ketu),
        Sign::Aquarius => (Graha::Saturn, Graha::Rahu),
        _ => {
            let lord = primary_sign_lord(sign);
            return CharaLordChoice {
                lord,
                co_lord: None,
                reason: None,
                fixed_years: None,
            };
        }
    };
    if let CharaCoLordRule::Explicit { scorpio, aquarius } = rule {
        let chosen = if sign == Sign::Scorpio {
            scorpio
        } else {
            aquarius
        };
        return CharaLordChoice {
            lord: chosen,
            co_lord: Some(chosen),
            reason: Some(CoLordReason::Explicit),
            fixed_years: None,
        };
    }

    let pos_primary = graha_signs[graha_index(primary)].expect("all graha signs are present");
    let pos_secondary = graha_signs[graha_index(secondary)].expect("all graha signs are present");

    if pos_primary == sign && pos_secondary == sign {
        return CharaLordChoice {
            lord: primary,
            co_lord: Some(primary),
            reason: Some(CoLordReason::BothInOwnSign),
            fixed_years: Some(12),
        };
    }
    if pos_primary == sign {
        return CharaLordChoice {
            lord: secondary,
            co_lord: Some(secondary),
            reason: Some(CoLordReason::OtherThanOwnSign),
            fixed_years: None,
        };
    }
    if pos_secondary == sign {
        return CharaLordChoice {
            lord: primary,
            co_lord: Some(primary),
            reason: Some(CoLordReason::OtherThanOwnSign),
            fixed_years: None,
        };
    }
    if pos_primary == pos_secondary {
        return CharaLordChoice {
            lord: primary,
            co_lord: Some(primary),
            reason: Some(CoLordReason::SameSign),
            fixed_years: None,
        };
    }

    let occupancy_primary = occupancy[usize::from(sign_index(pos_primary))];
    let occupancy_secondary = occupancy[usize::from(sign_index(pos_secondary))];
    let prefer_primary = if occupancy_primary != occupancy_secondary {
        occupancy_primary > occupancy_secondary
    } else {
        let type_primary = sign_type_rank(pos_primary);
        let type_secondary = sign_type_rank(pos_secondary);
        if type_primary != type_secondary {
            type_primary > type_secondary
        } else {
            let count_primary = chara_count(sign, pos_primary);
            let count_secondary = chara_count(sign, pos_secondary);
            if count_primary != count_secondary {
                count_primary > count_secondary
            } else if rule == CharaCoLordRule::BphsStrongerSign {
                let exalt_primary = sign_has_exalted_planet(pos_primary, graha_signs);
                let exalt_secondary = sign_has_exalted_planet(pos_secondary, graha_signs);
                if exalt_primary != exalt_secondary {
                    exalt_primary
                } else {
                    true
                }
            } else {
                true
            }
        }
    };
    let reason = if occupancy_primary != occupancy_secondary {
        if (occupancy_primary > 0) != (occupancy_secondary > 0) {
            CoLordReason::SignOccupied
        } else {
            CoLordReason::MorePlanets
        }
    } else if sign_type_rank(pos_primary) != sign_type_rank(pos_secondary) {
        CoLordReason::SignTypePriority
    } else if chara_count(sign, pos_primary) != chara_count(sign, pos_secondary) {
        CoLordReason::MoreYears
    } else if rule == CharaCoLordRule::BphsStrongerSign
        && sign_has_exalted_planet(pos_primary, graha_signs)
            != sign_has_exalted_planet(pos_secondary, graha_signs)
    {
        CoLordReason::ExaltedPlanet
    } else {
        CoLordReason::DefaultPrimary
    };
    let chosen = if prefer_primary { primary } else { secondary };
    CharaLordChoice {
        lord: chosen,
        co_lord: Some(chosen),
        reason: Some(reason),
        fixed_years: None,
    }
}

struct CharaMdEvaluation {
    sign: Sign,
    co_lord: Option<Graha>,
    reason: Option<CoLordReason>,
    years: u8,
}

fn evaluate_chara_sign(
    sign: Sign,
    graha_signs: &[Option<Sign>; 9],
    occupancy: &[u8; 12],
    options: CharaDashaOptions,
) -> CharaMdEvaluation {
    let choice = choose_chara_co_lord(sign, graha_signs, occupancy, options.co_lord_rule);
    let years = if let Some(fixed) = choice.fixed_years {
        fixed
    } else {
        let lord_position =
            graha_signs[graha_index(choice.lord)].expect("all graha signs are present");
        let count = chara_count(sign, lord_position);
        if count == 1 {
            12
        } else {
            let mut value = match options.duration_rule {
                CharaDurationRule::CountMinusOne => count - 1,
                CharaDurationRule::Inclusive => count,
            };
            if options.dignity_adjustment == DignityAdjustment::BphsPlusMinusOne {
                if let Some(exaltation) = exaltation_sign(choice.lord) {
                    let debilitation = sign_from_index((sign_index(exaltation) + 6) % 12);
                    if lord_position == exaltation {
                        value = (value + 1).min(12);
                    } else if lord_position == debilitation {
                        value = value.saturating_sub(1).max(1);
                    }
                }
            }
            value.clamp(1, 12)
        }
    };
    CharaMdEvaluation {
        sign,
        co_lord: choice.co_lord,
        reason: choice.reason,
        years,
    }
}

fn bphs51_antardasha_order(parent_sign: Sign, occupancy: &[u8; 12]) -> [Sign; 12] {
    let parent_index = sign_index(parent_sign);
    let seventh = sign_from_index((parent_index + 6) % 12);
    let start =
        if occupancy[usize::from(sign_index(seventh))] > occupancy[usize::from(parent_index)] {
            seventh
        } else {
            parent_sign
        };
    let start_index = i16::from(sign_index(start));
    // BPHS 51.6/9: нечётный (мужской) знак — вперёд, чётный — назад.
    let direction: i16 = if sign_index(start) % 2 == 0 { 1 } else { -1 };
    // BPHS 51.7–8: порядок зависит от типа знака (подвижный/фиксированный/
    // двойственный); +6 сохраняет и тип, и чётность, поэтому тип start
    // совпадает с типом MD-знака.
    // * подвижный (0): подряд 0..11;
    // * фиксированный (1): каждый 6-й включительно = шаг 5;
    // * двойственный (2): сам знак, кендры от него (3,6,9), кендры от 5-го
    //   (4+{0,3,6,9} = 4,7,10,13), кендры от 9-го (8+{0,3,6,9} = 8,11,14,17).
    let offsets: [i16; 12] = match sign_index(start) % 3 {
        0 => [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        1 => [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55],
        _ => [0, 3, 6, 9, 4, 7, 10, 13, 8, 11, 14, 17],
    };
    array::from_fn(|step| {
        let index = (start_index + direction * offsets[step]).rem_euclid(12);
        sign_from_index(u8::try_from(index).expect("index fits in u8"))
    })
}

fn chara_antardasha_order(
    parent_sign: Sign,
    occupancy: &[u8; 12],
    scheme: CharaAntardashaScheme,
) -> [Sign; 12] {
    let parent_index = sign_index(parent_sign);
    match scheme {
        CharaAntardashaScheme::KnRaoNextSignLastOwn => {
            let direction = chara_sequence_direction(parent_sign);
            array::from_fn(|step| {
                let offset = step as i16 + 1;
                let delta = if direction > 0 {
                    offset % 12
                } else {
                    12 - (offset % 12)
                };
                let index = (i16::from(parent_index) + delta).rem_euclid(12);
                sign_from_index(u8::try_from(index).expect("index fits in u8"))
            })
        }
        CharaAntardashaScheme::Bphs51 => bphs51_antardasha_order(parent_sign, occupancy),
    }
}

fn build_chara_subperiods(
    parent_sign: Sign,
    parent_start: JulianDate<Utc>,
    parent_end: JulianDate<Utc>,
    occupancy: &[u8; 12],
    options: CharaDashaOptions,
    level: u8,
    max_level: u8,
) -> Result<Vec<DashaPeriod>, Error> {
    const PARTS: f64 = 12.0;
    let order = chara_antardasha_order(parent_sign, occupancy, options.antardasha_scheme);
    let start_jd = parent_start.to_jd();
    let end_jd = parent_end.to_jd();
    let duration = end_jd - start_jd;
    let mut out = Vec::with_capacity(12);
    for (step, sign) in order.into_iter().enumerate() {
        let child_start_jd = if step == 0 {
            start_jd
        } else {
            start_jd + duration * (step as f64 / PARTS)
        };
        let child_end_jd = if step == 11 {
            end_jd
        } else {
            start_jd + duration * ((step + 1) as f64 / PARTS)
        };
        let start = jd_from(child_start_jd)?;
        let end = jd_from(child_end_jd)?;
        let children = if level < max_level {
            build_chara_subperiods(sign, start, end, occupancy, options, level + 1, max_level)?
        } else {
            Vec::new()
        };
        out.push(DashaPeriod {
            lord: DashaLord::Sign(sign),
            level,
            start,
            end,
            fraction: 1.0 / PARTS,
            children,
            co_lord: None,
            co_lord_reason: None,
        });
    }
    Ok(out)
}

fn gather_all_graha_signs(chart: &VedicChart) -> Result<[Option<Sign>; 9], Error> {
    let mut lookup = [None; 9];
    for graha in Graha::ALL {
        let sign = chart
            .graha_sign(graha)
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "chara.graha_signs",
                message: "all nine grahas are required for Chara dasha",
            }))?;
        lookup[graha_index(graha)] = Some(sign);
    }
    Ok(lookup)
}

/// Строит дерево Чара-даши по сидерической D-1 карте (`vedic.md` §8.4).
///
/// Требуются знаки всех 9 грах (включая Раху/Кету — для соуправителей
/// Скорпиона/Водолея и занятости знаков). Для каждого MD Скорпиона/Водолея
/// выбранный соуправитель и причина сохраняются в
/// [`DashaPeriod::co_lord`]/[`DashaPeriod::co_lord_reason`].
///
/// # Ошибки
///
/// * [`Error::Input`] с `field = "chara.graha_signs"` — отсутствует одна из
///   грах.
/// * [`Error::Input`] с `field = "dasha.levels"` — уровни вне `1..=3`.
/// * [`Error::Input`] с `field = "dasha.cycles"` — `cycles == 0`.
/// * [`Error::Input`] с `field = "year_length"` — неподдерживаемая модель года.
pub fn chara_dasha(chart: &VedicChart, options: &CharaDashaOptions) -> Result<DashaTree, Error> {
    let graha_signs = gather_all_graha_signs(chart)?;
    chara_dasha_from_lookup(
        chart.lagna_sign(),
        &graha_signs,
        chart.moment().utc(),
        options,
        None,
    )
}

/// Строит дерево Чара-даши с календарём переменной длины года
/// (`vedic.md` §8.4, §8.6).
///
/// # Ошибки
///
/// См. [`chara_dasha`]; плюс [`Error::Input`] с полем `dasha.year_calendar`
/// при несовпадении модели/якоря календаря.
pub fn chara_dasha_with_calendar(
    chart: &VedicChart,
    options: &CharaDashaOptions,
    calendar: &dyn YearArithmetic,
) -> Result<DashaTree, Error> {
    let graha_signs = gather_all_graha_signs(chart)?;
    chara_dasha_from_lookup(
        chart.lagna_sign(),
        &graha_signs,
        chart.moment().utc(),
        options,
        Some(calendar),
    )
}

/// Строит Чара-дашу из явных знаков Лагны и 9 грах (чистое ядро, без
/// астрономии).
///
/// # Ошибки
///
/// См. [`chara_dasha`]; дубликаты/недостающие грахи в `graha_signs` дают
/// [`Error::Input`] с `field = "chara.graha_signs"`.
pub fn chara_dasha_from_signs(
    lagna_sign: Sign,
    graha_signs: &[(Graha, Sign)],
    birth: JulianDate<Utc>,
    options: &CharaDashaOptions,
) -> Result<DashaTree, Error> {
    chara_dasha_from_signs_inner(lagna_sign, graha_signs, birth, options, None)
}

/// Строит Чара-дашу из явных знаков с календарём переменной длины года
/// (`vedic.md` §8.4, §8.6).
///
/// # Ошибки
///
/// См. [`chara_dasha_from_signs`] и [`chara_dasha_with_calendar`].
pub fn chara_dasha_from_signs_with_calendar(
    lagna_sign: Sign,
    graha_signs: &[(Graha, Sign)],
    birth: JulianDate<Utc>,
    options: &CharaDashaOptions,
    calendar: &dyn YearArithmetic,
) -> Result<DashaTree, Error> {
    chara_dasha_from_signs_inner(lagna_sign, graha_signs, birth, options, Some(calendar))
}

fn chara_dasha_from_signs_inner(
    lagna_sign: Sign,
    graha_signs: &[(Graha, Sign)],
    birth: JulianDate<Utc>,
    options: &CharaDashaOptions,
    calendar: Option<&dyn YearArithmetic>,
) -> Result<DashaTree, Error> {
    let mut lookup = [None; 9];
    for &(graha, sign) in graha_signs {
        let slot = &mut lookup[graha_index(graha)];
        if slot.is_some() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "chara.graha_signs",
                message: "duplicate graha in graha_signs",
            }));
        }
        *slot = Some(sign);
    }
    for slot in &lookup {
        if slot.is_none() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "chara.graha_signs",
                message: "all nine grahas are required for Chara dasha",
            }));
        }
    }
    chara_dasha_from_lookup(lagna_sign, &lookup, birth, options, calendar)
}

fn chara_dasha_from_lookup(
    lagna_sign: Sign,
    graha_signs: &[Option<Sign>; 9],
    anchor: JulianDate<Utc>,
    options: &CharaDashaOptions,
    calendar: Option<&dyn YearArithmetic>,
) -> Result<DashaTree, Error> {
    validate_levels(options.levels, 3)?;
    validate_cycles(options.cycles)?;
    let resolved = ResolvedYear::resolve(options.year_length, anchor, calendar)?;

    let mut occupancy = [0_u8; 12];
    for sign in graha_signs.iter().flatten() {
        let slot = &mut occupancy[usize::from(sign_index(*sign))];
        *slot = slot.saturating_add(1);
    }

    let sequence_direction = chara_sequence_direction(lagna_sign);
    let lagna_index = i16::from(sign_index(lagna_sign));
    let order: [Sign; 12] = array::from_fn(|step| {
        let index = (lagna_index + sequence_direction * step as i16).rem_euclid(12);
        sign_from_index(u8::try_from(index).expect("index fits in u8"))
    });

    let mut roots = Vec::new();
    let mut cycle_durations = Vec::new();
    let mut global_years: u32 = 0;
    for cycle in 0..options.cycles {
        let mut evaluations = Vec::with_capacity(12);
        for &sign in &order {
            let evaluation = evaluate_chara_sign(sign, graha_signs, &occupancy, *options);
            evaluations.push(evaluation);
        }
        if cycle > 0 && options.second_cycle_rule == SecondCycleRule::Complement12 {
            for evaluation in &mut evaluations {
                evaluation.years = 12_u8.saturating_sub(evaluation.years).clamp(1, 12);
            }
        }
        let cycle_total: u32 = evaluations.iter().map(|item| u32::from(item.years)).sum();
        if cycle_total == 0 {
            return Err(Error::Input(InputError::InvalidValue {
                field: "chara.cycles",
                message: "cycle duration must be positive",
            }));
        }
        let cycle_start = resolved.scale.instant_at(f64::from(global_years))?;
        let cycle_end = resolved
            .scale
            .instant_at(f64::from(global_years.saturating_add(cycle_total)))?;
        let cycle_days = cycle_end.to_jd() - cycle_start.to_jd();
        let mut local_years: u32 = 0;
        let mut previous_end = cycle_start;
        for evaluation in evaluations {
            let years_value = u32::from(evaluation.years);
            let start = previous_end;
            let end = if local_years + years_value == cycle_total {
                cycle_end
            } else {
                resolved
                    .scale
                    .instant_at(f64::from(global_years + local_years + years_value))?
            };
            let fraction = (end.to_jd() - start.to_jd()) / cycle_days;
            let children = if options.levels >= 2 {
                build_chara_subperiods(
                    evaluation.sign,
                    start,
                    end,
                    &occupancy,
                    *options,
                    2,
                    options.levels,
                )?
            } else {
                Vec::new()
            };
            roots.push(DashaPeriod {
                lord: DashaLord::Sign(evaluation.sign),
                level: 1,
                start,
                end,
                fraction,
                children,
                co_lord: evaluation.co_lord,
                co_lord_reason: evaluation.reason,
            });
            local_years += years_value;
            previous_end = end;
        }
        cycle_durations.push(cycle_days);
        global_years = global_years.saturating_add(cycle_total);
    }

    let nominal_root_days: f64 = cycle_durations.iter().sum();
    let year_days = nominal_root_days / f64::from(global_years);
    let mut dasha_options = DashaOptions::default().with_year_length(options.year_length);
    dasha_options.chara = *options;

    finalize_tree(
        DashaSystem::Chara,
        DashaSeed::Chara { lagna_sign },
        dasha_options,
        options.year_length,
        year_days,
        anchor,
        options.levels,
        roots,
        false,
        nominal_root_days,
        resolved.is_variable.then_some(cycle_durations),
    )
}

#[cfg(feature = "serde")]
const DASHA_TREE_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum YearLengthRaw {
    FixedDays(f64),
    SolarReturn {
        frame: SolarYearFrame,
        mean_or_true: SolarYearMode,
    },
    SolarLongitude360,
    Tithi360,
}

#[cfg(feature = "serde")]
impl From<YearLength> for YearLengthRaw {
    fn from(value: YearLength) -> Self {
        match value {
            YearLength::FixedDays(days) => Self::FixedDays(days),
            YearLength::SolarReturn {
                frame,
                mean_or_true,
            } => Self::SolarReturn {
                frame,
                mean_or_true,
            },
            YearLength::SolarLongitude360 => Self::SolarLongitude360,
            YearLength::Tithi360 => Self::Tithi360,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<YearLengthRaw> for YearLength {
    type Error = Error;

    fn try_from(raw: YearLengthRaw) -> Result<Self, Self::Error> {
        match raw {
            YearLengthRaw::FixedDays(days) => {
                if !days.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "year_length",
                    }));
                }
                if days <= 0.0 {
                    return Err(Error::Input(InputError::OutOfRange {
                        field: "year_length",
                    }));
                }
                Ok(YearLength::FixedDays(days))
            }
            YearLengthRaw::SolarReturn {
                frame,
                mean_or_true,
            } => Ok(YearLength::SolarReturn {
                frame,
                mean_or_true,
            }),
            YearLengthRaw::SolarLongitude360 => Ok(YearLength::SolarLongitude360),
            YearLengthRaw::Tithi360 => Ok(YearLength::Tithi360),
        }
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VimshottariOptionsRaw {
    seed: VimshottariSeed,
    levels: u8,
    first_period_mode: FirstPeriodMode,
    year_length_override: genitura_core::serde_helpers::RequiredOption<YearLength>,
    cycles: u8,
}

#[cfg(feature = "serde")]
impl From<VimshottariOptions> for VimshottariOptionsRaw {
    fn from(options: VimshottariOptions) -> Self {
        Self {
            seed: options.seed,
            levels: options.levels,
            first_period_mode: options.first_period_mode,
            year_length_override: genitura_core::serde_helpers::RequiredOption(
                options.year_length_override,
            ),
            cycles: options.cycles,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<VimshottariOptionsRaw> for VimshottariOptions {
    type Error = Error;

    fn try_from(raw: VimshottariOptionsRaw) -> Result<Self, Self::Error> {
        validate_levels(raw.levels, 6)?;
        validate_cycles(raw.cycles)?;
        Ok(VimshottariOptions {
            seed: raw.seed,
            levels: raw.levels,
            first_period_mode: raw.first_period_mode,
            year_length_override: raw.year_length_override.0,
            cycles: raw.cycles,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct YoginiOptionsRaw {
    start_rule: YoginiStartRule,
    sankata_lords: SankataLords,
    levels: u8,
    year_length: YearLength,
    cycles: u8,
    first_period_mode: FirstPeriodMode,
}

#[cfg(feature = "serde")]
impl From<YoginiOptions> for YoginiOptionsRaw {
    fn from(options: YoginiOptions) -> Self {
        Self {
            start_rule: options.start_rule,
            sankata_lords: options.sankata_lords,
            levels: options.levels,
            year_length: options.year_length,
            cycles: options.cycles,
            first_period_mode: options.first_period_mode,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<YoginiOptionsRaw> for YoginiOptions {
    type Error = Error;

    fn try_from(raw: YoginiOptionsRaw) -> Result<Self, Self::Error> {
        validate_levels(raw.levels, 3)?;
        validate_cycles(raw.cycles)?;
        Ok(YoginiOptions {
            start_rule: raw.start_rule,
            sankata_lords: raw.sankata_lords,
            levels: raw.levels,
            year_length: raw.year_length,
            cycles: raw.cycles,
            first_period_mode: raw.first_period_mode,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CharaDashaOptionsRaw {
    scheme: CharaScheme,
    duration_rule: CharaDurationRule,
    dignity_adjustment: DignityAdjustment,
    co_lord_rule: CharaCoLordRule,
    antardasha_scheme: CharaAntardashaScheme,
    second_cycle_rule: SecondCycleRule,
    cycles: u8,
    levels: u8,
    year_length: YearLength,
}

#[cfg(feature = "serde")]
impl From<CharaDashaOptions> for CharaDashaOptionsRaw {
    fn from(options: CharaDashaOptions) -> Self {
        Self {
            scheme: options.scheme,
            duration_rule: options.duration_rule,
            dignity_adjustment: options.dignity_adjustment,
            co_lord_rule: options.co_lord_rule,
            antardasha_scheme: options.antardasha_scheme,
            second_cycle_rule: options.second_cycle_rule,
            cycles: options.cycles,
            levels: options.levels,
            year_length: options.year_length,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<CharaDashaOptionsRaw> for CharaDashaOptions {
    type Error = Error;

    fn try_from(raw: CharaDashaOptionsRaw) -> Result<Self, Self::Error> {
        validate_levels(raw.levels, 3)?;
        validate_cycles(raw.cycles)?;
        Ok(CharaDashaOptions {
            scheme: raw.scheme,
            duration_rule: raw.duration_rule,
            dignity_adjustment: raw.dignity_adjustment,
            co_lord_rule: raw.co_lord_rule,
            antardasha_scheme: raw.antardasha_scheme,
            second_cycle_rule: raw.second_cycle_rule,
            cycles: raw.cycles,
            levels: raw.levels,
            year_length: raw.year_length,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DashaPeriodRaw {
    lord: DashaLord,
    level: u8,
    start: JulianDate<Utc>,
    end: JulianDate<Utc>,
    fraction: f64,
    children: Vec<DashaPeriod>,
    co_lord: genitura_core::serde_helpers::RequiredOption<Graha>,
    co_lord_reason: genitura_core::serde_helpers::RequiredOption<CoLordReason>,
}

#[cfg(feature = "serde")]
fn invalid_dasha(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
fn validate_period_duration_tree(
    period: &DashaPeriod,
    original_duration_days: f64,
    clip_to_birth: bool,
    anchor_jd: f64,
) -> Result<(), Error> {
    if !original_duration_days.is_finite() || original_duration_days <= 0.0 {
        return Err(invalid_dasha(
            "dasha_tree.periods",
            "derived original duration is invalid",
        ));
    }
    let actual = period.duration_days();
    let unchanged = approx_eq(actual, original_duration_days);
    let clipped = clip_to_birth
        && actual <= original_duration_days + DAYS_TOLERANCE
        && (period.start.to_jd() - anchor_jd).abs() <= 1e-6;
    if !unchanged && !clipped {
        return Err(invalid_dasha(
            "dasha_tree.periods",
            "period duration does not match fraction and parent duration",
        ));
    }
    for child in &period.children {
        validate_period_duration_tree(
            child,
            original_duration_days * child.fraction,
            clip_to_birth,
            anchor_jd,
        )?;
    }
    Ok(())
}

#[cfg(feature = "serde")]
fn validate_period_shape(period: &DashaPeriod, max_levels: u8) -> Result<(), Error> {
    if period.level < max_levels {
        if period.children.is_empty() {
            return Err(invalid_dasha(
                "dasha_tree.periods",
                "non-terminal period must have children",
            ));
        }
    } else if !period.children.is_empty() {
        return Err(invalid_dasha(
            "dasha_tree.periods",
            "terminal period must not have children",
        ));
    }
    for child in &period.children {
        validate_period_shape(child, max_levels)?;
    }
    Ok(())
}

#[cfg(feature = "serde")]
fn validate_serde_period(period: &DashaPeriod) -> Result<(), Error> {
    if !validate_period_bounds(period, 6) {
        return Err(invalid_dasha(
            "dasha_period",
            "period bounds, level or fraction are invalid",
        ));
    }
    let duration = period.duration_days();
    if !duration.is_finite() || duration <= 0.0 {
        return Err(invalid_dasha("dasha_period", "period duration is invalid"));
    }
    let co_lord = period.co_lord;
    let co_lord_reason = period.co_lord_reason;
    if co_lord.is_some() != co_lord_reason.is_some() {
        return Err(invalid_dasha(
            "dasha_period.co_lord",
            "co-lord and reason must be set together",
        ));
    }
    let is_coruler_sign = matches!(period.lord, DashaLord::Sign(Sign::Scorpio | Sign::Aquarius));
    if co_lord.is_some() {
        if !(is_coruler_sign && period.level == 1) {
            return Err(invalid_dasha(
                "dasha_period.co_lord",
                "co-lord is only allowed for root Scorpio/Aquarius periods",
            ));
        }
    } else if is_coruler_sign && period.level == 1 {
        return Err(invalid_dasha(
            "dasha_period.co_lord",
            "root Scorpio/Aquarius period requires a co-lord",
        ));
    }
    for child in &period.children {
        if child.level != period.level + 1 {
            return Err(invalid_dasha(
                "dasha_period.children",
                "child level must follow parent level",
            ));
        }
    }
    if !children_cover_parent(period) {
        return Err(invalid_dasha(
            "dasha_period.children",
            "children do not cover parent period continuously",
        ));
    }
    Ok(())
}

#[cfg(feature = "serde")]
impl From<DashaPeriod> for DashaPeriodRaw {
    fn from(period: DashaPeriod) -> Self {
        Self {
            lord: period.lord,
            level: period.level,
            start: period.start,
            end: period.end,
            fraction: period.fraction,
            children: period.children,
            co_lord: genitura_core::serde_helpers::RequiredOption(period.co_lord),
            co_lord_reason: genitura_core::serde_helpers::RequiredOption(period.co_lord_reason),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DashaPeriodRaw> for DashaPeriod {
    type Error = Error;

    fn try_from(raw: DashaPeriodRaw) -> Result<Self, Self::Error> {
        if raw.level == 0 || raw.level > 6 {
            return Err(invalid_dasha("dasha_period", "level must be in 1..=6"));
        }
        if raw.start >= raw.end {
            return Err(invalid_dasha("dasha_period", "start must be before end"));
        }
        if !raw.fraction.is_finite() || raw.fraction <= 0.0 || raw.fraction > 1.0 {
            return Err(invalid_dasha(
                "dasha_period.fraction",
                "fraction must be in (0, 1]",
            ));
        }
        let period = DashaPeriod {
            lord: raw.lord,
            level: raw.level,
            start: raw.start,
            end: raw.end,
            fraction: raw.fraction,
            children: raw.children,
            co_lord: raw.co_lord.0,
            co_lord_reason: raw.co_lord_reason.0,
        };
        validate_serde_period(&period)?;
        Ok(period)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DashaChecksRaw {
    period_count: usize,
    root_count: usize,
    levels: u8,
    continuous: bool,
    children_sum_ok: bool,
    bounds_valid: bool,
    root_span_ok: bool,
    root_total_days: f64,
    nominal_root_days: f64,
    clip_prebirth_days: f64,
    valid: bool,
}

#[cfg(feature = "serde")]
impl From<DashaChecks> for DashaChecksRaw {
    fn from(checks: DashaChecks) -> Self {
        Self {
            period_count: checks.period_count,
            root_count: checks.root_count,
            levels: checks.levels,
            continuous: checks.continuous,
            children_sum_ok: checks.children_sum_ok,
            bounds_valid: checks.bounds_valid,
            root_span_ok: checks.root_span_ok,
            root_total_days: checks.root_total_days,
            nominal_root_days: checks.nominal_root_days,
            clip_prebirth_days: checks.clip_prebirth_days,
            valid: checks.valid,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DashaChecksRaw> for DashaChecks {
    type Error = Error;

    fn try_from(raw: DashaChecksRaw) -> Result<Self, Self::Error> {
        if raw.levels == 0 || raw.levels > 6 {
            return Err(invalid_dasha("dasha_checks", "levels must be in 1..=6"));
        }
        if raw.period_count == 0 || raw.root_count == 0 || raw.root_count > raw.period_count {
            return Err(invalid_dasha("dasha_checks", "period counts are invalid"));
        }
        if !raw.root_total_days.is_finite()
            || raw.root_total_days <= 0.0
            || !raw.nominal_root_days.is_finite()
            || raw.nominal_root_days <= 0.0
            || !raw.clip_prebirth_days.is_finite()
            || raw.clip_prebirth_days < 0.0
        {
            return Err(invalid_dasha("dasha_checks", "day totals are invalid"));
        }
        if !raw.continuous
            || !raw.children_sum_ok
            || !raw.bounds_valid
            || !raw.root_span_ok
            || !raw.valid
        {
            return Err(invalid_dasha(
                "dasha_checks",
                "checks must describe a valid tree",
            ));
        }
        if raw.root_total_days > raw.nominal_root_days + DAYS_TOLERANCE {
            return Err(invalid_dasha(
                "dasha_checks",
                "root total exceeds nominal duration",
            ));
        }
        let expected_clip = (raw.nominal_root_days - raw.root_total_days).max(0.0);
        if !approx_eq(raw.clip_prebirth_days, expected_clip) {
            return Err(invalid_dasha(
                "dasha_checks",
                "clip_prebirth_days does not match totals",
            ));
        }
        Ok(DashaChecks {
            period_count: raw.period_count,
            root_count: raw.root_count,
            levels: raw.levels,
            continuous: raw.continuous,
            children_sum_ok: raw.children_sum_ok,
            bounds_valid: raw.bounds_valid,
            root_span_ok: raw.root_span_ok,
            root_total_days: raw.root_total_days,
            nominal_root_days: raw.nominal_root_days,
            clip_prebirth_days: raw.clip_prebirth_days,
            valid: raw.valid,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DashaTreeRaw {
    schema_version: u32,
    system: DashaSystem,
    seed: DashaSeed,
    options: DashaOptions,
    year_length: YearLength,
    year_days: f64,
    anchor: JulianDate<Utc>,
    levels: u8,
    roots: Vec<DashaPeriod>,
    clip_to_birth: bool,
    checks: DashaChecks,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cycle_durations_days: Option<Vec<f64>>,
}

#[cfg(feature = "serde")]
impl From<DashaTree> for DashaTreeRaw {
    fn from(tree: DashaTree) -> Self {
        Self {
            schema_version: DASHA_TREE_SCHEMA_VERSION,
            system: tree.system,
            seed: tree.seed,
            options: tree.options,
            year_length: tree.year_length,
            year_days: tree.year_days,
            anchor: tree.anchor,
            levels: tree.levels,
            roots: tree.roots,
            clip_to_birth: tree.clip_to_birth,
            checks: tree.checks,
            cycle_durations_days: tree.cycle_durations_days,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DashaTreeRaw> for DashaTree {
    type Error = Error;

    fn try_from(raw: DashaTreeRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != DASHA_TREE_SCHEMA_VERSION {
            return Err(invalid_dasha("dasha_tree", "unsupported schema_version"));
        }
        match (raw.system, raw.seed) {
            (DashaSystem::Vimshottari, DashaSeed::Vimshottari { .. })
            | (DashaSystem::Yogini, DashaSeed::Yogini { .. })
            | (DashaSystem::Chara, DashaSeed::Chara { .. }) => {}
            _ => {
                return Err(invalid_dasha("dasha_tree", "system and seed do not match"));
            }
        }
        let expected_max_levels = match raw.system {
            DashaSystem::Vimshottari => 6,
            DashaSystem::Yogini | DashaSystem::Chara => 3,
        };
        validate_levels(raw.levels, expected_max_levels)?;
        if raw.options.year_length != raw.year_length {
            return Err(invalid_dasha(
                "dasha_tree.options",
                "options year length does not match tree year length",
            ));
        }
        let cycles = match raw.system {
            DashaSystem::Vimshottari => {
                if raw.options.vimshottari.levels != raw.levels {
                    return Err(invalid_dasha(
                        "dasha_tree.options",
                        "vimshottari levels do not match tree levels",
                    ));
                }
                if let Some(override_length) = raw.options.vimshottari.year_length_override {
                    if override_length != raw.year_length {
                        return Err(invalid_dasha(
                            "dasha_tree.options",
                            "vimshottari year override does not match tree year length",
                        ));
                    }
                }
                let clipped =
                    raw.options.vimshottari.first_period_mode == FirstPeriodMode::ClipAtBirth;
                if clipped != raw.clip_to_birth {
                    return Err(invalid_dasha(
                        "dasha_tree.clip_to_birth",
                        "clip_to_birth does not match vimshottari options",
                    ));
                }
                raw.options.vimshottari.cycles
            }
            DashaSystem::Yogini => {
                if raw.options.yogini.levels != raw.levels
                    || raw.options.yogini.year_length != raw.year_length
                {
                    return Err(invalid_dasha(
                        "dasha_tree.options",
                        "yogini options do not match tree",
                    ));
                }
                let clipped = raw.options.yogini.first_period_mode == FirstPeriodMode::ClipAtBirth;
                if clipped != raw.clip_to_birth {
                    return Err(invalid_dasha(
                        "dasha_tree.clip_to_birth",
                        "clip_to_birth does not match yogini options",
                    ));
                }
                raw.options.yogini.cycles
            }
            DashaSystem::Chara => {
                if raw.options.chara.levels != raw.levels
                    || raw.options.chara.year_length != raw.year_length
                {
                    return Err(invalid_dasha(
                        "dasha_tree.options",
                        "chara options do not match tree",
                    ));
                }
                if raw.clip_to_birth {
                    return Err(invalid_dasha(
                        "dasha_tree.clip_to_birth",
                        "chara dasha does not support clip_to_birth",
                    ));
                }
                raw.options.chara.cycles
            }
        };
        let is_fixed = matches!(raw.year_length, YearLength::FixedDays(_));
        if is_fixed {
            let expected_year_days = raw.year_length.days()?;
            if !raw.year_days.is_finite()
                || raw.year_days <= 0.0
                || (raw.year_days - expected_year_days).abs() > 1e-9
            {
                return Err(invalid_dasha(
                    "dasha_tree.year_days",
                    "year_days does not match year_length",
                ));
            }
            if raw.cycle_durations_days.is_some() {
                return Err(invalid_dasha(
                    "dasha_tree.cycle_durations_days",
                    "fixed year tree must not carry cycle_durations_days",
                ));
            }
        } else {
            if !raw.year_days.is_finite() || raw.year_days <= 0.0 {
                return Err(invalid_dasha(
                    "dasha_tree.year_days",
                    "average year_days must be finite and positive",
                ));
            }
            let valid_cycle_durations = matches!(
                &raw.cycle_durations_days,
                Some(values)
                    if values.len() == usize::from(cycles)
                        && values.iter().all(|value| value.is_finite() && *value > 0.0)
            );
            if !valid_cycle_durations {
                return Err(invalid_dasha(
                    "dasha_tree.cycle_durations_days",
                    "variable year tree requires positive cycle durations per cycle",
                ));
            }
            let total_years = match raw.system {
                DashaSystem::Vimshottari => f64::from(VIMSHOTTARI_TOTAL_YEARS),
                DashaSystem::Yogini => f64::from(YOGINI_TOTAL_YEARS),
                DashaSystem::Chara => 0.0,
            };
            if total_years > 0.0 {
                let nominal_span: f64 = raw
                    .cycle_durations_days
                    .as_ref()
                    .expect("validated above")
                    .iter()
                    .sum();
                let expected_average = nominal_span / (f64::from(cycles) * total_years);
                if (raw.year_days - expected_average).abs() > 1e-9 {
                    return Err(invalid_dasha(
                        "dasha_tree.year_days",
                        "average year_days does not match cycle durations",
                    ));
                }
            }
        }
        if raw.roots.is_empty() {
            return Err(invalid_dasha("dasha_tree.roots", "tree has no roots"));
        }
        let periods_per_cycle: usize = match raw.system {
            DashaSystem::Vimshottari => 9,
            DashaSystem::Yogini => {
                if raw.options.yogini.sankata_lords == SankataLords::RahuFirstHalfKetuSecond {
                    9
                } else {
                    8
                }
            }
            DashaSystem::Chara => 12,
        };
        let expected_roots = usize::from(cycles) * periods_per_cycle;
        if raw.roots.len() != expected_roots {
            return Err(invalid_dasha(
                "dasha_tree.roots",
                "root count does not match cycles",
            ));
        }
        if raw.system == DashaSystem::Yogini {
            let split = raw.options.yogini.sankata_lords == SankataLords::RahuFirstHalfKetuSecond;
            for group_index in 0..usize::from(cycles) {
                let start = group_index * periods_per_cycle;
                let group = &raw.roots[start..start + periods_per_cycle];
                if split {
                    let rahu_index = group
                        .iter()
                        .position(|root| root.lord == DashaLord::Graha(Graha::Rahu));
                    let ketu_index = group
                        .iter()
                        .position(|root| root.lord == DashaLord::Graha(Graha::Ketu));
                    let has_sankata_yogini = group
                        .iter()
                        .any(|root| root.lord == DashaLord::Yogini(Yogini::Sankata));
                    if has_sankata_yogini
                        || rahu_index.is_none()
                        || ketu_index != rahu_index.map(|index| index + 1)
                    {
                        return Err(invalid_dasha(
                            "dasha_tree.roots",
                            "split Sankata requires consecutive Rahu and Ketu root halves",
                        ));
                    }
                } else {
                    let has_graha_root = group
                        .iter()
                        .any(|root| matches!(root.lord, DashaLord::Graha(_)));
                    let sankata_count = group
                        .iter()
                        .filter(|root| root.lord == DashaLord::Yogini(Yogini::Sankata))
                        .count();
                    if has_graha_root || sankata_count != 1 {
                        return Err(invalid_dasha(
                            "dasha_tree.roots",
                            "Yogini tree without split must contain one Sankata root per cycle",
                        ));
                    }
                }
            }
        }
        if let DashaSeed::Chara { lagna_sign } = raw.seed {
            if raw.roots[0].lord() != DashaLord::Sign(lagna_sign) {
                return Err(invalid_dasha(
                    "dasha_tree.seed",
                    "first Chara root does not match seed lagna sign",
                ));
            }
        }
        for root in &raw.roots {
            if root.level != 1 {
                return Err(invalid_dasha("dasha_tree.roots", "root level must be 1"));
            }
            validate_serde_period(root)?;
            validate_period_shape(root, raw.levels)?;
        }
        let root_total_days: f64 = raw.roots.iter().map(DashaPeriod::duration_days).sum();
        let nominal_root_days = if is_fixed {
            match raw.system {
                DashaSystem::Vimshottari => {
                    f64::from(cycles) * f64::from(VIMSHOTTARI_TOTAL_YEARS) * raw.year_days
                }
                DashaSystem::Yogini => {
                    f64::from(cycles) * f64::from(YOGINI_TOTAL_YEARS) * raw.year_days
                }
                DashaSystem::Chara => root_total_days,
            }
        } else {
            raw.cycle_durations_days
                .as_ref()
                .expect("validated above")
                .iter()
                .sum()
        };
        let continuous = siblings_continuous(&raw.roots);
        let children_sum_ok = raw.roots.iter().all(children_cover_parent);
        let bounds_valid = raw
            .roots
            .iter()
            .all(|root| root.level == 1 && validate_period_bounds(root, raw.levels));
        let root_span_ok = if raw.clip_to_birth {
            root_total_days > 0.0 && root_total_days <= nominal_root_days + DAYS_TOLERANCE
        } else {
            approx_eq(root_total_days, nominal_root_days)
        };
        let valid = continuous && children_sum_ok && bounds_valid && root_span_ok;
        let anchor_jd = raw.anchor.to_jd();
        for group_index in 0..usize::from(cycles) {
            let start = group_index * periods_per_cycle;
            let group = &raw.roots[start..start + periods_per_cycle];
            let group_total: f64 = group.iter().map(DashaPeriod::duration_days).sum();
            let group_fraction: f64 = group.iter().map(DashaPeriod::fraction).sum();
            if !approx_eq(group_fraction, 1.0) || group_total <= 0.0 {
                return Err(invalid_dasha(
                    "dasha_tree.roots",
                    "cycle fractions or duration are invalid",
                ));
            }
            let cycle_days = if raw.system == DashaSystem::Chara {
                group_total
            } else if is_fixed {
                match raw.system {
                    DashaSystem::Vimshottari => f64::from(VIMSHOTTARI_TOTAL_YEARS) * raw.year_days,
                    DashaSystem::Yogini => f64::from(YOGINI_TOTAL_YEARS) * raw.year_days,
                    DashaSystem::Chara => group_total,
                }
            } else {
                raw.cycle_durations_days.as_ref().expect("validated above")[group_index]
            };
            for period in group {
                validate_period_duration_tree(
                    period,
                    cycle_days * period.fraction,
                    raw.clip_to_birth,
                    anchor_jd,
                )?;
            }
        }
        if raw.clip_to_birth && (raw.roots[0].start.to_jd() - anchor_jd).abs() > 1e-6 {
            return Err(invalid_dasha(
                "dasha_tree.roots",
                "clipped first root must start at anchor",
            ));
        }
        let expected_checks = DashaChecks {
            period_count: count_periods(&raw.roots),
            root_count: raw.roots.len(),
            levels: raw.levels,
            continuous,
            children_sum_ok,
            bounds_valid,
            root_span_ok,
            root_total_days,
            nominal_root_days,
            clip_prebirth_days: (nominal_root_days - root_total_days).max(0.0),
            valid,
        };
        let checks = raw.checks;
        if !valid
            || checks.levels != expected_checks.levels
            || checks.period_count != expected_checks.period_count
            || checks.root_count != expected_checks.root_count
            || checks.continuous != expected_checks.continuous
            || checks.children_sum_ok != expected_checks.children_sum_ok
            || checks.bounds_valid != expected_checks.bounds_valid
            || checks.root_span_ok != expected_checks.root_span_ok
            || checks.valid != expected_checks.valid
            || !approx_eq(checks.root_total_days, expected_checks.root_total_days)
            || !approx_eq(checks.nominal_root_days, expected_checks.nominal_root_days)
            || !approx_eq(
                checks.clip_prebirth_days,
                expected_checks.clip_prebirth_days,
            )
        {
            return Err(invalid_dasha(
                "dasha_tree.checks",
                "stored checks do not match tree invariants",
            ));
        }
        Ok(DashaTree {
            system: raw.system,
            seed: raw.seed,
            options: raw.options,
            year_length: raw.year_length,
            year_days: raw.year_days,
            anchor: raw.anchor,
            levels: raw.levels,
            roots: raw.roots,
            clip_to_birth: raw.clip_to_birth,
            checks,
            cycle_durations_days: raw.cycle_durations_days,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_length_default_and_rejections() {
        assert_eq!(YearLength::default(), YearLength::FixedDays(365.25));
        assert_eq!(YearLength::default().days().unwrap(), 365.25);
        assert_eq!(YearLength::FixedDays(360.0).days().unwrap(), 360.0);
        assert!(YearLength::FixedDays(0.0).days().is_err());
        assert!(YearLength::FixedDays(f64::NAN).days().is_err());
        assert!(!YearLength::Tithi360.is_supported());
        assert!(YearLength::Tithi360.days().is_err());
    }

    #[test]
    fn savya_groups_follow_bphs_table() {
        for sign in [
            Sign::Aries,
            Sign::Taurus,
            Sign::Gemini,
            Sign::Libra,
            Sign::Scorpio,
            Sign::Sagittarius,
        ] {
            assert!(is_savya(sign), "{sign:?}");
        }
        for sign in [
            Sign::Cancer,
            Sign::Leo,
            Sign::Virgo,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ] {
            assert!(!is_savya(sign), "{sign:?}");
        }
    }

    #[test]
    fn yogini_start_examples() {
        assert_eq!(
            yogini_start_index(Nakshatra::Mrigashira, YoginiStartRule::AddThreeModEight),
            7
        );
        assert_eq!(
            yogini_start_index(Nakshatra::Ashvini, YoginiStartRule::AddThreeModEight),
            3
        );
        assert_eq!(
            yogini_start_index(Nakshatra::Punarvasu, YoginiStartRule::AddThreeModEight),
            1
        );
    }
}

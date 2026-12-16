//! Предупреждения о снижении точности и явных fallback.

use std::fmt;

use crate::error::HouseUndefinedReason;
use crate::houses::HouseSystem;

/// Источник значения ΔT (`TT − UT1`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeltaTSource {
    /// Наблюдённые данные EOP (IERS).
    ObservedEop,
    /// Историческая таблица или кусочная модель.
    HistoricalTable,
    /// Прогнозная полиномиальная модель вне таблицы наблюдений.
    PolynomialModel,
}

/// Предупреждение, возвращаемое как данные.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Warning {
    /// ΔT получена из прогнозной/модельной оценки, а не из наблюдений.
    EstimatedDeltaT {
        /// Значение ΔT в секундах.
        seconds: f64,
        /// Оценка неопределённости ΔT в секундах.
        uncertainty_seconds: f64,
        /// Источник значения.
        source: DeltaTSource,
    },
    /// Гражданское время до 1972 года трактовано как UT1 + ΔT.
    Pre1972CivilTimeApproximation {
        /// Год локальной гражданской даты.
        year: i32,
    },
    /// Запрошенная система домов заменена явно разрешённым fallback.
    HouseFallback {
        /// Запрошенная система.
        requested: HouseSystem,
        /// Фактически использованная система.
        used: HouseSystem,
        /// Причина замены.
        reason: HouseUndefinedReason,
    },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EstimatedDeltaT {
                seconds,
                uncertainty_seconds,
                source,
            } => write!(
                f,
                "estimated Delta-T: {seconds} s ± {uncertainty_seconds} s ({source:?})"
            ),
            Self::Pre1972CivilTimeApproximation { year } => write!(
                f,
                "civil time before 1972 approximated via UT1 + Delta-T (year {year})"
            ),
            Self::HouseFallback {
                requested,
                used,
                reason,
            } => write!(
                f,
                "house system fallback: requested {requested}, used {used} ({reason})"
            ),
        }
    }
}

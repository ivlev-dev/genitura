//! Предупреждения о снижении точности и явных fallback.

use std::fmt;

use crate::error::HouseUndefinedReason;
#[cfg(feature = "serde")]
use crate::error::{Error, InputError};
use crate::houses::HouseSystem;

/// Источник значения ΔT (`TT − UT1`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "WarningRaw", into = "WarningRaw"))]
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

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum WarningRaw {
    EstimatedDeltaT {
        seconds: f64,
        uncertainty_seconds: f64,
        source: DeltaTSource,
    },
    Pre1972CivilTimeApproximation {
        year: i32,
    },
    HouseFallback {
        requested: HouseSystem,
        used: HouseSystem,
        reason: HouseUndefinedReason,
    },
}

#[cfg(feature = "serde")]
impl From<Warning> for WarningRaw {
    fn from(warning: Warning) -> Self {
        match warning {
            Warning::EstimatedDeltaT {
                seconds,
                uncertainty_seconds,
                source,
            } => Self::EstimatedDeltaT {
                seconds,
                uncertainty_seconds,
                source,
            },
            Warning::Pre1972CivilTimeApproximation { year } => {
                Self::Pre1972CivilTimeApproximation { year }
            }
            Warning::HouseFallback {
                requested,
                used,
                reason,
            } => Self::HouseFallback {
                requested,
                used,
                reason,
            },
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<WarningRaw> for Warning {
    type Error = Error;

    fn try_from(raw: WarningRaw) -> Result<Self, Self::Error> {
        match raw {
            WarningRaw::EstimatedDeltaT {
                seconds,
                uncertainty_seconds,
                source,
            } => {
                if !seconds.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "warning.delta_t.seconds",
                    }));
                }
                if !uncertainty_seconds.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "warning.delta_t.uncertainty_seconds",
                    }));
                }
                if uncertainty_seconds < 0.0 {
                    return Err(Error::Input(InputError::OutOfRange {
                        field: "warning.delta_t.uncertainty_seconds",
                    }));
                }
                Ok(Warning::EstimatedDeltaT {
                    seconds: if seconds == 0.0 { 0.0 } else { seconds },
                    uncertainty_seconds: if uncertainty_seconds == 0.0 {
                        0.0
                    } else {
                        uncertainty_seconds
                    },
                    source,
                })
            }
            WarningRaw::Pre1972CivilTimeApproximation { year } => {
                if !(-9999..=9999).contains(&year) || year >= 1972 {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "warning.year",
                        message: "must be a valid pre-1972 year",
                    }));
                }
                Ok(Warning::Pre1972CivilTimeApproximation { year })
            }
            WarningRaw::HouseFallback {
                requested,
                used,
                reason,
            } => {
                if requested == used {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "warning.house_fallback",
                        message: "requested and used systems must differ",
                    }));
                }
                Ok(Warning::HouseFallback {
                    requested,
                    used,
                    reason,
                })
            }
        }
    }
}

//! Величина ΔT (`TT − UT1`) с источником и оценкой неопределённости.

use genitura_core::{DeltaTSource, Error, InputError, Warning};

/// Значение ΔT = TT − UT1 в секундах.
///
/// Поля приватны (инвариант: `seconds` конечно, `uncertainty_seconds` конечно
/// и неотрицательно). Конструктор [`DeltaT::new`] валидирует значения.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "DeltaTRaw", into = "DeltaTRaw"))]
pub struct DeltaT {
    seconds: f64,
    uncertainty_seconds: f64,
    source: DeltaTSource,
}

impl DeltaT {
    /// Создаёт значение ΔT, проверяя конечность и неотрицательность
    /// неопределённости.
    pub fn new(
        seconds: f64,
        uncertainty_seconds: f64,
        source: DeltaTSource,
    ) -> Result<Self, Error> {
        if !seconds.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "delta_t.seconds",
            }));
        }
        if !uncertainty_seconds.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "delta_t.uncertainty_seconds",
            }));
        }
        if uncertainty_seconds < 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "delta_t.uncertainty_seconds",
            }));
        }
        Ok(Self {
            seconds: clear_negative_zero(seconds),
            uncertainty_seconds: clear_negative_zero(uncertainty_seconds),
            source,
        })
    }

    /// Значение ΔT в секундах.
    pub fn seconds(self) -> f64 {
        self.seconds
    }

    /// Оценка неопределённости ΔT в секундах.
    pub fn uncertainty_seconds(self) -> f64 {
        self.uncertainty_seconds
    }

    /// Источник значения.
    pub fn source(self) -> DeltaTSource {
        self.source
    }

    /// Временные предупреждения, связанные с этим значением ΔT.
    ///
    /// Для [`DeltaTSource::PolynomialModel`] возвращается
    /// [`Warning::EstimatedDeltaT`]; для табличных/наблюдённых значений
    /// список пуст. `Pre1972CivilTimeApproximation` относится к способу
    /// разрешения гражданского времени и добавляется в `Moment`.
    pub fn warnings(self) -> Vec<Warning> {
        let mut warnings = Vec::new();
        if self.source == DeltaTSource::PolynomialModel {
            warnings.push(Warning::EstimatedDeltaT {
                seconds: self.seconds,
                uncertainty_seconds: self.uncertainty_seconds,
                source: self.source,
            });
        }
        warnings
    }
}

fn clear_negative_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DeltaTRaw {
    seconds: f64,
    uncertainty_seconds: f64,
    source: DeltaTSource,
}

#[cfg(feature = "serde")]
impl From<DeltaT> for DeltaTRaw {
    fn from(value: DeltaT) -> Self {
        Self {
            seconds: value.seconds,
            uncertainty_seconds: value.uncertainty_seconds,
            source: value.source,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DeltaTRaw> for DeltaT {
    type Error = Error;

    fn try_from(raw: DeltaTRaw) -> Result<Self, Self::Error> {
        DeltaT::new(raw.seconds, raw.uncertainty_seconds, raw.source)
    }
}

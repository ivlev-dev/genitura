//! Политики разрешения неоднозначного локального времени (fold/gap).

/// Выбор для неоднозначного времени (fold — повторяющийся час при переводе
/// часов назад).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FoldChoice {
    /// Ошибка [`genitura_core::TimeError::AmbiguousLocalTime`] (по умолчанию).
    Reject,
    /// Более раннее повторение (до перевода часов назад).
    Earlier,
    /// Более позднее повторение (после перевода часов назад).
    Later,
}

/// Выбор для несуществующего времени (gap — пропущенный час при переводе
/// часов вперёд).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GapChoice {
    /// Ошибка [`genitura_core::TimeError::NonExistentLocalTime`] (по умолчанию).
    Reject,
    /// Сдвиг вперёд на длину разрыва (семантика Temporal `compatible`):
    /// например, 02:30 в часовом разрыве на 1 час → 03:30 с новым смещением.
    ShiftForward,
}

/// Независимые политики для fold и gap.
///
/// По умолчанию обе оси — `Reject`. Политики независимы: выбор для fold не
/// меняет политику gap и наоборот.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "AmbiguityPolicyRaw", into = "AmbiguityPolicyRaw")
)]
pub struct AmbiguityPolicy {
    fold: FoldChoice,
    gap: GapChoice,
}

impl Default for AmbiguityPolicy {
    fn default() -> Self {
        Self {
            fold: FoldChoice::Reject,
            gap: GapChoice::Reject,
        }
    }
}

impl AmbiguityPolicy {
    /// Политика по умолчанию (`Reject`/`Reject`).
    pub const fn new() -> Self {
        Self {
            fold: FoldChoice::Reject,
            gap: GapChoice::Reject,
        }
    }

    /// Задаёт политику для fold, не изменяя политику gap.
    pub const fn on_fold(mut self, choice: FoldChoice) -> Self {
        self.fold = choice;
        self
    }

    /// Задаёт политику для gap, не изменяя политику fold.
    pub const fn on_gap(mut self, choice: GapChoice) -> Self {
        self.gap = choice;
        self
    }

    /// Текущая политика для fold.
    pub const fn fold_choice(self) -> FoldChoice {
        self.fold
    }

    /// Текущая политика для gap.
    pub const fn gap_choice(self) -> GapChoice {
        self.gap
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AmbiguityPolicyRaw {
    fold: FoldChoice,
    gap: GapChoice,
}

#[cfg(feature = "serde")]
impl From<AmbiguityPolicy> for AmbiguityPolicyRaw {
    fn from(policy: AmbiguityPolicy) -> Self {
        Self {
            fold: policy.fold,
            gap: policy.gap,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AmbiguityPolicyRaw> for AmbiguityPolicy {
    type Error = genitura_core::Error;

    fn try_from(raw: AmbiguityPolicyRaw) -> Result<Self, Self::Error> {
        Ok(AmbiguityPolicy::new().on_fold(raw.fold).on_gap(raw.gap))
    }
}

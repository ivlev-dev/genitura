//! Результат расчёта с диагностическими предупреждениями.

use genitura_core::Warning;

/// Значение результата вместе с предупреждениями (ADR-0001 §4.1).
///
/// Порядок предупреждений детерминирован; библиотека не логирует их
/// самостоятельно.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct WithWarnings<T> {
    /// Основной результат расчёта.
    pub value: T,
    /// Предупреждения о снижении точности/валидности.
    pub warnings: Vec<Warning>,
}

impl<T> WithWarnings<T> {
    /// Создаёт результат с предупреждениями.
    pub fn new(value: T, warnings: Vec<Warning>) -> Self {
        Self { value, warnings }
    }

    /// Разбирает результат на значение и предупреждения.
    pub fn into_parts(self) -> (T, Vec<Warning>) {
        (self.value, self.warnings)
    }
}

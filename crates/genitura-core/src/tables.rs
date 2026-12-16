//! Классические планеты, деканы и термины.

use crate::error::{Error, InputError};
use crate::units::Sign;

/// Классическая планета-управитель декана или термина.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClassicalPlanet {
    /// Солнце.
    Sun,
    /// Луна.
    Moon,
    /// Меркурий.
    Mercury,
    /// Венера.
    Venus,
    /// Марс.
    Mars,
    /// Юпитер.
    Jupiter,
    /// Сатурн.
    Saturn,
}

/// Декан (дребезг знака по 10°, халдейский порядок управителей).
///
/// Инвариант: `index ∈ 1..=3`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decan {
    sign: Sign,
    index: u8,
    ruler: ClassicalPlanet,
}

impl Decan {
    /// Создаёт декан, проверяя номер `1..=3`.
    pub fn new(sign: Sign, index: u8, ruler: ClassicalPlanet) -> Result<Self, Error> {
        if !(1..=3).contains(&index) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "decan_index",
            }));
        }
        Ok(Self { sign, index, ruler })
    }

    /// Знак зодиака.
    pub fn sign(self) -> Sign {
        self.sign
    }

    /// Номер декана внутри знака в `1..=3`.
    pub fn index(self) -> u8 {
        self.index
    }

    /// Управитель декана.
    pub fn ruler(self) -> ClassicalPlanet {
        self.ruler
    }
}

/// Схема терминов (пределов).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TermsScheme {
    /// Египетские термины.
    Egyptian,
    /// Птолемеевы термины.
    Ptolemaic,
}

/// Терм (предел) внутри знака.
///
/// Инварианты: `0 <= start_degree < end_degree <= 30`; значения конечны;
/// на точной границе действует следующая терма.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    sign: Sign,
    start_degree: f64,
    end_degree: f64,
    ruler: ClassicalPlanet,
}

impl Term {
    /// Создаёт терму, проверяя конечность и диапазон `[0, 30]`.
    pub fn new(
        sign: Sign,
        start_degree: f64,
        end_degree: f64,
        ruler: ClassicalPlanet,
    ) -> Result<Self, Error> {
        if !start_degree.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "term_start_degree",
            }));
        }
        if !end_degree.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "term_end_degree",
            }));
        }
        if !(0.0..=30.0).contains(&start_degree) || !(0.0..=30.0).contains(&end_degree) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "term_degrees",
            }));
        }
        if start_degree >= end_degree {
            return Err(Error::Input(InputError::OutOfRange {
                field: "term_degrees",
            }));
        }
        Ok(Self {
            sign,
            start_degree: if start_degree == 0.0 {
                0.0
            } else {
                start_degree
            },
            end_degree,
            ruler,
        })
    }

    /// Знак зодиака.
    pub fn sign(self) -> Sign {
        self.sign
    }

    /// Начало термы в градусах внутри знака.
    pub fn start_degree(self) -> f64 {
        self.start_degree
    }

    /// Конец термы в градусах внутри знака.
    pub fn end_degree(self) -> f64 {
        self.end_degree
    }

    /// Управитель термы.
    pub fn ruler(self) -> ClassicalPlanet {
        self.ruler
    }
}

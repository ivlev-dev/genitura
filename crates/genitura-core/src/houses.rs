//! Системы домов, номера домов и результат разбиения эклиптики на дома.

use std::fmt;

use crate::error::{Error, HouseError, HouseUndefinedReason, InputError};
use crate::units::{EclipticLongitude, normalize_degrees_360};

const BOUNDARY_SUM_TOLERANCE_DEG: f64 = 1e-9;

/// Система домов.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HouseSystem {
    /// Знаковые дома (Whole Sign).
    WholeSign,
    /// Равные дома от Асцендента.
    EqualAsc,
    /// Равные дома от MC.
    EqualMc,
    /// Порфирий.
    Porphyry,
    /// Алькабитиус.
    Alcabitius,
    /// Плацидус.
    Placidus,
    /// Кох.
    Koch,
    /// Региомонтан.
    Regiomontanus,
    /// Кампанус.
    Campanus,
    /// Шрипати (первичны мадхья, границы — середины между мадхья).
    Sripati,
}

impl fmt::Display for HouseSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WholeSign => f.write_str("WholeSign"),
            Self::EqualAsc => f.write_str("EqualAsc"),
            Self::EqualMc => f.write_str("EqualMc"),
            Self::Porphyry => f.write_str("Porphyry"),
            Self::Alcabitius => f.write_str("Alcabitius"),
            Self::Placidus => f.write_str("Placidus"),
            Self::Koch => f.write_str("Koch"),
            Self::Regiomontanus => f.write_str("Regiomontanus"),
            Self::Campanus => f.write_str("Campanus"),
            Self::Sripati => f.write_str("Sripati"),
        }
    }
}

/// Политика при неопределённости запрошенной системы домов.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HouseFallback {
    /// Вернуть ошибку (по умолчанию).
    Error,
    /// Явно перейти на Porphyry с предупреждением.
    Porphyry,
    /// Явно перейти на WholeSign с предупреждением.
    WholeSign,
}

/// Опции расчёта домов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct HouseOptions {
    /// Запрошенная система домов.
    pub system: HouseSystem,
    /// Политика fallback.
    pub fallback: HouseFallback,
}

impl HouseOptions {
    /// Создаёт опции для системы с политикой `HouseFallback::Error`.
    pub fn new(system: HouseSystem) -> Self {
        Self {
            system,
            fallback: HouseFallback::Error,
        }
    }
}

impl Default for HouseOptions {
    fn default() -> Self {
        Self::new(HouseSystem::Placidus)
    }
}

/// Номер дома в `1..=12`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8", into = "u8"))]
pub struct HouseNumber(u8);

impl HouseNumber {
    /// Создаёт номер дома; допустимы только значения `1..=12`.
    pub fn new(number: u8) -> Result<Self, Error> {
        if !(1..=12).contains(&number) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "house_number",
            }));
        }
        Ok(Self(number))
    }

    /// Возвращает номер дома в `1..=12`.
    pub fn get(self) -> u8 {
        self.0
    }
}

/// Границы и мадхья 12 домов в выбранном зодиаке.
///
/// `boundaries[i]` — начало дома `i + 1`; дом `i + 1` — полуоткрытая дуга
/// `[boundaries[i], boundaries[i + 1])` по направлению знаков. `madhyas[i]` —
/// середина дома `i + 1`, строго внутри его дуги.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "HousesRaw", into = "HousesRaw"))]
pub struct Houses {
    system: HouseSystem,
    boundaries: [EclipticLongitude; 12],
    madhyas: [EclipticLongitude; 12],
}

impl Houses {
    /// Создаёт дома, проверяя все инварианты раздела 3.5 ADR.
    pub fn new(
        system: HouseSystem,
        boundaries: [EclipticLongitude; 12],
        madhyas: [EclipticLongitude; 12],
    ) -> Result<Self, Error> {
        let mut total_span = 0.0;
        for index in 0..12 {
            let next = (index + 1) % 12;
            let start = boundaries[index].degrees();
            let span = normalize_degrees_360(boundaries[next].degrees() - start);
            if !(span > 0.0 && span < 360.0) {
                return Err(Error::House(HouseError::DegenerateGeometry {
                    system,
                    reason: HouseUndefinedReason::NonMonotonicBoundaries,
                }));
            }
            let offset = normalize_degrees_360(madhyas[index].degrees() - start);
            if !(offset > 0.0 && offset < span) {
                return Err(Error::House(HouseError::DegenerateGeometry {
                    system,
                    reason: HouseUndefinedReason::NoSolution,
                }));
            }
            total_span += span;
        }
        if (total_span - 360.0).abs() > BOUNDARY_SUM_TOLERANCE_DEG {
            return Err(Error::House(HouseError::DegenerateGeometry {
                system,
                reason: HouseUndefinedReason::NonMonotonicBoundaries,
            }));
        }
        Ok(Self {
            system,
            boundaries,
            madhyas,
        })
    }

    /// Фактическая система домов (после fallback).
    pub fn system(&self) -> HouseSystem {
        self.system
    }

    /// Начала домов в порядке домов 1..=12.
    pub fn boundaries(&self) -> &[EclipticLongitude; 12] {
        &self.boundaries
    }

    /// Мадхья домов в порядке домов 1..=12.
    pub fn madhyas(&self) -> &[EclipticLongitude; 12] {
        &self.madhyas
    }

    /// Начало указанного дома.
    pub fn boundary(&self, house: HouseNumber) -> EclipticLongitude {
        self.boundaries[usize::from(house.get()) - 1]
    }

    /// Мадхья указанного дома.
    pub fn madhya(&self, house: HouseNumber) -> EclipticLongitude {
        self.madhyas[usize::from(house.get()) - 1]
    }

    /// Длина дуги дома в градусах.
    pub fn span_degrees(&self, house: HouseNumber) -> f64 {
        let index = usize::from(house.get()) - 1;
        let next = (index + 1) % 12;
        normalize_degrees_360(self.boundaries[next].degrees() - self.boundaries[index].degrees())
    }

    /// Возвращает дом, содержащий долготу, по полуоткрытому правилу `[start, end)`.
    pub fn house_of(&self, longitude: EclipticLongitude) -> HouseNumber {
        let longitude = longitude.degrees();
        let mut best_index = 0;
        let mut best_distance = normalize_degrees_360(longitude - self.boundaries[0].degrees());
        for (index, boundary) in self.boundaries.iter().enumerate().skip(1) {
            let distance = normalize_degrees_360(longitude - boundary.degrees());
            if distance < best_distance {
                best_distance = distance;
                best_index = index;
            }
        }
        HouseNumber((best_index + 1) as u8)
    }
}

#[cfg(feature = "serde")]
impl From<HouseNumber> for u8 {
    fn from(number: HouseNumber) -> Self {
        number.0
    }
}

#[cfg(feature = "serde")]
impl TryFrom<u8> for HouseNumber {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HousesRaw {
    system: HouseSystem,
    boundaries: [f64; 12],
    madhyas: [f64; 12],
}

#[cfg(feature = "serde")]
impl From<Houses> for HousesRaw {
    fn from(houses: Houses) -> Self {
        Self {
            system: houses.system,
            boundaries: houses.boundaries.map(EclipticLongitude::degrees),
            madhyas: houses.madhyas.map(EclipticLongitude::degrees),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<HousesRaw> for Houses {
    type Error = Error;

    fn try_from(raw: HousesRaw) -> Result<Self, Self::Error> {
        let mut boundaries = [EclipticLongitude::from_degrees(0.0)?; 12];
        let mut madhyas = [EclipticLongitude::from_degrees(0.0)?; 12];
        for index in 0..12 {
            boundaries[index] = EclipticLongitude::from_degrees(raw.boundaries[index])?;
            madhyas[index] = EclipticLongitude::from_degrees(raw.madhyas[index])?;
        }
        Houses::new(raw.system, boundaries, madhyas)
    }
}

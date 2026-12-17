//! Опции расчёта карты.

use crate::aspects::AspectOptions;
#[cfg(feature = "serde")]
use crate::error::Error;
use crate::houses::{HouseFallback, HouseSystem};
use crate::points::{PointSet, PositionFrame};
use crate::units::Zodiac;

/// Опции расчёта натальной карты.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ChartOptionsRaw", into = "ChartOptionsRaw")
)]
pub struct ChartOptions {
    zodiac: Zodiac,
    house_system: HouseSystem,
    house_fallback: HouseFallback,
    points: PointSet,
    frame: PositionFrame,
    aspects: AspectOptions,
}

impl ChartOptions {
    /// Опции по умолчанию (см. [`Default`]).
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт зодиак.
    pub fn zodiac(mut self, zodiac: Zodiac) -> Self {
        self.zodiac = zodiac;
        self
    }

    /// Задаёт систему домов.
    pub fn house_system(mut self, system: HouseSystem) -> Self {
        self.house_system = system;
        self
    }

    /// Задаёт политику fallback для домов.
    pub fn house_fallback(mut self, fallback: HouseFallback) -> Self {
        self.house_fallback = fallback;
        self
    }

    /// Задаёт набор расчётных точек.
    pub fn points(mut self, points: PointSet) -> Self {
        self.points = points;
        self
    }

    /// Задаёт систему позиций.
    pub fn frame(mut self, frame: PositionFrame) -> Self {
        self.frame = frame;
        self
    }

    /// Задаёт опции аспектов.
    pub fn aspects(mut self, aspects: AspectOptions) -> Self {
        self.aspects = aspects;
        self
    }

    /// Выбранный зодиак.
    pub fn get_zodiac(&self) -> Zodiac {
        self.zodiac
    }

    /// Выбранная система домов.
    pub fn get_house_system(&self) -> HouseSystem {
        self.house_system
    }

    /// Выбранная политика fallback для домов.
    pub fn get_house_fallback(&self) -> HouseFallback {
        self.house_fallback
    }

    /// Выбранный набор расчётных точек.
    pub fn get_points(&self) -> PointSet {
        self.points
    }

    /// Выбранная система позиций.
    pub fn get_frame(&self) -> PositionFrame {
        self.frame
    }

    /// Опции аспектов.
    pub fn aspects_options(&self) -> &AspectOptions {
        &self.aspects
    }
}

impl Default for ChartOptions {
    fn default() -> Self {
        Self {
            zodiac: Zodiac::Tropical,
            house_system: HouseSystem::Placidus,
            house_fallback: HouseFallback::Error,
            points: PointSet::default_chart(),
            frame: PositionFrame::ApparentGeocentric,
            aspects: AspectOptions::major(),
        }
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ChartOptionsRaw {
    zodiac: Zodiac,
    house_system: HouseSystem,
    house_fallback: HouseFallback,
    points: PointSet,
    frame: PositionFrame,
    aspects: AspectOptions,
}

#[cfg(feature = "serde")]
impl From<ChartOptions> for ChartOptionsRaw {
    fn from(options: ChartOptions) -> Self {
        Self {
            zodiac: options.zodiac,
            house_system: options.house_system,
            house_fallback: options.house_fallback,
            points: options.points,
            frame: options.frame,
            aspects: options.aspects,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ChartOptionsRaw> for ChartOptions {
    type Error = Error;

    fn try_from(raw: ChartOptionsRaw) -> Result<Self, Self::Error> {
        Ok(ChartOptions::new()
            .zodiac(raw.zodiac)
            .house_system(raw.house_system)
            .house_fallback(raw.house_fallback)
            .points(raw.points)
            .frame(raw.frame)
            .aspects(raw.aspects))
    }
}

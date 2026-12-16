//! Опции расчёта карты.

use crate::aspects::AspectOptions;
use crate::houses::{HouseFallback, HouseSystem};
use crate::points::{PointSet, PositionFrame};
use crate::units::Zodiac;

/// Опции расчёта натальной карты.
#[derive(Clone, Debug, PartialEq)]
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

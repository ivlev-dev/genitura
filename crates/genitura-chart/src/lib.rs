//! Сборка натальной карты и производных представлений `genitura`.
//!
//! На этапе M0 крейт содержит каркас и реэкспортирует конфигурационные
//! типы и `Observer` из `genitura-core`. `BirthData`, `NatalChart`,
//! `NatalChartBuilder` и батчевый расчёт добавляются на этапе M5.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-chart requires the `std` feature; no_std is not supported in v0.1");

pub use genitura_core::{
    AspectOptions, ChartOptions, HouseFallback, HouseOptions, HouseSystem, Observer, PointSet,
    PositionFrame, Zodiac,
};

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_astro as _;
use genitura_ephemeris as _;
use genitura_time as _;

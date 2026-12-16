//! Сборка натальной карты и производных представлений `genitura`.
//!
//! Крейт содержит айанамши ([`ayanamsha_value`], [`mean_ayanamsha_value`]),
//! чистые функции таблиц ([`decan_at`], [`term_at`]), углы ([`angles`],
//! [`Angles`]) и системы домов ([`houses()`]) M5, а также реэкспортирует
//! конфигурационные типы и `Observer` из `genitura-core`. `BirthData`,
//! `NatalChart`, `NatalChartBuilder` и батчевый расчёт добавляются на
//! следующих этапах M5.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-chart requires the `std` feature; no_std is not supported in v0.1");

pub mod ayanamsha;
pub mod houses;
pub mod tables;

pub use ayanamsha::{ayanamsha_value, mean_ayanamsha_value};
pub use genitura_core::{
    AspectOptions, Ayanamsha, AyanamshaValue, ChartOptions, ClassicalPlanet, Decan, HouseFallback,
    HouseOptions, HouseSystem, Observer, PointSet, PositionFrame, Term, TermsScheme, Zodiac,
};
pub use houses::{Angles, angles, houses};
pub use tables::{decan_at, term_at};

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_astro as _;
use genitura_ephemeris as _;
use genitura_time as _;

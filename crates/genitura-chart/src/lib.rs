//! Сборка натальной карты и производных представлений `genitura`.
//!
//! На этапе M4 крейт содержит айанамши ([`ayanamsha_value`],
//! [`mean_ayanamsha_value`]) и чистые функции таблиц ([`decan_at`],
//! [`term_at`]), а также реэкспортирует конфигурационные типы и `Observer`
//! из `genitura-core`. `BirthData`, `NatalChart`, `NatalChartBuilder`,
//! дома и батчевый расчёт добавляются на этапах M5.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-chart requires the `std` feature; no_std is not supported in v0.1");

pub mod ayanamsha;
pub mod tables;

pub use ayanamsha::{ayanamsha_value, mean_ayanamsha_value};
pub use genitura_core::{
    AspectOptions, Ayanamsha, AyanamshaValue, ChartOptions, ClassicalPlanet, Decan, HouseFallback,
    HouseOptions, HouseSystem, Observer, PointSet, PositionFrame, Term, TermsScheme, Zodiac,
};
pub use tables::{decan_at, term_at};

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_astro as _;
use genitura_ephemeris as _;
use genitura_time as _;

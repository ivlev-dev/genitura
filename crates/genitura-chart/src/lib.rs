//! Сборка натальной карты и производных представлений `genitura`.
//!
//! Крейт содержит [`BirthData`] и [`BirthDataBuilder`] (входные данные
//! рождения), [`NatalChart`] и [`NatalChartBuilder`] (сборка карты и батч),
//! айанамши ([`ayanamsha_value`], [`mean_ayanamsha_value`]), чистые функции
//! таблиц ([`decan_at`], [`term_at`]), Сабианские градусы
//! ([`sabian_degree`], [`SabianDegree`], лицензируемая пользователем таблица
//! текстов [`SabianSymbolTable`]/[`SabianSymbolMetadata`] и провайдер текстов
//! [`SabianSymbolSource`]/[`sabian_symbol`] без встроенных текстов), углы
//! ([`angles`], [`Angles`]) и системы домов ([`houses()`]), проекцию зодиака
//! ([`zodiac_offset_degrees`], [`angles_with_ephemeris`],
//! [`houses_with_ephemeris`]), а также реэкспортирует конфигурационные типы и
//! `Observer` из `genitura-core`.
//!
//! [`NatalChart::compute`] строит позиции в каноническом порядке, углы и
//! жребии, дома с явным fallback, мажорные аспекты, объединённые
//! предупреждения и [`Provenance`](genitura_core::Provenance). Ручной `Debug`
//! у [`BirthData`] и [`NatalChart`] редактирует персональные данные.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-chart requires the `std` feature; no_std is not supported in v0.1");

pub mod ayanamsha;
pub mod birth;
pub mod chart;
pub mod houses;
pub mod sabian;
pub mod tables;

pub use ayanamsha::{ayanamsha_value, mean_ayanamsha_value};
pub use birth::{BirthData, BirthDataBuilder};
pub use chart::{NatalChart, NatalChartBuilder};
pub use genitura_core::{
    AspectOptions, Ayanamsha, AyanamshaValue, ChartOptions, ClassicalPlanet, Decan, HouseFallback,
    HouseOptions, HouseSystem, Observer, PointSet, PositionFrame, SelenaConvention, Term,
    TermsScheme, Zodiac,
};
pub use houses::{
    Angles, angles, angles_with_ephemeris, houses, houses_with_ephemeris, zodiac_offset_degrees,
};
pub use sabian::{
    MAX_SABIAN_METADATA_CHARS, MAX_SABIAN_SYMBOL_CHARS, MAX_SABIAN_TABLE_BYTES,
    SABIAN_SYMBOL_COUNT, SabianDegree, SabianError, SabianSymbolMetadata, SabianSymbolSource,
    SabianSymbolTable, sabian_degree, sabian_symbol,
};
pub use tables::{decan_at, term_at};

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_astro as _;
use genitura_ephemeris as _;
use genitura_time as _;

//! Календарь, часовые пояса, неоднозначности локального времени, шкалы
//! времени, ΔT и `Moment`.
//!
//! На этапе M0 крейт содержит каркас и реэкспортирует типизированные шкалы
//! [`JulianDate`], [`Utc`], [`Tt`], [`Tdb`], [`Ut1`], определённые в
//! `genitura-core` для общего контракта. Алгоритмы и `jiff`-адаптер
//! добавляются на этапе M1.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-time requires the `std` feature; no_std is not supported in v0.1");

pub use genitura_core::{JulianDate, Tdb, TimeScale, Tt, Ut1, Utc};

// Фиксируем зависимость DAG уже на этапе M0.
use genitura_data as _;

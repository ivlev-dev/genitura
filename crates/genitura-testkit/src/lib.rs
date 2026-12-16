//! Синтетический `Ephemeris`, фикстуры и оракулы для тестов `genitura`.
//!
//! Крейт предназначен только для тестов и не является частью публичного
//! контракта. На этапе M0 содержит каркас; синтетический движок и
//! фикстуры добавляются по мере готовности контрактов M2–M5.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-testkit requires the `std` feature; no_std is not supported in v0.1");

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_chart as _;
use genitura_core as _;
use genitura_ephemeris as _;

//! Единственный адаптер эфемеридного движка Octant (snapshot 0.1.0 в
//! `vendor/octant`) к контракту `Ephemeris`.
//!
//! На этапе M0 крейт содержит только каркас и подключение `octant` с
//! минимальным набором фич (`std`, `mmap`, `simd`, `vsop87e`, `elp2000`,
//! `planetary`; `default-features = false`). `OctantEphemeris::{open,
//! open_with_pluto}` и реализация трейта `Ephemeris` добавляются на этапе
//! M2. Типы и ошибки Octant не должны попадать в публичные сигнатуры.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-octant requires the `std` feature; no_std is not supported in v0.1");

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_core as _;
use genitura_ephemeris as _;
use octant as _;

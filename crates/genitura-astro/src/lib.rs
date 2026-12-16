//! Астрономические преобразования и модели `genitura`.
//!
//! Сюда входят frame bias, прецессия/нутация, световое время, аберрация,
//! гео-/топоцентрические преобразования, звёздное время, узлы и Лилит,
//! горизонт, дома и айанамши. Крейт работает с `&dyn Ephemeris` и не
//! зависит от `genitura-octant`. На этапе M0 крейт содержит только каркас;
//! модели добавляются на этапах M3–M5 по `docs/conventions/astronomy.md`.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-astro requires the `std` feature; no_std is not supported in v0.1");

// Фиксируем зависимости DAG уже на этапе M0.
use genitura_core as _;
use genitura_data as _;
use genitura_ephemeris as _;
use genitura_kernels as _;
use genitura_time as _;

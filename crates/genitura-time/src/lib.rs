//! Календарь, часовые пояса, неоднозначности локального времени, шкалы
//! времени, ΔT и [`Moment`].
//!
//! Крейт реализует этап M1 ADR-0001:
//! - [`CivilDateTime`] — гражданская дата-время пролептического григорианского
//!   календаря;
//! - [`TzId`], [`FixedOffset`], [`TimeZone`] — UTC, фиксированное смещение,
//!   IANA-зона из встроенной tzdb (`jiff = 1.1.1`,
//!   `default-features = false`, `tzdb-bundle-always`; системная tzdb и `TZ`
//!   не читаются) и LMT;
//! - [`AmbiguityPolicy`], [`FoldChoice`], [`GapChoice`] — независимые политики
//!   fold/gap; по умолчанию ошибка;
//! - [`Moment`] — момент в UTC/TT/TDB/UT1 с ΔT, разрешением времени и
//!   предупреждениями;
//! - [`DeltaT`] и функция [`delta_t`] — таблично-модельная ΔT на 1600–2400:
//!   историческая S15/Morrison (1600–1972), наблюдаемая DUT1 по IERS EOP 20
//!   C04 (1972–2026-11-16), прогноз SMH 2016 с `EstimatedDeltaT` после
//!   последней точки EOP.
//!
//! Гарантированный диапазон моментов:
//! `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`; вне него возвращается
//! [`TimeError::OutsideGuaranteedRange`].
//!
//! # Пример
//!
//! ```
//! use genitura_time::{
//!     AmbiguityPolicy, CivilDateTime, Moment, ResolutionKind, TimeZone, TzId,
//! };
//!
//! let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00").unwrap();
//! let zone = TimeZone::Iana(TzId::new("Europe/Moscow").unwrap());
//! let moment = Moment::from_local(civil, zone, None, AmbiguityPolicy::default()).unwrap();
//! assert_eq!(moment.resolution().kind(), ResolutionKind::Unambiguous);
//! assert_eq!(moment.resolution().utc_offset_seconds(), Some(3 * 3600));
//! ```

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-time requires the `std` feature; no_std is not supported in v0.1");

mod civil;
mod delta_t;
mod jd;
mod moment;
mod policy;
mod scales;
mod zone;

pub use civil::{CivilDateTime, days_in_month, is_leap_year};
pub use delta_t::DeltaT;
pub use jd::{civil_from_julian_date, julian_date_from_civil};
pub use moment::{Moment, ResolutionKind, TimeResolution};
pub use policy::{AmbiguityPolicy, FoldChoice, GapChoice};
pub use scales::delta_t;
pub use zone::{FixedOffset, TimeZone, TzId};

pub use genitura_core::{
    DeltaTSource, JulianDate, Tdb, TimeError, TimeScale, Tt, Ut1, Utc, Warning,
};

#[cfg(test)]
mod tests;

// Фиксируем зависимость DAG: таблицы ΔT и високосных секунд берутся из
// genitura-data (см. crates/genitura-data/PROVENANCE.md).
use genitura_data as _;

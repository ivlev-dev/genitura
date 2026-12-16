//! Статические таблицы и константы `genitura` с происхождением.
//!
//! Крейт содержит данные для ΔT (историческая таблица S15.2020, прогнозная
//! модель SMH 2016, таблица високосных секунд IANA, оценки неопределённости)
//! и версию встроенной IANA tzdb. Подробное происхождение — в
//! `crates/genitura-data/PROVENANCE.md` и в документации модуля [`delta_t`].

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-data requires the `std` feature; no_std is not supported in v0.1");

pub mod delta_t;

pub use delta_t::{
    DELTA_T_MODEL_ID, LEAP_SECONDS, LEAP_SECONDS_EXPIRES, LEAP_SECONDS_SHA256, LeapSecond,
    NTP_EPOCH_JD_UTC, S15_ROWS, S15Row, TZDB_VERSION, evaluate_s15, evaluate_smh2016_extrapolation,
    first_leap_second_jd_utc, leap_second_jd_utc, s15_row_for_year, tai_minus_utc_for_utc_jd,
    uncertainty_seconds,
};

// Фиксируем зависимость DAG уже на этапе M0.
use genitura_core as _;

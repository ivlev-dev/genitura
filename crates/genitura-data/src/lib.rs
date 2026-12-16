//! Статические таблицы и константы `genitura` с происхождением.
//!
//! Крейт содержит данные для ΔT (историческая таблица S15.2020, наблюдаемая
//! DUT1 = UT1−UTC по IERS EOP 20 C04, прогнозная модель SMH 2016, таблица
//! високосных секунд IANA, оценки неопределённости), версию встроенной
//! IANA tzdb, якорные значения айанамш на J2000.0 TT, таблицы халдейских
//! деканов и египетских/птолемеевых терминов. Подробное происхождение — в
//! `crates/genitura-data/PROVENANCE.md` и в документации модулей
//! [`delta_t`], [`eop_dut1`], [`ayanamsha`] и [`tables`].

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-data requires the `std` feature; no_std is not supported in v0.1");

pub mod ayanamsha;
pub mod delta_t;
pub mod eop_dut1;
pub mod tables;

pub use ayanamsha::{
    AYANAMSHA_ANCHOR_EPOCH, AYANAMSHA_ANCHOR_EPOCH_TT_JD, AYANAMSHA_ANCHORS,
    AYANAMSHA_NUTATION_MODEL, AYANAMSHA_PRECESSION_MODEL, AYANAMSHA_RETRIEVED, AYANAMSHA_SOURCE,
    AyanamshaAnchor, ayanamsha_anchor,
};
pub use delta_t::{
    DELTA_T_MODEL_ID, LEAP_SECONDS, LEAP_SECONDS_EXPIRES, LEAP_SECONDS_SHA256, LeapSecond,
    NTP_EPOCH_JD_UTC, S15_ROWS, S15Row, TZDB_VERSION, evaluate_s15, evaluate_smh2016_extrapolation,
    first_leap_second_jd_utc, leap_second_jd_utc, s15_row_for_year, tai_minus_utc_for_utc_jd,
    uncertainty_seconds,
};
pub use eop_dut1::{
    DUT1_FIRST_JD_UTC, DUT1_FIRST_MJD, DUT1_LAST_JD_UTC, DUT1_LAST_MJD, DUT1_RETRIEVED_UTC,
    DUT1_SOURCE_DESCRIPTION, DUT1_SOURCE_SHA256, DUT1_SOURCE_URL, DUT1_TABLE,
    DUT1_UNCERTAINTY_SECONDS, Dut1Sample, dut1_at_utc_jd,
};
pub use tables::{
    DECAN_RULERS, DECAN_TABLE_SOURCE, EGYPTIAN_TERMS, EGYPTIAN_TERMS_SOURCE, PTOLEMAIC_TERMS,
    PTOLEMAIC_TERMS_SOURCE, TABLES_RETRIEVED, TermBoundary,
};

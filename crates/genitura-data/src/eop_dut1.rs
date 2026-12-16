//! Таблица наблюдаемых значений DUT1 = UT1 − UTC по данным IERS EOP 20 C04.
//!
//! Происхождение (подробнее — `crates/genitura-data/PROVENANCE.md`):
//! - Источник: IERS EOP Product Center (Paris Observatory), серия
//!   «EOP (IERS) 20 C04», файл `eopc04_IAU2000.62-now` (0h UTC, UT1−UTC),
//!   <https://hpiers.obspm.fr/iers/eop/eopc04/eopc04_IAU2000.62-now>
//!   (страница продукта: <https://hpiers.obspm.fr/iers/eop/eopc04/>).
//! - Дата снятия: 2026-12-16T21:30:35Z (UTC).
//! - SHA-256 исходного файла:
//!   `d6618bce0e1b54e77c16e6aacc2c3dda12354b129f47e27ba9efefee68bef96e`.
//! - Сырой файл в репозиторий не включается; таблица сгенерирована из него.
//! - Диапазон: 1972-01-01 (MJD 41317) — 2026-11-16 (MJD 61360), 0h UTC.
//! - Сетка: каждые 15 суток от 1972-01-01, плюс 1 января и 1 июля каждого
//!   года, даты вступления високосных секунд и предшествующие им сутки,
//!   плюс последняя точка 2026-11-16. В узлах сохранены значения C04
//!   (7 знаков после запятой, 0.1 мкс).
//! - Интерполяция: линейная по непрерывной величине
//!   `DUT1 − (TAI−UTC) = UT1 − TAI` (см. `dut1_at_utc_jd`). Это исключает
//!   сглаживание скачка DUT1 на високосной секунде и эквивалентно линейной
//!   интерполяции DUT1 внутри сегментов между високосными секундами.
//!   Максимальная ошибка относительно суточного ряда C04 на 1972–2026:
//!   0.0041 с (среднеквадратично 0.0010 с); консервативная оценка
//!   неопределённости [`DUT1_UNCERTAINTY_SECONDS`] = 0.02 с покрывает
//!   формальные ошибки C04 (≤ ~2 мс в начале 1970-х, < 1 мс позднее),
//!   интерполяцию и округление.
//! - После последней точки (2026-11-16 00:00 UTC) таблица не применяется:
//!   `genitura-time` переходит на модель SMH 2016 с `EstimatedDeltaT`.

use crate::delta_t::tai_minus_utc_for_utc_jd;

/// Начало таблицы: MJD 41317 = 1972-01-01 00:00 UTC.
pub const DUT1_FIRST_MJD: i32 = 41317;
/// Конец таблицы: MJD 61360 = 2026-11-16 00:00 UTC.
pub const DUT1_LAST_MJD: i32 = 61360;
/// Начало таблицы в JD непрерывной шкалы UTC.
pub const DUT1_FIRST_JD_UTC: f64 = DUT1_FIRST_MJD as f64 + 2_400_000.5;
/// Конец таблицы в JD непрерывной шкалы UTC (включительно).
pub const DUT1_LAST_JD_UTC: f64 = DUT1_LAST_MJD as f64 + 2_400_000.5;
/// Консервативная оценка неопределённости наблюдаемой DUT1/ΔT (секунды).
///
/// Покрывает формальные ошибки C04, линейную интерполяцию с шагом до
/// 15 суток (максимум ~0.0041 с по суточному ряду C04) и округление таблицы.
pub const DUT1_UNCERTAINTY_SECONDS: f64 = 0.02;
/// URL исходного файла IERS.
pub const DUT1_SOURCE_URL: &str = "https://hpiers.obspm.fr/iers/eop/eopc04/eopc04_IAU2000.62-now";
/// Дата снятия исходного файла (UTC, ISO 8601).
pub const DUT1_RETRIEVED_UTC: &str = "2026-12-16T21:30:35Z";
/// SHA-256 исходного файла IERS C04.
pub const DUT1_SOURCE_SHA256: &str =
    "d6618bce0e1b54e77c16e6aacc2c3dda12354b129f47e27ba9efefee68bef96e";
/// Описание источника и версии ряда.
pub const DUT1_SOURCE_DESCRIPTION: &str =
    "IERS EOP 20 C04 (ITRF2020), 0h UTC, UT1-UTC, EOP Product Center Paris Observatory";

/// Узел таблицы DUT1: MJD (0h UTC) и наблюдаемое `UT1 − UTC` в секундах.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dut1Sample {
    /// Modified Julian Date (0h UTC).
    pub mjd: i32,
    /// `UT1 − UTC` в секундах на 0h UTC.
    pub dut1_seconds: f64,
}

/// Компактная таблица DUT1 = UT1 − UTC по IERS EOP 20 C04.
pub const DUT1_TABLE: &[Dut1Sample] = &[
    Dut1Sample {
        mjd: 41317,
        dut1_seconds: -0.0454859,
    },
    Dut1Sample {
        mjd: 41332,
        dut1_seconds: -0.0889954,
    },
    Dut1Sample {
        mjd: 41347,
        dut1_seconds: -0.1392209,
    },
    Dut1Sample {
        mjd: 41362,
        dut1_seconds: -0.1890314,
    },
    Dut1Sample {
        mjd: 41377,
        dut1_seconds: -0.2403950,
    },
    Dut1Sample {
        mjd: 41392,
        dut1_seconds: -0.2914486,
    },
    Dut1Sample {
        mjd: 41407,
        dut1_seconds: -0.3436732,
    },
    Dut1Sample {
        mjd: 41422,
        dut1_seconds: -0.3975619,
    },
    Dut1Sample {
        mjd: 41437,
        dut1_seconds: -0.4488115,
    },
    Dut1Sample {
        mjd: 41452,
        dut1_seconds: -0.5009773,
    },
    Dut1Sample {
        mjd: 41467,
        dut1_seconds: -0.5498350,
    },
    Dut1Sample {
        mjd: 41482,
        dut1_seconds: -0.5944888,
    },
    Dut1Sample {
        mjd: 41497,
        dut1_seconds: -0.6324066,
    },
    Dut1Sample {
        mjd: 41498,
        dut1_seconds: -0.6349935,
    },
    Dut1Sample {
        mjd: 41499,
        dut1_seconds: 0.3621956,
    },
    Dut1Sample {
        mjd: 41512,
        dut1_seconds: 0.3280816,
    },
    Dut1Sample {
        mjd: 41527,
        dut1_seconds: 0.2925977,
    },
    Dut1Sample {
        mjd: 41542,
        dut1_seconds: 0.2504588,
    },
    Dut1Sample {
        mjd: 41557,
        dut1_seconds: 0.2136628,
    },
    Dut1Sample {
        mjd: 41572,
        dut1_seconds: 0.1716338,
    },
    Dut1Sample {
        mjd: 41587,
        dut1_seconds: 0.1239578,
    },
    Dut1Sample {
        mjd: 41602,
        dut1_seconds: 0.0743188,
    },
    Dut1Sample {
        mjd: 41617,
        dut1_seconds: 0.0252537,
    },
    Dut1Sample {
        mjd: 41632,
        dut1_seconds: -0.0198624,
    },
    Dut1Sample {
        mjd: 41647,
        dut1_seconds: -0.0711126,
    },
    Dut1Sample {
        mjd: 41662,
        dut1_seconds: -0.1198767,
    },
    Dut1Sample {
        mjd: 41677,
        dut1_seconds: -0.1701840,
    },
    Dut1Sample {
        mjd: 41682,
        dut1_seconds: -0.1865687,
    },
    Dut1Sample {
        mjd: 41683,
        dut1_seconds: 0.8105944,
    },
    Dut1Sample {
        mjd: 41692,
        dut1_seconds: 0.7826208,
    },
    Dut1Sample {
        mjd: 41707,
        dut1_seconds: 0.7333215,
    },
    Dut1Sample {
        mjd: 41722,
        dut1_seconds: 0.6859972,
    },
    Dut1Sample {
        mjd: 41737,
        dut1_seconds: 0.6340458,
    },
    Dut1Sample {
        mjd: 41752,
        dut1_seconds: 0.5858875,
    },
    Dut1Sample {
        mjd: 41767,
        dut1_seconds: 0.5317740,
    },
    Dut1Sample {
        mjd: 41782,
        dut1_seconds: 0.4779246,
    },
    Dut1Sample {
        mjd: 41797,
        dut1_seconds: 0.4282781,
    },
    Dut1Sample {
        mjd: 41812,
        dut1_seconds: 0.3760196,
    },
    Dut1Sample {
        mjd: 41827,
        dut1_seconds: 0.3309410,
    },
    Dut1Sample {
        mjd: 41842,
        dut1_seconds: 0.2841024,
    },
    Dut1Sample {
        mjd: 41857,
        dut1_seconds: 0.2449728,
    },
    Dut1Sample {
        mjd: 41864,
        dut1_seconds: 0.2286230,
    },
    Dut1Sample {
        mjd: 41872,
        dut1_seconds: 0.2081511,
    },
    Dut1Sample {
        mjd: 41887,
        dut1_seconds: 0.1721265,
    },
    Dut1Sample {
        mjd: 41902,
        dut1_seconds: 0.1343097,
    },
    Dut1Sample {
        mjd: 41917,
        dut1_seconds: 0.0972420,
    },
    Dut1Sample {
        mjd: 41932,
        dut1_seconds: 0.0555122,
    },
    Dut1Sample {
        mjd: 41947,
        dut1_seconds: 0.0135693,
    },
    Dut1Sample {
        mjd: 41962,
        dut1_seconds: -0.0321735,
    },
    Dut1Sample {
        mjd: 41977,
        dut1_seconds: -0.0800764,
    },
    Dut1Sample {
        mjd: 41992,
        dut1_seconds: -0.1278434,
    },
    Dut1Sample {
        mjd: 42007,
        dut1_seconds: -0.1818003,
    },
    Dut1Sample {
        mjd: 42022,
        dut1_seconds: -0.2262823,
    },
    Dut1Sample {
        mjd: 42037,
        dut1_seconds: -0.2728754,
    },
    Dut1Sample {
        mjd: 42047,
        dut1_seconds: -0.2978324,
    },
    Dut1Sample {
        mjd: 42048,
        dut1_seconds: 0.6992996,
    },
    Dut1Sample {
        mjd: 42052,
        dut1_seconds: 0.6884556,
    },
    Dut1Sample {
        mjd: 42067,
        dut1_seconds: 0.6506765,
    },
    Dut1Sample {
        mjd: 42082,
        dut1_seconds: 0.6126973,
    },
    Dut1Sample {
        mjd: 42097,
        dut1_seconds: 0.5704952,
    },
    Dut1Sample {
        mjd: 42112,
        dut1_seconds: 0.5275810,
    },
    Dut1Sample {
        mjd: 42127,
        dut1_seconds: 0.4802427,
    },
    Dut1Sample {
        mjd: 42142,
        dut1_seconds: 0.4340105,
    },
    Dut1Sample {
        mjd: 42157,
        dut1_seconds: 0.3879752,
    },
    Dut1Sample {
        mjd: 42172,
        dut1_seconds: 0.3341398,
    },
    Dut1Sample {
        mjd: 42187,
        dut1_seconds: 0.2893645,
    },
    Dut1Sample {
        mjd: 42202,
        dut1_seconds: 0.2459831,
    },
    Dut1Sample {
        mjd: 42217,
        dut1_seconds: 0.2125746,
    },
    Dut1Sample {
        mjd: 42229,
        dut1_seconds: 0.1856753,
    },
    Dut1Sample {
        mjd: 42232,
        dut1_seconds: 0.1807812,
    },
    Dut1Sample {
        mjd: 42247,
        dut1_seconds: 0.1512627,
    },
    Dut1Sample {
        mjd: 42262,
        dut1_seconds: 0.1221691,
    },
    Dut1Sample {
        mjd: 42277,
        dut1_seconds: 0.0873206,
    },
    Dut1Sample {
        mjd: 42292,
        dut1_seconds: 0.0523900,
    },
    Dut1Sample {
        mjd: 42307,
        dut1_seconds: 0.0140394,
    },
    Dut1Sample {
        mjd: 42322,
        dut1_seconds: -0.0259203,
    },
    Dut1Sample {
        mjd: 42337,
        dut1_seconds: -0.0722760,
    },
    Dut1Sample {
        mjd: 42352,
        dut1_seconds: -0.1154847,
    },
    Dut1Sample {
        mjd: 42367,
        dut1_seconds: -0.1616104,
    },
    Dut1Sample {
        mjd: 42382,
        dut1_seconds: -0.2063892,
    },
    Dut1Sample {
        mjd: 42397,
        dut1_seconds: -0.2496960,
    },
    Dut1Sample {
        mjd: 42412,
        dut1_seconds: -0.2891688,
    },
    Dut1Sample {
        mjd: 42413,
        dut1_seconds: 0.7078931,
    },
    Dut1Sample {
        mjd: 42427,
        dut1_seconds: 0.6705873,
    },
    Dut1Sample {
        mjd: 42442,
        dut1_seconds: 0.6273794,
    },
    Dut1Sample {
        mjd: 42457,
        dut1_seconds: 0.5831875,
    },
    Dut1Sample {
        mjd: 42472,
        dut1_seconds: 0.5381126,
    },
    Dut1Sample {
        mjd: 42487,
        dut1_seconds: 0.4973026,
    },
    Dut1Sample {
        mjd: 42502,
        dut1_seconds: 0.4488576,
    },
    Dut1Sample {
        mjd: 42517,
        dut1_seconds: 0.4064586,
    },
    Dut1Sample {
        mjd: 42532,
        dut1_seconds: 0.3589235,
    },
    Dut1Sample {
        mjd: 42547,
        dut1_seconds: 0.3169784,
    },
    Dut1Sample {
        mjd: 42562,
        dut1_seconds: 0.2758113,
    },
    Dut1Sample {
        mjd: 42577,
        dut1_seconds: 0.2399191,
    },
    Dut1Sample {
        mjd: 42592,
        dut1_seconds: 0.2048410,
    },
    Dut1Sample {
        mjd: 42594,
        dut1_seconds: 0.2005818,
    },
    Dut1Sample {
        mjd: 42607,
        dut1_seconds: 0.1758128,
    },
    Dut1Sample {
        mjd: 42622,
        dut1_seconds: 0.1492846,
    },
    Dut1Sample {
        mjd: 42637,
        dut1_seconds: 0.1170993,
    },
    Dut1Sample {
        mjd: 42652,
        dut1_seconds: 0.0846940,
    },
    Dut1Sample {
        mjd: 42667,
        dut1_seconds: 0.0487137,
    },
    Dut1Sample {
        mjd: 42682,
        dut1_seconds: 0.0118964,
    },
    Dut1Sample {
        mjd: 42697,
        dut1_seconds: -0.0341399,
    },
    Dut1Sample {
        mjd: 42712,
        dut1_seconds: -0.0783273,
    },
    Dut1Sample {
        mjd: 42727,
        dut1_seconds: -0.1268167,
    },
    Dut1Sample {
        mjd: 42742,
        dut1_seconds: -0.1718071,
    },
    Dut1Sample {
        mjd: 42757,
        dut1_seconds: -0.2159436,
    },
    Dut1Sample {
        mjd: 42772,
        dut1_seconds: -0.2580170,
    },
    Dut1Sample {
        mjd: 42777,
        dut1_seconds: -0.2717695,
    },
    Dut1Sample {
        mjd: 42778,
        dut1_seconds: 0.7258224,
    },
    Dut1Sample {
        mjd: 42787,
        dut1_seconds: 0.7025425,
    },
    Dut1Sample {
        mjd: 42802,
        dut1_seconds: 0.6592360,
    },
    Dut1Sample {
        mjd: 42817,
        dut1_seconds: 0.6155855,
    },
    Dut1Sample {
        mjd: 42832,
        dut1_seconds: 0.5718939,
    },
    Dut1Sample {
        mjd: 42847,
        dut1_seconds: 0.5292463,
    },
    Dut1Sample {
        mjd: 42862,
        dut1_seconds: 0.4785847,
    },
    Dut1Sample {
        mjd: 42877,
        dut1_seconds: 0.4293221,
    },
    Dut1Sample {
        mjd: 42892,
        dut1_seconds: 0.3775145,
    },
    Dut1Sample {
        mjd: 42907,
        dut1_seconds: 0.3301858,
    },
    Dut1Sample {
        mjd: 42922,
        dut1_seconds: 0.2804581,
    },
    Dut1Sample {
        mjd: 42937,
        dut1_seconds: 0.2389874,
    },
    Dut1Sample {
        mjd: 42952,
        dut1_seconds: 0.2034517,
    },
    Dut1Sample {
        mjd: 42960,
        dut1_seconds: 0.1875928,
    },
    Dut1Sample {
        mjd: 42967,
        dut1_seconds: 0.1697390,
    },
    Dut1Sample {
        mjd: 42982,
        dut1_seconds: 0.1351032,
    },
    Dut1Sample {
        mjd: 42997,
        dut1_seconds: 0.0984935,
    },
    Dut1Sample {
        mjd: 43012,
        dut1_seconds: 0.0662857,
    },
    Dut1Sample {
        mjd: 43027,
        dut1_seconds: 0.0262909,
    },
    Dut1Sample {
        mjd: 43042,
        dut1_seconds: -0.0186400,
    },
    Dut1Sample {
        mjd: 43057,
        dut1_seconds: -0.0701538,
    },
    Dut1Sample {
        mjd: 43072,
        dut1_seconds: -0.1186497,
    },
    Dut1Sample {
        mjd: 43087,
        dut1_seconds: -0.1700765,
    },
    Dut1Sample {
        mjd: 43102,
        dut1_seconds: -0.2152134,
    },
    Dut1Sample {
        mjd: 43117,
        dut1_seconds: -0.2602513,
    },
    Dut1Sample {
        mjd: 43132,
        dut1_seconds: -0.3035542,
    },
    Dut1Sample {
        mjd: 43143,
        dut1_seconds: -0.3334846,
    },
    Dut1Sample {
        mjd: 43144,
        dut1_seconds: 0.6640352,
    },
    Dut1Sample {
        mjd: 43147,
        dut1_seconds: 0.6568658,
    },
    Dut1Sample {
        mjd: 43162,
        dut1_seconds: 0.6137639,
    },
    Dut1Sample {
        mjd: 43177,
        dut1_seconds: 0.5732659,
    },
    Dut1Sample {
        mjd: 43192,
        dut1_seconds: 0.5319660,
    },
    Dut1Sample {
        mjd: 43207,
        dut1_seconds: 0.4911490,
    },
    Dut1Sample {
        mjd: 43222,
        dut1_seconds: 0.4435880,
    },
    Dut1Sample {
        mjd: 43237,
        dut1_seconds: 0.3945510,
    },
    Dut1Sample {
        mjd: 43252,
        dut1_seconds: 0.3464569,
    },
    Dut1Sample {
        mjd: 43267,
        dut1_seconds: 0.2964229,
    },
    Dut1Sample {
        mjd: 43282,
        dut1_seconds: 0.2508149,
    },
    Dut1Sample {
        mjd: 43297,
        dut1_seconds: 0.2105848,
    },
    Dut1Sample {
        mjd: 43312,
        dut1_seconds: 0.1763817,
    },
    Dut1Sample {
        mjd: 43325,
        dut1_seconds: 0.1495879,
    },
    Dut1Sample {
        mjd: 43327,
        dut1_seconds: 0.1457227,
    },
    Dut1Sample {
        mjd: 43342,
        dut1_seconds: 0.1191886,
    },
    Dut1Sample {
        mjd: 43357,
        dut1_seconds: 0.0874965,
    },
    Dut1Sample {
        mjd: 43372,
        dut1_seconds: 0.0608624,
    },
    Dut1Sample {
        mjd: 43387,
        dut1_seconds: 0.0240352,
    },
    Dut1Sample {
        mjd: 43402,
        dut1_seconds: -0.0176849,
    },
    Dut1Sample {
        mjd: 43417,
        dut1_seconds: -0.0620520,
    },
    Dut1Sample {
        mjd: 43432,
        dut1_seconds: -0.1075741,
    },
    Dut1Sample {
        mjd: 43447,
        dut1_seconds: -0.1567963,
    },
    Dut1Sample {
        mjd: 43462,
        dut1_seconds: -0.2044794,
    },
    Dut1Sample {
        mjd: 43477,
        dut1_seconds: -0.2488956,
    },
    Dut1Sample {
        mjd: 43492,
        dut1_seconds: -0.2964058,
    },
    Dut1Sample {
        mjd: 43507,
        dut1_seconds: -0.3442809,
    },
    Dut1Sample {
        mjd: 43508,
        dut1_seconds: -0.3474531,
    },
    Dut1Sample {
        mjd: 43509,
        dut1_seconds: 0.6492998,
    },
    Dut1Sample {
        mjd: 43522,
        dut1_seconds: 0.6072239,
    },
    Dut1Sample {
        mjd: 43537,
        dut1_seconds: 0.5627657,
    },
    Dut1Sample {
        mjd: 43552,
        dut1_seconds: 0.5109255,
    },
    Dut1Sample {
        mjd: 43567,
        dut1_seconds: 0.4572814,
    },
    Dut1Sample {
        mjd: 43582,
        dut1_seconds: 0.4057622,
    },
    Dut1Sample {
        mjd: 43597,
        dut1_seconds: 0.3554600,
    },
    Dut1Sample {
        mjd: 43612,
        dut1_seconds: 0.3043518,
    },
    Dut1Sample {
        mjd: 43627,
        dut1_seconds: 0.2548256,
    },
    Dut1Sample {
        mjd: 43642,
        dut1_seconds: 0.2092534,
    },
    Dut1Sample {
        mjd: 43657,
        dut1_seconds: 0.1616022,
    },
    Dut1Sample {
        mjd: 43672,
        dut1_seconds: 0.1239760,
    },
    Dut1Sample {
        mjd: 43687,
        dut1_seconds: 0.0892108,
    },
    Dut1Sample {
        mjd: 43690,
        dut1_seconds: 0.0828973,
    },
    Dut1Sample {
        mjd: 43702,
        dut1_seconds: 0.0608616,
    },
    Dut1Sample {
        mjd: 43717,
        dut1_seconds: 0.0317713,
    },
    Dut1Sample {
        mjd: 43732,
        dut1_seconds: 0.0035871,
    },
    Dut1Sample {
        mjd: 43747,
        dut1_seconds: -0.0332871,
    },
    Dut1Sample {
        mjd: 43762,
        dut1_seconds: -0.0694053,
    },
    Dut1Sample {
        mjd: 43777,
        dut1_seconds: -0.1083495,
    },
    Dut1Sample {
        mjd: 43792,
        dut1_seconds: -0.1543447,
    },
    Dut1Sample {
        mjd: 43807,
        dut1_seconds: -0.1993259,
    },
    Dut1Sample {
        mjd: 43822,
        dut1_seconds: -0.2455541,
    },
    Dut1Sample {
        mjd: 43837,
        dut1_seconds: -0.2914233,
    },
    Dut1Sample {
        mjd: 43852,
        dut1_seconds: -0.3395724,
    },
    Dut1Sample {
        mjd: 43867,
        dut1_seconds: -0.3807476,
    },
    Dut1Sample {
        mjd: 43873,
        dut1_seconds: -0.3984455,
    },
    Dut1Sample {
        mjd: 43874,
        dut1_seconds: 0.5984263,
    },
    Dut1Sample {
        mjd: 43882,
        dut1_seconds: 0.5725162,
    },
    Dut1Sample {
        mjd: 43897,
        dut1_seconds: 0.5300820,
    },
    Dut1Sample {
        mjd: 43912,
        dut1_seconds: 0.4837458,
    },
    Dut1Sample {
        mjd: 43927,
        dut1_seconds: 0.4430207,
    },
    Dut1Sample {
        mjd: 43942,
        dut1_seconds: 0.3987685,
    },
    Dut1Sample {
        mjd: 43957,
        dut1_seconds: 0.3535613,
    },
    Dut1Sample {
        mjd: 43972,
        dut1_seconds: 0.3065412,
    },
    Dut1Sample {
        mjd: 43987,
        dut1_seconds: 0.2575231,
    },
    Dut1Sample {
        mjd: 44002,
        dut1_seconds: 0.2128279,
    },
    Dut1Sample {
        mjd: 44017,
        dut1_seconds: 0.1684358,
    },
    Dut1Sample {
        mjd: 44032,
        dut1_seconds: 0.1337537,
    },
    Dut1Sample {
        mjd: 44047,
        dut1_seconds: 0.0982776,
    },
    Dut1Sample {
        mjd: 44055,
        dut1_seconds: 0.0816164,
    },
    Dut1Sample {
        mjd: 44062,
        dut1_seconds: 0.0664025,
    },
    Dut1Sample {
        mjd: 44077,
        dut1_seconds: 0.0370804,
    },
    Dut1Sample {
        mjd: 44092,
        dut1_seconds: 0.0103613,
    },
    Dut1Sample {
        mjd: 44107,
        dut1_seconds: -0.0228968,
    },
    Dut1Sample {
        mjd: 44122,
        dut1_seconds: -0.0534889,
    },
    Dut1Sample {
        mjd: 44137,
        dut1_seconds: -0.0880699,
    },
    Dut1Sample {
        mjd: 44152,
        dut1_seconds: -0.1279320,
    },
    Dut1Sample {
        mjd: 44167,
        dut1_seconds: -0.1694130,
    },
    Dut1Sample {
        mjd: 44182,
        dut1_seconds: -0.2101320,
    },
    Dut1Sample {
        mjd: 44197,
        dut1_seconds: -0.2468960,
    },
    Dut1Sample {
        mjd: 44212,
        dut1_seconds: -0.2864190,
    },
    Dut1Sample {
        mjd: 44227,
        dut1_seconds: -0.3238650,
    },
    Dut1Sample {
        mjd: 44238,
        dut1_seconds: -0.3526975,
    },
    Dut1Sample {
        mjd: 44239,
        dut1_seconds: 0.6450414,
    },
    Dut1Sample {
        mjd: 44242,
        dut1_seconds: 0.6384880,
    },
    Dut1Sample {
        mjd: 44257,
        dut1_seconds: 0.6007981,
    },
    Dut1Sample {
        mjd: 44272,
        dut1_seconds: 0.5631961,
    },
    Dut1Sample {
        mjd: 44287,
        dut1_seconds: 0.5288722,
    },
    Dut1Sample {
        mjd: 44302,
        dut1_seconds: 0.4897273,
    },
    Dut1Sample {
        mjd: 44317,
        dut1_seconds: 0.4528554,
    },
    Dut1Sample {
        mjd: 44332,
        dut1_seconds: 0.4121945,
    },
    Dut1Sample {
        mjd: 44347,
        dut1_seconds: 0.3713256,
    },
    Dut1Sample {
        mjd: 44362,
        dut1_seconds: 0.3332068,
    },
    Dut1Sample {
        mjd: 44377,
        dut1_seconds: 0.2950249,
    },
    Dut1Sample {
        mjd: 44392,
        dut1_seconds: 0.2626371,
    },
    Dut1Sample {
        mjd: 44407,
        dut1_seconds: 0.2325023,
    },
    Dut1Sample {
        mjd: 44421,
        dut1_seconds: 0.2075326,
    },
    Dut1Sample {
        mjd: 44422,
        dut1_seconds: 0.2058245,
    },
    Dut1Sample {
        mjd: 44437,
        dut1_seconds: 0.1809647,
    },
    Dut1Sample {
        mjd: 44452,
        dut1_seconds: 0.1556700,
    },
    Dut1Sample {
        mjd: 44467,
        dut1_seconds: 0.1320323,
    },
    Dut1Sample {
        mjd: 44482,
        dut1_seconds: 0.1016295,
    },
    Dut1Sample {
        mjd: 44497,
        dut1_seconds: 0.0698829,
    },
    Dut1Sample {
        mjd: 44512,
        dut1_seconds: 0.0324722,
    },
    Dut1Sample {
        mjd: 44527,
        dut1_seconds: -0.0023645,
    },
    Dut1Sample {
        mjd: 44542,
        dut1_seconds: -0.0432471,
    },
    Dut1Sample {
        mjd: 44557,
        dut1_seconds: -0.0785807,
    },
    Dut1Sample {
        mjd: 44572,
        dut1_seconds: -0.1178743,
    },
    Dut1Sample {
        mjd: 44587,
        dut1_seconds: -0.1522099,
    },
    Dut1Sample {
        mjd: 44602,
        dut1_seconds: -0.1893524,
    },
    Dut1Sample {
        mjd: 44605,
        dut1_seconds: -0.1964497,
    },
    Dut1Sample {
        mjd: 44617,
        dut1_seconds: -0.2248060,
    },
    Dut1Sample {
        mjd: 44632,
        dut1_seconds: -0.2611195,
    },
    Dut1Sample {
        mjd: 44647,
        dut1_seconds: -0.2939090,
    },
    Dut1Sample {
        mjd: 44662,
        dut1_seconds: -0.3280904,
    },
    Dut1Sample {
        mjd: 44677,
        dut1_seconds: -0.3712119,
    },
    Dut1Sample {
        mjd: 44692,
        dut1_seconds: -0.4075603,
    },
    Dut1Sample {
        mjd: 44707,
        dut1_seconds: -0.4482257,
    },
    Dut1Sample {
        mjd: 44722,
        dut1_seconds: -0.4883240,
    },
    Dut1Sample {
        mjd: 44737,
        dut1_seconds: -0.5278494,
    },
    Dut1Sample {
        mjd: 44752,
        dut1_seconds: -0.5623417,
    },
    Dut1Sample {
        mjd: 44767,
        dut1_seconds: -0.5974380,
    },
    Dut1Sample {
        mjd: 44782,
        dut1_seconds: -0.6229823,
    },
    Dut1Sample {
        mjd: 44785,
        dut1_seconds: -0.6277815,
    },
    Dut1Sample {
        mjd: 44786,
        dut1_seconds: 0.3709024,
    },
    Dut1Sample {
        mjd: 44797,
        dut1_seconds: 0.3561855,
    },
    Dut1Sample {
        mjd: 44812,
        dut1_seconds: 0.3380493,
    },
    Dut1Sample {
        mjd: 44827,
        dut1_seconds: 0.3143121,
    },
    Dut1Sample {
        mjd: 44842,
        dut1_seconds: 0.2912219,
    },
    Dut1Sample {
        mjd: 44857,
        dut1_seconds: 0.2703278,
    },
    Dut1Sample {
        mjd: 44872,
        dut1_seconds: 0.2382307,
    },
    Dut1Sample {
        mjd: 44887,
        dut1_seconds: 0.2048716,
    },
    Dut1Sample {
        mjd: 44902,
        dut1_seconds: 0.1676935,
    },
    Dut1Sample {
        mjd: 44917,
        dut1_seconds: 0.1339585,
    },
    Dut1Sample {
        mjd: 44932,
        dut1_seconds: 0.0983335,
    },
    Dut1Sample {
        mjd: 44947,
        dut1_seconds: 0.0668695,
    },
    Dut1Sample {
        mjd: 44962,
        dut1_seconds: 0.0325716,
    },
    Dut1Sample {
        mjd: 44970,
        dut1_seconds: 0.0174851,
    },
    Dut1Sample {
        mjd: 44977,
        dut1_seconds: 0.0002927,
    },
    Dut1Sample {
        mjd: 44992,
        dut1_seconds: -0.0300452,
    },
    Dut1Sample {
        mjd: 45007,
        dut1_seconds: -0.0595651,
    },
    Dut1Sample {
        mjd: 45022,
        dut1_seconds: -0.0910849,
    },
    Dut1Sample {
        mjd: 45037,
        dut1_seconds: -0.1293647,
    },
    Dut1Sample {
        mjd: 45052,
        dut1_seconds: -0.1619545,
    },
    Dut1Sample {
        mjd: 45067,
        dut1_seconds: -0.2029822,
    },
    Dut1Sample {
        mjd: 45082,
        dut1_seconds: -0.2402959,
    },
    Dut1Sample {
        mjd: 45097,
        dut1_seconds: -0.2817966,
    },
    Dut1Sample {
        mjd: 45112,
        dut1_seconds: -0.3137232,
    },
    Dut1Sample {
        mjd: 45127,
        dut1_seconds: -0.3467738,
    },
    Dut1Sample {
        mjd: 45142,
        dut1_seconds: -0.3750824,
    },
    Dut1Sample {
        mjd: 45150,
        dut1_seconds: -0.3891197,
    },
    Dut1Sample {
        mjd: 45151,
        dut1_seconds: 0.6092862,
    },
    Dut1Sample {
        mjd: 45157,
        dut1_seconds: 0.6024070,
    },
    Dut1Sample {
        mjd: 45172,
        dut1_seconds: 0.5798135,
    },
    Dut1Sample {
        mjd: 45187,
        dut1_seconds: 0.5615440,
    },
    Dut1Sample {
        mjd: 45202,
        dut1_seconds: 0.5372786,
    },
    Dut1Sample {
        mjd: 45217,
        dut1_seconds: 0.5082631,
    },
    Dut1Sample {
        mjd: 45232,
        dut1_seconds: 0.4726217,
    },
    Dut1Sample {
        mjd: 45247,
        dut1_seconds: 0.4394264,
    },
    Dut1Sample {
        mjd: 45262,
        dut1_seconds: 0.4044101,
    },
    Dut1Sample {
        mjd: 45277,
        dut1_seconds: 0.3711118,
    },
    Dut1Sample {
        mjd: 45292,
        dut1_seconds: 0.3347235,
    },
    Dut1Sample {
        mjd: 45307,
        dut1_seconds: 0.2977793,
    },
    Dut1Sample {
        mjd: 45322,
        dut1_seconds: 0.2610111,
    },
    Dut1Sample {
        mjd: 45335,
        dut1_seconds: 0.2274139,
    },
    Dut1Sample {
        mjd: 45337,
        dut1_seconds: 0.2221998,
    },
    Dut1Sample {
        mjd: 45352,
        dut1_seconds: 0.1841722,
    },
    Dut1Sample {
        mjd: 45367,
        dut1_seconds: 0.1357705,
    },
    Dut1Sample {
        mjd: 45382,
        dut1_seconds: 0.0937352,
    },
    Dut1Sample {
        mjd: 45397,
        dut1_seconds: 0.0467206,
    },
    Dut1Sample {
        mjd: 45412,
        dut1_seconds: 0.0044712,
    },
    Dut1Sample {
        mjd: 45427,
        dut1_seconds: -0.0413914,
    },
    Dut1Sample {
        mjd: 45442,
        dut1_seconds: -0.0832528,
    },
    Dut1Sample {
        mjd: 45457,
        dut1_seconds: -0.1224207,
    },
    Dut1Sample {
        mjd: 45472,
        dut1_seconds: -0.1586395,
    },
    Dut1Sample {
        mjd: 45487,
        dut1_seconds: -0.1925776,
    },
    Dut1Sample {
        mjd: 45502,
        dut1_seconds: -0.2255070,
    },
    Dut1Sample {
        mjd: 45515,
        dut1_seconds: -0.2482162,
    },
    Dut1Sample {
        mjd: 45516,
        dut1_seconds: 0.7503454,
    },
    Dut1Sample {
        mjd: 45517,
        dut1_seconds: 0.7487712,
    },
    Dut1Sample {
        mjd: 45532,
        dut1_seconds: 0.7267334,
    },
    Dut1Sample {
        mjd: 45547,
        dut1_seconds: 0.7064435,
    },
    Dut1Sample {
        mjd: 45562,
        dut1_seconds: 0.6797436,
    },
    Dut1Sample {
        mjd: 45577,
        dut1_seconds: 0.6556452,
    },
    Dut1Sample {
        mjd: 45592,
        dut1_seconds: 0.6279028,
    },
    Dut1Sample {
        mjd: 45607,
        dut1_seconds: 0.6014558,
    },
    Dut1Sample {
        mjd: 45622,
        dut1_seconds: 0.5685858,
    },
    Dut1Sample {
        mjd: 45637,
        dut1_seconds: 0.5372935,
    },
    Dut1Sample {
        mjd: 45652,
        dut1_seconds: 0.4990392,
    },
    Dut1Sample {
        mjd: 45667,
        dut1_seconds: 0.4637758,
    },
    Dut1Sample {
        mjd: 45682,
        dut1_seconds: 0.4337070,
    },
    Dut1Sample {
        mjd: 45697,
        dut1_seconds: 0.4019680,
    },
    Dut1Sample {
        mjd: 45700,
        dut1_seconds: 0.3975740,
    },
    Dut1Sample {
        mjd: 45712,
        dut1_seconds: 0.3771623,
    },
    Dut1Sample {
        mjd: 45727,
        dut1_seconds: 0.3510288,
    },
    Dut1Sample {
        mjd: 45742,
        dut1_seconds: 0.3304473,
    },
    Dut1Sample {
        mjd: 45757,
        dut1_seconds: 0.3049293,
    },
    Dut1Sample {
        mjd: 45772,
        dut1_seconds: 0.2790423,
    },
    Dut1Sample {
        mjd: 45787,
        dut1_seconds: 0.2475145,
    },
    Dut1Sample {
        mjd: 45802,
        dut1_seconds: 0.2198286,
    },
    Dut1Sample {
        mjd: 45817,
        dut1_seconds: 0.1883711,
    },
    Dut1Sample {
        mjd: 45832,
        dut1_seconds: 0.1602772,
    },
    Dut1Sample {
        mjd: 45847,
        dut1_seconds: 0.1369368,
    },
    Dut1Sample {
        mjd: 45862,
        dut1_seconds: 0.1167467,
    },
    Dut1Sample {
        mjd: 45877,
        dut1_seconds: 0.1017941,
    },
    Dut1Sample {
        mjd: 45882,
        dut1_seconds: 0.0983038,
    },
    Dut1Sample {
        mjd: 45892,
        dut1_seconds: 0.0901208,
    },
    Dut1Sample {
        mjd: 45907,
        dut1_seconds: 0.0815395,
    },
    Dut1Sample {
        mjd: 45922,
        dut1_seconds: 0.0671662,
    },
    Dut1Sample {
        mjd: 45937,
        dut1_seconds: 0.0503707,
    },
    Dut1Sample {
        mjd: 45952,
        dut1_seconds: 0.0284570,
    },
    Dut1Sample {
        mjd: 45967,
        dut1_seconds: 0.0070202,
    },
    Dut1Sample {
        mjd: 45982,
        dut1_seconds: -0.0201010,
    },
    Dut1Sample {
        mjd: 45997,
        dut1_seconds: -0.0470897,
    },
    Dut1Sample {
        mjd: 46012,
        dut1_seconds: -0.0742051,
    },
    Dut1Sample {
        mjd: 46027,
        dut1_seconds: -0.0999144,
    },
    Dut1Sample {
        mjd: 46042,
        dut1_seconds: -0.1237615,
    },
    Dut1Sample {
        mjd: 46057,
        dut1_seconds: -0.1457363,
    },
    Dut1Sample {
        mjd: 46066,
        dut1_seconds: -0.1591277,
    },
    Dut1Sample {
        mjd: 46072,
        dut1_seconds: -0.1681708,
    },
    Dut1Sample {
        mjd: 46087,
        dut1_seconds: -0.1924547,
    },
    Dut1Sample {
        mjd: 46102,
        dut1_seconds: -0.2116852,
    },
    Dut1Sample {
        mjd: 46117,
        dut1_seconds: -0.2344759,
    },
    Dut1Sample {
        mjd: 46132,
        dut1_seconds: -0.2592784,
    },
    Dut1Sample {
        mjd: 46147,
        dut1_seconds: -0.2902467,
    },
    Dut1Sample {
        mjd: 46162,
        dut1_seconds: -0.3193982,
    },
    Dut1Sample {
        mjd: 46177,
        dut1_seconds: -0.3470114,
    },
    Dut1Sample {
        mjd: 46192,
        dut1_seconds: -0.3753529,
    },
    Dut1Sample {
        mjd: 46207,
        dut1_seconds: -0.3979149,
    },
    Dut1Sample {
        mjd: 46222,
        dut1_seconds: -0.4206800,
    },
    Dut1Sample {
        mjd: 46237,
        dut1_seconds: -0.4380512,
    },
    Dut1Sample {
        mjd: 46246,
        dut1_seconds: -0.4506530,
    },
    Dut1Sample {
        mjd: 46247,
        dut1_seconds: 0.5485462,
    },
    Dut1Sample {
        mjd: 46252,
        dut1_seconds: 0.5460872,
    },
    Dut1Sample {
        mjd: 46267,
        dut1_seconds: 0.5388658,
    },
    Dut1Sample {
        mjd: 46282,
        dut1_seconds: 0.5275790,
    },
    Dut1Sample {
        mjd: 46297,
        dut1_seconds: 0.5172210,
    },
    Dut1Sample {
        mjd: 46312,
        dut1_seconds: 0.5024439,
    },
    Dut1Sample {
        mjd: 46327,
        dut1_seconds: 0.4839906,
    },
    Dut1Sample {
        mjd: 46342,
        dut1_seconds: 0.4620649,
    },
    Dut1Sample {
        mjd: 46357,
        dut1_seconds: 0.4347704,
    },
    Dut1Sample {
        mjd: 46372,
        dut1_seconds: 0.4079031,
    },
    Dut1Sample {
        mjd: 46387,
        dut1_seconds: 0.3808451,
    },
    Dut1Sample {
        mjd: 46402,
        dut1_seconds: 0.3560308,
    },
    Dut1Sample {
        mjd: 46417,
        dut1_seconds: 0.3296907,
    },
    Dut1Sample {
        mjd: 46431,
        dut1_seconds: 0.3135794,
    },
    Dut1Sample {
        mjd: 46432,
        dut1_seconds: 0.3122400,
    },
    Dut1Sample {
        mjd: 46447,
        dut1_seconds: 0.2900093,
    },
    Dut1Sample {
        mjd: 46462,
        dut1_seconds: 0.2678679,
    },
    Dut1Sample {
        mjd: 46477,
        dut1_seconds: 0.2431438,
    },
    Dut1Sample {
        mjd: 46492,
        dut1_seconds: 0.2229195,
    },
    Dut1Sample {
        mjd: 46507,
        dut1_seconds: 0.2041000,
    },
    Dut1Sample {
        mjd: 46522,
        dut1_seconds: 0.1831957,
    },
    Dut1Sample {
        mjd: 46537,
        dut1_seconds: 0.1599456,
    },
    Dut1Sample {
        mjd: 46552,
        dut1_seconds: 0.1350552,
    },
    Dut1Sample {
        mjd: 46567,
        dut1_seconds: 0.1121469,
    },
    Dut1Sample {
        mjd: 46582,
        dut1_seconds: 0.0928265,
    },
    Dut1Sample {
        mjd: 46597,
        dut1_seconds: 0.0845223,
    },
    Dut1Sample {
        mjd: 46612,
        dut1_seconds: 0.0708030,
    },
    Dut1Sample {
        mjd: 46627,
        dut1_seconds: 0.0611064,
    },
    Dut1Sample {
        mjd: 46642,
        dut1_seconds: 0.0514235,
    },
    Dut1Sample {
        mjd: 46657,
        dut1_seconds: 0.0422600,
    },
    Dut1Sample {
        mjd: 46672,
        dut1_seconds: 0.0312541,
    },
    Dut1Sample {
        mjd: 46687,
        dut1_seconds: 0.0175432,
    },
    Dut1Sample {
        mjd: 46702,
        dut1_seconds: -0.0027285,
    },
    Dut1Sample {
        mjd: 46717,
        dut1_seconds: -0.0278952,
    },
    Dut1Sample {
        mjd: 46732,
        dut1_seconds: -0.0514171,
    },
    Dut1Sample {
        mjd: 46747,
        dut1_seconds: -0.0748217,
    },
    Dut1Sample {
        mjd: 46762,
        dut1_seconds: -0.0947921,
    },
    Dut1Sample {
        mjd: 46777,
        dut1_seconds: -0.1157574,
    },
    Dut1Sample {
        mjd: 46792,
        dut1_seconds: -0.1339428,
    },
    Dut1Sample {
        mjd: 46796,
        dut1_seconds: -0.1381360,
    },
    Dut1Sample {
        mjd: 46807,
        dut1_seconds: -0.1537449,
    },
    Dut1Sample {
        mjd: 46822,
        dut1_seconds: -0.1709136,
    },
    Dut1Sample {
        mjd: 46837,
        dut1_seconds: -0.1911121,
    },
    Dut1Sample {
        mjd: 46852,
        dut1_seconds: -0.2151490,
    },
    Dut1Sample {
        mjd: 46867,
        dut1_seconds: -0.2427847,
    },
    Dut1Sample {
        mjd: 46882,
        dut1_seconds: -0.2703799,
    },
    Dut1Sample {
        mjd: 46897,
        dut1_seconds: -0.2949740,
    },
    Dut1Sample {
        mjd: 46912,
        dut1_seconds: -0.3207826,
    },
    Dut1Sample {
        mjd: 46927,
        dut1_seconds: -0.3421676,
    },
    Dut1Sample {
        mjd: 46942,
        dut1_seconds: -0.3639827,
    },
    Dut1Sample {
        mjd: 46957,
        dut1_seconds: -0.3808239,
    },
    Dut1Sample {
        mjd: 46972,
        dut1_seconds: -0.3951871,
    },
    Dut1Sample {
        mjd: 46977,
        dut1_seconds: -0.3971032,
    },
    Dut1Sample {
        mjd: 46987,
        dut1_seconds: -0.4043692,
    },
    Dut1Sample {
        mjd: 47002,
        dut1_seconds: -0.4126292,
    },
    Dut1Sample {
        mjd: 47017,
        dut1_seconds: -0.4207083,
    },
    Dut1Sample {
        mjd: 47032,
        dut1_seconds: -0.4329186,
    },
    Dut1Sample {
        mjd: 47047,
        dut1_seconds: -0.4515745,
    },
    Dut1Sample {
        mjd: 47062,
        dut1_seconds: -0.4713109,
    },
    Dut1Sample {
        mjd: 47077,
        dut1_seconds: -0.4971176,
    },
    Dut1Sample {
        mjd: 47092,
        dut1_seconds: -0.5207460,
    },
    Dut1Sample {
        mjd: 47107,
        dut1_seconds: -0.5464524,
    },
    Dut1Sample {
        mjd: 47122,
        dut1_seconds: -0.5713960,
    },
    Dut1Sample {
        mjd: 47137,
        dut1_seconds: -0.5960867,
    },
    Dut1Sample {
        mjd: 47152,
        dut1_seconds: -0.6183299,
    },
    Dut1Sample {
        mjd: 47160,
        dut1_seconds: -0.6343282,
    },
    Dut1Sample {
        mjd: 47161,
        dut1_seconds: 0.3643032,
    },
    Dut1Sample {
        mjd: 47167,
        dut1_seconds: 0.3573085,
    },
    Dut1Sample {
        mjd: 47182,
        dut1_seconds: 0.3342608,
    },
    Dut1Sample {
        mjd: 47197,
        dut1_seconds: 0.3156343,
    },
    Dut1Sample {
        mjd: 47212,
        dut1_seconds: 0.2864618,
    },
    Dut1Sample {
        mjd: 47227,
        dut1_seconds: 0.2578153,
    },
    Dut1Sample {
        mjd: 47242,
        dut1_seconds: 0.2322135,
    },
    Dut1Sample {
        mjd: 47257,
        dut1_seconds: 0.2071556,
    },
    Dut1Sample {
        mjd: 47272,
        dut1_seconds: 0.1777422,
    },
    Dut1Sample {
        mjd: 47287,
        dut1_seconds: 0.1550834,
    },
    Dut1Sample {
        mjd: 47302,
        dut1_seconds: 0.1302455,
    },
    Dut1Sample {
        mjd: 47317,
        dut1_seconds: 0.1099224,
    },
    Dut1Sample {
        mjd: 47332,
        dut1_seconds: 0.0952359,
    },
    Dut1Sample {
        mjd: 47343,
        dut1_seconds: 0.0900860,
    },
    Dut1Sample {
        mjd: 47347,
        dut1_seconds: 0.0874064,
    },
    Dut1Sample {
        mjd: 47362,
        dut1_seconds: 0.0808443,
    },
    Dut1Sample {
        mjd: 47377,
        dut1_seconds: 0.0701828,
    },
    Dut1Sample {
        mjd: 47392,
        dut1_seconds: 0.0624521,
    },
    Dut1Sample {
        mjd: 47407,
        dut1_seconds: 0.0516183,
    },
    Dut1Sample {
        mjd: 47422,
        dut1_seconds: 0.0401888,
    },
    Dut1Sample {
        mjd: 47437,
        dut1_seconds: 0.0205859,
    },
    Dut1Sample {
        mjd: 47452,
        dut1_seconds: -0.0000686,
    },
    Dut1Sample {
        mjd: 47467,
        dut1_seconds: -0.0243163,
    },
    Dut1Sample {
        mjd: 47482,
        dut1_seconds: -0.0493800,
    },
    Dut1Sample {
        mjd: 47497,
        dut1_seconds: -0.0761291,
    },
    Dut1Sample {
        mjd: 47512,
        dut1_seconds: -0.0986126,
    },
    Dut1Sample {
        mjd: 47527,
        dut1_seconds: -0.1160556,
    },
    Dut1Sample {
        mjd: 47542,
        dut1_seconds: -0.1351102,
    },
    Dut1Sample {
        mjd: 47557,
        dut1_seconds: -0.1530787,
    },
    Dut1Sample {
        mjd: 47572,
        dut1_seconds: -0.1771013,
    },
    Dut1Sample {
        mjd: 47587,
        dut1_seconds: -0.1959839,
    },
    Dut1Sample {
        mjd: 47602,
        dut1_seconds: -0.2212825,
    },
    Dut1Sample {
        mjd: 47617,
        dut1_seconds: -0.2442768,
    },
    Dut1Sample {
        mjd: 47632,
        dut1_seconds: -0.2682687,
    },
    Dut1Sample {
        mjd: 47647,
        dut1_seconds: -0.2963832,
    },
    Dut1Sample {
        mjd: 47662,
        dut1_seconds: -0.3232654,
    },
    Dut1Sample {
        mjd: 47677,
        dut1_seconds: -0.3490706,
    },
    Dut1Sample {
        mjd: 47692,
        dut1_seconds: -0.3696678,
    },
    Dut1Sample {
        mjd: 47707,
        dut1_seconds: -0.3852669,
    },
    Dut1Sample {
        mjd: 47708,
        dut1_seconds: -0.3857166,
    },
    Dut1Sample {
        mjd: 47722,
        dut1_seconds: -0.3966238,
    },
    Dut1Sample {
        mjd: 47737,
        dut1_seconds: -0.4131556,
    },
    Dut1Sample {
        mjd: 47752,
        dut1_seconds: -0.4262609,
    },
    Dut1Sample {
        mjd: 47767,
        dut1_seconds: -0.4449549,
    },
    Dut1Sample {
        mjd: 47782,
        dut1_seconds: -0.4610621,
    },
    Dut1Sample {
        mjd: 47797,
        dut1_seconds: -0.4843916,
    },
    Dut1Sample {
        mjd: 47812,
        dut1_seconds: -0.5088249,
    },
    Dut1Sample {
        mjd: 47827,
        dut1_seconds: -0.5412487,
    },
    Dut1Sample {
        mjd: 47842,
        dut1_seconds: -0.5728520,
    },
    Dut1Sample {
        mjd: 47857,
        dut1_seconds: -0.6057459,
    },
    Dut1Sample {
        mjd: 47872,
        dut1_seconds: -0.6371124,
    },
    Dut1Sample {
        mjd: 47887,
        dut1_seconds: -0.6638671,
    },
    Dut1Sample {
        mjd: 47891,
        dut1_seconds: -0.6693785,
    },
    Dut1Sample {
        mjd: 47892,
        dut1_seconds: 0.3287825,
    },
    Dut1Sample {
        mjd: 47902,
        dut1_seconds: 0.3109442,
    },
    Dut1Sample {
        mjd: 47917,
        dut1_seconds: 0.2874632,
    },
    Dut1Sample {
        mjd: 47932,
        dut1_seconds: 0.2525185,
    },
    Dut1Sample {
        mjd: 47947,
        dut1_seconds: 0.2191300,
    },
    Dut1Sample {
        mjd: 47962,
        dut1_seconds: 0.1856317,
    },
    Dut1Sample {
        mjd: 47977,
        dut1_seconds: 0.1495189,
    },
    Dut1Sample {
        mjd: 47992,
        dut1_seconds: 0.1132835,
    },
    Dut1Sample {
        mjd: 48007,
        dut1_seconds: 0.0788514,
    },
    Dut1Sample {
        mjd: 48022,
        dut1_seconds: 0.0512084,
    },
    Dut1Sample {
        mjd: 48037,
        dut1_seconds: 0.0212240,
    },
    Dut1Sample {
        mjd: 48052,
        dut1_seconds: -0.0036780,
    },
    Dut1Sample {
        mjd: 48067,
        dut1_seconds: -0.0283507,
    },
    Dut1Sample {
        mjd: 48073,
        dut1_seconds: -0.0386182,
    },
    Dut1Sample {
        mjd: 48082,
        dut1_seconds: -0.0483365,
    },
    Dut1Sample {
        mjd: 48097,
        dut1_seconds: -0.0665620,
    },
    Dut1Sample {
        mjd: 48112,
        dut1_seconds: -0.0853874,
    },
    Dut1Sample {
        mjd: 48127,
        dut1_seconds: -0.1116687,
    },
    Dut1Sample {
        mjd: 48142,
        dut1_seconds: -0.1373192,
    },
    Dut1Sample {
        mjd: 48157,
        dut1_seconds: -0.1659379,
    },
    Dut1Sample {
        mjd: 48172,
        dut1_seconds: -0.1979523,
    },
    Dut1Sample {
        mjd: 48187,
        dut1_seconds: -0.2282294,
    },
    Dut1Sample {
        mjd: 48202,
        dut1_seconds: -0.2629512,
    },
    Dut1Sample {
        mjd: 48217,
        dut1_seconds: -0.2949660,
    },
    Dut1Sample {
        mjd: 48232,
        dut1_seconds: -0.3307760,
    },
    Dut1Sample {
        mjd: 48247,
        dut1_seconds: -0.3594607,
    },
    Dut1Sample {
        mjd: 48256,
        dut1_seconds: -0.3794423,
    },
    Dut1Sample {
        mjd: 48257,
        dut1_seconds: 0.6186828,
    },
    Dut1Sample {
        mjd: 48262,
        dut1_seconds: 0.6065210,
    },
    Dut1Sample {
        mjd: 48277,
        dut1_seconds: 0.5742257,
    },
    Dut1Sample {
        mjd: 48292,
        dut1_seconds: 0.5404712,
    },
    Dut1Sample {
        mjd: 48307,
        dut1_seconds: 0.5076129,
    },
    Dut1Sample {
        mjd: 48322,
        dut1_seconds: 0.4718568,
    },
    Dut1Sample {
        mjd: 48337,
        dut1_seconds: 0.4377613,
    },
    Dut1Sample {
        mjd: 48352,
        dut1_seconds: 0.4025079,
    },
    Dut1Sample {
        mjd: 48367,
        dut1_seconds: 0.3683572,
    },
    Dut1Sample {
        mjd: 48382,
        dut1_seconds: 0.3335490,
    },
    Dut1Sample {
        mjd: 48397,
        dut1_seconds: 0.2971983,
    },
    Dut1Sample {
        mjd: 48412,
        dut1_seconds: 0.2707957,
    },
    Dut1Sample {
        mjd: 48427,
        dut1_seconds: 0.2387967,
    },
    Dut1Sample {
        mjd: 48438,
        dut1_seconds: 0.2264704,
    },
    Dut1Sample {
        mjd: 48442,
        dut1_seconds: 0.2205155,
    },
    Dut1Sample {
        mjd: 48457,
        dut1_seconds: 0.2001946,
    },
    Dut1Sample {
        mjd: 48472,
        dut1_seconds: 0.1827375,
    },
    Dut1Sample {
        mjd: 48487,
        dut1_seconds: 0.1622642,
    },
    Dut1Sample {
        mjd: 48502,
        dut1_seconds: 0.1382942,
    },
    Dut1Sample {
        mjd: 48517,
        dut1_seconds: 0.1072833,
    },
    Dut1Sample {
        mjd: 48532,
        dut1_seconds: 0.0756196,
    },
    Dut1Sample {
        mjd: 48547,
        dut1_seconds: 0.0460465,
    },
    Dut1Sample {
        mjd: 48562,
        dut1_seconds: 0.0133230,
    },
    Dut1Sample {
        mjd: 48577,
        dut1_seconds: -0.0200402,
    },
    Dut1Sample {
        mjd: 48592,
        dut1_seconds: -0.0574772,
    },
    Dut1Sample {
        mjd: 48607,
        dut1_seconds: -0.0915463,
    },
    Dut1Sample {
        mjd: 48622,
        dut1_seconds: -0.1251370,
    },
    Dut1Sample {
        mjd: 48637,
        dut1_seconds: -0.1588208,
    },
    Dut1Sample {
        mjd: 48652,
        dut1_seconds: -0.1971609,
    },
    Dut1Sample {
        mjd: 48667,
        dut1_seconds: -0.2333530,
    },
    Dut1Sample {
        mjd: 48682,
        dut1_seconds: -0.2696843,
    },
    Dut1Sample {
        mjd: 48697,
        dut1_seconds: -0.3095111,
    },
    Dut1Sample {
        mjd: 48712,
        dut1_seconds: -0.3531769,
    },
    Dut1Sample {
        mjd: 48727,
        dut1_seconds: -0.3959059,
    },
    Dut1Sample {
        mjd: 48742,
        dut1_seconds: -0.4361237,
    },
    Dut1Sample {
        mjd: 48757,
        dut1_seconds: -0.4724516,
    },
    Dut1Sample {
        mjd: 48772,
        dut1_seconds: -0.5042703,
    },
    Dut1Sample {
        mjd: 48787,
        dut1_seconds: -0.5310998,
    },
    Dut1Sample {
        mjd: 48802,
        dut1_seconds: -0.5545201,
    },
    Dut1Sample {
        mjd: 48803,
        dut1_seconds: -0.5556970,
    },
    Dut1Sample {
        mjd: 48804,
        dut1_seconds: 0.4430464,
    },
    Dut1Sample {
        mjd: 48817,
        dut1_seconds: 0.4260099,
    },
    Dut1Sample {
        mjd: 48832,
        dut1_seconds: 0.4059475,
    },
    Dut1Sample {
        mjd: 48847,
        dut1_seconds: 0.3816180,
    },
    Dut1Sample {
        mjd: 48862,
        dut1_seconds: 0.3536857,
    },
    Dut1Sample {
        mjd: 48877,
        dut1_seconds: 0.3248790,
    },
    Dut1Sample {
        mjd: 48892,
        dut1_seconds: 0.2941814,
    },
    Dut1Sample {
        mjd: 48907,
        dut1_seconds: 0.2617618,
    },
    Dut1Sample {
        mjd: 48922,
        dut1_seconds: 0.2235011,
    },
    Dut1Sample {
        mjd: 48937,
        dut1_seconds: 0.1889635,
    },
    Dut1Sample {
        mjd: 48952,
        dut1_seconds: 0.1513950,
    },
    Dut1Sample {
        mjd: 48967,
        dut1_seconds: 0.1148708,
    },
    Dut1Sample {
        mjd: 48982,
        dut1_seconds: 0.0775113,
    },
    Dut1Sample {
        mjd: 48988,
        dut1_seconds: 0.0622007,
    },
    Dut1Sample {
        mjd: 48997,
        dut1_seconds: 0.0393690,
    },
    Dut1Sample {
        mjd: 49012,
        dut1_seconds: 0.0022156,
    },
    Dut1Sample {
        mjd: 49027,
        dut1_seconds: -0.0383756,
    },
    Dut1Sample {
        mjd: 49042,
        dut1_seconds: -0.0781271,
    },
    Dut1Sample {
        mjd: 49057,
        dut1_seconds: -0.1183214,
    },
    Dut1Sample {
        mjd: 49072,
        dut1_seconds: -0.1590743,
    },
    Dut1Sample {
        mjd: 49087,
        dut1_seconds: -0.2007596,
    },
    Dut1Sample {
        mjd: 49102,
        dut1_seconds: -0.2424404,
    },
    Dut1Sample {
        mjd: 49117,
        dut1_seconds: -0.2857310,
    },
    Dut1Sample {
        mjd: 49132,
        dut1_seconds: -0.3215069,
    },
    Dut1Sample {
        mjd: 49147,
        dut1_seconds: -0.3566801,
    },
    Dut1Sample {
        mjd: 49162,
        dut1_seconds: -0.3865791,
    },
    Dut1Sample {
        mjd: 49168,
        dut1_seconds: -0.3993935,
    },
    Dut1Sample {
        mjd: 49169,
        dut1_seconds: 0.5990390,
    },
    Dut1Sample {
        mjd: 49177,
        dut1_seconds: 0.5870605,
    },
    Dut1Sample {
        mjd: 49192,
        dut1_seconds: 0.5630648,
    },
    Dut1Sample {
        mjd: 49207,
        dut1_seconds: 0.5365085,
    },
    Dut1Sample {
        mjd: 49222,
        dut1_seconds: 0.5070763,
    },
    Dut1Sample {
        mjd: 49237,
        dut1_seconds: 0.4791704,
    },
    Dut1Sample {
        mjd: 49252,
        dut1_seconds: 0.4455426,
    },
    Dut1Sample {
        mjd: 49267,
        dut1_seconds: 0.4121732,
    },
    Dut1Sample {
        mjd: 49282,
        dut1_seconds: 0.3715587,
    },
    Dut1Sample {
        mjd: 49297,
        dut1_seconds: 0.3341530,
    },
    Dut1Sample {
        mjd: 49312,
        dut1_seconds: 0.2950823,
    },
    Dut1Sample {
        mjd: 49327,
        dut1_seconds: 0.2626478,
    },
    Dut1Sample {
        mjd: 49342,
        dut1_seconds: 0.2251840,
    },
    Dut1Sample {
        mjd: 49353,
        dut1_seconds: 0.1995153,
    },
    Dut1Sample {
        mjd: 49357,
        dut1_seconds: 0.1885064,
    },
    Dut1Sample {
        mjd: 49372,
        dut1_seconds: 0.1552213,
    },
    Dut1Sample {
        mjd: 49387,
        dut1_seconds: 0.1203683,
    },
    Dut1Sample {
        mjd: 49402,
        dut1_seconds: 0.0881040,
    },
    Dut1Sample {
        mjd: 49417,
        dut1_seconds: 0.0468355,
    },
    Dut1Sample {
        mjd: 49432,
        dut1_seconds: 0.0107808,
    },
    Dut1Sample {
        mjd: 49447,
        dut1_seconds: -0.0298665,
    },
    Dut1Sample {
        mjd: 49462,
        dut1_seconds: -0.0658317,
    },
    Dut1Sample {
        mjd: 49477,
        dut1_seconds: -0.1067703,
    },
    Dut1Sample {
        mjd: 49492,
        dut1_seconds: -0.1426420,
    },
    Dut1Sample {
        mjd: 49507,
        dut1_seconds: -0.1749060,
    },
    Dut1Sample {
        mjd: 49522,
        dut1_seconds: -0.2009679,
    },
    Dut1Sample {
        mjd: 49533,
        dut1_seconds: -0.2160243,
    },
    Dut1Sample {
        mjd: 49534,
        dut1_seconds: 0.7828225,
    },
    Dut1Sample {
        mjd: 49537,
        dut1_seconds: 0.7797054,
    },
    Dut1Sample {
        mjd: 49552,
        dut1_seconds: 0.7582003,
    },
    Dut1Sample {
        mjd: 49567,
        dut1_seconds: 0.7377386,
    },
    Dut1Sample {
        mjd: 49582,
        dut1_seconds: 0.7159650,
    },
    Dut1Sample {
        mjd: 49597,
        dut1_seconds: 0.6923600,
    },
    Dut1Sample {
        mjd: 49612,
        dut1_seconds: 0.6576649,
    },
    Dut1Sample {
        mjd: 49627,
        dut1_seconds: 0.6238314,
    },
    Dut1Sample {
        mjd: 49642,
        dut1_seconds: 0.5856458,
    },
    Dut1Sample {
        mjd: 49657,
        dut1_seconds: 0.5515702,
    },
    Dut1Sample {
        mjd: 49672,
        dut1_seconds: 0.5138327,
    },
    Dut1Sample {
        mjd: 49687,
        dut1_seconds: 0.4781599,
    },
    Dut1Sample {
        mjd: 49702,
        dut1_seconds: 0.4421792,
    },
    Dut1Sample {
        mjd: 49717,
        dut1_seconds: 0.4013315,
    },
    Dut1Sample {
        mjd: 49718,
        dut1_seconds: 0.3986990,
    },
    Dut1Sample {
        mjd: 49732,
        dut1_seconds: 0.3626235,
    },
    Dut1Sample {
        mjd: 49747,
        dut1_seconds: 0.3233431,
    },
    Dut1Sample {
        mjd: 49762,
        dut1_seconds: 0.2853834,
    },
    Dut1Sample {
        mjd: 49777,
        dut1_seconds: 0.2453760,
    },
    Dut1Sample {
        mjd: 49792,
        dut1_seconds: 0.2021109,
    },
    Dut1Sample {
        mjd: 49807,
        dut1_seconds: 0.1591670,
    },
    Dut1Sample {
        mjd: 49822,
        dut1_seconds: 0.1181601,
    },
    Dut1Sample {
        mjd: 49837,
        dut1_seconds: 0.0759969,
    },
    Dut1Sample {
        mjd: 49852,
        dut1_seconds: 0.0361489,
    },
    Dut1Sample {
        mjd: 49867,
        dut1_seconds: 0.0007603,
    },
    Dut1Sample {
        mjd: 49882,
        dut1_seconds: -0.0320563,
    },
    Dut1Sample {
        mjd: 49897,
        dut1_seconds: -0.0587999,
    },
    Dut1Sample {
        mjd: 49899,
        dut1_seconds: -0.0613683,
    },
    Dut1Sample {
        mjd: 49912,
        dut1_seconds: -0.0820295,
    },
    Dut1Sample {
        mjd: 49927,
        dut1_seconds: -0.1003260,
    },
    Dut1Sample {
        mjd: 49942,
        dut1_seconds: -0.1219099,
    },
    Dut1Sample {
        mjd: 49957,
        dut1_seconds: -0.1454474,
    },
    Dut1Sample {
        mjd: 49972,
        dut1_seconds: -0.1773911,
    },
    Dut1Sample {
        mjd: 49987,
        dut1_seconds: -0.2100191,
    },
    Dut1Sample {
        mjd: 50002,
        dut1_seconds: -0.2469678,
    },
    Dut1Sample {
        mjd: 50017,
        dut1_seconds: -0.2800753,
    },
    Dut1Sample {
        mjd: 50032,
        dut1_seconds: -0.3162471,
    },
    Dut1Sample {
        mjd: 50047,
        dut1_seconds: -0.3546519,
    },
    Dut1Sample {
        mjd: 50062,
        dut1_seconds: -0.3913318,
    },
    Dut1Sample {
        mjd: 50077,
        dut1_seconds: -0.4298180,
    },
    Dut1Sample {
        mjd: 50082,
        dut1_seconds: -0.4425527,
    },
    Dut1Sample {
        mjd: 50083,
        dut1_seconds: 0.5553985,
    },
    Dut1Sample {
        mjd: 50092,
        dut1_seconds: 0.5399546,
    },
    Dut1Sample {
        mjd: 50107,
        dut1_seconds: 0.5105340,
    },
    Dut1Sample {
        mjd: 50122,
        dut1_seconds: 0.4849195,
    },
    Dut1Sample {
        mjd: 50137,
        dut1_seconds: 0.4517026,
    },
    Dut1Sample {
        mjd: 50152,
        dut1_seconds: 0.4190080,
    },
    Dut1Sample {
        mjd: 50167,
        dut1_seconds: 0.3847021,
    },
    Dut1Sample {
        mjd: 50182,
        dut1_seconds: 0.3514108,
    },
    Dut1Sample {
        mjd: 50197,
        dut1_seconds: 0.3174493,
    },
    Dut1Sample {
        mjd: 50212,
        dut1_seconds: 0.2819823,
    },
    Dut1Sample {
        mjd: 50227,
        dut1_seconds: 0.2494345,
    },
    Dut1Sample {
        mjd: 50242,
        dut1_seconds: 0.2218242,
    },
    Dut1Sample {
        mjd: 50257,
        dut1_seconds: 0.1985424,
    },
    Dut1Sample {
        mjd: 50265,
        dut1_seconds: 0.1871266,
    },
    Dut1Sample {
        mjd: 50272,
        dut1_seconds: 0.1777093,
    },
    Dut1Sample {
        mjd: 50287,
        dut1_seconds: 0.1620234,
    },
    Dut1Sample {
        mjd: 50302,
        dut1_seconds: 0.1410129,
    },
    Dut1Sample {
        mjd: 50317,
        dut1_seconds: 0.1269977,
    },
    Dut1Sample {
        mjd: 50332,
        dut1_seconds: 0.1065242,
    },
    Dut1Sample {
        mjd: 50347,
        dut1_seconds: 0.0844928,
    },
    Dut1Sample {
        mjd: 50362,
        dut1_seconds: 0.0555995,
    },
    Dut1Sample {
        mjd: 50377,
        dut1_seconds: 0.0261300,
    },
    Dut1Sample {
        mjd: 50392,
        dut1_seconds: -0.0039977,
    },
    Dut1Sample {
        mjd: 50407,
        dut1_seconds: -0.0347240,
    },
    Dut1Sample {
        mjd: 50422,
        dut1_seconds: -0.0611154,
    },
    Dut1Sample {
        mjd: 50437,
        dut1_seconds: -0.0892784,
    },
    Dut1Sample {
        mjd: 50449,
        dut1_seconds: -0.1110800,
    },
    Dut1Sample {
        mjd: 50452,
        dut1_seconds: -0.1170319,
    },
    Dut1Sample {
        mjd: 50467,
        dut1_seconds: -0.1467974,
    },
    Dut1Sample {
        mjd: 50482,
        dut1_seconds: -0.1693031,
    },
    Dut1Sample {
        mjd: 50497,
        dut1_seconds: -0.1949773,
    },
    Dut1Sample {
        mjd: 50512,
        dut1_seconds: -0.2237459,
    },
    Dut1Sample {
        mjd: 50527,
        dut1_seconds: -0.2615780,
    },
    Dut1Sample {
        mjd: 50542,
        dut1_seconds: -0.2992940,
    },
    Dut1Sample {
        mjd: 50557,
        dut1_seconds: -0.3366330,
    },
    Dut1Sample {
        mjd: 50572,
        dut1_seconds: -0.3694465,
    },
    Dut1Sample {
        mjd: 50587,
        dut1_seconds: -0.4012155,
    },
    Dut1Sample {
        mjd: 50602,
        dut1_seconds: -0.4343194,
    },
    Dut1Sample {
        mjd: 50617,
        dut1_seconds: -0.4580630,
    },
    Dut1Sample {
        mjd: 50629,
        dut1_seconds: -0.4721549,
    },
    Dut1Sample {
        mjd: 50630,
        dut1_seconds: 0.5269061,
    },
    Dut1Sample {
        mjd: 50632,
        dut1_seconds: 0.5254863,
    },
    Dut1Sample {
        mjd: 50647,
        dut1_seconds: 0.5122648,
    },
    Dut1Sample {
        mjd: 50662,
        dut1_seconds: 0.4885646,
    },
    Dut1Sample {
        mjd: 50677,
        dut1_seconds: 0.4686736,
    },
    Dut1Sample {
        mjd: 50692,
        dut1_seconds: 0.4456585,
    },
    Dut1Sample {
        mjd: 50707,
        dut1_seconds: 0.4216823,
    },
    Dut1Sample {
        mjd: 50722,
        dut1_seconds: 0.3913789,
    },
    Dut1Sample {
        mjd: 50737,
        dut1_seconds: 0.3594396,
    },
    Dut1Sample {
        mjd: 50752,
        dut1_seconds: 0.3294632,
    },
    Dut1Sample {
        mjd: 50767,
        dut1_seconds: 0.2949574,
    },
    Dut1Sample {
        mjd: 50782,
        dut1_seconds: 0.2708626,
    },
    Dut1Sample {
        mjd: 50797,
        dut1_seconds: 0.2438843,
    },
    Dut1Sample {
        mjd: 50812,
        dut1_seconds: 0.2209343,
    },
    Dut1Sample {
        mjd: 50814,
        dut1_seconds: 0.2181232,
    },
    Dut1Sample {
        mjd: 50827,
        dut1_seconds: 0.1959617,
    },
    Dut1Sample {
        mjd: 50842,
        dut1_seconds: 0.1697355,
    },
    Dut1Sample {
        mjd: 50857,
        dut1_seconds: 0.1361693,
    },
    Dut1Sample {
        mjd: 50872,
        dut1_seconds: 0.1059719,
    },
    Dut1Sample {
        mjd: 50887,
        dut1_seconds: 0.0737496,
    },
    Dut1Sample {
        mjd: 50902,
        dut1_seconds: 0.0422759,
    },
    Dut1Sample {
        mjd: 50917,
        dut1_seconds: 0.0130560,
    },
    Dut1Sample {
        mjd: 50932,
        dut1_seconds: -0.0176499,
    },
    Dut1Sample {
        mjd: 50947,
        dut1_seconds: -0.0438236,
    },
    Dut1Sample {
        mjd: 50962,
        dut1_seconds: -0.0719439,
    },
    Dut1Sample {
        mjd: 50977,
        dut1_seconds: -0.0880944,
    },
    Dut1Sample {
        mjd: 50992,
        dut1_seconds: -0.0986826,
    },
    Dut1Sample {
        mjd: 50995,
        dut1_seconds: -0.1003882,
    },
    Dut1Sample {
        mjd: 51007,
        dut1_seconds: -0.1040396,
    },
    Dut1Sample {
        mjd: 51022,
        dut1_seconds: -0.1102088,
    },
    Dut1Sample {
        mjd: 51037,
        dut1_seconds: -0.1183126,
    },
    Dut1Sample {
        mjd: 51052,
        dut1_seconds: -0.1257290,
    },
    Dut1Sample {
        mjd: 51067,
        dut1_seconds: -0.1396685,
    },
    Dut1Sample {
        mjd: 51082,
        dut1_seconds: -0.1537460,
    },
    Dut1Sample {
        mjd: 51097,
        dut1_seconds: -0.1743481,
    },
    Dut1Sample {
        mjd: 51112,
        dut1_seconds: -0.1945440,
    },
    Dut1Sample {
        mjd: 51127,
        dut1_seconds: -0.2191245,
    },
    Dut1Sample {
        mjd: 51142,
        dut1_seconds: -0.2397993,
    },
    Dut1Sample {
        mjd: 51157,
        dut1_seconds: -0.2612288,
    },
    Dut1Sample {
        mjd: 51172,
        dut1_seconds: -0.2747282,
    },
    Dut1Sample {
        mjd: 51178,
        dut1_seconds: -0.2823296,
    },
    Dut1Sample {
        mjd: 51179,
        dut1_seconds: 0.7166654,
    },
    Dut1Sample {
        mjd: 51187,
        dut1_seconds: 0.7091033,
    },
    Dut1Sample {
        mjd: 51202,
        dut1_seconds: 0.6960187,
    },
    Dut1Sample {
        mjd: 51217,
        dut1_seconds: 0.6770939,
    },
    Dut1Sample {
        mjd: 51232,
        dut1_seconds: 0.6580355,
    },
    Dut1Sample {
        mjd: 51247,
        dut1_seconds: 0.6439624,
    },
    Dut1Sample {
        mjd: 51262,
        dut1_seconds: 0.6251266,
    },
    Dut1Sample {
        mjd: 51277,
        dut1_seconds: 0.6062074,
    },
    Dut1Sample {
        mjd: 51292,
        dut1_seconds: 0.5834091,
    },
    Dut1Sample {
        mjd: 51307,
        dut1_seconds: 0.5661286,
    },
    Dut1Sample {
        mjd: 51322,
        dut1_seconds: 0.5471809,
    },
    Dut1Sample {
        mjd: 51337,
        dut1_seconds: 0.5341026,
    },
    Dut1Sample {
        mjd: 51352,
        dut1_seconds: 0.5207012,
    },
    Dut1Sample {
        mjd: 51360,
        dut1_seconds: 0.5198277,
    },
    Dut1Sample {
        mjd: 51367,
        dut1_seconds: 0.5175410,
    },
    Dut1Sample {
        mjd: 51382,
        dut1_seconds: 0.5113577,
    },
    Dut1Sample {
        mjd: 51397,
        dut1_seconds: 0.5058757,
    },
    Dut1Sample {
        mjd: 51412,
        dut1_seconds: 0.4994065,
    },
    Dut1Sample {
        mjd: 51427,
        dut1_seconds: 0.4873878,
    },
    Dut1Sample {
        mjd: 51442,
        dut1_seconds: 0.4790470,
    },
    Dut1Sample {
        mjd: 51457,
        dut1_seconds: 0.4651447,
    },
    Dut1Sample {
        mjd: 51472,
        dut1_seconds: 0.4493650,
    },
    Dut1Sample {
        mjd: 51487,
        dut1_seconds: 0.4263947,
    },
    Dut1Sample {
        mjd: 51502,
        dut1_seconds: 0.4057377,
    },
    Dut1Sample {
        mjd: 51517,
        dut1_seconds: 0.3861665,
    },
    Dut1Sample {
        mjd: 51532,
        dut1_seconds: 0.3694332,
    },
    Dut1Sample {
        mjd: 51544,
        dut1_seconds: 0.3554724,
    },
    Dut1Sample {
        mjd: 51547,
        dut1_seconds: 0.3532612,
    },
    Dut1Sample {
        mjd: 51562,
        dut1_seconds: 0.3416146,
    },
    Dut1Sample {
        mjd: 51577,
        dut1_seconds: 0.3271754,
    },
    Dut1Sample {
        mjd: 51592,
        dut1_seconds: 0.3145642,
    },
    Dut1Sample {
        mjd: 51607,
        dut1_seconds: 0.3017084,
    },
    Dut1Sample {
        mjd: 51622,
        dut1_seconds: 0.2857867,
    },
    Dut1Sample {
        mjd: 51637,
        dut1_seconds: 0.2744845,
    },
    Dut1Sample {
        mjd: 51652,
        dut1_seconds: 0.2573913,
    },
    Dut1Sample {
        mjd: 51667,
        dut1_seconds: 0.2417580,
    },
    Dut1Sample {
        mjd: 51682,
        dut1_seconds: 0.2249338,
    },
    Dut1Sample {
        mjd: 51697,
        dut1_seconds: 0.2141622,
    },
    Dut1Sample {
        mjd: 51712,
        dut1_seconds: 0.2060929,
    },
    Dut1Sample {
        mjd: 51726,
        dut1_seconds: 0.2041218,
    },
    Dut1Sample {
        mjd: 51727,
        dut1_seconds: 0.2041252,
    },
    Dut1Sample {
        mjd: 51742,
        dut1_seconds: 0.1999494,
    },
    Dut1Sample {
        mjd: 51757,
        dut1_seconds: 0.2007671,
    },
    Dut1Sample {
        mjd: 51772,
        dut1_seconds: 0.1999249,
    },
    Dut1Sample {
        mjd: 51787,
        dut1_seconds: 0.1911377,
    },
    Dut1Sample {
        mjd: 51802,
        dut1_seconds: 0.1860624,
    },
    Dut1Sample {
        mjd: 51817,
        dut1_seconds: 0.1756017,
    },
    Dut1Sample {
        mjd: 51832,
        dut1_seconds: 0.1645926,
    },
    Dut1Sample {
        mjd: 51847,
        dut1_seconds: 0.1459339,
    },
    Dut1Sample {
        mjd: 51862,
        dut1_seconds: 0.1303865,
    },
    Dut1Sample {
        mjd: 51877,
        dut1_seconds: 0.1180502,
    },
    Dut1Sample {
        mjd: 51892,
        dut1_seconds: 0.1039422,
    },
    Dut1Sample {
        mjd: 51907,
        dut1_seconds: 0.0945616,
    },
    Dut1Sample {
        mjd: 51910,
        dut1_seconds: 0.0932256,
    },
    Dut1Sample {
        mjd: 51922,
        dut1_seconds: 0.0852531,
    },
    Dut1Sample {
        mjd: 51937,
        dut1_seconds: 0.0793644,
    },
    Dut1Sample {
        mjd: 51952,
        dut1_seconds: 0.0722017,
    },
    Dut1Sample {
        mjd: 51967,
        dut1_seconds: 0.0586976,
    },
    Dut1Sample {
        mjd: 51982,
        dut1_seconds: 0.0392234,
    },
    Dut1Sample {
        mjd: 51997,
        dut1_seconds: 0.0279488,
    },
    Dut1Sample {
        mjd: 52012,
        dut1_seconds: 0.0132913,
    },
    Dut1Sample {
        mjd: 52027,
        dut1_seconds: 0.0028192,
    },
    Dut1Sample {
        mjd: 52042,
        dut1_seconds: -0.0123219,
    },
    Dut1Sample {
        mjd: 52057,
        dut1_seconds: -0.0232747,
    },
    Dut1Sample {
        mjd: 52072,
        dut1_seconds: -0.0245333,
    },
    Dut1Sample {
        mjd: 52087,
        dut1_seconds: -0.0256170,
    },
    Dut1Sample {
        mjd: 52091,
        dut1_seconds: -0.0276506,
    },
    Dut1Sample {
        mjd: 52102,
        dut1_seconds: -0.0263405,
    },
    Dut1Sample {
        mjd: 52117,
        dut1_seconds: -0.0250194,
    },
    Dut1Sample {
        mjd: 52132,
        dut1_seconds: -0.0214928,
    },
    Dut1Sample {
        mjd: 52147,
        dut1_seconds: -0.0281695,
    },
    Dut1Sample {
        mjd: 52162,
        dut1_seconds: -0.0305380,
    },
    Dut1Sample {
        mjd: 52177,
        dut1_seconds: -0.0365013,
    },
    Dut1Sample {
        mjd: 52192,
        dut1_seconds: -0.0447948,
    },
    Dut1Sample {
        mjd: 52207,
        dut1_seconds: -0.0591507,
    },
    Dut1Sample {
        mjd: 52222,
        dut1_seconds: -0.0712230,
    },
    Dut1Sample {
        mjd: 52237,
        dut1_seconds: -0.0860284,
    },
    Dut1Sample {
        mjd: 52252,
        dut1_seconds: -0.0963956,
    },
    Dut1Sample {
        mjd: 52267,
        dut1_seconds: -0.1080708,
    },
    Dut1Sample {
        mjd: 52275,
        dut1_seconds: -0.1158175,
    },
    Dut1Sample {
        mjd: 52282,
        dut1_seconds: -0.1239548,
    },
    Dut1Sample {
        mjd: 52297,
        dut1_seconds: -0.1292979,
    },
    Dut1Sample {
        mjd: 52312,
        dut1_seconds: -0.1424589,
    },
    Dut1Sample {
        mjd: 52327,
        dut1_seconds: -0.1536437,
    },
    Dut1Sample {
        mjd: 52342,
        dut1_seconds: -0.1695694,
    },
    Dut1Sample {
        mjd: 52357,
        dut1_seconds: -0.1800189,
    },
    Dut1Sample {
        mjd: 52372,
        dut1_seconds: -0.1931370,
    },
    Dut1Sample {
        mjd: 52387,
        dut1_seconds: -0.2022552,
    },
    Dut1Sample {
        mjd: 52402,
        dut1_seconds: -0.2134439,
    },
    Dut1Sample {
        mjd: 52417,
        dut1_seconds: -0.2264113,
    },
    Dut1Sample {
        mjd: 52432,
        dut1_seconds: -0.2319597,
    },
    Dut1Sample {
        mjd: 52447,
        dut1_seconds: -0.2291976,
    },
    Dut1Sample {
        mjd: 52456,
        dut1_seconds: -0.2291992,
    },
    Dut1Sample {
        mjd: 52462,
        dut1_seconds: -0.2311278,
    },
    Dut1Sample {
        mjd: 52477,
        dut1_seconds: -0.2320651,
    },
    Dut1Sample {
        mjd: 52492,
        dut1_seconds: -0.2251561,
    },
    Dut1Sample {
        mjd: 52507,
        dut1_seconds: -0.2244684,
    },
    Dut1Sample {
        mjd: 52522,
        dut1_seconds: -0.2249306,
    },
    Dut1Sample {
        mjd: 52537,
        dut1_seconds: -0.2307474,
    },
    Dut1Sample {
        mjd: 52552,
        dut1_seconds: -0.2342540,
    },
    Dut1Sample {
        mjd: 52567,
        dut1_seconds: -0.2431892,
    },
    Dut1Sample {
        mjd: 52582,
        dut1_seconds: -0.2525063,
    },
    Dut1Sample {
        mjd: 52597,
        dut1_seconds: -0.2597658,
    },
    Dut1Sample {
        mjd: 52612,
        dut1_seconds: -0.2704561,
    },
    Dut1Sample {
        mjd: 52627,
        dut1_seconds: -0.2808235,
    },
    Dut1Sample {
        mjd: 52640,
        dut1_seconds: -0.2894430,
    },
    Dut1Sample {
        mjd: 52642,
        dut1_seconds: -0.2901065,
    },
    Dut1Sample {
        mjd: 52657,
        dut1_seconds: -0.2992120,
    },
    Dut1Sample {
        mjd: 52672,
        dut1_seconds: -0.3054123,
    },
    Dut1Sample {
        mjd: 52687,
        dut1_seconds: -0.3129240,
    },
    Dut1Sample {
        mjd: 52702,
        dut1_seconds: -0.3229288,
    },
    Dut1Sample {
        mjd: 52717,
        dut1_seconds: -0.3332217,
    },
    Dut1Sample {
        mjd: 52732,
        dut1_seconds: -0.3448580,
    },
    Dut1Sample {
        mjd: 52747,
        dut1_seconds: -0.3573334,
    },
    Dut1Sample {
        mjd: 52762,
        dut1_seconds: -0.3639758,
    },
    Dut1Sample {
        mjd: 52777,
        dut1_seconds: -0.3709071,
    },
    Dut1Sample {
        mjd: 52792,
        dut1_seconds: -0.3753981,
    },
    Dut1Sample {
        mjd: 52807,
        dut1_seconds: -0.3734245,
    },
    Dut1Sample {
        mjd: 52821,
        dut1_seconds: -0.3672248,
    },
    Dut1Sample {
        mjd: 52822,
        dut1_seconds: -0.3663934,
    },
    Dut1Sample {
        mjd: 52837,
        dut1_seconds: -0.3582349,
    },
    Dut1Sample {
        mjd: 52852,
        dut1_seconds: -0.3530908,
    },
    Dut1Sample {
        mjd: 52867,
        dut1_seconds: -0.3523050,
    },
    Dut1Sample {
        mjd: 52882,
        dut1_seconds: -0.3512715,
    },
    Dut1Sample {
        mjd: 52897,
        dut1_seconds: -0.3533410,
    },
    Dut1Sample {
        mjd: 52912,
        dut1_seconds: -0.3572621,
    },
    Dut1Sample {
        mjd: 52927,
        dut1_seconds: -0.3627024,
    },
    Dut1Sample {
        mjd: 52942,
        dut1_seconds: -0.3705480,
    },
    Dut1Sample {
        mjd: 52957,
        dut1_seconds: -0.3736871,
    },
    Dut1Sample {
        mjd: 52972,
        dut1_seconds: -0.3807233,
    },
    Dut1Sample {
        mjd: 52987,
        dut1_seconds: -0.3819994,
    },
    Dut1Sample {
        mjd: 53002,
        dut1_seconds: -0.3879687,
    },
    Dut1Sample {
        mjd: 53005,
        dut1_seconds: -0.3895821,
    },
    Dut1Sample {
        mjd: 53017,
        dut1_seconds: -0.3935743,
    },
    Dut1Sample {
        mjd: 53032,
        dut1_seconds: -0.4040411,
    },
    Dut1Sample {
        mjd: 53047,
        dut1_seconds: -0.4079884,
    },
    Dut1Sample {
        mjd: 53062,
        dut1_seconds: -0.4169721,
    },
    Dut1Sample {
        mjd: 53077,
        dut1_seconds: -0.4224262,
    },
    Dut1Sample {
        mjd: 53092,
        dut1_seconds: -0.4317101,
    },
    Dut1Sample {
        mjd: 53107,
        dut1_seconds: -0.4449584,
    },
    Dut1Sample {
        mjd: 53122,
        dut1_seconds: -0.4519735,
    },
    Dut1Sample {
        mjd: 53137,
        dut1_seconds: -0.4615521,
    },
    Dut1Sample {
        mjd: 53152,
        dut1_seconds: -0.4685035,
    },
    Dut1Sample {
        mjd: 53167,
        dut1_seconds: -0.4714325,
    },
    Dut1Sample {
        mjd: 53182,
        dut1_seconds: -0.4693534,
    },
    Dut1Sample {
        mjd: 53187,
        dut1_seconds: -0.4689974,
    },
    Dut1Sample {
        mjd: 53197,
        dut1_seconds: -0.4651703,
    },
    Dut1Sample {
        mjd: 53212,
        dut1_seconds: -0.4572782,
    },
    Dut1Sample {
        mjd: 53227,
        dut1_seconds: -0.4538108,
    },
    Dut1Sample {
        mjd: 53242,
        dut1_seconds: -0.4527802,
    },
    Dut1Sample {
        mjd: 53257,
        dut1_seconds: -0.4516218,
    },
    Dut1Sample {
        mjd: 53272,
        dut1_seconds: -0.4522655,
    },
    Dut1Sample {
        mjd: 53287,
        dut1_seconds: -0.4571756,
    },
    Dut1Sample {
        mjd: 53302,
        dut1_seconds: -0.4655994,
    },
    Dut1Sample {
        mjd: 53317,
        dut1_seconds: -0.4724180,
    },
    Dut1Sample {
        mjd: 53332,
        dut1_seconds: -0.4856238,
    },
    Dut1Sample {
        mjd: 53347,
        dut1_seconds: -0.4928312,
    },
    Dut1Sample {
        mjd: 53362,
        dut1_seconds: -0.5030870,
    },
    Dut1Sample {
        mjd: 53371,
        dut1_seconds: -0.5036316,
    },
    Dut1Sample {
        mjd: 53377,
        dut1_seconds: -0.5078652,
    },
    Dut1Sample {
        mjd: 53392,
        dut1_seconds: -0.5174199,
    },
    Dut1Sample {
        mjd: 53407,
        dut1_seconds: -0.5232024,
    },
    Dut1Sample {
        mjd: 53422,
        dut1_seconds: -0.5363086,
    },
    Dut1Sample {
        mjd: 53437,
        dut1_seconds: -0.5552417,
    },
    Dut1Sample {
        mjd: 53452,
        dut1_seconds: -0.5660189,
    },
    Dut1Sample {
        mjd: 53467,
        dut1_seconds: -0.5772365,
    },
    Dut1Sample {
        mjd: 53482,
        dut1_seconds: -0.5887559,
    },
    Dut1Sample {
        mjd: 53497,
        dut1_seconds: -0.6044244,
    },
    Dut1Sample {
        mjd: 53512,
        dut1_seconds: -0.6142331,
    },
    Dut1Sample {
        mjd: 53527,
        dut1_seconds: -0.6176221,
    },
    Dut1Sample {
        mjd: 53542,
        dut1_seconds: -0.6159484,
    },
    Dut1Sample {
        mjd: 53552,
        dut1_seconds: -0.6154486,
    },
    Dut1Sample {
        mjd: 53557,
        dut1_seconds: -0.6114591,
    },
    Dut1Sample {
        mjd: 53572,
        dut1_seconds: -0.6039992,
    },
    Dut1Sample {
        mjd: 53587,
        dut1_seconds: -0.6012602,
    },
    Dut1Sample {
        mjd: 53602,
        dut1_seconds: -0.6011476,
    },
    Dut1Sample {
        mjd: 53617,
        dut1_seconds: -0.5986084,
    },
    Dut1Sample {
        mjd: 53632,
        dut1_seconds: -0.6045757,
    },
    Dut1Sample {
        mjd: 53647,
        dut1_seconds: -0.6102347,
    },
    Dut1Sample {
        mjd: 53662,
        dut1_seconds: -0.6185772,
    },
    Dut1Sample {
        mjd: 53677,
        dut1_seconds: -0.6273050,
    },
    Dut1Sample {
        mjd: 53692,
        dut1_seconds: -0.6385932,
    },
    Dut1Sample {
        mjd: 53707,
        dut1_seconds: -0.6474944,
    },
    Dut1Sample {
        mjd: 53722,
        dut1_seconds: -0.6540988,
    },
    Dut1Sample {
        mjd: 53735,
        dut1_seconds: -0.6611412,
    },
    Dut1Sample {
        mjd: 53736,
        dut1_seconds: 0.3387931,
    },
    Dut1Sample {
        mjd: 53737,
        dut1_seconds: 0.3385564,
    },
    Dut1Sample {
        mjd: 53752,
        dut1_seconds: 0.3339711,
    },
    Dut1Sample {
        mjd: 53767,
        dut1_seconds: 0.3243099,
    },
    Dut1Sample {
        mjd: 53782,
        dut1_seconds: 0.3113595,
    },
    Dut1Sample {
        mjd: 53797,
        dut1_seconds: 0.2951937,
    },
    Dut1Sample {
        mjd: 53812,
        dut1_seconds: 0.2830738,
    },
    Dut1Sample {
        mjd: 53827,
        dut1_seconds: 0.2653745,
    },
    Dut1Sample {
        mjd: 53842,
        dut1_seconds: 0.2518452,
    },
    Dut1Sample {
        mjd: 53857,
        dut1_seconds: 0.2352453,
    },
    Dut1Sample {
        mjd: 53872,
        dut1_seconds: 0.2179485,
    },
    Dut1Sample {
        mjd: 53887,
        dut1_seconds: 0.2045837,
    },
    Dut1Sample {
        mjd: 53902,
        dut1_seconds: 0.2006400,
    },
    Dut1Sample {
        mjd: 53917,
        dut1_seconds: 0.1945129,
    },
    Dut1Sample {
        mjd: 53932,
        dut1_seconds: 0.1857894,
    },
    Dut1Sample {
        mjd: 53947,
        dut1_seconds: 0.1816636,
    },
    Dut1Sample {
        mjd: 53962,
        dut1_seconds: 0.1756202,
    },
    Dut1Sample {
        mjd: 53977,
        dut1_seconds: 0.1706196,
    },
    Dut1Sample {
        mjd: 53992,
        dut1_seconds: 0.1598328,
    },
    Dut1Sample {
        mjd: 54007,
        dut1_seconds: 0.1482296,
    },
    Dut1Sample {
        mjd: 54022,
        dut1_seconds: 0.1275388,
    },
    Dut1Sample {
        mjd: 54037,
        dut1_seconds: 0.1105137,
    },
    Dut1Sample {
        mjd: 54052,
        dut1_seconds: 0.0917426,
    },
    Dut1Sample {
        mjd: 54067,
        dut1_seconds: 0.0770158,
    },
    Dut1Sample {
        mjd: 54082,
        dut1_seconds: 0.0583051,
    },
    Dut1Sample {
        mjd: 54097,
        dut1_seconds: 0.0425800,
    },
    Dut1Sample {
        mjd: 54101,
        dut1_seconds: 0.0376053,
    },
    Dut1Sample {
        mjd: 54112,
        dut1_seconds: 0.0270895,
    },
    Dut1Sample {
        mjd: 54127,
        dut1_seconds: 0.0062270,
    },
    Dut1Sample {
        mjd: 54142,
        dut1_seconds: -0.0140478,
    },
    Dut1Sample {
        mjd: 54157,
        dut1_seconds: -0.0289954,
    },
    Dut1Sample {
        mjd: 54172,
        dut1_seconds: -0.0420321,
    },
    Dut1Sample {
        mjd: 54187,
        dut1_seconds: -0.0604089,
    },
    Dut1Sample {
        mjd: 54202,
        dut1_seconds: -0.0802781,
    },
    Dut1Sample {
        mjd: 54217,
        dut1_seconds: -0.1023298,
    },
    Dut1Sample {
        mjd: 54232,
        dut1_seconds: -0.1196701,
    },
    Dut1Sample {
        mjd: 54247,
        dut1_seconds: -0.1398542,
    },
    Dut1Sample {
        mjd: 54262,
        dut1_seconds: -0.1505414,
    },
    Dut1Sample {
        mjd: 54277,
        dut1_seconds: -0.1571020,
    },
    Dut1Sample {
        mjd: 54282,
        dut1_seconds: -0.1573096,
    },
    Dut1Sample {
        mjd: 54292,
        dut1_seconds: -0.1628489,
    },
    Dut1Sample {
        mjd: 54307,
        dut1_seconds: -0.1625827,
    },
    Dut1Sample {
        mjd: 54322,
        dut1_seconds: -0.1632846,
    },
    Dut1Sample {
        mjd: 54337,
        dut1_seconds: -0.1621589,
    },
    Dut1Sample {
        mjd: 54352,
        dut1_seconds: -0.1681375,
    },
    Dut1Sample {
        mjd: 54367,
        dut1_seconds: -0.1775539,
    },
    Dut1Sample {
        mjd: 54382,
        dut1_seconds: -0.1929932,
    },
    Dut1Sample {
        mjd: 54397,
        dut1_seconds: -0.2058468,
    },
    Dut1Sample {
        mjd: 54412,
        dut1_seconds: -0.2199012,
    },
    Dut1Sample {
        mjd: 54427,
        dut1_seconds: -0.2359535,
    },
    Dut1Sample {
        mjd: 54442,
        dut1_seconds: -0.2540739,
    },
    Dut1Sample {
        mjd: 54457,
        dut1_seconds: -0.2651892,
    },
    Dut1Sample {
        mjd: 54466,
        dut1_seconds: -0.2732632,
    },
    Dut1Sample {
        mjd: 54472,
        dut1_seconds: -0.2777392,
    },
    Dut1Sample {
        mjd: 54487,
        dut1_seconds: -0.2907843,
    },
    Dut1Sample {
        mjd: 54502,
        dut1_seconds: -0.3060725,
    },
    Dut1Sample {
        mjd: 54517,
        dut1_seconds: -0.3231576,
    },
    Dut1Sample {
        mjd: 54532,
        dut1_seconds: -0.3352641,
    },
    Dut1Sample {
        mjd: 54547,
        dut1_seconds: -0.3511846,
    },
    Dut1Sample {
        mjd: 54562,
        dut1_seconds: -0.3690262,
    },
    Dut1Sample {
        mjd: 54577,
        dut1_seconds: -0.3852020,
    },
    Dut1Sample {
        mjd: 54592,
        dut1_seconds: -0.4025733,
    },
    Dut1Sample {
        mjd: 54607,
        dut1_seconds: -0.4203608,
    },
    Dut1Sample {
        mjd: 54622,
        dut1_seconds: -0.4311257,
    },
    Dut1Sample {
        mjd: 54637,
        dut1_seconds: -0.4379112,
    },
    Dut1Sample {
        mjd: 54648,
        dut1_seconds: -0.4447515,
    },
    Dut1Sample {
        mjd: 54652,
        dut1_seconds: -0.4458370,
    },
    Dut1Sample {
        mjd: 54667,
        dut1_seconds: -0.4481574,
    },
    Dut1Sample {
        mjd: 54682,
        dut1_seconds: -0.4548268,
    },
    Dut1Sample {
        mjd: 54697,
        dut1_seconds: -0.4584624,
    },
    Dut1Sample {
        mjd: 54712,
        dut1_seconds: -0.4672755,
    },
    Dut1Sample {
        mjd: 54727,
        dut1_seconds: -0.4788175,
    },
    Dut1Sample {
        mjd: 54742,
        dut1_seconds: -0.4937489,
    },
    Dut1Sample {
        mjd: 54757,
        dut1_seconds: -0.5081429,
    },
    Dut1Sample {
        mjd: 54772,
        dut1_seconds: -0.5263122,
    },
    Dut1Sample {
        mjd: 54787,
        dut1_seconds: -0.5427787,
    },
    Dut1Sample {
        mjd: 54802,
        dut1_seconds: -0.5630684,
    },
    Dut1Sample {
        mjd: 54817,
        dut1_seconds: -0.5812479,
    },
    Dut1Sample {
        mjd: 54831,
        dut1_seconds: -0.5918673,
    },
    Dut1Sample {
        mjd: 54832,
        dut1_seconds: 0.4071649,
    },
    Dut1Sample {
        mjd: 54847,
        dut1_seconds: 0.3908960,
    },
    Dut1Sample {
        mjd: 54862,
        dut1_seconds: 0.3824697,
    },
    Dut1Sample {
        mjd: 54877,
        dut1_seconds: 0.3691958,
    },
    Dut1Sample {
        mjd: 54892,
        dut1_seconds: 0.3592097,
    },
    Dut1Sample {
        mjd: 54907,
        dut1_seconds: 0.3415415,
    },
    Dut1Sample {
        mjd: 54922,
        dut1_seconds: 0.3244731,
    },
    Dut1Sample {
        mjd: 54937,
        dut1_seconds: 0.3066493,
    },
    Dut1Sample {
        mjd: 54952,
        dut1_seconds: 0.2867056,
    },
    Dut1Sample {
        mjd: 54967,
        dut1_seconds: 0.2700896,
    },
    Dut1Sample {
        mjd: 54982,
        dut1_seconds: 0.2531639,
    },
    Dut1Sample {
        mjd: 54997,
        dut1_seconds: 0.2421342,
    },
    Dut1Sample {
        mjd: 55012,
        dut1_seconds: 0.2333945,
    },
    Dut1Sample {
        mjd: 55013,
        dut1_seconds: 0.2330835,
    },
    Dut1Sample {
        mjd: 55027,
        dut1_seconds: 0.2340065,
    },
    Dut1Sample {
        mjd: 55042,
        dut1_seconds: 0.2301719,
    },
    Dut1Sample {
        mjd: 55057,
        dut1_seconds: 0.2275959,
    },
    Dut1Sample {
        mjd: 55072,
        dut1_seconds: 0.2216041,
    },
    Dut1Sample {
        mjd: 55087,
        dut1_seconds: 0.2137286,
    },
    Dut1Sample {
        mjd: 55102,
        dut1_seconds: 0.2026936,
    },
    Dut1Sample {
        mjd: 55117,
        dut1_seconds: 0.1887668,
    },
    Dut1Sample {
        mjd: 55132,
        dut1_seconds: 0.1742534,
    },
    Dut1Sample {
        mjd: 55147,
        dut1_seconds: 0.1591526,
    },
    Dut1Sample {
        mjd: 55162,
        dut1_seconds: 0.1466004,
    },
    Dut1Sample {
        mjd: 55177,
        dut1_seconds: 0.1307395,
    },
    Dut1Sample {
        mjd: 55192,
        dut1_seconds: 0.1168171,
    },
    Dut1Sample {
        mjd: 55197,
        dut1_seconds: 0.1141359,
    },
    Dut1Sample {
        mjd: 55207,
        dut1_seconds: 0.1044128,
    },
    Dut1Sample {
        mjd: 55222,
        dut1_seconds: 0.0940837,
    },
    Dut1Sample {
        mjd: 55237,
        dut1_seconds: 0.0769920,
    },
    Dut1Sample {
        mjd: 55252,
        dut1_seconds: 0.0597263,
    },
    Dut1Sample {
        mjd: 55267,
        dut1_seconds: 0.0395824,
    },
    Dut1Sample {
        mjd: 55282,
        dut1_seconds: 0.0246989,
    },
    Dut1Sample {
        mjd: 55297,
        dut1_seconds: 0.0050628,
    },
    Dut1Sample {
        mjd: 55312,
        dut1_seconds: -0.0165026,
    },
    Dut1Sample {
        mjd: 55327,
        dut1_seconds: -0.0311444,
    },
    Dut1Sample {
        mjd: 55342,
        dut1_seconds: -0.0482620,
    },
    Dut1Sample {
        mjd: 55357,
        dut1_seconds: -0.0569967,
    },
    Dut1Sample {
        mjd: 55372,
        dut1_seconds: -0.0591349,
    },
    Dut1Sample {
        mjd: 55378,
        dut1_seconds: -0.0568437,
    },
    Dut1Sample {
        mjd: 55387,
        dut1_seconds: -0.0545960,
    },
    Dut1Sample {
        mjd: 55402,
        dut1_seconds: -0.0510956,
    },
    Dut1Sample {
        mjd: 55417,
        dut1_seconds: -0.0470603,
    },
    Dut1Sample {
        mjd: 55432,
        dut1_seconds: -0.0490299,
    },
    Dut1Sample {
        mjd: 55447,
        dut1_seconds: -0.0528551,
    },
    Dut1Sample {
        mjd: 55462,
        dut1_seconds: -0.0578239,
    },
    Dut1Sample {
        mjd: 55477,
        dut1_seconds: -0.0684324,
    },
    Dut1Sample {
        mjd: 55492,
        dut1_seconds: -0.0839146,
    },
    Dut1Sample {
        mjd: 55507,
        dut1_seconds: -0.1001329,
    },
    Dut1Sample {
        mjd: 55522,
        dut1_seconds: -0.1129549,
    },
    Dut1Sample {
        mjd: 55537,
        dut1_seconds: -0.1257799,
    },
    Dut1Sample {
        mjd: 55552,
        dut1_seconds: -0.1330966,
    },
    Dut1Sample {
        mjd: 55562,
        dut1_seconds: -0.1405188,
    },
    Dut1Sample {
        mjd: 55567,
        dut1_seconds: -0.1416919,
    },
    Dut1Sample {
        mjd: 55582,
        dut1_seconds: -0.1488047,
    },
    Dut1Sample {
        mjd: 55597,
        dut1_seconds: -0.1592001,
    },
    Dut1Sample {
        mjd: 55612,
        dut1_seconds: -0.1707314,
    },
    Dut1Sample {
        mjd: 55627,
        dut1_seconds: -0.1846742,
    },
    Dut1Sample {
        mjd: 55642,
        dut1_seconds: -0.2007422,
    },
    Dut1Sample {
        mjd: 55657,
        dut1_seconds: -0.2183441,
    },
    Dut1Sample {
        mjd: 55672,
        dut1_seconds: -0.2354546,
    },
    Dut1Sample {
        mjd: 55687,
        dut1_seconds: -0.2494110,
    },
    Dut1Sample {
        mjd: 55702,
        dut1_seconds: -0.2685742,
    },
    Dut1Sample {
        mjd: 55717,
        dut1_seconds: -0.2800502,
    },
    Dut1Sample {
        mjd: 55732,
        dut1_seconds: -0.2900951,
    },
    Dut1Sample {
        mjd: 55743,
        dut1_seconds: -0.2908977,
    },
    Dut1Sample {
        mjd: 55747,
        dut1_seconds: -0.2910322,
    },
    Dut1Sample {
        mjd: 55762,
        dut1_seconds: -0.2918771,
    },
    Dut1Sample {
        mjd: 55777,
        dut1_seconds: -0.2930086,
    },
    Dut1Sample {
        mjd: 55792,
        dut1_seconds: -0.2946129,
    },
    Dut1Sample {
        mjd: 55807,
        dut1_seconds: -0.3002956,
    },
    Dut1Sample {
        mjd: 55822,
        dut1_seconds: -0.3070789,
    },
    Dut1Sample {
        mjd: 55837,
        dut1_seconds: -0.3235472,
    },
    Dut1Sample {
        mjd: 55852,
        dut1_seconds: -0.3391629,
    },
    Dut1Sample {
        mjd: 55867,
        dut1_seconds: -0.3553261,
    },
    Dut1Sample {
        mjd: 55882,
        dut1_seconds: -0.3707888,
    },
    Dut1Sample {
        mjd: 55897,
        dut1_seconds: -0.3877392,
    },
    Dut1Sample {
        mjd: 55912,
        dut1_seconds: -0.4007665,
    },
    Dut1Sample {
        mjd: 55927,
        dut1_seconds: -0.4190411,
    },
    Dut1Sample {
        mjd: 55942,
        dut1_seconds: -0.4354184,
    },
    Dut1Sample {
        mjd: 55957,
        dut1_seconds: -0.4494759,
    },
    Dut1Sample {
        mjd: 55972,
        dut1_seconds: -0.4631873,
    },
    Dut1Sample {
        mjd: 55987,
        dut1_seconds: -0.4729277,
    },
    Dut1Sample {
        mjd: 56002,
        dut1_seconds: -0.4880614,
    },
    Dut1Sample {
        mjd: 56017,
        dut1_seconds: -0.5072917,
    },
    Dut1Sample {
        mjd: 56032,
        dut1_seconds: -0.5282519,
    },
    Dut1Sample {
        mjd: 56047,
        dut1_seconds: -0.5437454,
    },
    Dut1Sample {
        mjd: 56062,
        dut1_seconds: -0.5606204,
    },
    Dut1Sample {
        mjd: 56077,
        dut1_seconds: -0.5714610,
    },
    Dut1Sample {
        mjd: 56092,
        dut1_seconds: -0.5840977,
    },
    Dut1Sample {
        mjd: 56107,
        dut1_seconds: -0.5867652,
    },
    Dut1Sample {
        mjd: 56108,
        dut1_seconds: -0.5868284,
    },
    Dut1Sample {
        mjd: 56109,
        dut1_seconds: 0.4132541,
    },
    Dut1Sample {
        mjd: 56122,
        dut1_seconds: 0.4131270,
    },
    Dut1Sample {
        mjd: 56137,
        dut1_seconds: 0.4104392,
    },
    Dut1Sample {
        mjd: 56152,
        dut1_seconds: 0.4070137,
    },
    Dut1Sample {
        mjd: 56167,
        dut1_seconds: 0.4022363,
    },
    Dut1Sample {
        mjd: 56182,
        dut1_seconds: 0.3940774,
    },
    Dut1Sample {
        mjd: 56197,
        dut1_seconds: 0.3788098,
    },
    Dut1Sample {
        mjd: 56212,
        dut1_seconds: 0.3652600,
    },
    Dut1Sample {
        mjd: 56227,
        dut1_seconds: 0.3485921,
    },
    Dut1Sample {
        mjd: 56242,
        dut1_seconds: 0.3335225,
    },
    Dut1Sample {
        mjd: 56257,
        dut1_seconds: 0.3110395,
    },
    Dut1Sample {
        mjd: 56272,
        dut1_seconds: 0.2938938,
    },
    Dut1Sample {
        mjd: 56287,
        dut1_seconds: 0.2806460,
    },
    Dut1Sample {
        mjd: 56293,
        dut1_seconds: 0.2770565,
    },
    Dut1Sample {
        mjd: 56302,
        dut1_seconds: 0.2677595,
    },
    Dut1Sample {
        mjd: 56317,
        dut1_seconds: 0.2495178,
    },
    Dut1Sample {
        mjd: 56332,
        dut1_seconds: 0.2309479,
    },
    Dut1Sample {
        mjd: 56347,
        dut1_seconds: 0.2158450,
    },
    Dut1Sample {
        mjd: 56362,
        dut1_seconds: 0.1914343,
    },
    Dut1Sample {
        mjd: 56377,
        dut1_seconds: 0.1692297,
    },
    Dut1Sample {
        mjd: 56392,
        dut1_seconds: 0.1425332,
    },
    Dut1Sample {
        mjd: 56407,
        dut1_seconds: 0.1213310,
    },
    Dut1Sample {
        mjd: 56422,
        dut1_seconds: 0.0985530,
    },
    Dut1Sample {
        mjd: 56437,
        dut1_seconds: 0.0805369,
    },
    Dut1Sample {
        mjd: 56452,
        dut1_seconds: 0.0704760,
    },
    Dut1Sample {
        mjd: 56467,
        dut1_seconds: 0.0620148,
    },
    Dut1Sample {
        mjd: 56474,
        dut1_seconds: 0.0573889,
    },
    Dut1Sample {
        mjd: 56482,
        dut1_seconds: 0.0587558,
    },
    Dut1Sample {
        mjd: 56497,
        dut1_seconds: 0.0542692,
    },
    Dut1Sample {
        mjd: 56512,
        dut1_seconds: 0.0502667,
    },
    Dut1Sample {
        mjd: 56527,
        dut1_seconds: 0.0420803,
    },
    Dut1Sample {
        mjd: 56542,
        dut1_seconds: 0.0342370,
    },
    Dut1Sample {
        mjd: 56557,
        dut1_seconds: 0.0196750,
    },
    Dut1Sample {
        mjd: 56572,
        dut1_seconds: 0.0049458,
    },
    Dut1Sample {
        mjd: 56587,
        dut1_seconds: -0.0136483,
    },
    Dut1Sample {
        mjd: 56602,
        dut1_seconds: -0.0317371,
    },
    Dut1Sample {
        mjd: 56617,
        dut1_seconds: -0.0495657,
    },
    Dut1Sample {
        mjd: 56632,
        dut1_seconds: -0.0679572,
    },
    Dut1Sample {
        mjd: 56647,
        dut1_seconds: -0.0830570,
    },
    Dut1Sample {
        mjd: 56658,
        dut1_seconds: -0.0970662,
    },
    Dut1Sample {
        mjd: 56662,
        dut1_seconds: -0.1022390,
    },
    Dut1Sample {
        mjd: 56677,
        dut1_seconds: -0.1157173,
    },
    Dut1Sample {
        mjd: 56692,
        dut1_seconds: -0.1337460,
    },
    Dut1Sample {
        mjd: 56707,
        dut1_seconds: -0.1476971,
    },
    Dut1Sample {
        mjd: 56722,
        dut1_seconds: -0.1707614,
    },
    Dut1Sample {
        mjd: 56737,
        dut1_seconds: -0.1885870,
    },
    Dut1Sample {
        mjd: 56752,
        dut1_seconds: -0.2102994,
    },
    Dut1Sample {
        mjd: 56767,
        dut1_seconds: -0.2295260,
    },
    Dut1Sample {
        mjd: 56782,
        dut1_seconds: -0.2523407,
    },
    Dut1Sample {
        mjd: 56797,
        dut1_seconds: -0.2709051,
    },
    Dut1Sample {
        mjd: 56812,
        dut1_seconds: -0.2839924,
    },
    Dut1Sample {
        mjd: 56827,
        dut1_seconds: -0.2955298,
    },
    Dut1Sample {
        mjd: 56839,
        dut1_seconds: -0.3018510,
    },
    Dut1Sample {
        mjd: 56842,
        dut1_seconds: -0.3032152,
    },
    Dut1Sample {
        mjd: 56857,
        dut1_seconds: -0.3118591,
    },
    Dut1Sample {
        mjd: 56872,
        dut1_seconds: -0.3156678,
    },
    Dut1Sample {
        mjd: 56887,
        dut1_seconds: -0.3223711,
    },
    Dut1Sample {
        mjd: 56902,
        dut1_seconds: -0.3276170,
    },
    Dut1Sample {
        mjd: 56917,
        dut1_seconds: -0.3402800,
    },
    Dut1Sample {
        mjd: 56932,
        dut1_seconds: -0.3520557,
    },
    Dut1Sample {
        mjd: 56947,
        dut1_seconds: -0.3697802,
    },
    Dut1Sample {
        mjd: 56962,
        dut1_seconds: -0.3871468,
    },
    Dut1Sample {
        mjd: 56977,
        dut1_seconds: -0.4053091,
    },
    Dut1Sample {
        mjd: 56992,
        dut1_seconds: -0.4230208,
    },
    Dut1Sample {
        mjd: 57007,
        dut1_seconds: -0.4406559,
    },
    Dut1Sample {
        mjd: 57022,
        dut1_seconds: -0.4588913,
    },
    Dut1Sample {
        mjd: 57023,
        dut1_seconds: -0.4599282,
    },
    Dut1Sample {
        mjd: 57037,
        dut1_seconds: -0.4726707,
    },
    Dut1Sample {
        mjd: 57052,
        dut1_seconds: -0.4908262,
    },
    Dut1Sample {
        mjd: 57067,
        dut1_seconds: -0.5078740,
    },
    Dut1Sample {
        mjd: 57082,
        dut1_seconds: -0.5276555,
    },
    Dut1Sample {
        mjd: 57097,
        dut1_seconds: -0.5468268,
    },
    Dut1Sample {
        mjd: 57112,
        dut1_seconds: -0.5736640,
    },
    Dut1Sample {
        mjd: 57127,
        dut1_seconds: -0.5945745,
    },
    Dut1Sample {
        mjd: 57142,
        dut1_seconds: -0.6157347,
    },
    Dut1Sample {
        mjd: 57157,
        dut1_seconds: -0.6361535,
    },
    Dut1Sample {
        mjd: 57172,
        dut1_seconds: -0.6546225,
    },
    Dut1Sample {
        mjd: 57187,
        dut1_seconds: -0.6669606,
    },
    Dut1Sample {
        mjd: 57202,
        dut1_seconds: -0.6753559,
    },
    Dut1Sample {
        mjd: 57203,
        dut1_seconds: -0.6760308,
    },
    Dut1Sample {
        mjd: 57204,
        dut1_seconds: 0.3233643,
    },
    Dut1Sample {
        mjd: 57217,
        dut1_seconds: 0.3105548,
    },
    Dut1Sample {
        mjd: 57232,
        dut1_seconds: 0.3037152,
    },
    Dut1Sample {
        mjd: 57247,
        dut1_seconds: 0.2908977,
    },
    Dut1Sample {
        mjd: 57262,
        dut1_seconds: 0.2783329,
    },
    Dut1Sample {
        mjd: 57277,
        dut1_seconds: 0.2579870,
    },
    Dut1Sample {
        mjd: 57292,
        dut1_seconds: 0.2373155,
    },
    Dut1Sample {
        mjd: 57307,
        dut1_seconds: 0.2138055,
    },
    Dut1Sample {
        mjd: 57322,
        dut1_seconds: 0.1876634,
    },
    Dut1Sample {
        mjd: 57337,
        dut1_seconds: 0.1633625,
    },
    Dut1Sample {
        mjd: 57352,
        dut1_seconds: 0.1397791,
    },
    Dut1Sample {
        mjd: 57367,
        dut1_seconds: 0.1162115,
    },
    Dut1Sample {
        mjd: 57382,
        dut1_seconds: 0.0914756,
    },
    Dut1Sample {
        mjd: 57388,
        dut1_seconds: 0.0815122,
    },
    Dut1Sample {
        mjd: 57397,
        dut1_seconds: 0.0648212,
    },
    Dut1Sample {
        mjd: 57412,
        dut1_seconds: 0.0368436,
    },
    Dut1Sample {
        mjd: 57427,
        dut1_seconds: 0.0153181,
    },
    Dut1Sample {
        mjd: 57442,
        dut1_seconds: -0.0098221,
    },
    Dut1Sample {
        mjd: 57457,
        dut1_seconds: -0.0383894,
    },
    Dut1Sample {
        mjd: 57472,
        dut1_seconds: -0.0693688,
    },
    Dut1Sample {
        mjd: 57487,
        dut1_seconds: -0.0995438,
    },
    Dut1Sample {
        mjd: 57502,
        dut1_seconds: -0.1251242,
    },
    Dut1Sample {
        mjd: 57517,
        dut1_seconds: -0.1505395,
    },
    Dut1Sample {
        mjd: 57532,
        dut1_seconds: -0.1737634,
    },
    Dut1Sample {
        mjd: 57547,
        dut1_seconds: -0.1961984,
    },
    Dut1Sample {
        mjd: 57562,
        dut1_seconds: -0.2054360,
    },
    Dut1Sample {
        mjd: 57570,
        dut1_seconds: -0.2124373,
    },
    Dut1Sample {
        mjd: 57577,
        dut1_seconds: -0.2169127,
    },
    Dut1Sample {
        mjd: 57592,
        dut1_seconds: -0.2209589,
    },
    Dut1Sample {
        mjd: 57607,
        dut1_seconds: -0.2289737,
    },
    Dut1Sample {
        mjd: 57622,
        dut1_seconds: -0.2384184,
    },
    Dut1Sample {
        mjd: 57637,
        dut1_seconds: -0.2510346,
    },
    Dut1Sample {
        mjd: 57652,
        dut1_seconds: -0.2667452,
    },
    Dut1Sample {
        mjd: 57667,
        dut1_seconds: -0.2849344,
    },
    Dut1Sample {
        mjd: 57682,
        dut1_seconds: -0.3079075,
    },
    Dut1Sample {
        mjd: 57697,
        dut1_seconds: -0.3289028,
    },
    Dut1Sample {
        mjd: 57712,
        dut1_seconds: -0.3539741,
    },
    Dut1Sample {
        mjd: 57727,
        dut1_seconds: -0.3746635,
    },
    Dut1Sample {
        mjd: 57742,
        dut1_seconds: -0.3965552,
    },
    Dut1Sample {
        mjd: 57753,
        dut1_seconds: -0.4077697,
    },
    Dut1Sample {
        mjd: 57754,
        dut1_seconds: 0.5912870,
    },
    Dut1Sample {
        mjd: 57757,
        dut1_seconds: 0.5875626,
    },
    Dut1Sample {
        mjd: 57772,
        dut1_seconds: 0.5672697,
    },
    Dut1Sample {
        mjd: 57787,
        dut1_seconds: 0.5512522,
    },
    Dut1Sample {
        mjd: 57802,
        dut1_seconds: 0.5298087,
    },
    Dut1Sample {
        mjd: 57817,
        dut1_seconds: 0.5109041,
    },
    Dut1Sample {
        mjd: 57832,
        dut1_seconds: 0.4898022,
    },
    Dut1Sample {
        mjd: 57847,
        dut1_seconds: 0.4661438,
    },
    Dut1Sample {
        mjd: 57862,
        dut1_seconds: 0.4434025,
    },
    Dut1Sample {
        mjd: 57877,
        dut1_seconds: 0.4175633,
    },
    Dut1Sample {
        mjd: 57892,
        dut1_seconds: 0.3985592,
    },
    Dut1Sample {
        mjd: 57907,
        dut1_seconds: 0.3779718,
    },
    Dut1Sample {
        mjd: 57922,
        dut1_seconds: 0.3672792,
    },
    Dut1Sample {
        mjd: 57935,
        dut1_seconds: 0.3594934,
    },
    Dut1Sample {
        mjd: 57937,
        dut1_seconds: 0.3584611,
    },
    Dut1Sample {
        mjd: 57952,
        dut1_seconds: 0.3533778,
    },
    Dut1Sample {
        mjd: 57967,
        dut1_seconds: 0.3464135,
    },
    Dut1Sample {
        mjd: 57982,
        dut1_seconds: 0.3409349,
    },
    Dut1Sample {
        mjd: 57997,
        dut1_seconds: 0.3362869,
    },
    Dut1Sample {
        mjd: 58012,
        dut1_seconds: 0.3271040,
    },
    Dut1Sample {
        mjd: 58027,
        dut1_seconds: 0.3151424,
    },
    Dut1Sample {
        mjd: 58042,
        dut1_seconds: 0.3012229,
    },
    Dut1Sample {
        mjd: 58057,
        dut1_seconds: 0.2847545,
    },
    Dut1Sample {
        mjd: 58072,
        dut1_seconds: 0.2648277,
    },
    Dut1Sample {
        mjd: 58087,
        dut1_seconds: 0.2500217,
    },
    Dut1Sample {
        mjd: 58102,
        dut1_seconds: 0.2301318,
    },
    Dut1Sample {
        mjd: 58117,
        dut1_seconds: 0.2182255,
    },
    Dut1Sample {
        mjd: 58119,
        dut1_seconds: 0.2163567,
    },
    Dut1Sample {
        mjd: 58132,
        dut1_seconds: 0.2081717,
    },
    Dut1Sample {
        mjd: 58147,
        dut1_seconds: 0.1996623,
    },
    Dut1Sample {
        mjd: 58162,
        dut1_seconds: 0.1816296,
    },
    Dut1Sample {
        mjd: 58177,
        dut1_seconds: 0.1673843,
    },
    Dut1Sample {
        mjd: 58192,
        dut1_seconds: 0.1532374,
    },
    Dut1Sample {
        mjd: 58207,
        dut1_seconds: 0.1368692,
    },
    Dut1Sample {
        mjd: 58222,
        dut1_seconds: 0.1227080,
    },
    Dut1Sample {
        mjd: 58237,
        dut1_seconds: 0.1041382,
    },
    Dut1Sample {
        mjd: 58252,
        dut1_seconds: 0.0904201,
    },
    Dut1Sample {
        mjd: 58267,
        dut1_seconds: 0.0782085,
    },
    Dut1Sample {
        mjd: 58282,
        dut1_seconds: 0.0700080,
    },
    Dut1Sample {
        mjd: 58297,
        dut1_seconds: 0.0686349,
    },
    Dut1Sample {
        mjd: 58300,
        dut1_seconds: 0.0706088,
    },
    Dut1Sample {
        mjd: 58312,
        dut1_seconds: 0.0717742,
    },
    Dut1Sample {
        mjd: 58327,
        dut1_seconds: 0.0698146,
    },
    Dut1Sample {
        mjd: 58342,
        dut1_seconds: 0.0674937,
    },
    Dut1Sample {
        mjd: 58357,
        dut1_seconds: 0.0650228,
    },
    Dut1Sample {
        mjd: 58372,
        dut1_seconds: 0.0593426,
    },
    Dut1Sample {
        mjd: 58387,
        dut1_seconds: 0.0527036,
    },
    Dut1Sample {
        mjd: 58402,
        dut1_seconds: 0.0377505,
    },
    Dut1Sample {
        mjd: 58417,
        dut1_seconds: 0.0253022,
    },
    Dut1Sample {
        mjd: 58432,
        dut1_seconds: 0.0094806,
    },
    Dut1Sample {
        mjd: 58447,
        dut1_seconds: -0.0058503,
    },
    Dut1Sample {
        mjd: 58462,
        dut1_seconds: -0.0194886,
    },
    Dut1Sample {
        mjd: 58477,
        dut1_seconds: -0.0296568,
    },
    Dut1Sample {
        mjd: 58484,
        dut1_seconds: -0.0361567,
    },
    Dut1Sample {
        mjd: 58492,
        dut1_seconds: -0.0401286,
    },
    Dut1Sample {
        mjd: 58507,
        dut1_seconds: -0.0522483,
    },
    Dut1Sample {
        mjd: 58522,
        dut1_seconds: -0.0659810,
    },
    Dut1Sample {
        mjd: 58537,
        dut1_seconds: -0.0840040,
    },
    Dut1Sample {
        mjd: 58552,
        dut1_seconds: -0.0958424,
    },
    Dut1Sample {
        mjd: 58567,
        dut1_seconds: -0.1133806,
    },
    Dut1Sample {
        mjd: 58582,
        dut1_seconds: -0.1287452,
    },
    Dut1Sample {
        mjd: 58597,
        dut1_seconds: -0.1440252,
    },
    Dut1Sample {
        mjd: 58612,
        dut1_seconds: -0.1552781,
    },
    Dut1Sample {
        mjd: 58627,
        dut1_seconds: -0.1663252,
    },
    Dut1Sample {
        mjd: 58642,
        dut1_seconds: -0.1718143,
    },
    Dut1Sample {
        mjd: 58657,
        dut1_seconds: -0.1743728,
    },
    Dut1Sample {
        mjd: 58665,
        dut1_seconds: -0.1741965,
    },
    Dut1Sample {
        mjd: 58672,
        dut1_seconds: -0.1719458,
    },
    Dut1Sample {
        mjd: 58687,
        dut1_seconds: -0.1642163,
    },
    Dut1Sample {
        mjd: 58702,
        dut1_seconds: -0.1606829,
    },
    Dut1Sample {
        mjd: 58717,
        dut1_seconds: -0.1546758,
    },
    Dut1Sample {
        mjd: 58732,
        dut1_seconds: -0.1555383,
    },
    Dut1Sample {
        mjd: 58747,
        dut1_seconds: -0.1525531,
    },
    Dut1Sample {
        mjd: 58762,
        dut1_seconds: -0.1528264,
    },
    Dut1Sample {
        mjd: 58777,
        dut1_seconds: -0.1534849,
    },
    Dut1Sample {
        mjd: 58792,
        dut1_seconds: -0.1592823,
    },
    Dut1Sample {
        mjd: 58807,
        dut1_seconds: -0.1649968,
    },
    Dut1Sample {
        mjd: 58822,
        dut1_seconds: -0.1706741,
    },
    Dut1Sample {
        mjd: 58837,
        dut1_seconds: -0.1733478,
    },
    Dut1Sample {
        mjd: 58849,
        dut1_seconds: -0.1771665,
    },
    Dut1Sample {
        mjd: 58852,
        dut1_seconds: -0.1785835,
    },
    Dut1Sample {
        mjd: 58867,
        dut1_seconds: -0.1837291,
    },
    Dut1Sample {
        mjd: 58882,
        dut1_seconds: -0.1921321,
    },
    Dut1Sample {
        mjd: 58897,
        dut1_seconds: -0.1990821,
    },
    Dut1Sample {
        mjd: 58912,
        dut1_seconds: -0.2066780,
    },
    Dut1Sample {
        mjd: 58927,
        dut1_seconds: -0.2199715,
    },
    Dut1Sample {
        mjd: 58942,
        dut1_seconds: -0.2258052,
    },
    Dut1Sample {
        mjd: 58957,
        dut1_seconds: -0.2385795,
    },
    Dut1Sample {
        mjd: 58972,
        dut1_seconds: -0.2436591,
    },
    Dut1Sample {
        mjd: 58987,
        dut1_seconds: -0.2520184,
    },
    Dut1Sample {
        mjd: 59002,
        dut1_seconds: -0.2552647,
    },
    Dut1Sample {
        mjd: 59017,
        dut1_seconds: -0.2503289,
    },
    Dut1Sample {
        mjd: 59031,
        dut1_seconds: -0.2401466,
    },
    Dut1Sample {
        mjd: 59032,
        dut1_seconds: -0.2394911,
    },
    Dut1Sample {
        mjd: 59047,
        dut1_seconds: -0.2224800,
    },
    Dut1Sample {
        mjd: 59062,
        dut1_seconds: -0.2080989,
    },
    Dut1Sample {
        mjd: 59077,
        dut1_seconds: -0.1972989,
    },
    Dut1Sample {
        mjd: 59092,
        dut1_seconds: -0.1864510,
    },
    Dut1Sample {
        mjd: 59107,
        dut1_seconds: -0.1757079,
    },
    Dut1Sample {
        mjd: 59122,
        dut1_seconds: -0.1737046,
    },
    Dut1Sample {
        mjd: 59137,
        dut1_seconds: -0.1699495,
    },
    Dut1Sample {
        mjd: 59152,
        dut1_seconds: -0.1747765,
    },
    Dut1Sample {
        mjd: 59167,
        dut1_seconds: -0.1779854,
    },
    Dut1Sample {
        mjd: 59182,
        dut1_seconds: -0.1792824,
    },
    Dut1Sample {
        mjd: 59197,
        dut1_seconds: -0.1803445,
    },
    Dut1Sample {
        mjd: 59212,
        dut1_seconds: -0.1772460,
    },
    Dut1Sample {
        mjd: 59215,
        dut1_seconds: -0.1753654,
    },
    Dut1Sample {
        mjd: 59227,
        dut1_seconds: -0.1734346,
    },
    Dut1Sample {
        mjd: 59242,
        dut1_seconds: -0.1673581,
    },
    Dut1Sample {
        mjd: 59257,
        dut1_seconds: -0.1694207,
    },
    Dut1Sample {
        mjd: 59272,
        dut1_seconds: -0.1690439,
    },
    Dut1Sample {
        mjd: 59287,
        dut1_seconds: -0.1716062,
    },
    Dut1Sample {
        mjd: 59302,
        dut1_seconds: -0.1722501,
    },
    Dut1Sample {
        mjd: 59317,
        dut1_seconds: -0.1772651,
    },
    Dut1Sample {
        mjd: 59332,
        dut1_seconds: -0.1826840,
    },
    Dut1Sample {
        mjd: 59347,
        dut1_seconds: -0.1833085,
    },
    Dut1Sample {
        mjd: 59362,
        dut1_seconds: -0.1854126,
    },
    Dut1Sample {
        mjd: 59377,
        dut1_seconds: -0.1802184,
    },
    Dut1Sample {
        mjd: 59392,
        dut1_seconds: -0.1711403,
    },
    Dut1Sample {
        mjd: 59396,
        dut1_seconds: -0.1674274,
    },
    Dut1Sample {
        mjd: 59407,
        dut1_seconds: -0.1549573,
    },
    Dut1Sample {
        mjd: 59422,
        dut1_seconds: -0.1455390,
    },
    Dut1Sample {
        mjd: 59437,
        dut1_seconds: -0.1345121,
    },
    Dut1Sample {
        mjd: 59452,
        dut1_seconds: -0.1240309,
    },
    Dut1Sample {
        mjd: 59467,
        dut1_seconds: -0.1144996,
    },
    Dut1Sample {
        mjd: 59482,
        dut1_seconds: -0.1088718,
    },
    Dut1Sample {
        mjd: 59497,
        dut1_seconds: -0.1060565,
    },
    Dut1Sample {
        mjd: 59512,
        dut1_seconds: -0.1055442,
    },
    Dut1Sample {
        mjd: 59527,
        dut1_seconds: -0.1071790,
    },
    Dut1Sample {
        mjd: 59542,
        dut1_seconds: -0.1062251,
    },
    Dut1Sample {
        mjd: 59557,
        dut1_seconds: -0.1071586,
    },
    Dut1Sample {
        mjd: 59572,
        dut1_seconds: -0.1072613,
    },
    Dut1Sample {
        mjd: 59580,
        dut1_seconds: -0.1105073,
    },
    Dut1Sample {
        mjd: 59587,
        dut1_seconds: -0.1107928,
    },
    Dut1Sample {
        mjd: 59602,
        dut1_seconds: -0.1085297,
    },
    Dut1Sample {
        mjd: 59617,
        dut1_seconds: -0.1076739,
    },
    Dut1Sample {
        mjd: 59632,
        dut1_seconds: -0.1035137,
    },
    Dut1Sample {
        mjd: 59647,
        dut1_seconds: -0.1033971,
    },
    Dut1Sample {
        mjd: 59662,
        dut1_seconds: -0.1005623,
    },
    Dut1Sample {
        mjd: 59677,
        dut1_seconds: -0.0985045,
    },
    Dut1Sample {
        mjd: 59692,
        dut1_seconds: -0.0978951,
    },
    Dut1Sample {
        mjd: 59707,
        dut1_seconds: -0.0951911,
    },
    Dut1Sample {
        mjd: 59722,
        dut1_seconds: -0.0978311,
    },
    Dut1Sample {
        mjd: 59737,
        dut1_seconds: -0.0901592,
    },
    Dut1Sample {
        mjd: 59752,
        dut1_seconds: -0.0797551,
    },
    Dut1Sample {
        mjd: 59761,
        dut1_seconds: -0.0686678,
    },
    Dut1Sample {
        mjd: 59767,
        dut1_seconds: -0.0630552,
    },
    Dut1Sample {
        mjd: 59782,
        dut1_seconds: -0.0499632,
    },
    Dut1Sample {
        mjd: 59797,
        dut1_seconds: -0.0347268,
    },
    Dut1Sample {
        mjd: 59812,
        dut1_seconds: -0.0227755,
    },
    Dut1Sample {
        mjd: 59827,
        dut1_seconds: -0.0117027,
    },
    Dut1Sample {
        mjd: 59842,
        dut1_seconds: -0.0075644,
    },
    Dut1Sample {
        mjd: 59857,
        dut1_seconds: -0.0032454,
    },
    Dut1Sample {
        mjd: 59872,
        dut1_seconds: -0.0047862,
    },
    Dut1Sample {
        mjd: 59887,
        dut1_seconds: -0.0118312,
    },
    Dut1Sample {
        mjd: 59902,
        dut1_seconds: -0.0164084,
    },
    Dut1Sample {
        mjd: 59917,
        dut1_seconds: -0.0208038,
    },
    Dut1Sample {
        mjd: 59932,
        dut1_seconds: -0.0176727,
    },
    Dut1Sample {
        mjd: 59945,
        dut1_seconds: -0.0198475,
    },
    Dut1Sample {
        mjd: 59947,
        dut1_seconds: -0.0198120,
    },
    Dut1Sample {
        mjd: 59962,
        dut1_seconds: -0.0176052,
    },
    Dut1Sample {
        mjd: 59977,
        dut1_seconds: -0.0138706,
    },
    Dut1Sample {
        mjd: 59992,
        dut1_seconds: -0.0116897,
    },
    Dut1Sample {
        mjd: 60007,
        dut1_seconds: -0.0146819,
    },
    Dut1Sample {
        mjd: 60022,
        dut1_seconds: -0.0204875,
    },
    Dut1Sample {
        mjd: 60037,
        dut1_seconds: -0.0247405,
    },
    Dut1Sample {
        mjd: 60052,
        dut1_seconds: -0.0316096,
    },
    Dut1Sample {
        mjd: 60067,
        dut1_seconds: -0.0354724,
    },
    Dut1Sample {
        mjd: 60082,
        dut1_seconds: -0.0452544,
    },
    Dut1Sample {
        mjd: 60097,
        dut1_seconds: -0.0462257,
    },
    Dut1Sample {
        mjd: 60112,
        dut1_seconds: -0.0436680,
    },
    Dut1Sample {
        mjd: 60126,
        dut1_seconds: -0.0361336,
    },
    Dut1Sample {
        mjd: 60127,
        dut1_seconds: -0.0353981,
    },
    Dut1Sample {
        mjd: 60142,
        dut1_seconds: -0.0240270,
    },
    Dut1Sample {
        mjd: 60157,
        dut1_seconds: -0.0148009,
    },
    Dut1Sample {
        mjd: 60172,
        dut1_seconds: -0.0062732,
    },
    Dut1Sample {
        mjd: 60187,
        dut1_seconds: 0.0028596,
    },
    Dut1Sample {
        mjd: 60202,
        dut1_seconds: 0.0091238,
    },
    Dut1Sample {
        mjd: 60217,
        dut1_seconds: 0.0123503,
    },
    Dut1Sample {
        mjd: 60232,
        dut1_seconds: 0.0136690,
    },
    Dut1Sample {
        mjd: 60247,
        dut1_seconds: 0.0108288,
    },
    Dut1Sample {
        mjd: 60262,
        dut1_seconds: 0.0103854,
    },
    Dut1Sample {
        mjd: 60277,
        dut1_seconds: 0.0103599,
    },
    Dut1Sample {
        mjd: 60292,
        dut1_seconds: 0.0120425,
    },
    Dut1Sample {
        mjd: 60307,
        dut1_seconds: 0.0088430,
    },
    Dut1Sample {
        mjd: 60310,
        dut1_seconds: 0.0087572,
    },
    Dut1Sample {
        mjd: 60322,
        dut1_seconds: 0.0082712,
    },
    Dut1Sample {
        mjd: 60337,
        dut1_seconds: 0.0065455,
    },
    Dut1Sample {
        mjd: 60352,
        dut1_seconds: 0.0013969,
    },
    Dut1Sample {
        mjd: 60367,
        dut1_seconds: -0.0024598,
    },
    Dut1Sample {
        mjd: 60382,
        dut1_seconds: -0.0077498,
    },
    Dut1Sample {
        mjd: 60397,
        dut1_seconds: -0.0137765,
    },
    Dut1Sample {
        mjd: 60412,
        dut1_seconds: -0.0179880,
    },
    Dut1Sample {
        mjd: 60427,
        dut1_seconds: -0.0190870,
    },
    Dut1Sample {
        mjd: 60442,
        dut1_seconds: -0.0205749,
    },
    Dut1Sample {
        mjd: 60457,
        dut1_seconds: -0.0197433,
    },
    Dut1Sample {
        mjd: 60472,
        dut1_seconds: -0.0182381,
    },
    Dut1Sample {
        mjd: 60487,
        dut1_seconds: -0.0058127,
    },
    Dut1Sample {
        mjd: 60492,
        dut1_seconds: -0.0038615,
    },
    Dut1Sample {
        mjd: 60502,
        dut1_seconds: 0.0090281,
    },
    Dut1Sample {
        mjd: 60517,
        dut1_seconds: 0.0211888,
    },
    Dut1Sample {
        mjd: 60532,
        dut1_seconds: 0.0340489,
    },
    Dut1Sample {
        mjd: 60547,
        dut1_seconds: 0.0449965,
    },
    Dut1Sample {
        mjd: 60562,
        dut1_seconds: 0.0549795,
    },
    Dut1Sample {
        mjd: 60577,
        dut1_seconds: 0.0573175,
    },
    Dut1Sample {
        mjd: 60592,
        dut1_seconds: 0.0595928,
    },
    Dut1Sample {
        mjd: 60607,
        dut1_seconds: 0.0556373,
    },
    Dut1Sample {
        mjd: 60622,
        dut1_seconds: 0.0553117,
    },
    Dut1Sample {
        mjd: 60637,
        dut1_seconds: 0.0520550,
    },
    Dut1Sample {
        mjd: 60652,
        dut1_seconds: 0.0508705,
    },
    Dut1Sample {
        mjd: 60667,
        dut1_seconds: 0.0468958,
    },
    Dut1Sample {
        mjd: 60676,
        dut1_seconds: 0.0463221,
    },
    Dut1Sample {
        mjd: 60682,
        dut1_seconds: 0.0436306,
    },
    Dut1Sample {
        mjd: 60697,
        dut1_seconds: 0.0441669,
    },
    Dut1Sample {
        mjd: 60712,
        dut1_seconds: 0.0454707,
    },
    Dut1Sample {
        mjd: 60727,
        dut1_seconds: 0.0459125,
    },
    Dut1Sample {
        mjd: 60742,
        dut1_seconds: 0.0436977,
    },
    Dut1Sample {
        mjd: 60757,
        dut1_seconds: 0.0420942,
    },
    Dut1Sample {
        mjd: 60772,
        dut1_seconds: 0.0372529,
    },
    Dut1Sample {
        mjd: 60787,
        dut1_seconds: 0.0343595,
    },
    Dut1Sample {
        mjd: 60802,
        dut1_seconds: 0.0297043,
    },
    Dut1Sample {
        mjd: 60817,
        dut1_seconds: 0.0299774,
    },
    Dut1Sample {
        mjd: 60832,
        dut1_seconds: 0.0286828,
    },
    Dut1Sample {
        mjd: 60847,
        dut1_seconds: 0.0348913,
    },
    Dut1Sample {
        mjd: 60857,
        dut1_seconds: 0.0434235,
    },
    Dut1Sample {
        mjd: 60862,
        dut1_seconds: 0.0466102,
    },
    Dut1Sample {
        mjd: 60877,
        dut1_seconds: 0.0575139,
    },
    Dut1Sample {
        mjd: 60892,
        dut1_seconds: 0.0660502,
    },
    Dut1Sample {
        mjd: 60907,
        dut1_seconds: 0.0767694,
    },
    Dut1Sample {
        mjd: 60922,
        dut1_seconds: 0.0875760,
    },
    Dut1Sample {
        mjd: 60937,
        dut1_seconds: 0.0905323,
    },
    Dut1Sample {
        mjd: 60952,
        dut1_seconds: 0.0935841,
    },
    Dut1Sample {
        mjd: 60967,
        dut1_seconds: 0.0943069,
    },
    Dut1Sample {
        mjd: 60982,
        dut1_seconds: 0.0911241,
    },
    Dut1Sample {
        mjd: 60997,
        dut1_seconds: 0.0839031,
    },
    Dut1Sample {
        mjd: 61012,
        dut1_seconds: 0.0780189,
    },
    Dut1Sample {
        mjd: 61027,
        dut1_seconds: 0.0752215,
    },
    Dut1Sample {
        mjd: 61041,
        dut1_seconds: 0.0740869,
    },
    Dut1Sample {
        mjd: 61042,
        dut1_seconds: 0.0741827,
    },
    Dut1Sample {
        mjd: 61057,
        dut1_seconds: 0.0733210,
    },
    Dut1Sample {
        mjd: 61072,
        dut1_seconds: 0.0706818,
    },
    Dut1Sample {
        mjd: 61087,
        dut1_seconds: 0.0699547,
    },
    Dut1Sample {
        mjd: 61102,
        dut1_seconds: 0.0663877,
    },
    Dut1Sample {
        mjd: 61117,
        dut1_seconds: 0.0598464,
    },
    Dut1Sample {
        mjd: 61132,
        dut1_seconds: 0.0500221,
    },
    Dut1Sample {
        mjd: 61147,
        dut1_seconds: 0.0415955,
    },
    Dut1Sample {
        mjd: 61162,
        dut1_seconds: 0.0325068,
    },
    Dut1Sample {
        mjd: 61177,
        dut1_seconds: 0.0259189,
    },
    Dut1Sample {
        mjd: 61192,
        dut1_seconds: 0.0177696,
    },
    Dut1Sample {
        mjd: 61207,
        dut1_seconds: 0.0121361,
    },
    Dut1Sample {
        mjd: 61222,
        dut1_seconds: 0.0144916,
    },
    Dut1Sample {
        mjd: 61237,
        dut1_seconds: 0.0115361,
    },
    Dut1Sample {
        mjd: 61252,
        dut1_seconds: 0.0129378,
    },
    Dut1Sample {
        mjd: 61267,
        dut1_seconds: 0.0094504,
    },
    Dut1Sample {
        mjd: 61282,
        dut1_seconds: 0.0041733,
    },
    Dut1Sample {
        mjd: 61297,
        dut1_seconds: -0.0061949,
    },
    Dut1Sample {
        mjd: 61312,
        dut1_seconds: -0.0206143,
    },
    Dut1Sample {
        mjd: 61327,
        dut1_seconds: -0.0360495,
    },
    Dut1Sample {
        mjd: 61342,
        dut1_seconds: -0.0525600,
    },
    Dut1Sample {
        mjd: 61357,
        dut1_seconds: -0.0676423,
    },
    Dut1Sample {
        mjd: 61360,
        dut1_seconds: -0.0705730,
    },
];

/// Возвращает DUT1 (`UT1 − UTC`, секунды) для момента UTC `jd_utc`.
///
/// Возвращает `None` вне таблицы (`jd_utc < 1972-01-01` или
/// `jd_utc > 2026-11-16 00:00 UTC`) и для не-конечного значения. Внутри
/// таблицы выполняется линейная интерполяция непрерывной величины
/// `DUT1 − (TAI−UTC)` с последующим прибавлением `TAI−UTC` на запрошенный
/// момент, поэтому скачок DUT1 на границе високосной секунды сохраняется.
pub fn dut1_at_utc_jd(jd_utc: f64) -> Option<f64> {
    if !jd_utc.is_finite() || jd_utc < DUT1_FIRST_JD_UTC || jd_utc > DUT1_LAST_JD_UTC {
        return None;
    }
    let first = DUT1_TABLE.first()?;
    let last = DUT1_TABLE.last()?;
    let first_jd = f64::from(first.mjd) + 2_400_000.5;
    let last_jd = f64::from(last.mjd) + 2_400_000.5;
    let query_leap = tai_minus_utc_for_utc_jd(jd_utc)?;

    if jd_utc <= first_jd {
        return Some(first.dut1_seconds);
    }
    if jd_utc >= last_jd {
        return Some(last.dut1_seconds);
    }

    // Бинарный поиск интервала [left, right].
    let mut lo = 0usize;
    let mut hi = DUT1_TABLE.len().saturating_sub(1);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        let mid_jd = f64::from(DUT1_TABLE[mid].mjd) + 2_400_000.5;
        if mid_jd <= jd_utc {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let left = &DUT1_TABLE[lo];
    let right = &DUT1_TABLE[hi];
    let left_jd = f64::from(left.mjd) + 2_400_000.5;
    let right_jd = f64::from(right.mjd) + 2_400_000.5;
    let span = right_jd - left_jd;
    if span <= 0.0 {
        return Some(left.dut1_seconds);
    }
    let left_leap = tai_minus_utc_for_utc_jd(left_jd)?;
    let right_leap = tai_minus_utc_for_utc_jd(right_jd)?;
    let left_y = left.dut1_seconds - f64::from(left_leap);
    let right_y = right.dut1_seconds - f64::from(right_leap);
    let t = (jd_utc - left_jd) / span;
    let y = left_y + t * (right_y - left_y);
    Some(y + f64::from(query_leap))
}

//! Статические данные для ΔT (TT − UT1) и таблицы високосных секунд.
//!
//! Происхождение данных (подробнее — `crates/genitura-data/PROVENANCE.md`):
//!
//! 1. **Историческая таблица 1500–2019 (S15.2020).** Коэффициенты кубических
//!    сплайнов из электронного приложения к статье:
//!    L. V. Morrison, F. R. Stephenson, C. Y. Hohenkerk, M. Zawilski,
//!    «Addendum 2020 to "Measurement of the Earth's rotation: 720 BC to
//!    AD 2015"», Proc. R. Soc. A 477 (2021), 20200776,
//!    <https://doi.org/10.1098/rspa.2020.0776>.
//!    Файл `Table-S15.2020.txt` (версия 2020, диапазон −720…2019):
//!    <https://raw.githubusercontent.com/skyfielders/python-skyfield/master/Table-S15.2020.txt>
//!    SHA-256: `cfcb7dfcac62484f7175b3ca3831ca0345a79b806e8a3ef218093ffd19e5e723`.
//!    Для `Y ∈ [K_i, K_{i+1}]`:
//!    `t = (Y − K_i)/(K_{i+1} − K_i)`, `ΔT = a0 + a1 t + a2 t² + a3 t³`.
//!    В крейт включены строки, начиная с 1500–1600 (нужны для проверки
//!    границы 1600-01-01 TT); гарантированный диапазон начинается с 1600.
//!
//! 2. **Наблюдаемая DUT1 = UT1 − UTC для 1972–2026 (IERS EOP 20 C04).**
//!    См. модуль [`crate::eop_dut1`]: компактная таблица по официальному
//!    ряду EOP (IERS) 20 C04 (`eopc04_IAU2000.62-now`, 0h UTC, UT1−UTC),
//!    снято 2026-12-16T21:30:35Z, SHA-256
//!    `d6618bce0e1b54e77c16e6aacc2c3dda12354b129f47e27ba9efefee68bef96e`.
//!    Для момента UTC `t` в диапазоне таблицы:
//!    `UT1 = UTC + DUT1(t)`,
//!    `ΔT = 32.184 + (TAI−UTC) − DUT1(t)`, источник `ObservedEop`,
//!    неопределённость 0.02 с.
//!
//! 3. **Прогноз 2026-11-16+ (последняя точка EOP).** Кубическая
//!    экстраполяция из F. R. Stephenson, L. V. Morrison, C. Y. Hohenkerk,
//!    «Measurement of the Earth's rotation: 720 BC to AD 2015»,
//!    Proc. R. Soc. A 472 (2016), 20160404,
//!    <https://doi.org/10.1098/rspa.2016.0404> (опубликована HM Nautical
//!    Almanac Office, <http://astro.ukho.gov.uk/nao/lvm/>):
//!    `B = Y − 2000`,
//!    `ΔT = 64 + (521/3000) B + B²/1250 + (121/30000000) B³` секунд.
//!    В ADR-0001 §1.4/§6.3 эта модель используется для прогноза после
//!    последней наблюдённой эпохи; на 2400 г. она даёт ≈ 519.6 с.
//!    В коде она применяется после последней точки таблицы EOP
//!    (2026-11-16 00:00 UTC) с предупреждением `EstimatedDeltaT`.
//!
//! 4. **Таблица високосных секунд.** IANA `leap-seconds.list`,
//!    <https://data.iana.org/time-zones/data/leap-seconds.list>,
//!    обновлён через IERS Bulletin C; SHA-256 файла на 2026-12-16:
//!    `db5a895f16853b03bfc865e8d68f9fc8710ef1740e3400c701cd46a5bbbc3433`.
//!    Последняя запись — `TAI − UTC = 37 с` с 2017-01-01; новых
//!    високосных секунд на 2026-12-16 не объявлено (Bulletin C).
//!    Файл действителен до 2027-06-28; при обновлении таблицы обновить
//!    SHA-256 и эту константу.
//!
//! 5. **Оценки неопределённости ΔT.** Округлённые значения из таблицы
//!    погрешностей HMNAO/SMH (публикация <http://astro.ukho.gov.uk/nao/lvm/>,
//!    транскрипция: <https://github.com/ytliu0/DeltaT>, файл `DeltaT.py`,
//!    `eps_tab`), линейно интерполированные по годам. Используются для
//!    исторического сегмента (1600–1972) и прогнозного сегмента (после
//!    последней точки EOP); для наблюдаемого сегмента 1972–2026 действует
//!    консервативная оценка [`crate::eop_dut1::DUT1_UNCERTAINTY_SECONDS`]
//!    = 0.02 с. Это оценки масштаба 1σ из первоисточника, а не
//!    гарантированные границы.
//!
//! Данные Swiss Ephemeris (AGPL) не копировались и не использовались как
//! источник таблицы; численные сверки выполняются только в тестах.

/// Версия встроенной IANA tzdb (`jiff-tzdb 1.0.0`, включённая в `jiff 1.1.1`).
///
/// Строка взята из `jiff-tzdb-1.0.0/tzname.rs` (`VERSION`). При обновлении
/// `jiff`/`jiff-tzdb` значение нужно сверить и обновить вручную.
pub const TZDB_VERSION: &str = "2026f";

/// Идентификатор набора данных и моделей ΔT для метаданных происхождения.
pub const DELTA_T_MODEL_ID: &str = "SMH2021-S15.2020 + IERS-EOP20-C04(1972-2026) + IANA-leap-seconds.list(2026-12-16) + SMH2016-cubic";

/// Строка кубического сплайна S15.2020 для ΔT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct S15Row {
    /// Начало интервала в десятичных годах (`K_i`).
    pub start_year: f64,
    /// Конец интервала в десятичных годах (`K_{i+1}`).
    pub end_year: f64,
    /// Свободный член `a0`.
    pub a0: f64,
    /// Коэффициент `a1`.
    pub a1: f64,
    /// Коэффициент `a2`.
    pub a2: f64,
    /// Коэффициент `a3`.
    pub a3: f64,
}

/// Строки S15.2020 со 1500 по 2019 год (строки 7–58 исходной таблицы).
pub const S15_ROWS: &[S15Row] = &[
    S15Row {
        start_year: 1500.0,
        end_year: 1600.0,
        a0: 292.343,
        a1: -192.841,
        a2: -6.572,
        a3: 16.197,
    },
    S15Row {
        start_year: 1600.0,
        end_year: 1650.0,
        a0: 109.127,
        a1: -78.697,
        a2: 10.505,
        a3: 3.018,
    },
    S15Row {
        start_year: 1650.0,
        end_year: 1720.0,
        a0: 43.952,
        a1: -68.089,
        a2: 38.333,
        a3: -2.127,
    },
    S15Row {
        start_year: 1720.0,
        end_year: 1800.0,
        a0: 12.068,
        a1: 2.507,
        a2: 41.731,
        a3: -37.939,
    },
    S15Row {
        start_year: 1800.0,
        end_year: 1810.0,
        a0: 18.367,
        a1: -3.481,
        a2: -1.126,
        a3: 1.918,
    },
    S15Row {
        start_year: 1810.0,
        end_year: 1820.0,
        a0: 15.678,
        a1: 0.021,
        a2: 4.629,
        a3: -3.812,
    },
    S15Row {
        start_year: 1820.0,
        end_year: 1830.0,
        a0: 16.516,
        a1: -2.157,
        a2: -6.806,
        a3: 3.250,
    },
    S15Row {
        start_year: 1830.0,
        end_year: 1840.0,
        a0: 10.804,
        a1: -6.018,
        a2: 2.944,
        a3: -0.096,
    },
    S15Row {
        start_year: 1840.0,
        end_year: 1850.0,
        a0: 7.634,
        a1: -0.416,
        a2: 2.658,
        a3: -0.539,
    },
    S15Row {
        start_year: 1850.0,
        end_year: 1855.0,
        a0: 9.338,
        a1: 1.642,
        a2: 0.261,
        a3: -0.883,
    },
    S15Row {
        start_year: 1855.0,
        end_year: 1860.0,
        a0: 10.357,
        a1: -0.486,
        a2: -2.389,
        a3: 1.558,
    },
    S15Row {
        start_year: 1860.0,
        end_year: 1865.0,
        a0: 9.040,
        a1: -0.591,
        a2: 2.284,
        a3: -2.477,
    },
    S15Row {
        start_year: 1865.0,
        end_year: 1870.0,
        a0: 8.255,
        a1: -3.456,
        a2: -5.148,
        a3: 2.720,
    },
    S15Row {
        start_year: 1870.0,
        end_year: 1875.0,
        a0: 2.371,
        a1: -5.593,
        a2: 3.011,
        a3: -0.914,
    },
    S15Row {
        start_year: 1875.0,
        end_year: 1880.0,
        a0: -1.126,
        a1: -2.314,
        a2: 0.269,
        a3: -0.039,
    },
    S15Row {
        start_year: 1880.0,
        end_year: 1885.0,
        a0: -3.210,
        a1: -1.893,
        a2: 0.152,
        a3: 0.563,
    },
    S15Row {
        start_year: 1885.0,
        end_year: 1890.0,
        a0: -4.388,
        a1: 0.101,
        a2: 1.842,
        a3: -1.438,
    },
    S15Row {
        start_year: 1890.0,
        end_year: 1895.0,
        a0: -3.884,
        a1: -0.531,
        a2: -2.474,
        a3: 1.871,
    },
    S15Row {
        start_year: 1895.0,
        end_year: 1900.0,
        a0: -5.017,
        a1: 0.134,
        a2: 3.138,
        a3: -0.232,
    },
    S15Row {
        start_year: 1900.0,
        end_year: 1905.0,
        a0: -1.977,
        a1: 5.715,
        a2: 2.443,
        a3: -1.257,
    },
    S15Row {
        start_year: 1905.0,
        end_year: 1910.0,
        a0: 4.923,
        a1: 6.828,
        a2: -1.329,
        a3: 0.720,
    },
    S15Row {
        start_year: 1910.0,
        end_year: 1915.0,
        a0: 11.142,
        a1: 6.330,
        a2: 0.831,
        a3: -0.825,
    },
    S15Row {
        start_year: 1915.0,
        end_year: 1920.0,
        a0: 17.479,
        a1: 5.518,
        a2: -1.643,
        a3: 0.262,
    },
    S15Row {
        start_year: 1920.0,
        end_year: 1925.0,
        a0: 21.617,
        a1: 3.020,
        a2: -0.856,
        a3: 0.008,
    },
    S15Row {
        start_year: 1925.0,
        end_year: 1930.0,
        a0: 23.789,
        a1: 1.333,
        a2: -0.831,
        a3: 0.127,
    },
    S15Row {
        start_year: 1930.0,
        end_year: 1935.0,
        a0: 24.418,
        a1: 0.052,
        a2: -0.449,
        a3: 0.142,
    },
    S15Row {
        start_year: 1935.0,
        end_year: 1940.0,
        a0: 24.164,
        a1: -0.419,
        a2: -0.022,
        a3: 0.702,
    },
    S15Row {
        start_year: 1940.0,
        end_year: 1945.0,
        a0: 24.426,
        a1: 1.645,
        a2: 2.086,
        a3: -1.106,
    },
    S15Row {
        start_year: 1945.0,
        end_year: 1950.0,
        a0: 27.050,
        a1: 2.499,
        a2: -1.232,
        a3: 0.614,
    },
    S15Row {
        start_year: 1950.0,
        end_year: 1953.0,
        a0: 28.932,
        a1: 1.127,
        a2: 0.220,
        a3: -0.277,
    },
    S15Row {
        start_year: 1953.0,
        end_year: 1956.0,
        a0: 30.002,
        a1: 0.737,
        a2: -0.610,
        a3: 0.631,
    },
    S15Row {
        start_year: 1956.0,
        end_year: 1959.0,
        a0: 30.760,
        a1: 1.409,
        a2: 1.282,
        a3: -0.799,
    },
    S15Row {
        start_year: 1959.0,
        end_year: 1962.0,
        a0: 32.652,
        a1: 1.577,
        a2: -1.115,
        a3: 0.507,
    },
    S15Row {
        start_year: 1962.0,
        end_year: 1965.0,
        a0: 33.621,
        a1: 0.868,
        a2: 0.406,
        a3: 0.199,
    },
    S15Row {
        start_year: 1965.0,
        end_year: 1968.0,
        a0: 35.093,
        a1: 2.275,
        a2: 1.002,
        a3: -0.414,
    },
    S15Row {
        start_year: 1968.0,
        end_year: 1971.0,
        a0: 37.956,
        a1: 3.035,
        a2: -0.242,
        a3: 0.202,
    },
    S15Row {
        start_year: 1971.0,
        end_year: 1974.0,
        a0: 40.951,
        a1: 3.157,
        a2: 0.364,
        a3: -0.229,
    },
    S15Row {
        start_year: 1974.0,
        end_year: 1977.0,
        a0: 44.244,
        a1: 3.199,
        a2: -0.323,
        a3: 0.172,
    },
    S15Row {
        start_year: 1977.0,
        end_year: 1980.0,
        a0: 47.291,
        a1: 3.069,
        a2: 0.193,
        a3: -0.192,
    },
    S15Row {
        start_year: 1980.0,
        end_year: 1983.0,
        a0: 50.361,
        a1: 2.878,
        a2: -0.384,
        a3: 0.081,
    },
    S15Row {
        start_year: 1983.0,
        end_year: 1986.0,
        a0: 52.936,
        a1: 2.354,
        a2: -0.140,
        a3: -0.165,
    },
    S15Row {
        start_year: 1986.0,
        end_year: 1989.0,
        a0: 54.984,
        a1: 1.577,
        a2: -0.637,
        a3: 0.448,
    },
    S15Row {
        start_year: 1989.0,
        end_year: 1992.0,
        a0: 56.373,
        a1: 1.648,
        a2: 0.708,
        a3: -0.276,
    },
    S15Row {
        start_year: 1992.0,
        end_year: 1995.0,
        a0: 58.453,
        a1: 2.235,
        a2: -0.121,
        a3: 0.110,
    },
    S15Row {
        start_year: 1995.0,
        end_year: 1998.0,
        a0: 60.678,
        a1: 2.324,
        a2: 0.210,
        a3: -0.313,
    },
    S15Row {
        start_year: 1998.0,
        end_year: 2001.0,
        a0: 62.898,
        a1: 1.804,
        a2: -0.729,
        a3: 0.109,
    },
    S15Row {
        start_year: 2001.0,
        end_year: 2004.0,
        a0: 64.083,
        a1: 0.674,
        a2: -0.402,
        a3: 0.199,
    },
    S15Row {
        start_year: 2004.0,
        end_year: 2007.0,
        a0: 64.553,
        a1: 0.466,
        a2: 0.194,
        a3: -0.017,
    },
    S15Row {
        start_year: 2007.0,
        end_year: 2010.0,
        a0: 65.197,
        a1: 0.804,
        a2: 0.144,
        a3: -0.084,
    },
    S15Row {
        start_year: 2010.0,
        end_year: 2013.0,
        a0: 66.061,
        a1: 0.839,
        a2: -0.109,
        a3: 0.128,
    },
    S15Row {
        start_year: 2013.0,
        end_year: 2016.0,
        a0: 66.920,
        a1: 1.007,
        a2: 0.277,
        a3: -0.095,
    },
    S15Row {
        start_year: 2016.0,
        end_year: 2019.0,
        a0: 68.109,
        a1: 1.277,
        a2: -0.007,
        a3: -0.139,
    },
];

/// Находит строку S15.2020, покрывающую десятичный год `year`.
///
/// На общей границе выбирается следующая строка (непрерывность сплайна
/// сохранена в исходной таблице).
pub fn s15_row_for_year(year: f64) -> Option<&'static S15Row> {
    if !year.is_finite() || year < 1500.0 || year > 2019.0 {
        return None;
    }
    S15_ROWS
        .iter()
        .find(|row| year >= row.start_year && year < row.end_year)
        .or_else(|| S15_ROWS.last().filter(|row| year <= row.end_year))
}

/// Вычисляет ΔT по кубическому сплайну S15.2020 для `year ∈ [1500, 2019]`.
pub fn evaluate_s15(year: f64) -> Option<f64> {
    let row = s15_row_for_year(year)?;
    let span = row.end_year - row.start_year;
    if span <= 0.0 {
        return None;
    }
    let t = (year - row.start_year) / span;
    let value = row.a0 + t * (row.a1 + t * (row.a2 + t * row.a3));
    value.is_finite().then_some(value)
}

/// Прогнозная кубическая экстраполяция SMH 2016 для `year >= 2026`.
///
/// Возвращает `None` для не-конечного года или года вне области применения.
pub fn evaluate_smh2016_extrapolation(year: f64) -> Option<f64> {
    if !year.is_finite() || year < 2026.0 || year > 2501.0 {
        return None;
    }
    const C0: f64 = 64.0;
    const C1: f64 = 521.0 / 3000.0;
    const C2: f64 = 1.0 / 1250.0;
    const C3: f64 = 121.0 / 30_000_000.0;
    let b = year - 2000.0;
    let value = C0 + b * (C1 + b * (C2 + b * C3));
    value.is_finite().then_some(value)
}

/// Запись таблицы високосных секунд IANA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeapSecond {
    /// Секунды от 1900-01-01 00:00:00 (NTP timestamp) до даты вступления.
    pub ntp_seconds: i64,
    /// `TAI − UTC` в секундах, начиная с этой даты (включительно).
    pub tai_minus_utc: i32,
}

/// Эпоха NTP (1900-01-01 00:00:00) в юлианских датах непрерывной шкалы UTC.
pub const NTP_EPOCH_JD_UTC: f64 = 2_415_020.5;

/// Таблица високосных секунд IANA `leap-seconds.list` (обновление 2026-12-16).
///
/// Последняя запись: `TAI − UTC = 37 с` с 2017-01-01.
pub const LEAP_SECONDS: &[LeapSecond] = &[
    LeapSecond {
        ntp_seconds: 2_272_060_800,
        tai_minus_utc: 10,
    }, // 1972-01-01
    LeapSecond {
        ntp_seconds: 2_287_785_600,
        tai_minus_utc: 11,
    }, // 1972-07-01
    LeapSecond {
        ntp_seconds: 2_303_683_200,
        tai_minus_utc: 12,
    }, // 1973-01-01
    LeapSecond {
        ntp_seconds: 2_335_219_200,
        tai_minus_utc: 13,
    }, // 1974-01-01
    LeapSecond {
        ntp_seconds: 2_366_755_200,
        tai_minus_utc: 14,
    }, // 1975-01-01
    LeapSecond {
        ntp_seconds: 2_398_291_200,
        tai_minus_utc: 15,
    }, // 1976-01-01
    LeapSecond {
        ntp_seconds: 2_429_913_600,
        tai_minus_utc: 16,
    }, // 1977-01-01
    LeapSecond {
        ntp_seconds: 2_461_449_600,
        tai_minus_utc: 17,
    }, // 1978-01-01
    LeapSecond {
        ntp_seconds: 2_492_985_600,
        tai_minus_utc: 18,
    }, // 1979-01-01
    LeapSecond {
        ntp_seconds: 2_524_521_600,
        tai_minus_utc: 19,
    }, // 1980-01-01
    LeapSecond {
        ntp_seconds: 2_571_782_400,
        tai_minus_utc: 20,
    }, // 1981-07-01
    LeapSecond {
        ntp_seconds: 2_603_318_400,
        tai_minus_utc: 21,
    }, // 1982-07-01
    LeapSecond {
        ntp_seconds: 2_634_854_400,
        tai_minus_utc: 22,
    }, // 1983-07-01
    LeapSecond {
        ntp_seconds: 2_698_012_800,
        tai_minus_utc: 23,
    }, // 1985-07-01
    LeapSecond {
        ntp_seconds: 2_776_982_400,
        tai_minus_utc: 24,
    }, // 1988-01-01
    LeapSecond {
        ntp_seconds: 2_840_140_800,
        tai_minus_utc: 25,
    }, // 1990-01-01
    LeapSecond {
        ntp_seconds: 2_871_676_800,
        tai_minus_utc: 26,
    }, // 1991-01-01
    LeapSecond {
        ntp_seconds: 2_918_937_600,
        tai_minus_utc: 27,
    }, // 1992-07-01
    LeapSecond {
        ntp_seconds: 2_950_473_600,
        tai_minus_utc: 28,
    }, // 1993-07-01
    LeapSecond {
        ntp_seconds: 2_982_009_600,
        tai_minus_utc: 29,
    }, // 1994-07-01
    LeapSecond {
        ntp_seconds: 3_029_443_200,
        tai_minus_utc: 30,
    }, // 1996-01-01
    LeapSecond {
        ntp_seconds: 3_076_704_000,
        tai_minus_utc: 31,
    }, // 1997-07-01
    LeapSecond {
        ntp_seconds: 3_124_137_600,
        tai_minus_utc: 32,
    }, // 1999-01-01
    LeapSecond {
        ntp_seconds: 3_345_062_400,
        tai_minus_utc: 33,
    }, // 2006-01-01
    LeapSecond {
        ntp_seconds: 3_439_756_800,
        tai_minus_utc: 34,
    }, // 2009-01-01
    LeapSecond {
        ntp_seconds: 3_550_089_600,
        tai_minus_utc: 35,
    }, // 2012-07-01
    LeapSecond {
        ntp_seconds: 3_644_697_600,
        tai_minus_utc: 36,
    }, // 2015-07-01
    LeapSecond {
        ntp_seconds: 3_692_217_600,
        tai_minus_utc: 37,
    }, // 2017-01-01
];

/// Последняя дата обновления `leap-seconds.list` в NTP-секундах
/// (2026-07-06 07:44:57 UTC).
pub const LEAP_SECONDS_LAST_UPDATE_NTP: i64 = 3_992_312_697;
/// Срок действия `leap-seconds.list`, указанный в файле (2027-06-28).
pub const LEAP_SECONDS_EXPIRES: &str = "2027-06-28";
/// SHA-256 файла `leap-seconds.list`, с которого снята таблица.
pub const LEAP_SECONDS_SHA256: &str =
    "db5a895f16853b03bfc865e8d68f9fc8710ef1740e3400c701cd46a5bbbc3433";

/// Юлианская дата (непрерывная UTC) вступления в силу записи о високосной секунде.
pub fn leap_second_jd_utc(entry: LeapSecond) -> f64 {
    NTP_EPOCH_JD_UTC + entry.ntp_seconds as f64 / 86_400.0
}

/// Возвращает `TAI − UTC` для момента UTC `jd_utc` (включительно с даты вступления).
///
/// Для дат до 1972-01-01 возвращает `None`: таблица високосных секунд там
/// не применяется.
pub fn tai_minus_utc_for_utc_jd(jd_utc: f64) -> Option<i32> {
    if !jd_utc.is_finite() {
        return None;
    }
    let mut result = None;
    for &entry in LEAP_SECONDS {
        if jd_utc >= leap_second_jd_utc(entry) {
            result = Some(entry.tai_minus_utc);
        } else {
            break;
        }
    }
    result
}

/// Юлианская дата начала действия таблицы високосных секунд (1972-01-01 UTC).
pub fn first_leap_second_jd_utc() -> f64 {
    LEAP_SECONDS
        .first()
        .map(|&entry| leap_second_jd_utc(entry))
        .unwrap_or(f64::NAN)
}

/// Таблица неопределённости ΔT (десятичный год, секунды).
///
/// Значения — округлённые оценки HMNAO/SMH 2016/2021 (см. шапку модуля),
/// линейно интерполируются. Используются для исторического сегмента
/// (1600–1972) и прогнозного сегмента после последней точки EOP; для
/// наблюдаемого сегмента 1972–2026 действует оценка 0.02 с из
/// [`crate::eop_dut1::DUT1_UNCERTAINTY_SECONDS`].
pub const UNCERTAINTY_TABLE: &[(f64, f64)] = &[
    (1600.0, 19.84),
    (1620.0, 20.0),
    (1660.0, 15.0),
    (1670.0, 10.0),
    (1680.0, 5.0),
    (1730.0, 2.0),
    (1770.0, 1.0),
    (1800.0, 0.5),
    (1802.0, 0.4),
    (1805.0, 0.3),
    (1809.0, 0.2),
    (1831.0, 0.1),
    (1870.0, 0.05),
    (2025.0, 0.1),
    (2025.5, 0.2),
    (2026.0, 1.0),
    (2030.0, 2.0),
    (2040.0, 4.0),
    (2050.0, 6.0),
    (2100.0, 10.0),
    (2200.0, 20.0),
    (2300.0, 30.0),
    (2400.0, 50.0),
    (2500.0, 100.0),
];

/// Линейно интерполирует оценку неопределённости ΔT для `year ∈ [1600, 2500]`.
pub fn uncertainty_seconds(year: f64) -> Option<f64> {
    if !year.is_finite() {
        return None;
    }
    if year <= UNCERTAINTY_TABLE[0].0 {
        return Some(UNCERTAINTY_TABLE[0].1);
    }
    let last = *UNCERTAINTY_TABLE.last()?;
    if year >= last.0 {
        return Some(last.1);
    }
    for pair in UNCERTAINTY_TABLE.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if year >= x0 && year <= x1 {
            let t = (year - x0) / (x1 - x0);
            return Some(y0 + t * (y1 - y0));
        }
    }
    None
}

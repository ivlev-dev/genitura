//! Преобразования шкал времени: леап-секунды, ΔT, TT→TDB и гарантированный
//! диапазон.

use genitura_core::{DeltaTSource, Error, JulianDate, Tdb, TimeError, Tt};
use genitura_data::{
    evaluate_s15, evaluate_smh2016_extrapolation, tai_minus_utc_for_utc_jd, uncertainty_seconds,
};

use crate::delta_t::DeltaT;
use crate::jd::decimal_year_from_jd;

/// Секунд в сутках.
pub(crate) const SECONDS_PER_DAY: f64 = 86_400.0;
/// Точное определение TT = TAI + 32.184 с.
pub(crate) const TT_MINUS_TAI_SECONDS: f64 = 32.184;

/// Начало гарантированного диапазона: JD 1600-01-01 00:00:00 TT (включительно).
pub(crate) const JD_1600_01_01_TT: f64 = 2_305_447.5;
/// Конец гарантированного диапазона: JD 2401-01-01 00:00:00 TT (исключительно).
pub(crate) const JD_2401_01_01_TT: f64 = 2_598_007.5;
/// Граница применения таблицы високосных секунд: JD 1972-01-01 00:00:00 UTC.
pub(crate) const JD_1972_01_01_UTC: f64 = 2_441_317.5;
/// Начало прогнозного периода ΔT: JD 2026-01-01 00:00:00 UTC.
pub(crate) const JD_2026_01_01_UTC: f64 = 2_461_041.5;

/// Запас вокруг границ диапазона, внутри которого вычисляется точный TT;
/// вне него дата заведомо вне диапазона при любом смещении зоны/долготе.
pub(crate) const RANGE_MARGIN_DAYS: f64 = 3.0;

/// Консервативная оценка неопределённости ΔT в 1972–2026 при `DUT1 = 0`
/// (IERS удерживает |UT1 − UTC| < 0.9 с).
pub(crate) const DUT1_UNCERTAINTY_SECONDS: f64 = 0.9;

/// Проверяет, что `tt_jd` лежит в `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`.
pub(crate) fn check_tt_range(tt_jd: f64) -> Result<(), Error> {
    if !tt_jd.is_finite() {
        return Err(Error::Time(TimeError::NonFinite { field: "tt" }));
    }
    if !(JD_1600_01_01_TT..JD_2401_01_01_TT).contains(&tt_jd) {
        return Err(outside_error(tt_jd));
    }
    Ok(())
}

/// Строит ошибку выхода за гарантированный диапазон с приблизительным TT.
pub(crate) fn outside_error(approx_tt_jd: f64) -> Error {
    let requested_tt = match JulianDate::<Tt>::from_jd(approx_tt_jd) {
        Ok(value) => value,
        Err(_) => {
            return Error::Time(TimeError::NonFinite {
                field: "requested_tt",
            });
        }
    };
    Error::Time(TimeError::OutsideGuaranteedRange { requested_tt })
}

/// Быстрая проверка заведомого выхода за диапазон по дате-основанию
/// (UTC/UT1) с приблизительным смещением TT − UTC/UT1 в секундах.
///
/// Возвращает `Some(Error)`, только если дата отстоит от границ больше чем
/// на [`RANGE_MARGIN_DAYS`]; иначе требуется точное вычисление TT и
/// [`check_tt_range`].
pub(crate) fn early_outside_error(base_jd: f64, approx_offset_seconds: f64) -> Option<Error> {
    if !base_jd.is_finite() {
        return Some(Error::Time(TimeError::NonFinite { field: "time" }));
    }
    if base_jd < JD_1600_01_01_TT - RANGE_MARGIN_DAYS
        || base_jd > JD_2401_01_01_TT + RANGE_MARGIN_DAYS
    {
        Some(outside_error(
            base_jd + approx_offset_seconds / SECONDS_PER_DAY,
        ))
    } else {
        None
    }
}

/// Поиск `TAI − UTC` с допуском на малую ошибку округления f64 у нижней
/// границы таблицы (1972-01-01): не более секунды ниже первой записи
/// трактуется как первая запись, а не как отсутствие данных.
fn tai_lookup_lenient(utc_jd: f64) -> Option<i32> {
    if let Some(tai) = tai_minus_utc_for_utc_jd(utc_jd) {
        return Some(tai);
    }
    let first_jd = genitura_data::first_leap_second_jd_utc();
    if utc_jd.is_finite() && utc_jd >= first_jd - 1.0 / SECONDS_PER_DAY && utc_jd < first_jd {
        return genitura_data::LEAP_SECONDS
            .first()
            .map(|entry| entry.tai_minus_utc);
    }
    None
}

/// `TAI − UTC` для момента UTC `utc_jd` (после 1972-01-01).
pub(crate) fn tai_minus_utc(utc_jd: f64) -> Result<i32, Error> {
    tai_lookup_lenient(utc_jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))
}

/// Переводит TT JD в UTC JD обращением `TT = UTC + 32.184 + (TAI−UTC)`.
///
/// Использует итерацию по таблице високосных секунд (сходится за 1–2 шага;
/// скачок на границе високосной секунды обрабатывается выбором ветви).
pub(crate) fn utc_from_tt_jd(tt_jd: f64) -> f64 {
    // Начальное приближение вычитает только 32.184 с, чтобы гарантированно
    // попасть внутрь области таблицы даже на нижней границе 1972-01-01.
    let mut utc = tt_jd - TT_MINUS_TAI_SECONDS / SECONDS_PER_DAY;
    for _ in 0..6 {
        let Some(tai) = tai_lookup_lenient(utc) else {
            break;
        };
        let candidate = tt_jd - (TT_MINUS_TAI_SECONDS + f64::from(tai)) / SECONDS_PER_DAY;
        if (candidate - utc).abs() < 1e-12 {
            utc = candidate;
            break;
        }
        utc = candidate;
    }
    utc
}

/// ΔT для момента, заданного в UTC-подобной шкале (UTC после 1972-01-01,
/// UT1/гражданское основание до 1972-01-01 или LMT).
///
/// Сегменты:
/// - до 1972-01-01: S15.2020 (`HistoricalTable`);
/// - 1972-01-01 .. 2026-01-01: `32.184 + (TAI−UTC)` при `DUT1 = 0`
///   (`ObservedEop`, неопределённость 0.9 с);
/// - с 2026-01-01: кубическая экстраполяция SMH 2016 (`PolynomialModel`,
///   оценка неопределённости растёт по таблице HMNAO/SMH).
pub(crate) fn delta_t_for_utc_like(jd: f64) -> Result<DeltaT, Error> {
    if !jd.is_finite() {
        return Err(Error::Time(TimeError::NonFinite { field: "time" }));
    }
    if jd < JD_1972_01_01_UTC {
        let year = decimal_year_from_jd(jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let seconds = evaluate_s15(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let uncertainty =
            uncertainty_seconds(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(seconds, uncertainty, DeltaTSource::HistoricalTable)
    } else if jd < JD_2026_01_01_UTC {
        let tai = tai_minus_utc(jd)?;
        DeltaT::new(
            TT_MINUS_TAI_SECONDS + f64::from(tai),
            DUT1_UNCERTAINTY_SECONDS,
            DeltaTSource::ObservedEop,
        )
    } else {
        let year = decimal_year_from_jd(jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let seconds = evaluate_smh2016_extrapolation(year)
            .ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let uncertainty =
            uncertainty_seconds(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(seconds, uncertainty, DeltaTSource::PolynomialModel)
    }
}

/// ΔT как функция момента TT (внутренняя реализация без проверки диапазона).
pub(crate) fn delta_t_at_tt_jd(tt_jd: f64) -> Result<DeltaT, Error> {
    // Первый момент UTC 1972-01-01 00:00:00 соответствует TT = UTC + 42.184 с.
    let cutoff_1972_tt = JD_1972_01_01_UTC + (TT_MINUS_TAI_SECONDS + 10.0) / SECONDS_PER_DAY;
    // Первый момент 2026-01-01 00:00:00 UTC при последней записи TAI−UTC = 37 с.
    let cutoff_2026_tt = JD_2026_01_01_UTC + (TT_MINUS_TAI_SECONDS + 37.0) / SECONDS_PER_DAY;

    if tt_jd < cutoff_1972_tt {
        let year = decimal_year_from_jd(tt_jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let seconds = evaluate_s15(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let uncertainty =
            uncertainty_seconds(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(seconds, uncertainty, DeltaTSource::HistoricalTable)
    } else if tt_jd < cutoff_2026_tt {
        let utc = utc_from_tt_jd(tt_jd);
        let tai = tai_minus_utc(utc)?;
        DeltaT::new(
            TT_MINUS_TAI_SECONDS + f64::from(tai),
            DUT1_UNCERTAINTY_SECONDS,
            DeltaTSource::ObservedEop,
        )
    } else {
        let year = decimal_year_from_jd(tt_jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let seconds = evaluate_smh2016_extrapolation(year)
            .ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let uncertainty =
            uncertainty_seconds(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(seconds, uncertainty, DeltaTSource::PolynomialModel)
    }
}

/// ΔT (`TT − UT1`) для момента в шкале TT.
///
/// Определена на всём гарантированном диапазоне
/// `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`; вне него возвращается
/// [`TimeError::DeltaTUnavailable`].
///
/// Для дат после последней наблюдённой эпохи (2026-01-01) источник —
/// [`DeltaTSource::PolynomialModel`], а [`DeltaT::warnings`] содержит
/// [`genitura_core::Warning::EstimatedDeltaT`].
pub fn delta_t(tt: JulianDate<Tt>) -> Result<DeltaT, Error> {
    let tt_jd = tt.to_jd();
    if !(JD_1600_01_01_TT..JD_2401_01_01_TT).contains(&tt_jd) {
        return Err(Error::Time(TimeError::DeltaTUnavailable));
    }
    delta_t_at_tt_jd(tt_jd)
}

/// Разность TDB − TT в секундах по упрощённой формуле USNO.
///
/// `TDB − TT = 0.001657 sin(g) + 0.000022 sin(l − g)` секунд,
/// `g = 357.53° + 0.9856003° (JD_TT − 2451545.0)`,
/// `l = 246.11° + 0.9025179° (JD_TT − 2451545.0)`.
/// Главный годовой член имеет амплитуду ≈1.66 мс; отброшенные планетные
/// члены полной модели Fairhead & Bretagnon (1990) имеют порядок десятков
/// микросекунд, что существенно меньше 1 мс и дискретности f64 JD (~40 мкс).
pub(crate) fn tdb_minus_tt_seconds(tt_jd: f64) -> f64 {
    let days = tt_jd - 2_451_545.0;
    let g = (357.53 + 0.985_600_3 * days).rem_euclid(360.0);
    let l = (246.11 + 0.902_517_9 * days).rem_euclid(360.0);
    let g_rad = g.to_radians();
    let l_minus_g_rad = (l - g).to_radians();
    0.001_657 * g_rad.sin() + 0.000_022 * l_minus_g_rad.sin()
}

/// TDB JD из TT JD.
pub(crate) fn tt_jd_to_tdb_jd(tt_jd: f64) -> f64 {
    tt_jd + tdb_minus_tt_seconds(tt_jd) / SECONDS_PER_DAY
}

/// Проверяет, что TDB JD конечен (для преобразования в `JulianDate<Tdb>`).
pub(crate) fn jd_tdb(jd: f64) -> Result<JulianDate<Tdb>, Error> {
    JulianDate::<Tdb>::from_jd(jd)
}

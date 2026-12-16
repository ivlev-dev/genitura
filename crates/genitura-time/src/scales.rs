//! Преобразования шкал времени: леап-секунды, ΔT, TT→TDB и гарантированный
//! диапазон.
//!
//! В наблюдаемом сегменте 1972–2026 используется таблица IERS EOP 20 C04
//! (`DUT1 = UT1 − UTC`): `UT1 = UTC + DUT1(t)`,
//! `ΔT = 32.184 + (TAI−UTC) − DUT1(t)`, источник `ObservedEop`.
//! После последней точки EOP (2026-11-16 00:00 UTC) — прогнозная модель
//! SMH 2016 с `EstimatedDeltaT`; до 1972-01-01 — историческая таблица
//! S15.2020.

use genitura_core::{DeltaTSource, Error, JulianDate, Tdb, TimeError, Tt};
use genitura_data::{
    DUT1_FIRST_JD_UTC, DUT1_LAST_JD_UTC, DUT1_UNCERTAINTY_SECONDS, dut1_at_utc_jd, evaluate_s15,
    evaluate_smh2016_extrapolation, tai_minus_utc_for_utc_jd, uncertainty_seconds,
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

/// Запас вокруг границ диапазона, внутри которого вычисляется точный TT;
/// вне него дата заведомо вне диапазона при любом смещении зоны/долготе.
pub(crate) const RANGE_MARGIN_DAYS: f64 = 3.0;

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

/// Поиск DUT1 с допуском на ошибку округления f64 у границ таблицы EOP
/// (не более секунды за пределами диапазона). Используется только при
/// обращении TT→UTC, где граница таблицы задана через TT.
fn dut1_lookup_lenient(utc_jd: f64) -> Option<f64> {
    if let Some(dut1) = dut1_at_utc_jd(utc_jd) {
        return Some(dut1);
    }
    if (DUT1_FIRST_JD_UTC - 1.0 / SECONDS_PER_DAY..DUT1_FIRST_JD_UTC).contains(&utc_jd) {
        return dut1_at_utc_jd(DUT1_FIRST_JD_UTC);
    }
    if utc_jd > DUT1_LAST_JD_UTC && utc_jd <= DUT1_LAST_JD_UTC + 1.0 / SECONDS_PER_DAY {
        return dut1_at_utc_jd(DUT1_LAST_JD_UTC);
    }
    None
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

/// Результаты разрешения момента UTC после 1972-01-01 в шкалах TT/UT1 и ΔT.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UtcScales {
    pub(crate) tt_jd: f64,
    pub(crate) ut1_jd: f64,
    pub(crate) delta_t: DeltaT,
}

/// Разрешает момент UTC (после 1972-01-01) в TT/UT1/ΔT.
///
/// В наблюдаемом сегменте 1972-01-01 … 2026-11-16 00:00 UTC:
/// `TT = UTC + 32.184 + (TAI−UTC)`,
/// `UT1 = UTC + DUT1(t)`,
/// `ΔT = 32.184 + (TAI−UTC) − DUT1(t)` (`ObservedEop`, 0.02 с).
/// После последней точки таблицы EOP: `ΔT` по SMH 2016 (`PolynomialModel`,
/// `EstimatedDeltaT`), `UT1 = TT − ΔT`.
pub(crate) fn resolve_utc_after_1972(utc_jd: f64) -> Result<UtcScales, Error> {
    let tai = tai_minus_utc(utc_jd)?;
    let tt_jd = utc_jd + (TT_MINUS_TAI_SECONDS + f64::from(tai)) / SECONDS_PER_DAY;
    if let Some(dut1) = dut1_at_utc_jd(utc_jd) {
        let ut1_jd = utc_jd + dut1 / SECONDS_PER_DAY;
        let delta_t = DeltaT::new(
            TT_MINUS_TAI_SECONDS + f64::from(tai) - dut1,
            DUT1_UNCERTAINTY_SECONDS,
            DeltaTSource::ObservedEop,
        )?;
        Ok(UtcScales {
            tt_jd,
            ut1_jd,
            delta_t,
        })
    } else {
        let delta_t = delta_t_for_utc_like(utc_jd)?;
        let ut1_jd = tt_jd - delta_t.seconds() / SECONDS_PER_DAY;
        Ok(UtcScales {
            tt_jd,
            ut1_jd,
            delta_t,
        })
    }
}

/// Результаты разрешения момента LMT после 1972-01-01.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LmtScales {
    pub(crate) utc_jd: f64,
    pub(crate) tt_jd: f64,
    pub(crate) ut1_jd: f64,
    pub(crate) delta_t: DeltaT,
}

/// Разрешает момент LMT (`UT1` задан локальным средним временем и долготой)
/// в наблюдаемом сегменте EOP или в прогнозном сегменте.
///
/// В наблюдаемом сегменте решается уравнение `UT1 = UTC + DUT1(UTC)`:
/// `UTC = UT1 − DUT1(UTC)` (несколько итераций; DUT1 меняется медленно),
/// затем `TT = UTC + 32.184 + (TAI−UTC)` и
/// `ΔT = 32.184 + (TAI−UTC) − DUT1`. После последней точки EOP:
/// `TT = UT1 + ΔT_SMH2016`, `UTC` получается обращением таблицы високосных
/// секунд.
pub(crate) fn resolve_lmt_after_1972(ut1_jd: f64) -> Result<LmtScales, Error> {
    if ut1_jd <= DUT1_LAST_JD_UTC + 1.0 / SECONDS_PER_DAY {
        let mut utc = ut1_jd;
        for _ in 0..5 {
            let Some(dut1) = dut1_at_utc_jd(utc) else {
                break;
            };
            let next = ut1_jd - dut1 / SECONDS_PER_DAY;
            if (next - utc).abs() < 1e-12 {
                utc = next;
                break;
            }
            utc = next;
        }
        if let Some(dut1) = dut1_at_utc_jd(utc) {
            let tai = tai_minus_utc(utc)?;
            let tt_jd = utc + (TT_MINUS_TAI_SECONDS + f64::from(tai)) / SECONDS_PER_DAY;
            let delta_t = DeltaT::new(
                TT_MINUS_TAI_SECONDS + f64::from(tai) - dut1,
                DUT1_UNCERTAINTY_SECONDS,
                DeltaTSource::ObservedEop,
            )?;
            return Ok(LmtScales {
                utc_jd: utc,
                tt_jd,
                ut1_jd,
                delta_t,
            });
        }
    }

    let delta_t = delta_t_for_utc_like(ut1_jd)?;
    let tt_jd = ut1_jd + delta_t.seconds() / SECONDS_PER_DAY;
    let utc_jd = utc_from_tt_jd(tt_jd);
    Ok(LmtScales {
        utc_jd,
        tt_jd,
        ut1_jd,
        delta_t,
    })
}

/// ΔT для момента, заданного в UTC-подобной шкале (UTC после 1972-01-01
/// либо прогнозное/историческое основание), без вычисления UT1.
///
/// Сегменты:
/// - до 1972-01-01: S15.2020 (`HistoricalTable`);
/// - 1972-01-01 .. 2026-11-16 00:00 UTC: `32.184 + (TAI−UTC) − DUT1(t)`
///   по IERS EOP 20 C04 (`ObservedEop`, неопределённость 0.02 с);
/// - после 2026-11-16 00:00 UTC: кубическая экстраполяция SMH 2016
///   (`PolynomialModel`, оценка неопределённости растёт по таблице
///   HMNAO/SMH).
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
    } else if jd <= DUT1_LAST_JD_UTC {
        let tai = tai_minus_utc(jd)?;
        let dut1 = dut1_at_utc_jd(jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(
            TT_MINUS_TAI_SECONDS + f64::from(tai) - dut1,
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
    // Последняя точка EOP (2026-11-16 00:00 UTC) при TAI−UTC = 37 с.
    let cutoff_eop_end_tt = DUT1_LAST_JD_UTC + (TT_MINUS_TAI_SECONDS + 37.0) / SECONDS_PER_DAY;

    if tt_jd < cutoff_1972_tt {
        let year = decimal_year_from_jd(tt_jd).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let seconds = evaluate_s15(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        let uncertainty =
            uncertainty_seconds(year).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(seconds, uncertainty, DeltaTSource::HistoricalTable)
    } else if tt_jd < cutoff_eop_end_tt {
        let utc = utc_from_tt_jd(tt_jd);
        let tai = tai_minus_utc(utc)?;
        let dut1 = dut1_lookup_lenient(utc).ok_or(Error::Time(TimeError::DeltaTUnavailable))?;
        DeltaT::new(
            TT_MINUS_TAI_SECONDS + f64::from(tai) - dut1,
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
/// В наблюдаемом сегменте 1972–2026 (до 2026-11-16 00:00 UTC) источник —
/// [`DeltaTSource::ObservedEop`] (IERS EOP 20 C04). После последней точки
/// EOP источник — [`DeltaTSource::PolynomialModel`], а [`DeltaT::warnings`]
/// содержит [`genitura_core::Warning::EstimatedDeltaT`].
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

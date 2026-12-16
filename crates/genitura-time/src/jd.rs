//! Преобразования между календарной датой и юлианской датой (JD).
//!
//! Используется пролептический григорианский календарь и астрономическая
//! нумерация лет (год 0 существует, −1 = 2 до н. э.). Формулы соответствуют
//! `docs/conventions/astronomy.md` §1.1.

use genitura_core::{Error, TimeError};

use crate::civil::{CivilDateTime, day_of_year, invalid_civil, is_leap_year};

/// Юлианский номер дня (JDN) для даты пролептического григорианского календаря.
///
/// JDN — целое число, где JD = JDN − 0.5 соответствует полуночи (00:00) даты.
fn jdn_from_ymd(year: i32, month: u8, day: u8) -> i64 {
    let a = i64::from(14 - i32::from(month)).div_euclid(12);
    let y = i64::from(year) + 4800 - a;
    let m = i64::from(month) + 12 * a - 3;
    i64::from(day) + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        - 32045
}

/// Обратное преобразование JDN → (год, месяц, день) (пролептический григорианский).
fn ymd_from_jdn(jdn: i64) -> (i32, u8, u8) {
    // Дни от 1970-01-01 (JDN 2440588); алгоритм Говарда Хиннанта с
    // евклидовым делением, корректный для отрицательных лет.
    let z = jdn - 2_440_588 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe.div_euclid(1_460) + doe.div_euclid(36_524) - doe.div_euclid(146_096))
        .div_euclid(365); // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe.div_euclid(4) - yoe.div_euclid(100));
    let mp = (5 * doy + 2).div_euclid(153);
    let d = doy - (153 * mp + 2).div_euclid(5) + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u8, d as u8)
}

/// Переводит гражданскую дату-время в юлианскую дату без шкалы.
///
/// Формула не зависит от шкалы; вызывающий код приписывает результату
/// нужную шкалу (`JulianDate<Tt>` и т. п.). Для валидного `CivilDateTime`
/// результат всегда конечен. Точность хранения в `f64` JD — около 40 мкс.
pub fn julian_date_from_civil(civil: &CivilDateTime) -> f64 {
    let jdn = jdn_from_ymd(civil.year(), civil.month(), civil.day());
    let day_fraction = (f64::from(civil.hour())
        + f64::from(civil.minute()) / 60.0
        + (f64::from(civil.second()) + f64::from(civil.nanosecond()) / 1_000_000_000.0) / 3600.0)
        / 24.0;
    // Вычитаем 0.5 из дробной части, чтобы 00:00 давало точное JDN-0.5,
    // а 12:00 — точное целое JD.
    jdn as f64 + (day_fraction - 0.5)
}

/// Переводит юлианскую дату в гражданскую дату-время (пролептический
/// григорианский календарь).
///
/// Дробная часть суток округляется до наносекунд; при округлении до следующих
/// суток выполняется перенос. `NaN`/бесконечность дают
/// [`TimeError::NonFinite`], выход за представимый диапазон лет
/// `-9999..=9999` — [`TimeError::InvalidCivilDateTime`].
pub fn civil_from_julian_date(jd: f64) -> Result<CivilDateTime, Error> {
    if !jd.is_finite() {
        return Err(Error::Time(TimeError::NonFinite {
            field: "julian_date",
        }));
    }
    let shifted = jd + 0.5;
    // JDN для -9999-01-01 ≈ -1_931_000, для 9999-12-31 ≈ 5_373_000.
    // Проверяем с запасом до приведения к i64.
    if !shifted.is_finite() || !(-2_000_000.0..=5_400_000.0).contains(&shifted) {
        return Err(invalid_civil());
    }
    let floor_shifted = shifted.floor();
    let mut jdn = floor_shifted as i64;
    let fraction = shifted - floor_shifted;
    const NANOS_PER_DAY: i64 = 86_400_000_000_000;
    let mut nanos = (fraction * NANOS_PER_DAY as f64).round() as i64;
    if nanos >= NANOS_PER_DAY {
        nanos -= NANOS_PER_DAY;
        jdn += 1;
    }

    const NANOS_PER_SECOND: i64 = 1_000_000_000;
    const SECONDS_PER_MINUTE: i64 = 60;
    const SECONDS_PER_HOUR: i64 = 3600;
    const NANOS_PER_MINUTE: i64 = SECONDS_PER_MINUTE * NANOS_PER_SECOND;
    const NANOS_PER_HOUR: i64 = SECONDS_PER_HOUR * NANOS_PER_SECOND;

    let hour = nanos / NANOS_PER_HOUR;
    nanos %= NANOS_PER_HOUR;
    let minute = nanos / NANOS_PER_MINUTE;
    nanos %= NANOS_PER_MINUTE;
    let second = nanos / NANOS_PER_SECOND;
    let nanosecond = nanos % NANOS_PER_SECOND;
    let (year, month, day) = ymd_from_jdn(jdn);
    if !(-9999..=9999).contains(&year) {
        return Err(invalid_civil());
    }
    let hour = u8::try_from(hour).map_err(|_| invalid_civil())?;
    let minute = u8::try_from(minute).map_err(|_| invalid_civil())?;
    let second = u8::try_from(second).map_err(|_| invalid_civil())?;
    let nanosecond = u32::try_from(nanosecond).map_err(|_| invalid_civil())?;

    let civil = CivilDateTime::new(year, month, day, hour, minute, second)?;
    civil.with_nanosecond(nanosecond)
}

/// Десятичный год (`год + доля года`) для юлианской даты.
///
/// Используется для интерполяции таблиц ΔT. Для дат вне диапазона
/// `CivilDateTime` возвращает `None`.
pub(crate) fn decimal_year_from_jd(jd: f64) -> Option<f64> {
    let civil = civil_from_julian_date(jd).ok()?;
    let doy = day_of_year(civil.year(), civil.month(), civil.day())?;
    let days_in_year = if is_leap_year(civil.year()) {
        366.0
    } else {
        365.0
    };
    let seconds_of_day = f64::from(civil.hour()) * 3600.0
        + f64::from(civil.minute()) * 60.0
        + f64::from(civil.second())
        + f64::from(civil.nanosecond()) / 1_000_000_000.0;
    let year =
        f64::from(civil.year()) + (f64::from(doy) - 1.0 + seconds_of_day / 86_400.0) / days_in_year;
    year.is_finite().then_some(year)
}

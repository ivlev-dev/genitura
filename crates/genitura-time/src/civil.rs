//! Локальная гражданская дата-время пролептического григорианского календаря.

use std::fmt;

use genitura_core::{Error, TimeError};

/// Минимальная длина ISO-строки `YYYY-MM-DDTHH:MM:SS`.
const ISO_MIN_LEN: usize = 19;
/// Максимальная длина ISO-строки с 9 цифрами дробной части секунды.
const ISO_MAX_LEN: usize = 29;
/// Максимальное число цифр дробной части (наносекунды).
const MAX_FRACTION_DIGITS: usize = 9;
/// Максимальное значение наносекунд.
const MAX_NANOSECOND: u32 = 999_999_999;
/// Диапазон лет, представимый в `jiff::civil::DateTime`.
const MIN_YEAR: i32 = -9999;
const MAX_YEAR: i32 = 9999;

/// Гражданская дата-время без часового пояса.
///
/// Календарь — пролептический григорианский (ISO 8601). Секунда принимается
/// в диапазоне `0..=59`; високосная секунда `60` не представляется.
/// Дробная часть секунды задаётся наносекундами через
/// [`CivilDateTime::with_nanosecond`] или [`CivilDateTime::parse_iso`].
///
/// Допустимый год — `-9999..=9999` (диапазон `jiff`), однако гарантированный
/// диапазон моментов `Moment` — `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "CivilDateTimeRaw", into = "CivilDateTimeRaw")
)]
pub struct CivilDateTime {
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    nanosecond: u32,
}

impl CivilDateTime {
    /// Создаёт гражданскую дату-время, проверяя календарную валидность.
    ///
    /// Год: `-9999..=9999`; месяц `1..=12`; день — в пределах месяца с учётом
    /// пролептического григорианского календаря; час `0..=23`; минута и
    /// секунда `0..=59`; наносекунды изначально равны нулю.
    pub fn new(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, Error> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(invalid_civil());
        }
        if !(1..=12).contains(&month) {
            return Err(invalid_civil());
        }
        let max_day = days_in_month(year, month).ok_or_else(invalid_civil)?;
        if day == 0 || day > max_day {
            return Err(invalid_civil());
        }
        if hour > 23 || minute > 59 || second > 59 {
            return Err(invalid_civil());
        }
        Ok(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond: 0,
        })
    }

    /// Возвращает копию с заданной дробной частью секунды в наносекундах.
    ///
    /// Значение должно быть не больше `999_999_999`.
    pub fn with_nanosecond(self, nanosecond: u32) -> Result<Self, Error> {
        if nanosecond > MAX_NANOSECOND {
            return Err(invalid_civil());
        }
        Ok(Self { nanosecond, ..self })
    }

    /// Разбирает строгую ASCII-строку `YYYY-MM-DDTHH:MM:SS[.fraction]`.
    ///
    /// Грамматика:
    /// - ровно 4 десятичные цифры года (`0000..=9999`),
    /// - разделители `-`, `-`, `T`, `:`, `:`,
    /// - дробная часть — от 1 до 9 ASCII-цифр после точки (более 9 цифр —
    ///   ошибка [`TimeError::InvalidFormat`], без тихого усечения).
    ///
    /// Строки длиннее 29 байт и не-ASCII строки отклоняются до разбора.
    /// Синтаксически корректная, но календарно невалидная дата (например,
    /// `1900-02-29T00:00:00`, месяц 13, час 24, секунда 60) даёт
    /// [`TimeError::InvalidCivilDateTime`].
    pub fn parse_iso(s: &str) -> Result<Self, Error> {
        if s.len() < ISO_MIN_LEN || s.len() > ISO_MAX_LEN || !s.is_ascii() {
            return Err(invalid_format());
        }
        let bytes = s.as_bytes();
        if bytes[4] != b'-'
            || bytes[7] != b'-'
            || bytes[10] != b'T'
            || bytes[13] != b':'
            || bytes[16] != b':'
        {
            return Err(invalid_format());
        }
        let year = parse_digits(bytes, 0, 4).ok_or_else(invalid_format)?;
        let month = parse_digits(bytes, 5, 2).ok_or_else(invalid_format)?;
        let day = parse_digits(bytes, 8, 2).ok_or_else(invalid_format)?;
        let hour = parse_digits(bytes, 11, 2).ok_or_else(invalid_format)?;
        let minute = parse_digits(bytes, 14, 2).ok_or_else(invalid_format)?;
        let second = parse_digits(bytes, 17, 2).ok_or_else(invalid_format)?;

        let mut nanosecond = 0u32;
        if bytes.len() > ISO_MIN_LEN {
            if bytes[19] != b'.' {
                return Err(invalid_format());
            }
            let fraction = &bytes[20..];
            if fraction.is_empty() || fraction.len() > MAX_FRACTION_DIGITS {
                return Err(invalid_format());
            }
            let mut value = 0u32;
            for &byte in fraction {
                if !byte.is_ascii_digit() {
                    return Err(invalid_format());
                }
                value = value * 10 + u32::from(byte - b'0');
            }
            for _ in fraction.len()..MAX_FRACTION_DIGITS {
                value *= 10;
            }
            nanosecond = value;
        }

        let month = u8::try_from(month).map_err(|_| invalid_civil())?;
        let day = u8::try_from(day).map_err(|_| invalid_civil())?;
        let hour = u8::try_from(hour).map_err(|_| invalid_civil())?;
        let minute = u8::try_from(minute).map_err(|_| invalid_civil())?;
        let second = u8::try_from(second).map_err(|_| invalid_civil())?;
        let year = i32::try_from(year).map_err(|_| invalid_civil())?;

        let civil = Self::new(year, month, day, hour, minute, second)?;
        civil.with_nanosecond(nanosecond)
    }

    /// Год (астрономическая нумерация, пролептический григорианский календарь).
    pub fn year(&self) -> i32 {
        self.year
    }

    /// Месяц `1..=12`.
    pub fn month(&self) -> u8 {
        self.month
    }

    /// День месяца.
    pub fn day(&self) -> u8 {
        self.day
    }

    /// Час `0..=23`.
    pub fn hour(&self) -> u8 {
        self.hour
    }

    /// Минута `0..=59`.
    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// Секунда `0..=59`.
    pub fn second(&self) -> u8 {
        self.second
    }

    /// Наносекунды `0..=999_999_999`.
    pub fn nanosecond(&self) -> u32 {
        self.nanosecond
    }

    /// Юлианская дата без шкалы (пролептический григорианский календарь).
    ///
    /// Эквивалентно [`crate::julian_date_from_civil`].
    pub fn julian_date(&self) -> f64 {
        crate::julian_date_from_civil(self)
    }
}

impl fmt::Display for CivilDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.year < 0 {
            write!(f, "-{:04}", -self.year)?;
        } else {
            write!(f, "{:04}", self.year)?;
        }
        write!(
            f,
            "-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.month, self.day, self.hour, self.minute, self.second
        )?;
        if self.nanosecond != 0 {
            write!(f, ".{:09}", self.nanosecond)?;
        }
        Ok(())
    }
}

pub(crate) fn invalid_civil() -> Error {
    Error::Time(TimeError::InvalidCivilDateTime)
}

pub(crate) fn invalid_format() -> Error {
    Error::Time(TimeError::InvalidFormat)
}

fn parse_digits(bytes: &[u8], start: usize, len: usize) -> Option<u32> {
    let end = start.checked_add(len)?;
    let slice = bytes.get(start..end)?;
    let mut value = 0u32;
    for &byte in slice {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
    }
    Some(value)
}

/// Проверяет високосный год в пролептическом григорианском календаре.
pub fn is_leap_year(year: i32) -> bool {
    let year = i64::from(year);
    year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
}

/// Число дней в месяце `month` года `year`; `None` для невалидного месяца.
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// Номер дня в году (1 января = 1); `None` для невалидной даты.
pub(crate) fn day_of_year(year: i32, month: u8, day: u8) -> Option<u32> {
    if day == 0 || day > days_in_month(year, month)? {
        return None;
    }
    let mut total = 0u32;
    for m in 1..month {
        total += u32::from(days_in_month(year, m)?);
    }
    Some(total + u32::from(day))
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CivilDateTimeRaw {
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    nanosecond: u32,
}

#[cfg(feature = "serde")]
impl From<CivilDateTime> for CivilDateTimeRaw {
    fn from(civil: CivilDateTime) -> Self {
        Self {
            year: civil.year,
            month: civil.month,
            day: civil.day,
            hour: civil.hour,
            minute: civil.minute,
            second: civil.second,
            nanosecond: civil.nanosecond,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<CivilDateTimeRaw> for CivilDateTime {
    type Error = Error;

    fn try_from(raw: CivilDateTimeRaw) -> Result<Self, Self::Error> {
        CivilDateTime::new(
            raw.year, raw.month, raw.day, raw.hour, raw.minute, raw.second,
        )?
        .with_nanosecond(raw.nanosecond)
    }
}

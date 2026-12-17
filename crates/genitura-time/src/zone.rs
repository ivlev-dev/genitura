//! Часовые пояса: валидированные IANA-идентификаторы, фиксированное
//! смещение и перечисление [`TimeZone`].

use std::fmt;

use genitura_core::{Error, TimeError};

/// Максимальная длина IANA-идентификатора (в байтах).
///
/// Самые длинные имена IANA заметно короче; лимит защищает от разбора
/// недоверенных огромных строк.
const MAX_TZID_LEN: usize = 64;

/// Валидированный идентификатор часового пояса IANA.
///
/// Создаётся только через [`TzId::new`]: имя должно быть ASCII-строкой
/// разумной длины без path traversal, точно (с учётом регистра) совпадать с
/// идентификатором встроенной IANA tzdb (`jiff-tzdb`, встроенной в `jiff`).
/// Системная tzdb и переменная `TZ` не читаются.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TzId(String);

impl TzId {
    /// Проверяет синтаксис и наличие идентификатора во встроенной tzdb.
    ///
    /// Ошибка — [`TimeError::UnknownTimeZone`] без эха исходной строки.
    pub fn new(name: &str) -> Result<Self, Error> {
        if !is_syntactically_valid(name) {
            return Err(unknown_zone());
        }
        let tz = jiff::tz::TimeZone::get(name).map_err(|_| unknown_zone())?;
        // `TimeZone::get` в jiff нечувствителен к ASCII-регистру и
        // возвращает каноническое имя из tzdb; требуем точного совпадения.
        if tz.iana_name() != Some(name) {
            return Err(unknown_zone());
        }
        Ok(Self(name.to_owned()))
    }

    /// Возвращает канонический идентификатор IANA.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TzId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn unknown_zone() -> Error {
    Error::Time(TimeError::UnknownTimeZone)
}

fn is_syntactically_valid(name: &str) -> bool {
    if name.is_empty() || name.len() > MAX_TZID_LEN || !name.is_ascii() {
        return false;
    }
    if name.starts_with('/') || name.ends_with('/') || name.contains("//") {
        return false;
    }
    for byte in name.bytes() {
        let allowed =
            byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'_' | b'+' | b'-' | b'.');
        if !allowed {
            return false;
        }
    }
    for component in name.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return false;
        }
    }
    true
}

/// Фиксированное смещение от UTC/UT1 в секундах восточнее Гринвича.
///
/// Инвариант: смещение строго в `(-86400, 86400)` секунд.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "i32", into = "i32"))]
pub struct FixedOffset(i32);

impl FixedOffset {
    /// Создаёт смещение из секунд; `±86400` и выход за `i32` не принимаются.
    pub fn from_seconds(seconds: i32) -> Result<Self, Error> {
        if !(-86_399..=86_399).contains(&seconds) {
            return Err(Error::Time(TimeError::InvalidOffset));
        }
        Ok(Self(seconds))
    }

    /// Возвращает смещение в секундах.
    pub fn seconds(self) -> i32 {
        self.0
    }
}

impl fmt::Display for FixedOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = self.0;
        let sign = if total < 0 { '-' } else { '+' };
        let abs = total.unsigned_abs();
        let hours = abs / 3600;
        let minutes = (abs % 3600) / 60;
        let seconds = abs % 60;
        if seconds == 0 {
            write!(f, "UTC{sign}{hours:02}:{minutes:02}")
        } else {
            write!(f, "UTC{sign}{hours:02}:{minutes:02}:{seconds:02}")
        }
    }
}

/// Часовой пояс для разрешения локального гражданского времени.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeZone {
    /// UTC (после 1972-01-01; до — UT1 с предупреждением).
    Utc,
    /// Фиксированное смещение в секундах восточнее UTC/UT1.
    FixedOffset(FixedOffset),
    /// Имя из встроенной IANA tzdb.
    Iana(TzId),
    /// Местное среднее время по долготе наблюдателя (без tzdb и DST).
    Lmt,
}

impl TimeZone {
    /// Каноническое описание зоны для диагностических сообщений.
    ///
    /// Для `Iana` это валидированное имя (не сырой ввод пользователя).
    pub(crate) fn canonical_label(&self) -> String {
        match self {
            Self::Utc => "UTC".to_owned(),
            Self::FixedOffset(offset) => offset.to_string(),
            Self::Iana(id) => id.as_str().to_owned(),
            Self::Lmt => "LMT".to_owned(),
        }
    }
}

impl fmt::Display for TimeZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Utc => f.write_str("UTC"),
            Self::FixedOffset(offset) => offset.fmt(f),
            Self::Iana(id) => id.fmt(f),
            Self::Lmt => f.write_str("LMT"),
        }
    }
}

#[cfg(feature = "serde")]
impl From<FixedOffset> for i32 {
    fn from(offset: FixedOffset) -> Self {
        offset.0
    }
}

#[cfg(feature = "serde")]
impl TryFrom<i32> for FixedOffset {
    type Error = Error;

    fn try_from(seconds: i32) -> Result<Self, Self::Error> {
        FixedOffset::from_seconds(seconds)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for TzId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for TzId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TzIdVisitor;

        impl serde::de::Visitor<'_> for TzIdVisitor {
            type Value = TzId;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an IANA time zone identifier")
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                TzId::new(value).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(TzIdVisitor)
    }
}

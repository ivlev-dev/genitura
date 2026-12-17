//! Типизированные ошибки предметного API.

use std::fmt;

use crate::houses::HouseSystem;
use crate::points::Body;
use crate::time_scale::{JulianDate, Tdb, Tt};

const MAX_MESSAGE_CHARS: usize = 160;

fn write_bounded_message(f: &mut fmt::Formatter<'_>, message: &str) -> fmt::Result {
    for (count, character) in message.chars().enumerate() {
        if count == MAX_MESSAGE_CHARS {
            f.write_str("…")?;
            break;
        }
        if character.is_control() {
            f.write_str(" ")?;
        } else {
            write!(f, "{character}")?;
        }
    }
    Ok(())
}

/// Ошибка некорректного входного значения.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputError {
    /// Значение не является конечным числом (`NaN` или бесконечность).
    NonFinite {
        /// Имя поля или величины.
        field: &'static str,
    },
    /// Числовое значение вне допустимого диапазона.
    OutOfRange {
        /// Имя поля или величины.
        field: &'static str,
    },
    /// Некорректное значение или набор значений.
    InvalidValue {
        /// Имя поля или величины.
        field: &'static str,
        /// Краткое описание нарушения.
        message: &'static str,
    },
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite { field } => write!(f, "non-finite value for {field}"),
            Self::OutOfRange { field } => write!(f, "{field} is out of range"),
            Self::InvalidValue { field, message } => write!(f, "invalid {field}: {message}"),
        }
    }
}

impl std::error::Error for InputError {}

/// Ошибка геодезических координат наблюдателя.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObserverError {
    /// Широта не лежит строго в интервале `(-90, 90)` градусов.
    LatitudeOutOfRange,
    /// Высота не конечна или превышает допустимый предел по модулю.
    ElevationOutOfRange,
}

impl fmt::Display for ObserverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LatitudeOutOfRange => {
                write!(
                    f,
                    "geographic latitude must be finite and strictly in (-90, 90)"
                )
            }
            Self::ElevationOutOfRange => {
                write!(
                    f,
                    "observer elevation must be finite and within ±1_000_000 meters"
                )
            }
        }
    }
}

impl std::error::Error for ObserverError {}

/// Ошибка выхода за гарантированный диапазон дат.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RangeError {
    /// Запрошенный момент TT вне `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`.
    OutsideGuaranteedRange {
        /// Запрошенный момент в шкале TT.
        requested_tt: JulianDate<Tt>,
    },
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideGuaranteedRange { requested_tt } => write!(
                f,
                "requested TT JD {} is outside the guaranteed range [1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)",
                requested_tt.to_jd()
            ),
        }
    }
}

impl std::error::Error for RangeError {}

/// Причина неопределённости или вырожденности домов.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HouseUndefinedReason {
    /// Формула не имеет решения при заданной геометрии.
    NoSolution,
    /// Геометрия околополярная (суточная дуга не определена).
    Circumpolar,
    /// Нарушен строгий порядок границ/мадхья или сумма дуг.
    NonMonotonicBoundaries,
    /// Получено не-конечное или некорректное значение.
    NonFinite,
}

impl fmt::Display for HouseUndefinedReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSolution => write!(f, "no solution"),
            Self::Circumpolar => write!(f, "circumpolar geometry"),
            Self::NonMonotonicBoundaries => write!(f, "non-monotonic boundaries"),
            Self::NonFinite => write!(f, "non-finite value"),
        }
    }
}

/// Ошибка расчёта или валидации домов.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum HouseError {
    /// Система домов не определена при заданной широте.
    UndefinedAtLatitude {
        /// Запрошенная система домов.
        system: HouseSystem,
        /// Геодезическая широта наблюдателя в градусах.
        latitude_deg: f64,
        /// Причина неопределённости.
        reason: HouseUndefinedReason,
    },
    /// Вырожденная геометрия или нарушение инвариантов `Houses`.
    DegenerateGeometry {
        /// Система домов, для которой получена вырожденная конфигурация.
        system: HouseSystem,
        /// Причина вырождения.
        reason: HouseUndefinedReason,
    },
}

impl fmt::Display for HouseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UndefinedAtLatitude {
                system,
                latitude_deg,
                reason,
            } => write!(
                f,
                "house system {system} is undefined at latitude {latitude_deg} degrees: {reason}"
            ),
            Self::DegenerateGeometry { system, reason } => {
                write!(
                    f,
                    "house system {system} produced degenerate geometry: {reason}"
                )
            }
        }
    }
}

impl std::error::Error for HouseError {}

/// Ошибка сырого эфемеридного движка.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum EphemerisError {
    /// Движок не поддерживает запрошенное тело.
    UnsupportedBody {
        /// Запрошенное тело.
        body: Body,
        /// Идентификатор движка.
        engine: &'static str,
    },
    /// Запрошенный момент вне включительного окна валидности тела.
    OutOfValidity {
        /// Тело, для которого запрошено состояние.
        body: Body,
        /// Запрошенный момент TDB.
        requested_tdb: JulianDate<Tdb>,
        /// Начало окна валидности (включительно).
        valid_start_tdb: JulianDate<Tdb>,
        /// Конец окна валидности (включительно).
        valid_end_tdb: JulianDate<Tdb>,
    },
    /// Неверная длина выходного буфера.
    LengthMismatch {
        /// Ожидаемая длина.
        expected: usize,
        /// Фактическая длина.
        found: usize,
    },
    /// Движок вернул не-конечное или некорректное состояние.
    InvalidOutput {
        /// Тело, для которого получен некорректный вывод.
        body: Body,
        /// Идентификатор движка.
        engine: &'static str,
    },
    /// Внутренняя ошибка бэкенда.
    Backend {
        /// Идентификатор движка.
        engine: &'static str,
        /// Текст ошибки бэкенда.
        message: String,
    },
}

impl fmt::Display for EphemerisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedBody { body, engine } => {
                write!(f, "ephemeris engine {engine} does not support body {body}")
            }
            Self::OutOfValidity {
                body,
                requested_tdb,
                valid_start_tdb,
                valid_end_tdb,
            } => write!(
                f,
                "body {body} requested at TDB JD {}, outside validity window [{}, {}]",
                requested_tdb.to_jd(),
                valid_start_tdb.to_jd(),
                valid_end_tdb.to_jd()
            ),
            Self::LengthMismatch { expected, found } => {
                write!(
                    f,
                    "output length mismatch: expected {expected}, found {found}"
                )
            }
            Self::InvalidOutput { body, engine } => {
                write!(
                    f,
                    "ephemeris engine {engine} produced invalid output for body {body}"
                )
            }
            Self::Backend { engine, message } => {
                write!(f, "ephemeris engine {engine} backend error: ")?;
                write_bounded_message(f, message)
            }
        }
    }
}

impl std::error::Error for EphemerisError {}

/// Ошибка загрузки или проверки статических данных.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataError {
    /// Файл данных не найден.
    NotFound {
        /// Имя или путь файла.
        file: String,
    },
    /// Содержимое файла данных некорректно.
    InvalidData {
        /// Имя или путь файла.
        file: String,
        /// Описание проблемы.
        message: String,
    },
    /// Не совпала контрольная сумма данных.
    Checksum {
        /// Имя или путь файла.
        file: String,
    },
    /// Ошибка ввода-вывода.
    Io {
        /// Описание ошибки.
        message: String,
    },
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { file } => write!(f, "data file not found: {file}"),
            Self::InvalidData { file, message } => {
                write!(f, "invalid data in {file}: ")?;
                write_bounded_message(f, message)
            }
            Self::Checksum { file } => write!(f, "checksum mismatch for data file {file}"),
            Self::Io { message } => {
                f.write_str("data I/O error: ")?;
                write_bounded_message(f, message)
            }
        }
    }
}

impl std::error::Error for DataError {}

/// Ошибка календаря, часовых поясов и шкал времени.
///
/// `Display` не эхоит сырой ввод пользователя (строку ISO, `TzId` и т. п.):
/// варианты содержат только статические сообщения и канонические
/// валидированные поля (компоненты даты/времени и каноническое имя зоны).
/// Исключение — `AmbiguousLocalTime`/`NonExistentLocalTime`/
/// `OutsideGuaranteedRange`, которые неизбежно содержат дату/время; это
/// потенциально персональные данные, не пишите их в общий журнал без
/// согласия пользователя.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum TimeError {
    /// Некорректная календарная дата или время суток (например, 29.02.1900,
    /// месяц 13, час 24, секунда 60).
    InvalidCivilDateTime,
    /// Строка не соответствует строгой грамматике
    /// `"YYYY-MM-DDTHH:MM:SS[.fraction]"` (включая не-ASCII, лишние цифры
    /// дробной части и превышение лимита длины).
    InvalidFormat,
    /// Идентификатор IANA не найден точно во встроенной tzdb либо не
    /// прошёл проверку синтаксиса (без эха сырой строки).
    UnknownTimeZone,
    /// Смещение фиксированной зоны не лежит строго в `(-86400, 86400)` секунд.
    InvalidOffset,
    /// Локальное время неоднозначно (fold): ему соответствуют два момента.
    AmbiguousLocalTime {
        /// Год локальной гражданской даты.
        year: i32,
        /// Месяц локальной гражданской даты.
        month: u8,
        /// День локальной гражданской даты.
        day: u8,
        /// Час локальной гражданской даты.
        hour: u8,
        /// Минута локальной гражданской даты.
        minute: u8,
        /// Секунда локальной гражданской даты.
        second: u8,
        /// Наносекунды локальной гражданской даты.
        nanosecond: u32,
        /// Каноническое описание зоны (имя IANA или `"UTC"`/`"fixed ..."`/`"LMT"`).
        zone: String,
        /// Смещение более раннего варианта в секундах восточнее UTC/UT1.
        earlier_offset_seconds: i32,
        /// Смещение более позднего варианта в секундах восточнее UTC/UT1.
        later_offset_seconds: i32,
    },
    /// Локальное время не существует (gap перехода часов вперёд).
    NonExistentLocalTime {
        /// Год локальной гражданской даты.
        year: i32,
        /// Месяц локальной гражданской даты.
        month: u8,
        /// День локальной гражданской даты.
        day: u8,
        /// Час локальной гражданской даты.
        hour: u8,
        /// Минута локальной гражданской даты.
        minute: u8,
        /// Секунда локальной гражданской даты.
        second: u8,
        /// Наносекунды локальной гражданской даты.
        nanosecond: u32,
        /// Каноническое описание зоны.
        zone: String,
    },
    /// Момент TT вне гарантированного диапазона
    /// `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`.
    OutsideGuaranteedRange {
        /// Запрошенный момент в шкале TT.
        requested_tt: JulianDate<Tt>,
    },
    /// ΔT недоступна для запрошенного момента.
    DeltaTUnavailable,
    /// Для `TimeZone::Lmt` не передан обязательный наблюдатель.
    LmtRequiresObserver,
    /// Не-конечное числовое значение (например, JD `NaN`/`Inf`).
    NonFinite {
        /// Имя поля или величины.
        field: &'static str,
    },
}

fn format_civil_parts(
    f: &mut fmt::Formatter<'_>,
    (year, month, day): (i32, u8, u8),
    (hour, minute, second, nanosecond): (u8, u8, u8, u32),
) -> fmt::Result {
    write!(
        f,
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}"
    )?;
    if nanosecond != 0 {
        write!(f, ".{nanosecond:09}")?;
    }
    Ok(())
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCivilDateTime => f.write_str("invalid civil date-time"),
            Self::InvalidFormat => f.write_str(
                "invalid ISO civil date-time format (expected YYYY-MM-DDTHH:MM:SS[.fffffffff])",
            ),
            Self::UnknownTimeZone => f.write_str("unknown time zone identifier"),
            Self::InvalidOffset => {
                f.write_str("fixed offset must be strictly between -86400 and 86400 seconds")
            }
            Self::AmbiguousLocalTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
                nanosecond,
                zone,
                earlier_offset_seconds,
                later_offset_seconds,
            } => {
                f.write_str("ambiguous local time ")?;
                format_civil_parts(
                    f,
                    (*year, *month, *day),
                    (*hour, *minute, *second, *nanosecond),
                )?;
                write!(
                    f,
                    " in {zone}: earlier offset {earlier_offset_seconds} s, later offset {later_offset_seconds} s"
                )
            }
            Self::NonExistentLocalTime {
                year,
                month,
                day,
                hour,
                minute,
                second,
                nanosecond,
                zone,
            } => {
                f.write_str("non-existent local time ")?;
                format_civil_parts(
                    f,
                    (*year, *month, *day),
                    (*hour, *minute, *second, *nanosecond),
                )?;
                write!(f, " in {zone}")
            }
            Self::OutsideGuaranteedRange { requested_tt } => write!(
                f,
                "requested TT JD {} is outside the guaranteed range [1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)",
                requested_tt.to_jd()
            ),
            Self::DeltaTUnavailable => {
                f.write_str("Delta-T is unavailable for the requested moment")
            }
            Self::LmtRequiresObserver => {
                f.write_str("local mean time (LMT) requires an observer longitude")
            }
            Self::NonFinite { field } => write!(f, "non-finite value for {field}"),
        }
    }
}

impl std::error::Error for TimeError {}

/// Единая умбрелла-ошибка предметного API.
///
/// `Display` может содержать дату, время или координаты (например, в
/// `OutsideGuaranteedRange` / `OutOfValidity`); это потенциально
/// персональные данные, которые не следует писать в общий журнал без
/// согласия пользователя.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Ошибка календаря, часовых поясов и шкал времени.
    Time(TimeError),
    /// Некорректное входное значение.
    Input(InputError),
    /// Некорректные координаты наблюдателя.
    Observer(ObserverError),
    /// Выход за гарантированный диапазон.
    Range(RangeError),
    /// Ошибка домов.
    House(HouseError),
    /// Ошибка эфемеридного движка.
    Ephemeris(EphemerisError),
    /// Ошибка статических данных.
    Data(DataError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Time(error) => error.fmt(f),
            Self::Input(error) => error.fmt(f),
            Self::Observer(error) => error.fmt(f),
            Self::Range(error) => error.fmt(f),
            Self::House(error) => error.fmt(f),
            Self::Ephemeris(error) => error.fmt(f),
            Self::Data(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Time(error) => Some(error),
            Self::Input(error) => Some(error),
            Self::Observer(error) => Some(error),
            Self::Range(error) => Some(error),
            Self::House(error) => Some(error),
            Self::Ephemeris(error) => Some(error),
            Self::Data(error) => Some(error),
        }
    }
}

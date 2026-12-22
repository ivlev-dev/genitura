//! Сабианские градусы: индексация эклиптической долготы и подключаемый
//! источник текстов без встроенных текстов.
//!
//! # Лицензирование текстов
//!
//! Оригинальный сборник Сабианских символов (Marc Edmund Jones, 1953) и его
//! переводы/переиздания могут охраняться авторским правом. Библиотека
//! **не поставляет и не встраивает** тексты символов ни на одном языке.
//! Доступны только:
//!
//! - детерминированная индексация градусов ([`sabian_degree`],
//!   [`SabianDegree`]) — она не содержит текстов;
//! - трейт [`SabianSymbolSource`] и обёртка [`sabian_symbol`] для
//!   пользовательских источников;
//! - [`SabianSymbolMetadata`], [`SabianSymbolTable`] и [`SabianError`] —
//!   контейнер/загрузчик/экспортёр таблиц, которые пользователь заполняет
//!   **собственными лицензированными** текстами.
//!
//! Ответственность за наличие лицензии/разрешения на тексты и за их
//! соответствие градусам лежит на пользователе. Библиотека не проверяет
//! правомерность происхождения текстов и не предоставляет их.
//!
//! # Соглашение индексации
//!
//! Сабианские градусы нумеруются по 360 целым градусам зодиака: градус `n`
//! соответствует полуоткрытому интервалу `[n − 1, n)` градусов эклиптической
//! долготы (то есть 0°00′–0°59′ Овна = Овен 1 / индекс 1; 29°00′–29°59′
//! Овна = Овен 30 / индекс 30; 0°00′–0°59′ Тельца = Телец 1 / индекс 31;
//! 29°00′–29°59′ Рыб = Рыбы 30 / индекс 360). Дробная часть долготы не
//! округляет градус вверх.
//!
//! Для сидерического или драконического зодиака функция применяется к
//! долготе в выбранном зодиаке (после проекции `NatalChart`).
//!
//! # Формат JSON таблицы (`schema_version = 1`)
//!
//! Канонический формат — объект со строго определённым набором полей
//! (неизвестные поля отклоняются):
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "name": "Название набора",
//!   "source": "Откуда взят набор",
//!   "license": "Лицензия или разрешение правообладателя",
//!   "retrieved": "2026-12-22",
//!   "language": "ru",
//!   "notes": "Необязательные примечания",
//!   "symbols": {
//!     "1": "…",
//!     "2": "…",
//!     "360": "…"
//!   }
//! }
//! ```
//!
//! Требования и ограничения:
//!
//! - `schema_version` обязателен и должен быть равен `1`;
//! - `name`, `source`, `license` обязательны и непусты; `retrieved`,
//!   `language`, `notes` опциональны, но если присутствуют — непусты; длина
//!   каждого поля метаданных — не более
//!   [`MAX_SABIAN_METADATA_CHARS`] символов;
//! - вместо объекта `symbols` допускается массив ровно из 360 строк
//!   (позиция `n − 1` соответствует индексу `n`); экспорт
//!   ([`SabianSymbolTable::to_json_string`]) всегда пишет канонический объект
//!   с ключами `"1"`…`"360"`;
//! - в объекте `symbols` ключи — каноническая десятичная запись индекса без
//!   ведущих нулей и знаков (`"1"`…`"360"`), все 360 индексов обязательны,
//!   дубли и пропуски отклоняются;
//! - текст символа не пуст и не состоит только из пробельных символов, не
//!   содержит NUL (`\0`) и имеет длину не более
//!   [`MAX_SABIAN_SYMBOL_CHARS`] символов Unicode;
//! - размер JSON-строки/файла — не более
//!   [`MAX_SABIAN_TABLE_BYTES`] байт. Лимит выбран с
//!   запасом, чтобы любая допустимая таблица (360 текстов по 2000 символов
//!   UTF-8) гарантированно проходила round-trip через
//!   [`SabianSymbolTable::to_json_string`] / [`SabianSymbolTable::from_json_str`].
//!
//! Пример:
//!
//! ```
//! use genitura_chart::{SabianSymbolMetadata, SabianSymbolTable, sabian_degree};
//! use genitura_core::EclipticLongitude;
//!
//! let metadata = SabianSymbolMetadata::new(
//!     "Synthetic example",
//!     "Unit-test fixture",
//!     "CC0-1.0",
//! )
//! .expect("valid metadata");
//! let entries = (1..=360u16).map(|index| (index, format!("Synthetic symbol {index}")));
//! let table = SabianSymbolTable::from_entries(metadata, entries).expect("complete table");
//! let degree =
//!     sabian_degree(EclipticLongitude::from_degrees(0.5).expect("valid longitude"));
//! assert_eq!(table.symbol_text(&degree), "Synthetic symbol 1");
//! ```

use std::fmt;
use std::io::Read;
use std::path::Path;

use genitura_core::{EclipticLongitude, Sign};

/// Количество Сабианских градусов (и обязательных текстов в таблице).
pub const SABIAN_SYMBOL_COUNT: usize = 360;

/// Максимальная допустимая длина текста одного символа (в символах Unicode).
pub const MAX_SABIAN_SYMBOL_CHARS: usize = 2000;

/// Максимальная допустимая длина строкового поля метаданных (в символах Unicode).
pub const MAX_SABIAN_METADATA_CHARS: usize = 4096;

/// Максимальный допустимый размер JSON-таблицы и загружаемого файла (в байтах).
///
/// 4 МиБ достаточно для максимально допустимой таблицы: 360 текстов по 2000
/// символов UTF-8 (до 4 байт на символ) занимают менее 2,9 МиБ без учёта
/// JSON-разметки.
pub const MAX_SABIAN_TABLE_BYTES: usize = 4 * 1024 * 1024;

const SABIAN_TABLE_SCHEMA_VERSION: u32 = 1;
const LAST_SABIAN_INDEX: u16 = 360;
const MAX_ERROR_MESSAGE_CHARS: usize = 240;

/// Один из 360 Сабианских градусов, содержащий эклиптическую долготу.
///
/// Поля приватны; значения создаются [`sabian_degree`] и удовлетворяют
/// инвариантам: `degree_in_sign` в `0..=29`, `degree_number` в `1..=30`,
/// `index` в `1..=360`, знак и долгота согласованы.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SabianDegreeRaw", into = "SabianDegreeRaw")
)]
pub struct SabianDegree {
    sign: Sign,
    degree_in_sign: u8,
    index: u16,
    longitude: EclipticLongitude,
}

impl SabianDegree {
    /// Знак зодиака, к которому относится градус.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Целочисленный градус внутри знака, нумерация с нуля (`0..=29`):
    /// `0` — интервал `0°00′–0°59′`, `29` — `29°00′–29°59′`.
    #[must_use]
    pub fn degree_in_sign(&self) -> u8 {
        self.degree_in_sign
    }

    /// Номер градуса внутри знака по человеческой нумерации (`1..=30`):
    /// `degree_in_sign() + 1`.
    #[must_use]
    pub fn degree_number(&self) -> u8 {
        self.degree_in_sign + 1
    }

    /// Сквозной номер Сабианского градуса (`1..=360`), начиная с Овна 1.
    #[must_use]
    pub fn index(&self) -> u16 {
        self.index
    }

    /// Исходная эклиптическая долгота (в выбранном зодиаке).
    #[must_use]
    pub fn longitude(&self) -> EclipticLongitude {
        self.longitude
    }
}

/// Возвращает Сабианский градус для эклиптической долготы.
///
/// Градус определяется отбрасыванием дробной части: `[n − 1, n)` →
/// индекс `n` (см. документацию модуля). Функция применима к долготе в
/// любом зодиаке (тропическом, сидерическом, драконическом) — используется
/// та долгота, которая передана.
#[must_use]
pub fn sabian_degree(longitude: EclipticLongitude) -> SabianDegree {
    // EclipticLongitude нормализована в [0, 360), поэтому floor лежит в 0..=359.
    let whole_degrees = (longitude.degrees().floor() as u16).min(359);
    let sign_index = whole_degrees / 30;
    let degree_in_sign = (whole_degrees % 30) as u8;
    let index = whole_degrees + 1;
    let sign = sign_from_index(sign_index);
    SabianDegree {
        sign,
        degree_in_sign,
        index,
        longitude,
    }
}

fn sign_from_index(index: u16) -> Sign {
    match index {
        0 => Sign::Aries,
        1 => Sign::Taurus,
        2 => Sign::Gemini,
        3 => Sign::Cancer,
        4 => Sign::Leo,
        5 => Sign::Virgo,
        6 => Sign::Libra,
        7 => Sign::Scorpio,
        8 => Sign::Sagittarius,
        9 => Sign::Capricorn,
        10 => Sign::Aquarius,
        _ => Sign::Pisces,
    }
}

/// Источник пользовательских текстов Сабианских символов.
///
/// Библиотека не встраивает тексты из-за авторских прав. Реализуйте этот
/// трейт поверх собственного лицензированного источника (таблицы, файла,
/// базы данных) и передавайте его в [`sabian_symbol`].
pub trait SabianSymbolSource {
    /// Текст символа для градуса или `None`, если источник его не содержит.
    fn symbol(&self, degree: &SabianDegree) -> Option<&str>;
}

/// Возвращает текст Сабианского символа из пользовательского источника.
///
/// Эквивалентно `source.symbol(&sabian_degree(longitude))`. Тексты в
/// библиотеку не включены; ответственность за лицензию на тексты и
/// корректность их соответствия градусам лежит на пользователе.
pub fn sabian_symbol<S: SabianSymbolSource + ?Sized>(
    longitude: EclipticLongitude,
    source: &S,
) -> Option<&str> {
    let degree = sabian_degree(longitude);
    source.symbol(&degree)
}

/// Ошибка загрузки, проверки или экспорта [`SabianSymbolTable`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SabianError {
    /// Нарушение требований к полю [`SabianSymbolMetadata`].
    InvalidMetadata {
        /// Имя поля (`name`, `source`, `license`, `retrieved`, `language`, `notes`).
        field: &'static str,
        /// Краткое описание нарушения.
        message: &'static str,
    },
    /// Индекс символа вне диапазона `1..=360`.
    InvalidIndex {
        /// Некорректный индекс.
        index: u16,
    },
    /// Ключ объекта `symbols` не является канонической записью индекса.
    InvalidIndexKey,
    /// Индекс символа указан более одного раза.
    DuplicateIndex {
        /// Продублированный индекс.
        index: u16,
    },
    /// В таблице отсутствует обязательный индекс.
    MissingIndex {
        /// Первый отсутствующий индекс.
        index: u16,
    },
    /// Текст символа пуст или состоит только из пробельных символов.
    EmptyText {
        /// Индекс символа.
        index: u16,
    },
    /// Текст символа содержит символ NUL (`\0`).
    TextContainsNul {
        /// Индекс символа.
        index: u16,
    },
    /// Текст символа длиннее [`MAX_SABIAN_SYMBOL_CHARS`].
    TextTooLong {
        /// Индекс символа.
        index: u16,
        /// Фактическая длина в символах Unicode.
        actual_chars: usize,
        /// Допустимая длина в символах Unicode.
        max_chars: usize,
    },
    /// Неподдерживаемая версия схемы JSON.
    UnsupportedSchemaVersion {
        /// Встреченное значение `schema_version`.
        found: u32,
    },
    /// Массив `symbols` содержит не 360 элементов.
    InvalidSymbolCount {
        /// Фактическое число элементов.
        found: usize,
        /// Ожидаемое число элементов.
        expected: usize,
    },
    /// Некорректный JSON (синтаксис, типы, неизвестное поле, отсутствие поля).
    InvalidJson {
        /// Ограниченное по длине описание ошибки.
        message: String,
    },
    /// JSON-строка или файл превышает [`MAX_SABIAN_TABLE_BYTES`].
    TooLarge {
        /// Допустимый размер в байтах.
        max_bytes: usize,
        /// Фактический размер в байтах.
        actual_bytes: u64,
    },
    /// Содержимое файла — не корректный UTF-8.
    InvalidUtf8 {
        /// Ограниченное по длине описание ошибки.
        message: String,
    },
    /// Ошибка файловой системы при чтении пользовательского файла.
    Io {
        /// Ограниченное по длине описание ошибки.
        message: String,
    },
    /// Ошибка сериализации таблицы в JSON.
    Serialization {
        /// Ограниченное по длине описание ошибки.
        message: String,
    },
}

impl fmt::Display for SabianError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMetadata { field, message } => {
                write!(f, "invalid Sabian metadata `{field}`: {message}")
            }
            Self::InvalidIndex { index } => {
                write!(f, "Sabian symbol index {index} is out of range 1..=360")
            }
            Self::InvalidIndexKey => f.write_str(
                "Sabian symbol index key must be a canonical decimal integer (\"1\"..=\"360\")",
            ),
            Self::DuplicateIndex { index } => {
                write!(f, "duplicate Sabian symbol index {index}")
            }
            Self::MissingIndex { index } => {
                write!(f, "missing Sabian symbol index {index}")
            }
            Self::EmptyText { index } => {
                write!(f, "Sabian symbol text for index {index} is empty")
            }
            Self::TextContainsNul { index } => {
                write!(f, "Sabian symbol text for index {index} contains NUL")
            }
            Self::TextTooLong {
                index,
                actual_chars,
                max_chars,
            } => write!(
                f,
                "Sabian symbol text for index {index} has {actual_chars} characters; maximum is {max_chars}"
            ),
            Self::UnsupportedSchemaVersion { found } => write!(
                f,
                "unsupported Sabian table schema_version {found}; expected {SABIAN_TABLE_SCHEMA_VERSION}"
            ),
            Self::InvalidSymbolCount { found, expected } => write!(
                f,
                "Sabian symbols array has {found} entries; expected {expected}"
            ),
            Self::InvalidJson { message } => {
                write!(f, "invalid Sabian table JSON: {message}")
            }
            Self::TooLarge {
                max_bytes,
                actual_bytes,
            } => write!(
                f,
                "Sabian table is too large: {actual_bytes} bytes; maximum is {max_bytes}"
            ),
            Self::InvalidUtf8 { message } => {
                write!(f, "Sabian table file is not valid UTF-8: {message}")
            }
            Self::Io { message } => write!(f, "failed to read Sabian table file: {message}"),
            Self::Serialization { message } => {
                write!(f, "failed to serialize Sabian table: {message}")
            }
        }
    }
}

impl std::error::Error for SabianError {}

fn bounded_message(message: &str) -> String {
    if message.chars().count() <= MAX_ERROR_MESSAGE_CHARS {
        return message.to_owned();
    }
    let mut bounded: String = message.chars().take(MAX_ERROR_MESSAGE_CHARS).collect();
    bounded.push('…');
    bounded
}

fn validate_required_metadata(field: &'static str, value: String) -> Result<String, SabianError> {
    if value.trim().is_empty() {
        return Err(SabianError::InvalidMetadata {
            field,
            message: "must not be empty",
        });
    }
    if value.chars().count() > MAX_SABIAN_METADATA_CHARS {
        return Err(SabianError::InvalidMetadata {
            field,
            message: "exceeds maximum length",
        });
    }
    Ok(value)
}

fn validate_optional_metadata(
    field: &'static str,
    value: Option<String>,
) -> Result<Option<String>, SabianError> {
    let Some(text) = value else {
        return Ok(None);
    };
    if text.trim().is_empty() {
        return Err(SabianError::InvalidMetadata {
            field,
            message: "must not be empty when present",
        });
    }
    if text.chars().count() > MAX_SABIAN_METADATA_CHARS {
        return Err(SabianError::InvalidMetadata {
            field,
            message: "exceeds maximum length",
        });
    }
    Ok(Some(text))
}

/// Метаданные лицензированной таблицы Сабианских символов.
///
/// `name`, `source` и `license` обязательны и непусты; `retrieved`,
/// `language` и `notes` опциональны, но если заданы — непусты. Длина каждого
/// поля ограничена [`MAX_SABIAN_METADATA_CHARS`] символами Unicode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SabianSymbolMetadata {
    name: String,
    source: String,
    license: String,
    retrieved: Option<String>,
    language: Option<String>,
    notes: Option<String>,
}

impl SabianSymbolMetadata {
    /// Создаёт метаданные с обязательными полями.
    ///
    /// # Errors
    ///
    /// [`SabianError::InvalidMetadata`], если `name`, `source` или `license`
    /// пусты/пробельны либо превышают [`MAX_SABIAN_METADATA_CHARS`].
    pub fn new(
        name: impl Into<String>,
        source: impl Into<String>,
        license: impl Into<String>,
    ) -> Result<Self, SabianError> {
        Ok(Self {
            name: validate_required_metadata("name", name.into())?,
            source: validate_required_metadata("source", source.into())?,
            license: validate_required_metadata("license", license.into())?,
            retrieved: None,
            language: None,
            notes: None,
        })
    }

    /// Добавляет дату/версию получения набора.
    ///
    /// # Errors
    ///
    /// [`SabianError::InvalidMetadata`], если значение пусто/пробельно или
    /// превышает [`MAX_SABIAN_METADATA_CHARS`].
    pub fn with_retrieved(mut self, retrieved: impl Into<String>) -> Result<Self, SabianError> {
        self.retrieved = validate_optional_metadata("retrieved", Some(retrieved.into()))?;
        Ok(self)
    }

    /// Добавляет код языка набора (например, `"ru"` или `"en"`).
    ///
    /// # Errors
    ///
    /// [`SabianError::InvalidMetadata`], если значение пусто/пробельно или
    /// превышает [`MAX_SABIAN_METADATA_CHARS`].
    pub fn with_language(mut self, language: impl Into<String>) -> Result<Self, SabianError> {
        self.language = validate_optional_metadata("language", Some(language.into()))?;
        Ok(self)
    }

    /// Добавляет свободные примечания (например, о носителе лицензии).
    ///
    /// # Errors
    ///
    /// [`SabianError::InvalidMetadata`], если значение пусто/пробельно или
    /// превышает [`MAX_SABIAN_METADATA_CHARS`].
    pub fn with_notes(mut self, notes: impl Into<String>) -> Result<Self, SabianError> {
        self.notes = validate_optional_metadata("notes", Some(notes.into()))?;
        Ok(self)
    }

    /// Название набора текстов.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Источник, откуда получен набор текстов.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Лицензия или разрешение правообладателя на тексты.
    #[must_use]
    pub fn license(&self) -> &str {
        &self.license
    }

    /// Дата или версия получения набора, если указана.
    #[must_use]
    pub fn retrieved(&self) -> Option<&str> {
        self.retrieved.as_deref()
    }

    /// Код языка набора, если указан.
    #[must_use]
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// Свободные примечания, если указаны.
    #[must_use]
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
}

/// Полная таблица из 360 лицензированных пользователем текстов.
///
/// Конструкторы требуют все индексы `1..=360` без пропусков и дублей.
/// Библиотека не поставляет и не проверяет тексты; метаданные
/// ([`SabianSymbolMetadata`]) фиксируют происхождение и лицензию, но их
/// достоверность остаётся ответственностью пользователя.
///
/// Таблица реализует [`SabianSymbolSource`] и работает с [`sabian_symbol`].
/// Формат JSON и ограничения описаны в документации модуля.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SabianSymbolTable {
    metadata: SabianSymbolMetadata,
    symbols: Box<[String]>,
}

impl SabianSymbolTable {
    /// Собирает таблицу из метаданных и записей `(индекс 1..=360, текст)`.
    ///
    /// # Errors
    ///
    /// - [`SabianError::InvalidIndex`] — индекс вне `1..=360`;
    /// - [`SabianError::DuplicateIndex`] — индекс повторяется;
    /// - [`SabianError::EmptyText`] — текст пуст или состоит из пробелов;
    /// - [`SabianError::TextContainsNul`] — текст содержит `\0`;
    /// - [`SabianError::TextTooLong`] — текст длиннее
    ///   [`MAX_SABIAN_SYMBOL_CHARS`] символов Unicode;
    /// - [`SabianError::MissingIndex`] — какой-либо индекс отсутствует.
    pub fn from_entries(
        metadata: SabianSymbolMetadata,
        entries: impl IntoIterator<Item = (u16, String)>,
    ) -> Result<Self, SabianError> {
        let mut slots: Vec<Option<String>> = vec![None; SABIAN_SYMBOL_COUNT];
        for (index, text) in entries {
            if !(1..=LAST_SABIAN_INDEX).contains(&index) {
                return Err(SabianError::InvalidIndex { index });
            }
            let slot = &mut slots[usize::from(index - 1)];
            if slot.is_some() {
                return Err(SabianError::DuplicateIndex { index });
            }
            validate_symbol_text(index, &text)?;
            *slot = Some(text);
        }
        let mut symbols = Vec::with_capacity(SABIAN_SYMBOL_COUNT);
        for (index, slot) in (1..=LAST_SABIAN_INDEX).zip(slots) {
            let Some(text) = slot else {
                return Err(SabianError::MissingIndex { index });
            };
            symbols.push(text);
        }
        Ok(Self {
            metadata,
            symbols: symbols.into_boxed_slice(),
        })
    }

    /// Загружает таблицу из JSON-строки (формат — в документации модуля).
    ///
    /// Поддерживаются `symbols` в виде объекта `"1"`…`"360"` (канонический
    /// формат) и в виде массива ровно из 360 строк. Неизвестные поля верхнего
    /// уровня отклоняются.
    ///
    /// # Errors
    ///
    /// [`SabianError::TooLarge`], [`SabianError::InvalidJson`],
    /// [`SabianError::UnsupportedSchemaVersion`],
    /// [`SabianError::InvalidMetadata`], [`SabianError::InvalidIndexKey`],
    /// [`SabianError::InvalidIndex`], [`SabianError::DuplicateIndex`],
    /// [`SabianError::InvalidSymbolCount`], [`SabianError::EmptyText`],
    /// [`SabianError::TextContainsNul`], [`SabianError::TextTooLong`],
    /// [`SabianError::MissingIndex`].
    pub fn from_json_str(json: &str) -> Result<Self, SabianError> {
        if json.len() > MAX_SABIAN_TABLE_BYTES {
            return Err(SabianError::TooLarge {
                max_bytes: MAX_SABIAN_TABLE_BYTES,
                actual_bytes: json.len() as u64,
            });
        }
        let raw: RawSabianTable =
            serde_json::from_str(json).map_err(|error| SabianError::InvalidJson {
                message: bounded_message(&error.to_string()),
            })?;
        if raw.schema_version != SABIAN_TABLE_SCHEMA_VERSION {
            return Err(SabianError::UnsupportedSchemaVersion {
                found: raw.schema_version,
            });
        }
        let metadata = SabianSymbolMetadata::new(raw.name, raw.source, raw.license)?;
        let metadata =
            Self::with_optional_metadata(metadata, raw.retrieved, raw.language, raw.notes)?;
        let entries = match raw.symbols {
            RawSabianSymbols::Map(entries) => {
                let mut parsed = Vec::with_capacity(entries.len().min(SABIAN_SYMBOL_COUNT));
                for (key, text) in entries {
                    let index =
                        parse_canonical_index_key(&key).ok_or(SabianError::InvalidIndexKey)?;
                    parsed.push((index, text));
                }
                parsed
            }
            RawSabianSymbols::List(texts) => {
                if texts.len() != SABIAN_SYMBOL_COUNT {
                    return Err(SabianError::InvalidSymbolCount {
                        found: texts.len(),
                        expected: SABIAN_SYMBOL_COUNT,
                    });
                }
                (1..=LAST_SABIAN_INDEX).zip(texts).collect()
            }
        };
        Self::from_entries(metadata, entries)
    }

    /// Загружает таблицу из пользовательского JSON-файла.
    ///
    /// Файл должен быть обычным (не каталогом и не специальным файлом), иметь
    /// размер не более [`MAX_SABIAN_TABLE_BYTES`] и корректную UTF-8. Символические
    /// ссылки разрешаются файловой системой; содержимое проверяется после
    /// открытия, поэтому чтение ограничено лимитом и для растущего файла.
    ///
    /// # Errors
    ///
    /// Все те же ошибки, что у [`Self::from_json_str`], плюс
    /// [`SabianError::Io`] (файл не найден, нет прав, путь — каталог и т. п.),
    /// [`SabianError::TooLarge`] и [`SabianError::InvalidUtf8`].
    pub fn from_json_file(path: impl AsRef<Path>) -> Result<Self, SabianError> {
        let path = path.as_ref();
        let file = std::fs::File::open(path).map_err(|error| SabianError::Io {
            message: bounded_message(&format!("failed to open {}: {error}", path.display())),
        })?;
        let metadata = file.metadata().map_err(|error| SabianError::Io {
            message: bounded_message(&format!(
                "failed to read metadata of {}: {error}",
                path.display()
            )),
        })?;
        if !metadata.is_file() {
            return Err(SabianError::Io {
                message: bounded_message(&format!("{} is not a regular file", path.display())),
            });
        }
        if metadata.len() > MAX_SABIAN_TABLE_BYTES as u64 {
            return Err(SabianError::TooLarge {
                max_bytes: MAX_SABIAN_TABLE_BYTES,
                actual_bytes: metadata.len(),
            });
        }
        let mut limited = file.take(MAX_SABIAN_TABLE_BYTES as u64 + 1);
        let mut bytes = Vec::new();
        limited
            .read_to_end(&mut bytes)
            .map_err(|error| SabianError::Io {
                message: bounded_message(&format!("failed to read {}: {error}", path.display())),
            })?;
        if bytes.len() > MAX_SABIAN_TABLE_BYTES {
            return Err(SabianError::TooLarge {
                max_bytes: MAX_SABIAN_TABLE_BYTES,
                actual_bytes: bytes.len() as u64,
            });
        }
        let json = String::from_utf8(bytes).map_err(|error| SabianError::InvalidUtf8 {
            message: bounded_message(&error.to_string()),
        })?;
        Self::from_json_str(&json)
    }

    /// Метаданные таблицы.
    #[must_use]
    pub fn metadata(&self) -> &SabianSymbolMetadata {
        &self.metadata
    }

    /// Текст символа для градуса (таблица всегда полна, поэтому текст есть).
    #[must_use]
    pub fn symbol_text(&self, degree: &SabianDegree) -> &str {
        let offset = usize::from(degree.index()).saturating_sub(1);
        self.symbols.get(offset).map_or("", String::as_str)
    }

    /// Сериализует таблицу в канонический JSON (`schema_version = 1`).
    ///
    /// Объект `symbols` всегда записывается как отображение `"1"`…`"360"` в
    /// порядке возрастания индексов. Результат проходит round-trip через
    /// [`Self::from_json_str`].
    ///
    /// # Errors
    ///
    /// [`SabianError::Serialization`] при внутренней ошибке сериализатора
    /// (для корректной таблицы практически недостижима).
    pub fn to_json_string(&self) -> Result<String, SabianError> {
        let raw = RawSabianTableRef {
            schema_version: SABIAN_TABLE_SCHEMA_VERSION,
            name: &self.metadata.name,
            source: &self.metadata.source,
            license: &self.metadata.license,
            retrieved: self.metadata.retrieved.as_deref(),
            language: self.metadata.language.as_deref(),
            notes: self.metadata.notes.as_deref(),
            symbols: SymbolsRef(&self.symbols),
        };
        serde_json::to_string(&raw).map_err(|error| SabianError::Serialization {
            message: bounded_message(&error.to_string()),
        })
    }

    fn with_optional_metadata(
        metadata: SabianSymbolMetadata,
        retrieved: Option<String>,
        language: Option<String>,
        notes: Option<String>,
    ) -> Result<SabianSymbolMetadata, SabianError> {
        let mut metadata = metadata;
        metadata.retrieved = validate_optional_metadata("retrieved", retrieved)?;
        metadata.language = validate_optional_metadata("language", language)?;
        metadata.notes = validate_optional_metadata("notes", notes)?;
        Ok(metadata)
    }
}

impl SabianSymbolSource for SabianSymbolTable {
    fn symbol(&self, degree: &SabianDegree) -> Option<&str> {
        Some(self.symbol_text(degree))
    }
}

fn validate_symbol_text(index: u16, text: &str) -> Result<(), SabianError> {
    if text.trim().is_empty() {
        return Err(SabianError::EmptyText { index });
    }
    if text.contains('\0') {
        return Err(SabianError::TextContainsNul { index });
    }
    let actual_chars = text.chars().count();
    if actual_chars > MAX_SABIAN_SYMBOL_CHARS {
        return Err(SabianError::TextTooLong {
            index,
            actual_chars,
            max_chars: MAX_SABIAN_SYMBOL_CHARS,
        });
    }
    Ok(())
}

fn parse_canonical_index_key(key: &str) -> Option<u16> {
    if key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    key.parse().ok()
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSabianTable {
    schema_version: u32,
    name: String,
    source: String,
    license: String,
    #[serde(default)]
    retrieved: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    symbols: RawSabianSymbols,
}

enum RawSabianSymbols {
    Map(Vec<(String, String)>),
    List(Vec<String>),
}

impl<'de> serde::Deserialize<'de> for RawSabianSymbols {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = RawSabianSymbols;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(
                    "an object mapping indices 1..=360 to symbol texts or an array of 360 strings",
                )
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry::<String, String>()? {
                    entries.push(entry);
                }
                Ok(RawSabianSymbols::Map(entries))
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut texts =
                    Vec::with_capacity(seq.size_hint().unwrap_or(0).min(SABIAN_SYMBOL_COUNT));
                while let Some(text) = seq.next_element::<String>()? {
                    texts.push(text);
                }
                Ok(RawSabianSymbols::List(texts))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

#[derive(serde::Serialize)]
struct RawSabianTableRef<'a> {
    schema_version: u32,
    name: &'a str,
    source: &'a str,
    license: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    retrieved: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<&'a str>,
    symbols: SymbolsRef<'a>,
}

struct SymbolsRef<'a>(&'a [String]);

impl serde::Serialize for SymbolsRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;

        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (offset, text) in self.0.iter().enumerate() {
            let key = (offset + 1).to_string();
            map.serialize_entry(key.as_str(), text)?;
        }
        map.end()
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SabianDegreeRaw {
    sign: Sign,
    degree_in_sign: u8,
    index: u16,
    longitude: EclipticLongitude,
}

#[cfg(feature = "serde")]
impl From<SabianDegree> for SabianDegreeRaw {
    fn from(degree: SabianDegree) -> Self {
        Self {
            sign: degree.sign,
            degree_in_sign: degree.degree_in_sign,
            index: degree.index,
            longitude: degree.longitude,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SabianDegreeRaw> for SabianDegree {
    type Error = genitura_core::Error;

    fn try_from(raw: SabianDegreeRaw) -> Result<Self, Self::Error> {
        if raw.degree_in_sign > 29 || !(1..=360).contains(&raw.index) {
            return Err(genitura_core::Error::Input(
                genitura_core::InputError::InvalidValue {
                    field: "sabian_degree",
                    message: "degree or index out of range",
                },
            ));
        }
        let expected = sabian_degree(raw.longitude);
        if raw.sign != expected.sign
            || raw.degree_in_sign != expected.degree_in_sign
            || raw.index != expected.index
        {
            return Err(genitura_core::Error::Input(
                genitura_core::InputError::InvalidValue {
                    field: "sabian_degree",
                    message: "fields do not match longitude",
                },
            ));
        }
        Ok(expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn longitude(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("valid longitude")
    }

    #[test]
    fn boundaries_and_index_convention() {
        let cases = [
            (0.0, Sign::Aries, 0, 1, 1),
            (0.0 + 59.0 / 60.0, Sign::Aries, 0, 1, 1),
            (0.999_999, Sign::Aries, 0, 1, 1),
            (1.0, Sign::Aries, 1, 2, 2),
            (29.0 + 59.0 / 60.0, Sign::Aries, 29, 30, 30),
            (29.999_999, Sign::Aries, 29, 30, 30),
            (30.0, Sign::Taurus, 0, 1, 31),
            (30.0 + 59.0 / 60.0, Sign::Taurus, 0, 1, 31),
            (119.0 + 59.0 / 60.0, Sign::Cancer, 29, 30, 120),
            (180.0, Sign::Libra, 0, 1, 181),
            (270.0, Sign::Capricorn, 0, 1, 271),
            (359.0 + 59.0 / 60.0, Sign::Pisces, 29, 30, 360),
            (359.999_999, Sign::Pisces, 29, 30, 360),
        ];
        for (degrees, sign, degree_in_sign, degree_number, index) in cases {
            let lon = longitude(degrees);
            let degree = sabian_degree(lon);
            assert_eq!(degree.sign(), sign, "at {degrees}");
            assert_eq!(degree.degree_in_sign(), degree_in_sign, "at {degrees}");
            assert_eq!(degree.degree_number(), degree_number, "at {degrees}");
            assert_eq!(degree.index(), index, "at {degrees}");
            assert_eq!(degree.longitude(), lon);
        }
    }

    #[test]
    fn all_360_degrees_are_covered_once() {
        let signs = [
            Sign::Aries,
            Sign::Taurus,
            Sign::Gemini,
            Sign::Cancer,
            Sign::Leo,
            Sign::Virgo,
            Sign::Libra,
            Sign::Scorpio,
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ];
        for index in 0..360_u16 {
            let middle = f64::from(index) + 0.5;
            let degree = sabian_degree(longitude(middle));
            assert_eq!(degree.index(), index + 1);
            assert_eq!(degree.sign(), signs[usize::from(index / 30)]);
            assert_eq!(degree.degree_in_sign(), (index % 30) as u8);
            assert_eq!(degree.degree_number(), (index % 30 + 1) as u8);
        }
    }

    struct TestSource;

    impl SabianSymbolSource for TestSource {
        fn symbol(&self, degree: &SabianDegree) -> Option<&str> {
            match degree.index() {
                1 => Some("user-supplied symbol 1"),
                360 => Some("user-supplied symbol 360"),
                _ => None,
            }
        }
    }

    #[test]
    fn symbol_provider_is_optional_and_user_supplied() {
        let source = TestSource;
        assert_eq!(
            sabian_symbol(longitude(0.5), &source),
            Some("user-supplied symbol 1")
        );
        assert_eq!(
            sabian_symbol(longitude(359.5), &source),
            Some("user-supplied symbol 360")
        );
        assert_eq!(sabian_symbol(longitude(30.0), &source), None);
    }
}

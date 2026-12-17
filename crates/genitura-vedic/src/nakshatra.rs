//! Накшатры и пады (`docs/conventions/vedic.md` §1).
//!
//! # 27-накшатровая схема (по умолчанию)
//!
//! Зодиак делится на 27 равных накшатр по `13°20′ = 800′`; каждая накшатра
//! делится на 4 пады по `3°20′`. Пады непрерывно отображаются на 12 знаков:
//! абсолютная пада `p` (`0..108`) попадает в знак `p mod 12`, что совпадает
//! со знаком навамши (D9).
//!
//! # 28-накшатровая схема с Абхиджит ([`NakshatraScheme::WithAbhijit`])
//!
//! Абхиджит — интеркалярная 28-я накшатра (`vedic.md` §1.2), не входящая в
//! Вимшоттари/Йогини. Её дуга `[276°40′, 280°53′20″)` сидерической долготы
//! (`06°40′–10°53′20″` Козерога) вырезается из последней пады
//! Уттара-Ашадхи и первой части Шраваны. В схеме `WithAbhijit` 28 полуоткрытых
//! интервалов покрывают `0..360` без разрывов и перекрытий:
//!
//! * Уттара-Ашадха: `[266°40′, 276°40′)` (укорочена);
//! * Абхиджит: `[276°40′, 280°53′20″)`;
//! * Шравана: `[280°53′20″, 293°20′)` (начало сдвинуто).
//!
//! Соглашения для Абхиджит:
//!
//! * Управителя Вимшоттари у Абхиджит нет (`vedic.md` §1.1–1.2, в таблице
//!   «—»). [`Nakshatra::lord_opt`] и [`NakshatraPosition::lord_opt`] возвращают
//!   `None`. Метод [`NakshatraPosition::lord`] сохраняет прежнюю сигнатуру:
//!   для Абхиджит он возвращает управителя 27-схемы в той же долготе
//!   (Уттара-Ашадха → Sun до `280°`, Шравана → Moon после `280°`), а
//!   [`Nakshatra::lord`] для Абхиджит возвращает `Sun` как fallback
//!   совместимости (дуга Абхиджит начинается в Уттара-Ашадхе). Даши всегда
//!   считаются по 27-схеме.
//! * Регулярных пад у Абхиджит нет (§1.2). Чтобы сохранить инвариант
//!   `pada ∈ 1..=4`, дуга Абхиджит делится на 4 равные части по
//!   `1°03′20″`; `pada_sign` — знак D9 (навамши) фактической долготы, то есть
//!   непрерывная 108-падовая схема.
//! * Доли `fraction`/`remaining_fraction` и `degrees_into_nakshatra` для
//!   накшатр в схеме `WithAbhijit` считаются относительно интервала схемы
//!   (для Абхиджит — `4°13′20″`, для укороченных Уттара-Ашадхи/Шраваны — их
//!   укороченных интервалов). Пады остальных накшатр остаются стандартными
//!   по `3°20′` (у Уттара-Ашадхи в 28-схеме доступны пады 1–3, у Шраваны
//!   пада 1 укорочена).

use std::fmt;

use genitura_core::{EclipticLongitude, Sign};
#[cfg(feature = "serde")]
use genitura_core::{Error, InputError};

use crate::sign_from_index;

/// Длительность накшатры в градусах: `360° / 27 = 13°20′`.
pub const NAKSHATRA_SPAN_DEGREES: f64 = 360.0 / 27.0;
/// Длительность пады в градусах: `30° / 9 = 3°20′`.
pub const PADA_SPAN_DEGREES: f64 = 30.0 / 9.0;
/// Количество накшатр в базовой (27) схеме.
pub const NAKSHATRA_COUNT: usize = 27;
/// Количество накшатр в схеме с Абхиджит (28).
pub const NAKSHATRA28_COUNT: usize = 28;

/// Начало дуги Абхиджит: `276°40′ = 276 + 40/60` сидерической долготы.
pub const ABHIJIT_START_DEGREES: f64 = 830.0 / 3.0;
/// Конец дуги Абхиджит (исключительная граница): `280°53′20″`.
pub const ABHIJIT_END_DEGREES: f64 = 2528.0 / 9.0;
/// Длительность дуги Абхиджит: `4°13′20″`.
pub const ABHIJIT_SPAN_DEGREES: f64 = ABHIJIT_END_DEGREES - ABHIJIT_START_DEGREES;

/// Границы Абхиджит `[start, end)` в сидерической долготе (`vedic.md` §1.2).
#[must_use]
pub fn abhijit_span() -> (f64, f64) {
    (ABHIJIT_START_DEGREES, ABHIJIT_END_DEGREES)
}

/// Одна из накшатр (каноническое латинское имя).
///
/// [`Nakshatra::ALL`] содержит 27 накшатр базовой схемы; [`Nakshatra::ALL_28`]
/// добавляет интеркалярную [`Nakshatra::Abhijit`] последним элементом
/// (`index = 27`, `number = 28`; в координатном порядке Абхиджит лежит между
/// Уттара-Ашадхой и Шраваной).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Nakshatra {
    /// Ашвини.
    Ashvini,
    /// Бхарани.
    Bharani,
    /// Криттика.
    Krittika,
    /// Рохини.
    Rohini,
    /// Мригашира.
    Mrigashira,
    /// Ардра.
    Ardra,
    /// Пунарвасу.
    Punarvasu,
    /// Пушья.
    Pushya,
    /// Ашлеша.
    Ashlesha,
    /// Магха.
    Magha,
    /// Пурва Пхалгуни.
    PurvaPhalguni,
    /// Уттара Пхалгуни.
    UttaraPhalguni,
    /// Хаста.
    Hasta,
    /// Читра.
    Chitra,
    /// Свати.
    Swati,
    /// Вишакха.
    Vishakha,
    /// Анурадха.
    Anuradha,
    /// Джйештха.
    Jyeshtha,
    /// Мула.
    Mula,
    /// Пурва Ашадха.
    PurvaAshadha,
    /// Уттара Ашадха.
    UttaraAshadha,
    /// Шравана.
    Shravana,
    /// Дхаништха.
    Dhanishta,
    /// Шатабхиша.
    Shatabhisha,
    /// Пурва Бхадрапада.
    PurvaBhadrapada,
    /// Уттара Бхадрапада.
    UttaraBhadrapada,
    /// Ревати.
    Revati,
    /// Абхиджит — интеркалярная 28-я накшатра (`vedic.md` §1.2),
    /// только для [`NakshatraScheme::WithAbhijit`].
    Abhijit,
}

impl Nakshatra {
    /// Все 27 накшатр в порядке от Ашвини.
    pub const ALL: [Nakshatra; NAKSHATRA_COUNT] = [
        Self::Ashvini,
        Self::Bharani,
        Self::Krittika,
        Self::Rohini,
        Self::Mrigashira,
        Self::Ardra,
        Self::Punarvasu,
        Self::Pushya,
        Self::Ashlesha,
        Self::Magha,
        Self::PurvaPhalguni,
        Self::UttaraPhalguni,
        Self::Hasta,
        Self::Chitra,
        Self::Swati,
        Self::Vishakha,
        Self::Anuradha,
        Self::Jyeshtha,
        Self::Mula,
        Self::PurvaAshadha,
        Self::UttaraAshadha,
        Self::Shravana,
        Self::Dhanishta,
        Self::Shatabhisha,
        Self::PurvaBhadrapada,
        Self::UttaraBhadrapada,
        Self::Revati,
    ];

    /// Все 28 накшатр (27 базовых + Абхиджит с индексом 27).
    pub const ALL_28: [Nakshatra; NAKSHATRA28_COUNT] = [
        Self::Ashvini,
        Self::Bharani,
        Self::Krittika,
        Self::Rohini,
        Self::Mrigashira,
        Self::Ardra,
        Self::Punarvasu,
        Self::Pushya,
        Self::Ashlesha,
        Self::Magha,
        Self::PurvaPhalguni,
        Self::UttaraPhalguni,
        Self::Hasta,
        Self::Chitra,
        Self::Swati,
        Self::Vishakha,
        Self::Anuradha,
        Self::Jyeshtha,
        Self::Mula,
        Self::PurvaAshadha,
        Self::UttaraAshadha,
        Self::Shravana,
        Self::Dhanishta,
        Self::Shatabhisha,
        Self::PurvaBhadrapada,
        Self::UttaraBhadrapada,
        Self::Revati,
        Self::Abhijit,
    ];

    /// Индекс накшатры `0..=27` (Ашвини = 0, Абхиджит = 27).
    #[must_use]
    pub fn index(self) -> u8 {
        u8::from(self)
    }

    /// Номер накшатры `1..=28` (Ашвини = 1, Абхиджит = 28).
    #[must_use]
    pub fn number(self) -> u8 {
        self.index() + 1
    }

    /// Накшатра по индексу `0..=27`.
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL_28.get(usize::from(index)).copied()
    }

    /// Накшатра по номеру `1..=28`.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        number.checked_sub(1).and_then(Self::from_index)
    }

    /// Является ли накшатра интеркалярной Абхиджит.
    #[must_use]
    pub fn is_abhijit(self) -> bool {
        matches!(self, Self::Abhijit)
    }

    /// Каноническое латинское имя (например, `"PurvaPhalguni"`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Ashvini => "Ashvini",
            Self::Bharani => "Bharani",
            Self::Krittika => "Krittika",
            Self::Rohini => "Rohini",
            Self::Mrigashira => "Mrigashira",
            Self::Ardra => "Ardra",
            Self::Punarvasu => "Punarvasu",
            Self::Pushya => "Pushya",
            Self::Ashlesha => "Ashlesha",
            Self::Magha => "Magha",
            Self::PurvaPhalguni => "PurvaPhalguni",
            Self::UttaraPhalguni => "UttaraPhalguni",
            Self::Hasta => "Hasta",
            Self::Chitra => "Chitra",
            Self::Swati => "Swati",
            Self::Vishakha => "Vishakha",
            Self::Anuradha => "Anuradha",
            Self::Jyeshtha => "Jyeshtha",
            Self::Mula => "Mula",
            Self::PurvaAshadha => "PurvaAshadha",
            Self::UttaraAshadha => "UttaraAshadha",
            Self::Shravana => "Shravana",
            Self::Dhanishta => "Dhanishta",
            Self::Shatabhisha => "Shatabhisha",
            Self::PurvaBhadrapada => "PurvaBhadrapada",
            Self::UttaraBhadrapada => "UttaraBhadrapada",
            Self::Revati => "Revati",
            Self::Abhijit => "Abhijit",
        }
    }

    /// Управитель накшатры в Вимшоттари-даше.
    ///
    /// У Абхиджит управителя Вимшоттари нет (`vedic.md` §1.2); метод
    /// [`Self::lord_opt`] возвращает для неё `None`. Этот метод сохранён для
    /// совместимости и для Абхиджит возвращает `Sun` (fallback; не
    /// использовать для даш — они всегда считаются по 27-схеме).
    #[must_use]
    pub fn lord(self) -> NakshatraLord {
        if self.is_abhijit() {
            return NakshatraLord::Sun;
        }
        NakshatraLord::VIMSHOTTARI_ORDER[usize::from(self.index() % 9)]
    }

    /// Управитель Вимшоттари или `None` для интеркалярной Абхиджит.
    #[must_use]
    pub fn lord_opt(self) -> Option<NakshatraLord> {
        if self.is_abhijit() {
            None
        } else {
            Some(self.lord())
        }
    }

    /// Начало накшатры в 27-схеме, градусы `[0, 360)`. Для Абхиджит —
    /// начало её дуги `276°40′`.
    #[must_use]
    pub fn start_degrees(self) -> f64 {
        if self.is_abhijit() {
            ABHIJIT_START_DEGREES
        } else {
            f64::from(self.index()) * NAKSHATRA_SPAN_DEGREES
        }
    }

    /// Конец накшатры (исключительная граница) в 27-схеме, градусы `(0, 360]`.
    /// Для Абхиджит — конец её дуги `280°53′20″`.
    #[must_use]
    pub fn end_degrees(self) -> f64 {
        if self.is_abhijit() {
            ABHIJIT_END_DEGREES
        } else {
            f64::from(self.number()) * NAKSHATRA_SPAN_DEGREES
        }
    }

    /// Начало накшатры в выбранной схеме.
    #[must_use]
    pub fn start_degrees_in_scheme(self, scheme: NakshatraScheme) -> f64 {
        match scheme {
            NakshatraScheme::Nakshatra27 => self.start_degrees(),
            NakshatraScheme::WithAbhijit => self.start_degrees_28(),
        }
    }

    /// Конец накшатры (исключительная граница) в выбранной схеме.
    #[must_use]
    pub fn end_degrees_in_scheme(self, scheme: NakshatraScheme) -> f64 {
        match scheme {
            NakshatraScheme::Nakshatra27 => self.end_degrees(),
            NakshatraScheme::WithAbhijit => self.end_degrees_28(),
        }
    }

    /// Начало накшатры в 28-схеме с Абхиджит.
    #[must_use]
    pub fn start_degrees_28(self) -> f64 {
        match self {
            Self::Abhijit => ABHIJIT_START_DEGREES,
            Self::Shravana => ABHIJIT_END_DEGREES,
            _ => self.start_degrees(),
        }
    }

    /// Конец накшатры (исключительная граница) в 28-схеме с Абхиджит.
    #[must_use]
    pub fn end_degrees_28(self) -> f64 {
        match self {
            Self::UttaraAshadha => ABHIJIT_START_DEGREES,
            Self::Abhijit => ABHIJIT_END_DEGREES,
            _ => self.end_degrees(),
        }
    }
}

impl From<Nakshatra> for u8 {
    fn from(nakshatra: Nakshatra) -> Self {
        match nakshatra {
            Nakshatra::Ashvini => 0,
            Nakshatra::Bharani => 1,
            Nakshatra::Krittika => 2,
            Nakshatra::Rohini => 3,
            Nakshatra::Mrigashira => 4,
            Nakshatra::Ardra => 5,
            Nakshatra::Punarvasu => 6,
            Nakshatra::Pushya => 7,
            Nakshatra::Ashlesha => 8,
            Nakshatra::Magha => 9,
            Nakshatra::PurvaPhalguni => 10,
            Nakshatra::UttaraPhalguni => 11,
            Nakshatra::Hasta => 12,
            Nakshatra::Chitra => 13,
            Nakshatra::Swati => 14,
            Nakshatra::Vishakha => 15,
            Nakshatra::Anuradha => 16,
            Nakshatra::Jyeshtha => 17,
            Nakshatra::Mula => 18,
            Nakshatra::PurvaAshadha => 19,
            Nakshatra::UttaraAshadha => 20,
            Nakshatra::Shravana => 21,
            Nakshatra::Dhanishta => 22,
            Nakshatra::Shatabhisha => 23,
            Nakshatra::PurvaBhadrapada => 24,
            Nakshatra::UttaraBhadrapada => 25,
            Nakshatra::Revati => 26,
            Nakshatra::Abhijit => 27,
        }
    }
}

impl fmt::Display for Nakshatra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Управитель накшатры в системе Вимшоттари (9 управителей).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NakshatraLord {
    /// Кету.
    Ketu,
    /// Венера.
    Venus,
    /// Солнце.
    Sun,
    /// Луна.
    Moon,
    /// Марс.
    Mars,
    /// Раху.
    Rahu,
    /// Юпитер.
    Jupiter,
    /// Сатурн.
    Saturn,
    /// Меркурий.
    Mercury,
}

impl NakshatraLord {
    /// Циклический порядок управителей Вимшоттари.
    pub const VIMSHOTTARI_ORDER: [NakshatraLord; 9] = [
        Self::Ketu,
        Self::Venus,
        Self::Sun,
        Self::Moon,
        Self::Mars,
        Self::Rahu,
        Self::Jupiter,
        Self::Saturn,
        Self::Mercury,
    ];

    /// Каноническое латинское имя управителя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Ketu => "Ketu",
            Self::Venus => "Venus",
            Self::Sun => "Sun",
            Self::Moon => "Moon",
            Self::Mars => "Mars",
            Self::Rahu => "Rahu",
            Self::Jupiter => "Jupiter",
            Self::Saturn => "Saturn",
            Self::Mercury => "Mercury",
        }
    }
}

impl fmt::Display for NakshatraLord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Схема накшатр.
///
/// [`NakshatraScheme::Nakshatra27`] — стандартная 27-накшатровая схема
/// (Вимшоттари, Йогини, значение по умолчанию).
/// [`NakshatraScheme::WithAbhijit`] — 28-накшатровая схема с интеркалярной
/// Абхиджит; даши в любом случае используют 27-схему.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NakshatraScheme {
    /// 27 равных накшатр (стандарт Вимшоттари и Йогини).
    #[default]
    Nakshatra27,
    /// 28 накшатр с интеркалярной Абхиджит (`vedic.md` §1.2).
    WithAbhijit,
}

impl NakshatraScheme {
    /// Каноническое имя схемы.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Nakshatra27 => "Nakshatra27",
            Self::WithAbhijit => "WithAbhijit",
        }
    }

    /// Число накшатр в схеме (27 или 28).
    #[must_use]
    pub fn count(self) -> usize {
        match self {
            Self::Nakshatra27 => NAKSHATRA_COUNT,
            Self::WithAbhijit => NAKSHATRA28_COUNT,
        }
    }
}

/// Положение точки в накшатре и паде.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "NakshatraPositionRaw", into = "NakshatraPositionRaw")
)]
pub struct NakshatraPosition {
    nakshatra: Nakshatra,
    pada: u8,
    pada_sign: Sign,
    elapsed_fraction: f64,
    remaining_fraction: f64,
    degrees_into_nakshatra: f64,
    lord: NakshatraLord,
    scheme: NakshatraScheme,
}

impl NakshatraPosition {
    /// Накшатра.
    #[must_use]
    pub fn nakshatra(self) -> Nakshatra {
        self.nakshatra
    }

    /// Номер пады `1..=4`.
    #[must_use]
    pub fn pada(self) -> u8 {
        self.pada
    }

    /// Индекс пады `0..=3`.
    #[must_use]
    pub fn pada_index(self) -> u8 {
        self.pada - 1
    }

    /// Знак пады (также знак навамши D9).
    #[must_use]
    pub fn pada_sign(self) -> Sign {
        self.pada_sign
    }

    /// Доля пройденной накшатры `[0, 1)`.
    #[must_use]
    pub fn fraction(self) -> f64 {
        self.elapsed_fraction
    }

    /// Синоним [`Self::fraction`].
    #[must_use]
    pub fn elapsed_fraction(self) -> f64 {
        self.elapsed_fraction
    }

    /// Оставшаяся доля накшатры `(0, 1]` (для баланса даш).
    #[must_use]
    pub fn remaining_fraction(self) -> f64 {
        self.remaining_fraction
    }

    /// Пройденные градусы внутри накшатры `[0, 13°20′)`.
    #[must_use]
    pub fn degrees_into_nakshatra(self) -> f64 {
        self.degrees_into_nakshatra
    }

    /// Синоним [`Self::degrees_into_nakshatra`] (имя из `vedic.md` §1.3).
    #[must_use]
    pub fn offset_in_nakshatra_deg(self) -> f64 {
        self.degrees_into_nakshatra
    }

    /// Синоним [`Self::degrees_into_nakshatra`].
    #[must_use]
    pub fn elapsed_degrees(self) -> f64 {
        self.degrees_into_nakshatra
    }

    /// Управитель накшатры по Вимшоттари.
    ///
    /// Для интеркалярной Абхиджит управителя нет; метод возвращает
    /// управителя 27-схемы в той же долготе для совместимости (см.
    /// [`Self::lord_opt`]).
    #[must_use]
    pub fn lord(self) -> NakshatraLord {
        self.lord
    }

    /// Управитель накшатры или `None` для Абхиджит.
    #[must_use]
    pub fn lord_opt(self) -> Option<NakshatraLord> {
        if self.nakshatra.is_abhijit() {
            None
        } else {
            Some(self.lord)
        }
    }

    /// Схема накшатр, по которой получено положение.
    #[must_use]
    pub fn scheme(self) -> NakshatraScheme {
        self.scheme
    }
}

/// Вычисляет положение в накшатре и паде для сидерической долготы D1.
///
/// Используется 27-накшатровая схема. Интервалы полуоткрытые `[start, end)`:
/// долгота точно на границе принадлежит следующей накшатре/паде. Значение
/// нормализуется, `NaN`/бесконечности невозможны во входном
/// [`EclipticLongitude`].
#[must_use]
pub fn nakshatra_position(longitude: EclipticLongitude) -> NakshatraPosition {
    nakshatra_position_with_scheme(longitude, NakshatraScheme::Nakshatra27)
}

/// Допуск снятия шума f64 на точных границах накшатр/пад (`1e-12`).
const BOUNDARY_TOLERANCE: f64 = 1e-12;

fn floor_with_boundary_tolerance(value: f64) -> f64 {
    let nearest = value.round();
    if (value - nearest).abs() < BOUNDARY_TOLERANCE {
        nearest
    } else {
        value.floor()
    }
}

fn remaining_from_elapsed(elapsed: f64) -> f64 {
    if elapsed == 0.0 {
        1.0
    } else {
        (1.0 - elapsed).clamp(0.0, 1.0)
    }
}

fn position_27(longitude: EclipticLongitude) -> NakshatraPosition {
    let degrees = longitude.degrees();
    // Абсолютный номер пады `p = floor(λ / 3°20′)`, 0..=107. Допуск `1e-12`
    // снимает шум f64 на точных границах (13°20′, 26°40′, …): значение,
    // отличающееся от границы на несколько ulp, попадает в следующую единицу.
    let raw_pada = degrees / PADA_SPAN_DEGREES;
    let floored_pada = floor_with_boundary_tolerance(raw_pada);
    let total_pada = (floored_pada as i32).clamp(0, 107) as u8;
    let nakshatra_index = total_pada / 4;
    let pada_index = total_pada % 4;
    let offset = (degrees - f64::from(nakshatra_index) * NAKSHATRA_SPAN_DEGREES)
        .clamp(0.0, NAKSHATRA_SPAN_DEGREES);
    let elapsed = (offset / NAKSHATRA_SPAN_DEGREES).clamp(0.0, 1.0);
    let remaining = remaining_from_elapsed(elapsed);
    let nakshatra = Nakshatra::ALL[usize::from(nakshatra_index)];
    let pada_sign = sign_from_index((4 * nakshatra_index + pada_index) % 12);

    NakshatraPosition {
        nakshatra,
        pada: pada_index + 1,
        pada_sign,
        elapsed_fraction: elapsed,
        remaining_fraction: remaining,
        degrees_into_nakshatra: offset,
        lord: nakshatra.lord(),
        scheme: NakshatraScheme::Nakshatra27,
    }
}

fn position_with_abhijit(longitude: EclipticLongitude) -> NakshatraPosition {
    let degrees = longitude.degrees();

    // Точка в допуске от границы относится к интервалу, начинающемуся на
    // границе (`[start, end)`).
    let in_abhijit = (ABHIJIT_START_DEGREES - BOUNDARY_TOLERANCE
        ..ABHIJIT_END_DEGREES - BOUNDARY_TOLERANCE)
        .contains(&degrees);

    if in_abhijit {
        let offset = (degrees - ABHIJIT_START_DEGREES).clamp(0.0, ABHIJIT_SPAN_DEGREES);
        let elapsed = (offset / ABHIJIT_SPAN_DEGREES).clamp(0.0, 1.0);
        let remaining = remaining_from_elapsed(elapsed);
        // Регулярных пад нет; делим дугу на 4 равные части (см. модуль).
        let pada_raw = offset / (ABHIJIT_SPAN_DEGREES / 4.0);
        let pada_index = (floor_with_boundary_tolerance(pada_raw) as i32).clamp(0, 3) as u8;
        // Знак пады = знак D9 фактической долготы (непрерывная 108-падовая схема).
        let absolute_pada =
            (floor_with_boundary_tolerance(degrees / PADA_SPAN_DEGREES) as i32).clamp(0, 107) as u8;
        let pada_sign = sign_from_index(absolute_pada % 12);
        // Управитель 27-схемы для совместимости (даши считаются по 27-схеме).
        let base = position_27(longitude);
        return NakshatraPosition {
            nakshatra: Nakshatra::Abhijit,
            pada: pada_index + 1,
            pada_sign,
            elapsed_fraction: elapsed,
            remaining_fraction: remaining,
            degrees_into_nakshatra: offset,
            lord: base.lord(),
            scheme: NakshatraScheme::WithAbhijit,
        };
    }

    let base = position_27(longitude);
    let nakshatra = base.nakshatra;
    let start = nakshatra.start_degrees_28();
    let end = nakshatra.end_degrees_28();
    let span = end - start;
    let offset = (degrees - start).clamp(0.0, span);
    let elapsed = (offset / span).clamp(0.0, 1.0);
    let remaining = remaining_from_elapsed(elapsed);
    let total_pada =
        (floor_with_boundary_tolerance(degrees / PADA_SPAN_DEGREES) as i32).clamp(0, 107) as u8;
    let pada_index = total_pada % 4;
    let pada_sign = sign_from_index(total_pada % 12);
    NakshatraPosition {
        nakshatra,
        pada: pada_index + 1,
        pada_sign,
        elapsed_fraction: elapsed,
        remaining_fraction: remaining,
        degrees_into_nakshatra: offset,
        lord: base.lord(),
        scheme: NakshatraScheme::WithAbhijit,
    }
}

/// Вычисляет положение в накшатре по выбранной схеме.
///
/// Поддерживаются [`NakshatraScheme::Nakshatra27`] (по умолчанию, без
/// Абхиджит) и [`NakshatraScheme::WithAbhijit`] (28 позиций, см. модуль).
#[must_use]
pub fn nakshatra_position_with_scheme(
    longitude: EclipticLongitude,
    scheme: NakshatraScheme,
) -> NakshatraPosition {
    match scheme {
        NakshatraScheme::Nakshatra27 => position_27(longitude),
        NakshatraScheme::WithAbhijit => position_with_abhijit(longitude),
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NakshatraPositionRaw {
    nakshatra: Nakshatra,
    pada: u8,
    pada_sign: Sign,
    elapsed_fraction: f64,
    remaining_fraction: f64,
    degrees_into_nakshatra: f64,
    lord: NakshatraLord,
    scheme: NakshatraScheme,
}

#[cfg(feature = "serde")]
fn invalid_nakshatra(message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue {
        field: "nakshatra_position",
        message,
    })
}

#[cfg(feature = "serde")]
impl From<NakshatraPosition> for NakshatraPositionRaw {
    fn from(position: NakshatraPosition) -> Self {
        Self {
            nakshatra: position.nakshatra,
            pada: position.pada,
            pada_sign: position.pada_sign,
            elapsed_fraction: position.elapsed_fraction,
            remaining_fraction: position.remaining_fraction,
            degrees_into_nakshatra: position.degrees_into_nakshatra,
            lord: position.lord,
            scheme: position.scheme,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<NakshatraPositionRaw> for NakshatraPosition {
    type Error = Error;

    fn try_from(raw: NakshatraPositionRaw) -> Result<Self, Self::Error> {
        if raw.nakshatra.is_abhijit() && raw.scheme != NakshatraScheme::WithAbhijit {
            return Err(invalid_nakshatra(
                "Abhijit is only available in the WithAbhijit scheme",
            ));
        }
        if !(1..=4).contains(&raw.pada) {
            return Err(invalid_nakshatra("pada must be in 1..=4"));
        }
        if raw.nakshatra.is_abhijit() {
            // Абхиджит не имеет управителя Вимшоттари; поле `lord` хранит
            // управителя 27-схемы в той же долготе (Sun или Moon).
            if !matches!(raw.lord, NakshatraLord::Sun | NakshatraLord::Moon) {
                return Err(invalid_nakshatra(
                    "Abhijit compatibility lord must be Sun or Moon",
                ));
            }
        } else {
            if raw.lord != raw.nakshatra.lord() {
                return Err(invalid_nakshatra("lord does not match nakshatra"));
            }
            let expected_sign = sign_from_index((4 * raw.nakshatra.index() + (raw.pada - 1)) % 12);
            if raw.pada_sign != expected_sign {
                return Err(invalid_nakshatra("pada sign does not match nakshatra/pada"));
            }
        }
        let scheme_span = match raw.scheme {
            NakshatraScheme::Nakshatra27 => NAKSHATRA_SPAN_DEGREES,
            NakshatraScheme::WithAbhijit => {
                raw.nakshatra.end_degrees_28() - raw.nakshatra.start_degrees_28()
            }
        };
        let elapsed = raw.elapsed_fraction;
        let remaining = raw.remaining_fraction;
        let degrees = raw.degrees_into_nakshatra;
        if !elapsed.is_finite() || !remaining.is_finite() || !degrees.is_finite() {
            return Err(invalid_nakshatra("fraction or offset must be finite"));
        }
        if !(0.0..=1.0).contains(&elapsed)
            || !(0.0..=1.0).contains(&remaining)
            || !(0.0..=scheme_span).contains(&degrees)
        {
            return Err(invalid_nakshatra("fraction or offset is out of range"));
        }
        if (elapsed + remaining - 1.0).abs() > 1e-9 {
            return Err(invalid_nakshatra("fractions must sum to one"));
        }
        if (elapsed - degrees / scheme_span).abs() > 1e-9 {
            return Err(invalid_nakshatra(
                "elapsed fraction does not match degrees offset",
            ));
        }
        Ok(NakshatraPosition {
            nakshatra: raw.nakshatra,
            pada: raw.pada,
            pada_sign: raw.pada_sign,
            elapsed_fraction: if elapsed == 0.0 { 0.0 } else { elapsed },
            remaining_fraction: remaining,
            degrees_into_nakshatra: if degrees == 0.0 { 0.0 } else { degrees },
            lord: raw.lord,
            scheme: raw.scheme,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGN_ORDER: [Sign; 12] = [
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

    const LORDS: [NakshatraLord; 9] = [
        NakshatraLord::Ketu,
        NakshatraLord::Venus,
        NakshatraLord::Sun,
        NakshatraLord::Moon,
        NakshatraLord::Mars,
        NakshatraLord::Rahu,
        NakshatraLord::Jupiter,
        NakshatraLord::Saturn,
        NakshatraLord::Mercury,
    ];

    // Таблица 1.1 vedic.md: пады 1–4 (знаки) для каждой накшатры.
    const PADA_SIGNS: [[Sign; 4]; 27] = [
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
        [Sign::Aries, Sign::Taurus, Sign::Gemini, Sign::Cancer],
        [Sign::Leo, Sign::Virgo, Sign::Libra, Sign::Scorpio],
        [
            Sign::Sagittarius,
            Sign::Capricorn,
            Sign::Aquarius,
            Sign::Pisces,
        ],
    ];

    fn longitude(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("valid longitude")
    }

    fn dms(degrees: u32, minutes: u32, seconds: f64) -> f64 {
        f64::from(degrees) + f64::from(minutes) / 60.0 + seconds / 3600.0
    }

    #[test]
    fn all_27_nakshatras_start_boundaries_and_lords() {
        for (index, nakshatra) in Nakshatra::ALL.iter().enumerate() {
            assert_eq!(usize::from(nakshatra.index()), index);
            assert_eq!(usize::from(nakshatra.number()), index + 1);
            assert_eq!(Nakshatra::from_index(nakshatra.index()), Some(*nakshatra));
            assert_eq!(Nakshatra::from_number(nakshatra.number()), Some(*nakshatra));
            assert_eq!(nakshatra.lord(), LORDS[index % 9]);

            let start = nakshatra.start_degrees();
            let position = nakshatra_position(longitude(start));
            assert_eq!(
                position.nakshatra(),
                *nakshatra,
                "start of {nakshatra:?} at {start}"
            );
            assert_eq!(position.pada(), 1);
            assert_eq!(position.pada_sign(), PADA_SIGNS[index][0]);
            assert_eq!(position.lord(), LORDS[index % 9]);
            assert_eq!(position.fraction(), 0.0);
            assert_eq!(position.remaining_fraction(), 1.0);
            assert!(position.degrees_into_nakshatra().abs() < 1e-12);
            assert_eq!(position.scheme(), NakshatraScheme::Nakshatra27);

            // Чуть внутри конца накшатры — всё ещё эта накшатра, 4-я пада.
            let end = nakshatra.end_degrees();
            if index < 26 {
                let nearly_end = nakshatra_position(longitude(end - 1e-9));
                assert_eq!(nearly_end.nakshatra(), *nakshatra);
                assert_eq!(nearly_end.pada(), 4);
                assert_eq!(nearly_end.pada_sign(), PADA_SIGNS[index][3]);
            }
        }
        assert_eq!(Nakshatra::from_index(27), Some(Nakshatra::Abhijit));
        assert_eq!(Nakshatra::from_number(0), None);
        assert_eq!(Nakshatra::from_number(28), Some(Nakshatra::Abhijit));
        assert_eq!(Nakshatra::from_number(29), None);
        assert_eq!(Nakshatra::from_index(28), None);
    }

    #[test]
    fn all_27_nakshatras_padas_and_end_boundaries() {
        for (index, nakshatra) in Nakshatra::ALL.iter().enumerate() {
            for pada_index in 0..4_u8 {
                let pada_start =
                    nakshatra.start_degrees() + f64::from(pada_index) * PADA_SPAN_DEGREES;
                let position = nakshatra_position(longitude(pada_start));
                assert_eq!(
                    position.nakshatra(),
                    *nakshatra,
                    "pada {pada_index} start {pada_start}"
                );
                assert_eq!(position.pada(), pada_index + 1);
                assert_eq!(position.pada_index(), pada_index);
                assert_eq!(
                    position.pada_sign(),
                    PADA_SIGNS[index][usize::from(pada_index)]
                );
                assert_eq!(position.lord(), LORDS[index % 9]);
                assert_eq!(
                    position.pada_sign(),
                    SIGN_ORDER[(4 * index + usize::from(pada_index)) % 12]
                );
            }

            // Конец накшатры (кроме последней) принадлежит следующей накшатре.
            if index < 26 {
                let end_position = nakshatra_position(longitude(nakshatra.end_degrees()));
                assert_eq!(
                    end_position.nakshatra(),
                    Nakshatra::ALL[index + 1],
                    "end boundary of {nakshatra:?}"
                );
                assert_eq!(end_position.pada(), 1);
                assert_eq!(end_position.pada_sign(), SIGN_ORDER[(4 * (index + 1)) % 12]);
            }
        }
    }

    #[test]
    fn control_points_boundaries_and_wrap() {
        // 0° — Ашвини, пада 1, Овен.
        let p = nakshatra_position(longitude(0.0));
        assert_eq!(p.nakshatra(), Nakshatra::Ashvini);
        assert_eq!(p.pada(), 1);
        assert_eq!(p.pada_sign(), Sign::Aries);
        assert_eq!(p.lord(), NakshatraLord::Ketu);

        // 13°20′ — Бхарани, пада 1, Лев.
        let p = nakshatra_position(longitude(dms(13, 20, 0.0)));
        assert_eq!(p.nakshatra(), Nakshatra::Bharani);
        assert_eq!(p.pada(), 1);
        assert_eq!(p.pada_sign(), Sign::Leo);
        assert_eq!(p.lord(), NakshatraLord::Venus);

        // 26°40′ — Криттика, пада 1, Стрелец.
        let p = nakshatra_position(longitude(dms(26, 40, 0.0)));
        assert_eq!(p.nakshatra(), Nakshatra::Krittika);
        assert_eq!(p.pada(), 1);
        assert_eq!(p.pada_sign(), Sign::Sagittarius);
        assert_eq!(p.lord(), NakshatraLord::Sun);

        // 29°59′59.999″ — всё ещё Криттика, пада 1 (знак Стрелец): до
        // границы пады 2 (30°00′) остаётся 0.001″.
        let p = nakshatra_position(longitude(dms(29, 59, 59.999)));
        assert_eq!(p.nakshatra(), Nakshatra::Krittika);
        assert_eq!(p.pada(), 1);
        assert_eq!(p.pada_sign(), Sign::Sagittarius);
        assert!((p.fraction() - 0.25).abs() < 1e-7);

        // 359.999° — Ревати, пада 4, Рыбы.
        let p = nakshatra_position(longitude(359.999));
        assert_eq!(p.nakshatra(), Nakshatra::Revati);
        assert_eq!(p.pada(), 4);
        assert_eq!(p.pada_sign(), Sign::Pisces);
        assert_eq!(p.lord(), NakshatraLord::Mercury);

        // 360° нормализуется в 0° -> Ашвини, пада 1.
        let normalized = longitude(360.0);
        assert_eq!(normalized.degrees(), 0.0);
        let p = nakshatra_position(normalized);
        assert_eq!(p.nakshatra(), Nakshatra::Ashvini);
        assert_eq!(p.pada(), 1);
        assert_eq!(p.fraction(), 0.0);
        assert_eq!(p.remaining_fraction(), 1.0);
        assert_eq!(p.degrees_into_nakshatra(), 0.0);
    }

    #[test]
    fn all_108_padas_cover_zodiac_continuously() {
        let mut previous_absolute_pada = None;
        for pada in 0_u32..108 {
            let midpoint = (f64::from(pada) + 0.5) * PADA_SPAN_DEGREES;
            let p = nakshatra_position(longitude(midpoint));
            let absolute_pada = u32::from(p.nakshatra().index()) * 4 + u32::from(p.pada_index());
            assert_eq!(absolute_pada, pada);
            assert_eq!(
                p.pada_sign(),
                SIGN_ORDER[(pada % 12) as usize],
                "pada {pada} sign"
            );
            if let Some(previous) = previous_absolute_pada {
                assert_eq!(absolute_pada, previous + 1);
            }
            previous_absolute_pada = Some(absolute_pada);

            // Границы пады: начало принадлежит этой паде, конец — следующей
            // (кроме конца 108-й пады, замыкающегося на 0°).
            let start = f64::from(pada) * PADA_SPAN_DEGREES;
            let start_position = nakshatra_position(longitude(start));
            assert_eq!(
                u32::from(start_position.nakshatra().index()) * 4
                    + u32::from(start_position.pada_index()),
                pada,
                "start boundary of pada {pada}"
            );
            let end = f64::from(pada + 1) * PADA_SPAN_DEGREES;
            let end_position = nakshatra_position(longitude(end));
            assert_eq!(
                u32::from(end_position.nakshatra().index()) * 4
                    + u32::from(end_position.pada_index()),
                (pada + 1) % 108,
                "end boundary of pada {pada}"
            );
        }
    }

    #[test]
    fn fraction_and_remaining_are_consistent_inside_nakshatra() {
        for step in 0..1000 {
            let degrees = f64::from(step) * 0.359;
            let p = nakshatra_position(longitude(degrees));
            assert!((0.0..1.0).contains(&p.fraction()));
            assert!((0.0..=1.0).contains(&p.remaining_fraction()));
            assert!((p.fraction() + p.remaining_fraction() - 1.0).abs() < 1e-12);
            let expected_fraction = p.degrees_into_nakshatra() / NAKSHATRA_SPAN_DEGREES;
            assert!((p.fraction() - expected_fraction).abs() < 1e-12);
            assert!(
                (p.degrees_into_nakshatra() / PADA_SPAN_DEGREES).floor()
                    == f64::from(p.pada_index())
            );
        }
    }
}

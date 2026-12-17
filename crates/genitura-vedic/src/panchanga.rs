//! Панчанга: титхи, пакша, накшатра, йога, карана и вар-день
//! (`docs/conventions/vedic.md` §1, §3.3).
//!
//! Панчанга вычисляется по сидерическим долготам Солнца и Луны D-1:
//!
//! * **титхи** = `floor(norm(moon − sun) / 12°) + 1` (`1..=30`), пакша:
//!   титхи `1..=15` — [`Paksha::Shukla`], `16..=30` — [`Paksha::Krishna`];
//! * **йога** = `floor(norm(sun + moon) / (13°20′)) + 1` (`1..=27`);
//! * **карана** = `floor(norm(moon − sun) / 6°) + 1` (`1..=60`); карана 1 —
//!   [`Karana::Kimstughna`], караны `2..=57` — семь подвижных каран
//!   (`Bava, Balava, Kaulava, Taitila, Gara, Vanija, Vishti`) по кругу,
//!   `58` — [`Karana::Shakuni`], `59` — [`Karana::Chatushpada`],
//!   `60` — [`Karana::Naga`];
//! * **накшатра** — 27-накшатровая схема по долготе Луны ([`NakshatraPosition`]).
//!
//! # Границы и округление
//!
//! Интервалы полуоткрытые: `0..12°` — титхи 1, `12..24°` — титхи 2 и т. д.
//! Используется `floor`, а не `round`; допуск `1e-12` снимает шум `f64` на
//! точных границах (значение в пределах допуска ниже границы относится к
//! следующей единице). Разности и суммы нормализуются в `[0, 360)`.
//!
//! # Вар-день
//!
//! Классический вар-день начинается с восхода (`vedic.md` §3.3), а
//! [`VedicChart`] не содержит восхода/заката. Поэтому по умолчанию
//! [`Panchanga::vara`] равен `None`: гражданскую дату нельзя молча
//! подставлять вместо вар-дня от восхода. Явный вар-день задаётся через
//! [`PanchangaOptions::with_vara`] / [`panchanga_with_vara`] (например, из
//! результата [`crate::upagraha`]); чистая функция
//! [`panchanga_from_longitudes_with_vara`] также принимает его явно.

use std::fmt;

use genitura_core::{Body, ChartPoint, EclipticLongitude, Error, InputError};

use crate::chart::VedicChart;
use crate::nakshatra::{NakshatraPosition, nakshatra_position};
use crate::upagraha::Vara;

/// Допуск снятия шума `f64` на точных границах титхи/йог/каран.
const BOUNDARY_TOLERANCE: f64 = 1e-12;

/// Пакша (половина лунного месяца).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Paksha {
    /// Светлая половина (титхи 1–15, от новолуния к полнолунию).
    Shukla,
    /// Тёмная половина (титхи 16–30, от полнолуния к новолунию).
    Krishna,
}

impl Paksha {
    /// Обе пакши в каноническом порядке `[Shukla, Krishna]`.
    pub const ALL: [Paksha; 2] = [Self::Shukla, Self::Krishna];

    /// Каноническое имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Shukla => "Shukla",
            Self::Krishna => "Krishna",
        }
    }
}

impl fmt::Display for Paksha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

const TITHI_NAMES: [&str; 15] = [
    "Pratipada",
    "Dwitiya",
    "Tritiya",
    "Chaturthi",
    "Panchami",
    "Shashthi",
    "Saptami",
    "Ashtami",
    "Navami",
    "Dashami",
    "Ekadashi",
    "Dwadashi",
    "Trayodashi",
    "Chaturdashi",
    "Purnima",
];

/// Титхи лунного месяца: индекс `1..=30` (1 — Шукла Пратипада, 15 —
/// Пурнима, 16 — Кришна Пратипада, 30 — Амавасья).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8", into = "u8"))]
pub struct Tithi {
    index: u8,
}

impl Tithi {
    /// Титхи по индексу `1..=30`; `0` и `> 30` — `None`.
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        if (1..=30).contains(&index) {
            Some(Self { index })
        } else {
            None
        }
    }

    /// Индекс титхи `1..=30`.
    #[must_use]
    pub fn index(self) -> u8 {
        self.index
    }

    /// Синоним [`Self::index`].
    #[must_use]
    pub fn number(self) -> u8 {
        self.index
    }

    /// Номер титхи внутри пакши `1..=15`.
    #[must_use]
    pub fn paksha_index(self) -> u8 {
        if self.index <= 15 {
            self.index
        } else {
            self.index - 15
        }
    }

    /// Пакша титхи.
    #[must_use]
    pub fn paksha(self) -> Paksha {
        if self.index <= 15 {
            Paksha::Shukla
        } else {
            Paksha::Krishna
        }
    }

    /// Короткое имя титхи внутри пакши (`"Pratipada"`, …, `"Purnima"` /
    /// `"Amavasya"`).
    #[must_use]
    pub fn name(self) -> &'static str {
        let slot = usize::from(self.paksha_index() - 1);
        if self.index == 30 {
            "Amavasya"
        } else {
            TITHI_NAMES[slot]
        }
    }

    /// Полное имя с пакшей: `"Shukla Pratipada"`, `"Purnima"`,
    /// `"Krishna Pratipada"`, `"Amavasya"`.
    #[must_use]
    pub fn full_name(self) -> String {
        match self.index {
            15 => "Purnima".to_owned(),
            30 => "Amavasya".to_owned(),
            _ => format!("{} {}", self.paksha().name(), self.name()),
        }
    }

    /// Пурнима (15-й титхи Шукла-пакши).
    #[must_use]
    pub fn is_purnima(self) -> bool {
        self.index == 15
    }

    /// Амавасья (30-й титхи Кришна-пакши).
    #[must_use]
    pub fn is_amavasya(self) -> bool {
        self.index == 30
    }
}

impl fmt::Display for Tithi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.full_name())
    }
}

impl From<Tithi> for u8 {
    fn from(tithi: Tithi) -> Self {
        tithi.index
    }
}

impl TryFrom<u8> for Tithi {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_index(value).ok_or(Error::Input(InputError::InvalidValue {
            field: "tithi",
            message: "tithi index must be in 1..=30",
        }))
    }
}

/// Одна из 27 йог (сумма долгот Солнца и Луны).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Yoga {
    /// Вишкумбха.
    Vishkumbha,
    /// Прити.
    Priti,
    /// Аюшман.
    Ayushman,
    /// Саубхагья.
    Saubhagya,
    /// Шобхана.
    Shobhana,
    /// Атиганда.
    Atiganda,
    /// Сукарман.
    Sukarman,
    /// Дхрити.
    Dhriti,
    /// Шула.
    Shula,
    /// Ганда.
    Ganda,
    /// Вриддхи.
    Vriddhi,
    /// Дхрува.
    Dhruva,
    /// Вьягхата.
    Vyaghata,
    /// Харшана.
    Harshana,
    /// Ваджра.
    Vajra,
    /// Сиддхи.
    Siddhi,
    /// Вьятипата.
    Vyatipata,
    /// Варияна.
    Variyana,
    /// Паригха.
    Parigha,
    /// Шива.
    Shiva,
    /// Сиддха.
    Siddha,
    /// Садхья.
    Sadhya,
    /// Шубха.
    Shubha,
    /// Шукла.
    Shukla,
    /// Брахма.
    Brahma,
    /// Индра.
    Indra,
    /// Вайдхрити.
    Vaidhriti,
}

impl Yoga {
    /// Все 27 йог в классическом порядке.
    pub const ALL: [Yoga; 27] = [
        Self::Vishkumbha,
        Self::Priti,
        Self::Ayushman,
        Self::Saubhagya,
        Self::Shobhana,
        Self::Atiganda,
        Self::Sukarman,
        Self::Dhriti,
        Self::Shula,
        Self::Ganda,
        Self::Vriddhi,
        Self::Dhruva,
        Self::Vyaghata,
        Self::Harshana,
        Self::Vajra,
        Self::Siddhi,
        Self::Vyatipata,
        Self::Variyana,
        Self::Parigha,
        Self::Shiva,
        Self::Siddha,
        Self::Sadhya,
        Self::Shubha,
        Self::Shukla,
        Self::Brahma,
        Self::Indra,
        Self::Vaidhriti,
    ];

    /// Индекс `0..27` (Вишкумбха = 0).
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Vishkumbha => 0,
            Self::Priti => 1,
            Self::Ayushman => 2,
            Self::Saubhagya => 3,
            Self::Shobhana => 4,
            Self::Atiganda => 5,
            Self::Sukarman => 6,
            Self::Dhriti => 7,
            Self::Shula => 8,
            Self::Ganda => 9,
            Self::Vriddhi => 10,
            Self::Dhruva => 11,
            Self::Vyaghata => 12,
            Self::Harshana => 13,
            Self::Vajra => 14,
            Self::Siddhi => 15,
            Self::Vyatipata => 16,
            Self::Variyana => 17,
            Self::Parigha => 18,
            Self::Shiva => 19,
            Self::Siddha => 20,
            Self::Sadhya => 21,
            Self::Shubha => 22,
            Self::Shukla => 23,
            Self::Brahma => 24,
            Self::Indra => 25,
            Self::Vaidhriti => 26,
        }
    }

    /// Номер йоги `1..=27` (Вишкумбха = 1).
    #[must_use]
    pub fn number(self) -> u8 {
        self.index() + 1
    }

    /// Йога по индексу `0..27`.
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// Йога по номеру `1..=27`.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        number.checked_sub(1).and_then(Self::from_index)
    }

    /// Каноническое имя йоги.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Vishkumbha => "Vishkumbha",
            Self::Priti => "Priti",
            Self::Ayushman => "Ayushman",
            Self::Saubhagya => "Saubhagya",
            Self::Shobhana => "Shobhana",
            Self::Atiganda => "Atiganda",
            Self::Sukarman => "Sukarman",
            Self::Dhriti => "Dhriti",
            Self::Shula => "Shula",
            Self::Ganda => "Ganda",
            Self::Vriddhi => "Vriddhi",
            Self::Dhruva => "Dhruva",
            Self::Vyaghata => "Vyaghata",
            Self::Harshana => "Harshana",
            Self::Vajra => "Vajra",
            Self::Siddhi => "Siddhi",
            Self::Vyatipata => "Vyatipata",
            Self::Variyana => "Variyana",
            Self::Parigha => "Parigha",
            Self::Shiva => "Shiva",
            Self::Siddha => "Siddha",
            Self::Sadhya => "Sadhya",
            Self::Shubha => "Shubha",
            Self::Shukla => "Shukla",
            Self::Brahma => "Brahma",
            Self::Indra => "Indra",
            Self::Vaidhriti => "Vaidhriti",
        }
    }
}

impl fmt::Display for Yoga {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Карана (половина титхи): 7 подвижных и 4 фиксированных названия.
///
/// В 60 каранах лунного месяца [`Karana::Kimstughna`] встречается один раз
/// (карана 1), семь подвижных — по кругу в каранах `2..=57`, затем три
/// фиксированных: карана 58 — [`Karana::Shakuni`], 59 — [`Karana::Chatushpada`],
/// 60 — [`Karana::Naga`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Karana {
    /// Кимстугхна (фиксированная, карана 1).
    Kimstughna,
    /// Бава (подвижная).
    Bava,
    /// Балава (подвижная).
    Balava,
    /// Каулава (подвижная).
    Kaulava,
    /// Тайтила (подвижная).
    Taitila,
    /// Гара (подвижная).
    Gara,
    /// Ваниджа (подвижная).
    Vanija,
    /// Вишти (подвижная, «Бхадра»).
    Vishti,
    /// Шакуни (фиксированная, карана 58).
    Shakuni,
    /// Чатушпада (фиксированная, карана 59).
    Chatushpada,
    /// Нага (фиксированная, карана 60).
    Naga,
}

impl Karana {
    /// Семь подвижных каран в порядке цикла.
    pub const MOVABLE: [Karana; 7] = [
        Self::Bava,
        Self::Balava,
        Self::Kaulava,
        Self::Taitila,
        Self::Gara,
        Self::Vanija,
        Self::Vishti,
    ];

    /// Четыре фиксированные караны.
    pub const FIXED: [Karana; 4] = [
        Self::Kimstughna,
        Self::Shakuni,
        Self::Chatushpada,
        Self::Naga,
    ];

    /// Все 11 названий каран.
    pub const ALL: [Karana; 11] = [
        Self::Kimstughna,
        Self::Bava,
        Self::Balava,
        Self::Kaulava,
        Self::Taitila,
        Self::Gara,
        Self::Vanija,
        Self::Vishti,
        Self::Shakuni,
        Self::Chatushpada,
        Self::Naga,
    ];

    /// Индекс названия `0..11` в [`Self::ALL`].
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Kimstughna => 0,
            Self::Bava => 1,
            Self::Balava => 2,
            Self::Kaulava => 3,
            Self::Taitila => 4,
            Self::Gara => 5,
            Self::Vanija => 6,
            Self::Vishti => 7,
            Self::Shakuni => 8,
            Self::Chatushpada => 9,
            Self::Naga => 10,
        }
    }

    /// Название караны по индексу `0..11`.
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// Карана по номеру караны в месяце `1..=60`.
    ///
    /// 1 — Кимстугхна; 2..=57 — подвижные `(number - 2) mod 7`; 58 — Шакуни;
    /// 59 — Чатушпада; 60 — Нага.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        match number {
            1 => Some(Self::Kimstughna),
            2..=57 => Some(Self::MOVABLE[usize::from((number - 2) % 7)]),
            58 => Some(Self::Shakuni),
            59 => Some(Self::Chatushpada),
            60 => Some(Self::Naga),
            _ => None,
        }
    }

    /// Каноническое имя караны.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Kimstughna => "Kimstughna",
            Self::Bava => "Bava",
            Self::Balava => "Balava",
            Self::Kaulava => "Kaulava",
            Self::Taitila => "Taitila",
            Self::Gara => "Gara",
            Self::Vanija => "Vanija",
            Self::Vishti => "Vishti",
            Self::Shakuni => "Shakuni",
            Self::Chatushpada => "Chatushpada",
            Self::Naga => "Naga",
        }
    }

    /// Подвижная ли карана (одна из семи `Bava..Vishti`).
    #[must_use]
    pub fn is_movable(self) -> bool {
        matches!(
            self,
            Self::Bava
                | Self::Balava
                | Self::Kaulava
                | Self::Taitila
                | Self::Gara
                | Self::Vanija
                | Self::Vishti
        )
    }

    /// Фиксированная ли карана (`Kimstughna`, `Shakuni`, `Chatushpada`,
    /// `Naga`).
    #[must_use]
    pub fn is_fixed(self) -> bool {
        !self.is_movable()
    }
}

impl fmt::Display for Karana {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Опции панчанги.
///
/// Поля приватные; используйте [`Default`] / [`PanchangaOptions::new`] и
/// `with_*`-сеттеры. По умолчанию `vara = None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PanchangaOptions {
    vara: Option<Vara>,
}

impl PanchangaOptions {
    /// Опции по умолчанию: вар-день не задан (`None`).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Явно заданный вар-день.
    #[must_use]
    pub fn vara(self) -> Option<Vara> {
        self.vara
    }

    /// Задаёт явный вар-день (или сбрасывает в `None`).
    #[must_use]
    pub fn with_vara(mut self, vara: Option<Vara>) -> Self {
        self.vara = vara;
        self
    }
}

/// Панчанга на момент карты.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "PanchangaRaw", into = "PanchangaRaw")
)]
pub struct Panchanga {
    tithi: Tithi,
    paksha: Paksha,
    nakshatra: NakshatraPosition,
    yoga: Yoga,
    karana: Karana,
    karana_number: u8,
    vara: Option<Vara>,
    tithi_elapsed_fraction: f64,
    yoga_elapsed_fraction: f64,
    karana_elapsed_fraction: f64,
}

impl Panchanga {
    /// Титхи (`1..=30`).
    #[must_use]
    pub fn tithi(&self) -> Tithi {
        self.tithi
    }

    /// Пакша (выводится из титхи).
    #[must_use]
    pub fn paksha(&self) -> Paksha {
        self.paksha
    }

    /// Накшатра Луны в 27-накшатровой схеме.
    #[must_use]
    pub fn nakshatra(&self) -> NakshatraPosition {
        self.nakshatra
    }

    /// Йога (`1..=27`).
    #[must_use]
    pub fn yoga(&self) -> Yoga {
        self.yoga
    }

    /// Название караны.
    #[must_use]
    pub fn karana(&self) -> Karana {
        self.karana
    }

    /// Номер караны в месяце `1..=60`.
    #[must_use]
    pub fn karana_number(&self) -> u8 {
        self.karana_number
    }

    /// Явно заданный вар-день (по умолчанию `None`).
    #[must_use]
    pub fn vara(&self) -> Option<Vara> {
        self.vara
    }

    /// Пройденная доля титхи `[0, 1)`.
    #[must_use]
    pub fn tithi_elapsed_fraction(&self) -> f64 {
        self.tithi_elapsed_fraction
    }

    /// Синоним [`Self::tithi_elapsed_fraction`].
    #[must_use]
    pub fn tithi_fraction(&self) -> f64 {
        self.tithi_elapsed_fraction
    }

    /// Пройденная доля йоги `[0, 1)`.
    #[must_use]
    pub fn yoga_elapsed_fraction(&self) -> f64 {
        self.yoga_elapsed_fraction
    }

    /// Синоним [`Self::yoga_elapsed_fraction`].
    #[must_use]
    pub fn yoga_fraction(&self) -> f64 {
        self.yoga_elapsed_fraction
    }

    /// Пройденная доля караны `[0, 1)`.
    #[must_use]
    pub fn karana_elapsed_fraction(&self) -> f64 {
        self.karana_elapsed_fraction
    }

    /// Синоним [`Self::karana_elapsed_fraction`].
    #[must_use]
    pub fn karana_fraction(&self) -> f64 {
        self.karana_elapsed_fraction
    }
}

fn normalize_angle(value: f64) -> f64 {
    let normalized = value.rem_euclid(360.0);
    if normalized >= 360.0 - BOUNDARY_TOLERANCE || normalized < BOUNDARY_TOLERANCE {
        0.0
    } else {
        normalized
    }
}

fn floor_with_boundary_tolerance(value: f64) -> f64 {
    let nearest = value.round();
    if (value - nearest).abs() < BOUNDARY_TOLERANCE {
        nearest
    } else {
        value.floor()
    }
}

/// Делит угол `[0, 360)` на `count` равных интервалов; возвращает
/// 0-базовый индекс и пройденную долю внутри интервала.
fn division(angle_degrees: f64, span_degrees: f64, count: u8) -> (u8, f64) {
    let raw = angle_degrees / span_degrees;
    let floored = floor_with_boundary_tolerance(raw);
    let index = (floored as i64).clamp(0, i64::from(count) - 1) as u8;
    let start = f64::from(index) * span_degrees;
    let offset = (angle_degrees - start).clamp(0.0, span_degrees);
    let fraction = (offset / span_degrees).clamp(0.0, 1.0);
    (index, fraction)
}

/// Панчанга по сидерическим долготам Солнца и Луны без вар-дня
/// (`vara = None`).
#[must_use]
pub fn panchanga_from_longitudes(sun: EclipticLongitude, moon: EclipticLongitude) -> Panchanga {
    panchanga_from_longitudes_with_vara(sun, moon, None)
}

/// Панчанга по сидерическим долготам Солнца и Луны с явным вар-днём.
#[must_use]
pub fn panchanga_from_longitudes_with_vara(
    sun: EclipticLongitude,
    moon: EclipticLongitude,
    vara: Option<Vara>,
) -> Panchanga {
    let difference = normalize_angle(moon.degrees() - sun.degrees());
    let sum = normalize_angle(sun.degrees() + moon.degrees());

    let (tithi_index, tithi_fraction) = division(difference, 12.0, 30);
    let tithi = Tithi::from_index(tithi_index + 1).expect("tithi index is in 1..=30");
    let paksha = tithi.paksha();

    let (yoga_index, yoga_fraction) = division(sum, 360.0 / 27.0, 27);
    let yoga = Yoga::from_index(yoga_index).expect("yoga index is in 0..27");

    let (karana_index, karana_fraction) = division(difference, 6.0, 60);
    let karana_number = karana_index + 1;
    let karana = Karana::from_number(karana_number).expect("karana number is in 1..=60");

    Panchanga {
        tithi,
        paksha,
        nakshatra: nakshatra_position(moon),
        yoga,
        karana,
        karana_number,
        vara,
        tithi_elapsed_fraction: tithi_fraction,
        yoga_elapsed_fraction: yoga_fraction,
        karana_elapsed_fraction: karana_fraction,
    }
}

fn chart_longitude(
    chart: &VedicChart,
    body: Body,
    field: &'static str,
    message: &'static str,
) -> Result<EclipticLongitude, Error> {
    chart
        .point(ChartPoint::Body(body))
        .map(|point| point.longitude())
        .ok_or(Error::Input(InputError::InvalidValue { field, message }))
}

/// Панчанга по сидерической D-1 карте с опциями.
///
/// # Ошибки
///
/// * [`Error::Input`] с полем `sun` — в карте нет Солнца.
/// * [`Error::Input`] с полем `moon` — в карте нет Луны.
pub fn panchanga_with_options(
    chart: &VedicChart,
    options: &PanchangaOptions,
) -> Result<Panchanga, Error> {
    let sun = chart_longitude(
        chart,
        Body::Sun,
        "sun",
        "Sun position is required for panchanga",
    )?;
    let moon = chart_longitude(
        chart,
        Body::Moon,
        "moon",
        "Moon position is required for panchanga",
    )?;
    Ok(panchanga_from_longitudes_with_vara(sun, moon, options.vara))
}

/// Панчанга по сидерической D-1 карте с настройками по умолчанию
/// (`vara = None`).
///
/// # Ошибки
///
/// См. [`panchanga_with_options`].
pub fn panchanga(chart: &VedicChart) -> Result<Panchanga, Error> {
    panchanga_with_options(chart, &PanchangaOptions::default())
}

/// Панчанга по карте с явным вар-днём.
///
/// # Ошибки
///
/// См. [`panchanga_with_options`].
pub fn panchanga_with_vara(chart: &VedicChart, vara: Option<Vara>) -> Result<Panchanga, Error> {
    panchanga_with_options(chart, &PanchangaOptions::new().with_vara(vara))
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PanchangaRaw {
    tithi: Tithi,
    paksha: Paksha,
    nakshatra: NakshatraPosition,
    yoga: Yoga,
    karana: Karana,
    karana_number: u8,
    vara: Option<Vara>,
    tithi_elapsed_fraction: f64,
    yoga_elapsed_fraction: f64,
    karana_elapsed_fraction: f64,
}

#[cfg(feature = "serde")]
fn invalid_panchanga(message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue {
        field: "panchanga",
        message,
    })
}

#[cfg(feature = "serde")]
impl From<Panchanga> for PanchangaRaw {
    fn from(value: Panchanga) -> Self {
        Self {
            tithi: value.tithi,
            paksha: value.paksha,
            nakshatra: value.nakshatra,
            yoga: value.yoga,
            karana: value.karana,
            karana_number: value.karana_number,
            vara: value.vara,
            tithi_elapsed_fraction: value.tithi_elapsed_fraction,
            yoga_elapsed_fraction: value.yoga_elapsed_fraction,
            karana_elapsed_fraction: value.karana_elapsed_fraction,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<PanchangaRaw> for Panchanga {
    type Error = Error;

    fn try_from(raw: PanchangaRaw) -> Result<Self, Self::Error> {
        if raw.paksha != raw.tithi.paksha() {
            return Err(invalid_panchanga("paksha does not match tithi"));
        }
        if raw.nakshatra.scheme() != crate::nakshatra::NakshatraScheme::Nakshatra27 {
            return Err(invalid_panchanga(
                "panchanga nakshatra must use the 27-nakshatra scheme",
            ));
        }
        if !(1..=60).contains(&raw.karana_number)
            || Karana::from_number(raw.karana_number) != Some(raw.karana)
        {
            return Err(invalid_panchanga("karana does not match karana_number"));
        }
        for fraction in [
            raw.tithi_elapsed_fraction,
            raw.yoga_elapsed_fraction,
            raw.karana_elapsed_fraction,
        ] {
            if !fraction.is_finite() || !(0.0..1.0).contains(&fraction) {
                return Err(invalid_panchanga(
                    "elapsed fraction must be finite and in [0, 1)",
                ));
            }
        }
        Ok(Panchanga {
            tithi: raw.tithi,
            paksha: raw.paksha,
            nakshatra: raw.nakshatra,
            yoga: raw.yoga,
            karana: raw.karana,
            karana_number: raw.karana_number,
            vara: raw.vara,
            tithi_elapsed_fraction: if raw.tithi_elapsed_fraction == 0.0 {
                0.0
            } else {
                raw.tithi_elapsed_fraction
            },
            yoga_elapsed_fraction: if raw.yoga_elapsed_fraction == 0.0 {
                0.0
            } else {
                raw.yoga_elapsed_fraction
            },
            karana_elapsed_fraction: if raw.karana_elapsed_fraction == 0.0 {
                0.0
            } else {
                raw.karana_elapsed_fraction
            },
        })
    }
}

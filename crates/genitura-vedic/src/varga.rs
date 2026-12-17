//! Шодашаварга (16 варг), `docs/conventions/vedic.md` §5.
//!
//! Реализован стандарт Парашары по таблице 5.2 с явными опциями для
//! неоднозначных варг:
//!
//! * **D2 (Hora)** — по умолчанию [`HoraScheme::ParasharaTwoSigns`]:
//!   в нечётном знаке `0–15° → Leo`, `15–30° → Cancer`; в чётном наоборот.
//!   Дополнительно доступны [`HoraScheme::ParivrittiDvaya`] и
//!   [`HoraScheme::Kashinatha`].
//! * **D30 (Trimsamsa)** — неравные части `[0,5)`, `[5,10)`, `[10,18)`,
//!   `[18,25)`, `[25,30)` по таблице §5.4.
//! * **D60 (Shashtiamsa)** — по умолчанию [`ShashtiamsaScheme::OwnSignForward`]:
//!   `target = (s + k) mod 12`. Доступны [`ShashtiamsaScheme::FromAries`] и
//!   [`ShashtiamsaScheme::EvenReverse`].
//! * Остальные варги — стандартные формулы таблицы 5.2.
//!
//! «Долгота в варге» (`varga_position`, `varga_longitude`) считается по
//! соглашению §5.7: `q =` доля внутри части, `varga_deg = q * 30°`,
//! `varga_longitude = знак_варги * 30° + varga_deg`. Для D30 это линейное
//! растяжение сегмента на 30° (стандартное соглашение; альтернативные режимы
//! `D30DegreeMap`/reverse-even в v0.2-A не реализованы и могут быть добавлены
//! как новые варианты `#[non_exhaustive]` перечислений без ломки API).

use genitura_core::{EclipticLongitude, Sign};
#[cfg(feature = "serde")]
use genitura_core::{Error, InputError};

use crate::sign_from_index;

/// Одна из 16 варг шодашаварги.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Varga {
    /// D1 — раси (сама карта).
    D1Rasi,
    /// D2 — хора.
    D2Hora,
    /// D3 — дреккана.
    D3Drekkana,
    /// D4 — чатуртхамша.
    D4Chaturthamsa,
    /// D7 — саптамша.
    D7Saptamsa,
    /// D9 — навамша.
    D9Navamsa,
    /// D10 — дашамша.
    D10Dasamsa,
    /// D12 — двадашамша.
    D12Dwadasamsa,
    /// D16 — шодашамша.
    D16Shodasamsa,
    /// D20 — вимшамша.
    D20Vimsamsa,
    /// D24 — чатурвимшамша (сиддхамша).
    D24Chaturvimsamsa,
    /// D27 — бхамша / накшатрамша.
    D27Bhamsa,
    /// D30 — тримшамша.
    D30Trimsamsa,
    /// D40 — кхаведамша.
    D40Khavedamsa,
    /// D45 — акшаведамша.
    D45Akshavedamsa,
    /// D60 — шаштиамша.
    D60Shashtiamsa,
}

impl Varga {
    /// Псевдоним [`Varga::D1Rasi`] (короткое имя из `vedic.md` §5.8).
    pub const D1: Varga = Self::D1Rasi;
    /// Псевдоним [`Varga::D2Hora`].
    pub const D2: Varga = Self::D2Hora;
    /// Псевдоним [`Varga::D3Drekkana`].
    pub const D3: Varga = Self::D3Drekkana;
    /// Псевдоним [`Varga::D4Chaturthamsa`].
    pub const D4: Varga = Self::D4Chaturthamsa;
    /// Псевдоним [`Varga::D7Saptamsa`].
    pub const D7: Varga = Self::D7Saptamsa;
    /// Псевдоним [`Varga::D9Navamsa`].
    pub const D9: Varga = Self::D9Navamsa;
    /// Псевдоним [`Varga::D10Dasamsa`].
    pub const D10: Varga = Self::D10Dasamsa;
    /// Псевдоним [`Varga::D12Dwadasamsa`].
    pub const D12: Varga = Self::D12Dwadasamsa;
    /// Псевдоним [`Varga::D16Shodasamsa`].
    pub const D16: Varga = Self::D16Shodasamsa;
    /// Псевдоним [`Varga::D20Vimsamsa`].
    pub const D20: Varga = Self::D20Vimsamsa;
    /// Псевдоним [`Varga::D24Chaturvimsamsa`].
    pub const D24: Varga = Self::D24Chaturvimsamsa;
    /// Псевдоним [`Varga::D27Bhamsa`].
    pub const D27: Varga = Self::D27Bhamsa;
    /// Псевдоним [`Varga::D30Trimsamsa`].
    pub const D30: Varga = Self::D30Trimsamsa;
    /// Псевдоним [`Varga::D40Khavedamsa`].
    pub const D40: Varga = Self::D40Khavedamsa;
    /// Псевдоним [`Varga::D45Akshavedamsa`].
    pub const D45: Varga = Self::D45Akshavedamsa;
    /// Псевдоним [`Varga::D60Shashtiamsa`].
    pub const D60: Varga = Self::D60Shashtiamsa;

    /// Все 16 варг в порядке D1..D60.
    pub const ALL: [Varga; 16] = [
        Self::D1Rasi,
        Self::D2Hora,
        Self::D3Drekkana,
        Self::D4Chaturthamsa,
        Self::D7Saptamsa,
        Self::D9Navamsa,
        Self::D10Dasamsa,
        Self::D12Dwadasamsa,
        Self::D16Shodasamsa,
        Self::D20Vimsamsa,
        Self::D24Chaturvimsamsa,
        Self::D27Bhamsa,
        Self::D30Trimsamsa,
        Self::D40Khavedamsa,
        Self::D45Akshavedamsa,
        Self::D60Shashtiamsa,
    ];

    /// Индекс варги `0..16` в [`Self::ALL`] (D1 = 0).
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::D1Rasi => 0,
            Self::D2Hora => 1,
            Self::D3Drekkana => 2,
            Self::D4Chaturthamsa => 3,
            Self::D7Saptamsa => 4,
            Self::D9Navamsa => 5,
            Self::D10Dasamsa => 6,
            Self::D12Dwadasamsa => 7,
            Self::D16Shodasamsa => 8,
            Self::D20Vimsamsa => 9,
            Self::D24Chaturvimsamsa => 10,
            Self::D27Bhamsa => 11,
            Self::D30Trimsamsa => 12,
            Self::D40Khavedamsa => 13,
            Self::D45Akshavedamsa => 14,
            Self::D60Shashtiamsa => 15,
        }
    }

    /// Номер варги `1..=60` (например, D9 → 9).
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Self::D1Rasi => 1,
            Self::D2Hora => 2,
            Self::D3Drekkana => 3,
            Self::D4Chaturthamsa => 4,
            Self::D7Saptamsa => 7,
            Self::D9Navamsa => 9,
            Self::D10Dasamsa => 10,
            Self::D12Dwadasamsa => 12,
            Self::D16Shodasamsa => 16,
            Self::D20Vimsamsa => 20,
            Self::D24Chaturvimsamsa => 24,
            Self::D27Bhamsa => 27,
            Self::D30Trimsamsa => 30,
            Self::D40Khavedamsa => 40,
            Self::D45Akshavedamsa => 45,
            Self::D60Shashtiamsa => 60,
        }
    }

    /// Индекс `0..16` в [`Self::ALL`].
    #[must_use]
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    /// Каноническое имя (например, `"D9"`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::D1Rasi => "D1",
            Self::D2Hora => "D2",
            Self::D3Drekkana => "D3",
            Self::D4Chaturthamsa => "D4",
            Self::D7Saptamsa => "D7",
            Self::D9Navamsa => "D9",
            Self::D10Dasamsa => "D10",
            Self::D12Dwadasamsa => "D12",
            Self::D16Shodasamsa => "D16",
            Self::D20Vimsamsa => "D20",
            Self::D24Chaturvimsamsa => "D24",
            Self::D27Bhamsa => "D27",
            Self::D30Trimsamsa => "D30",
            Self::D40Khavedamsa => "D40",
            Self::D45Akshavedamsa => "D45",
            Self::D60Shashtiamsa => "D60",
        }
    }
}

impl From<Varga> for u8 {
    fn from(varga: Varga) -> Self {
        varga.number()
    }
}

/// Схема D2 (Hora).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HoraScheme {
    /// Стандарт Парашары: только Лев (Солнечная хора) и Рак (Лунная хора).
    #[default]
    ParasharaTwoSigns,
    /// Двухцикловая (циклическая) хора: `target = (2s + k) mod 12`.
    ParivrittiDvaya,
    /// Кашинатха-хора: Солнечная хора → «дневной» знак управителя
    /// исходного знака, Лунная → «ночной» знак (по списку из `vedic.md`
    /// §5.3; для Солнца/Луны — Лев/Рак соответственно).
    Kashinatha,
}

/// Схема D30 (Trimsamsa).
///
/// В v0.2-A реализована классическая неравная схема Парашары (§5.4);
/// перечисление `#[non_exhaustive]` для будущих вариантов (равное деление и
/// т. п.).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TrimsamsaScheme {
    /// Неравные части `5°/5°/8°/7°/5°` по таблице §5.4.
    #[default]
    ParasharaUnequal,
}

/// Схема D60 (Shashtiamsa).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ShashtiamsaScheme {
    /// Стандарт Парашары: `target = (s + k) mod 12` (вперёд от своего знака).
    #[default]
    OwnSignForward,
    /// Циклический отсчёт от Овна: `target = k mod 12`.
    FromAries,
    /// В нечётных знаках вперёд `(s + k) mod 12`, в чётных назад
    /// `(s − k) mod 12`.
    EvenReverse,
}

/// Режим вычисления «долготы в варге» (§5.7).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VargaLongitudeMode {
    /// Линейно вперёд внутри части: `varga_deg = q * 30°`
    /// (для D30 — растяжение сегмента на 30°).
    #[default]
    ProportionalForward,
}

/// Настройки варг (школьные варианты и режим долготы).
///
/// Все поля приватные; используйте [`Default`] и `with_*`-сеттеры.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VargaOptions {
    hora: HoraScheme,
    trimsamsa: TrimsamsaScheme,
    shashtiamsa: ShashtiamsaScheme,
    longitude_mode: VargaLongitudeMode,
}

impl Default for VargaOptions {
    fn default() -> Self {
        Self {
            hora: HoraScheme::ParasharaTwoSigns,
            trimsamsa: TrimsamsaScheme::ParasharaUnequal,
            shashtiamsa: ShashtiamsaScheme::OwnSignForward,
            longitude_mode: VargaLongitudeMode::ProportionalForward,
        }
    }
}

impl From<&VargaOptions> for VargaOptions {
    fn from(value: &VargaOptions) -> Self {
        *value
    }
}

impl VargaOptions {
    /// Настройки по умолчанию (стандарт Парашары).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Схема D2 (Hora).
    #[must_use]
    pub fn hora(self) -> HoraScheme {
        self.hora
    }

    /// Заменяет схему D2 (Hora).
    #[must_use]
    pub fn with_hora(mut self, scheme: HoraScheme) -> Self {
        self.hora = scheme;
        self
    }

    /// Схема D30 (Trimsamsa).
    #[must_use]
    pub fn trimsamsa(self) -> TrimsamsaScheme {
        self.trimsamsa
    }

    /// Заменяет схему D30 (Trimsamsa).
    #[must_use]
    pub fn with_trimsamsa(mut self, scheme: TrimsamsaScheme) -> Self {
        self.trimsamsa = scheme;
        self
    }

    /// Схема D60 (Shashtiamsa).
    #[must_use]
    pub fn shashtiamsa(self) -> ShashtiamsaScheme {
        self.shashtiamsa
    }

    /// Заменяет схему D60 (Shashtiamsa).
    #[must_use]
    pub fn with_shashtiamsa(mut self, scheme: ShashtiamsaScheme) -> Self {
        self.shashtiamsa = scheme;
        self
    }

    /// Режим вычисления долготы в варге.
    #[must_use]
    pub fn longitude_mode(self) -> VargaLongitudeMode {
        self.longitude_mode
    }

    /// Заменяет режим вычисления долготы в варге.
    #[must_use]
    pub fn with_longitude_mode(mut self, mode: VargaLongitudeMode) -> Self {
        self.longitude_mode = mode;
        self
    }
}

/// Синоним [`VargaOptions`] (имя из эскиза API `vedic.md` §5.8).
pub type VargaScheme = VargaOptions;

/// Положение точки в варге: знак, долгота внутри знака, часть и схема.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VargaPositionRaw", into = "VargaPositionRaw")
)]
pub struct VargaPosition {
    varga: Varga,
    sign: Sign,
    degree_in_sign: f64,
    longitude: EclipticLongitude,
    part_index: u8,
    part_fraction: f64,
    options: VargaOptions,
}

impl VargaPosition {
    /// Варга, к которой относится положение.
    #[must_use]
    pub fn varga(self) -> Varga {
        self.varga
    }

    /// Знак варги.
    #[must_use]
    pub fn sign(self) -> Sign {
        self.sign
    }

    /// Градус внутри знака варги `[0, 30)`.
    #[must_use]
    pub fn degree_in_sign(self) -> f64 {
        self.degree_in_sign
    }

    /// Долгота в варге `[0, 360)` (знак варги + градус внутри знака).
    #[must_use]
    pub fn longitude(self) -> EclipticLongitude {
        self.longitude
    }

    /// Номер части внутри знака D1 (`0..n`; для D30 `0..4`).
    #[must_use]
    pub fn part_index(self) -> u8 {
        self.part_index
    }

    /// Доля внутри части `[0, 1)`.
    #[must_use]
    pub fn part_fraction(self) -> f64 {
        self.part_fraction
    }

    /// Использованные настройки варг.
    #[must_use]
    pub fn options(self) -> VargaOptions {
        self.options
    }

    /// Синоним [`Self::options`] (имя из `vedic.md` §5.7).
    #[must_use]
    pub fn scheme(self) -> VargaOptions {
        self.options
    }
}

fn is_odd_sign(sign_index: u8) -> bool {
    // «Нечётный» в джйотише — мужской/положительный; Овен = 0.
    sign_index % 2 == 0
}

fn modality_index(sign_index: u8) -> u8 {
    // 0 — подвижный, 1 — фиксированный, 2 — двойственный.
    sign_index % 3
}

fn element_index(sign_index: u8) -> u8 {
    // 0 — огонь, 1 — земля, 2 — воздух, 3 — вода.
    sign_index % 4
}

fn mod12(value: u16) -> u8 {
    (value % 12) as u8
}

/// `k` и доля `q` внутри равной части знака.
fn equal_part(degree_in_sign: f64, parts: u8) -> (u8, f64) {
    const BOUNDARY_TOLERANCE: f64 = 1e-12;
    let part_size = 30.0 / f64::from(parts);
    let raw_index = degree_in_sign / part_size;
    let nearest = raw_index.round();
    let floored = if (raw_index - nearest).abs() < BOUNDARY_TOLERANCE {
        nearest
    } else {
        raw_index.floor()
    };
    let k = (floored as u8).min(parts - 1);
    let part_start = f64::from(k) * part_size;
    let raw = ((degree_in_sign - part_start) / part_size).clamp(0.0, 1.0);
    // Верхняя граница части принадлежит следующей части; страхуемся от
    // округления f64, чтобы q оставалась строго меньше 1.
    let q = if raw >= 1.0 { 1.0 - f64::EPSILON } else { raw };
    let q = if q == 0.0 { 0.0 } else { q };
    (k, q)
}

fn trimsamsa_part(degree_in_sign: f64) -> (u8, f64) {
    const BOUNDS: [f64; 6] = [0.0, 5.0, 10.0, 18.0, 25.0, 30.0];
    let k = if degree_in_sign < 5.0 {
        0
    } else if degree_in_sign < 10.0 {
        1
    } else if degree_in_sign < 18.0 {
        2
    } else if degree_in_sign < 25.0 {
        3
    } else {
        4
    };
    let start = BOUNDS[usize::from(k)];
    let end = BOUNDS[usize::from(k) + 1];
    let raw = ((degree_in_sign - start) / (end - start)).clamp(0.0, 1.0);
    let q = if raw >= 1.0 { 1.0 - f64::EPSILON } else { raw };
    let q = if q == 0.0 { 0.0 } else { q };
    (k, q)
}

fn hora_sign(source_sign: u8, part_index: u8, scheme: HoraScheme) -> u8 {
    let odd = is_odd_sign(source_sign);
    let solar_hora = (odd && part_index == 0) || (!odd && part_index == 1);
    match scheme {
        HoraScheme::ParasharaTwoSigns => {
            if solar_hora {
                4 // Leo
            } else {
                3 // Cancer
            }
        }
        HoraScheme::ParivrittiDvaya => mod12(u16::from(source_sign) * 2 + u16::from(part_index)),
        HoraScheme::Kashinatha => {
            // Дневные знаки: Le, Vi, Li, Sc, Aq, Pi; ночные: Ar, Ta, Ge, Cn,
            // Sg, Cp. Для Солнца/Луны — Le/Cn соответственно.
            const DAY_SIGN: [u8; 12] = [7, 6, 5, 3, 4, 5, 6, 7, 11, 10, 10, 11];
            const NIGHT_SIGN: [u8; 12] = [0, 1, 2, 3, 4, 2, 1, 0, 8, 9, 9, 8];
            let index = usize::from(source_sign);
            if solar_hora {
                DAY_SIGN[index]
            } else {
                NIGHT_SIGN[index]
            }
        }
    }
}

fn trimsamsa_sign(source_sign: u8, part_index: u8) -> u8 {
    const ODD_TARGETS: [u8; 5] = [0, 10, 8, 2, 6]; // Ar, Aq, Sg, Ge, Li
    const EVEN_TARGETS: [u8; 5] = [1, 5, 11, 9, 7]; // Ta, Vi, Pi, Cp, Sc
    let index = usize::from(part_index).min(4);
    if is_odd_sign(source_sign) {
        ODD_TARGETS[index]
    } else {
        EVEN_TARGETS[index]
    }
}

fn shashtiamsa_sign(source_sign: u8, part_index: u8, scheme: ShashtiamsaScheme) -> u8 {
    match scheme {
        ShashtiamsaScheme::OwnSignForward => mod12(u16::from(source_sign) + u16::from(part_index)),
        ShashtiamsaScheme::FromAries => mod12(u16::from(part_index)),
        ShashtiamsaScheme::EvenReverse => {
            if is_odd_sign(source_sign) {
                mod12(u16::from(source_sign) + u16::from(part_index))
            } else {
                (i16::from(source_sign) - i16::from(part_index)).rem_euclid(12) as u8
            }
        }
    }
}

/// Знак варги и информация о части: `(target_sign_index, part_index, q)`.
fn varga_component(varga: Varga, sign_index: u8, d: f64, options: VargaOptions) -> (u8, u8, f64) {
    let odd = is_odd_sign(sign_index);
    match varga {
        Varga::D1Rasi => {
            let q = (d / 30.0).clamp(0.0, 1.0);
            let q = if q >= 1.0 { 1.0 - f64::EPSILON } else { q };
            let q = if q == 0.0 { 0.0 } else { q };
            (sign_index, 0, q)
        }
        Varga::D2Hora => {
            let (k, q) = equal_part(d, 2);
            (hora_sign(sign_index, k, options.hora), k, q)
        }
        Varga::D3Drekkana => {
            let (k, q) = equal_part(d, 3);
            (mod12(u16::from(sign_index) + u16::from(k) * 4), k, q)
        }
        Varga::D4Chaturthamsa => {
            let (k, q) = equal_part(d, 4);
            (mod12(u16::from(sign_index) + u16::from(k) * 3), k, q)
        }
        Varga::D7Saptamsa => {
            let (k, q) = equal_part(d, 7);
            let start = if odd {
                u16::from(sign_index)
            } else {
                u16::from(sign_index) + 6
            };
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D9Navamsa => {
            let (k, q) = equal_part(d, 9);
            (mod12(u16::from(sign_index) * 9 + u16::from(k)), k, q)
        }
        Varga::D10Dasamsa => {
            let (k, q) = equal_part(d, 10);
            let start = if odd {
                u16::from(sign_index)
            } else {
                u16::from(sign_index) + 8
            };
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D12Dwadasamsa => {
            let (k, q) = equal_part(d, 12);
            (mod12(u16::from(sign_index) + u16::from(k)), k, q)
        }
        Varga::D16Shodasamsa => {
            let (k, q) = equal_part(d, 16);
            let start = u16::from(modality_index(sign_index)) * 4;
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D20Vimsamsa => {
            let (k, q) = equal_part(d, 20);
            let start = match modality_index(sign_index) {
                0 => 0, // подвижный: Ar
                1 => 8, // фиксированный: Sg
                _ => 4, // двойственный: Le
            };
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D24Chaturvimsamsa => {
            let (k, q) = equal_part(d, 24);
            let start = if odd { 4 } else { 3 }; // Le / Cn
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D27Bhamsa => {
            let (k, q) = equal_part(d, 27);
            let start = u16::from(element_index(sign_index)) * 3;
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D30Trimsamsa => {
            let (k, q) = trimsamsa_part(d);
            (trimsamsa_sign(sign_index, k), k, q)
        }
        Varga::D40Khavedamsa => {
            let (k, q) = equal_part(d, 40);
            let start = if odd { 0 } else { 6 }; // Ar / Li
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D45Akshavedamsa => {
            let (k, q) = equal_part(d, 45);
            let start = u16::from(modality_index(sign_index)) * 4;
            (mod12(start + u16::from(k)), k, q)
        }
        Varga::D60Shashtiamsa => {
            let (k, q) = equal_part(d, 60);
            (shashtiamsa_sign(sign_index, k, options.shashtiamsa), k, q)
        }
    }
}

/// Знак варги для сидерической долготы D1 (стандарт Парашары).
#[must_use]
pub fn varga_sign(varga: Varga, longitude: EclipticLongitude) -> Sign {
    varga_sign_with_options(varga, longitude, VargaOptions::default())
}

/// Знак варги для сидерической долготы D1 с явными настройками.
#[must_use]
pub fn varga_sign_with_options(
    varga: Varga,
    longitude: EclipticLongitude,
    options: impl Into<VargaOptions>,
) -> Sign {
    let options = options.into();
    let sign = longitude.sign();
    let sign_index = u8::from(sign);
    let d = longitude.degree_in_sign();
    let (target, _, _) = varga_component(varga, sign_index, d, options);
    sign_from_index(target)
}

/// Положение в варге для сидерической долготы D1 (стандарт Парашары).
#[must_use]
pub fn varga_position(varga: Varga, longitude: EclipticLongitude) -> VargaPosition {
    varga_position_with_options(varga, longitude, VargaOptions::default())
}

/// Положение в варге для сидерической долготы D1 с явными настройками.
#[must_use]
pub fn varga_position_with_options(
    varga: Varga,
    longitude: EclipticLongitude,
    options: impl Into<VargaOptions>,
) -> VargaPosition {
    let options = options.into();
    let sign = longitude.sign();
    let sign_index = u8::from(sign);
    let d = longitude.degree_in_sign();
    let (target, part_index, part_fraction) = varga_component(varga, sign_index, d, options);
    let target_sign = sign_from_index(target);
    let is_d1 = varga == Varga::D1Rasi;
    let degree_in_sign = if is_d1 { d } else { part_fraction * 30.0 };
    let raw_longitude = f64::from(target) * 30.0 + degree_in_sign;
    // Все компоненты конечны и лежат в [0, 360); ошибка конструктора
    // недостижима. Для D1 возвращаем исходную долготу без пересчёта, чтобы
    // сохранить точное равенство.
    let varga_longitude = if is_d1 {
        longitude
    } else {
        EclipticLongitude::from_degrees(raw_longitude)
            .expect("derived varga longitude is finite and normalized")
    };
    VargaPosition {
        varga,
        sign: target_sign,
        degree_in_sign,
        longitude: varga_longitude,
        part_index,
        part_fraction,
        options,
    }
}

/// Долгота в варге `[0, 360)` (знак варги + градус внутри знака).
#[must_use]
pub fn varga_longitude(varga: Varga, longitude: EclipticLongitude) -> EclipticLongitude {
    varga_position(varga, longitude).longitude()
}

#[cfg(feature = "serde")]
fn varga_part_count(varga: Varga) -> u8 {
    match varga {
        Varga::D1Rasi => 1,
        Varga::D2Hora => 2,
        Varga::D3Drekkana => 3,
        Varga::D4Chaturthamsa => 4,
        Varga::D7Saptamsa => 7,
        Varga::D9Navamsa => 9,
        Varga::D10Dasamsa => 10,
        Varga::D12Dwadasamsa => 12,
        Varga::D16Shodasamsa => 16,
        Varga::D20Vimsamsa => 20,
        Varga::D24Chaturvimsamsa => 24,
        Varga::D27Bhamsa => 27,
        Varga::D30Trimsamsa => 5,
        Varga::D40Khavedamsa => 40,
        Varga::D45Akshavedamsa => 45,
        Varga::D60Shashtiamsa => 60,
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VargaPositionRaw {
    varga: Varga,
    sign: Sign,
    degree_in_sign: f64,
    longitude: EclipticLongitude,
    part_index: u8,
    part_fraction: f64,
    options: VargaOptions,
}

#[cfg(feature = "serde")]
fn invalid_varga(message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue {
        field: "varga_position",
        message,
    })
}

#[cfg(feature = "serde")]
impl From<VargaPosition> for VargaPositionRaw {
    fn from(position: VargaPosition) -> Self {
        Self {
            varga: position.varga,
            sign: position.sign,
            degree_in_sign: position.degree_in_sign,
            longitude: position.longitude,
            part_index: position.part_index,
            part_fraction: position.part_fraction,
            options: position.options,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<VargaPositionRaw> for VargaPosition {
    type Error = Error;

    fn try_from(raw: VargaPositionRaw) -> Result<Self, Self::Error> {
        if raw.sign != raw.longitude.sign() {
            return Err(invalid_varga("sign does not match longitude"));
        }
        let degree = raw.degree_in_sign;
        let fraction = raw.part_fraction;
        if !degree.is_finite() || !fraction.is_finite() {
            return Err(invalid_varga("degree or fraction must be finite"));
        }
        if !(0.0..30.0).contains(&degree) || !(0.0..1.0).contains(&fraction) {
            return Err(invalid_varga("degree or fraction is out of range"));
        }
        if (degree - raw.longitude.degree_in_sign()).abs() > 1e-9 {
            return Err(invalid_varga("degree does not match longitude"));
        }
        if raw.part_index >= varga_part_count(raw.varga) {
            return Err(invalid_varga("part index is out of range"));
        }
        if (fraction - degree / 30.0).abs() > 1e-9 {
            return Err(invalid_varga("part fraction does not match degree"));
        }
        Ok(VargaPosition {
            varga: raw.varga,
            sign: raw.sign,
            degree_in_sign: if degree == 0.0 { 0.0 } else { degree },
            longitude: raw.longitude,
            part_index: raw.part_index,
            part_fraction: if fraction == 0.0 { 0.0 } else { fraction },
            options: raw.options,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_core::Sign;

    fn longitude(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("valid longitude")
    }

    fn assert_angle_close(actual: f64, expected: f64, tolerance: f64) {
        let diff = (actual - expected).abs();
        assert!(
            diff <= tolerance,
            "expected {expected}, got {actual} (diff {diff})"
        );
    }

    #[test]
    fn d1_is_identity() {
        for degrees in [0.0, 7.5, 29.999, 30.0, 123.456, 359.5] {
            let l = longitude(degrees);
            assert_eq!(varga_sign(Varga::D1Rasi, l), l.sign());
            let position = varga_position(Varga::D1Rasi, l);
            assert_eq!(position.sign(), l.sign());
            assert_eq!(position.part_index(), 0);
            assert_angle_close(position.degree_in_sign(), l.degree_in_sign(), 1e-12);
            assert_angle_close(position.longitude().degrees(), degrees, 1e-12);
        }
    }

    #[test]
    fn doc_examples_from_table_5_2() {
        // Mercury 11° Gemini and Jupiter 19° Scorpio: [S1] §6.2 examples.
        let mercury = longitude(60.0 + 11.0);
        let jupiter = longitude(7.0 * 30.0 + 19.0);

        assert_eq!(varga_sign(Varga::D3Drekkana, mercury), Sign::Libra);
        assert_eq!(varga_sign(Varga::D3Drekkana, jupiter), Sign::Pisces);

        assert_eq!(
            varga_sign(Varga::D7Saptamsa, longitude(60.0 + 10.0)),
            Sign::Leo
        );
        assert_eq!(
            varga_sign(Varga::D7Saptamsa, longitude(5.0 * 30.0 + 19.0)),
            Sign::Cancer
        );

        assert_eq!(
            varga_sign(Varga::D10Dasamsa, longitude(60.0 + 10.0)),
            Sign::Virgo
        );
        assert_eq!(varga_sign(Varga::D10Dasamsa, jupiter), Sign::Capricorn);

        assert_eq!(varga_sign(Varga::D16Shodasamsa, mercury), Sign::Taurus);
        assert_eq!(varga_sign(Varga::D16Shodasamsa, jupiter), Sign::Gemini);

        assert_eq!(varga_sign(Varga::D20Vimsamsa, mercury), Sign::Pisces);
        assert_eq!(varga_sign(Varga::D20Vimsamsa, jupiter), Sign::Sagittarius);

        assert_eq!(varga_sign(Varga::D24Chaturvimsamsa, mercury), Sign::Aries);
        assert_eq!(varga_sign(Varga::D24Chaturvimsamsa, jupiter), Sign::Libra);

        // D27: формула даёт Cancer (10-й от Libры), в книге опечатка Leo
        // (vedic.md §5.2, §12.3).
        assert_eq!(varga_sign(Varga::D27Bhamsa, mercury), Sign::Cancer);
        // Jupiter 19° Scorpio: Cn/... water start Cp(9), k=17 -> (9+17)%12=2.
        assert_eq!(varga_sign(Varga::D27Bhamsa, jupiter), Sign::Gemini);

        assert_eq!(varga_sign(Varga::D40Khavedamsa, mercury), Sign::Gemini);
        assert_eq!(varga_sign(Varga::D40Khavedamsa, jupiter), Sign::Scorpio);

        assert_eq!(varga_sign(Varga::D45Akshavedamsa, mercury), Sign::Aries);
        assert_eq!(
            varga_sign(Varga::D45Akshavedamsa, jupiter),
            Sign::Sagittarius
        );

        let jupiter_d60 = longitude(7.0 * 30.0 + 12.0 + 58.0 / 60.0);
        assert_eq!(
            varga_sign(Varga::D60Shashtiamsa, jupiter_d60),
            Sign::Sagittarius
        );
    }

    #[test]
    fn navamsa_examples_and_harmonic() {
        let cases = [
            (0.0, Sign::Aries),
            (3.0 + 20.0 / 60.0, Sign::Taurus),
            (6.0 + 40.0 / 60.0, Sign::Gemini),
            (30.0, Sign::Capricorn),
            (60.0, Sign::Libra),
            (120.0, Sign::Aries),
        ];
        for (degrees, expected) in cases {
            assert_eq!(
                varga_sign(Varga::D9Navamsa, longitude(degrees)),
                expected,
                "D9 at {degrees}"
            );
        }
        for degrees in [
            0.0,
            1.0,
            3.3333333333333335,
            15.0,
            29.999,
            33.0,
            211.0,
            359.5,
        ] {
            let expected = (9.0 * degrees) % 360.0;
            let actual = varga_longitude(Varga::D9Navamsa, longitude(degrees)).degrees();
            assert_angle_close(actual, expected, 1e-9);
        }
    }

    #[test]
    fn dasamsa_examples() {
        assert_eq!(varga_sign(Varga::D10Dasamsa, longitude(0.0)), Sign::Aries);
        assert_eq!(varga_sign(Varga::D10Dasamsa, longitude(2.999)), Sign::Aries);
        assert_eq!(varga_sign(Varga::D10Dasamsa, longitude(3.0)), Sign::Taurus);
        assert_eq!(
            varga_sign(Varga::D10Dasamsa, longitude(29.999)),
            Sign::Capricorn
        );
        // Чётный знак (Телец, s=1): старт — 9-й от него, Capricorn.
        assert_eq!(
            varga_sign(Varga::D10Dasamsa, longitude(30.0)),
            Sign::Capricorn
        );
        assert_eq!(
            varga_sign(Varga::D10Dasamsa, longitude(33.0)),
            Sign::Aquarius
        );
    }

    #[test]
    fn hora_parashara_odd_and_even() {
        let cases = [
            (0.0, Sign::Leo),
            (14.999, Sign::Leo),
            (15.0, Sign::Cancer),
            (29.999, Sign::Cancer),
            (30.0, Sign::Cancer),
            (44.999, Sign::Cancer),
            (45.0, Sign::Leo),
            (59.999, Sign::Leo),
        ];
        for (degrees, expected) in cases {
            assert_eq!(
                varga_sign(Varga::D2Hora, longitude(degrees)),
                expected,
                "D2 Parashara at {degrees}"
            );
            assert!(matches!(
                varga_sign(Varga::D2Hora, longitude(degrees)),
                Sign::Leo | Sign::Cancer
            ));
        }
    }

    #[test]
    fn hora_alternative_schemes() {
        let parivritti = VargaOptions::new().with_hora(HoraScheme::ParivrittiDvaya);
        // (2s + k) mod 12.
        for (degrees, expected_sign) in [
            (0.0, Sign::Aries),
            (15.0, Sign::Taurus),
            (30.0, Sign::Gemini),
            (45.0, Sign::Cancer),
            (330.0, Sign::Aquarius), // s=11, k=0 -> 22 mod 12 = 10
        ] {
            assert_eq!(
                varga_sign_with_options(Varga::D2Hora, longitude(degrees), parivritti),
                expected_sign,
                "ParivrittiDvaya at {degrees}"
            );
        }
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(0.0), parivritti),
            Sign::Aries
        );
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(15.0), parivritti),
            Sign::Taurus
        );
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(30.0), parivritti),
            Sign::Gemini
        );
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(45.0), parivritti),
            Sign::Cancer
        );
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(330.0), parivritti),
            Sign::Aquarius // s=11, k=0 -> (22)%12 = 10
        );

        let kashinatha = VargaOptions::new().with_hora(HoraScheme::Kashinatha);
        // Пример из vedic.md §5.3: Taurus 25°16′ (чётный, вторая половина —
        // Солнечная хора) -> дневной знак Венеры = Libra.
        let example = longitude(30.0 + 25.0 + 16.0 / 60.0);
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, example, kashinatha),
            Sign::Libra
        );
        // Aries 0–15° (нечётный, k=0 — Солнечная хора), управитель Mars ->
        // дневной знак Scorpio; 15–30° — Лунная -> ночной знак Aries.
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(5.0), kashinatha),
            Sign::Scorpio
        );
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(20.0), kashinatha),
            Sign::Aries
        );
        // Cancer (чётный) 0–15° — Лунная хора, Moon -> Cancer.
        assert_eq!(
            varga_sign_with_options(Varga::D2Hora, longitude(95.0), kashinatha),
            Sign::Cancer
        );
    }

    #[test]
    fn trimsamsa_unequal_segments_odd_and_even() {
        let odd = [
            (0.0, Sign::Aries),
            (4.999, Sign::Aries),
            (5.0, Sign::Aquarius),
            (9.999, Sign::Aquarius),
            (10.0, Sign::Sagittarius),
            (17.999, Sign::Sagittarius),
            (18.0, Sign::Gemini),
            (24.999, Sign::Gemini),
            (25.0, Sign::Libra),
            (29.999, Sign::Libra),
        ];
        for (offset, expected) in odd {
            assert_eq!(
                varga_sign(Varga::D30Trimsamsa, longitude(offset)),
                expected,
                "D30 odd at Aries+{offset}"
            );
            // Чётный знак Taurus (+30°): Ta, Vi, Pi, Cp, Sc.
            let even_expected = if expected == Sign::Aries {
                Sign::Taurus
            } else if expected == Sign::Aquarius {
                Sign::Virgo
            } else if expected == Sign::Sagittarius {
                Sign::Pisces
            } else if expected == Sign::Gemini {
                Sign::Capricorn
            } else {
                assert_eq!(expected, Sign::Libra);
                Sign::Scorpio
            };
            assert_eq!(
                varga_sign(Varga::D30Trimsamsa, longitude(30.0 + offset)),
                even_expected,
                "D30 even at Taurus+{offset}"
            );
        }
        // Cancer и Leo (знаки Солнца и Луны) в D30 не встречаются.
        for step in 0..300 {
            let degrees = f64::from(step) * 1.2;
            let sign = varga_sign(Varga::D30Trimsamsa, longitude(degrees));
            assert!(!matches!(sign, Sign::Cancer | Sign::Leo));
        }
    }

    #[test]
    fn d30_part_fraction_is_linear_within_segment() {
        // 10–18° — сегмент длины 8°; середина 14° -> q=0.5 -> 15° в знаке.
        let position = varga_position(Varga::D30Trimsamsa, longitude(14.0));
        assert_eq!(position.sign(), Sign::Sagittarius);
        assert_eq!(position.part_index(), 2);
        assert_angle_close(position.part_fraction(), 0.5, 1e-12);
        assert_angle_close(position.degree_in_sign(), 15.0, 1e-12);
        assert_angle_close(position.longitude().degrees(), 8.0 * 30.0 + 15.0, 1e-9);
    }

    #[test]
    fn shashtiamsa_schemes() {
        let own = VargaOptions::new();
        // Aries 0.5°: k=1 -> (0+1)=1 Taurus.
        assert_eq!(
            varga_sign_with_options(Varga::D60Shashtiamsa, longitude(0.5), own),
            Sign::Taurus
        );
        // Taurus 0.5° (s=1): own forward -> Gemini; from Aries -> Taurus;
        // even reverse -> Aries.
        let taurus_half = longitude(30.5);
        assert_eq!(
            varga_sign_with_options(Varga::D60Shashtiamsa, taurus_half, own),
            Sign::Gemini
        );
        let from_aries = VargaOptions::new().with_shashtiamsa(ShashtiamsaScheme::FromAries);
        assert_eq!(
            varga_sign_with_options(Varga::D60Shashtiamsa, taurus_half, from_aries),
            Sign::Taurus
        );
        let even_reverse = VargaOptions::new().with_shashtiamsa(ShashtiamsaScheme::EvenReverse);
        assert_eq!(
            varga_sign_with_options(Varga::D60Shashtiamsa, taurus_half, even_reverse),
            Sign::Aries
        );
        // В нечётном знаке EvenReverse совпадает с OwnSignForward.
        assert_eq!(
            varga_sign_with_options(Varga::D60Shashtiamsa, longitude(0.5), even_reverse),
            Sign::Taurus
        );
    }

    #[test]
    fn all_12_signs_both_parities_all_vargas_are_valid_and_part_stable() {
        for varga in Varga::ALL {
            for sign_index in 0..12_u8 {
                let base = f64::from(sign_index) * 30.0;
                // Несколько внутренних точек одного знака: все дают валидный
                // знак и детерминированный результат.
                let early = varga_sign(varga, longitude(base + 1.0));
                let mid = varga_sign(varga, longitude(base + 15.0));
                let late = varga_sign(varga, longitude(base + 29.0));
                let _ = (early, mid, late);
                for offset in [0.0, 0.001, 7.5, 15.0, 22.5, 29.999] {
                    let l = longitude(base + offset);
                    let sign = varga_sign(varga, l);
                    assert!(
                        (0..12).contains(&u8::from(sign)),
                        "invalid sign index for {varga:?}"
                    );
                    let position = varga_position(varga, l);
                    assert_eq!(position.varga(), varga);
                    assert_eq!(position.sign(), sign);
                    assert!((0.0..30.0).contains(&position.degree_in_sign()));
                    let long_deg = position.longitude().degrees();
                    assert!((0.0..360.0).contains(&long_deg));
                    let expected_long =
                        f64::from(u8::from(sign)) * 30.0 + position.degree_in_sign();
                    assert_angle_close(long_deg, expected_long % 360.0, 1e-9);
                }
            }
        }
    }

    #[test]
    fn equal_part_vargas_are_constant_within_part_and_change_at_boundaries() {
        let equal_vargas = [
            Varga::D3Drekkana,
            Varga::D4Chaturthamsa,
            Varga::D7Saptamsa,
            Varga::D9Navamsa,
            Varga::D10Dasamsa,
            Varga::D12Dwadasamsa,
            Varga::D16Shodasamsa,
            Varga::D20Vimsamsa,
            Varga::D24Chaturvimsamsa,
            Varga::D27Bhamsa,
            Varga::D40Khavedamsa,
            Varga::D45Akshavedamsa,
            Varga::D60Shashtiamsa,
        ];
        for varga in equal_vargas {
            let n = varga.number();
            for sign_index in 0..12_u8 {
                let base = f64::from(sign_index) * 30.0;
                let part_size = 30.0 / f64::from(n);
                for k in 0..n {
                    let start = base + f64::from(k) * part_size;
                    // Внутри части знак не должен меняться.
                    let sign_start = varga_sign(varga, longitude(start));
                    let sign_mid = varga_sign(varga, longitude(start + part_size * 0.5));
                    let end_offset = part_size * 0.999;
                    let sign_end = varga_sign(varga, longitude(start + end_offset));
                    assert_eq!(
                        sign_start, sign_mid,
                        "{varga:?} sign {sign_index} part {k} start/mid"
                    );
                    assert_eq!(
                        sign_start, sign_end,
                        "{varga:?} sign {sign_index} part {k} start/end"
                    );
                    // На границе части (если она не совпадает с границей
                    // знака) знак меняется ожидаемо: если k+1 < n, то это
                    // другая часть того же знака.
                    if k + 1 < n {
                        let sign_next_start = varga_sign(varga, longitude(start + part_size));
                        let sign_next_mid =
                            varga_sign(varga, longitude(start + part_size + part_size * 0.5));
                        assert_eq!(sign_next_start, sign_next_mid);
                        let position_next = varga_position(varga, longitude(start + part_size));
                        assert_eq!(position_next.part_index(), k + 1);
                    }
                }
            }
        }
    }

    #[test]
    fn d3_d4_d7_d12_d16_d20_d24_d27_d40_d45_sample_formulas() {
        // Проверка формул на 0° каждого знака (k=0) и на середине первой части.
        for sign_index in 0..12_u8 {
            let s = sign_index;
            let odd = s % 2 == 0;
            let modality = s % 3;
            let element = s % 4;
            let base = f64::from(s) * 30.0;

            // k = 0 -> target = start.
            assert_eq!(
                varga_sign(Varga::D3Drekkana, longitude(base)),
                sign_from_index(s)
            );
            assert_eq!(
                varga_sign(Varga::D4Chaturthamsa, longitude(base)),
                sign_from_index(s)
            );
            assert_eq!(
                varga_sign(Varga::D7Saptamsa, longitude(base)),
                sign_from_index(if odd { s } else { (s + 6) % 12 })
            );
            assert_eq!(
                varga_sign(Varga::D9Navamsa, longitude(base)),
                sign_from_index((s * 9) % 12)
            );
            assert_eq!(
                varga_sign(Varga::D10Dasamsa, longitude(base)),
                sign_from_index(if odd { s } else { (s + 8) % 12 })
            );
            assert_eq!(
                varga_sign(Varga::D12Dwadasamsa, longitude(base)),
                sign_from_index(s)
            );
            assert_eq!(
                varga_sign(Varga::D16Shodasamsa, longitude(base)),
                sign_from_index(modality * 4)
            );
            assert_eq!(
                varga_sign(Varga::D20Vimsamsa, longitude(base)),
                sign_from_index(match modality {
                    0 => 0,
                    1 => 8,
                    _ => 4,
                })
            );
            assert_eq!(
                varga_sign(Varga::D24Chaturvimsamsa, longitude(base)),
                sign_from_index(if odd { 4 } else { 3 })
            );
            assert_eq!(
                varga_sign(Varga::D27Bhamsa, longitude(base)),
                sign_from_index(element * 3)
            );
            assert_eq!(
                varga_sign(Varga::D40Khavedamsa, longitude(base)),
                sign_from_index(if odd { 0 } else { 6 })
            );
            assert_eq!(
                varga_sign(Varga::D45Akshavedamsa, longitude(base)),
                sign_from_index(modality * 4)
            );
            assert_eq!(
                varga_sign(Varga::D60Shashtiamsa, longitude(base)),
                sign_from_index(s)
            );
            // Чуть внутри знака (не на границе) — тоже валидно.
            for varga in Varga::ALL {
                let _ = varga_sign(varga, longitude(base + 0.5));
            }
        }
    }

    #[test]
    fn position_part_and_harmonic_properties() {
        for degrees in [0.0, 2.0, 10.0, 17.25, 45.5, 123.456, 333.333] {
            let l = longitude(degrees);
            let d27 = varga_position(Varga::D27Bhamsa, l);
            let harmonic = (27.0 * degrees) % 360.0;
            assert_angle_close(d27.longitude().degrees(), harmonic, 1e-9);
            assert_angle_close(
                d27.degree_in_sign(),
                (d27.longitude().degrees() - f64::from(u8::from(d27.sign())) * 30.0 + 360.0)
                    % 360.0,
                1e-9,
            );
        }
    }
}

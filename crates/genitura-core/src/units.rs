//! Угловые единицы, знаки зодиака, айанамша и зодиак.

use std::fmt;

use crate::error::{Error, InputError, ObserverError};

/// Нормализует градусы в `[0, 360)`; `-0.0` приводится к `0.0`.
///
/// Выполняется только над `f64` (без приведения к целочисленным типам),
/// поэтому огромные конечные значения не приводят к переполнению.
pub(crate) fn normalize_degrees_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    if remainder.is_finite() && remainder > 0.0 && remainder < 360.0 {
        remainder
    } else {
        0.0
    }
}

/// Нормализует градусы в `[-180, 180)`; `-0.0` приводится к `0.0`.
pub(crate) fn normalize_degrees_180(degrees: f64) -> f64 {
    let normalized = normalize_degrees_360(degrees);
    if normalized >= 180.0 {
        normalized - 360.0
    } else if normalized == 0.0 {
        0.0
    } else {
        normalized
    }
}

/// Эклиптическая долгота в градусах, нормализованная в `[0, 360)`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
pub struct EclipticLongitude(f64);

impl EclipticLongitude {
    /// Создаёт долготу из градусов, нормализуя в `[0, 360)`.
    ///
    /// `NaN` и бесконечности отклоняются.
    pub fn from_degrees(degrees: f64) -> Result<Self, Error> {
        if !degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "ecliptic_longitude",
            }));
        }
        Ok(Self(normalize_degrees_360(degrees)))
    }

    /// Возвращает значение в градусах в `[0, 360)`.
    pub fn degrees(self) -> f64 {
        self.0
    }

    /// Возвращает знак зодиака, содержащий долготу.
    pub fn sign(self) -> Sign {
        let index = ((self.0 / 30.0).floor() as u8).min(11);
        Sign::from_index(index)
    }

    /// Возвращает градус внутри знака в `[0, 30)`.
    pub fn degree_in_sign(self) -> f64 {
        let sign_index = u8::from(self.sign()) as f64;
        self.0 - sign_index * 30.0
    }
}

/// Знак зодиака.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Sign {
    /// Овен.
    Aries,
    /// Телец.
    Taurus,
    /// Близнецы.
    Gemini,
    /// Рак.
    Cancer,
    /// Лев.
    Leo,
    /// Дева.
    Virgo,
    /// Весы.
    Libra,
    /// Скорпион.
    Scorpio,
    /// Стрелец.
    Sagittarius,
    /// Козерог.
    Capricorn,
    /// Водолей.
    Aquarius,
    /// Рыбы.
    Pisces,
}

impl Sign {
    fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Taurus,
            2 => Self::Gemini,
            3 => Self::Cancer,
            4 => Self::Leo,
            5 => Self::Virgo,
            6 => Self::Libra,
            7 => Self::Scorpio,
            8 => Self::Sagittarius,
            9 => Self::Capricorn,
            10 => Self::Aquarius,
            11 => Self::Pisces,
            _ => Self::Aries,
        }
    }
}

impl From<Sign> for u8 {
    fn from(sign: Sign) -> Self {
        match sign {
            Sign::Aries => 0,
            Sign::Taurus => 1,
            Sign::Gemini => 2,
            Sign::Cancer => 3,
            Sign::Leo => 4,
            Sign::Virgo => 5,
            Sign::Libra => 6,
            Sign::Scorpio => 7,
            Sign::Sagittarius => 8,
            Sign::Capricorn => 9,
            Sign::Aquarius => 10,
            Sign::Pisces => 11,
        }
    }
}

/// Эклиптическая широта в градусах в `[-90, 90]`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
pub struct EclipticLatitude(f64);

impl EclipticLatitude {
    /// Создаёт широту из градусов; конечность и диапазон `[-90, 90]` проверяются.
    pub fn from_degrees(degrees: f64) -> Result<Self, Error> {
        if !degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "ecliptic_latitude",
            }));
        }
        if !(-90.0..=90.0).contains(&degrees) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "ecliptic_latitude",
            }));
        }
        Ok(Self(if degrees == 0.0 { 0.0 } else { degrees }))
    }

    /// Возвращает значение в градусах.
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// Геодезическая широта WGS84 в градусах, строго в `(-90, 90)`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
pub struct GeographicLatitude(f64);

impl GeographicLatitude {
    /// Создаёт геодезическую широту; точные полюса `±90` отклоняются.
    pub fn from_degrees(degrees: f64) -> Result<Self, Error> {
        if !degrees.is_finite() || degrees <= -90.0 || degrees >= 90.0 {
            return Err(Error::Observer(ObserverError::LatitudeOutOfRange));
        }
        Ok(Self(if degrees == 0.0 { 0.0 } else { degrees }))
    }

    /// Возвращает значение в градусах.
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// Географическая долгота в градусах, восток положительный, в `[-180, 180)`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
pub struct GeographicLongitude(f64);

impl GeographicLongitude {
    /// Создаёт долготу из градусов, нормализуя в `[-180, 180)`.
    pub fn from_degrees(degrees: f64) -> Result<Self, Error> {
        if !degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "geographic_longitude",
            }));
        }
        Ok(Self(normalize_degrees_180(degrees)))
    }

    /// Возвращает значение в градусах в `[-180, 180)`.
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// Модель айанамши.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ayanamsha {
    /// Лахири.
    Lahiri,
    /// Раман.
    Raman,
    /// Кришнамурти.
    Krishnamurti,
    /// Фаган — Брэдли.
    FaganBradley,
    /// Юктешвар.
    Yukteshwar,
}

/// Значение айанамши на момент карты.
///
/// Инвариант: `degrees` конечно и лежит в `[0, 360)`; `-0.0` устранён.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "AyanamshaValueRaw", into = "AyanamshaValueRaw")
)]
pub struct AyanamshaValue {
    model: Ayanamsha,
    degrees: f64,
}

impl AyanamshaValue {
    /// Создаёт значение айанамши, нормализуя градусы в `[0, 360)`.
    pub fn new(model: Ayanamsha, degrees: f64) -> Result<Self, Error> {
        if !degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "ayanamsha_degrees",
            }));
        }
        Ok(Self {
            model,
            degrees: normalize_degrees_360(degrees),
        })
    }

    /// Выбранная модель айанамши.
    pub fn model(self) -> Ayanamsha {
        self.model
    }

    /// Значение айанамши в градусах в `[0, 360)`.
    pub fn degrees(self) -> f64 {
        self.degrees
    }
}

/// Узел Луны, задающий опорную точку драконического зодиака.
///
/// В драконическом зодиаке `0° Овна` совпадает с Северным лунным узлом
/// (Южный узел — `180°`): драконическая долгота равна
/// `normalize(тропическая_долгота − долгота Северного узла на момент карты)`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DraconicNode {
    /// Средний Северный узел (средние элементы, без эфемериды).
    MeanNorth,
    /// Истинный (оскулирующий) Северный узел по состоянию Луны из эфемериды.
    TrueNorth,
}

impl fmt::Display for DraconicNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MeanNorth => f.write_str("mean North node"),
            Self::TrueNorth => f.write_str("true North node"),
        }
    }
}

/// Зодиак расчёта.
///
/// Для сидерического зодиака долгота равна
/// `normalize(тропическая − айанамша)`; для драконического —
/// `normalize(тропическая − долгота Северного узла)` с узлом, выбранным
/// [`DraconicNode`]. Проекция — единый поворот всех публикуемых долгот
/// (позиций, углов, домов, жребиев); широты не меняются.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Zodiac {
    /// Тропический зодиак.
    Tropical,
    /// Сидерический зодиак с выбранной айанамшой.
    Sidereal(Ayanamsha),
    /// Драконический зодиак: `0° Овна` совпадает с Северным лунным узлом.
    Draconic(DraconicNode),
}

#[cfg(feature = "serde")]
impl From<EclipticLongitude> for f64 {
    fn from(value: EclipticLongitude) -> Self {
        value.0
    }
}

#[cfg(feature = "serde")]
impl TryFrom<f64> for EclipticLongitude {
    type Error = Error;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::from_degrees(value)
    }
}

#[cfg(feature = "serde")]
impl From<EclipticLatitude> for f64 {
    fn from(value: EclipticLatitude) -> Self {
        value.0
    }
}

#[cfg(feature = "serde")]
impl TryFrom<f64> for EclipticLatitude {
    type Error = Error;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::from_degrees(value)
    }
}

#[cfg(feature = "serde")]
impl From<GeographicLatitude> for f64 {
    fn from(value: GeographicLatitude) -> Self {
        value.0
    }
}

#[cfg(feature = "serde")]
impl TryFrom<f64> for GeographicLatitude {
    type Error = Error;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::from_degrees(value)
    }
}

#[cfg(feature = "serde")]
impl From<GeographicLongitude> for f64 {
    fn from(value: GeographicLongitude) -> Self {
        value.0
    }
}

#[cfg(feature = "serde")]
impl TryFrom<f64> for GeographicLongitude {
    type Error = Error;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::from_degrees(value)
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AyanamshaValueRaw {
    model: Ayanamsha,
    degrees: f64,
}

#[cfg(feature = "serde")]
impl From<AyanamshaValue> for AyanamshaValueRaw {
    fn from(value: AyanamshaValue) -> Self {
        Self {
            model: value.model,
            degrees: value.degrees,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AyanamshaValueRaw> for AyanamshaValue {
    type Error = Error;

    fn try_from(raw: AyanamshaValueRaw) -> Result<Self, Self::Error> {
        AyanamshaValue::new(raw.model, raw.degrees)
    }
}

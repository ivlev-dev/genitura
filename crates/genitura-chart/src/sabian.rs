//! Сабианские градусы: индексация эклиптической долготы и подключаемый
//! источник текстов без встроенных текстов.
//!
//! Тексты Сабианских символов (сборники М. Э. Джонса, Д. Радьяра и др.)
//! защищены авторским правом и **не поставляются** библиотекой. Модуль
//! предоставляет только детерминированную индексацию градусов
//! ([`sabian_degree`], [`SabianDegree`]) и трейт [`SabianSymbolSource`] с
//! обёрткой [`sabian_symbol`], куда пользователь подставляет собственный
//! лицензированный источник текстов.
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

use genitura_core::{EclipticLongitude, Sign};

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

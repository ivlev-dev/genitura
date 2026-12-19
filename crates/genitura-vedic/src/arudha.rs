//! Арудха-пады (джаймини/Парашара, `docs/conventions/vedic.md` §4).
//!
//! Пада дома `h` считается по знакам D-1 (Whole Sign): берётся знак дома `A`,
//! знак управителя `L`, включительный счёт `n = ((L − A) mod 12) + 1` и
//! отсчёт `n` знаков от `L` (`P = (L + n − 1) mod 12`). Если `P` совпадает с
//! `A` или является 7-м от `A`, пада переносится на 10-й знак от `P`
//! (`P := (P + 9) mod 12`). Исключение применяется к каждой паде независимо,
//! включая 1-й и 10-й дома.
//!
//! Знаки грах берутся из D-1 карты. Режим [`ArudhaMode::ExactLongitude`]
//! реализует непрерывный аналог правила §4.1: опорная долгота дома `h` —
//! `A_h = Лагна + 30°·(h − 1)`, пада = `P = (2·L − A_h) mod 360°`, где `L` —
//! долгота управителя. Исключение «пада в знаке дома или 7-м от него»
//! проверяется по знаку `P` и переносит долготу на 10-й знак от неё
//! (`P := (P + 270°) mod 360°`). При долготах в начале знаков (Лагна и
//! управитель 0°) результат по знаку совпадает со знаковым алгоритмом.
//!
//! Скорпион и Водолей имеют соуправителей (Марс/Кету и Сатурн/Раху); выбор
//! задаётся [`CoLordPolicy`]. По умолчанию используются основные управители
//! (`PrimaryOnly`: Марс и Сатурн). Политика [`CoLordPolicy::Stronger`]
//! сравнивает соуправителей движком силы
//! ([`crate::strength::co_lord_strength_with_options`]): для планетного
//! управителя (Марс/Сатурн) используется полная Шадбала, для узла
//! (Кету/Раху) — явно приведённая к вирупам знаковая оценка
//! ([`crate::strength::NODE_VIRUPAS_PER_POINT`]). Опции Шадбалы задаются
//! [`ArudhaOptions::with_shadbala_options`]; по умолчанию —
//! [`ShadbalaOptions::default`]. Политика требует [`VedicChart`]: чистая
//! функция [`arudha_padas_from_graha_signs`] без домов/аспектов возвращает
//! [`Error::Input`] с полем `arudha.co_lord_policy`, а [`arudha_padas`]
//! применяет движок. При равенстве вируп детерминированно выбирается
//! основной управитель (Марс/Сатурн).

use genitura_core::{EclipticLongitude, Error, HouseNumber, InputError, Sign};

use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::shadbala::ShadbalaOptions;
use crate::strength::co_lord_strength_with_options;
use crate::{sign_from_index, sign_index};

/// Режим расчёта арудха-пад (`vedic.md` §4.4).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArudhaMode {
    /// Знаковый алгоритм (`vedic.md` §4.1); по умолчанию.
    #[default]
    Sign,
    /// Точнодолготный вариант: `P = (2·L − A_h) mod 360°`, где `A_h` —
    /// долгота `Лагна + 30°·(h − 1)`, `L` — долгота управителя; исключение
    /// 1-го/7-го сдвигает долготу на `+270°` (10-й знак) без потери градуса.
    /// Требует долгот грах; [`arudha_padas`] возвращает знаки полученных
    /// пад, [`arudha_longitude_padas`] — точные долготы.
    ExactLongitude,
}

/// Политика выбора управителя Скорпиона и Водолея (`vedic.md` §4.3).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoLordPolicy {
    /// Классические основные управители: Марс для Скорпиона, Сатурн для
    /// Водолея (по умолчанию).
    #[default]
    PrimaryOnly,
    /// Джаймини-соуправители: Кету для Скорпиона, Раху для Водолея.
    KetuRahu,
    /// Явный выбор управителей для Скорпиона и Водолея.
    Explicit {
        /// Управитель Скорпиона.
        scorpio: Graha,
        /// Управитель Водолея.
        aquarius: Graha,
    },
    /// Выбор сильнейшего соуправителя движком силы
    /// ([`crate::strength::co_lord_strength_with_options`]): полная Шадбала
    /// для планеты (Марс/Сатурн) против приведённой к вирупам знаковой
    /// оценки узла (Кету/Раху); при равенстве — основной управитель.
    /// Работает в [`arudha_padas`] по [`VedicChart`]; в
    /// [`arudha_padas_from_graha_signs`] без домов/аспектов возвращает
    /// [`Error::Input`] с полем `arudha.co_lord_policy`.
    Stronger,
}

/// Опции расчёта арудха-пад.
///
/// Поля приватные; используйте [`Default`]/[`ArudhaOptions::new`] и
/// `with_*`-сеттеры.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ArudhaOptions {
    mode: ArudhaMode,
    co_lord_policy: CoLordPolicy,
    apply_exception: bool,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    shadbala_options: Option<ShadbalaOptions>,
}

impl Default for ArudhaOptions {
    fn default() -> Self {
        Self {
            mode: ArudhaMode::Sign,
            co_lord_policy: CoLordPolicy::PrimaryOnly,
            apply_exception: true,
            shadbala_options: None,
        }
    }
}

impl From<&ArudhaOptions> for ArudhaOptions {
    fn from(value: &ArudhaOptions) -> Self {
        *value
    }
}

impl ArudhaOptions {
    /// Опции по умолчанию: знаковый режим, основные управители Скорпиона и
    /// Водолея, исключение 1-го/7-го включено.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Режим расчёта.
    #[must_use]
    pub fn mode(self) -> ArudhaMode {
        self.mode
    }

    /// Заменяет режим расчёта.
    #[must_use]
    pub fn with_mode(mut self, mode: ArudhaMode) -> Self {
        self.mode = mode;
        self
    }

    /// Политика соуправителей Скорпиона/Водолея.
    #[must_use]
    pub fn co_lord_policy(self) -> CoLordPolicy {
        self.co_lord_policy
    }

    /// Заменяет политику соуправителей.
    #[must_use]
    pub fn with_co_lord_policy(mut self, policy: CoLordPolicy) -> Self {
        self.co_lord_policy = policy;
        self
    }

    /// Применяется ли исключение «пада в исходном знаке или 7-м от него».
    #[must_use]
    pub fn apply_exception(self) -> bool {
        self.apply_exception
    }

    /// Управляет исключением 1-го/7-го (`false` — только исследовательский
    /// режим).
    #[must_use]
    pub fn with_exception(mut self, apply_exception: bool) -> Self {
        self.apply_exception = apply_exception;
        self
    }

    /// Явные опции Шадбалы для [`CoLordPolicy::Stronger`] (`None` — использовать
    /// [`ShadbalaOptions::default`]).
    #[must_use]
    pub fn shadbala_options(self) -> Option<ShadbalaOptions> {
        self.shadbala_options
    }

    /// Задаёт опции Шадбалы для [`CoLordPolicy::Stronger`].
    #[must_use]
    pub fn with_shadbala_options(mut self, shadbala_options: ShadbalaOptions) -> Self {
        self.shadbala_options = Some(shadbala_options);
        self
    }

    /// Сбрасывает опции Шадбалы на [`ShadbalaOptions::default`].
    #[must_use]
    pub fn without_shadbala_options(mut self) -> Self {
        self.shadbala_options = None;
        self
    }

    /// Эффективные опции Шадбалы: заданные или [`ShadbalaOptions::default`].
    #[must_use]
    pub fn effective_shadbala_options(self) -> ShadbalaOptions {
        self.shadbala_options.unwrap_or_default()
    }
}

/// Результат расчёта 12 арудха-пад (A1 = AL … A12 = UL).
///
/// `signs[h - 1]` — знак пады дома `h`; `co_lord_used[h - 1]` — выбранный
/// управитель для дома, знак которого Скорпион или Водолей (иначе `None`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ArudhaPadasRaw", into = "ArudhaPadasRaw")
)]
pub struct ArudhaPadas {
    signs: [Sign; 12],
    co_lord_used: [Option<Graha>; 12],
}

impl ArudhaPadas {
    fn new(signs: [Sign; 12], co_lord_used: [Option<Graha>; 12]) -> Self {
        Self {
            signs,
            co_lord_used,
        }
    }

    /// Все 12 знаков пад: индекс `0` — A1 (AL), `11` — A12 (UL).
    #[must_use]
    pub fn signs(&self) -> [Sign; 12] {
        self.signs
    }

    /// Знак пады дома `house` (`1..=12`).
    #[must_use]
    pub fn get(&self, house: HouseNumber) -> Sign {
        self.signs[usize::from(house.get()) - 1]
    }

    /// Итерирует пары `(дом, знак пады)` для домов `1..=12`.
    pub fn iter(&self) -> impl Iterator<Item = (HouseNumber, Sign)> + '_ {
        (1..=12_u8).map(|number| {
            let house = HouseNumber::new(number).expect("house number is in 1..=12");
            (house, self.signs[usize::from(number) - 1])
        })
    }

    /// Управитель, использованный для дома `house`: `Some` для Скорпиона и
    /// Водолея, `None` для остальных знаков.
    #[must_use]
    pub fn lord_used(&self, house: HouseNumber) -> Option<Graha> {
        self.co_lord_used[usize::from(house.get()) - 1]
    }

    /// Массив использованных соуправителей по домам `1..=12` (`None` для
    /// знаков без соуправителей).
    #[must_use]
    pub fn co_lord_used(&self) -> [Option<Graha>; 12] {
        self.co_lord_used
    }

    /// Первый (с наименьшим номером дома) дом, чья пада находится в `sign`.
    #[must_use]
    pub fn pada_of_sign(&self, sign: Sign) -> Option<HouseNumber> {
        self.padas_of_sign(sign).into_iter().next()
    }

    /// Все дома, чьи пады находятся в `sign`, в порядке возрастания номеров.
    #[must_use]
    pub fn padas_of_sign(&self, sign: Sign) -> Vec<HouseNumber> {
        self.signs
            .iter()
            .enumerate()
            .filter(|(_, value)| **value == sign)
            .map(|(index, _)| {
                HouseNumber::new(u8::try_from(index + 1).expect("index fits in u8"))
                    .expect("house number is in 1..=12")
            })
            .collect()
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ArudhaPadasRaw {
    signs: [Sign; 12],
    co_lord_used: [Option<Graha>; 12],
}

#[cfg(feature = "serde")]
impl From<ArudhaPadas> for ArudhaPadasRaw {
    fn from(padas: ArudhaPadas) -> Self {
        Self {
            signs: padas.signs,
            co_lord_used: padas.co_lord_used,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ArudhaPadasRaw> for ArudhaPadas {
    type Error = Error;

    fn try_from(raw: ArudhaPadasRaw) -> Result<Self, Self::Error> {
        let co_lord_count = raw
            .co_lord_used
            .iter()
            .filter(|value| value.is_some())
            .count();
        if co_lord_count != 2 {
            return Err(Error::Input(InputError::InvalidValue {
                field: "arudha_padas",
                message: "co-lords must be present for exactly Scorpio and Aquarius houses",
            }));
        }
        Ok(Self::new(raw.signs, raw.co_lord_used))
    }
}

/// Результат точнодолготного расчёта 12 арудха-пад
/// ([`ArudhaMode::ExactLongitude`]).
///
/// `longitudes[h - 1]` — долгота пады дома `h` (`A1 = AL … A12 = UL`);
/// `sign()` — знак этой долготы. `co_lord_used` совпадает по смыслу с
/// [`ArudhaPadas::co_lord_used`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ArudhaLongitudePadasRaw", into = "ArudhaLongitudePadasRaw")
)]
pub struct ArudhaLongitudePadas {
    longitudes: [EclipticLongitude; 12],
    co_lord_used: [Option<Graha>; 12],
}

impl ArudhaLongitudePadas {
    fn new(longitudes: [EclipticLongitude; 12], co_lord_used: [Option<Graha>; 12]) -> Self {
        Self {
            longitudes,
            co_lord_used,
        }
    }

    /// Все 12 долгот пад (`0` — A1, `11` — A12).
    #[must_use]
    pub fn longitudes(&self) -> [EclipticLongitude; 12] {
        self.longitudes
    }

    /// Долгота пады дома `house` (`1..=12`).
    #[must_use]
    pub fn get(&self, house: HouseNumber) -> EclipticLongitude {
        self.longitudes[usize::from(house.get()) - 1]
    }

    /// Знак пады дома `house` (`1..=12`).
    #[must_use]
    pub fn sign(&self, house: HouseNumber) -> Sign {
        self.get(house).sign()
    }

    /// Знаки всех пад.
    #[must_use]
    pub fn signs(&self) -> [Sign; 12] {
        self.longitudes.map(EclipticLongitude::sign)
    }

    /// Итерирует `(дом, долгота пады)` для домов `1..=12`.
    pub fn iter(&self) -> impl Iterator<Item = (HouseNumber, EclipticLongitude)> + '_ {
        (1..=12_u8).map(|number| {
            let house = HouseNumber::new(number).expect("house number is in 1..=12");
            (house, self.longitudes[usize::from(number) - 1])
        })
    }

    /// Управитель, использованный для дома `house` (только Скорпион и
    /// Водолей).
    #[must_use]
    pub fn lord_used(&self, house: HouseNumber) -> Option<Graha> {
        self.co_lord_used[usize::from(house.get()) - 1]
    }

    /// Массив использованных соуправителей по домам `1..=12`.
    #[must_use]
    pub fn co_lord_used(&self) -> [Option<Graha>; 12] {
        self.co_lord_used
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ArudhaLongitudePadasRaw {
    longitudes: [EclipticLongitude; 12],
    co_lord_used: [Option<Graha>; 12],
}

#[cfg(feature = "serde")]
impl From<ArudhaLongitudePadas> for ArudhaLongitudePadasRaw {
    fn from(padas: ArudhaLongitudePadas) -> Self {
        Self {
            longitudes: padas.longitudes,
            co_lord_used: padas.co_lord_used,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ArudhaLongitudePadasRaw> for ArudhaLongitudePadas {
    type Error = Error;

    fn try_from(raw: ArudhaLongitudePadasRaw) -> Result<Self, Self::Error> {
        let co_lord_count = raw
            .co_lord_used
            .iter()
            .filter(|value| value.is_some())
            .count();
        if co_lord_count != 2 {
            return Err(Error::Input(InputError::InvalidValue {
                field: "arudha_longitude_padas",
                message: "co-lords must be present for exactly Scorpio and Aquarius houses",
            }));
        }
        Ok(Self::new(raw.longitudes, raw.co_lord_used))
    }
}

/// Включительный знаковый счёт от `house_sign` до `lord_sign` и обратно:
/// `P = (2·L − A) mod 12` с опциональным исключением 1-го/7-го.
#[must_use]
pub fn arudha_pada_for_sign(house_sign: Sign, lord_sign: Sign, apply_exception: bool) -> Sign {
    let a = u16::from(sign_index(house_sign));
    let l = u16::from(sign_index(lord_sign));
    let n = (l + 12 - a) % 12 + 1;
    let mut p = (l + n - 1) % 12;
    if apply_exception && (p == a || p == (a + 6) % 12) {
        p = (p + 9) % 12;
    }
    sign_from_index(u8::try_from(p).expect("sign index fits in u8"))
}

fn primary_lord(sign: Sign) -> Result<Graha, Error> {
    let lord = match sign {
        Sign::Aries => Graha::Mars,
        Sign::Taurus => Graha::Venus,
        Sign::Gemini => Graha::Mercury,
        Sign::Cancer => Graha::Moon,
        Sign::Leo => Graha::Sun,
        Sign::Virgo => Graha::Mercury,
        Sign::Libra => Graha::Venus,
        Sign::Scorpio => Graha::Mars,
        Sign::Sagittarius => Graha::Jupiter,
        Sign::Capricorn => Graha::Saturn,
        Sign::Aquarius => Graha::Saturn,
        Sign::Pisces => Graha::Jupiter,
        _ => {
            return Err(Error::Input(InputError::InvalidValue {
                field: "arudha.sign",
                message: "unsupported zodiac sign",
            }));
        }
    };
    Ok(lord)
}

fn stronger_lord(
    sign: Sign,
    chart: Option<&VedicChart>,
    options: ArudhaOptions,
) -> Result<Graha, Error> {
    let Some(chart) = chart else {
        return Err(Error::Input(InputError::InvalidValue {
            field: "arudha.co_lord_policy",
            message: "CoLordPolicy::Stronger requires VedicChart; use arudha_padas",
        }));
    };
    Ok(
        co_lord_strength_with_options(chart, sign, &options.effective_shadbala_options())?
            .selected(),
    )
}

fn resolve_lord(
    sign: Sign,
    options: ArudhaOptions,
    chart: Option<&VedicChart>,
) -> Result<(Graha, bool), Error> {
    match sign {
        Sign::Scorpio => match options.co_lord_policy {
            CoLordPolicy::PrimaryOnly => Ok((Graha::Mars, true)),
            CoLordPolicy::KetuRahu => Ok((Graha::Ketu, true)),
            CoLordPolicy::Explicit { scorpio, .. } => Ok((scorpio, true)),
            CoLordPolicy::Stronger => Ok((stronger_lord(sign, chart, options)?, true)),
        },
        Sign::Aquarius => match options.co_lord_policy {
            CoLordPolicy::PrimaryOnly => Ok((Graha::Saturn, true)),
            CoLordPolicy::KetuRahu => Ok((Graha::Rahu, true)),
            CoLordPolicy::Explicit { aquarius, .. } => Ok((aquarius, true)),
            CoLordPolicy::Stronger => Ok((stronger_lord(sign, chart, options)?, true)),
        },
        _ => Ok((primary_lord(sign)?, false)),
    }
}

fn graha_index(graha: Graha) -> usize {
    match graha {
        Graha::Sun => 0,
        Graha::Moon => 1,
        Graha::Mercury => 2,
        Graha::Venus => 3,
        Graha::Mars => 4,
        Graha::Jupiter => 5,
        Graha::Saturn => 6,
        Graha::Rahu => 7,
        Graha::Ketu => 8,
    }
}

fn validate_mode(options: ArudhaOptions) -> Result<(), Error> {
    match options.mode {
        ArudhaMode::Sign => Ok(()),
        ArudhaMode::ExactLongitude => Err(Error::Input(InputError::InvalidValue {
            field: "arudha.mode",
            message: "ExactLongitude requires graha longitudes; use arudha_longitude_padas",
        })),
    }
}

fn exact_arudha_longitude(
    lagna_longitude: EclipticLongitude,
    house_index: usize,
    lord_longitude: EclipticLongitude,
    apply_exception: bool,
) -> Result<EclipticLongitude, Error> {
    let house_sign_index =
        (u16::from(sign_index(lagna_longitude.sign())) + house_index as u16) % 12;
    let house_reference = (lagna_longitude.degrees() + 30.0 * house_index as f64).rem_euclid(360.0);
    let lord = lord_longitude.degrees();
    let mut pada = (2.0 * lord - house_reference).rem_euclid(360.0);
    if apply_exception {
        let pada_sign_index = ((pada / 30.0).floor() as u16).min(11);
        if pada_sign_index == house_sign_index || pada_sign_index == (house_sign_index + 6) % 12 {
            pada = (pada + 270.0).rem_euclid(360.0);
        }
    }
    EclipticLongitude::from_degrees(pada)
}

fn compute_longitude_padas(
    lagna_longitude: EclipticLongitude,
    lookup: &[Option<EclipticLongitude>; 9],
    options: ArudhaOptions,
    chart: Option<&VedicChart>,
) -> Result<ArudhaLongitudePadas, Error> {
    let mut longitudes = [EclipticLongitude::from_degrees(0.0)?; 12];
    let mut co_lord_used = [None; 12];
    let lagna_index = sign_index(lagna_longitude.sign());
    for house_index in 0..12_usize {
        let house_sign = sign_from_index((lagna_index + house_index as u8) % 12);
        let (lord, is_co_lord) = resolve_lord(house_sign, options, chart)?;
        let lord_longitude =
            lookup[graha_index(lord)].ok_or(Error::Input(InputError::InvalidValue {
                field: "arudha.lord_longitude",
                message: "missing required graha longitude",
            }))?;
        let longitude = match options.mode {
            ArudhaMode::Sign => {
                let sign = arudha_pada_for_sign(
                    house_sign,
                    lord_longitude.sign(),
                    options.apply_exception,
                );
                EclipticLongitude::from_degrees(f64::from(sign_index(sign)) * 30.0)?
            }
            ArudhaMode::ExactLongitude => exact_arudha_longitude(
                lagna_longitude,
                house_index,
                lord_longitude,
                options.apply_exception,
            )?,
        };
        longitudes[house_index] = longitude;
        if is_co_lord {
            co_lord_used[house_index] = Some(lord);
        }
    }
    Ok(ArudhaLongitudePadas::new(longitudes, co_lord_used))
}

/// Строит точнодолготные арудха-пады из явных долгот Лагны и грах (чистое
/// ядро).
///
/// В режиме [`ArudhaMode::ExactLongitude`] действует правило модуля:
/// `P = (2·L − (Лагна + 30°·(h − 1))) mod 360°` с исключением 1-го/7-го
/// (`+270°`). В режиме [`ArudhaMode::Sign`] долготы пад равны началу знака
/// (0° знака), полученного знаковым алгоритмом. Политика
/// [`CoLordPolicy::Stronger`] без [`VedicChart`] недоступна и возвращает
/// [`Error::Input`] с полем `arudha.co_lord_policy`.
pub fn arudha_longitude_padas_from_graha_longitudes(
    lagna_longitude: EclipticLongitude,
    graha_longitudes: &[(Graha, EclipticLongitude)],
    options: impl Into<ArudhaOptions>,
) -> Result<ArudhaLongitudePadas, Error> {
    let options = options.into();
    let mut lookup = [None; 9];
    for &(graha, longitude) in graha_longitudes {
        let slot = &mut lookup[graha_index(graha)];
        if slot.is_some() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "arudha.graha_longitudes",
                message: "duplicate graha in graha_longitudes",
            }));
        }
        *slot = Some(longitude);
    }
    compute_longitude_padas(lagna_longitude, &lookup, options, None)
}

/// Строит точнодолготные арудха-пады по сидерической D-1 карте
/// [`VedicChart`].
///
/// Долготы грах берутся в каноническом порядке точек (первый вариант для
/// каждой грахи). В [`ArudhaMode::ExactLongitude`] применяется точное
/// правило модуля, в [`ArudhaMode::Sign`] — знаковый алгоритм с долготами в
/// начале знаков пад.
pub fn arudha_longitude_padas(
    chart: &VedicChart,
    options: &ArudhaOptions,
) -> Result<ArudhaLongitudePadas, Error> {
    let mut lookup: [Option<EclipticLongitude>; 9] = [None; 9];
    for point in chart.points() {
        let Some(graha) = point.graha() else {
            continue;
        };
        let slot = &mut lookup[graha_index(graha)];
        if slot.is_none() {
            *slot = Some(point.longitude());
        }
    }
    compute_longitude_padas(chart.lagna_longitude(), &lookup, *options, Some(chart))
}

fn compute_padas(
    lagna_sign: Sign,
    lookup: &[Option<Sign>; 9],
    options: ArudhaOptions,
    chart: Option<&VedicChart>,
) -> Result<ArudhaPadas, Error> {
    validate_mode(options)?;
    let mut signs = [Sign::Aries; 12];
    let mut co_lord_used = [None; 12];
    let lagna = sign_index(lagna_sign);
    for house_index in 0..12_usize {
        let house_sign = sign_from_index((lagna + house_index as u8) % 12);
        let (lord, is_co_lord) = resolve_lord(house_sign, options, chart)?;
        let lord_sign =
            lookup[graha_index(lord)].ok_or(Error::Input(InputError::InvalidValue {
                field: "arudha.lord_sign",
                message: "missing required graha sign",
            }))?;
        signs[house_index] = arudha_pada_for_sign(house_sign, lord_sign, options.apply_exception);
        if is_co_lord {
            co_lord_used[house_index] = Some(lord);
        }
    }
    Ok(ArudhaPadas::new(signs, co_lord_used))
}

impl ArudhaPadas {
    /// Строит арудха-пады из знака Лагны и явных знаков грах (чистое ядро).
    ///
    /// Дома — целознаковые от `lagna_sign`. Если для требуемого управителя
    /// знак не передан или передан дважды, возвращается [`Error::Input`].
    /// Политика [`CoLordPolicy::Stronger`] в этой функции недоступна (нет
    /// домов/аспектов для движка силы) и возвращает [`Error::Input`] с полем
    /// `arudha.co_lord_policy`; используйте [`arudha_padas`].
    pub fn from_graha_signs(
        lagna_sign: Sign,
        graha_signs: &[(Graha, Sign)],
        options: impl Into<ArudhaOptions>,
    ) -> Result<Self, Error> {
        let options = options.into();
        let mut lookup = [None; 9];
        for &(graha, sign) in graha_signs {
            let slot = &mut lookup[graha_index(graha)];
            if slot.is_some() {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "arudha.graha_signs",
                    message: "duplicate graha in graha_signs",
                }));
            }
            *slot = Some(sign);
        }
        compute_padas(lagna_sign, &lookup, options, None)
    }
}

/// Строит арудха-пады по знакам грах (чистая функция, без астрономии).
///
/// Знаки грах задаются срезом `(Graha, Sign)`; для Скорпиона/Водолея
/// используется политика из `options`. Недостающий управитель — ошибка.
pub fn arudha_padas_from_graha_signs(
    lagna_sign: Sign,
    graha_signs: &[(Graha, Sign)],
    options: &ArudhaOptions,
) -> Result<ArudhaPadas, Error> {
    ArudhaPadas::from_graha_signs(lagna_sign, graha_signs, *options)
}

/// Строит арудха-пады по сидерической D-1 карте [`VedicChart`].
///
/// Знаки грах берутся из точек карты. Если в карте присутствуют оба варианта
/// узлов (средние и истинные), используется первый в каноническом порядке
/// точек (средние узлы). Для Скорпиона/Водолея применяется
/// [`ArudhaOptions::co_lord_policy`], включая [`CoLordPolicy::Stronger`] по
/// движку [`crate::strength::co_lord_strength_with_options`] (Шадбала против
/// узловой вирупа-оценки; опции — [`ArudhaOptions::effective_shadbala_options`]).
pub fn arudha_padas(chart: &VedicChart, options: &ArudhaOptions) -> Result<ArudhaPadas, Error> {
    if options.mode == ArudhaMode::ExactLongitude {
        let exact = arudha_longitude_padas(chart, options)?;
        return Ok(ArudhaPadas::new(
            exact.longitudes.map(EclipticLongitude::sign),
            exact.co_lord_used,
        ));
    }
    let mut lookup: [Option<Sign>; 9] = [None; 9];
    for point in chart.points() {
        let Some(graha) = point.graha() else {
            continue;
        };
        let slot = &mut lookup[graha_index(graha)];
        if slot.is_none() {
            *slot = Some(point.sign());
        }
    }
    compute_padas(chart.lagna_sign(), &lookup, *options, Some(chart))
}

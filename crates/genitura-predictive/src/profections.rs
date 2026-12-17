//! Профекции (годовые и месячные) по натальной карте.
//!
//! # Соглашения
//!
//! * Отсчёт ведётся от **знака Асцендента** натальной карты в выбранном
//!   зодиаке карты (`Tropical`, `Sidereal` или `Draconic`): профекционные
//!   дома считаются знаковыми, то есть знак профикционного дома `H` равен
//!   `знак(ASC) + (H − 1) × 30°` по долготе натальной карты. Система домов
//!   натальной карты (Placidus, Whole Sign и т. п.) на выбор знака не влияет:
//!   в классической профекции дома — целознаковые. Для сидерической и
//!   драконической карты знак берётся из уже спроецированных долгот
//!   натальной карты, поэтому смена зодиака меняет знак профекции вместе с
//!   картой.
//! * Годовая профекция: `house = (полных лет mod 12) + 1`, где 1-й дом — знак
//!   ASC. Возраст считается по **UTC-дате** натального момента
//!   (`natal.moment().utc()`) и UTC-дате целевого `target`: полный год
//!   наступает в день годовщины по григорианскому календарю в `00:00 UTC`.
//!   Время суток игнорируется. День рождения 29 февраля в невисокосный год
//!   отмечается 28 февраля (как в солярных возвратах).
//! * Месячная профекция начинается с годового профикционного дома и
//!   продвигается на один дом вперёд на каждый полный календарный месяц от
//!   последней годовщины (месяц 0 — месяц годовщины). То есть
//!   `house = ((годовой дом − 1 + месяцев_с_годовщины) mod 12) + 1`, где
//!   `месяцев_с_годовщины ∈ 0..=11`. Границы месяцев — те же числа месяца,
//!   что и у наблюдённой годовщины (`29.02 → 28.02` в невисокосный год,
//!   `31-е` число в коротком месяце ограничивается последним днём месяца),
//!   в `00:00 UTC`.
//! * Упрощение: дата рождения берётся в UTC, а не в местной гражданской
//!   зоне. Для рождения около полуночи местного времени UTC-дата может
//!   отличаться от локальной; библиотека не хранит локальную гражданскую
//!   дату отдельно от `Moment`, поэтому профекции считаются строго по UTC.
//! * `lord` — традиционный управитель знака (`sign_lord`): для Скорпиона —
//!   Марс, для Водолея — Сатурн (основные управители; соуправители не
//!   используются).
//!
//! # Период
//!
//! [`ProfectionPeriod`] хранит начало и конец активного периода (годовой
//! годовщины или месячного интервала) как `JulianDate<Utc>` на `00:00 UTC`.
//! Поля `Debug` периода редактируются, чтобы случайное логирование не
//! раскрывало даты пользователя.

use std::fmt;

use genitura_chart::NatalChart;
use genitura_core::{
    ClassicalPlanet, EclipticLongitude, Error, HouseNumber, InputError, JulianDate, Sign, Utc,
};
use genitura_time::{CivilDateTime, civil_from_julian_date, days_in_month, julian_date_from_civil};

/// Уровень профекции.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProfectionLevel {
    /// Годовая профекция (один дом на год).
    #[default]
    Annual,
    /// Месячная профекция (один дом на месяц; отсчёт от годового дома).
    Monthly,
}

/// Опции расчёта профекции.
///
/// Поля приватны; доступны [`ProfectionOptions::new`] и [`Default`]. Пока
/// настраиваемых параметров нет; тип существует для расширяемости API и
/// сериализации конфигурации.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProfectionOptionsRaw", into = "ProfectionOptionsRaw")
)]
pub struct ProfectionOptions {
    _private: (),
}

impl ProfectionOptions {
    /// Опции по умолчанию.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Активный период профекции: интервал `[start_utc, end_utc)` в UTC
/// (`00:00 UTC` границ).
///
/// Инвариант: `start_utc < end_utc`. Ручной [`Debug`] редактирует даты.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProfectionPeriodRaw", into = "ProfectionPeriodRaw")
)]
pub struct ProfectionPeriod {
    start_utc: JulianDate<Utc>,
    end_utc: JulianDate<Utc>,
}

impl ProfectionPeriod {
    fn new(start_utc: JulianDate<Utc>, end_utc: JulianDate<Utc>) -> Result<Self, Error> {
        if start_utc.to_jd() >= end_utc.to_jd() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "profection_period",
                message: "period start must precede period end",
            }));
        }
        Ok(Self { start_utc, end_utc })
    }

    /// Начало периода (`00:00 UTC`).
    pub fn start_utc(&self) -> JulianDate<Utc> {
        self.start_utc
    }

    /// Конец периода (`00:00 UTC`, не включается).
    pub fn end_utc(&self) -> JulianDate<Utc> {
        self.end_utc
    }
}

impl fmt::Debug for ProfectionPeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProfectionPeriod")
            .field("start_utc", &"<redacted>")
            .field("end_utc", &"<redacted>")
            .finish()
    }
}

/// Результат расчёта профекции (годовой или месячной).
///
/// Инварианты: `age_years` — полные годы от UTC-даты рождения до целевой
/// UTC-даты; `house ∈ 1..=12`; `sign` — знак натальной карты,
/// соответствующий дому; `lord = sign_lord(sign)`; `month_index` равен
/// `None` для годовой и `Some(0..=11)` для месячной профекции.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProfectionRaw", into = "ProfectionRaw")
)]
pub struct Profection {
    level: ProfectionLevel,
    age_years: u32,
    month_index: Option<u8>,
    house: HouseNumber,
    sign: Sign,
    lord: Option<ClassicalPlanet>,
    period: ProfectionPeriod,
}

impl fmt::Debug for Profection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Profection")
            .field("level", &self.level)
            .field("age_years", &self.age_years)
            .field("month_index", &self.month_index)
            .field("house", &self.house)
            .field("sign", &self.sign)
            .field("lord", &self.lord)
            .field("period", &self.period)
            .finish()
    }
}

impl Profection {
    /// Уровень профекции (годовая или месячная).
    pub fn level(&self) -> ProfectionLevel {
        self.level
    }

    /// Полное число лет от UTC-даты рождения до целевой UTC-даты.
    pub fn age_years(&self) -> u32 {
        self.age_years
    }

    /// Номер полного месяца от годовщины `0..=11` для месячной профекции;
    /// `None` для годовой.
    pub fn month_index(&self) -> Option<u8> {
        self.month_index
    }

    /// Номер профикционного дома `1..=12`.
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Знак зодиака натальной карты, соответствующий профикционному дому.
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Традиционный управитель знака (Скорпион — Марс, Водолей — Сатурн).
    pub fn lord(&self) -> Option<ClassicalPlanet> {
        self.lord
    }

    /// Активный период профекции.
    pub fn period(&self) -> ProfectionPeriod {
        self.period
    }
}

/// Традиционный управитель знака (основной, без соуправителей).
///
/// Соответствие: Овен — Марс, Телец — Венера, Близнецы — Меркурий, Рак —
/// Луна, Лев — Солнце, Дева — Меркурий, Весы — Венера, Скорпион — Марс,
/// Стрелец — Юпитер, Козерог — Сатурн, Водолей — Сатурн, Рыбы — Юпитер.
/// Для неизвестных будущих вариантов [`Sign`] возвращается `None`.
pub fn sign_lord(sign: Sign) -> Option<ClassicalPlanet> {
    match sign {
        Sign::Aries => Some(ClassicalPlanet::Mars),
        Sign::Taurus => Some(ClassicalPlanet::Venus),
        Sign::Gemini => Some(ClassicalPlanet::Mercury),
        Sign::Cancer => Some(ClassicalPlanet::Moon),
        Sign::Leo => Some(ClassicalPlanet::Sun),
        Sign::Virgo => Some(ClassicalPlanet::Mercury),
        Sign::Libra => Some(ClassicalPlanet::Venus),
        Sign::Scorpio => Some(ClassicalPlanet::Mars),
        Sign::Sagittarius => Some(ClassicalPlanet::Jupiter),
        Sign::Capricorn => Some(ClassicalPlanet::Saturn),
        Sign::Aquarius => Some(ClassicalPlanet::Saturn),
        Sign::Pisces => Some(ClassicalPlanet::Jupiter),
        _ => None,
    }
}

fn profection_date_error(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

fn days_in_month_checked(year: i32, month: u8) -> Result<u8, Error> {
    days_in_month(year, month).ok_or_else(|| {
        profection_date_error(
            "profection.anniversary",
            "anniversary date is not representable in the Gregorian calendar",
        )
    })
}

fn utc_date(year: i32, month: u8, day: u8) -> Result<JulianDate<Utc>, Error> {
    let civil = CivilDateTime::new(year, month, day, 0, 0, 0)?;
    let jd = julian_date_from_civil(&civil);
    JulianDate::<Utc>::from_jd(jd)
}

struct AnnualAnchor {
    age_years: u32,
    start_year: i32,
    start_day: u8,
}

fn annual_anchor(birth: CivilDateTime, target: CivilDateTime) -> Result<AnnualAnchor, Error> {
    if (target.year(), target.month(), target.day()) < (birth.year(), birth.month(), birth.day()) {
        return Err(profection_date_error(
            "profections.target",
            "target UTC date precedes birth UTC date",
        ));
    }

    let mut age = target.year() - birth.year();
    let anniversary_day = birth
        .day()
        .min(days_in_month_checked(target.year(), birth.month())?);
    if (target.month(), target.day()) < (birth.month(), anniversary_day) {
        age -= 1;
    }
    if age < 0 {
        return Err(profection_date_error(
            "profections.target",
            "target UTC date precedes birth UTC date",
        ));
    }
    let start_year = birth.year() + age;
    let start_day = birth
        .day()
        .min(days_in_month_checked(start_year, birth.month())?);
    let age_years = u32::try_from(age)
        .map_err(|_| profection_date_error("profections.age", "age does not fit u32"))?;
    Ok(AnnualAnchor {
        age_years,
        start_year,
        start_day,
    })
}

fn months_since_annual_start(
    birth: CivilDateTime,
    target: CivilDateTime,
    anchor: &AnnualAnchor,
) -> Result<u8, Error> {
    let base_day = birth
        .day()
        .min(days_in_month_checked(anchor.start_year, birth.month())?);
    let reference_day = base_day.min(days_in_month_checked(target.year(), target.month())?);
    let mut months = (target.year() - anchor.start_year) * 12
        + (i32::from(target.month()) - i32::from(birth.month()));
    if target.day() < reference_day {
        months -= 1;
    }
    if !(0..=11).contains(&months) {
        return Err(profection_date_error(
            "profections.month_index",
            "month index must be in 0..=11",
        ));
    }
    u8::try_from(months)
        .map_err(|_| profection_date_error("profections.month_index", "invalid month index"))
}

fn month_anchor(
    year: i32,
    month: u8,
    base_day: u8,
    month_offset: i32,
) -> Result<(i32, u8, u8), Error> {
    let month_index = year
        .checked_mul(12)
        .and_then(|value| value.checked_add(i32::from(month) - 1))
        .and_then(|value| value.checked_add(month_offset))
        .ok_or_else(|| profection_date_error("profection.period", "date overflow"))?;
    let result_year = month_index.div_euclid(12);
    let result_month = u8::try_from(month_index.rem_euclid(12) + 1)
        .map_err(|_| profection_date_error("profection.period", "invalid month"))?;
    let result_day = base_day.min(days_in_month_checked(result_year, result_month)?);
    Ok((result_year, result_month, result_day))
}

fn profection_house_sign(
    natal: &NatalChart,
    house_index: u32,
) -> Result<(HouseNumber, Sign, Option<ClassicalPlanet>), Error> {
    let house_index = house_index % 12;
    let house_number = u8::try_from(house_index + 1)
        .map_err(|_| profection_date_error("profection.house", "invalid house index"))?;
    let house = HouseNumber::new(house_number)?;
    let longitude = EclipticLongitude::from_degrees(
        natal.ascendant().degrees() + 30.0 * f64::from(house_number - 1),
    )?;
    let sign = longitude.sign();
    Ok((house, sign, sign_lord(sign)))
}

fn build_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    level: ProfectionLevel,
) -> Result<Profection, Error> {
    let birth_civil = civil_from_julian_date(natal.moment().utc().to_jd())?;
    let target_civil = civil_from_julian_date(target.to_jd())?;
    let anchor = annual_anchor(birth_civil, target_civil)?;

    match level {
        ProfectionLevel::Annual => {
            let house_index = anchor.age_years % 12;
            let (house, sign, lord) = profection_house_sign(natal, house_index)?;
            let next_year = anchor.start_year.checked_add(1).ok_or_else(|| {
                profection_date_error("profection.period", "anniversary year overflow")
            })?;
            let end_day = birth_civil
                .day()
                .min(days_in_month_checked(next_year, birth_civil.month())?);
            let period = ProfectionPeriod::new(
                utc_date(anchor.start_year, birth_civil.month(), anchor.start_day)?,
                utc_date(next_year, birth_civil.month(), end_day)?,
            )?;
            Ok(Profection {
                level,
                age_years: anchor.age_years,
                month_index: None,
                house,
                sign,
                lord,
                period,
            })
        }
        ProfectionLevel::Monthly => {
            let month_index = months_since_annual_start(birth_civil, target_civil, &anchor)?;
            let annual_index = anchor.age_years % 12;
            let house_index = (annual_index + u32::from(month_index)) % 12;
            let (house, sign, lord) = profection_house_sign(natal, house_index)?;
            let base_day = birth_civil.day().min(days_in_month_checked(
                anchor.start_year,
                birth_civil.month(),
            )?);
            let (start_year, start_month, start_day) = month_anchor(
                anchor.start_year,
                birth_civil.month(),
                base_day,
                i32::from(month_index),
            )?;
            let (end_year, end_month, end_day) = month_anchor(
                anchor.start_year,
                birth_civil.month(),
                base_day,
                i32::from(month_index) + 1,
            )?;
            let period = ProfectionPeriod::new(
                utc_date(start_year, start_month, start_day)?,
                utc_date(end_year, end_month, end_day)?,
            )?;
            Ok(Profection {
                level,
                age_years: anchor.age_years,
                month_index: Some(month_index),
                house,
                sign,
                lord,
                period,
            })
        }
    }
}

/// Годовая профекция на UTC-момент `target`.
///
/// Возраст — полные UTC-годы от даты рождения до даты `target`; дом
/// `(возраст mod 12) + 1`, знак — знак ASC + `(дом − 1) × 30°` в зодиаке
/// натальной карты. См. соглашения в документации модуля.
///
/// # Ошибки
///
/// * [`Error::Input`] — `target` раньше даты рождения по UTC или
///   некорректная календарная дата периода.
/// * [`Error::Time`] — ошибка преобразования юлианской даты в гражданскую.
pub fn annual_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    let _ = options;
    build_profection(natal, target, ProfectionLevel::Annual)
}

/// Месячная профекция на UTC-момент `target`.
///
/// Начинается с годового профикционного дома и продвигается на один дом в
/// месяц от последней годовщины (месяц 0 — месяц годовщины). См. соглашения в
/// документации модуля.
///
/// # Ошибки
///
/// Те же, что у [`annual_profection`].
pub fn monthly_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    let _ = options;
    build_profection(natal, target, ProfectionLevel::Monthly)
}

#[cfg(feature = "serde")]
const PROFECTION_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
fn invalid_profection(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfectionOptionsRaw {}

#[cfg(feature = "serde")]
impl From<ProfectionOptions> for ProfectionOptionsRaw {
    fn from(_options: ProfectionOptions) -> Self {
        Self {}
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProfectionOptionsRaw> for ProfectionOptions {
    type Error = Error;

    fn try_from(_raw: ProfectionOptionsRaw) -> Result<Self, Self::Error> {
        Ok(ProfectionOptions::default())
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfectionPeriodRaw {
    start_utc: JulianDate<Utc>,
    end_utc: JulianDate<Utc>,
}

#[cfg(feature = "serde")]
impl From<ProfectionPeriod> for ProfectionPeriodRaw {
    fn from(period: ProfectionPeriod) -> Self {
        Self {
            start_utc: period.start_utc,
            end_utc: period.end_utc,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProfectionPeriodRaw> for ProfectionPeriod {
    type Error = Error;

    fn try_from(raw: ProfectionPeriodRaw) -> Result<Self, Self::Error> {
        ProfectionPeriod::new(raw.start_utc, raw.end_utc)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfectionRaw {
    schema_version: u32,
    level: ProfectionLevel,
    age_years: u32,
    month_index: genitura_core::serde_helpers::RequiredOption<u8>,
    house: HouseNumber,
    sign: Sign,
    lord: genitura_core::serde_helpers::RequiredOption<ClassicalPlanet>,
    period: ProfectionPeriod,
}

#[cfg(feature = "serde")]
impl From<Profection> for ProfectionRaw {
    fn from(profection: Profection) -> Self {
        Self {
            schema_version: PROFECTION_SCHEMA_VERSION,
            level: profection.level,
            age_years: profection.age_years,
            month_index: genitura_core::serde_helpers::RequiredOption(profection.month_index),
            house: profection.house,
            sign: profection.sign,
            lord: genitura_core::serde_helpers::RequiredOption(profection.lord),
            period: profection.period,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProfectionRaw> for Profection {
    type Error = Error;

    fn try_from(raw: ProfectionRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != PROFECTION_SCHEMA_VERSION {
            return Err(invalid_profection(
                "profection",
                "unsupported schema_version",
            ));
        }
        let month_index = raw.month_index.0;
        if let Some(month_index) = month_index {
            if month_index > 11 {
                return Err(invalid_profection(
                    "profection.month_index",
                    "month index must be in 0..=11",
                ));
            }
        }
        match raw.level {
            ProfectionLevel::Annual => {
                if month_index.is_some() {
                    return Err(invalid_profection(
                        "profection.month_index",
                        "annual profection must not have a month index",
                    ));
                }
            }
            ProfectionLevel::Monthly => {
                if month_index.is_none() {
                    return Err(invalid_profection(
                        "profection.month_index",
                        "monthly profection requires a month index",
                    ));
                }
            }
        }
        let annual_house = u8::try_from(raw.age_years % 12)
            .map_err(|_| invalid_profection("profection.house", "invalid age"))?
            + 1;
        let expected_house = match raw.level {
            ProfectionLevel::Annual => annual_house,
            ProfectionLevel::Monthly => {
                let month_index = month_index.unwrap_or(0);
                (annual_house - 1 + month_index) % 12 + 1
            }
        };
        if raw.house.get() != expected_house {
            return Err(invalid_profection(
                "profection.house",
                "house does not match age, level and month index",
            ));
        }
        if raw.lord.0 != sign_lord(raw.sign) {
            return Err(invalid_profection(
                "profection.lord",
                "lord does not match sign",
            ));
        }
        let duration = raw.period.end_utc.to_jd() - raw.period.start_utc.to_jd();
        match raw.level {
            ProfectionLevel::Annual => {
                if !((365.0 - 1e-6)..=(366.0 + 1e-6)).contains(&duration) {
                    return Err(invalid_profection(
                        "profection.period",
                        "annual profection period must last 365 or 366 days",
                    ));
                }
            }
            ProfectionLevel::Monthly => {
                if !((28.0 - 1e-6)..=(31.0 + 1e-6)).contains(&duration) {
                    return Err(invalid_profection(
                        "profection.period",
                        "monthly profection period must last 28..=31 days",
                    ));
                }
            }
        }
        Ok(Profection {
            level: raw.level,
            age_years: raw.age_years,
            month_index,
            house: raw.house,
            sign: raw.sign,
            lord: raw.lord.0,
            period: raw.period,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_lords_cover_all_signs() {
        let expected = [
            (Sign::Aries, ClassicalPlanet::Mars),
            (Sign::Taurus, ClassicalPlanet::Venus),
            (Sign::Gemini, ClassicalPlanet::Mercury),
            (Sign::Cancer, ClassicalPlanet::Moon),
            (Sign::Leo, ClassicalPlanet::Sun),
            (Sign::Virgo, ClassicalPlanet::Mercury),
            (Sign::Libra, ClassicalPlanet::Venus),
            (Sign::Scorpio, ClassicalPlanet::Mars),
            (Sign::Sagittarius, ClassicalPlanet::Jupiter),
            (Sign::Capricorn, ClassicalPlanet::Saturn),
            (Sign::Aquarius, ClassicalPlanet::Saturn),
            (Sign::Pisces, ClassicalPlanet::Jupiter),
        ];
        for (sign, lord) in expected {
            assert_eq!(sign_lord(sign), Some(lord));
        }
    }
}

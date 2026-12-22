//! Профекции по натальной карте: годовые, месячные, дневные и часовые.
//!
//! # Соглашения
//!
//! * **Опорный знак.** По умолчанию отсчёт ведётся от **знака Асцендента**
//!   натальной карты в выбранном зодиаке карты (`Tropical`, `Sidereal` или
//!   `Draconic`). [`ProfectionAnchor`] позволяет выбрать другую опору:
//!   Асцендент (`Ascendant`, по умолчанию), Луну (`Moon`), Солнце (`Sun`) или
//!   жребий (`Lot(LotKind)`). Если выбранное тело или жребий отсутствует в
//!   [`Positions`](genitura_core::Positions) натальной карты, возвращается
//!   [`Error::Input`] (`field = "profections.anchor"`).
//!   Профекционные дома считаются знаковыми: дом `1` — знак опорной точки,
//!   дом `H` — знак `нормированная(долгота_опоры + (H − 1) × 30°)`. Система
//!   домов натальной карты (Placidus, Whole Sign и т. п.) на выбор знака не
//!   влияет: в классической профекции дома — целознаковые. Для сидерической и
//!   драконической карты знак берётся из уже спроецированных долгот
//!   натальной карты, поэтому смена зодиака меняет знак профекции вместе с
//!   картой.
//! * **Годовая профекция (Annual).** `house = (полных лет mod 12) + 1`,
//!   где 1-й дом — знак опоры. Возраст считается по **UTC-дате** натального
//!   момента (`natal.moment().utc()`) и UTC-дате целевого `target`: полный
//!   год наступает в день годовщины по григорианскому календарю в
//!   `00:00 UTC`. Время суток игнорируется. День рождения 29 февраля в
//!   невисокосный год отмечается 28 февраля (как в солярных возвратах).
//!   Период — `[годовщина, следующая годовщина)` в UTC.
//! * **Месячная профекция (Monthly).** Начинается с годового профикционного
//!   дома и продвигается на один дом вперёд на каждый полный календарный
//!   месяц от последней годовщины (месяц 0 — месяц годовщины): `house =
//!   ((годовой дом − 1 + month_index) mod 12) + 1`, `month_index ∈ 0..=11`.
//!   Границы месяцев — те же числа месяца, что и у наблюдённой годовщины
//!   (`29.02 → 28.02` в невисокосный год, `31-е` число в коротком месяце
//!   ограничивается последним днём месяца), в `00:00 UTC`. Период —
//!   `[начало месяца, начало следующего месяца)`.
//! * **Дневная профекция (Daily).** Начинается с месячного профикционного
//!   дома и продвигается на один дом вперёд на каждый полный UTC-день от
//!   начала текущего месячного профикционного периода: `house = ((месячный
//!   дом − 1 + (day_index mod 12)) mod 12) + 1`, где `day_index` — число
//!   полных UTC-дней от `00:00 UTC` начала текущего месячного периода до
//!   `00:00 UTC` даты `target` (`0..=30`, поскольку месяц профекции длится
//!   28–31 день). Период — `[00:00 UTC целевого дня, 00:00 UTC следующего
//!   дня)`.
//! * **Часовая профекция (Hourly).** Начинается с дневного профикционного
//!   дома и продвигается на один дом вперёд на каждый полный час от начала
//!   текущего дневного периода: `house = ((дневной дом − 1 + (hour_index mod
//!   12)) mod 12) + 1`, где `hour_index` — номер полного UTC-часа от
//!   `00:00 UTC` целевого дня (`0..=23`). Период — `[начало часа, начало
//!   следующего часа)` в UTC.
//! * **Точность границ UTC.** Юлианская дата хранится в `f64` (разрешение
//!   около 40 мкс), поэтому при определении UTC-даты и часа граница
//!   сдвигается на `1 мс` внутрь следующего интервала; это устраняет
//!   ложное попадание в предыдущий час/день из-за округления `f64` и не
//!   влияет на моменты, отстоящие от границы более чем на 1 мс.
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
//! годовщины, месячного интервала, UTC-суток или UTC-часа) как
//! `JulianDate<Utc>`. Поля `Debug` периода редактируются, чтобы случайное
//! логирование не раскрывало даты пользователя.

use std::fmt;

use genitura_chart::NatalChart;
use genitura_core::{
    Body, ChartPoint, ClassicalPlanet, EclipticLongitude, Error, HouseNumber, InputError,
    JulianDate, LotKind, Sign, Utc,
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
    /// Дневная профекция (один дом на сутки; отсчёт от месячного дома).
    Daily,
    /// Часовая профекция (один дом на час; отсчёт от дневного дома).
    Hourly,
}

/// Опорная точка, от знака которой отсчитываются профикционные дома.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProfectionAnchor {
    /// Знак Асцендента натальной карты (по умолчанию).
    #[default]
    Ascendant,
    /// Знак Луны натальной карты.
    Moon,
    /// Знак Солнца натальной карты.
    Sun,
    /// Знак выбранного жребия (`LotKind`) натальной карты.
    Lot(LotKind),
}

/// Опции расчёта профекции.
///
/// Поля приватны; доступны [`ProfectionOptions::new`], builder
/// [`ProfectionOptions::anchor`], геттер [`ProfectionOptions::get_anchor`] и
/// [`Default`] (опора — [`ProfectionAnchor::Ascendant`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProfectionOptionsRaw", into = "ProfectionOptionsRaw")
)]
pub struct ProfectionOptions {
    anchor: ProfectionAnchor,
}

impl ProfectionOptions {
    /// Опции по умолчанию (опора — Асцендент).
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт опорную точку профекции.
    pub fn anchor(mut self, anchor: ProfectionAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Опорная точка профекции.
    pub fn get_anchor(&self) -> ProfectionAnchor {
        self.anchor
    }
}

/// Активный период профекции: полуоткрытый интервал `[start_utc, end_utc)` в UTC.
///
/// Границы: `00:00 UTC` для годовой, месячной и дневной профекции; начало
/// часа (`минуты = секунды = 0`) для часовой профекции. Инвариант:
/// `start_utc < end_utc`. Ручной [`Debug`] редактирует даты.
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

    /// Начало периода.
    pub fn start_utc(&self) -> JulianDate<Utc> {
        self.start_utc
    }

    /// Конец периода (не включается).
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

/// Результат расчёта профекции любого уровня.
///
/// Инварианты: `age_years` — полные годы от UTC-даты рождения до целевой
/// UTC-даты; `house ∈ 1..=12`; `sign` — знак натальной карты,
/// соответствующий дому; `lord = sign_lord(sign)`; `month_index` равен
/// `None` для годовой и `Some(0..=11)` для месячной, дневной и часовой
/// профекции; `day_index` равен `Some(0..=30)` для дневной и часовой и
/// `None` для годовой и месячной; `hour_index` равен `Some(0..=23)` для
/// часовой и `None` для остальных уровней.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProfectionRaw", into = "ProfectionRaw")
)]
pub struct Profection {
    level: ProfectionLevel,
    anchor: ProfectionAnchor,
    age_years: u32,
    month_index: Option<u8>,
    day_index: Option<u8>,
    hour_index: Option<u8>,
    house: HouseNumber,
    sign: Sign,
    lord: Option<ClassicalPlanet>,
    period: ProfectionPeriod,
}

impl fmt::Debug for Profection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Profection")
            .field("level", &self.level)
            .field("anchor", &self.anchor)
            .field("age_years", &self.age_years)
            .field("month_index", &self.month_index)
            .field("day_index", &self.day_index)
            .field("hour_index", &self.hour_index)
            .field("house", &self.house)
            .field("sign", &self.sign)
            .field("lord", &self.lord)
            .field("period", &self.period)
            .finish()
    }
}

impl Profection {
    /// Уровень профекции.
    pub fn level(&self) -> ProfectionLevel {
        self.level
    }

    /// Опорная точка, от которой отсчитаны профикционные дома.
    pub fn anchor(&self) -> ProfectionAnchor {
        self.anchor
    }

    /// Полное число лет от UTC-даты рождения до целевой UTC-даты.
    pub fn age_years(&self) -> u32 {
        self.age_years
    }

    /// Номер полного месяца от годовщины `0..=11` для месячной, дневной и
    /// часовой профекции; `None` для годовой.
    pub fn month_index(&self) -> Option<u8> {
        self.month_index
    }

    /// Номер полного UTC-дня от начала текущего месячного периода `0..=30`
    /// для дневной и часовой профекции; `None` для годовой и месячной.
    pub fn day_index(&self) -> Option<u8> {
        self.day_index
    }

    /// Номер полного UTC-часа от начала текущих суток `0..=23` для часовой
    /// профекции; `None` для остальных уровней.
    pub fn hour_index(&self) -> Option<u8> {
        self.hour_index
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

/// Секунд в сутках.
const SECONDS_PER_DAY: f64 = 86_400.0;
/// Защитный сдвиг (секунды) у границ UTC-суток/часов из-за точности `f64`
/// юлианской даты (~40 мкс).
const UTC_BOUNDARY_EPSILON_SECONDS: f64 = 1.0e-3;
/// Допуск проверки длительности дневного и часового периода (сутки).
#[cfg(feature = "serde")]
const SUBDAY_DURATION_TOLERANCE_DAYS: f64 = 1.0e-8;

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

/// Гражданская UTC-дата-время для момента `jd` с защитным сдвигом у границ
/// (`1 мс`), компенсирующим округление `f64` юлианской даты.
fn utc_civil_at_jd(jd: f64) -> Result<CivilDateTime, Error> {
    civil_from_julian_date(jd + UTC_BOUNDARY_EPSILON_SECONDS / SECONDS_PER_DAY)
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

fn anchor_longitude(
    natal: &NatalChart,
    anchor: ProfectionAnchor,
) -> Result<EclipticLongitude, Error> {
    match anchor {
        ProfectionAnchor::Ascendant => Ok(natal.ascendant()),
        ProfectionAnchor::Moon => natal
            .position(ChartPoint::Body(Body::Moon))
            .map(|position| position.longitude())
            .ok_or_else(|| {
                profection_date_error(
                    "profections.anchor",
                    "Moon is absent from natal chart positions",
                )
            }),
        ProfectionAnchor::Sun => natal
            .position(ChartPoint::Body(Body::Sun))
            .map(|position| position.longitude())
            .ok_or_else(|| {
                profection_date_error(
                    "profections.anchor",
                    "Sun is absent from natal chart positions",
                )
            }),
        ProfectionAnchor::Lot(lot) => natal
            .position(ChartPoint::Lot(lot))
            .map(|position| position.longitude())
            .ok_or_else(|| {
                profection_date_error(
                    "profections.anchor",
                    "lot is absent from natal chart positions",
                )
            }),
    }
}

fn profection_house_sign(
    anchor_longitude: EclipticLongitude,
    house_index: u32,
) -> Result<(HouseNumber, Sign, Option<ClassicalPlanet>), Error> {
    let house_index = house_index % 12;
    let house_number = u8::try_from(house_index + 1)
        .map_err(|_| profection_date_error("profection.house", "invalid house index"))?;
    let house = HouseNumber::new(house_number)?;
    let longitude = EclipticLongitude::from_degrees(
        anchor_longitude.degrees() + 30.0 * f64::from(house_number - 1),
    )?;
    let sign = longitude.sign();
    Ok((house, sign, sign_lord(sign)))
}

fn build_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    level: ProfectionLevel,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    let birth_civil = utc_civil_at_jd(natal.moment().utc().to_jd())?;
    let target_civil = utc_civil_at_jd(target.to_jd())?;
    let annual = annual_anchor(birth_civil, target_civil)?;
    let base_longitude = anchor_longitude(natal, options.get_anchor())?;
    let annual_index = annual.age_years % 12;

    match level {
        ProfectionLevel::Annual => {
            let (house, sign, lord) = profection_house_sign(base_longitude, annual_index)?;
            let next_year = annual.start_year.checked_add(1).ok_or_else(|| {
                profection_date_error("profection.period", "anniversary year overflow")
            })?;
            let end_day = birth_civil
                .day()
                .min(days_in_month_checked(next_year, birth_civil.month())?);
            let period = ProfectionPeriod::new(
                utc_date(annual.start_year, birth_civil.month(), annual.start_day)?,
                utc_date(next_year, birth_civil.month(), end_day)?,
            )?;
            Ok(Profection {
                level,
                anchor: options.get_anchor(),
                age_years: annual.age_years,
                month_index: None,
                day_index: None,
                hour_index: None,
                house,
                sign,
                lord,
                period,
            })
        }
        ProfectionLevel::Monthly => {
            let month_index = months_since_annual_start(birth_civil, target_civil, &annual)?;
            let house_index = (annual_index + u32::from(month_index)) % 12;
            let (house, sign, lord) = profection_house_sign(base_longitude, house_index)?;
            let base_day = birth_civil.day().min(days_in_month_checked(
                annual.start_year,
                birth_civil.month(),
            )?);
            let (start_year, start_month, start_day) = month_anchor(
                annual.start_year,
                birth_civil.month(),
                base_day,
                i32::from(month_index),
            )?;
            let (end_year, end_month, end_day) = month_anchor(
                annual.start_year,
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
                anchor: options.get_anchor(),
                age_years: annual.age_years,
                month_index: Some(month_index),
                day_index: None,
                hour_index: None,
                house,
                sign,
                lord,
                period,
            })
        }
        ProfectionLevel::Daily | ProfectionLevel::Hourly => {
            let month_index = months_since_annual_start(birth_civil, target_civil, &annual)?;
            let monthly_house_index = (annual_index + u32::from(month_index)) % 12;
            let base_day = birth_civil.day().min(days_in_month_checked(
                annual.start_year,
                birth_civil.month(),
            )?);
            let (month_start_year, month_start_month, month_start_day) = month_anchor(
                annual.start_year,
                birth_civil.month(),
                base_day,
                i32::from(month_index),
            )?;
            let month_start_jd =
                utc_date(month_start_year, month_start_month, month_start_day)?.to_jd();
            let target_date_jd = utc_date(
                target_civil.year(),
                target_civil.month(),
                target_civil.day(),
            )?
            .to_jd();
            let day_difference = (target_date_jd - month_start_jd).round();
            if !(0.0..=30.0).contains(&day_difference) {
                return Err(profection_date_error(
                    "profections.day_index",
                    "day index must be in 0..=30",
                ));
            }
            let day_index = day_difference as u8;
            let daily_house_index = (monthly_house_index + u32::from(day_index % 12)) % 12;

            if matches!(level, ProfectionLevel::Daily) {
                let (house, sign, lord) = profection_house_sign(base_longitude, daily_house_index)?;
                let start = utc_date(
                    target_civil.year(),
                    target_civil.month(),
                    target_civil.day(),
                )?;
                let end = JulianDate::<Utc>::from_jd(start.to_jd() + 1.0)?;
                let period = ProfectionPeriod::new(start, end)?;
                Ok(Profection {
                    level,
                    anchor: options.get_anchor(),
                    age_years: annual.age_years,
                    month_index: Some(month_index),
                    day_index: Some(day_index),
                    hour_index: None,
                    house,
                    sign,
                    lord,
                    period,
                })
            } else {
                let hour_index = target_civil.hour();
                if hour_index > 23 {
                    return Err(profection_date_error(
                        "profections.hour_index",
                        "hour index must be in 0..=23",
                    ));
                }
                let hourly_house_index = (daily_house_index + u32::from(hour_index % 12)) % 12;
                let (house, sign, lord) =
                    profection_house_sign(base_longitude, hourly_house_index)?;
                let start_civil = CivilDateTime::new(
                    target_civil.year(),
                    target_civil.month(),
                    target_civil.day(),
                    hour_index,
                    0,
                    0,
                )?;
                let start_jd = julian_date_from_civil(&start_civil);
                let start = JulianDate::<Utc>::from_jd(start_jd)?;
                let end_jd = if hour_index == 23 {
                    utc_date(
                        target_civil.year(),
                        target_civil.month(),
                        target_civil.day(),
                    )?
                    .to_jd()
                        + 1.0
                } else {
                    let end_civil = CivilDateTime::new(
                        target_civil.year(),
                        target_civil.month(),
                        target_civil.day(),
                        hour_index + 1,
                        0,
                        0,
                    )?;
                    julian_date_from_civil(&end_civil)
                };
                let end = JulianDate::<Utc>::from_jd(end_jd)?;
                let period = ProfectionPeriod::new(start, end)?;
                Ok(Profection {
                    level,
                    anchor: options.get_anchor(),
                    age_years: annual.age_years,
                    month_index: Some(month_index),
                    day_index: Some(day_index),
                    hour_index: Some(hour_index),
                    house,
                    sign,
                    lord,
                    period,
                })
            }
        }
    }
}

/// Профекция заданного уровня на UTC-момент `target`.
///
/// См. соглашения в документации модуля.
///
/// # Ошибки
///
/// * [`Error::Input`] — `target` раньше даты рождения по UTC, выбранная
///   опорная точка отсутствует в позициях натальной карты
///   (`field = "profections.anchor"`) или некорректная календарная дата
///   периода.
/// * [`Error::Time`] — ошибка преобразования юлианской даты в гражданскую.
pub fn profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    level: ProfectionLevel,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    build_profection(natal, target, level, options)
}

/// Годовая профекция на UTC-момент `target`.
///
/// Возраст — полные UTC-годы от даты рождения до даты `target`; дом
/// `(возраст mod 12) + 1`, знак — знак опорной точки (по умолчанию ASC) +
/// `(дом − 1) × 30°` в зодиаке натальной карты. См. соглашения в
/// документации модуля.
///
/// # Ошибки
///
/// * [`Error::Input`] — `target` раньше даты рождения по UTC, опорная точка
///   отсутствует в позициях карты или некорректная календарная дата периода.
/// * [`Error::Time`] — ошибка преобразования юлианской даты в гражданскую.
pub fn annual_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    profection(natal, target, ProfectionLevel::Annual, options)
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
    profection(natal, target, ProfectionLevel::Monthly, options)
}

/// Дневная профекция на UTC-момент `target`.
///
/// Начинается с месячного профикционного дома и продвигается на один дом на
/// каждый полный UTC-день от начала текущего месячного периода. Период —
/// `[00:00 UTC целевого дня, 00:00 UTC следующего дня)`. См. соглашения в
/// документации модуля.
///
/// # Ошибки
///
/// Те же, что у [`annual_profection`].
pub fn daily_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    profection(natal, target, ProfectionLevel::Daily, options)
}

/// Часовая профекция на UTC-момент `target`.
///
/// Начинается с дневного профикционного дома и продвигается на один дом на
/// каждый полный час от начала текущих UTC-суток. Период — `[начало часа,
/// начало следующего часа)`. См. соглашения в документации модуля.
///
/// # Ошибки
///
/// Те же, что у [`annual_profection`].
pub fn hourly_profection(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    options: &ProfectionOptions,
) -> Result<Profection, Error> {
    profection(natal, target, ProfectionLevel::Hourly, options)
}

#[cfg(feature = "serde")]
const PROFECTION_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
fn invalid_profection(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
fn anchor_is_default(anchor: &ProfectionAnchor) -> bool {
    matches!(anchor, ProfectionAnchor::Ascendant)
}

#[cfg(feature = "serde")]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfectionOptionsRaw {
    /// Необязательное поле для обратной совместимости: старый JSON `{}`
    /// читается как опора `Ascendant`.
    #[serde(default, skip_serializing_if = "anchor_is_default")]
    anchor: ProfectionAnchor,
}

#[cfg(feature = "serde")]
impl From<ProfectionOptions> for ProfectionOptionsRaw {
    fn from(options: ProfectionOptions) -> Self {
        Self {
            anchor: options.anchor,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProfectionOptionsRaw> for ProfectionOptions {
    type Error = Error;

    fn try_from(raw: ProfectionOptionsRaw) -> Result<Self, Self::Error> {
        Ok(ProfectionOptions { anchor: raw.anchor })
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
    #[serde(default)]
    anchor: ProfectionAnchor,
    age_years: u32,
    month_index: genitura_core::serde_helpers::RequiredOption<u8>,
    house: HouseNumber,
    sign: Sign,
    lord: genitura_core::serde_helpers::RequiredOption<ClassicalPlanet>,
    #[serde(default)]
    day_index: Option<u8>,
    #[serde(default)]
    hour_index: Option<u8>,
    period: ProfectionPeriod,
}

#[cfg(feature = "serde")]
impl From<Profection> for ProfectionRaw {
    fn from(profection: Profection) -> Self {
        Self {
            schema_version: PROFECTION_SCHEMA_VERSION,
            level: profection.level,
            anchor: profection.anchor,
            age_years: profection.age_years,
            month_index: genitura_core::serde_helpers::RequiredOption(profection.month_index),
            house: profection.house,
            sign: profection.sign,
            lord: genitura_core::serde_helpers::RequiredOption(profection.lord),
            day_index: profection.day_index,
            hour_index: profection.hour_index,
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
        if let Some(day_index) = raw.day_index {
            if day_index > 30 {
                return Err(invalid_profection(
                    "profection.day_index",
                    "day index must be in 0..=30",
                ));
            }
        }
        if let Some(hour_index) = raw.hour_index {
            if hour_index > 23 {
                return Err(invalid_profection(
                    "profection.hour_index",
                    "hour index must be in 0..=23",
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
                if raw.day_index.is_some() || raw.hour_index.is_some() {
                    return Err(invalid_profection(
                        "profection.day_index",
                        "annual profection must not have day or hour indices",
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
                if raw.day_index.is_some() || raw.hour_index.is_some() {
                    return Err(invalid_profection(
                        "profection.day_index",
                        "monthly profection must not have day or hour indices",
                    ));
                }
            }
            ProfectionLevel::Daily => {
                if month_index.is_none() || raw.day_index.is_none() {
                    return Err(invalid_profection(
                        "profection.day_index",
                        "daily profection requires month and day indices",
                    ));
                }
                if raw.hour_index.is_some() {
                    return Err(invalid_profection(
                        "profection.hour_index",
                        "daily profection must not have an hour index",
                    ));
                }
            }
            ProfectionLevel::Hourly => {
                if month_index.is_none() || raw.day_index.is_none() || raw.hour_index.is_none() {
                    return Err(invalid_profection(
                        "profection.hour_index",
                        "hourly profection requires month, day and hour indices",
                    ));
                }
            }
        }
        let annual_house = u8::try_from(raw.age_years % 12)
            .map_err(|_| invalid_profection("profection.house", "invalid age"))?
            + 1;
        let monthly_house = match raw.level {
            ProfectionLevel::Annual => annual_house,
            _ => {
                let month_index = month_index.unwrap_or(0);
                (annual_house - 1 + month_index) % 12 + 1
            }
        };
        let daily_house = match raw.level {
            ProfectionLevel::Annual | ProfectionLevel::Monthly => monthly_house,
            ProfectionLevel::Daily | ProfectionLevel::Hourly => {
                let day_index = raw.day_index.unwrap_or(0);
                (monthly_house - 1 + day_index % 12) % 12 + 1
            }
        };
        let expected_house = match raw.level {
            ProfectionLevel::Annual | ProfectionLevel::Monthly | ProfectionLevel::Daily => {
                daily_house
            }
            ProfectionLevel::Hourly => {
                let hour_index = raw.hour_index.unwrap_or(0);
                (daily_house - 1 + hour_index % 12) % 12 + 1
            }
        };
        if raw.house.get() != expected_house {
            return Err(invalid_profection(
                "profection.house",
                "house does not match age, level and indices",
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
            ProfectionLevel::Daily => {
                if (duration - 1.0).abs() > SUBDAY_DURATION_TOLERANCE_DAYS {
                    return Err(invalid_profection(
                        "profection.period",
                        "daily profection period must last 1 day",
                    ));
                }
            }
            ProfectionLevel::Hourly => {
                if (duration - 1.0 / 24.0).abs() > SUBDAY_DURATION_TOLERANCE_DAYS {
                    return Err(invalid_profection(
                        "profection.period",
                        "hourly profection period must last 1 hour",
                    ));
                }
            }
        }
        Ok(Profection {
            level: raw.level,
            anchor: raw.anchor,
            age_years: raw.age_years,
            month_index,
            day_index: raw.day_index,
            hour_index: raw.hour_index,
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

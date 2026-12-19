//! Вторичные прогрессии и солнечные дуги (дирекции).
//!
//! # Формула вторичных прогрессий
//!
//! Используется классическое правило «1 день = 1 год»:
//!
//! ```text
//! age_years = (jd_target_utc − jd_birth_utc) / year_length_days
//! jd_progressed_utc = jd_birth_utc + age_years
//!                    = jd_birth_utc + (jd_target_utc − jd_birth_utc) / year_length_days
//! ```
//!
//! [`ProgressionYearLength::Tropical`] (по умолчанию) задаёт средний
//! тропический год 365.24219 суток, [`ProgressionYearLength::Julian`] — юлианский
//! год 365.25 суток. При `target = birth + 30` тропических лет прогрессированный
//! момент равен `birth + 30` суток ровно (для обоих вариантов длины года, если
//! интервал `target − birth` равен `30 × year_length_days`).
//!
//! # Позиции, дома и углы
//!
//! * Позиции прогрессированных тел считаются на прогрессированный момент в
//!   зодиаке натальной карты. Для сидерической карты тропические долготы
//!   проецируются вычитанием истинной айанамши **на прогрессированный момент**;
//!   для драконической — вычитанием долготы Северного лунного узла (среднего
//!   или истинного) **на прогрессированный момент**.
//! * По умолчанию позиции геоцентрические; явная опция
//!   [`PositionFrame::ApparentTopocentric`] использует наблюдателя натальной
//!   карты (место рождения).
//! * [`ProgressedAngles::None`] (по умолчанию) не считает углы и дома.
//! * [`ProgressedAngles::SolarArc`] сдвигает натальные ASC и MC на солнечную
//!   дугу (разность прогрессированного и натального Солнца в зодиаке
//!   натальной карты), противоположные углы — на `+180°`.
//! * [`ProgressedAngles::Naibod`] сдвигает натальные ASC и MC на
//!   `0.9856° × age_years` (Найбодова мера).
//! * [`ProgressedAngles::DailyHouses`] считает углы и дома на прогрессированный
//!   момент на месте рождения в системе домов и политике fallback натальной
//!   карты (для драконического зодиака — с узлом на прогрессированный момент).
//!
//! # Солнечные дуги
//!
//! Дуга солнечной дирекции — разность долгот прогрессированного Солнца (по
//! вторичным прогрессиям) и натального Солнца в зодиаке натальной карты,
//! нормализованная в `[0, 360)`: для драконического зодиака оба Солнца
//! берутся в драконическом зодиаке своего момента (прогрессированное — с
//! узлом на прогрессированный момент, натальное — с узлом натального
//! момента), как и для сидерического зодиака. Все натальные позиции смещаются на эту дугу; широта сохраняется,
//! скорость/расстояние/направление обнуляются, origin — `Derived`. Аспекты
//! считаются между дирекционными точками по [`AspectOptions`] с правилами
//! участия точек как в `NatalChart` и детерминированной сортировкой.

use std::fmt;

use genitura_astro::apparent_position;
use genitura_chart::{
    NatalChart, angles_with_ephemeris as chart_angles, houses_with_ephemeris as chart_houses,
};
use genitura_core::{
    Aspect, AspectOptions, AyanamshaValue, Body, ChartPoint, EclipticLongitude, EphemerisPoint,
    Error, HouseOptions, Houses, InputError, JulianDate, PointSet, PositionFrame, PositionOrigin,
    Utc, Zodiac,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::util::{
    PredictivePosition, compute_point_aspects, compute_predictive_positions, frame_settings,
    natal_body_longitude, normalize_degrees_360, project_longitude, zodiac_projection,
};
#[cfg(feature = "serde")]
use crate::util::{aspect_kind_order, separation_degrees};

/// Длина среднего тропического года в сутках (365.24219).
pub const TROPICAL_PROGRESSION_YEAR_DAYS: f64 = 365.242_19;
/// Длина юлианского года в сутках (365.25).
pub const JULIAN_PROGRESSION_YEAR_DAYS: f64 = 365.25;
/// Найбодова скорость прогрессии MC/ASC: `0.9856°` в год.
pub const NAIBOD_DEGREES_PER_YEAR: f64 = 0.9856;

/// Длина года для вторичных прогрессий.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProgressionYearLength {
    /// Средний тропический год: 365.24219 суток (по умолчанию).
    #[default]
    Tropical,
    /// Юлианский год: 365.25 суток.
    Julian,
}

impl ProgressionYearLength {
    /// Длина года в сутках.
    pub const fn days(self) -> f64 {
        match self {
            Self::Tropical => TROPICAL_PROGRESSION_YEAR_DAYS,
            Self::Julian => JULIAN_PROGRESSION_YEAR_DAYS,
        }
    }
}

/// Способ расчёта углов и домов прогрессированной карты.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProgressedAngles {
    /// Углы и дома не рассчитываются (по умолчанию).
    #[default]
    None,
    /// Натальные ASC/MC + солнечная дуга (прогрессированное Солнце −
    /// натальное Солнце).
    SolarArc,
    /// Натальные ASC/MC + `0.9856° × возраст в годах`.
    Naibod,
    /// Углы и дома на прогрессированный момент на месте рождения.
    DailyHouses,
}

/// Прогрессированные углы карты (ASC, MC и противоположные точки).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        try_from = "ProgressedAngleValuesRaw",
        into = "ProgressedAngleValuesRaw"
    )
)]
pub struct ProgressedAngleValues {
    ascendant: EclipticLongitude,
    midheaven: EclipticLongitude,
    descendant: EclipticLongitude,
    imum_coeli: EclipticLongitude,
}

impl ProgressedAngleValues {
    fn from_asc_mc(
        ascendant: EclipticLongitude,
        midheaven: EclipticLongitude,
    ) -> Result<Self, Error> {
        let descendant = EclipticLongitude::from_degrees(ascendant.degrees() + 180.0)?;
        let imum_coeli = EclipticLongitude::from_degrees(midheaven.degrees() + 180.0)?;
        Ok(Self {
            ascendant,
            midheaven,
            descendant,
            imum_coeli,
        })
    }

    /// Асцендент.
    pub fn ascendant(&self) -> EclipticLongitude {
        self.ascendant
    }

    /// Середина неба (MC).
    pub fn midheaven(&self) -> EclipticLongitude {
        self.midheaven
    }

    /// Десцендент (`ASC + 180°`).
    pub fn descendant(&self) -> EclipticLongitude {
        self.descendant
    }

    /// Основание неба (`MC + 180°`).
    pub fn imum_coeli(&self) -> EclipticLongitude {
        self.imum_coeli
    }
}

/// Опции вторичных прогрессий.
///
/// Поля приватны; доступны builder-методы и геттеры.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ProgressionOptions {
    year_length: ProgressionYearLength,
    points: PointSet,
    frame: PositionFrame,
    angles: ProgressedAngles,
}

impl ProgressionOptions {
    /// Опции по умолчанию: тропический год, тела Солнце…Нептун (без Плутона,
    /// без узлов и Лилит), геоцентрические позиции, без углов/домов.
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт длину года прогрессии.
    pub fn year_length(mut self, year_length: ProgressionYearLength) -> Self {
        self.year_length = year_length;
        self
    }

    /// Задаёт набор прогрессируемых точек.
    pub fn points(mut self, points: PointSet) -> Self {
        self.points = points;
        self
    }

    /// Задаёт систему позиций (гео-/топоцентрическую).
    pub fn frame(mut self, frame: PositionFrame) -> Self {
        self.frame = frame;
        self
    }

    /// Задаёт способ расчёта углов и домов.
    pub fn angles(mut self, angles: ProgressedAngles) -> Self {
        self.angles = angles;
        self
    }

    /// Длина года прогрессии.
    pub fn get_year_length(&self) -> ProgressionYearLength {
        self.year_length
    }

    /// Набор прогрессируемых точек.
    pub fn get_points(&self) -> PointSet {
        self.points
    }

    /// Система позиций.
    pub fn get_frame(&self) -> PositionFrame {
        self.frame
    }

    /// Способ расчёта углов и домов.
    pub fn get_angles(&self) -> ProgressedAngles {
        self.angles
    }
}

impl Default for ProgressionOptions {
    fn default() -> Self {
        Self {
            year_length: ProgressionYearLength::Tropical,
            points: PointSet::all_bodies().without(EphemerisPoint::Body(Body::Pluto)),
            frame: PositionFrame::ApparentGeocentric,
            angles: ProgressedAngles::None,
        }
    }
}

/// Прогрессированная карта (вторичные прогрессии).
///
/// Ручной [`Debug`] редактирует прогрессированный момент.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProgressedChartRaw", into = "ProgressedChartRaw")
)]
pub struct ProgressedChart {
    moment: Moment,
    age_years: f64,
    zodiac: Zodiac,
    frame: PositionFrame,
    ayanamsha: Option<AyanamshaValue>,
    positions: Vec<PredictivePosition>,
    angles: Option<ProgressedAngleValues>,
    houses: Option<Houses>,
    angles_mode: ProgressedAngles,
}

impl fmt::Debug for ProgressedChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProgressedChart")
            .field("moment", &"<redacted>")
            .field("age_years", &self.age_years)
            .field("zodiac", &self.zodiac)
            .field("frame", &self.frame)
            .field("angles_mode", &self.angles_mode)
            .field("positions_count", &self.positions.len())
            .field("has_houses", &self.houses.is_some())
            .finish()
    }
}

impl ProgressedChart {
    /// Прогрессированный момент времени (UTC-шкала разрешена через
    /// [`Moment::from_utc`]).
    pub fn moment(&self) -> &Moment {
        &self.moment
    }

    /// Возраст в годах (для длины года из [`ProgressionOptions`]).
    pub fn age_years(&self) -> f64 {
        self.age_years
    }

    /// Зодиак карты (совпадает с зодиаком натальной карты).
    pub fn zodiac(&self) -> Zodiac {
        self.zodiac
    }

    /// Система позиций прогрессированных тел.
    pub fn frame(&self) -> PositionFrame {
        self.frame
    }

    /// Значение истинной айанамши на прогрессированный момент для
    /// сидерического зодиака; `None` для тропического и драконического.
    pub fn ayanamsha(&self) -> Option<AyanamshaValue> {
        self.ayanamsha
    }

    /// Прогрессированные позиции в каноническом порядке [`ChartPoint`].
    pub fn positions(&self) -> &[PredictivePosition] {
        &self.positions
    }

    /// Позиция указанной прогрессированной точки, если она рассчитана.
    pub fn position(&self, point: ChartPoint) -> Option<&PredictivePosition> {
        self.positions
            .iter()
            .find(|position| position.point() == point)
    }

    /// Прогрессированные углы, если они запрошены.
    pub fn angles(&self) -> Option<ProgressedAngleValues> {
        self.angles
    }

    /// Дома на прогрессированный момент; присутствуют только при
    /// [`ProgressedAngles::DailyHouses`].
    pub fn houses(&self) -> Option<&Houses> {
        self.houses.as_ref()
    }

    /// Использованный способ расчёта углов/домов.
    pub fn angles_mode(&self) -> ProgressedAngles {
        self.angles_mode
    }
}

/// Опции солнечных дирекций (солнечных дуг).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SolarArcOptions {
    year_length: ProgressionYearLength,
    aspects: AspectOptions,
}

impl SolarArcOptions {
    /// Опции по умолчанию: тропический год, мажорные аспекты.
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт длину года прогрессии для расчёта прогрессированного Солнца.
    pub fn year_length(mut self, year_length: ProgressionYearLength) -> Self {
        self.year_length = year_length;
        self
    }

    /// Задаёт опции аспектов между дирекционными точками.
    pub fn aspects(mut self, aspects: AspectOptions) -> Self {
        self.aspects = aspects;
        self
    }

    /// Длина года прогрессии.
    pub fn get_year_length(&self) -> ProgressionYearLength {
        self.year_length
    }

    /// Опции аспектов.
    pub fn get_aspects(&self) -> &AspectOptions {
        &self.aspects
    }
}

impl Default for SolarArcOptions {
    fn default() -> Self {
        Self {
            year_length: ProgressionYearLength::Tropical,
            aspects: AspectOptions::major(),
        }
    }
}

/// Карта солнечных дирекций (солнечных дуг).
///
/// Ручной [`Debug`] печатает только счётчики и зодиак.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "DirectedChartRaw", into = "DirectedChartRaw")
)]
pub struct DirectedChart {
    arc_degrees: f64,
    zodiac: Zodiac,
    positions: Vec<PredictivePosition>,
    aspects: Vec<Aspect>,
}

impl fmt::Debug for DirectedChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirectedChart")
            .field("zodiac", &self.zodiac)
            .field("positions_count", &self.positions.len())
            .field("aspects_count", &self.aspects.len())
            .finish()
    }
}

impl DirectedChart {
    /// Дуга дирекции в градусах в `[0, 360)`.
    pub fn arc_degrees(&self) -> f64 {
        self.arc_degrees
    }

    /// Зодиак карты (совпадает с зодиаком натальной карты).
    pub fn zodiac(&self) -> Zodiac {
        self.zodiac
    }

    /// Дирекционные позиции (все натальные позиции, смещённые на дугу).
    pub fn positions(&self) -> &[PredictivePosition] {
        &self.positions
    }

    /// Позиция указанной дирекционной точки.
    pub fn position(&self, point: ChartPoint) -> Option<&PredictivePosition> {
        self.positions
            .iter()
            .find(|position| position.point() == point)
    }

    /// Аспекты между дирекционными точками.
    pub fn aspects(&self) -> &[Aspect] {
        &self.aspects
    }
}

fn progressed_moment_and_age(
    natal: &NatalChart,
    target: JulianDate<Utc>,
    year_length: ProgressionYearLength,
) -> Result<(Moment, f64), Error> {
    let year_days = year_length.days();
    if !year_days.is_finite() || year_days <= 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "progression_year_length",
            message: "year length must be finite and positive",
        }));
    }
    let birth_jd = natal.moment().utc().to_jd();
    let target_jd = target.to_jd();
    let interval = target_jd - birth_jd;
    if !interval.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "progression_interval_days",
        }));
    }
    let age_years = interval / year_days;
    if !age_years.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "progression_age_years",
        }));
    }
    let progressed_jd = birth_jd + age_years;
    if !progressed_jd.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "progressed_julian_date",
        }));
    }
    let progressed_utc = JulianDate::<Utc>::from_jd(progressed_jd)?;
    let moment = Moment::from_utc(progressed_utc)?;
    Ok((moment, age_years))
}

fn shift_natal_angles(
    natal: &NatalChart,
    arc_degrees: f64,
) -> Result<ProgressedAngleValues, Error> {
    let ascendant = EclipticLongitude::from_degrees(natal.ascendant().degrees() + arc_degrees)?;
    let midheaven = EclipticLongitude::from_degrees(natal.midheaven().degrees() + arc_degrees)?;
    ProgressedAngleValues::from_asc_mc(ascendant, midheaven)
}

fn solar_arc_degrees(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    progressed_moment: &Moment,
) -> Result<f64, Error> {
    let zodiac = natal.zodiac();
    let (_, offset_deg) = zodiac_projection(ephemeris, zodiac, progressed_moment)?;
    let progressed_sun_tropical =
        apparent_position(ephemeris, progressed_moment, None, Body::Sun)?.longitude();
    let progressed_sun = project_longitude(progressed_sun_tropical, offset_deg)?;
    let natal_sun = natal_body_longitude(natal, ephemeris, Body::Sun)?;
    let arc = normalize_degrees_360(progressed_sun.degrees() - natal_sun.degrees());
    if !arc.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "solar_arc_degrees",
        }));
    }
    Ok(arc)
}

/// Рассчитывает вторичные прогрессии на момент `target` (UTC).
///
/// Прогрессированный момент получается по формуле
/// `jd_prog = jd_birth + (jd_target − jd_birth) / year_length_days` и
/// разрешается через [`Moment::from_utc`]; выход за гарантированный диапазон
/// даёт типизированную ошибку времени/диапазона.
///
/// # Ошибки
///
/// Ошибки времени/диапазона, эфемериды, домов (для
/// [`ProgressedAngles::DailyHouses`]) и входных данных пробрасываются.
pub fn secondary_progressions(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    target: JulianDate<Utc>,
    options: &ProgressionOptions,
) -> Result<ProgressedChart, Error> {
    let (progressed_moment, age_years) =
        progressed_moment_and_age(natal, target, options.get_year_length())?;
    let zodiac = natal.zodiac();
    let (ayanamsha, offset_deg) = zodiac_projection(ephemeris, zodiac, &progressed_moment)?;
    let frame = options.get_frame();
    let (frame_observer, frame_origin) = frame_settings(frame, None, natal.birth().observer())?;
    let positions = compute_predictive_positions(
        ephemeris,
        &progressed_moment,
        options.get_points(),
        frame_observer,
        frame_origin,
        offset_deg,
        natal.options().get_selena_convention(),
    )?;

    let (angles, houses) = match options.get_angles() {
        ProgressedAngles::None => (None, None),
        ProgressedAngles::SolarArc => {
            let arc = solar_arc_degrees(natal, ephemeris, &progressed_moment)?;
            (Some(shift_natal_angles(natal, arc)?), None)
        }
        ProgressedAngles::Naibod => {
            let arc = NAIBOD_DEGREES_PER_YEAR * age_years;
            (Some(shift_natal_angles(natal, arc)?), None)
        }
        ProgressedAngles::DailyHouses => {
            let observer = natal.birth().observer();
            let angles = chart_angles(ephemeris, &progressed_moment, observer, zodiac)?;
            let values =
                ProgressedAngleValues::from_asc_mc(angles.ascendant(), angles.midheaven())?;
            let house_options = HouseOptions {
                system: natal.options().get_house_system(),
                fallback: natal.options().get_house_fallback(),
            };
            let houses = chart_houses(
                ephemeris,
                &progressed_moment,
                observer,
                zodiac,
                &house_options,
            )?
            .value;
            (Some(values), Some(houses))
        }
    };

    Ok(ProgressedChart {
        moment: progressed_moment,
        age_years,
        zodiac,
        frame,
        ayanamsha,
        positions,
        angles,
        houses,
        angles_mode: options.get_angles(),
    })
}

/// Рассчитывает вторичные прогрессии по разрешённому моменту [`Moment`].
///
/// Эквивалентно [`secondary_progressions`] с `target.utc()`.
pub fn secondary_progressions_at(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    target: &Moment,
    options: &ProgressionOptions,
) -> Result<ProgressedChart, Error> {
    secondary_progressions(natal, ephemeris, target.utc(), options)
}

/// Рассчитывает солнечные дирекции (солнечные дуги) на момент `target` (UTC).
///
/// Дуга равна `нормированная(прогрессированное Солнце − натальное Солнце)` в
/// зодиаке натальной карты; все натальные позиции смещаются на дугу.
/// Аспекты считаются между дирекционными точками по
/// [`SolarArcOptions::get_aspects`].
pub fn solar_arc_directions(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    target: JulianDate<Utc>,
    options: &SolarArcOptions,
) -> Result<DirectedChart, Error> {
    let (progressed_moment, _age_years) =
        progressed_moment_and_age(natal, target, options.get_year_length())?;
    let arc_degrees = solar_arc_degrees(natal, ephemeris, &progressed_moment)?;

    let mut positions = Vec::with_capacity(natal.positions().len());
    for position in natal.positions().iter() {
        let longitude =
            EclipticLongitude::from_degrees(position.longitude().degrees() + arc_degrees)?;
        positions.push(PredictivePosition::new(
            position.point(),
            longitude,
            position.latitude(),
            None,
            None,
            None,
            PositionOrigin::Derived,
        )?);
    }

    let entries: Vec<(ChartPoint, EclipticLongitude)> = positions
        .iter()
        .map(|position| (position.point(), position.longitude()))
        .collect();
    let aspects = compute_point_aspects(&entries, options.get_aspects())?;

    Ok(DirectedChart {
        arc_degrees,
        zodiac: natal.zodiac(),
        positions,
        aspects,
    })
}

/// Рассчитывает солнечные дирекции по разрешённому моменту [`Moment`].
///
/// Эквивалентно [`solar_arc_directions`] с `target.utc()`.
pub fn solar_arc_directions_at(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    target: &Moment,
    options: &SolarArcOptions,
) -> Result<DirectedChart, Error> {
    solar_arc_directions(natal, ephemeris, target.utc(), options)
}

#[cfg(feature = "serde")]
const PROGRESSED_CHART_SCHEMA_VERSION: u32 = 1;
#[cfg(feature = "serde")]
const DIRECTED_CHART_SCHEMA_VERSION: u32 = 1;
#[cfg(feature = "serde")]
const MAX_PROGRESSED_POSITIONS: usize = 17;
#[cfg(feature = "serde")]
const MAX_DIRECTED_POSITIONS: usize = 30;
#[cfg(feature = "serde")]
const MAX_DIRECTED_ASPECTS: usize = 30 * 29 / 2 * 11;

#[cfg(feature = "serde")]
fn invalid_progression(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProgressedAngleValuesRaw {
    ascendant: EclipticLongitude,
    midheaven: EclipticLongitude,
    descendant: EclipticLongitude,
    imum_coeli: EclipticLongitude,
}

#[cfg(feature = "serde")]
impl From<ProgressedAngleValues> for ProgressedAngleValuesRaw {
    fn from(values: ProgressedAngleValues) -> Self {
        Self {
            ascendant: values.ascendant,
            midheaven: values.midheaven,
            descendant: values.descendant,
            imum_coeli: values.imum_coeli,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProgressedAngleValuesRaw> for ProgressedAngleValues {
    type Error = Error;

    fn try_from(raw: ProgressedAngleValuesRaw) -> Result<Self, Self::Error> {
        let expected = ProgressedAngleValues::from_asc_mc(raw.ascendant, raw.midheaven)?;
        if expected.ascendant() != raw.ascendant
            || expected.midheaven() != raw.midheaven
            || expected.descendant() != raw.descendant
            || expected.imum_coeli() != raw.imum_coeli
        {
            return Err(invalid_progression(
                "progressed_angle_values",
                "opposite angles do not match ascendant/midheaven",
            ));
        }
        Ok(expected)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProgressedChartRaw {
    schema_version: u32,
    moment: Moment,
    age_years: f64,
    zodiac: Zodiac,
    frame: PositionFrame,
    ayanamsha: genitura_core::serde_helpers::RequiredOption<AyanamshaValue>,
    positions: Vec<PredictivePosition>,
    angles: genitura_core::serde_helpers::RequiredOption<ProgressedAngleValues>,
    houses: genitura_core::serde_helpers::RequiredOption<Houses>,
    angles_mode: ProgressedAngles,
}

#[cfg(feature = "serde")]
impl From<ProgressedChart> for ProgressedChartRaw {
    fn from(chart: ProgressedChart) -> Self {
        Self {
            schema_version: PROGRESSED_CHART_SCHEMA_VERSION,
            moment: chart.moment,
            age_years: chart.age_years,
            zodiac: chart.zodiac,
            frame: chart.frame,
            ayanamsha: genitura_core::serde_helpers::RequiredOption(chart.ayanamsha),
            positions: chart.positions,
            angles: genitura_core::serde_helpers::RequiredOption(chart.angles),
            houses: genitura_core::serde_helpers::RequiredOption(chart.houses),
            angles_mode: chart.angles_mode,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProgressedChartRaw> for ProgressedChart {
    type Error = Error;

    fn try_from(raw: ProgressedChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != PROGRESSED_CHART_SCHEMA_VERSION {
            return Err(invalid_progression(
                "progressed_chart",
                "unsupported schema_version",
            ));
        }
        if !raw.age_years.is_finite() {
            return Err(invalid_progression(
                "progressed_chart.age_years",
                "age must be finite",
            ));
        }
        let ayanamsha = raw.ayanamsha.0;
        if !crate::util::ayanamsha_matches_zodiac_serde(raw.zodiac, &raw.moment, ayanamsha)? {
            return Err(invalid_progression(
                "progressed_chart.ayanamsha",
                "ayanamsha does not match zodiac and moment",
            ));
        }
        if raw.positions.len() > MAX_PROGRESSED_POSITIONS {
            return Err(invalid_progression(
                "progressed_chart.positions",
                "too many positions",
            ));
        }
        crate::util::validate_predictive_positions_serde(&raw.positions, raw.frame)?;
        let angles = raw.angles.0;
        let houses = raw.houses.0;
        match raw.angles_mode {
            ProgressedAngles::None => {
                if angles.is_some() || houses.is_some() {
                    return Err(invalid_progression(
                        "progressed_chart.angles_mode",
                        "None mode must not include angles or houses",
                    ));
                }
            }
            ProgressedAngles::SolarArc | ProgressedAngles::Naibod => {
                if angles.is_none() || houses.is_some() {
                    return Err(invalid_progression(
                        "progressed_chart.angles_mode",
                        "angle mode requires angles and no houses",
                    ));
                }
            }
            ProgressedAngles::DailyHouses => {
                if angles.is_none() || houses.is_none() {
                    return Err(invalid_progression(
                        "progressed_chart.angles_mode",
                        "DailyHouses requires both angles and houses",
                    ));
                }
            }
        }
        Ok(ProgressedChart {
            moment: raw.moment,
            age_years: raw.age_years,
            zodiac: raw.zodiac,
            frame: raw.frame,
            ayanamsha,
            positions: raw.positions,
            angles,
            houses,
            angles_mode: raw.angles_mode,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectedChartRaw {
    schema_version: u32,
    arc_degrees: f64,
    zodiac: Zodiac,
    positions: Vec<PredictivePosition>,
    aspects: Vec<Aspect>,
}

#[cfg(feature = "serde")]
impl From<DirectedChart> for DirectedChartRaw {
    fn from(chart: DirectedChart) -> Self {
        Self {
            schema_version: DIRECTED_CHART_SCHEMA_VERSION,
            arc_degrees: chart.arc_degrees,
            zodiac: chart.zodiac,
            positions: chart.positions,
            aspects: chart.aspects,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DirectedChartRaw> for DirectedChart {
    type Error = Error;

    fn try_from(raw: DirectedChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != DIRECTED_CHART_SCHEMA_VERSION {
            return Err(invalid_progression(
                "directed_chart",
                "unsupported schema_version",
            ));
        }
        if !raw.arc_degrees.is_finite() || !(0.0..360.0).contains(&raw.arc_degrees) {
            return Err(invalid_progression(
                "directed_chart.arc_degrees",
                "arc must be finite and in [0, 360)",
            ));
        }
        if raw.positions.len() > MAX_DIRECTED_POSITIONS {
            return Err(invalid_progression(
                "directed_chart.positions",
                "too many positions",
            ));
        }
        for pair in raw.positions.windows(2) {
            if pair[0].point() >= pair[1].point() {
                return Err(invalid_progression(
                    "directed_chart.positions",
                    "positions must be in canonical order without duplicates",
                ));
            }
        }
        for position in &raw.positions {
            if position.origin() != PositionOrigin::Derived
                || position.distance_au().is_some()
                || position.longitude_speed_deg_per_day().is_some()
                || position.motion().is_some()
            {
                return Err(invalid_progression(
                    "directed_chart.positions",
                    "directed positions must be derived and have no motion data",
                ));
            }
        }
        if raw.aspects.len() > MAX_DIRECTED_ASPECTS {
            return Err(invalid_progression(
                "directed_chart.aspects",
                "too many aspects",
            ));
        }
        for aspect in &raw.aspects {
            let Some(first) = raw
                .positions
                .iter()
                .find(|position| position.point() == aspect.first())
            else {
                return Err(invalid_progression(
                    "directed_chart.aspects",
                    "aspect point is missing from positions",
                ));
            };
            let Some(second) = raw
                .positions
                .iter()
                .find(|position| position.point() == aspect.second())
            else {
                return Err(invalid_progression(
                    "directed_chart.aspects",
                    "aspect point is missing from positions",
                ));
            };
            let expected_separation = separation_degrees(first.longitude(), second.longitude());
            if (aspect.separation_degrees() - expected_separation).abs() > 1e-9 {
                return Err(invalid_progression(
                    "directed_chart.aspects",
                    "aspect separation does not match directed positions",
                ));
            }
        }
        for pair in raw.aspects.windows(2) {
            let left = &pair[0];
            let right = &pair[1];
            let left_key = (left.first(), left.second(), aspect_kind_order(left.kind()));
            let right_key = (
                right.first(),
                right.second(),
                aspect_kind_order(right.kind()),
            );
            if left_key >= right_key {
                return Err(invalid_progression(
                    "directed_chart.aspects",
                    "aspects must be sorted canonically without duplicates",
                ));
            }
        }
        Ok(DirectedChart {
            arc_degrees: if raw.arc_degrees == 0.0 {
                0.0
            } else {
                raw.arc_degrees
            },
            zodiac: raw.zodiac,
            positions: raw.positions,
            aspects: raw.aspects,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_lengths_and_defaults() {
        assert_eq!(
            ProgressionYearLength::default(),
            ProgressionYearLength::Tropical
        );
        assert_eq!(ProgressionYearLength::Tropical.days(), 365.242_19);
        assert_eq!(ProgressionYearLength::Julian.days(), 365.25);
        let options = ProgressionOptions::default();
        assert_eq!(options.get_year_length(), ProgressionYearLength::Tropical);
        assert_eq!(options.get_angles(), ProgressedAngles::None);
        assert_eq!(options.get_frame(), PositionFrame::ApparentGeocentric);
        assert!(
            options
                .get_points()
                .contains(EphemerisPoint::Body(Body::Sun))
        );
        assert!(
            !options
                .get_points()
                .contains(EphemerisPoint::Body(Body::Pluto))
        );
        assert!(
            !options
                .get_points()
                .contains(EphemerisPoint::Node(genitura_core::Node::MeanNorth))
        );
        assert!(
            !options
                .get_points()
                .contains(EphemerisPoint::Lilith(genitura_core::LilithKind::Mean))
        );
    }

    #[test]
    fn angle_values_derive_opposites() {
        let asc = EclipticLongitude::from_degrees(10.0).expect("asc");
        let mc = EclipticLongitude::from_degrees(300.0).expect("mc");
        let values = ProgressedAngleValues::from_asc_mc(asc, mc).expect("angles");
        assert_eq!(values.ascendant(), asc);
        assert_eq!(values.midheaven(), mc);
        assert_eq!(
            values.descendant(),
            EclipticLongitude::from_degrees(190.0).expect("dsc")
        );
        assert_eq!(
            values.imum_coeli(),
            EclipticLongitude::from_degrees(120.0).expect("ic")
        );
    }
}

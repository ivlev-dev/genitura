//! Первичные дирекции (primary directions) по Плациду (Placidus semi-arc).
//!
//! # Соглашение
//!
//! Реализованы **прямые** (direct) телесные дирекции (конъюнкции) от
//! промиссора к сигнификатору по методу пропорциональных полудуг Плацида
//! (`PlacidusSemiArc`). Аспектные лучи, converse-дирекции и «дирекции под
//! полюсом» в этой версии не считаются; дирекция точная (орбис не
//! применяется), результат ограничивается максимальным возрастом
//! [`PrimaryDirectionOptions::get_max_age_years`].
//!
//! ## Геометрия
//!
//! 1. Положение каждой точки берётся из натальной карты
//!    ([`NatalChart::position`]): долгота в выбранном зодиаке карты
//!    переводится обратно в тропическую эклиптику даты добавлением сдвига
//!    зодиака ([`NatalChart::zodiac_offset_degrees`], `0` для тропического,
//!    айанамша для сидерического, долгота Северного узла для драконического),
//!    широта не меняется. Затем эклиптические координаты переводятся в
//!    истинный экватор даты с истинной наклонностью эклиптики
//!    (`true_obliquity_iau2006`) — получаются прямое восхождение `α` и
//!    склонение `δ`.
//! 2. Для широты места рождения `φ` и склонения `δ` вычисляется
//!    асцензионная разность `sin(AD) = tan φ · tan δ`, дневная полудуга
//!    `DSA = 90° + AD` и ночная полудуга `NSA = 90° − AD = 180° − DSA`.
//!    Циркумполярная точка (`|tan φ · tan δ| > 1`) даёт типизированную
//!    ошибку: полудуга Плацида для неё не определена.
//! 3. Часовой угол точки на момент рождения `H = ARM C − α` (в `(-180°, 180°]`,
//!    где `ARM C = LST` наблюдателя) переводится в пропорциональную
//!    «плацидианскую долю» `f` — координату места в локальной сфере:
//!    * над горизонтом (`−DSA ≤ H ≤ DSA`): `f = H / DSA` (`f = 0` — MC,
//!      `f = −1` — ASC, `f = +1` — DSC);
//!    * под горизонтом к западу (`DSA < H ≤ 180°`):
//!      `f = 1 + (H − DSA) / NSA` (`f = 2` — IC);
//!    * под горизонтом к востоку (`−180° ≤ H < −DSA`):
//!      `f = −1 + (H + DSA) / NSA` (`f = −2` — IC).
//!
//!    `f` монотонно растёт с часовым углом и периодична с периодом `4`
//!    (полный оборот `360°`): дома 9/8/7 — `f = 1/3, 2/3, 1`, дома 11/12 —
//!    `f = −1/3, −2/3`.
//! 4. **Прямая дирекция**: промиссор увлекается суточным вращением
//!    (часовой угол `H` растёт), пока не достигнет того же пропорционального
//!    места `f`, что и сигнификатор (`f_S`), но уже на своей полудуге
//!    (своих `DSA_P`, `NSA_P`, вычисленных по `δ_P`). Дуга дирекции —
//!    положительное приращение часового угла `ΔH ∈ [0°, 360°)`,
//!    переводящее `H_P` в `H_target(f_S; DSA_P, NSA_P)`:
//!    `H_target = f_S · DSA_P` при `f_S ∈ [−1, 1]`,
//!    `DSA_P + (f_S − 1) · NSA_P` при `f_S ∈ (1, 2]`,
//!    `−DSA_P + (f_S + 1) · NSA_P` при `f_S ∈ [−2, −1)`.
//!    Эквивалентно, в терминах прямых восхождений это разность
//!    пропорциональных позиций при сохранении доли сигнификатора на
//!    полудуге промиссора (метод Placidus semi-arc; не путать с методом
//!    «под полюсом сигнификатора», дающим другие дуги).
//!
//!    Частные случаи: к MC (`f_S = 0`) дуга равна
//!    `норм(α_P − ARM C)`; к IC — `(α_P − ARM C) + 180° mod 360°`; к ASC
//!    (`f_S = −1`) — `норм(α_P − ARM C − DSA_P)` (что совпадает с разностью
//!    косых восхождений промиссора и ASC); точка на самом ASC даёт дугу `0`,
//!    на IC к MC — `180°`. Для точек на экваторе (`δ = 0`, `DSA = NSA = 90°`)
//!    доля линейна по `H` и противоположные места отстоят на `180°`.
//! 5. **Ключ времени**: `years = arc_degrees / key.degrees_per_year()`.
//!    [`DirectionKey::Naibod`] — `0.9856°/год` (Найбодова мера, та же
//!    константа [`NAIBOD_DEGREES_PER_YEAR`], что в прогрессиях),
//!    [`DirectionKey::Ptolemy`] — `1°/год`. Дата события в UTC:
//!    `birth_utc + years × 365.24219` суток (средний тропический год,
//!    как в [`crate::TROPICAL_PROGRESSION_YEAR_DAYS`]).
//! 6. Пара «промиссор → сигнификатор» с одинаковыми [`ChartPoint`] не
//!    создаётся; результат сортируется по дате UTC, затем по промиссору и
//!    сигнификатору в каноническом порядке [`ChartPoint`]. В результат
//!    попадают пары с `years <= max_age_years` (граница включительна).
//!
//! Полярные широты/циркумполярные точки дают [`Error::Input`] с
//! `InputError::InvalidValue` (полудуга не определена), а не молчаливый
//! `NaN` или обрезание. Отсутствующая в натальной карте точка из списка
//! опций также даёт [`Error::Input`].

use std::collections::BTreeMap;
use std::fmt;

use crate::progressions::{NAIBOD_DEGREES_PER_YEAR, TROPICAL_PROGRESSION_YEAR_DAYS};
use crate::util::{normalize_degrees_360, wrap_degrees_180};
use genitura_astro::{
    armc, cartesian_to_spherical_degrees, ecliptic_to_equatorial, spherical_degrees_to_cartesian,
    true_obliquity_iau2006,
};
use genitura_chart::NatalChart;
use genitura_core::{
    Body, ChartAngle, ChartPoint, EclipticLongitude, Error, InputError, JulianDate, Utc,
};

/// Птолемеев ключ первичных дирекций: `1°` дуги прямого восхождения = `1`
/// год жизни.
pub const PTOLEMY_DEGREES_PER_YEAR: f64 = 1.0;

/// Ключ перевода дуги первичной дирекции в годы жизни.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DirectionKey {
    /// Найбодова мера: `0.9856°/год` (по умолчанию).
    #[default]
    Naibod,
    /// Птолемеев символический ключ: `1°/год`.
    Ptolemy,
}

impl DirectionKey {
    /// Скорость ключа в градусах дуги на год жизни.
    pub const fn degrees_per_year(self) -> f64 {
        match self {
            Self::Naibod => NAIBOD_DEGREES_PER_YEAR,
            Self::Ptolemy => PTOLEMY_DEGREES_PER_YEAR,
        }
    }
}

/// Метод расчёта первичных дирекций.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PrimaryDirectionMethod {
    /// Пропорциональные полудуги Плацида (Placidus semi-arc).
    #[default]
    PlacidusSemiArc,
}

/// Опции расчёта первичных дирекций.
///
/// Поля приватны; доступны builder-методы и геттеры. По умолчанию:
/// метод [`PrimaryDirectionMethod::PlacidusSemiArc`], ключ
/// [`DirectionKey::Naibod`], максимальный возраст `100` лет, сигнификаторы —
/// `ASC` и `MC`, промиссоры — семь классических планет (Солнце…Сатурн).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        try_from = "PrimaryDirectionOptionsRaw",
        into = "PrimaryDirectionOptionsRaw"
    )
)]
pub struct PrimaryDirectionOptions {
    method: PrimaryDirectionMethod,
    key: DirectionKey,
    max_age_years: f64,
    significators: Vec<ChartPoint>,
    promissors: Vec<ChartPoint>,
}

impl PrimaryDirectionOptions {
    /// Опции по умолчанию.
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт метод расчёта.
    pub fn method(mut self, method: PrimaryDirectionMethod) -> Self {
        self.method = method;
        self
    }

    /// Задаёт ключ перевода дуги в годы.
    pub fn key(mut self, key: DirectionKey) -> Self {
        self.key = key;
        self
    }

    /// Задаёт максимальный возраст дирекций в годах (конечное положительное
    /// число; граница включительна).
    pub fn max_age_years(mut self, years: f64) -> Result<Self, Error> {
        validate_max_age_years(years)?;
        self.max_age_years = years;
        Ok(self)
    }

    /// Задаёт список сигнификаторов (непустой, без дубликатов).
    ///
    /// Допустимы точки, присутствующие в `Positions` натальной карты
    /// (тела, углы, узлы, Лилит, жребии); обычно это
    /// `Angle(Ascendant)` и `Angle(Midheaven)`.
    pub fn significators(mut self, points: Vec<ChartPoint>) -> Result<Self, Error> {
        self.significators = normalize_point_list(points, "primary_directions.significators")?;
        Ok(self)
    }

    /// Задаёт список промиссоров (непустой, без дубликатов).
    pub fn promissors(mut self, points: Vec<ChartPoint>) -> Result<Self, Error> {
        self.promissors = normalize_point_list(points, "primary_directions.promissors")?;
        Ok(self)
    }

    /// Метод расчёта.
    pub fn get_method(&self) -> PrimaryDirectionMethod {
        self.method
    }

    /// Ключ перевода дуги в годы.
    pub fn get_key(&self) -> DirectionKey {
        self.key
    }

    /// Максимальный возраст дирекций в годах.
    pub fn get_max_age_years(&self) -> f64 {
        self.max_age_years
    }

    /// Сигнификаторы в каноническом порядке [`ChartPoint`].
    pub fn get_significators(&self) -> &[ChartPoint] {
        &self.significators
    }

    /// Промиссоры в каноническом порядке [`ChartPoint`].
    pub fn get_promissors(&self) -> &[ChartPoint] {
        &self.promissors
    }
}

impl Default for PrimaryDirectionOptions {
    fn default() -> Self {
        Self {
            method: PrimaryDirectionMethod::PlacidusSemiArc,
            key: DirectionKey::Naibod,
            max_age_years: 100.0,
            significators: vec![
                ChartPoint::Angle(ChartAngle::Ascendant),
                ChartPoint::Angle(ChartAngle::Midheaven),
            ],
            promissors: [
                Body::Sun,
                Body::Moon,
                Body::Mercury,
                Body::Venus,
                Body::Mars,
                Body::Jupiter,
                Body::Saturn,
            ]
            .into_iter()
            .map(ChartPoint::Body)
            .collect(),
        }
    }
}

/// Одна первичная дирекция «промиссор → сигнификатор».
///
/// Инварианты: `arc_degrees ∈ [0, 360)`, `years = arc / degrees_per_year(key)`,
/// `years >= 0`, все числа конечны, `date_utc` конечна, промиссор и
/// сигнификатор различны. Ручной [`Debug`] редактирует дату события.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "PrimaryDirectionRaw", into = "PrimaryDirectionRaw")
)]
pub struct PrimaryDirection {
    promissor: ChartPoint,
    significator: ChartPoint,
    method: PrimaryDirectionMethod,
    key: DirectionKey,
    arc_degrees: f64,
    years: f64,
    date_utc: JulianDate<Utc>,
}

impl fmt::Debug for PrimaryDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrimaryDirection")
            .field("promissor", &self.promissor)
            .field("significator", &self.significator)
            .field("method", &self.method)
            .field("key", &self.key)
            .field("arc_degrees", &self.arc_degrees)
            .field("years", &self.years)
            .field("date_utc", &"<redacted>")
            .finish()
    }
}

impl PrimaryDirection {
    /// Промиссор (движущаяся точка).
    pub fn promissor(&self) -> ChartPoint {
        self.promissor
    }

    /// Сигнификатор (неподвижное место).
    pub fn significator(&self) -> ChartPoint {
        self.significator
    }

    /// Использованный метод.
    pub fn method(&self) -> PrimaryDirectionMethod {
        self.method
    }

    /// Использованный ключ времени.
    pub fn key(&self) -> DirectionKey {
        self.key
    }

    /// Дуга дирекции по прямому восхождению/часовому углу, градусы в
    /// `[0, 360)`.
    pub fn arc_degrees(&self) -> f64 {
        self.arc_degrees
    }

    /// Возраст события в годах (`arc / key`).
    pub fn years(&self) -> f64 {
        self.years
    }

    /// Дата события в UTC.
    pub fn date_utc(&self) -> JulianDate<Utc> {
        self.date_utc
    }
}

fn validate_max_age_years(years: f64) -> Result<(), Error> {
    if !years.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "primary_directions.max_age_years",
        }));
    }
    if years <= 0.0 {
        return Err(Error::Input(InputError::OutOfRange {
            field: "primary_directions.max_age_years",
        }));
    }
    Ok(())
}

fn normalize_point_list(
    mut points: Vec<ChartPoint>,
    field: &'static str,
) -> Result<Vec<ChartPoint>, Error> {
    if points.is_empty() {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "point list must not be empty",
        }));
    }
    points.sort();
    if points.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "point list must not contain duplicates",
        }));
    }
    Ok(points)
}

/// Пропорциональное место точки в локальной сфере Плацида.
#[derive(Clone, Copy, Debug)]
struct Seat {
    hour_angle_deg: f64,
    dsa_deg: f64,
    nsa_deg: f64,
    fraction: f64,
}

fn semi_diurnal_arc_deg(phi_deg: f64, dec_deg: f64) -> Result<f64, Error> {
    let sin_ad = phi_deg.to_radians().tan() * dec_deg.to_radians().tan();
    if !sin_ad.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "primary_directions.geometry",
        }));
    }
    if sin_ad.abs() > 1.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "primary_directions.geometry",
            message: "circumpolar point: Placidus semi-arc is undefined",
        }));
    }
    let ad_deg = sin_ad.asin().to_degrees();
    let dsa = 90.0 + ad_deg;
    if !dsa.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "primary_directions.geometry",
        }));
    }
    Ok(dsa)
}

fn fraction_for_hour_angle(hour_angle_deg: f64, dsa_deg: f64, nsa_deg: f64) -> Result<f64, Error> {
    let fraction = if (-dsa_deg..=dsa_deg).contains(&hour_angle_deg) {
        hour_angle_deg / dsa_deg
    } else if hour_angle_deg > dsa_deg {
        1.0 + (hour_angle_deg - dsa_deg) / nsa_deg
    } else {
        -1.0 + (hour_angle_deg + dsa_deg) / nsa_deg
    };
    if !fraction.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "primary_directions.fraction",
        }));
    }
    Ok(fraction.clamp(-2.0, 2.0))
}

fn hour_angle_for_fraction(fraction: f64, dsa_deg: f64, nsa_deg: f64) -> Result<f64, Error> {
    if !fraction.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "primary_directions.fraction",
        }));
    }
    if !(-2.0 - 1e-12..=2.0 + 1e-12).contains(&fraction) {
        return Err(Error::Input(InputError::OutOfRange {
            field: "primary_directions.fraction",
        }));
    }
    let fraction = fraction.clamp(-2.0, 2.0);
    let hour_angle = if (-1.0..=1.0).contains(&fraction) {
        fraction * dsa_deg
    } else if fraction > 1.0 {
        dsa_deg + (fraction - 1.0) * nsa_deg
    } else {
        -dsa_deg + (fraction + 1.0) * nsa_deg
    };
    if !hour_angle.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "primary_directions.hour_angle",
        }));
    }
    Ok(hour_angle)
}

impl Seat {
    fn from_equatorial(
        right_ascension_deg: f64,
        declination_deg: f64,
        phi_deg: f64,
        ramc_deg: f64,
    ) -> Result<Self, Error> {
        let dsa = semi_diurnal_arc_deg(phi_deg, declination_deg)?;
        let nsa = 180.0 - dsa;
        let hour_angle = wrap_degrees_180(ramc_deg - right_ascension_deg);
        let fraction = fraction_for_hour_angle(hour_angle, dsa, nsa)?;
        Ok(Self {
            hour_angle_deg: hour_angle,
            dsa_deg: dsa,
            nsa_deg: nsa,
            fraction,
        })
    }

    /// Прямая дуга от промиссора `self` к месту сигнификатора `significator`
    /// (`f_S` на полудуге промиссора).
    fn direct_arc_to(&self, significator: &Self) -> Result<f64, Error> {
        let target_hour_angle =
            hour_angle_for_fraction(significator.fraction, self.dsa_deg, self.nsa_deg)?;
        let arc = normalize_degrees_360(target_hour_angle - self.hour_angle_deg);
        if arc > 360.0 - 1e-10 {
            Ok(0.0)
        } else {
            Ok(arc)
        }
    }
}

/// Преобразует тропическую эклиптическую долготу/широту даты в прямое
/// восхождение и склонение истинного экватора даты.
fn equatorial_coordinates(
    tropical_longitude_deg: f64,
    latitude_deg: f64,
    obliquity_rad: f64,
) -> Result<(f64, f64), Error> {
    let cartesian = spherical_degrees_to_cartesian(1.0, tropical_longitude_deg, latitude_deg)?;
    let equatorial = ecliptic_to_equatorial(cartesian, obliquity_rad)?;
    let spherical = cartesian_to_spherical_degrees(equatorial)?;
    Ok((spherical.longitude_deg(), spherical.latitude_deg()))
}

fn invalid_direction(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

/// Рассчитывает прямые первичные дирекции промиссоров к сигнификаторам на
/// натальной карте.
///
/// Метод и ключ времени задаются [`PrimaryDirectionOptions`]; результат
/// отсортирован по дате UTC (затем по промиссору и сигнификатору) и
/// отфильтрован по [`PrimaryDirectionOptions::get_max_age_years`].
///
/// # Ошибки
///
/// * [`Error::Input`] — пустой/дублирующийся список точек, неположительный
///   или не-конечный максимальный возраст, отсутствие запрошенной точки в
///   натальной карте, циркумполярная точка (полудуга Плацида не определена)
///   или не-конечная геометрия.
/// * [`Error::Time`]/[`Error::Range`]/[`Error::Ephemeris`] — ошибки
///   звёздного времени/наклона эклиптики/момента натальной карты.
pub fn primary_directions(
    natal: &NatalChart,
    options: &PrimaryDirectionOptions,
) -> Result<Vec<PrimaryDirection>, Error> {
    validate_max_age_years(options.max_age_years)?;
    if options.significators.is_empty() || options.promissors.is_empty() {
        return Err(invalid_direction(
            "primary_directions.points",
            "significator and promissor lists must not be empty",
        ));
    }
    let observer = natal.birth().observer();
    let phi_deg = observer.latitude().degrees();
    let ramc_deg = armc(natal.moment(), observer)?;
    let obliquity_rad = true_obliquity_iau2006(natal.moment().tt())?;
    let zodiac_offset_deg = natal.zodiac_offset_degrees().unwrap_or(0.0);

    let mut seats: BTreeMap<ChartPoint, Seat> = BTreeMap::new();
    for point in options
        .significators
        .iter()
        .chain(options.promissors.iter())
        .copied()
    {
        if seats.contains_key(&point) {
            continue;
        }
        let Some(position) = natal.position(point) else {
            return Err(invalid_direction(
                "primary_directions.points",
                "direction point is not present in the natal chart positions",
            ));
        };
        let tropical_longitude =
            EclipticLongitude::from_degrees(position.longitude().degrees() + zodiac_offset_deg)?;
        let (right_ascension_deg, declination_deg) = equatorial_coordinates(
            tropical_longitude.degrees(),
            position.latitude().degrees(),
            obliquity_rad,
        )?;
        let seat = Seat::from_equatorial(right_ascension_deg, declination_deg, phi_deg, ramc_deg)?;
        seats.insert(point, seat);
    }

    let birth_jd = natal.moment().utc().to_jd();
    let key_deg_per_year = options.key.degrees_per_year();
    let mut directions = Vec::new();
    for significator_point in &options.significators {
        let significator = seats[significator_point];
        for promissor_point in &options.promissors {
            if significator_point == promissor_point {
                continue;
            }
            let promissor = seats[promissor_point];
            let arc_degrees = promissor.direct_arc_to(&significator)?;
            if !arc_degrees.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "primary_directions.arc_degrees",
                }));
            }
            let years = arc_degrees / key_deg_per_year;
            if !years.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "primary_directions.years",
                }));
            }
            if years > options.max_age_years + 1e-12 {
                continue;
            }
            let date_jd = birth_jd + years * TROPICAL_PROGRESSION_YEAR_DAYS;
            let date_utc = JulianDate::<Utc>::from_jd(date_jd)?;
            directions.push(PrimaryDirection {
                promissor: *promissor_point,
                significator: *significator_point,
                method: options.method,
                key: options.key,
                arc_degrees: if arc_degrees == 0.0 { 0.0 } else { arc_degrees },
                years: if years == 0.0 { 0.0 } else { years },
                date_utc,
            });
        }
    }
    directions.sort_by(|left, right| {
        left.date_utc
            .to_jd()
            .total_cmp(&right.date_utc.to_jd())
            .then_with(|| left.promissor.cmp(&right.promissor))
            .then_with(|| left.significator.cmp(&right.significator))
    });
    Ok(directions)
}

#[cfg(feature = "serde")]
const PRIMARY_DIRECTION_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PrimaryDirectionOptionsRaw {
    method: PrimaryDirectionMethod,
    key: DirectionKey,
    max_age_years: f64,
    significators: Vec<ChartPoint>,
    promissors: Vec<ChartPoint>,
}

#[cfg(feature = "serde")]
impl From<PrimaryDirectionOptions> for PrimaryDirectionOptionsRaw {
    fn from(options: PrimaryDirectionOptions) -> Self {
        Self {
            method: options.method,
            key: options.key,
            max_age_years: options.max_age_years,
            significators: options.significators,
            promissors: options.promissors,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<PrimaryDirectionOptionsRaw> for PrimaryDirectionOptions {
    type Error = Error;

    fn try_from(raw: PrimaryDirectionOptionsRaw) -> Result<Self, Self::Error> {
        validate_max_age_years(raw.max_age_years)?;
        let significators =
            normalize_point_list(raw.significators, "primary_directions.significators")?;
        let promissors = normalize_point_list(raw.promissors, "primary_directions.promissors")?;
        Ok(PrimaryDirectionOptions {
            method: raw.method,
            key: raw.key,
            max_age_years: raw.max_age_years,
            significators,
            promissors,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PrimaryDirectionRaw {
    schema_version: u32,
    promissor: ChartPoint,
    significator: ChartPoint,
    method: PrimaryDirectionMethod,
    key: DirectionKey,
    arc_degrees: f64,
    years: f64,
    date_utc: JulianDate<Utc>,
}

#[cfg(feature = "serde")]
impl From<PrimaryDirection> for PrimaryDirectionRaw {
    fn from(direction: PrimaryDirection) -> Self {
        Self {
            schema_version: PRIMARY_DIRECTION_SCHEMA_VERSION,
            promissor: direction.promissor,
            significator: direction.significator,
            method: direction.method,
            key: direction.key,
            arc_degrees: direction.arc_degrees,
            years: direction.years,
            date_utc: direction.date_utc,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<PrimaryDirectionRaw> for PrimaryDirection {
    type Error = Error;

    fn try_from(raw: PrimaryDirectionRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != PRIMARY_DIRECTION_SCHEMA_VERSION {
            return Err(invalid_direction(
                "primary_direction",
                "unsupported schema_version",
            ));
        }
        if raw.promissor == raw.significator {
            return Err(invalid_direction(
                "primary_direction.promissor",
                "promissor and significator must differ",
            ));
        }
        if !raw.arc_degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "primary_direction.arc_degrees",
            }));
        }
        if !(0.0..360.0).contains(&raw.arc_degrees) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "primary_direction.arc_degrees",
            }));
        }
        if !raw.years.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "primary_direction.years",
            }));
        }
        if raw.years < 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "primary_direction.years",
            }));
        }
        let expected_years = raw.arc_degrees / raw.key.degrees_per_year();
        let tolerance = 1e-9 * expected_years.max(1.0);
        if (raw.years - expected_years).abs() > tolerance {
            return Err(invalid_direction(
                "primary_direction.years",
                "years do not match arc and direction key",
            ));
        }
        Ok(PrimaryDirection {
            promissor: raw.promissor,
            significator: raw.significator,
            method: raw.method,
            key: raw.key,
            arc_degrees: if raw.arc_degrees == 0.0 {
                0.0
            } else {
                raw.arc_degrees
            },
            years: if raw.years == 0.0 { 0.0 } else { raw.years },
            date_utc: raw.date_utc,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(ra: f64, dec: f64, phi: f64, ramc: f64) -> Seat {
        Seat::from_equatorial(ra, dec, phi, ramc).expect("valid seat")
    }

    #[test]
    fn equatorial_arcs_match_points_and_opposites() {
        let phi = 0.0;
        let ramc = 100.0;
        let mc = seat(100.0, 0.0, phi, ramc);
        let ic = seat(280.0, 0.0, phi, ramc);
        let asc = seat(190.0, 0.0, phi, ramc);
        let dsc = seat(10.0, 0.0, phi, ramc);
        assert!((mc.fraction - 0.0).abs() < 1e-12);
        assert!((asc.fraction + 1.0).abs() < 1e-12);
        assert!((dsc.fraction - 1.0).abs() < 1e-12);
        assert_eq!(mc.fraction, 0.0);
        assert!((mc.direct_arc_to(&mc).expect("arc") - 0.0).abs() < 1e-12);
        assert!((ic.direct_arc_to(&mc).expect("arc") - 180.0).abs() < 1e-10);
        assert!((mc.direct_arc_to(&asc).expect("arc") - 270.0).abs() < 1e-10);
        assert!((asc.direct_arc_to(&asc).expect("arc") - 0.0).abs() < 1e-12);
        assert!((dsc.direct_arc_to(&asc).expect("arc") - 180.0).abs() < 1e-10);
    }

    #[test]
    fn arc_to_mc_is_right_ascension_difference_and_ic_is_opposite() {
        for (ra, dec) in [(123.4, 15.0), (300.0, -22.0), (12.0, 0.0)] {
            let phi = 51.5;
            let ramc = 100.0;
            let p = seat(ra, dec, phi, ramc);
            let mc = seat(ramc, 0.0, phi, ramc);
            let expected = normalize_degrees_360(ra - ramc);
            assert!((p.direct_arc_to(&mc).expect("arc") - expected).abs() < 1e-9);
            // Точка на IC в проекции суточного вращения всегда на 180° от MC.
            let ic_place = Seat {
                hour_angle_deg: 180.0,
                dsa_deg: p.dsa_deg,
                nsa_deg: p.nsa_deg,
                fraction: 2.0,
            };
            assert!((ic_place.direct_arc_to(&mc).expect("arc") - 180.0).abs() < 1e-9);
        }
    }

    #[test]
    fn non_equatorial_point_on_dsc_to_asc_is_not_forced_180() {
        let phi = 51.5;
        let ramc = 100.0;
        let reference = seat(300.0, 23.0, phi, ramc);
        let p = Seat {
            hour_angle_deg: reference.dsa_deg,
            dsa_deg: reference.dsa_deg,
            nsa_deg: reference.nsa_deg,
            fraction: 1.0,
        };
        let asc = Seat {
            hour_angle_deg: 0.0,
            dsa_deg: reference.dsa_deg,
            nsa_deg: reference.nsa_deg,
            fraction: -1.0,
        };
        let expected = normalize_degrees_360(-2.0 * reference.dsa_deg);
        let arc = p.direct_arc_to(&asc).expect("arc");
        assert!((arc - expected).abs() < 1e-9);
    }

    #[test]
    fn symmetry_for_equal_declinations_and_circumpolar_error() {
        let phi = 51.5;
        let ramc = 100.0;
        let a = seat(150.0, 12.0, phi, ramc);
        let b = seat(230.0, 12.0, phi, ramc);
        let ab = a.direct_arc_to(&b).expect("ab");
        let ba = b.direct_arc_to(&a).expect("ba");
        assert!((ab + ba - 360.0).abs() < 1e-9);
        assert!(Seat::from_equatorial(0.0, 80.0, 70.0, 0.0).is_err());
    }

    #[test]
    fn options_validate_lists_and_age() {
        let options = PrimaryDirectionOptions::default();
        assert_eq!(
            options.get_method(),
            PrimaryDirectionMethod::PlacidusSemiArc
        );
        assert_eq!(options.get_key(), DirectionKey::Naibod);
        assert_eq!(options.get_max_age_years(), 100.0);
        assert_eq!(options.get_significators().len(), 2);
        assert_eq!(options.get_promissors().len(), 7);
        assert!(options.clone().max_age_years(0.0).is_err());
        assert!(options.clone().max_age_years(f64::NAN).is_err());
        assert!(options.clone().significators(Vec::new()).is_err());
        assert!(
            options
                .clone()
                .promissors(vec![
                    ChartPoint::Body(Body::Sun),
                    ChartPoint::Body(Body::Sun),
                ])
                .is_err()
        );
    }
}

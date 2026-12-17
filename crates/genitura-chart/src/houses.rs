//! Углы и системы домов (этап M5-H, ADR-0001 §3.5, §8, D9–D11).
//!
//! Геометрия углов и домов считается в тропической эклиптике даты по ARMC
//! (из UT1 и восточной долготы наблюдателя) и истинной наклонности
//! эклиптики (`docs/conventions/astronomy.md` §5.1–5.2). Для сидерического
//! зодиака все публикуемые долготы поворачиваются на `−ayanamsha` (истинную
//! айанамшу, [`crate::ayanamsha::ayanamsha_value`], D9), для драконического —
//! на `−долгота Северного лунного узла` ([`zodiac_offset_degrees`]); Whole
//! Sign в выбранном зодиаке начинается от начал его знаков.
//!
//! # Соглашения
//!
//! * `boundaries[i]` — начало дома `i + 1`, `madhyas[i]` — его мадхья.
//! * Vertex — западная точка пересечения эклиптики с первым вертикалом
//!   (часовой угол в `[0°, 180°]`); Anti-Vertex = Vertex + 180°.
//! * В полярных широтах, если `norm(ASC − MC) > 180°` (MC оказывается по
//!   «неправильную» сторону от ASC), ASC заменяется на противоположный
//!   (`+180°`) по правилу ориентации Swiss (`difdeg2n(ASC, MC) < 0`). Это
//!   глобальное правило углов и домов, не зависящее от выбранной системы.
//! * Placidus и Koch не определены при `|φ| ≥ 90° − ε_true`; при неудаче
//!   итерации Placidus или области определения также возвращается
//!   [`genitura_core::HouseUndefinedReason::NoSolution`]. Для остальных
//!   систем вырожденная геометрия (нарушение инвариантов [`Houses`])
//!   приводит к ошибке [`genitura_core::HouseError`] либо к явно
//!   разрешённому fallback с [`genitura_core::Warning::HouseFallback`].
//! * Целые дома (Whole Sign) в сидерическом зодиаке: границы — `k·30°`
//!   выбранного зодиака, то есть тропические `ayanamsha + k·30°`; после
//!   проекции это ровно начала знаков сидерического зодиака.
//! * Sripati: первичны мадхья (точки Порфирия), границы — середины дуг между
//!   соседними мадхьями (`boundaries[0] = forward_mid(madhyas[11], madhyas[0])`).

use genitura_astro::{WithWarnings, armc, node_position, true_obliquity_iau2006};
use genitura_core::{
    DraconicNode, EclipticLongitude, Error, HouseError, HouseFallback, HouseOptions, HouseSystem,
    HouseUndefinedReason, Houses, InputError, Node, Observer, Warning, Zodiac,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::ayanamsha::ayanamsha_value;

const FULL_TURN_DEG: f64 = 360.0;
const HALF_TURN_DEG: f64 = 180.0;
const QUARTER_TURN_DEG: f64 = 90.0;
const SIGN_SPAN_DEG: f64 = 30.0;
const EPSILON: f64 = 1e-12;
/// Критерий остановки итерации Placidus из §5.2.1: `0.01″` в градусах.
const PLACIDUS_TOLERANCE_DEG: f64 = 1.0 / 360_000.0;
/// Лимит итераций Placidus из §5.2.1.
const PLACIDUS_MAX_ITERATIONS: usize = 100;

/// Частный результат вычисления углов в тропической эклиптике.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TropicalAngles {
    ascendant: f64,
    midheaven: f64,
    vertex: f64,
}

/// Углы карты (Асцендент, MC, DSC, IC, Vertex, Anti-Vertex) в выбранном
/// зодиаке.
///
/// Поля приватны; значения всегда конечны и нормализованы в `[0, 360)`.
/// Противоположные углы вычисляются как `+180°`: `DSC = ASC + 180°`,
/// `IC = MC + 180°`, `AntiVertex = Vertex + 180°`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "AnglesRaw", into = "AnglesRaw"))]
pub struct Angles {
    ascendant: EclipticLongitude,
    midheaven: EclipticLongitude,
    descendant: EclipticLongitude,
    imum_coeli: EclipticLongitude,
    vertex: EclipticLongitude,
    anti_vertex: EclipticLongitude,
}

impl Angles {
    fn from_tropical(raw: TropicalAngles, ayanamsha_deg: f64) -> Result<Self, Error> {
        let shift = |value: f64, field: &'static str| -> Result<EclipticLongitude, Error> {
            require_finite_angle(value, field)?;
            require_finite_angle(ayanamsha_deg, "ayanamsha_degrees")?;
            make_longitude(value - ayanamsha_deg, field)
        };
        let ascendant = shift(raw.ascendant, "angles.ascendant")?;
        let midheaven = shift(raw.midheaven, "angles.midheaven")?;
        let vertex = shift(raw.vertex, "angles.vertex")?;
        Ok(Self {
            ascendant,
            midheaven,
            descendant: offset_longitude(ascendant, HALF_TURN_DEG)?,
            imum_coeli: offset_longitude(midheaven, HALF_TURN_DEG)?,
            vertex,
            anti_vertex: offset_longitude(vertex, HALF_TURN_DEG)?,
        })
    }

    /// Восстанавливает углы из шести сохранённых долгот, проверяя
    /// противоположные пары (`+180°`).
    #[cfg(feature = "serde")]
    pub(crate) fn from_longitudes(
        ascendant: EclipticLongitude,
        midheaven: EclipticLongitude,
        descendant: EclipticLongitude,
        imum_coeli: EclipticLongitude,
        vertex: EclipticLongitude,
        anti_vertex: EclipticLongitude,
    ) -> Result<Self, Error> {
        fn opposite(first: EclipticLongitude, second: EclipticLongitude) -> bool {
            let difference = (second.degrees() - first.degrees()).rem_euclid(FULL_TURN_DEG);
            (difference - HALF_TURN_DEG).abs() <= 1e-9
        }
        if !opposite(ascendant, descendant)
            || !opposite(midheaven, imum_coeli)
            || !opposite(vertex, anti_vertex)
        {
            return Err(Error::Input(InputError::InvalidValue {
                field: "angles",
                message: "opposite angles must differ by 180 degrees",
            }));
        }
        Ok(Self {
            ascendant,
            midheaven,
            descendant,
            imum_coeli,
            vertex,
            anti_vertex,
        })
    }

    /// Асцендент в выбранном зодиаке.
    #[must_use]
    pub fn ascendant(&self) -> EclipticLongitude {
        self.ascendant
    }

    /// Середина неба (MC) в выбранном зодиаке.
    #[must_use]
    pub fn midheaven(&self) -> EclipticLongitude {
        self.midheaven
    }

    /// Десцендент (`ASC + 180°`).
    #[must_use]
    pub fn descendant(&self) -> EclipticLongitude {
        self.descendant
    }

    /// Основание неба (`MC + 180°`).
    #[must_use]
    pub fn imum_coeli(&self) -> EclipticLongitude {
        self.imum_coeli
    }

    /// Vertex — западная точка пересечения эклиптики с первым вертикалом.
    #[must_use]
    pub fn vertex(&self) -> EclipticLongitude {
        self.vertex
    }

    /// Anti-Vertex (`Vertex + 180°`).
    #[must_use]
    pub fn anti_vertex(&self) -> EclipticLongitude {
        self.anti_vertex
    }
}

/// Сдвиг долгот выбранного зодиака (в градусах `[0, 360)`), вычитаемый из
/// тропической долготы даты.
///
/// * [`Zodiac::Tropical`] — `0°`;
/// * [`Zodiac::Sidereal`] — истинная айанамша на момент карты
///   ([`ayanamsha_value`]);
/// * [`Zodiac::Draconic`] — долгота Северного лунного узла на момент карты:
///   среднего ([`DraconicNode::MeanNorth`], без обращения к эфемериде) или
///   истинного ([`DraconicNode::TrueNorth`], по состоянию Луны из
///   `ephemeris`).
///
/// Единый поворот применяется ко всем публикуемым долготам: драконическая
/// долгота равна `normalize(тропическая − сдвиг)`, поэтому Северный узел в
/// драконическом зодиаке имеет долготу `0°`.
///
/// # Ошибки
///
/// Ошибки времени/диапазона/эфемериды/входных данных возвращаются из
/// астрономического слоя.
pub fn zodiac_offset_degrees(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    zodiac: Zodiac,
) -> Result<f64, Error> {
    match zodiac {
        Zodiac::Tropical => Ok(0.0),
        Zodiac::Sidereal(model) => Ok(ayanamsha_value(model, moment.tt())?.degrees()),
        Zodiac::Draconic(node) => {
            let node = match node {
                DraconicNode::MeanNorth => Node::MeanNorth,
                DraconicNode::TrueNorth => Node::TrueNorth,
                _ => {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "zodiac",
                        message: "unsupported draconic node",
                    }));
                }
            };
            let position = node_position(ephemeris, moment, node)?;
            require_finite_angle(position.longitude().degrees(), "draconic_node_longitude")
        }
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "zodiac",
            message: "unsupported zodiac",
        })),
    }
}

/// Сдвиг зодиака без эфемериды: поддерживает тропический и сидерический
/// зодиаки; драконический требует эфемериды (для среднего узла — формально
/// тоже, чтобы не менять поведение между вариантами) и отклоняется.
fn zodiac_offset_without_ephemeris(zodiac: Zodiac, moment: &Moment) -> Result<f64, Error> {
    match zodiac {
        Zodiac::Tropical => Ok(0.0),
        Zodiac::Sidereal(model) => Ok(ayanamsha_value(model, moment.tt())?.degrees()),
        Zodiac::Draconic(_) => Err(Error::Input(InputError::InvalidValue {
            field: "zodiac",
            message: "draconic zodiac requires an ephemeris; use angles_with_ephemeris/houses_with_ephemeris or NatalChart",
        })),
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "zodiac",
            message: "unsupported zodiac",
        })),
    }
}

/// Вычисляет углы карты в тропической эклиптике даты или в сидерическом
/// зодиаке.
///
/// Использует ARMC из UT1 и восточной долготы наблюдателя, истинную
/// наклонность эклиптики для TT и геодезическую широту. Для сидерического
/// зодиака из ASC, MC и Vertex вычитается истинная айанамша
/// ([`ayanamsha_value`]); противоположные углы следуют из `+180°`.
///
/// Драконический зодиак требует эфемериды (для истинного узла — обязательно,
/// для среднего сохранено единообразие поведения); используйте
/// [`angles_with_ephemeris`] или [`NatalChart`](crate::NatalChart).
///
/// # Ошибки
///
/// Ошибки времени/диапазона/наблюдателя возвращаются из астрономического
/// слоя; не-конечная геометрия — [`Error::Input`] с
/// [`InputError::NonFinite`]; драконический зодиак без эфемериды —
/// [`Error::Input`] с [`InputError::InvalidValue`] и полем `zodiac`.
pub fn angles(moment: &Moment, observer: &Observer, zodiac: Zodiac) -> Result<Angles, Error> {
    let offset_deg = zodiac_offset_without_ephemeris(zodiac, moment)?;
    angles_with_offset(moment, observer, offset_deg)
}

/// Вычисляет углы карты в выбранном зодиаке, включая драконический.
///
/// Отличается от [`angles`] тем, что принимает эфемериду: она нужна для
/// драконического зодиака ([`zodiac_offset_degrees`]). Для тропического и
/// сидерического зодиака результат совпадает с [`angles`].
///
/// # Ошибки
///
/// Те же, что у [`angles`], плюс ошибки эфемериды для драконического зодиака.
pub fn angles_with_ephemeris(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    observer: &Observer,
    zodiac: Zodiac,
) -> Result<Angles, Error> {
    let offset_deg = zodiac_offset_degrees(ephemeris, moment, zodiac)?;
    angles_with_offset(moment, observer, offset_deg)
}

/// Углы по уже вычисленному сдвигу зодиака.
pub(crate) fn angles_with_offset(
    moment: &Moment,
    observer: &Observer,
    offset_deg: f64,
) -> Result<Angles, Error> {
    let (armc_deg, obliquity_deg, latitude_deg) = geometry(moment, observer)?;
    let raw = tropical_angles(armc_deg, obliquity_deg, latitude_deg)?;
    Angles::from_tropical(raw, offset_deg)
}

/// Вычисляет дома и мадхья в выбранном зодиаке по `docs/conventions/astronomy.md`
/// §5 и ADR-0001 §8.
///
/// Возвращает `Houses` с фактической системой (после возможного fallback) и
/// предупреждениями шага расчёта. Временные предупреждения `Moment` не
/// дублируются — они доступны через [`Moment::warnings`].
///
/// Драконический зодиак требует эфемериды; используйте
/// [`houses_with_ephemeris`] или [`NatalChart`](crate::NatalChart).
///
/// # Ошибки
///
/// * [`HouseError::UndefinedAtLatitude`] — Placidus/Koch вне области
///   определения (`Circumpolar`) или при несходимости/выходе из области
///   определения (`NoSolution`) при `HouseFallback::Error`.
/// * [`HouseError::DegenerateGeometry`] — вырожденная геометрия или
///   нарушение инвариантов `Houses` для остальных систем (и для fallback).
/// * Ошибки времени/диапазона/наблюдателя — из астрономического слоя.
/// * Драконический зодиак без эфемериды — [`Error::Input`] с
///   [`InputError::InvalidValue`] и полем `zodiac`.
pub fn houses(
    moment: &Moment,
    observer: &Observer,
    zodiac: Zodiac,
    options: &HouseOptions,
) -> Result<WithWarnings<Houses>, Error> {
    validate_house_options(options)?;
    let offset_deg = zodiac_offset_without_ephemeris(zodiac, moment)?;
    houses_with_offset(moment, observer, offset_deg, options)
}

/// Вычисляет дома и мадхья в выбранном зодиаке, включая драконический.
///
/// Отличается от [`houses`] тем, что принимает эфемериду для драконического
/// зодиака ([`zodiac_offset_degrees`]). Для тропического и сидерического
/// зодиака результат совпадает с [`houses`].
///
/// # Ошибки
///
/// Те же, что у [`houses`], плюс ошибки эфемериды для драконического зодиака.
pub fn houses_with_ephemeris(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    observer: &Observer,
    zodiac: Zodiac,
    options: &HouseOptions,
) -> Result<WithWarnings<Houses>, Error> {
    validate_house_options(options)?;
    let offset_deg = zodiac_offset_degrees(ephemeris, moment, zodiac)?;
    houses_with_offset(moment, observer, offset_deg, options)
}

fn validate_house_options(options: &HouseOptions) -> Result<(), Error> {
    if !is_supported_system(options.system) {
        return Err(Error::Input(InputError::InvalidValue {
            field: "house_system",
            message: "unsupported house system",
        }));
    }
    if !is_supported_fallback(options.fallback) {
        return Err(Error::Input(InputError::InvalidValue {
            field: "house_fallback",
            message: "unsupported house fallback",
        }));
    }
    Ok(())
}

/// Дома по уже вычисленному сдвигу зодиака.
pub(crate) fn houses_with_offset(
    moment: &Moment,
    observer: &Observer,
    offset_deg: f64,
    options: &HouseOptions,
) -> Result<WithWarnings<Houses>, Error> {
    let (armc_deg, obliquity_deg, latitude_deg) = geometry(moment, observer)?;

    let requested = options.system;
    match build_houses(requested, armc_deg, obliquity_deg, latitude_deg, offset_deg) {
        Ok(value) => Ok(WithWarnings::new(value, Vec::new())),
        Err(failure) => {
            let used = match options.fallback {
                HouseFallback::Error => {
                    return Err(failure.into_error(requested, latitude_deg));
                }
                HouseFallback::Porphyry => HouseSystem::Porphyry,
                HouseFallback::WholeSign => HouseSystem::WholeSign,
                _ => {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "house_fallback",
                        message: "unsupported house fallback",
                    }));
                }
            };
            if used == requested {
                return Err(failure.into_error(requested, latitude_deg));
            }
            let value = build_houses(used, armc_deg, obliquity_deg, latitude_deg, offset_deg)
                .map_err(|fallback_failure| fallback_failure.into_error(used, latitude_deg))?;
            let warning = Warning::HouseFallback {
                requested,
                used,
                reason: failure.reason,
            };
            Ok(WithWarnings::new(value, vec![warning]))
        }
    }
}

fn is_supported_system(system: HouseSystem) -> bool {
    matches!(
        system,
        HouseSystem::WholeSign
            | HouseSystem::EqualAsc
            | HouseSystem::EqualMc
            | HouseSystem::Porphyry
            | HouseSystem::Alcabitius
            | HouseSystem::Placidus
            | HouseSystem::Koch
            | HouseSystem::Regiomontanus
            | HouseSystem::Campanus
            | HouseSystem::Sripati
    )
}

fn is_supported_fallback(fallback: HouseFallback) -> bool {
    matches!(
        fallback,
        HouseFallback::Error | HouseFallback::Porphyry | HouseFallback::WholeSign
    )
}

/// ARMC, истинная наклонность и широта в градусах.
fn geometry(moment: &Moment, observer: &Observer) -> Result<(f64, f64, f64), Error> {
    let armc_deg = armc(moment, observer)?;
    let obliquity_rad = true_obliquity_iau2006(moment.tt())?;
    let obliquity_deg = obliquity_rad.to_degrees();
    let latitude_deg = observer.latitude().degrees();
    require_finite_angle(armc_deg, "armc_degrees")?;
    require_finite_angle(obliquity_deg, "true_obliquity_degrees")?;
    require_finite_angle(latitude_deg, "geographic_latitude_degrees")?;
    Ok((armc_deg, obliquity_deg, latitude_deg))
}

fn require_finite_angle(value: f64, field: &'static str) -> Result<f64, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::Input(InputError::NonFinite { field }))
    }
}

fn normalize_degrees_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(FULL_TURN_DEG);
    if remainder.is_finite() && remainder > 0.0 && remainder < FULL_TURN_DEG {
        remainder
    } else {
        0.0
    }
}

fn wrap_degrees_180(degrees: f64) -> f64 {
    let normalized = normalize_degrees_360(degrees);
    if normalized > HALF_TURN_DEG {
        normalized - FULL_TURN_DEG
    } else {
        normalized
    }
}

fn make_longitude(degrees: f64, field: &'static str) -> Result<EclipticLongitude, Error> {
    require_finite_angle(degrees, field)?;
    EclipticLongitude::from_degrees(degrees)
}

fn offset_longitude(
    longitude: EclipticLongitude,
    offset_deg: f64,
) -> Result<EclipticLongitude, Error> {
    make_longitude(
        normalize_degrees_360(longitude.degrees() + offset_deg),
        "angle.offset",
    )
}

fn forward_midpoint(start_deg: f64, end_deg: f64) -> f64 {
    normalize_degrees_360(start_deg + 0.5 * normalize_degrees_360(end_deg - start_deg))
}

/// Пересечение эклиптики с большим кругом (формула `ecl_at_ra`, §5.1).
fn ecliptic_at_ra(ra_deg: f64, pole_latitude_deg: f64, obliquity_deg: f64) -> f64 {
    let ra = ra_deg.to_radians();
    let pole = pole_latitude_deg.to_radians();
    let obliquity = obliquity_deg.to_radians();
    let denominator = obliquity.cos() * ra.cos() - pole.tan() * obliquity.sin();
    normalize_degrees_360(ra.sin().atan2(denominator).to_degrees())
}

fn midheaven_tropical(armc_deg: f64, obliquity_deg: f64) -> f64 {
    let armc = armc_deg.to_radians();
    let obliquity = obliquity_deg.to_radians();
    normalize_degrees_360(armc.sin().atan2(armc.cos() * obliquity.cos()).to_degrees())
}

fn ascendant_tropical(armc_deg: f64, obliquity_deg: f64, latitude_deg: f64) -> f64 {
    ecliptic_at_ra(armc_deg + QUARTER_TURN_DEG, latitude_deg, obliquity_deg)
}

/// ASC и MC с полярной ориентацией: если `norm(ASC − MC) > 180°` (MC
/// оказалась по «неправильную» сторону от ASC, внутри полярного круга),
/// берётся противоположная точка ASC (`+180°`), как в Swiss
/// (`difdeg2n(ASC, MC) < 0`). Вне полярных областей это не срабатывает и
/// не меняет примеры §5.3.
fn ascendant_midheaven_tropical(
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> (f64, f64) {
    let midheaven = midheaven_tropical(armc_deg, obliquity_deg);
    let mut ascendant = ascendant_tropical(armc_deg, obliquity_deg, latitude_deg);
    if normalize_degrees_360(ascendant - midheaven) > HALF_TURN_DEG {
        ascendant = normalize_degrees_360(ascendant + HALF_TURN_DEG);
    }
    (ascendant, midheaven)
}

/// Vertex: западная точка пересечения эклиптики с первым вертикалом.
///
/// Кандидат — `ecl_at_ra(ARMC − 90°, 90° − φ; ε)`. В южном полушарии
/// формула может вернуть восточную точку; выбираем ту, у которой часовой
/// угол `(ARMC − α) mod 360°` лежит в `[0°, 180°]` (западная половина
/// неба). Сверено с `swe.houses_armc`/`ascmc[3]` на сетке широт и ARMC.
fn vertex_tropical(armc_deg: f64, obliquity_deg: f64, latitude_deg: f64) -> f64 {
    let candidate = ecliptic_at_ra(
        armc_deg - QUARTER_TURN_DEG,
        QUARTER_TURN_DEG - latitude_deg,
        obliquity_deg,
    );
    let lambda = candidate.to_radians();
    let obliquity = obliquity_deg.to_radians();
    let alpha_deg = normalize_degrees_360(
        (lambda.sin() * obliquity.cos())
            .atan2(lambda.cos())
            .to_degrees(),
    );
    let hour_angle = normalize_degrees_360(armc_deg - alpha_deg);
    if hour_angle <= HALF_TURN_DEG {
        candidate
    } else {
        normalize_degrees_360(candidate + HALF_TURN_DEG)
    }
}

fn tropical_angles(
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> Result<TropicalAngles, Error> {
    require_finite_angle(armc_deg, "armc_degrees")?;
    require_finite_angle(obliquity_deg, "true_obliquity_degrees")?;
    require_finite_angle(latitude_deg, "geographic_latitude_degrees")?;
    let (ascendant_deg, midheaven_deg) =
        ascendant_midheaven_tropical(armc_deg, obliquity_deg, latitude_deg);
    let ascendant = require_finite_angle(ascendant_deg, "angles.ascendant")?;
    let midheaven = require_finite_angle(midheaven_deg, "angles.midheaven")?;
    let vertex = require_finite_angle(
        vertex_tropical(armc_deg, obliquity_deg, latitude_deg),
        "angles.vertex",
    )?;
    Ok(TropicalAngles {
        ascendant,
        midheaven,
        vertex,
    })
}

#[derive(Clone, Copy, Debug)]
struct TropicalHouses {
    boundaries: [f64; 12],
    madhyas: [f64; 12],
}

#[derive(Clone, Copy, Debug)]
struct ComputeFailure {
    reason: HouseUndefinedReason,
    latitude_undefined: bool,
}

impl ComputeFailure {
    const fn latitude(reason: HouseUndefinedReason) -> Self {
        Self {
            reason,
            latitude_undefined: true,
        }
    }

    const fn geometry(reason: HouseUndefinedReason) -> Self {
        Self {
            reason,
            latitude_undefined: false,
        }
    }

    fn into_error(self, system: HouseSystem, latitude_deg: f64) -> Error {
        if self.latitude_undefined {
            Error::House(HouseError::UndefinedAtLatitude {
                system,
                latitude_deg,
                reason: self.reason,
            })
        } else {
            Error::House(HouseError::DegenerateGeometry {
                system,
                reason: self.reason,
            })
        }
    }
}

fn build_houses(
    system: HouseSystem,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
    ayanamsha_deg: f64,
) -> Result<Houses, ComputeFailure> {
    let tropical =
        compute_tropical_houses(system, armc_deg, obliquity_deg, latitude_deg, ayanamsha_deg)?;
    let mut boundaries = [EclipticLongitude::from_degrees(0.0)
        .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;
        12];
    let mut madhyas = boundaries;
    for index in 0..12 {
        let boundary_deg = normalize_degrees_360(tropical.boundaries[index] - ayanamsha_deg);
        let madhya_deg = normalize_degrees_360(tropical.madhyas[index] - ayanamsha_deg);
        boundaries[index] = make_longitude(boundary_deg, "houses.boundary")
            .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;
        madhyas[index] = make_longitude(madhya_deg, "houses.madhya")
            .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;
    }
    Houses::new(system, boundaries, madhyas).map_err(|error| match error {
        Error::House(HouseError::DegenerateGeometry { reason, .. }) => {
            ComputeFailure::geometry(reason)
        }
        _ => ComputeFailure::geometry(HouseUndefinedReason::NoSolution),
    })
}

fn compute_tropical_houses(
    system: HouseSystem,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
    ayanamsha_deg: f64,
) -> Result<TropicalHouses, ComputeFailure> {
    require_finite_angle(armc_deg, "armc_degrees")
        .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;
    require_finite_angle(obliquity_deg, "true_obliquity_degrees")
        .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;
    require_finite_angle(latitude_deg, "geographic_latitude_degrees")
        .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;

    let (ascendant_deg, midheaven_deg) =
        ascendant_midheaven_tropical(armc_deg, obliquity_deg, latitude_deg);
    let ascendant = require_finite_angle(ascendant_deg, "houses.ascendant")
        .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;
    let midheaven = require_finite_angle(midheaven_deg, "houses.midheaven")
        .map_err(|_| ComputeFailure::geometry(HouseUndefinedReason::NonFinite))?;

    match system {
        HouseSystem::WholeSign => {
            let selected_asc = normalize_degrees_360(ascendant - ayanamsha_deg);
            let selected_base = (selected_asc / SIGN_SPAN_DEG).floor() * SIGN_SPAN_DEG;
            let tropical_base = normalize_degrees_360(selected_base + ayanamsha_deg);
            let mut boundaries = [0.0; 12];
            for (index, boundary) in boundaries.iter_mut().enumerate() {
                *boundary = normalize_degrees_360(tropical_base + SIGN_SPAN_DEG * index as f64);
            }
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::EqualAsc => {
            let mut boundaries = [0.0; 12];
            for (index, boundary) in boundaries.iter_mut().enumerate() {
                *boundary = normalize_degrees_360(ascendant + SIGN_SPAN_DEG * index as f64);
            }
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::EqualMc => {
            let mut boundaries = [0.0; 12];
            for (index, boundary) in boundaries.iter_mut().enumerate() {
                *boundary = normalize_degrees_360(
                    midheaven + QUARTER_TURN_DEG + SIGN_SPAN_DEG * index as f64,
                );
            }
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Porphyry => {
            let boundaries = porphyry_points(ascendant, midheaven);
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Sripati => {
            let madhyas = porphyry_points(ascendant, midheaven);
            let boundaries = midpoints_from_madhyas(&madhyas);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Alcabitius => {
            let boundaries =
                alcabitius_cusps(ascendant, midheaven, armc_deg, obliquity_deg, latitude_deg)?;
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Placidus => {
            let boundaries =
                placidus_cusps(ascendant, midheaven, armc_deg, obliquity_deg, latitude_deg)?;
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Koch => {
            let boundaries =
                koch_cusps(ascendant, midheaven, armc_deg, obliquity_deg, latitude_deg)?;
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Regiomontanus => {
            let boundaries =
                regiomontanus_cusps(ascendant, midheaven, armc_deg, obliquity_deg, latitude_deg)?;
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        HouseSystem::Campanus => {
            let boundaries =
                campanus_cusps(ascendant, midheaven, armc_deg, obliquity_deg, latitude_deg)?;
            let madhyas = midpoints_from_boundaries(&boundaries);
            Ok(TropicalHouses {
                boundaries,
                madhyas,
            })
        }
        _ => Err(ComputeFailure::geometry(HouseUndefinedReason::NoSolution)),
    }
}

fn midpoints_from_boundaries(boundaries: &[f64; 12]) -> [f64; 12] {
    let mut madhyas = [0.0; 12];
    for (index, madhya) in madhyas.iter_mut().enumerate() {
        let next = (index + 1) % 12;
        *madhya = forward_midpoint(boundaries[index], boundaries[next]);
    }
    madhyas
}

fn midpoints_from_madhyas(madhyas: &[f64; 12]) -> [f64; 12] {
    let mut boundaries = [0.0; 12];
    for (index, boundary) in boundaries.iter_mut().enumerate() {
        let previous = (index + 11) % 12;
        *boundary = forward_midpoint(madhyas[previous], madhyas[index]);
    }
    boundaries
}

fn opposite_fill(cusps: &mut [f64; 12], ascendant: f64, midheaven: f64) {
    cusps[0] = ascendant;
    cusps[9] = midheaven;
    cusps[3] = normalize_degrees_360(midheaven + HALF_TURN_DEG);
    cusps[4] = normalize_degrees_360(cusps[10] + HALF_TURN_DEG);
    cusps[5] = normalize_degrees_360(cusps[11] + HALF_TURN_DEG);
    cusps[6] = normalize_degrees_360(ascendant + HALF_TURN_DEG);
    cusps[7] = normalize_degrees_360(cusps[1] + HALF_TURN_DEG);
    cusps[8] = normalize_degrees_360(cusps[2] + HALF_TURN_DEG);
}

fn porphyry_points(ascendant: f64, midheaven: f64) -> [f64; 12] {
    let quadrant_capricorn = normalize_degrees_360(ascendant - midheaven);
    let quadrant_asc = HALF_TURN_DEG - quadrant_capricorn;
    let mut points = [0.0; 12];
    points[0] = ascendant;
    points[1] = normalize_degrees_360(ascendant + quadrant_asc / 3.0);
    points[2] = normalize_degrees_360(ascendant + 2.0 * quadrant_asc / 3.0);
    points[9] = midheaven;
    points[10] = normalize_degrees_360(midheaven + quadrant_capricorn / 3.0);
    points[11] = normalize_degrees_360(midheaven + 2.0 * quadrant_capricorn / 3.0);
    opposite_fill(&mut points, ascendant, midheaven);
    points
}

fn polar_limit(obliquity_deg: f64) -> f64 {
    QUARTER_TURN_DEG - obliquity_deg
}

fn check_polar(obliquity_deg: f64, latitude_deg: f64) -> Result<(), ComputeFailure> {
    if latitude_deg.abs() >= polar_limit(obliquity_deg) {
        return Err(ComputeFailure::latitude(HouseUndefinedReason::Circumpolar));
    }
    Ok(())
}

fn placidus_cusps(
    ascendant: f64,
    midheaven: f64,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> Result<[f64; 12], ComputeFailure> {
    check_polar(obliquity_deg, latitude_deg)?;
    let obliquity = obliquity_deg.to_radians();
    let latitude = latitude_deg.to_radians();
    let tan_latitude = latitude.tan();
    if !tan_latitude.is_finite() {
        return Err(ComputeFailure::latitude(HouseUndefinedReason::NoSolution));
    }
    let mut cusps = [0.0; 12];
    let specifications = [
        (10usize, 30.0_f64, 1.0_f64 / 3.0_f64),
        (11usize, 60.0_f64, 2.0_f64 / 3.0_f64),
        (1usize, 120.0_f64, 2.0_f64 / 3.0_f64),
        (2usize, 150.0_f64, 1.0_f64 / 3.0_f64),
    ];
    for (house_index, delta_deg, coefficient) in specifications {
        let x_deg = armc_deg + delta_deg;
        let mut lambda = ecliptic_at_ra(x_deg, 0.0, obliquity_deg);
        let mut converged = false;
        for _ in 0..PLACIDUS_MAX_ITERATIONS {
            let lambda_ram = lambda.to_radians();
            let sin_declination = (obliquity.sin() * lambda_ram.sin()).clamp(-1.0, 1.0);
            let declination = sin_declination.asin();
            let tan_declination = declination.tan();
            let product = tan_latitude * tan_declination;
            if !product.is_finite() || product.abs() >= 1.0 {
                return Err(ComputeFailure::latitude(HouseUndefinedReason::NoSolution));
            }
            let argument = coefficient * product.asin();
            let next = if tan_declination.abs() < 1e-15 {
                normalize_degrees_360(x_deg)
            } else {
                let pole_latitude = (argument.sin() / tan_declination).atan().to_degrees();
                ecliptic_at_ra(x_deg, pole_latitude, obliquity_deg)
            };
            if !next.is_finite() {
                return Err(ComputeFailure::geometry(HouseUndefinedReason::NonFinite));
            }
            let change = wrap_degrees_180(next - lambda).abs();
            lambda = next;
            if change < PLACIDUS_TOLERANCE_DEG {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(ComputeFailure::latitude(HouseUndefinedReason::NoSolution));
        }
        cusps[house_index] = lambda;
    }
    opposite_fill(&mut cusps, ascendant, midheaven);
    Ok(cusps)
}

fn koch_cusps(
    ascendant: f64,
    midheaven: f64,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> Result<[f64; 12], ComputeFailure> {
    check_polar(obliquity_deg, latitude_deg)?;
    let obliquity = obliquity_deg.to_radians();
    let latitude = latitude_deg.to_radians();
    let midheaven_rad = midheaven.to_radians();
    let cos_latitude = latitude.cos();
    if cos_latitude.abs() < EPSILON {
        return Err(ComputeFailure::latitude(HouseUndefinedReason::NoSolution));
    }
    let sin_a = midheaven_rad.sin() * obliquity.sin() / cos_latitude;
    if !sin_a.is_finite() || sin_a.abs() > 1.0 {
        return Err(ComputeFailure::latitude(HouseUndefinedReason::NoSolution));
    }
    let a = sin_a.asin();
    let cos_a = a.cos();
    if cos_a.abs() < EPSILON {
        return Err(ComputeFailure::latitude(HouseUndefinedReason::NoSolution));
    }
    let c = (latitude.tan() / cos_a).atan();
    let asc_argument = (c.sin() * sin_a).clamp(-1.0, 1.0);
    let ad3 = asc_argument.asin().to_degrees() / 3.0;
    let mut cusps = [0.0; 12];
    cusps[10] = ecliptic_at_ra(armc_deg + 30.0 - 2.0 * ad3, latitude_deg, obliquity_deg);
    cusps[11] = ecliptic_at_ra(armc_deg + 60.0 - ad3, latitude_deg, obliquity_deg);
    cusps[1] = ecliptic_at_ra(armc_deg + 120.0 + ad3, latitude_deg, obliquity_deg);
    cusps[2] = ecliptic_at_ra(armc_deg + 150.0 + 2.0 * ad3, latitude_deg, obliquity_deg);
    opposite_fill(&mut cusps, ascendant, midheaven);
    Ok(cusps)
}

fn regiomontanus_cusps(
    ascendant: f64,
    midheaven: f64,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> Result<[f64; 12], ComputeFailure> {
    ensure_non_polar_geometry(latitude_deg)?;
    let latitude = latitude_deg.to_radians();
    let tan_latitude = latitude.tan();
    let pole_latitude = |hour_angle_deg: f64| -> f64 {
        (tan_latitude * hour_angle_deg.to_radians().sin())
            .atan()
            .to_degrees()
    };
    let mut cusps = [0.0; 12];
    cusps[10] = ecliptic_at_ra(armc_deg + 30.0, pole_latitude(30.0), obliquity_deg);
    cusps[11] = ecliptic_at_ra(armc_deg + 60.0, pole_latitude(60.0), obliquity_deg);
    cusps[1] = ecliptic_at_ra(armc_deg + 120.0, pole_latitude(120.0), obliquity_deg);
    cusps[2] = ecliptic_at_ra(armc_deg + 150.0, pole_latitude(150.0), obliquity_deg);
    opposite_fill(&mut cusps, ascendant, midheaven);
    ensure_finite_cusps(&cusps)?;
    Ok(cusps)
}

fn campanus_cusps(
    ascendant: f64,
    midheaven: f64,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> Result<[f64; 12], ComputeFailure> {
    ensure_non_polar_geometry(latitude_deg)?;
    let latitude = latitude_deg.to_radians();
    let sqrt3 = 3.0_f64.sqrt();
    let sin_latitude = latitude.sin();
    let f1 = (sin_latitude / 2.0).asin().to_degrees();
    let f2 = (sqrt3 / 2.0 * sin_latitude).asin().to_degrees();
    let x1 = (sqrt3 / latitude.cos()).atan().to_degrees();
    let x2 = (1.0 / (sqrt3 * latitude.cos())).atan().to_degrees();
    let mut cusps = [0.0; 12];
    cusps[10] = ecliptic_at_ra(armc_deg + 90.0 - x1, f1, obliquity_deg);
    cusps[11] = ecliptic_at_ra(armc_deg + 90.0 - x2, f2, obliquity_deg);
    cusps[1] = ecliptic_at_ra(armc_deg + 90.0 + x2, f2, obliquity_deg);
    cusps[2] = ecliptic_at_ra(armc_deg + 90.0 + x1, f1, obliquity_deg);
    opposite_fill(&mut cusps, ascendant, midheaven);
    ensure_finite_cusps(&cusps)?;
    Ok(cusps)
}

fn alcabitius_cusps(
    ascendant: f64,
    midheaven: f64,
    armc_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> Result<[f64; 12], ComputeFailure> {
    ensure_non_polar_geometry(latitude_deg)?;
    let obliquity = obliquity_deg.to_radians();
    let latitude = latitude_deg.to_radians();
    let ascendant_rad = ascendant.to_radians();
    let declination = (obliquity.sin() * ascendant_rad.sin())
        .clamp(-1.0, 1.0)
        .asin();
    let r = -latitude.tan() * declination.tan();
    if !r.is_finite() {
        return Err(ComputeFailure::geometry(HouseUndefinedReason::NonFinite));
    }
    // Swiss и §5.2.6 ограничивают аргумент отрезком [-1, 1]; при r = ±1
    // полудуга вырождается, дальнейшие инварианты Houses это поймают.
    let r = r.clamp(-1.0, 1.0);
    let ascendant_semiarc = r.acos().to_degrees();
    let descendant_semiarc = HALF_TURN_DEG - ascendant_semiarc;
    let mut cusps = [0.0; 12];
    cusps[10] = ecliptic_at_ra(armc_deg + ascendant_semiarc / 3.0, 0.0, obliquity_deg);
    cusps[11] = ecliptic_at_ra(armc_deg + 2.0 * ascendant_semiarc / 3.0, 0.0, obliquity_deg);
    cusps[1] = ecliptic_at_ra(
        armc_deg + HALF_TURN_DEG - 2.0 * descendant_semiarc / 3.0,
        0.0,
        obliquity_deg,
    );
    cusps[2] = ecliptic_at_ra(
        armc_deg + HALF_TURN_DEG - descendant_semiarc / 3.0,
        0.0,
        obliquity_deg,
    );
    opposite_fill(&mut cusps, ascendant, midheaven);
    ensure_finite_cusps(&cusps)?;
    Ok(cusps)
}

fn ensure_non_polar_geometry(latitude_deg: f64) -> Result<(), ComputeFailure> {
    if latitude_deg.abs() >= QUARTER_TURN_DEG - EPSILON {
        return Err(ComputeFailure::geometry(HouseUndefinedReason::NonFinite));
    }
    Ok(())
}

fn ensure_finite_cusps(cusps: &[f64; 12]) -> Result<(), ComputeFailure> {
    if cusps.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(ComputeFailure::geometry(HouseUndefinedReason::NonFinite))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWISS_GRID: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/swiss_houses_grid.txt"
    ));

    type Cusps6 = [(i32, i32, f64); 6];
    type SystemCusps = [(HouseSystem, Cusps6); 10];

    fn dms(degrees: i32, minutes: i32, seconds: f64) -> f64 {
        f64::from(degrees) + f64::from(minutes) / 60.0 + seconds / 3600.0
    }

    fn angular_difference_arcsec(actual: f64, expected: f64) -> f64 {
        let normalized = normalize_degrees_360(actual - expected);
        let signed = if normalized > HALF_TURN_DEG {
            normalized - FULL_TURN_DEG
        } else {
            normalized
        };
        signed * 3600.0
    }

    fn assert_within(actual: f64, expected: f64, tolerance_arcsec: f64, context: &str) {
        let diff = angular_difference_arcsec(actual, expected).abs();
        assert!(
            diff <= tolerance_arcsec,
            "{context}: actual {actual:.10} deg, expected {expected:.10} deg, diff {diff:.5}\" > {tolerance_arcsec}\""
        );
    }

    fn system_from_code(code: &str) -> HouseSystem {
        match code {
            "P" => HouseSystem::Placidus,
            "K" => HouseSystem::Koch,
            "R" => HouseSystem::Regiomontanus,
            "C" => HouseSystem::Campanus,
            "O" => HouseSystem::Porphyry,
            "B" => HouseSystem::Alcabitius,
            "A" => HouseSystem::EqualAsc,
            "D" => HouseSystem::EqualMc,
            "W" => HouseSystem::WholeSign,
            "S" => HouseSystem::Sripati,
            other => panic!("unknown system code {other}"),
        }
    }

    #[test]
    fn greenwich_example_angles_and_opposites() {
        let armc = dms(280, 27, 25.4608);
        let obliquity = dms(23, 26, 15.6362);
        let latitude = 51.5;
        let raw = tropical_angles(armc, obliquity, latitude).expect("finite angles");
        assert_within(raw.ascendant, dms(24, 17, 14.2983), 0.05, "Greenwich ASC");
        assert_within(raw.midheaven, dms(279, 36, 39.9161), 0.05, "Greenwich MC");
        // Swiss 2.10.03 houses_armc(..., 'P')[1][3] при тех же ARMC/eps/phi.
        assert_within(raw.vertex, dms(188, 28, 15.9802), 0.05, "Greenwich Vertex");

        let angles = Angles::from_tropical(raw, 0.0).expect("valid Angles");
        assert_within(
            angles.descendant().degrees(),
            angles.ascendant().degrees() + HALF_TURN_DEG,
            1e-6,
            "DSC = ASC + 180",
        );
        assert_within(
            angles.imum_coeli().degrees(),
            angles.midheaven().degrees() + HALF_TURN_DEG,
            1e-6,
            "IC = MC + 180",
        );
        assert_within(
            angles.anti_vertex().degrees(),
            angles.vertex().degrees() + HALF_TURN_DEG,
            1e-6,
            "AntiVertex = Vertex + 180",
        );

        // Сидерическая проекция — сдвиг на −ayanamsha.
        let sidereal = Angles::from_tropical(raw, 23.5).expect("valid sidereal Angles");
        assert_within(
            sidereal.ascendant().degrees(),
            raw.ascendant - 23.5,
            1e-6,
            "sidereal ASC shift",
        );
        assert_within(
            sidereal.descendant().degrees(),
            sidereal.ascendant().degrees() + HALF_TURN_DEG,
            1e-6,
            "sidereal DSC = ASC + 180",
        );
    }

    #[test]
    fn vertex_uses_western_intersection_in_southern_hemisphere() {
        let armc = dms(280, 27, 25.4608);
        let obliquity = dms(23, 26, 15.6362);
        // При φ = −10° формула даёт восточную точку 352.36°; Vertex —
        // западная 172.36° (Swiss houses_armc → ascmc[3]).
        assert_within(
            vertex_tropical(armc, obliquity, -10.0),
            dms(172, 21, 44.8569),
            0.05,
            "southern Vertex",
        );
        // На экваторе первый вертикал совпадает с небесным экватором.
        assert_within(
            vertex_tropical(armc, obliquity, 0.0),
            180.0,
            0.05,
            "equatorial Vertex",
        );
        // Южное полушарие на примере Сиднея.
        let sydney_armc = dms(71, 39, 58.9408);
        assert_within(
            vertex_tropical(sydney_armc, obliquity, -33.8688),
            347.870_254_5,
            0.05,
            "Sydney Vertex",
        );
    }

    #[test]
    fn greenwich_example_all_ten_systems_match_documented_table() {
        let armc = dms(280, 27, 25.4608);
        let obliquity = dms(23, 26, 15.6362);
        let latitude = 51.5;
        let expected: SystemCusps = [
            (
                HouseSystem::Placidus,
                [
                    (24, 17, 14.30),
                    (61, 9, 42.48),
                    (82, 1, 48.04),
                    (99, 36, 39.92),
                    (119, 3, 12.14),
                    (147, 41, 14.55),
                ],
            ),
            (
                HouseSystem::Koch,
                [
                    (24, 17, 14.30),
                    (58, 59, 59.49),
                    (82, 9, 35.99),
                    (99, 36, 39.92),
                    (123, 32, 13.19),
                    (159, 31, 4.39),
                ],
            ),
            (
                HouseSystem::Regiomontanus,
                [
                    (24, 17, 14.30),
                    (67, 46, 48.53),
                    (86, 32, 42.82),
                    (99, 36, 39.92),
                    (114, 24, 36.94),
                    (142, 13, 18.01),
                ],
            ),
            (
                HouseSystem::Campanus,
                [
                    (24, 17, 14.30),
                    (77, 14, 1.35),
                    (91, 11, 59.90),
                    (99, 36, 39.92),
                    (108, 43, 1.11),
                    (127, 18, 22.94),
                ],
            ),
            (
                HouseSystem::Porphyry,
                [
                    (24, 17, 14.30),
                    (49, 23, 42.84),
                    (74, 30, 11.38),
                    (99, 36, 39.92),
                    (134, 30, 11.38),
                    (169, 23, 42.84),
                ],
            ),
            (
                HouseSystem::Alcabitius,
                [
                    (24, 17, 14.30),
                    (50, 54, 44.61),
                    (75, 41, 41.64),
                    (99, 36, 39.92),
                    (132, 0, 24.39),
                    (167, 28, 29.13),
                ],
            ),
            (
                HouseSystem::EqualAsc,
                [
                    (24, 17, 14.30),
                    (54, 17, 14.30),
                    (84, 17, 14.30),
                    (114, 17, 14.30),
                    (144, 17, 14.30),
                    (174, 17, 14.30),
                ],
            ),
            (
                HouseSystem::EqualMc,
                [
                    (9, 36, 39.92),
                    (39, 36, 39.92),
                    (69, 36, 39.92),
                    (99, 36, 39.92),
                    (129, 36, 39.92),
                    (159, 36, 39.92),
                ],
            ),
            (
                HouseSystem::WholeSign,
                [
                    (0, 0, 0.00),
                    (30, 0, 0.00),
                    (60, 0, 0.00),
                    (90, 0, 0.00),
                    (120, 0, 0.00),
                    (150, 0, 0.00),
                ],
            ),
            (
                HouseSystem::Sripati,
                [
                    (6, 50, 28.57),
                    (36, 50, 28.57),
                    (61, 56, 57.11),
                    (87, 3, 25.65),
                    (117, 3, 25.65),
                    (151, 56, 57.11),
                ],
            ),
        ];

        for (system, expected_cusps) in expected {
            let actual = compute_tropical_houses(system, armc, obliquity, latitude, 0.0)
                .unwrap_or_else(|error| panic!("{system}: {error:?}"));
            for (index, (degrees, minutes, seconds)) in expected_cusps.into_iter().enumerate() {
                assert_within(
                    actual.boundaries[index],
                    dms(degrees, minutes, seconds),
                    0.05,
                    &format!("{system} c{}", index + 1),
                );
                assert_within(
                    actual.boundaries[index + 6],
                    actual.boundaries[index] + HALF_TURN_DEG,
                    1e-7,
                    &format!("{system} opposite c{}", index + 1),
                );
            }
            let built = build_houses(system, armc, obliquity, latitude, 0.0)
                .unwrap_or_else(|error| panic!("{system} build failed: {error:?}"));
            assert_eq!(built.system(), system);
        }
    }

    #[test]
    fn sydney_example_south_hemisphere_matches_documented_table() {
        let armc = dms(71, 39, 58.9408);
        let obliquity = dms(23, 26, 15.6362);
        let latitude = -33.8688;
        let angles = tropical_angles(armc, obliquity, latitude).expect("finite angles");
        assert_within(angles.ascendant, dms(152, 29, 20.0729), 0.05, "Sydney ASC");
        assert_within(angles.midheaven, dms(73, 5, 21.0726), 0.05, "Sydney MC");

        let placidus =
            compute_tropical_houses(HouseSystem::Placidus, armc, obliquity, latitude, 0.0)
                .expect("Sydney Placidus");
        let placidus_expected = [
            (152, 29, 20.07),
            (195, 40, 39.24),
            (228, 7, 53.58),
            (253, 5, 21.07),
            (275, 33, 48.27),
            (299, 58, 45.98),
        ];
        for (index, (d, m, s)) in placidus_expected.into_iter().enumerate() {
            assert_within(
                placidus.boundaries[index],
                dms(d, m, s),
                0.05,
                &format!("Sydney Placidus c{}", index + 1),
            );
        }

        let porphyry =
            compute_tropical_houses(HouseSystem::Porphyry, armc, obliquity, latitude, 0.0)
                .expect("Sydney Porphyry");
        let porphyry_expected = [
            (0usize, (152, 29, 20.07)),
            (1, (186, 1, 20.41)),
            (2, (219, 33, 20.74)),
            (3, (253, 5, 21.07)),
            (4, (279, 33, 20.74)),
            (5, (306, 1, 20.41)),
            (10, (99, 33, 20.74)),
            (11, (126, 1, 20.41)),
        ];
        for (index, (d, m, s)) in porphyry_expected {
            assert_within(
                porphyry.boundaries[index],
                dms(d, m, s),
                0.05,
                &format!("Sydney Porphyry c{}", index + 1),
            );
        }
        // Южное полушарие не зеркалит номера домов: ASC — начало 1-го, MC — 10-го.
        assert_within(porphyry.boundaries[0], angles.ascendant, 1e-9, "Sydney c1");
        assert_within(porphyry.boundaries[9], angles.midheaven, 1e-9, "Sydney c10");
    }

    #[test]
    fn polar_angles_use_oriented_ascendant() {
        let armc = dms(299, 24, 44.54);
        let obliquity = dms(23, 26, 15.6362);
        let latitude = 69.6492;
        let raw = tropical_angles(armc, obliquity, latitude).expect("finite polar angles");
        // Swiss houses_ex(..., 'O'): ASC 299°04′44.57″, MC 297°20′59.65″.
        assert_within(raw.ascendant, dms(299, 4, 44.57), 0.05, "Tromso ASC");
        assert_within(raw.midheaven, dms(297, 20, 59.65), 0.05, "Tromso MC");
    }

    #[test]
    fn polar_placidus_and_koch_are_circumpolar_while_porphyry_is_valid() {
        let armc = dms(299, 24, 44.54);
        let obliquity = dms(23, 26, 15.6362);
        let latitude = 69.6492;
        for system in [HouseSystem::Placidus, HouseSystem::Koch] {
            let failure = compute_tropical_houses(system, armc, obliquity, latitude, 0.0)
                .expect_err("polar Placidus/Koch must fail");
            assert_eq!(failure.reason, HouseUndefinedReason::Circumpolar);
            assert!(failure.latitude_undefined);
        }
        let porphyry = build_houses(HouseSystem::Porphyry, armc, obliquity, latitude, 0.0)
            .expect("Porphyry remains valid inside polar circle");
        assert_eq!(porphyry.system(), HouseSystem::Porphyry);
    }

    #[test]
    fn sripati_madhyas_are_porphyry_points_and_boundaries_differ() {
        let armc = dms(280, 27, 25.4608);
        let obliquity = dms(23, 26, 15.6362);
        let latitude = 51.5;
        let porphyry =
            compute_tropical_houses(HouseSystem::Porphyry, armc, obliquity, latitude, 0.0)
                .expect("Porphyry");
        let sripati = compute_tropical_houses(HouseSystem::Sripati, armc, obliquity, latitude, 0.0)
            .expect("Sripati");
        for index in 0..12 {
            assert_within(
                sripati.madhyas[index],
                porphyry.boundaries[index],
                1e-9,
                "Sripati madhya = Porphyry point",
            );
        }
        let max_boundary_diff = (0..12)
            .map(|index| {
                angular_difference_arcsec(sripati.boundaries[index], porphyry.boundaries[index])
                    .abs()
            })
            .fold(0.0_f64, f64::max);
        assert!(
            max_boundary_diff > 3600.0,
            "Sripati boundaries must differ from Porphyry cusps (got {max_boundary_diff}\")"
        );
        build_houses(HouseSystem::Sripati, armc, obliquity, latitude, 0.0)
            .expect("Sripati satisfies Houses invariants");
    }

    #[test]
    fn swiss_ephemeris_grid_matches_all_systems() {
        // 4 даты × 3 долготы × 6 широт × 10 систем; эталон — численные
        // значения Swiss Ephemeris 2.10.03 (houses_armc), см. шапку файла.
        let mut checked_lines = 0usize;
        for line in SWISS_GRID.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let code = parts.next().expect("system code");
            let armc_deg: f64 = parts.next().expect("armc").parse().expect("armc f64");
            let obliquity_deg: f64 = parts
                .next()
                .expect("obliquity")
                .parse()
                .expect("obliquity f64");
            let latitude_deg: f64 = parts
                .next()
                .expect("latitude")
                .parse()
                .expect("latitude f64");
            let expected: Vec<f64> = parts
                .map(|value| value.parse().expect("cusp f64"))
                .collect();
            assert_eq!(expected.len(), 6, "fixture line must contain 6 cusps");
            let system = system_from_code(code);
            let actual = compute_tropical_houses(
                system,
                armc_deg,
                obliquity_deg,
                latitude_deg,
                0.0,
            )
            .unwrap_or_else(|error| {
                panic!(
                    "{system} failed for armc={armc_deg}, eps={obliquity_deg}, phi={latitude_deg}: {error:?}"
                )
            });
            for index in 0..6 {
                assert_within(
                    actual.boundaries[index],
                    expected[index],
                    0.05,
                    &format!(
                        "{system} armc={armc_deg} eps={obliquity_deg} phi={latitude_deg} c{}",
                        index + 1
                    ),
                );
            }
            checked_lines += 1;
        }
        assert_eq!(checked_lines, 4 * 3 * 6 * 10);
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AnglesRaw {
    ascendant: EclipticLongitude,
    midheaven: EclipticLongitude,
    descendant: EclipticLongitude,
    imum_coeli: EclipticLongitude,
    vertex: EclipticLongitude,
    anti_vertex: EclipticLongitude,
}

#[cfg(feature = "serde")]
impl From<Angles> for AnglesRaw {
    fn from(angles: Angles) -> Self {
        Self {
            ascendant: angles.ascendant,
            midheaven: angles.midheaven,
            descendant: angles.descendant,
            imum_coeli: angles.imum_coeli,
            vertex: angles.vertex,
            anti_vertex: angles.anti_vertex,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AnglesRaw> for Angles {
    type Error = Error;

    fn try_from(raw: AnglesRaw) -> Result<Self, Self::Error> {
        Angles::from_longitudes(
            raw.ascendant,
            raw.midheaven,
            raw.descendant,
            raw.imum_coeli,
            raw.vertex,
            raw.anti_vertex,
        )
    }
}

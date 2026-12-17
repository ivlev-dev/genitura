//! Транзиты: видимые положения транзитных точек на заданный момент в зодиаке
//! натальной карты и их мажорные аспекты к натальным позициям.
//!
//! # Соглашения
//!
//! * Зодиак транзитной карты совпадает с зодиаком натальной карты. Для
//!   сидерической карты тропические долготы транзитных тел проецируются
//!   вычитанием истинной айанамши **на транзитный момент**; натальные позиции
//!   остаются в том виде, в каком они сохранены в [`NatalChart`].
//! * Система позиций по умолчанию наследуется от натальной карты
//!   ([`TransitOptions::get_frame`] = `None`); явная опция переопределяет её.
//!   Для топоцентрической системы используется переданный `observer`, а при
//!   его отсутствии — наблюдатель натальной карты. Для геоцентрической
//!   системы аргумент `observer` игнорируется.
//! * Набор транзитных точек по умолчанию — Солнце…Нептун (без Плутона), без
//!   узлов и Лилит. Плутон и фиктивные точки включаются явно через
//!   [`TransitOptions::points`].
//! * Участники аспектов: транзитные — все выбранные и рассчитанные точки;
//!   натальные — по тем же правилам, что в `NatalChart`: тела и Лилит всегда
//!   (Лилит — при наличии в карте), узлы — при `include_nodes`, жребии — при
//!   `include_lots`, углы — при `include_angles`.
//! * Аспект включается при `|separation − exact| <= orb + 1e-12` (граница
//!   орбиса включительна). `AspectOptions::none()` даёт пустой список.
//! * Направление (`Applying`/`Separating`) определяется по относительной
//!   скорости долготы транзитной и натальной точек: если скорость хотя бы
//!   одной точки неизвестна (например, натальный угол или жребий),
//!   `Unknown`. Точное попадание в аспект (`orb = 0`) также даёт `Unknown`,
//!   так как в этот момент производная орбиса равна нулю.
//! * Сортировка аспектов детерминирована: по транзитной точке, затем по
//!   натальной точке в каноническом порядке [`ChartPoint`], затем по
//!   порядку видов аспектов.

use std::fmt;

use genitura_chart::NatalChart;
use genitura_core::{
    AspectKind, AspectOptions, AyanamshaValue, Body, ChartPoint, EclipticLongitude, EphemerisPoint,
    Error, InputError, Observer, PointPosition, PointSet, PositionFrame, Zodiac,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::util::{
    ASPECT_KINDS_IN_ORDER, ASPECT_ORB_EPSILON, FULL_TURN_DEG, PredictivePosition,
    aspect_kind_order, compute_predictive_positions, frame_settings, point_included_in_aspects,
    separation_degrees, zodiac_ayanamsha,
};

/// Направление движения транзитного аспекта.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ApplyingState {
    /// Аспект применяющийся: относительное движение уменьшает модуль орбиса.
    Applying,
    /// Аспект расходящийся: относительное движение увеличивает модуль орбиса.
    Separating,
    /// Направление не определено (нет скорости, нулевая относительная
    /// скорость или точный аспект).
    Unknown,
}

/// Опции транзитной карты.
///
/// Поля приватны; доступны builder-методы и геттеры. `Debug` не содержит
/// персональных данных.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "TransitOptionsRaw", into = "TransitOptionsRaw")
)]
pub struct TransitOptions {
    points: PointSet,
    aspects: AspectOptions,
    frame: Option<PositionFrame>,
}

impl TransitOptions {
    /// Опции по умолчанию: транзитные тела Солнце…Нептун (без Плутона),
    /// без узлов и Лилит; мажорные аспекты с орбисами по умолчанию; система
    /// позиций наследуется от натальной карты.
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт набор транзитных тел/точек.
    pub fn points(mut self, points: PointSet) -> Self {
        self.points = points;
        self
    }

    /// Задаёт опции и орбисы аспектов.
    pub fn aspects(mut self, aspects: AspectOptions) -> Self {
        self.aspects = aspects;
        self
    }

    /// Переопределяет систему позиций транзитных тел.
    pub fn frame(mut self, frame: PositionFrame) -> Self {
        self.frame = Some(frame);
        self
    }

    /// Наследовать систему позиций натальной карты (поведение по умолчанию).
    pub fn inherit_natal_frame(mut self) -> Self {
        self.frame = None;
        self
    }

    /// Выбранный набор транзитных точек.
    pub fn get_points(&self) -> PointSet {
        self.points
    }

    /// Опции аспектов.
    pub fn get_aspects(&self) -> &AspectOptions {
        &self.aspects
    }

    /// Явно заданная система позиций или `None` (наследовать натальную).
    pub fn get_frame(&self) -> Option<PositionFrame> {
        self.frame
    }
}

impl Default for TransitOptions {
    fn default() -> Self {
        Self {
            points: PointSet::all_bodies().without(EphemerisPoint::Body(Body::Pluto)),
            aspects: AspectOptions::major(),
            frame: None,
        }
    }
}

/// Транзитный аспект между транзитной и натальной точками.
///
/// Инварианты: `separation_degrees ∈ [0, 180]`,
/// `orb_degrees = |separation − exact| >= 0`, все числовые поля конечны.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "TransitAspectRaw", into = "TransitAspectRaw")
)]
pub struct TransitAspect {
    transit_point: ChartPoint,
    natal_point: ChartPoint,
    kind: AspectKind,
    separation_degrees: f64,
    orb_degrees: f64,
    exact_degrees: f64,
    applying: ApplyingState,
}

impl TransitAspect {
    /// Транзитная точка.
    pub fn transit_point(&self) -> ChartPoint {
        self.transit_point
    }

    /// Натальная точка.
    pub fn natal_point(&self) -> ChartPoint {
        self.natal_point
    }

    /// Вид аспекта.
    pub fn kind(&self) -> AspectKind {
        self.kind
    }

    /// Кратчайшее угловое расстояние между долготами в градусах `[0, 180]`.
    pub fn separation_degrees(&self) -> f64 {
        self.separation_degrees
    }

    /// Отклонение от точного аспекта в градусах.
    pub fn orb_degrees(&self) -> f64 {
        self.orb_degrees
    }

    /// Точный угол аспекта в градусах.
    pub fn exact_degrees(&self) -> f64 {
        self.exact_degrees
    }

    /// Направление аспекта.
    pub fn applying(&self) -> ApplyingState {
        self.applying
    }
}

/// Транзитная карта на заданный момент.
///
/// Хранит момент, зодиак натальной карты, рассчитанные позиции транзитных
/// точек и аспекты к натальным позициям. Ручной [`Debug`] редактирует момент,
/// чтобы случайное логирование не раскрывало данные пользователя.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "TransitChartRaw", into = "TransitChartRaw")
)]
pub struct TransitChart {
    moment: Moment,
    zodiac: Zodiac,
    ayanamsha: Option<AyanamshaValue>,
    frame: PositionFrame,
    positions: Vec<PredictivePosition>,
    aspects: Vec<TransitAspect>,
}

impl fmt::Debug for TransitChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransitChart")
            .field("moment", &"<redacted>")
            .field("zodiac", &self.zodiac)
            .field("frame", &self.frame)
            .field("positions_count", &self.positions.len())
            .field("aspects_count", &self.aspects.len())
            .finish()
    }
}

impl TransitChart {
    /// Момент транзитной карты.
    pub fn moment(&self) -> &Moment {
        &self.moment
    }

    /// Зодиак карты (совпадает с зодиаком натальной карты).
    pub fn zodiac(&self) -> Zodiac {
        self.zodiac
    }

    /// Значение истинной айанамши на транзитный момент для сидерического
    /// зодиака; `None` для тропического.
    pub fn ayanamsha(&self) -> Option<AyanamshaValue> {
        self.ayanamsha
    }

    /// Фактически использованная система позиций.
    pub fn frame(&self) -> PositionFrame {
        self.frame
    }

    /// Позиции транзитных точек в каноническом порядке [`ChartPoint`].
    pub fn positions(&self) -> &[PredictivePosition] {
        &self.positions
    }

    /// Позиция указанной транзитной точки, если она рассчитана.
    pub fn position(&self, point: ChartPoint) -> Option<&PredictivePosition> {
        self.positions
            .iter()
            .find(|position| position.point() == point)
    }

    /// Транзитные аспекты к натальным позициям в детерминированном порядке.
    pub fn aspects(&self) -> &[TransitAspect] {
        &self.aspects
    }
}

/// Рассчитывает транзитную карту на момент `moment`.
///
/// # Ошибки
///
/// Ошибки времени/диапазона, наблюдателя, эфемериды (включая
/// `UnsupportedBody`, если выбран неподдерживаемый Плутон) и входных данных
/// пробрасываются без частичного результата.
pub fn transit_chart(
    ephemeris: &dyn Ephemeris,
    natal: &NatalChart,
    moment: &Moment,
    observer: Option<&Observer>,
    options: &TransitOptions,
) -> Result<TransitChart, Error> {
    let zodiac = natal.zodiac();
    let (ayanamsha, ayanamsha_deg) = zodiac_ayanamsha(zodiac, moment)?;
    let frame = options
        .get_frame()
        .unwrap_or_else(|| natal.options().get_frame());
    let (frame_observer, frame_origin) = frame_settings(frame, observer, natal.birth().observer())?;

    let positions = compute_predictive_positions(
        ephemeris,
        moment,
        options.get_points(),
        frame_observer,
        frame_origin,
        ayanamsha_deg,
    )?;

    let transit_points: Vec<AspectPoint> = positions
        .iter()
        .map(|position| AspectPoint {
            point: position.point(),
            longitude: position.longitude(),
            speed_deg_per_day: position.longitude_speed_deg_per_day(),
        })
        .collect();
    let natal_points: Vec<AspectPoint> = natal
        .positions()
        .iter()
        .filter(|position| point_included_in_aspects(position.point(), options.get_aspects()))
        .map(aspect_point_from_position)
        .collect();

    let aspects = compute_transit_aspects(&transit_points, &natal_points, options.get_aspects())?;

    Ok(TransitChart {
        moment: moment.clone(),
        zodiac,
        ayanamsha,
        frame,
        positions,
        aspects,
    })
}

#[derive(Clone, Copy, Debug)]
struct AspectPoint {
    point: ChartPoint,
    longitude: EclipticLongitude,
    speed_deg_per_day: Option<f64>,
}

fn aspect_point_from_position(position: &PointPosition) -> AspectPoint {
    AspectPoint {
        point: position.point(),
        longitude: position.longitude(),
        speed_deg_per_day: position.longitude_speed_deg_per_day(),
    }
}

fn separation_from_raw_degrees(first_deg: f64, second_deg: f64) -> f64 {
    let difference = (first_deg - second_deg).rem_euclid(FULL_TURN_DEG);
    difference.min(FULL_TURN_DEG - difference)
}

fn applying_state(transit: &AspectPoint, natal: &AspectPoint, kind: AspectKind) -> ApplyingState {
    let (Some(transit_speed), Some(natal_speed)) =
        (transit.speed_deg_per_day, natal.speed_deg_per_day)
    else {
        return ApplyingState::Unknown;
    };
    if !transit_speed.is_finite() || !natal_speed.is_finite() {
        return ApplyingState::Unknown;
    }
    const STEP_DAYS: f64 = 1.0e-3;
    const ORB_EPSILON: f64 = 1.0e-12;
    let exact = kind.exact_degrees();
    let transit_deg = transit.longitude.degrees();
    let natal_deg = natal.longitude.degrees();
    let separation_minus = separation_from_raw_degrees(
        transit_deg - transit_speed * STEP_DAYS,
        natal_deg - natal_speed * STEP_DAYS,
    );
    let separation_plus = separation_from_raw_degrees(
        transit_deg + transit_speed * STEP_DAYS,
        natal_deg + natal_speed * STEP_DAYS,
    );
    let orb_minus = (separation_minus - exact).abs();
    let orb_plus = (separation_plus - exact).abs();
    if orb_plus + ORB_EPSILON < orb_minus {
        ApplyingState::Applying
    } else if orb_minus + ORB_EPSILON < orb_plus {
        ApplyingState::Separating
    } else {
        ApplyingState::Unknown
    }
}

fn compute_transit_aspects(
    transit_points: &[AspectPoint],
    natal_points: &[AspectPoint],
    options: &AspectOptions,
) -> Result<Vec<TransitAspect>, Error> {
    let mut aspects = Vec::new();

    for transit in transit_points {
        for natal in natal_points {
            let separation = separation_degrees(transit.longitude, natal.longitude);
            for kind in ASPECT_KINDS_IN_ORDER {
                let Some(orb_limit) = options.orb_degrees(kind) else {
                    continue;
                };
                let exact = kind.exact_degrees();
                let orb = (separation - exact).abs();
                if orb <= orb_limit + ASPECT_ORB_EPSILON {
                    if !separation.is_finite() || !orb.is_finite() || !exact.is_finite() {
                        return Err(Error::Input(InputError::NonFinite {
                            field: "transit_aspect",
                        }));
                    }
                    aspects.push(TransitAspect {
                        transit_point: transit.point,
                        natal_point: natal.point,
                        kind,
                        separation_degrees: if separation == 0.0 { 0.0 } else { separation },
                        orb_degrees: if orb == 0.0 { 0.0 } else { orb },
                        exact_degrees: exact,
                        applying: applying_state(transit, natal, kind),
                    });
                }
            }
        }
    }

    aspects.sort_by(|left, right| {
        left.transit_point
            .cmp(&right.transit_point)
            .then_with(|| left.natal_point.cmp(&right.natal_point))
            .then_with(|| aspect_kind_order(left.kind).cmp(&aspect_kind_order(right.kind)))
    });
    Ok(aspects)
}

#[cfg(feature = "serde")]
const TRANSIT_CHART_SCHEMA_VERSION: u32 = 1;
#[cfg(feature = "serde")]
const MAX_TRANSIT_ASPECTS: usize = 15 * 23 * 5;

#[cfg(feature = "serde")]
fn invalid_transit(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TransitOptionsRaw {
    points: PointSet,
    aspects: AspectOptions,
    frame: genitura_core::serde_helpers::RequiredOption<PositionFrame>,
}

#[cfg(feature = "serde")]
impl From<TransitOptions> for TransitOptionsRaw {
    fn from(options: TransitOptions) -> Self {
        Self {
            points: options.points,
            aspects: options.aspects,
            frame: genitura_core::serde_helpers::RequiredOption(options.frame),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<TransitOptionsRaw> for TransitOptions {
    type Error = Error;

    fn try_from(raw: TransitOptionsRaw) -> Result<Self, Self::Error> {
        Ok(TransitOptions {
            points: raw.points,
            aspects: raw.aspects,
            frame: raw.frame.0,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TransitAspectRaw {
    transit_point: ChartPoint,
    natal_point: ChartPoint,
    kind: AspectKind,
    separation_degrees: f64,
    orb_degrees: f64,
    exact_degrees: f64,
    applying: ApplyingState,
}

#[cfg(feature = "serde")]
impl From<TransitAspect> for TransitAspectRaw {
    fn from(aspect: TransitAspect) -> Self {
        Self {
            transit_point: aspect.transit_point,
            natal_point: aspect.natal_point,
            kind: aspect.kind,
            separation_degrees: aspect.separation_degrees,
            orb_degrees: aspect.orb_degrees,
            exact_degrees: aspect.exact_degrees,
            applying: aspect.applying,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<TransitAspectRaw> for TransitAspect {
    type Error = Error;

    fn try_from(raw: TransitAspectRaw) -> Result<Self, Self::Error> {
        if !raw.separation_degrees.is_finite()
            || !raw.orb_degrees.is_finite()
            || !raw.exact_degrees.is_finite()
        {
            return Err(invalid_transit(
                "transit_aspect",
                "aspect values must be finite",
            ));
        }
        if !(0.0..=180.0).contains(&raw.separation_degrees) {
            return Err(invalid_transit(
                "transit_aspect.separation_degrees",
                "separation must be in [0, 180]",
            ));
        }
        if raw.orb_degrees < 0.0 {
            return Err(invalid_transit(
                "transit_aspect.orb_degrees",
                "orb must be non-negative",
            ));
        }
        let exact = raw.kind.exact_degrees();
        if raw.exact_degrees != exact {
            return Err(invalid_transit(
                "transit_aspect.exact_degrees",
                "exact angle does not match aspect kind",
            ));
        }
        let expected_orb = (raw.separation_degrees - exact).abs();
        if (raw.orb_degrees - expected_orb).abs() > 1e-9 {
            return Err(invalid_transit(
                "transit_aspect.orb_degrees",
                "orb does not match separation and aspect kind",
            ));
        }
        Ok(TransitAspect {
            transit_point: raw.transit_point,
            natal_point: raw.natal_point,
            kind: raw.kind,
            separation_degrees: if raw.separation_degrees == 0.0 {
                0.0
            } else {
                raw.separation_degrees
            },
            orb_degrees: if raw.orb_degrees == 0.0 {
                0.0
            } else {
                raw.orb_degrees
            },
            exact_degrees: exact,
            applying: raw.applying,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TransitChartRaw {
    schema_version: u32,
    moment: Moment,
    zodiac: Zodiac,
    ayanamsha: genitura_core::serde_helpers::RequiredOption<AyanamshaValue>,
    frame: PositionFrame,
    positions: Vec<PredictivePosition>,
    aspects: Vec<TransitAspect>,
}

#[cfg(feature = "serde")]
impl From<TransitChart> for TransitChartRaw {
    fn from(chart: TransitChart) -> Self {
        Self {
            schema_version: TRANSIT_CHART_SCHEMA_VERSION,
            moment: chart.moment,
            zodiac: chart.zodiac,
            ayanamsha: genitura_core::serde_helpers::RequiredOption(chart.ayanamsha),
            frame: chart.frame,
            positions: chart.positions,
            aspects: chart.aspects,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<TransitChartRaw> for TransitChart {
    type Error = Error;

    fn try_from(raw: TransitChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != TRANSIT_CHART_SCHEMA_VERSION {
            return Err(invalid_transit(
                "transit_chart",
                "unsupported schema_version",
            ));
        }
        let (expected_ayanamsha, _) = zodiac_ayanamsha(raw.zodiac, &raw.moment)?;
        let ayanamsha = raw.ayanamsha.0;
        match (ayanamsha, expected_ayanamsha) {
            (None, None) => {}
            (Some(actual), Some(expected))
                if actual.model() == expected.model()
                    && (actual.degrees() - expected.degrees()).abs() <= 1e-9 => {}
            _ => {
                return Err(invalid_transit(
                    "transit_chart.ayanamsha",
                    "ayanamsha does not match zodiac and moment",
                ));
            }
        }
        crate::util::validate_predictive_positions_serde(&raw.positions, raw.frame)?;
        if raw.aspects.len() > MAX_TRANSIT_ASPECTS {
            return Err(invalid_transit("transit_chart.aspects", "too many aspects"));
        }
        for aspect in &raw.aspects {
            if !raw
                .positions
                .iter()
                .any(|position| position.point() == aspect.transit_point())
            {
                return Err(invalid_transit(
                    "transit_chart.aspects",
                    "aspect transit point is missing from positions",
                ));
            }
        }
        for pair in raw.aspects.windows(2) {
            let left = &pair[0];
            let right = &pair[1];
            let left_key = (
                left.transit_point(),
                left.natal_point(),
                aspect_kind_order(left.kind()),
            );
            let right_key = (
                right.transit_point(),
                right.natal_point(),
                aspect_kind_order(right.kind()),
            );
            if left_key >= right_key {
                return Err(invalid_transit(
                    "transit_chart.aspects",
                    "aspects must be sorted canonically without duplicates",
                ));
            }
        }
        Ok(TransitChart {
            moment: raw.moment,
            zodiac: raw.zodiac,
            ayanamsha,
            frame: raw.frame,
            positions: raw.positions,
            aspects: raw.aspects,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_core::{Body, EclipticLatitude, HouseNumber, PointPosition, PositionOrigin};

    fn lon(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("valid longitude")
    }

    fn point(point: ChartPoint, longitude: f64, speed: Option<f64>) -> AspectPoint {
        AspectPoint {
            point,
            longitude: lon(longitude),
            speed_deg_per_day: speed,
        }
    }

    #[test]
    fn applying_and_separating_on_synthetic_speeds() {
        let natal = point(ChartPoint::Body(Body::Sun), 10.0, Some(0.0));
        // Транзит в 15° при орбисе соединения 5°: прямой ход увеличивает орб.
        let direct = point(ChartPoint::Body(Body::Mars), 15.0, Some(1.0));
        assert_eq!(
            applying_state(&direct, &natal, AspectKind::Conjunction),
            ApplyingState::Separating
        );
        // Ретроградный транзит уменьшает орб.
        let retrograde = point(ChartPoint::Body(Body::Mars), 15.0, Some(-1.0));
        assert_eq!(
            applying_state(&retrograde, &natal, AspectKind::Conjunction),
            ApplyingState::Applying
        );
        // Относительная скорость: быстрый натальный ход догоняет транзит.
        let fast_natal = point(ChartPoint::Body(Body::Sun), 15.0, Some(2.0));
        let slow_transit = point(ChartPoint::Body(Body::Mars), 10.0, Some(0.5));
        // Разность 5°, относительная скорость транзита −1.5°/сут: |орб| растёт.
        assert_eq!(
            applying_state(&slow_transit, &fast_natal, AspectKind::Conjunction),
            ApplyingState::Separating
        );
        // Без скорости натальной точки (угол/жребий) — Unknown.
        let no_speed = point(
            ChartPoint::Angle(genitura_core::ChartAngle::Ascendant),
            10.0,
            None,
        );
        assert_eq!(
            applying_state(&direct, &no_speed, AspectKind::Conjunction),
            ApplyingState::Unknown
        );
        // Точный аспект — Unknown.
        let exact = point(ChartPoint::Body(Body::Mars), 10.0, Some(1.0));
        assert_eq!(
            applying_state(&exact, &natal, AspectKind::Conjunction),
            ApplyingState::Unknown
        );
    }

    #[test]
    fn aspects_include_boundary_and_none_yields_empty() {
        let transit = vec![point(ChartPoint::Body(Body::Mars), 10.0, Some(0.5))];
        let natal = vec![
            point(ChartPoint::Body(Body::Sun), 0.0, Some(0.0)),
            point(ChartPoint::Body(Body::Moon), 100.0, Some(0.0)),
        ];
        // Орбис соединения ровно 10° — включается (<=).
        let options = AspectOptions::major()
            .with_aspect(AspectKind::Conjunction, 10.0)
            .expect("valid orb");
        let aspects = compute_transit_aspects(&transit, &natal, &options).expect("aspects");
        assert!(
            aspects
                .iter()
                .any(|aspect| aspect.natal_point() == ChartPoint::Body(Body::Sun)
                    && aspect.kind() == AspectKind::Conjunction
                    && (aspect.orb_degrees() - 10.0).abs() < 1e-12)
        );
        // Строго меньше границы — аспект не включается.
        let narrower = options
            .clone()
            .with_aspect(AspectKind::Conjunction, 9.999_999)
            .expect("valid orb");
        let aspects = compute_transit_aspects(&transit, &natal, &narrower).expect("aspects");
        assert!(
            !aspects
                .iter()
                .any(|aspect| aspect.natal_point() == ChartPoint::Body(Body::Sun)
                    && aspect.kind() == AspectKind::Conjunction)
        );

        let none = compute_transit_aspects(&transit, &natal, &AspectOptions::none())
            .expect("none aspects");
        assert!(none.is_empty());
    }

    #[test]
    fn natal_participation_follows_natal_chart_rules() {
        let options = AspectOptions::major();
        assert!(point_included_in_aspects(
            ChartPoint::Body(Body::Sun),
            &options
        ));
        assert!(point_included_in_aspects(
            ChartPoint::Lilith(genitura_core::LilithKind::Mean),
            &options
        ));
        assert!(!point_included_in_aspects(
            ChartPoint::Node(genitura_core::Node::TrueNorth),
            &options
        ));
        assert!(!point_included_in_aspects(
            ChartPoint::Angle(genitura_core::ChartAngle::Ascendant),
            &options
        ));
        assert!(!point_included_in_aspects(
            ChartPoint::Lot(genitura_core::LotKind::Fortune),
            &options
        ));
        let all = options
            .include_nodes(true)
            .include_angles(true)
            .include_lots(true);
        assert!(point_included_in_aspects(
            ChartPoint::Node(genitura_core::Node::TrueNorth),
            &all
        ));
        assert!(point_included_in_aspects(
            ChartPoint::Angle(genitura_core::ChartAngle::Ascendant),
            &all
        ));
        assert!(point_included_in_aspects(
            ChartPoint::Lot(genitura_core::LotKind::Fortune),
            &all
        ));
    }

    #[test]
    fn aspect_points_from_position_keep_speed() {
        let latitude = EclipticLatitude::from_degrees(0.0).expect("latitude");
        let house = HouseNumber::new(1).expect("house");
        let position = PointPosition::new(
            ChartPoint::Body(Body::Venus),
            lon(123.0),
            latitude,
            house,
            PositionOrigin::ApparentGeocentric,
        )
        .with_longitude_speed_deg_per_day(Some(-0.2))
        .expect("speed");
        let aspect_point = aspect_point_from_position(&position);
        assert_eq!(aspect_point.point, ChartPoint::Body(Body::Venus));
        assert_eq!(aspect_point.longitude, lon(123.0));
        assert_eq!(aspect_point.speed_deg_per_day, Some(-0.2));
    }
}

//! Композитная карта пары натальных карт (середины по кратчайшей дуге).
//!
//! # Соглашения
//!
//! * Обе карты должны иметь **одинаковый зодиак** и **одинаковую систему
//!   домов**; иначе возвращается [`Error::Input`]. Система позиций
//!   (`PositionFrame`) может различаться: долготы и широты обеих карт уже
//!   находятся в общем зодиаке, и середины считаются по их числовым
//!   значениям.
//! * Позиции композита — пересечение точек [`Positions`]
//!   обеих карт (тела, углы, узлы, Лилит, Селена, жребии — только те точки,
//!   которые присутствуют в обеих картах). Долгота — середина по кратчайшей
//!   дуге: для `a` и `b` берётся знаковая разность `d ∈ (-180, 180]`
//!   (`d = wrap(b − a)`, при ровно `180°` детерминированно `d = +180°`) и
//!   `norm(a + d / 2)`; например, `350°` и `10°` дают `0°`, а `0°` и `180°` —
//!   `90°`. Широта — среднее арифметическое широт `(lat_a + lat_b) / 2`.
//!   Расстояние, скорость и направление движения отсутствуют (`None`),
//!   происхождение — [`PositionOrigin::Derived`], дом — по композитным домам.
//! * Дома композита: каждая граница и каждая мадхья — середина по кратчайшей
//!   дуге соответствующих границ/мадхья карт `A` и `B`. Строится
//!   [`Houses::new`] с системой домов карт; вырожденная геометрия даёт
//!   типизированную ошибку домов.
//! * Аспекты считаются между композитными позициями по [`AspectOptions`]
//!   (`CompositeOptions::aspects`, по умолчанию [`AspectOptions::major`]) с
//!   правилами участия как в `NatalChart`: тела, Лилит и Селена участвуют
//!   всегда (при наличии), узлы/жребии/углы — при соответствующих флагах
//!   [`AspectOptions`]. Сортировка детерминирована (по паре точек и виду).
//! * [`CompositeChart`] не является [`NatalChart`]:
//!   он не хранит данные рождения/момент и содержит только производные
//!   позиции, дома, аспекты, зодиак и опции.

use std::fmt;

use genitura_chart::NatalChart;
use genitura_core::{
    Aspect, AspectOptions, ChartPoint, EclipticLatitude, EclipticLongitude, Error, HouseSystem,
    Houses, InputError, PointPosition, PositionOrigin, Positions, Zodiac,
};

#[cfg(feature = "serde")]
use crate::util::aspect_kind_order;
use crate::util::compute_point_aspects;

/// Политика вычисления середины между двумя долготами.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MidpointPolicy {
    /// Середина по кратчайшей дуге; при ровно `180°` выбирается `a + 90°`.
    #[default]
    ShortestArc,
}

/// Опции расчёта композитной карты.
///
/// Поля приватны; доступны builder-методы и геттеры.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CompositeOptions {
    aspects: AspectOptions,
    midpoint_policy: MidpointPolicy,
}

impl CompositeOptions {
    /// Опции по умолчанию: мажорные аспекты, середина по кратчайшей дуге.
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт опции аспектов внутри композита.
    pub fn aspects(mut self, aspects: AspectOptions) -> Self {
        self.aspects = aspects;
        self
    }

    /// Задаёт политику середины.
    pub fn midpoint_policy(mut self, policy: MidpointPolicy) -> Self {
        self.midpoint_policy = policy;
        self
    }

    /// Опции аспектов внутри композита.
    pub fn get_aspects(&self) -> &AspectOptions {
        &self.aspects
    }

    /// Политика середины.
    pub fn get_midpoint_policy(&self) -> MidpointPolicy {
        self.midpoint_policy
    }
}

impl Default for CompositeOptions {
    fn default() -> Self {
        Self {
            aspects: AspectOptions::major(),
            midpoint_policy: MidpointPolicy::ShortestArc,
        }
    }
}

/// Композитная карта пары карт.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "CompositeChartRaw", into = "CompositeChartRaw")
)]
pub struct CompositeChart {
    zodiac: Zodiac,
    options: CompositeOptions,
    positions: Positions,
    houses: Houses,
    aspects: Vec<Aspect>,
}

impl fmt::Debug for CompositeChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompositeChart")
            .field("zodiac", &self.zodiac)
            .field("house_system", &self.houses.system())
            .field("positions_count", &self.positions.len())
            .field("aspects_count", &self.aspects.len())
            .finish()
    }
}

impl CompositeChart {
    /// Зодиак карт (совпадает с зодиаком исходных карт).
    pub fn zodiac(&self) -> Zodiac {
        self.zodiac
    }

    /// Опции, использованные при построении.
    pub fn options(&self) -> &CompositeOptions {
        &self.options
    }

    /// Система домов композита (совпадает с системой домов исходных карт).
    pub fn house_system(&self) -> HouseSystem {
        self.houses.system()
    }

    /// Композитные позиции в каноническом порядке [`ChartPoint`].
    pub fn positions(&self) -> &Positions {
        &self.positions
    }

    /// Позиция указанной точки, если она есть в обеих исходных картах.
    pub fn position(&self, point: ChartPoint) -> Option<&PointPosition> {
        self.positions.get(point)
    }

    /// Композитные дома.
    pub fn houses(&self) -> &Houses {
        &self.houses
    }

    /// Аспекты между композитными позициями в детерминированном порядке.
    pub fn aspects(&self) -> &[Aspect] {
        &self.aspects
    }
}

/// Середина двух долгот по кратчайшей дуге.
///
/// Знаковая разность нормируется в `(-180, 180]`, поэтому для ровно `180°`
/// результат детерминированно равен `a + 90°`.
fn midpoint_longitude(
    first: EclipticLongitude,
    second: EclipticLongitude,
) -> Result<EclipticLongitude, Error> {
    let mut difference = (second.degrees() - first.degrees()).rem_euclid(360.0);
    if difference > 180.0 {
        difference -= 360.0;
    }
    EclipticLongitude::from_degrees(first.degrees() + difference / 2.0)
}

/// Рассчитывает композитную карту пары натальных карт.
///
/// # Ошибки
///
/// * [`Error::Input`] — карты имеют разные зодиаки или разные системы домов,
///   либо несовместимые данные позиций/опций.
/// * [`Error::House`] — вырожденная геометрия
///   композитных домов.
pub fn composite_chart(
    a: &NatalChart,
    b: &NatalChart,
    options: &CompositeOptions,
) -> Result<CompositeChart, Error> {
    if a.zodiac() != b.zodiac() {
        return Err(Error::Input(InputError::InvalidValue {
            field: "composite.zodiac",
            message: "charts must share the same zodiac",
        }));
    }
    let house_system = a.houses().system();
    if b.houses().system() != house_system {
        return Err(Error::Input(InputError::InvalidValue {
            field: "composite.house_system",
            message: "charts must share the same house system",
        }));
    }
    match options.get_midpoint_policy() {
        MidpointPolicy::ShortestArc => {}
    }

    let zero = EclipticLongitude::from_degrees(0.0)?;
    let mut boundaries = [zero; 12];
    let mut madhyas = [zero; 12];
    let a_boundaries = a.houses().boundaries();
    let b_boundaries = b.houses().boundaries();
    let a_madhyas = a.houses().madhyas();
    let b_madhyas = b.houses().madhyas();
    for index in 0..12 {
        boundaries[index] = midpoint_longitude(a_boundaries[index], b_boundaries[index])?;
        madhyas[index] = midpoint_longitude(a_madhyas[index], b_madhyas[index])?;
    }
    let houses = Houses::new(house_system, boundaries, madhyas)?;

    let mut position_list = Vec::new();
    for a_position in a.positions().iter() {
        let Some(b_position) = b.position(a_position.point()) else {
            continue;
        };
        let longitude = midpoint_longitude(a_position.longitude(), b_position.longitude())?;
        let latitude = EclipticLatitude::from_degrees(
            (a_position.latitude().degrees() + b_position.latitude().degrees()) / 2.0,
        )?;
        let house = houses.house_of(longitude);
        position_list.push(PointPosition::new(
            a_position.point(),
            longitude,
            latitude,
            house,
            PositionOrigin::Derived,
        ));
    }
    let positions = Positions::new(position_list)?;

    let entries: Vec<(ChartPoint, EclipticLongitude)> = positions
        .iter()
        .map(|position| (position.point(), position.longitude()))
        .collect();
    let aspects = compute_point_aspects(&entries, options.get_aspects())?;

    Ok(CompositeChart {
        zodiac: a.zodiac(),
        options: options.clone(),
        positions,
        houses,
        aspects,
    })
}

/// Максимум позиций в натальной карте (для лимитов десериализации).
#[cfg(feature = "serde")]
const MAX_CHART_POSITIONS: usize = 30;
/// Максимум видов аспектов.
#[cfg(feature = "serde")]
const MAX_ASPECT_KINDS: usize = 20;
/// Максимум аспектов внутри композита.
#[cfg(feature = "serde")]
const MAX_COMPOSITE_ASPECTS: usize =
    MAX_CHART_POSITIONS * (MAX_CHART_POSITIONS - 1) / 2 * MAX_ASPECT_KINDS;

#[cfg(feature = "serde")]
const COMPOSITE_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
fn invalid_composite(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CompositeChartRaw {
    schema_version: u32,
    zodiac: Zodiac,
    options: CompositeOptions,
    positions: Positions,
    houses: Houses,
    aspects: Vec<Aspect>,
}

#[cfg(feature = "serde")]
impl From<CompositeChart> for CompositeChartRaw {
    fn from(chart: CompositeChart) -> Self {
        Self {
            schema_version: COMPOSITE_SCHEMA_VERSION,
            zodiac: chart.zodiac,
            options: chart.options,
            positions: chart.positions,
            houses: chart.houses,
            aspects: chart.aspects,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<CompositeChartRaw> for CompositeChart {
    type Error = Error;

    fn try_from(raw: CompositeChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != COMPOSITE_SCHEMA_VERSION {
            return Err(invalid_composite(
                "composite_chart",
                "unsupported schema_version",
            ));
        }
        match raw.zodiac {
            Zodiac::Tropical | Zodiac::Sidereal(_) | Zodiac::Draconic(_) => {}
            _ => {
                return Err(invalid_composite(
                    "composite_chart.zodiac",
                    "unsupported zodiac",
                ));
            }
        }
        if !matches!(raw.options.midpoint_policy, MidpointPolicy::ShortestArc) {
            return Err(invalid_composite(
                "composite_chart.midpoint_policy",
                "unsupported midpoint policy",
            ));
        }
        if raw.positions.len() > MAX_CHART_POSITIONS {
            return Err(invalid_composite(
                "composite_chart.positions",
                "too many positions",
            ));
        }
        for pair in raw.positions.iter().collect::<Vec<_>>().windows(2) {
            if pair[0].point() >= pair[1].point() {
                return Err(invalid_composite(
                    "composite_chart.positions",
                    "positions must be in canonical order without duplicates",
                ));
            }
        }
        for position in raw.positions.iter() {
            if position.origin() != PositionOrigin::Derived
                || position.distance_au().is_some()
                || position.longitude_speed_deg_per_day().is_some()
                || position.motion().is_some()
            {
                return Err(invalid_composite(
                    "composite_chart.positions",
                    "composite positions must be derived and have no motion data",
                ));
            }
            if matches!(position.point(), ChartPoint::Angle(_) | ChartPoint::Lot(_))
                && position.latitude().degrees() != 0.0
            {
                return Err(invalid_composite(
                    "composite_chart.positions",
                    "angle and lot positions must have zero latitude",
                ));
            }
            if position.house() != raw.houses.house_of(position.longitude()) {
                return Err(invalid_composite(
                    "composite_chart.positions",
                    "position house does not match composite houses",
                ));
            }
        }
        if raw.aspects.len() > MAX_COMPOSITE_ASPECTS {
            return Err(invalid_composite(
                "composite_chart.aspects",
                "too many aspects",
            ));
        }
        let entries: Vec<(ChartPoint, EclipticLongitude)> = raw
            .positions
            .iter()
            .map(|position| (position.point(), position.longitude()))
            .collect();
        let expected = compute_point_aspects(&entries, raw.options.get_aspects())?;
        let aspects_match = expected.len() == raw.aspects.len()
            && expected
                .iter()
                .zip(raw.aspects.iter())
                .all(|(expected, actual)| {
                    expected.first() == actual.first()
                        && expected.second() == actual.second()
                        && expected.kind() == actual.kind()
                        && (expected.exact_degrees() - actual.exact_degrees()).abs() <= 1e-9
                        && (expected.separation_degrees() - actual.separation_degrees()).abs()
                            <= 1e-9
                        && (expected.orb_degrees() - actual.orb_degrees()).abs() <= 1e-9
                });
        if !aspects_match {
            return Err(invalid_composite(
                "composite_chart.aspects",
                "aspects do not match composite positions and options",
            ));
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
                return Err(invalid_composite(
                    "composite_chart.aspects",
                    "aspects must be sorted canonically without duplicates",
                ));
            }
        }
        Ok(CompositeChart {
            zodiac: raw.zodiac,
            options: raw.options,
            positions: raw.positions,
            houses: raw.houses,
            aspects: raw.aspects,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lon(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("longitude")
    }

    #[test]
    fn midpoint_shortest_arc_handles_wraparound_and_antipodes() {
        let cases = [
            (350.0, 10.0, 0.0),
            (10.0, 350.0, 0.0),
            (0.0, 180.0, 90.0),
            (180.0, 0.0, 270.0),
            (355.0, 5.0, 0.0),
            (100.0, 120.0, 110.0),
            (359.0, 1.0, 0.0),
            (0.0, 0.0, 0.0),
            (270.0, 90.0, 0.0),
        ];
        for (first, second, expected) in cases {
            let midpoint = midpoint_longitude(lon(first), lon(second)).expect("midpoint");
            let diff = (midpoint.degrees() - expected + 180.0).rem_euclid(360.0) - 180.0;
            assert!(
                diff.abs() < 1e-12,
                "midpoint({first}, {second}) = {}, expected {expected}",
                midpoint.degrees()
            );
        }
        assert_eq!(
            midpoint_longitude(lon(0.0), lon(180.0))
                .expect("antipode")
                .degrees(),
            90.0
        );
    }
}

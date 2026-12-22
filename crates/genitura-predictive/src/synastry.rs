//! Синастрия: межкартные аспекты и оверлей домов для пары натальных карт.
//!
//! # Соглашения
//!
//! * Аспекты считаются **только межкартные**: каждая точка карты `A`
//!   проверяется с каждой точкой карты `B`; внутрикартные аспекты не
//!   включаются.
//! * Участники определяются флагами [`SynastryOptions`]:
//!   тела (`Body`) участвуют всегда; углы (`Angle`), узлы (`Node`), Лилит
//!   (`Lilith`), жребии (`Lot`) и Селена (`Selena`) — при включённом
//!   соответствующем флаге. Флаги `include_angles=true`, остальные
//!   выключены по умолчанию. Флаги участия из [`AspectOptions`] при этом не
//!   используются: [`AspectOptions`] задаёт только виды и орбисы.
//! * Орбис вида берётся из [`SynastryOptions::get_aspects`] (по умолчанию
//!   [`AspectOptions::major`]); вид с `orb_degrees(kind) == None` не
//!   используется. Аспект включается при
//!   `|separation − exact| <= orb + 1e-12`, где `separation` — кратчайшая
//!   дуга между долготами в `[0, 180]`.
//! * Сортировка аспектов детерминирована: по `a_point`, затем `b_point` в
//!   каноническом порядке [`ChartPoint`], затем по порядку видов аспектов.
//!   [`SynastryAspect`] симметричен при перестановке карт с заменой
//!   `a_point`/`b_point`.
//! * Оверлеи домов: каждая участвующая точка карты `A` определяется в дома
//!   карты `B` ([`Synastry::a_in_b_houses`], `house_of` по долготе в зодиаке
//!   карты `B`), и наоборот ([`Synastry::b_in_a_houses`]). Для оверлеев
//!   используется тот же фильтр участия точек, что и для аспектов; списки
//!   упорядочены канонически по точке.
//! * Обе карты должны быть приведены к одному зодиаку, чтобы долготы и
//!   оверлеи были сопоставимы; при разных зодиаках возвращается
//!   [`Error::Input`].

use std::fmt;

use genitura_chart::NatalChart;
use genitura_core::{
    AspectKind, AspectOptions, ChartPoint, Error, HouseNumber, InputError, PointPosition,
};

use crate::util::{
    ASPECT_KINDS_IN_ORDER, ASPECT_ORB_EPSILON, aspect_kind_order, separation_degrees,
};

/// Опции расчёта синастрии.
///
/// Поля приватны; доступны builder-методы и геттеры.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SynastryOptions {
    aspects: AspectOptions,
    include_angles: bool,
    include_nodes: bool,
    include_lilith: bool,
    include_lots: bool,
    include_selena: bool,
}

impl SynastryOptions {
    /// Опции по умолчанию: мажорные аспекты с орбисами по умолчанию,
    /// участвуют тела и углы (остальные точки выключены).
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт виды и орбисы межкартных аспектов.
    pub fn aspects(mut self, aspects: AspectOptions) -> Self {
        self.aspects = aspects;
        self
    }

    /// Включает/выключает углы карт.
    pub fn include_angles(mut self, include: bool) -> Self {
        self.include_angles = include;
        self
    }

    /// Включает/выключает лунные узлы.
    pub fn include_nodes(mut self, include: bool) -> Self {
        self.include_nodes = include;
        self
    }

    /// Включает/выключает Лилит.
    pub fn include_lilith(mut self, include: bool) -> Self {
        self.include_lilith = include;
        self
    }

    /// Включает/выключает жребии.
    pub fn include_lots(mut self, include: bool) -> Self {
        self.include_lots = include;
        self
    }

    /// Включает/выключает Селену.
    pub fn include_selena(mut self, include: bool) -> Self {
        self.include_selena = include;
        self
    }

    /// Опции видов и орбисов аспектов.
    pub fn get_aspects(&self) -> &AspectOptions {
        &self.aspects
    }

    /// Учитываются ли углы карт.
    pub fn includes_angles(&self) -> bool {
        self.include_angles
    }

    /// Учитываются ли лунные узлы.
    pub fn includes_nodes(&self) -> bool {
        self.include_nodes
    }

    /// Учитывается ли Лилит.
    pub fn includes_lilith(&self) -> bool {
        self.include_lilith
    }

    /// Учитываются ли жребии.
    pub fn includes_lots(&self) -> bool {
        self.include_lots
    }

    /// Учитывается ли Селена.
    pub fn includes_selena(&self) -> bool {
        self.include_selena
    }
}

impl Default for SynastryOptions {
    fn default() -> Self {
        Self {
            aspects: AspectOptions::major(),
            include_angles: true,
            include_nodes: false,
            include_lilith: false,
            include_lots: false,
            include_selena: false,
        }
    }
}

/// Межкартный аспект между точкой карты `A` и точкой карты `B`.
///
/// Инварианты: `separation_degrees ∈ [0, 180]`,
/// `orb_degrees = |separation − exact| >= 0`, все числовые поля конечны.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SynastryAspectRaw", into = "SynastryAspectRaw")
)]
pub struct SynastryAspect {
    a_point: ChartPoint,
    b_point: ChartPoint,
    kind: AspectKind,
    separation_degrees: f64,
    orb_degrees: f64,
    exact_degrees: f64,
}

impl SynastryAspect {
    fn new(
        a_point: ChartPoint,
        b_point: ChartPoint,
        kind: AspectKind,
        separation_degrees: f64,
    ) -> Result<Self, Error> {
        if !separation_degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "synastry_aspect.separation_degrees",
            }));
        }
        if !(0.0..=180.0).contains(&separation_degrees) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "synastry_aspect.separation_degrees",
            }));
        }
        let separation_degrees = if separation_degrees == 0.0 {
            0.0
        } else {
            separation_degrees
        };
        let exact_degrees = kind.exact_degrees();
        let orb_degrees = (separation_degrees - exact_degrees).abs();
        Ok(Self {
            a_point,
            b_point,
            kind,
            separation_degrees,
            orb_degrees: if orb_degrees == 0.0 { 0.0 } else { orb_degrees },
            exact_degrees,
        })
    }

    /// Точка карты `A`.
    pub fn a_point(&self) -> ChartPoint {
        self.a_point
    }

    /// Точка карты `B`.
    pub fn b_point(&self) -> ChartPoint {
        self.b_point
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
}

/// Положение точки одной карты в домах другой карты.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct HouseOverlay {
    point: ChartPoint,
    house: HouseNumber,
}

impl HouseOverlay {
    /// Точка карты.
    pub fn point(&self) -> ChartPoint {
        self.point
    }

    /// Номер дома другой карты `1..=12`.
    pub fn house(&self) -> HouseNumber {
        self.house
    }
}

/// Результат расчёта синастрии.
///
/// Хранит межкартные аспекты, положения точек `A` в домах `B`
/// ([`Synastry::a_in_b_houses`]) и точек `B` в домах `A`
/// ([`Synastry::b_in_a_houses`]) в детерминированном порядке.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SynastryRaw", into = "SynastryRaw")
)]
pub struct Synastry {
    aspects: Vec<SynastryAspect>,
    a_in_b_houses: Vec<HouseOverlay>,
    b_in_a_houses: Vec<HouseOverlay>,
}

impl fmt::Debug for Synastry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Synastry")
            .field("aspects_count", &self.aspects.len())
            .field("a_in_b_houses_count", &self.a_in_b_houses.len())
            .field("b_in_a_houses_count", &self.b_in_a_houses.len())
            .finish()
    }
}

impl Synastry {
    /// Межкартные аспекты в детерминированном порядке.
    pub fn aspects(&self) -> &[SynastryAspect] {
        &self.aspects
    }

    /// Точки карты `A` в домах карты `B`.
    pub fn a_in_b_houses(&self) -> &[HouseOverlay] {
        &self.a_in_b_houses
    }

    /// Точки карты `B` в домах карты `A`.
    pub fn b_in_a_houses(&self) -> &[HouseOverlay] {
        &self.b_in_a_houses
    }
}

fn point_participates(point: ChartPoint, options: &SynastryOptions) -> bool {
    match point {
        ChartPoint::Body(_) => true,
        ChartPoint::Angle(_) => options.includes_angles(),
        ChartPoint::Node(_) => options.includes_nodes(),
        ChartPoint::Lilith(_) => options.includes_lilith(),
        ChartPoint::Lot(_) => options.includes_lots(),
        ChartPoint::Selena => options.includes_selena(),
        _ => false,
    }
}

fn participant_positions<'a>(
    chart: &'a NatalChart,
    options: &SynastryOptions,
) -> Vec<&'a PointPosition> {
    chart
        .positions()
        .iter()
        .filter(|position| point_participates(position.point(), options))
        .collect()
}

/// Рассчитывает синастрию пары натальных карт.
///
/// # Ошибки
///
/// * [`Error::Input`] — зодиаки карт не совпадают или аспект не прошёл
///   проверку диапазона/конечности.
pub fn synastry(
    a: &NatalChart,
    b: &NatalChart,
    options: &SynastryOptions,
) -> Result<Synastry, Error> {
    if a.zodiac() != b.zodiac() {
        return Err(Error::Input(InputError::InvalidValue {
            field: "synastry.zodiac",
            message: "charts must share the same zodiac",
        }));
    }
    let a_positions = participant_positions(a, options);
    let b_positions = participant_positions(b, options);
    let aspect_options = options.get_aspects();
    let mut aspects = Vec::new();

    for a_position in &a_positions {
        for b_position in &b_positions {
            let separation = separation_degrees(a_position.longitude(), b_position.longitude());
            for kind in ASPECT_KINDS_IN_ORDER {
                let Some(orb_limit) = aspect_options.orb_degrees(kind) else {
                    continue;
                };
                let exact = kind.exact_degrees();
                let orb = (separation - exact).abs();
                if orb <= orb_limit + ASPECT_ORB_EPSILON {
                    aspects.push(SynastryAspect::new(
                        a_position.point(),
                        b_position.point(),
                        kind,
                        separation,
                    )?);
                }
            }
        }
    }

    aspects.sort_by(|left, right| {
        left.a_point
            .cmp(&right.a_point)
            .then_with(|| left.b_point.cmp(&right.b_point))
            .then_with(|| aspect_kind_order(left.kind).cmp(&aspect_kind_order(right.kind)))
    });

    let a_in_b_houses = a_positions
        .iter()
        .map(|position| HouseOverlay {
            point: position.point(),
            house: b.houses().house_of(position.longitude()),
        })
        .collect();
    let b_in_a_houses = b_positions
        .iter()
        .map(|position| HouseOverlay {
            point: position.point(),
            house: a.houses().house_of(position.longitude()),
        })
        .collect();

    Ok(Synastry {
        aspects,
        a_in_b_houses,
        b_in_a_houses,
    })
}

/// Максимум позиций в натальной карте (для лимитов десериализации).
#[cfg(feature = "serde")]
const MAX_CHART_POSITIONS: usize = 30;
/// Максимум возможных межкартных аспектов (30 × 30 × 20).
#[cfg(feature = "serde")]
const MAX_SYNASTRY_ASPECTS: usize =
    MAX_CHART_POSITIONS * MAX_CHART_POSITIONS * ASPECT_KINDS_IN_ORDER.len();

#[cfg(feature = "serde")]
const SYNASTRY_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
fn invalid_synastry(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SynastryAspectRaw {
    a_point: ChartPoint,
    b_point: ChartPoint,
    kind: AspectKind,
    separation_degrees: f64,
    orb_degrees: f64,
    exact_degrees: f64,
}

#[cfg(feature = "serde")]
impl From<SynastryAspect> for SynastryAspectRaw {
    fn from(aspect: SynastryAspect) -> Self {
        Self {
            a_point: aspect.a_point,
            b_point: aspect.b_point,
            kind: aspect.kind,
            separation_degrees: aspect.separation_degrees,
            orb_degrees: aspect.orb_degrees,
            exact_degrees: aspect.exact_degrees,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SynastryAspectRaw> for SynastryAspect {
    type Error = Error;

    fn try_from(raw: SynastryAspectRaw) -> Result<Self, Self::Error> {
        if !raw.separation_degrees.is_finite()
            || !raw.orb_degrees.is_finite()
            || !raw.exact_degrees.is_finite()
        {
            return Err(invalid_synastry(
                "synastry_aspect",
                "aspect values must be finite",
            ));
        }
        if !(0.0..=180.0).contains(&raw.separation_degrees) {
            return Err(invalid_synastry(
                "synastry_aspect.separation_degrees",
                "separation must be in [0, 180]",
            ));
        }
        if raw.orb_degrees < 0.0 {
            return Err(invalid_synastry(
                "synastry_aspect.orb_degrees",
                "orb must be non-negative",
            ));
        }
        let exact = raw.kind.exact_degrees();
        if raw.exact_degrees != exact {
            return Err(invalid_synastry(
                "synastry_aspect.exact_degrees",
                "exact angle does not match aspect kind",
            ));
        }
        let expected_orb = (raw.separation_degrees - exact).abs();
        if (raw.orb_degrees - expected_orb).abs() > 1e-9 {
            return Err(invalid_synastry(
                "synastry_aspect.orb_degrees",
                "orb does not match separation and aspect kind",
            ));
        }
        let aspect =
            SynastryAspect::new(raw.a_point, raw.b_point, raw.kind, raw.separation_degrees)?;
        Ok(aspect)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SynastryRaw {
    schema_version: u32,
    aspects: Vec<SynastryAspect>,
    a_in_b_houses: Vec<HouseOverlay>,
    b_in_a_houses: Vec<HouseOverlay>,
}

#[cfg(feature = "serde")]
impl From<Synastry> for SynastryRaw {
    fn from(synastry: Synastry) -> Self {
        Self {
            schema_version: SYNASTRY_SCHEMA_VERSION,
            aspects: synastry.aspects,
            a_in_b_houses: synastry.a_in_b_houses,
            b_in_a_houses: synastry.b_in_a_houses,
        }
    }
}

#[cfg(feature = "serde")]
fn validate_overlays(overlays: &[HouseOverlay], field: &'static str) -> Result<(), Error> {
    if overlays.len() > MAX_CHART_POSITIONS {
        return Err(invalid_synastry(field, "too many house overlays"));
    }
    for pair in overlays.windows(2) {
        if pair[0].point >= pair[1].point {
            return Err(invalid_synastry(
                field,
                "house overlays must be in canonical order without duplicates",
            ));
        }
    }
    Ok(())
}

#[cfg(feature = "serde")]
impl TryFrom<SynastryRaw> for Synastry {
    type Error = Error;

    fn try_from(raw: SynastryRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != SYNASTRY_SCHEMA_VERSION {
            return Err(invalid_synastry("synastry", "unsupported schema_version"));
        }
        if raw.aspects.len() > MAX_SYNASTRY_ASPECTS {
            return Err(invalid_synastry("synastry.aspects", "too many aspects"));
        }
        for pair in raw.aspects.windows(2) {
            let left = &pair[0];
            let right = &pair[1];
            let left_key = (
                left.a_point(),
                left.b_point(),
                aspect_kind_order(left.kind()),
            );
            let right_key = (
                right.a_point(),
                right.b_point(),
                aspect_kind_order(right.kind()),
            );
            if left_key >= right_key {
                return Err(invalid_synastry(
                    "synastry.aspects",
                    "aspects must be sorted canonically without duplicates",
                ));
            }
        }
        validate_overlays(&raw.a_in_b_houses, "synastry.a_in_b_houses")?;
        validate_overlays(&raw.b_in_a_houses, "synastry.b_in_a_houses")?;
        Ok(Synastry {
            aspects: raw.aspects,
            a_in_b_houses: raw.a_in_b_houses,
            b_in_a_houses: raw.b_in_a_houses,
        })
    }
}

//! Сборка натальной карты: [`NatalChart`] и [`NatalChartBuilder`] (этап M5-C,
//! ADR-0001 §3.4–3.9, §4, D8–D12).
//!
//! # Конвейер расчёта
//!
//! 1. Углы (`crate::houses::angles`) и дома (`crate::houses::houses`) в
//!    выбранном зодиаке; предупреждения момента и шага домов объединяются в
//!    детерминированном порядке без дублей.
//! 2. Для каждой запрошенной точки [`PointSet`] в каноническом порядке:
//!    - `Body` — видимое положение (`apparent_position`; топоцентрическое
//!      при [`PositionFrame::ApparentTopocentric`], иначе геоцентрическое);
//!    - `Node` — [`genitura_astro::node_position`];
//!    - `Lilith(LilithKind::Mean)` — [`genitura_astro::mean_lilith`].
//!
//!    Тропическая долгота проецируется в выбранный зодиак вычитанием
//!    айанамши (`normalize(tropical − ayanamsha)`); широта, расстояние,
//!    скорость и направление движения берутся из результата. Узлы и Лилит
//!    имеют [`PositionOrigin::Derived`], тела — гео-/топоцентрический origin.
//! 3. Всегда добавляются 6 углов (`Ascendant`, `Midheaven`, `Descendant`,
//!    `ImumCoeli`, `Vertex`, `AntiVertex` из [`Angles`]) и 2 жребия
//!    (`Fortune`, `Spirit`). Углы и жребии имеют широту `0°`, без скорости
//!    и направления движения, origin [`PositionOrigin::Derived`].
//! 4. Аспекты считаются по долготам выбранного зодиака с орбисами
//!    [`AspectOptions`] (см. [`NatalChart::compute`]).
//! 5. Собирается [`Provenance`] с версиями моделей v0.1 и константами
//!    `genitura-data` (`DELTA_T_MODEL_ID`, `TZDB_VERSION`).
//!
//! # Жребии и секта
//!
//! Секта определяется по знаку геометрической высоты центра Солнца
//! (`horizontal_position`, топоцентрическая высота без рефракции):
//! `altitude_deg > 0` — день, `altitude_deg <= 0` — ночь (граница `h = 0`
//! относится к ночи). Днём
//! `Fortune = ASC + Moon − Sun`, `Spirit = ASC + Sun − Moon`; ночью формулы
//! меняются местами. Для [`PositionFrame::ApparentTopocentric`] в жребиях
//! используются те же топоцентрические долготы Солнца и Луны, что и в
//! `Positions`; для геоцентрического режима — геоцентрические. Долготы уже
//! находятся в выбранном зодиаке (вычитание айанамши линейно и коммутирует с
//! формулой жребия по модулю 360°).
//!
//! # Аспекты
//!
//! Участники: все присутствующие в `Positions` тела (`Body`) и Лилит
//! (`Lilith`, если присутствует — отдельного флага в [`AspectOptions`] нет);
//! узлы — только при `includes_nodes`, жребии — при `includes_lots`, углы —
//! при `includes_angles`. Для каждой пары и каждого вида с заданным орбисом:
//! `separation = min(|a − b|, 360 − |a − b|)` (в `[0, 180]`), аспект
//! включается при `|separation − exact| <= orb + 1e-12`. Сортировка
//! детерминирована: по `(first, second)` в порядке перечисления
//! [`ChartPoint`], затем по порядку `AspectKind`. `AspectOptions::none()` даёт
//! пустой список.
//!
//! # Приватность
//!
//! [`NatalChart`] содержит персональные данные (момент, координаты и
//! результат карты). Ручной [`Debug`] редактирует их.

use std::fmt;

use genitura_astro::{
    ApparentPosition, DerivedPosition, WithWarnings, apparent_position, horizontal_position,
    mean_lilith, node_position,
};
use genitura_core::{
    Aspect, AspectKind, AspectOptions, AyanamshaValue, Body, ChartAngle, ChartOptions, ChartPoint,
    EclipticLatitude, EclipticLongitude, EphemerisPoint, Error, HouseFallback, HouseOptions,
    HouseSystem, Houses, InputError, LilithKind, LotKind, ModelVersions, Node, Observer,
    PointPosition, PointSet, PositionFrame, PositionOrigin, Positions, Provenance, Warning, Zodiac,
};
use genitura_data::{DELTA_T_MODEL_ID, TZDB_VERSION};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::ayanamsha::ayanamsha_value;
use crate::birth::BirthData;
use crate::houses::{Angles, angles as compute_angles, houses as compute_houses};

const FULL_TURN_DEG: f64 = 360.0;
const HALF_TURN_DEG: f64 = 180.0;
const ASPECT_ORB_EPSILON: f64 = 1e-12;
#[cfg(feature = "parallel")]
const PARALLEL_BATCH_THRESHOLD: usize = 64;

const BODIES_IN_ORDER: [Body; 10] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
    Body::Pluto,
];

const NODES_IN_ORDER: [Node; 4] = [
    Node::MeanNorth,
    Node::MeanSouth,
    Node::TrueNorth,
    Node::TrueSouth,
];

const ASPECT_KINDS_IN_ORDER: [AspectKind; 5] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
];

/// Натальная карта — неизменяемый результат одного расчёта.
///
/// Владеет всеми данными (без ссылок на эфемериду или [`BirthData`]),
/// реализует `Clone`, `Send + Sync` и `PartialEq`. Ручной [`Debug`] не
/// печатает данные рождения и численные результаты карты.
#[derive(Clone, PartialEq)]
pub struct NatalChart {
    options: ChartOptions,
    birth: BirthData,
    ayanamsha: Option<AyanamshaValue>,
    angles: Angles,
    positions: Positions,
    houses: Houses,
    aspects: Vec<Aspect>,
    warnings: Vec<Warning>,
    provenance: Provenance,
}

impl fmt::Debug for NatalChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NatalChart")
            .field("options", &self.options)
            .field("zodiac", &self.zodiac())
            .field("house_system", &self.houses.system())
            .field("positions_count", &self.positions.len())
            .field("aspects_count", &self.aspects.len())
            .field("warnings_count", &self.warnings.len())
            .field("birth", &"<redacted>")
            .finish()
    }
}

impl NatalChart {
    /// Создаёт builder карты для эфемериды и входных данных рождения.
    pub fn builder<'a>(
        ephemeris: &'a dyn Ephemeris,
        birth: &'a BirthData,
    ) -> NatalChartBuilder<'a> {
        NatalChartBuilder {
            ephemeris,
            birth,
            options: ChartOptions::default(),
        }
    }

    /// Рассчитывает карту для одного рождения и набора опций.
    ///
    /// # Ошибки
    ///
    /// Типизированные ошибки времени/диапазона, наблюдателя, домов
    /// ([`Error::House`]), эфемериды ([`Error::Ephemeris`], включая
    /// `UnsupportedBody` при запросе неподдерживаемого тела) и входных
    /// данных пробрасываются без частичного результата.
    pub fn compute(
        ephemeris: &dyn Ephemeris,
        birth: &BirthData,
        options: &ChartOptions,
    ) -> Result<Self, Error> {
        let moment = birth.moment();
        let observer = birth.observer();
        let zodiac = options.get_zodiac();
        let frame = options.get_frame();
        let point_set = options.get_points();

        let angles = compute_angles(moment, observer, zodiac)?;
        let WithWarnings {
            value: houses,
            warnings: house_warnings,
        } = compute_houses(
            moment,
            observer,
            zodiac,
            &HouseOptions {
                system: options.get_house_system(),
                fallback: options.get_house_fallback(),
            },
        )?;

        let mut warnings = Vec::new();
        for warning in moment.warnings().iter().chain(house_warnings.iter()) {
            if !warnings.contains(warning) {
                warnings.push(warning.clone());
            }
        }

        let ayanamsha = zodiac_ayanamsha(zodiac, moment)?;
        let ayanamsha_deg = ayanamsha.map(AyanamshaValue::degrees).unwrap_or(0.0);

        let (frame_observer, frame_origin) = frame_settings(frame, observer)?;

        let mut positions = Vec::with_capacity(24);
        let mut sun_longitude = None;
        let mut moon_longitude = None;

        for body in BODIES_IN_ORDER {
            if !point_set.contains(EphemerisPoint::Body(body)) {
                continue;
            }
            let position = compute_body_position(
                ephemeris,
                moment,
                frame_observer,
                frame_origin,
                ayanamsha_deg,
                &houses,
                body,
            )?;
            let longitude = position.longitude();
            if body == Body::Sun {
                sun_longitude = Some(longitude);
            } else if body == Body::Moon {
                moon_longitude = Some(longitude);
            }
            positions.push(position);
        }

        for node in NODES_IN_ORDER {
            if !point_set.contains(EphemerisPoint::Node(node)) {
                continue;
            }
            let derived = node_position(ephemeris, moment, node)?;
            positions.push(compute_derived_position(
                ChartPoint::Node(node),
                derived,
                ayanamsha_deg,
                &houses,
            )?);
        }

        if point_set.contains(EphemerisPoint::Lilith(LilithKind::Mean)) {
            let derived = mean_lilith(moment)?;
            positions.push(compute_derived_position(
                ChartPoint::Lilith(LilithKind::Mean),
                derived,
                ayanamsha_deg,
                &houses,
            )?);
        }

        let zero_latitude = EclipticLatitude::from_degrees(0.0)?;
        let angle_points = [
            (ChartAngle::Ascendant, angles.ascendant()),
            (ChartAngle::Midheaven, angles.midheaven()),
            (ChartAngle::Descendant, angles.descendant()),
            (ChartAngle::ImumCoeli, angles.imum_coeli()),
            (ChartAngle::Vertex, angles.vertex()),
            (ChartAngle::AntiVertex, angles.anti_vertex()),
        ];
        for (angle, longitude) in angle_points {
            let house = houses.house_of(longitude);
            positions.push(PointPosition::new(
                ChartPoint::Angle(angle),
                longitude,
                zero_latitude,
                house,
                PositionOrigin::Derived,
            ));
        }

        // Жребии всегда вычисляются и требуют долгот Солнца и Луны; если эти
        // тела исключены из PointSet, они считаются отдельно в том же frame.
        let sun_longitude = match sun_longitude {
            Some(longitude) => longitude,
            None => compute_body_position(
                ephemeris,
                moment,
                frame_observer,
                frame_origin,
                ayanamsha_deg,
                &houses,
                Body::Sun,
            )?
            .longitude(),
        };
        let moon_longitude = match moon_longitude {
            Some(longitude) => longitude,
            None => compute_body_position(
                ephemeris,
                moment,
                frame_observer,
                frame_origin,
                ayanamsha_deg,
                &houses,
                Body::Moon,
            )?
            .longitude(),
        };

        let sun_horizontal = horizontal_position(ephemeris, moment, observer, Body::Sun)?;
        let is_day = sun_horizontal.altitude_deg() > 0.0;

        let ascendant_deg = angles.ascendant().degrees();
        let sun_deg = sun_longitude.degrees();
        let moon_deg = moon_longitude.degrees();
        let (fortune_deg, spirit_deg) = if is_day {
            (
                ascendant_deg + moon_deg - sun_deg,
                ascendant_deg + sun_deg - moon_deg,
            )
        } else {
            (
                ascendant_deg + sun_deg - moon_deg,
                ascendant_deg + moon_deg - sun_deg,
            )
        };
        for (lot, degrees) in [
            (LotKind::Fortune, fortune_deg),
            (LotKind::Spirit, spirit_deg),
        ] {
            let longitude = EclipticLongitude::from_degrees(degrees)?;
            let house = houses.house_of(longitude);
            positions.push(PointPosition::new(
                ChartPoint::Lot(lot),
                longitude,
                zero_latitude,
                house,
                PositionOrigin::Derived,
            ));
        }

        let positions = Positions::new(positions)?;
        let aspects = compute_aspects(&positions, options.aspects_options())?;
        let provenance = build_provenance(ephemeris)?;

        Ok(Self {
            options: options.clone(),
            birth: birth.clone(),
            ayanamsha,
            angles,
            positions,
            houses,
            aspects,
            warnings,
            provenance,
        })
    }

    /// Рассчитывает карты для набора рождений.
    ///
    /// Пустой срез возвращает `Ok(vec![])` без обращения к эфемериде.
    /// Результаты сохраняют порядок входов; при ошибке любого элемента
    /// возвращается ошибка без частичного результата.
    ///
    /// С включённой фичей `parallel` батчи из 64 и более рождений
    /// рассчитываются параллельно через `rayon` (порог 64, глобальный пул
    /// не настраивается); при меньшем размере и без фичи расчёт
    /// последовательный. Каждый элемент считается той же функцией
    /// [`NatalChart::compute`], поэтому результат детерминирован и совпадает
    /// с последовательным расчётом.
    pub fn batch(
        ephemeris: &dyn Ephemeris,
        births: &[BirthData],
        options: &ChartOptions,
    ) -> Result<Vec<Self>, Error> {
        if births.is_empty() {
            return Ok(Vec::new());
        }
        #[cfg(feature = "parallel")]
        if births.len() >= PARALLEL_BATCH_THRESHOLD {
            use rayon::prelude::*;
            return births
                .par_iter()
                .map(|birth| Self::compute(ephemeris, birth, options))
                .collect();
        }
        let mut charts = Vec::with_capacity(births.len());
        for birth in births {
            charts.push(Self::compute(ephemeris, birth, options)?);
        }
        Ok(charts)
    }

    /// Опции, с которыми построена карта.
    pub fn options(&self) -> &ChartOptions {
        &self.options
    }

    /// Входные данные рождения.
    pub fn birth(&self) -> &BirthData {
        &self.birth
    }

    /// Разрешённый момент карты.
    pub fn moment(&self) -> &Moment {
        self.birth.moment()
    }

    /// Выбранный зодиак.
    pub fn zodiac(&self) -> Zodiac {
        self.options.get_zodiac()
    }

    /// Значение истинной айанамши для сидерического зодиака (`None` для
    /// тропического).
    pub fn ayanamsha(&self) -> Option<AyanamshaValue> {
        self.ayanamsha
    }

    /// Все позиции в каноническом порядке [`ChartPoint`].
    pub fn positions(&self) -> &Positions {
        &self.positions
    }

    /// Позиция указанной точки, если она присутствует в карте.
    pub fn position(&self, point: ChartPoint) -> Option<&PointPosition> {
        self.positions.get(point)
    }

    /// Дома карты (фактическая система после fallback).
    pub fn houses(&self) -> &Houses {
        &self.houses
    }

    /// Найденные аспекты в детерминированном порядке.
    pub fn aspects(&self) -> &[Aspect] {
        &self.aspects
    }

    /// Асцендент из углов карты (не из границ домов).
    pub fn ascendant(&self) -> EclipticLongitude {
        self.angles.ascendant()
    }

    /// Середина неба (MC) из углов карты (не из границ домов).
    pub fn midheaven(&self) -> EclipticLongitude {
        self.angles.midheaven()
    }

    /// Долгота жребия (`Fortune`/`Spirit`) из [`Positions`].
    pub fn lot(&self, lot: LotKind) -> EclipticLongitude {
        self.positions
            .get(ChartPoint::Lot(lot))
            .map(PointPosition::longitude)
            .unwrap_or_else(|| self.angles.ascendant())
    }

    /// Предупреждения карты: сначала предупреждения момента, затем шага
    /// домов, без дублей.
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }

    /// Происхождение расчёта (движок эфемерид и версии моделей).
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
}

/// Builder [`NatalChart`], заимствующий эфемериду и [`BirthData`].
///
/// Начальные опции — [`ChartOptions::default`]. Каждый сеттер заменяет
/// соответствующее поле опций. [`Debug`] редактирует данные рождения.
pub struct NatalChartBuilder<'a> {
    ephemeris: &'a dyn Ephemeris,
    birth: &'a BirthData,
    options: ChartOptions,
}

impl fmt::Debug for NatalChartBuilder<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatalChartBuilder(<redacted>)")
    }
}

impl<'a> NatalChartBuilder<'a> {
    /// Заменяет весь набор опций.
    #[must_use]
    pub fn options(mut self, options: ChartOptions) -> Self {
        self.options = options;
        self
    }

    /// Задаёт зодиак.
    #[must_use]
    pub fn zodiac(mut self, zodiac: Zodiac) -> Self {
        self.options = self.options.zodiac(zodiac);
        self
    }

    /// Задаёт систему домов.
    #[must_use]
    pub fn house_system(mut self, system: HouseSystem) -> Self {
        self.options = self.options.house_system(system);
        self
    }

    /// Задаёт политику fallback для домов.
    #[must_use]
    pub fn house_fallback(mut self, fallback: HouseFallback) -> Self {
        self.options = self.options.house_fallback(fallback);
        self
    }

    /// Задаёт набор расчётных точек.
    #[must_use]
    pub fn points(mut self, points: PointSet) -> Self {
        self.options = self.options.points(points);
        self
    }

    /// Задаёт систему позиций (гео-/топоцентрическую).
    #[must_use]
    pub fn frame(mut self, frame: PositionFrame) -> Self {
        self.options = self.options.frame(frame);
        self
    }

    /// Задаёт опции аспектов.
    #[must_use]
    pub fn aspects(mut self, aspects: AspectOptions) -> Self {
        self.options = self.options.aspects(aspects);
        self
    }

    /// Рассчитывает карту ([`NatalChart::compute`]).
    pub fn build(self) -> Result<NatalChart, Error> {
        NatalChart::compute(self.ephemeris, self.birth, &self.options)
    }
}

fn zodiac_ayanamsha(zodiac: Zodiac, moment: &Moment) -> Result<Option<AyanamshaValue>, Error> {
    match zodiac {
        Zodiac::Tropical => Ok(None),
        Zodiac::Sidereal(model) => Ok(Some(ayanamsha_value(model, moment.tt())?)),
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "zodiac",
            message: "unsupported zodiac",
        })),
    }
}

fn frame_settings(
    frame: PositionFrame,
    observer: &Observer,
) -> Result<(Option<&Observer>, PositionOrigin), Error> {
    match frame {
        PositionFrame::ApparentGeocentric => Ok((None, PositionOrigin::ApparentGeocentric)),
        PositionFrame::ApparentTopocentric => {
            Ok((Some(observer), PositionOrigin::ApparentTopocentric))
        }
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "position_frame",
            message: "unsupported position frame",
        })),
    }
}

fn project_longitude(
    tropical: EclipticLongitude,
    ayanamsha_deg: f64,
) -> Result<EclipticLongitude, Error> {
    let degrees = tropical.degrees() - ayanamsha_deg;
    if !degrees.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "ecliptic_longitude",
        }));
    }
    EclipticLongitude::from_degrees(degrees)
}

fn compute_body_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    frame_observer: Option<&Observer>,
    frame_origin: PositionOrigin,
    ayanamsha_deg: f64,
    houses: &Houses,
    body: Body,
) -> Result<PointPosition, Error> {
    let apparent: ApparentPosition = apparent_position(ephemeris, moment, frame_observer, body)?;
    let longitude = project_longitude(apparent.longitude(), ayanamsha_deg)?;
    let house = houses.house_of(longitude);
    let position = PointPosition::new(
        ChartPoint::Body(body),
        longitude,
        apparent.latitude(),
        house,
        frame_origin,
    )
    .with_distance_au(Some(apparent.distance_au()))?
    .with_longitude_speed_deg_per_day(Some(apparent.longitude_speed_deg_per_day()))?
    .with_motion(Some(apparent.motion()));
    Ok(position)
}

fn compute_derived_position(
    point: ChartPoint,
    derived: DerivedPosition,
    ayanamsha_deg: f64,
    houses: &Houses,
) -> Result<PointPosition, Error> {
    let longitude = project_longitude(derived.longitude(), ayanamsha_deg)?;
    let house = houses.house_of(longitude);
    let position = PointPosition::new(
        point,
        longitude,
        derived.latitude(),
        house,
        PositionOrigin::Derived,
    )
    .with_longitude_speed_deg_per_day(derived.longitude_speed_deg_per_day())?
    .with_motion(derived.motion());
    Ok(position)
}

fn point_included_in_aspects(point: ChartPoint, options: &AspectOptions) -> bool {
    match point {
        ChartPoint::Body(_) => true,
        ChartPoint::Lilith(_) => true,
        ChartPoint::Node(_) => options.includes_nodes(),
        ChartPoint::Lot(_) => options.includes_lots(),
        ChartPoint::Angle(_) => options.includes_angles(),
        _ => false,
    }
}

const fn aspect_kind_order(kind: AspectKind) -> u8 {
    match kind {
        AspectKind::Conjunction => 0,
        AspectKind::Sextile => 1,
        AspectKind::Square => 2,
        AspectKind::Trine => 3,
        AspectKind::Opposition => 4,
        _ => u8::MAX,
    }
}

fn compute_aspects(positions: &Positions, options: &AspectOptions) -> Result<Vec<Aspect>, Error> {
    let participants: Vec<&PointPosition> = positions
        .iter()
        .filter(|position| point_included_in_aspects(position.point(), options))
        .collect();
    let mut aspects = Vec::new();

    for (index, first) in participants.iter().enumerate() {
        for second in participants.iter().skip(index + 1) {
            let difference = (first.longitude().degrees() - second.longitude().degrees()).abs();
            let separation = difference
                .min(FULL_TURN_DEG - difference)
                .clamp(0.0, HALF_TURN_DEG);
            for kind in ASPECT_KINDS_IN_ORDER {
                let Some(orb) = options.orb_degrees(kind) else {
                    continue;
                };
                let exact = kind.exact_degrees();
                if (separation - exact).abs() <= orb + ASPECT_ORB_EPSILON {
                    aspects.push(Aspect::new(
                        first.point(),
                        second.point(),
                        kind,
                        separation,
                    )?);
                }
            }
        }
    }

    aspects.sort_by(|left, right| {
        left.first()
            .cmp(&right.first())
            .then_with(|| left.second().cmp(&right.second()))
            .then_with(|| aspect_kind_order(left.kind()).cmp(&aspect_kind_order(right.kind())))
    });
    Ok(aspects)
}

fn build_provenance(ephemeris: &dyn Ephemeris) -> Result<Provenance, Error> {
    let models = ModelVersions::new(
        "IAU 2006 (P03)",
        "IAU 2000B",
        "IAU 2006 GMST/GAST",
        "special-relativistic",
        "IAU 2006",
        DELTA_T_MODEL_ID,
        TZDB_VERSION,
    )?;
    Ok(Provenance::new(ephemeris.info().clone(), models))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_inclusion_handles_all_categories() {
        let none = AspectOptions::none();
        assert!(point_included_in_aspects(
            ChartPoint::Body(Body::Sun),
            &none
        ));
        assert!(point_included_in_aspects(
            ChartPoint::Lilith(LilithKind::Mean),
            &none
        ));
        assert!(!point_included_in_aspects(
            ChartPoint::Node(Node::TrueNorth),
            &none
        ));
        assert!(!point_included_in_aspects(
            ChartPoint::Angle(ChartAngle::Ascendant),
            &none
        ));
        assert!(!point_included_in_aspects(
            ChartPoint::Lot(LotKind::Fortune),
            &none
        ));

        let all = AspectOptions::none()
            .include_nodes(true)
            .include_angles(true)
            .include_lots(true);
        assert!(point_included_in_aspects(
            ChartPoint::Node(Node::MeanNorth),
            &all
        ));
        assert!(point_included_in_aspects(
            ChartPoint::Angle(ChartAngle::Midheaven),
            &all
        ));
        assert!(point_included_in_aspects(
            ChartPoint::Lot(LotKind::Spirit),
            &all
        ));
    }

    #[test]
    fn aspect_sorting_uses_canonical_point_and_kind_order() {
        assert!(
            aspect_kind_order(AspectKind::Conjunction) < aspect_kind_order(AspectKind::Sextile)
        );
        assert!(aspect_kind_order(AspectKind::Sextile) < aspect_kind_order(AspectKind::Square));
        assert!(aspect_kind_order(AspectKind::Square) < aspect_kind_order(AspectKind::Trine));
        assert!(aspect_kind_order(AspectKind::Trine) < aspect_kind_order(AspectKind::Opposition));
    }
}

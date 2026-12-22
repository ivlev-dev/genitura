//! Сборка натальной карты: [`NatalChart`] и [`NatalChartBuilder`] (этап M5-C,
//! ADR-0001 §3.4–3.9, §4, D8–D12).
//!
//! # Конвейер расчёта
//!
//! 0. Сдвиг зодиака ([`crate::zodiac_offset_degrees`]): `0` для
//!    тропического, истинная айанамша для сидерического, долгота Северного
//!    лунного узла (среднего или истинного) для драконического.
//! 1. Углы и дома в выбранном зодиаке; геометрия считается в тропической
//!    эклиптике, все долготы поворачиваются на `−сдвиг`; предупреждения
//!    момента и шага домов объединяются в детерминированном порядке без
//!    дублей.
//! 2. Для каждой запрошенной точки [`PointSet`] в каноническом порядке:
//!    - `Body` — видимое положение (`apparent_position`; топоцентрическое
//!      при [`PositionFrame::ApparentTopocentric`], иначе геоцентрическое);
//!    - `Node` — [`genitura_astro::node_position`];
//!    - `Lilith(kind)` — [`genitura_astro::lilith_position`] (средняя — без
//!      эфемериды, истинная/оскулирующая — по состоянию Луны из эфемериды);
//!    - `Selena` — [`genitura_astro::selena_position`] по явной конвенции
//!      [`genitura_core::SelenaConvention`] из [`ChartOptions`] (фиктивная
//!      точка, не астрономический объект; по умолчанию не включена).
//!
//!    Тропическая долгота проецируется в выбранный зодиак вычитанием сдвига
//!    (`normalize(tropical − offset)`); широта, расстояние, скорость и
//!    направление движения берутся из результата. В драконическом зодиаке
//!    Северный узел, соответствующий [`genitura_core::DraconicNode`], получает
//!    долготу `0°`, Южный — `180°`. Узлы и Лилит имеют
//!    [`PositionOrigin::Derived`], тела — гео-/топоцентрический origin.
//!    Селена — `Derived`, широта `0°`, без расстояния.
//! 3. Всегда добавляются 6 углов (`Ascendant`, `Midheaven`, `Descendant`,
//!    `ImumCoeli`, `Vertex`, `AntiVertex` из [`Angles`]) и 7 герметических
//!    жребиев (`Fortune`, `Spirit`, `Eros`, `Victory`, `Necessity`,
//!    `Courage`, `Nemesis`). Углы и жребии имеют широту `0°`, без скорости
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
//! относится к ночи). Днём:
//! `Fortune = ASC + Moon − Sun`, `Spirit = ASC + Sun − Moon`,
//! `Eros = ASC + Venus − Spirit`, `Victory = ASC + Jupiter − Spirit`,
//! `Necessity = ASC + Fortune − Mercury`, `Courage = ASC + Fortune − Mars`,
//! `Nemesis = ASC + Fortune − Saturn`. Ночью порядок слагаемых обращается:
//! `Spirit = ASC + Moon − Sun`, `Fortune = ASC + Sun − Moon`,
//! `Eros = ASC + Spirit − Venus`, `Victory = ASC + Spirit − Jupiter`,
//! `Necessity = ASC + Mercury − Fortune`, `Courage = ASC + Mars − Fortune`,
//! `Nemesis = ASC + Saturn − Fortune` (см. `docs/conventions/astronomy.md`
//! §6.5). Для [`PositionFrame::ApparentTopocentric`] в жребиях используются
//! те же топоцентрические долготы тел, что и в `Positions`; для
//! геоцентрического режима — геоцентрические. Если планета исключена из
//! [`PointSet`], её долгота для формулы вычисляется отдельно в том же frame и
//! зодиаке. Долготы уже находятся в выбранном зодиаке (вычитание сдвига
//! зодиака линейно и коммутирует с формулой жребия по модулю 360°), поэтому
//! для сидерического/драконического зодиака результат равен тропическому
//! жребию минус сдвиг.
//!
//! # Аспекты
//!
//! Участники: все присутствующие в `Positions` тела (`Body`), Лилит
//! (`Lilith`) и Селена (`Selena`) — если присутствуют (отдельного флага в
//! [`AspectOptions`] нет);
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
    lilith_position, node_position, selena_position,
};
use genitura_core::{
    Aspect, AspectKind, AspectOptions, AyanamshaValue, Body, ChartAngle, ChartOptions, ChartPoint,
    EclipticLatitude, EclipticLongitude, EphemerisPoint, Error, HouseFallback, HouseOptions,
    HouseSystem, Houses, InputError, LilithKind, LotKind, ModelVersions, Node, Observer,
    PointPosition, PointSet, PositionFrame, PositionOrigin, Positions, Provenance,
    SelenaConvention, Warning, Zodiac,
};
use genitura_data::{DELTA_T_MODEL_ID, TZDB_VERSION};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::ayanamsha::ayanamsha_value;
use crate::birth::BirthData;
use crate::houses::{Angles, angles_with_offset, houses_with_offset, zodiac_offset_degrees};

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

const LILITH_KINDS_IN_ORDER: [LilithKind; 2] = [LilithKind::Mean, LilithKind::True];

const ASPECT_KINDS_IN_ORDER: [AspectKind; 20] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
    AspectKind::Septile,
    AspectKind::Novile,
    AspectKind::Semiseptile,
    AspectKind::Decile,
    AspectKind::Tredecile,
    AspectKind::Quindecile,
    AspectKind::Vigintile,
    AspectKind::Binovile,
    AspectKind::Triseptile,
];

/// Натальная карта — неизменяемый результат одного расчёта.
///
/// Владеет всеми данными (без ссылок на эфемериду или [`BirthData`]),
/// реализует `Clone`, `Send + Sync` и `PartialEq`. Ручной [`Debug`] не
/// печатает данные рождения и численные результаты карты.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "NatalChartRaw", into = "NatalChartRaw")
)]
pub struct NatalChart {
    options: ChartOptions,
    birth: BirthData,
    ayanamsha: Option<AyanamshaValue>,
    zodiac_offset: Option<EclipticLongitude>,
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

        let zodiac_offset_deg = zodiac_offset_degrees(ephemeris, moment, zodiac)?;
        let angles = angles_with_offset(moment, observer, zodiac_offset_deg)?;
        let WithWarnings {
            value: houses,
            warnings: house_warnings,
        } = houses_with_offset(
            moment,
            observer,
            zodiac_offset_deg,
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
        let zodiac_offset = match zodiac {
            Zodiac::Tropical => None,
            _ => Some(EclipticLongitude::from_degrees(zodiac_offset_deg)?),
        };
        let ayanamsha_deg = zodiac_offset_deg;

        let (frame_observer, frame_origin) = frame_settings(frame, observer)?;

        let mut positions = Vec::with_capacity(30);
        let mut sun_longitude = None;
        let mut moon_longitude = None;
        let mut mercury_longitude = None;
        let mut venus_longitude = None;
        let mut mars_longitude = None;
        let mut jupiter_longitude = None;
        let mut saturn_longitude = None;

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
            match body {
                Body::Sun => sun_longitude = Some(longitude),
                Body::Moon => moon_longitude = Some(longitude),
                Body::Mercury => mercury_longitude = Some(longitude),
                Body::Venus => venus_longitude = Some(longitude),
                Body::Mars => mars_longitude = Some(longitude),
                Body::Jupiter => jupiter_longitude = Some(longitude),
                Body::Saturn => saturn_longitude = Some(longitude),
                _ => {}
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

        for kind in LILITH_KINDS_IN_ORDER {
            if !point_set.contains(EphemerisPoint::Lilith(kind)) {
                continue;
            }
            let derived = lilith_position(ephemeris, moment, kind)?;
            positions.push(compute_derived_position(
                ChartPoint::Lilith(kind),
                derived,
                ayanamsha_deg,
                &houses,
            )?);
        }

        if point_set.contains(EphemerisPoint::Selena) {
            let derived = selena_position(moment, &options.get_selena_convention())?;
            positions.push(compute_derived_position(
                ChartPoint::Selena,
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

        // Семь герметических жребиев требуют долгот Солнца, Луны, Меркурия,
        // Венеры, Марса, Юпитера и Сатурна; если тела исключены из PointSet,
        // их долготы вычисляются отдельно в том же frame и зодиаке.
        let resolver = BodyLongitudeResolver {
            ephemeris,
            moment,
            frame_observer,
            frame_origin,
            ayanamsha_deg,
            houses: &houses,
        };
        let body_longitudes = LotBodyLongitudes {
            sun: resolver.resolve(sun_longitude, Body::Sun)?.degrees(),
            moon: resolver.resolve(moon_longitude, Body::Moon)?.degrees(),
            mercury: resolver
                .resolve(mercury_longitude, Body::Mercury)?
                .degrees(),
            venus: resolver.resolve(venus_longitude, Body::Venus)?.degrees(),
            mars: resolver.resolve(mars_longitude, Body::Mars)?.degrees(),
            jupiter: resolver
                .resolve(jupiter_longitude, Body::Jupiter)?
                .degrees(),
            saturn: resolver.resolve(saturn_longitude, Body::Saturn)?.degrees(),
        };

        let sun_horizontal = horizontal_position(ephemeris, moment, observer, Body::Sun)?;
        let is_day = sun_horizontal.altitude_deg() > 0.0;

        let lots = compute_hermetic_lots(angles.ascendant().degrees(), is_day, body_longitudes)?;
        for (lot, longitude) in lots {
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
            zodiac_offset,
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
    /// тропического и драконического).
    pub fn ayanamsha(&self) -> Option<AyanamshaValue> {
        self.ayanamsha
    }

    /// Сдвиг долгот выбранного зодиака в градусах `[0, 360)`: `None` для
    /// тропического зодиака, `Some(айанамша)` для сидерического,
    /// `Some(долгота Северного лунного узла на момент карты)` для
    /// драконического ([`genitura_core::DraconicNode`]).
    ///
    /// Это та же величина, которая вычитается из тропических долгот при
    /// проекции: `зодиакальная = normalize(тропическая − offset)`. В
    /// драконической карте Северный узел, соответствующий выбранному
    /// варианту, имеет долготу `0°`.
    pub fn zodiac_offset_degrees(&self) -> Option<f64> {
        self.zodiac_offset.map(EclipticLongitude::degrees)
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

    /// Долгота герметического жребия (любого из семи [`LotKind`]) из
    /// [`Positions`].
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

    /// Задаёт конвенцию фиктивной точки Селена.
    #[must_use]
    pub fn selena_convention(mut self, convention: SelenaConvention) -> Self {
        self.options = self.options.selena_convention(convention);
        self
    }

    /// Рассчитывает карту ([`NatalChart::compute`]).
    pub fn build(self) -> Result<NatalChart, Error> {
        NatalChart::compute(self.ephemeris, self.birth, &self.options)
    }
}

fn zodiac_ayanamsha(zodiac: Zodiac, moment: &Moment) -> Result<Option<AyanamshaValue>, Error> {
    match zodiac {
        Zodiac::Tropical | Zodiac::Draconic(_) => Ok(None),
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

struct BodyLongitudeResolver<'a> {
    ephemeris: &'a dyn Ephemeris,
    moment: &'a Moment,
    frame_observer: Option<&'a Observer>,
    frame_origin: PositionOrigin,
    ayanamsha_deg: f64,
    houses: &'a Houses,
}

impl BodyLongitudeResolver<'_> {
    fn resolve(
        &self,
        cached: Option<EclipticLongitude>,
        body: Body,
    ) -> Result<EclipticLongitude, Error> {
        match cached {
            Some(longitude) => Ok(longitude),
            None => Ok(compute_body_position(
                self.ephemeris,
                self.moment,
                self.frame_observer,
                self.frame_origin,
                self.ayanamsha_deg,
                self.houses,
                body,
            )?
            .longitude()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct LotBodyLongitudes {
    sun: f64,
    moon: f64,
    mercury: f64,
    venus: f64,
    mars: f64,
    jupiter: f64,
    saturn: f64,
}

fn compute_hermetic_lots(
    ascendant_deg: f64,
    is_day: bool,
    bodies: LotBodyLongitudes,
) -> Result<[(LotKind, EclipticLongitude); 7], Error> {
    let LotBodyLongitudes {
        sun,
        moon,
        mercury,
        venus,
        mars,
        jupiter,
        saturn,
    } = bodies;
    let fortune = if is_day {
        ascendant_deg + moon - sun
    } else {
        ascendant_deg + sun - moon
    };
    let spirit = if is_day {
        ascendant_deg + sun - moon
    } else {
        ascendant_deg + moon - sun
    };
    let (eros, victory, necessity, courage, nemesis) = if is_day {
        (
            ascendant_deg + venus - spirit,
            ascendant_deg + jupiter - spirit,
            ascendant_deg + fortune - mercury,
            ascendant_deg + fortune - mars,
            ascendant_deg + fortune - saturn,
        )
    } else {
        (
            ascendant_deg + spirit - venus,
            ascendant_deg + spirit - jupiter,
            ascendant_deg + mercury - fortune,
            ascendant_deg + mars - fortune,
            ascendant_deg + saturn - fortune,
        )
    };
    let zero = EclipticLongitude::from_degrees(0.0)?;
    let mut lots = [(LotKind::Fortune, zero); 7];
    let degrees = [
        (LotKind::Fortune, fortune),
        (LotKind::Spirit, spirit),
        (LotKind::Eros, eros),
        (LotKind::Victory, victory),
        (LotKind::Necessity, necessity),
        (LotKind::Courage, courage),
        (LotKind::Nemesis, nemesis),
    ];
    for (slot, (lot, degrees)) in lots.iter_mut().zip(degrees) {
        *slot = (lot, EclipticLongitude::from_degrees(degrees)?);
    }
    Ok(lots)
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
        ChartPoint::Lilith(_) | ChartPoint::Selena => true,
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
        AspectKind::Semisextile => 5,
        AspectKind::Semisquare => 6,
        AspectKind::Quintile => 7,
        AspectKind::Sesquiquadrate => 8,
        AspectKind::Biquintile => 9,
        AspectKind::Quincunx => 10,
        AspectKind::Septile => 11,
        AspectKind::Novile => 12,
        AspectKind::Semiseptile => 13,
        AspectKind::Decile => 14,
        AspectKind::Tredecile => 15,
        AspectKind::Quindecile => 16,
        AspectKind::Vigintile => 17,
        AspectKind::Binovile => 18,
        AspectKind::Triseptile => 19,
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
    fn full_aspect_profile_detects_extended_harmonics_and_sorting() {
        let latitude = EclipticLatitude::from_degrees(0.0).expect("latitude");
        let house = genitura_core::HouseNumber::new(1).expect("house");
        let entries = [
            (Body::Sun, 0.0),
            (Body::Moon, 36.0),
            (Body::Mars, 24.0),
            (Body::Jupiter, 18.0),
            (Body::Venus, 360.0 / 14.0),
            (Body::Saturn, 108.0),
            (Body::Uranus, 80.0),
            (Body::Neptune, 3.0 * 360.0 / 7.0),
        ];
        let positions = Positions::new(
            entries
                .iter()
                .map(|(body, degrees)| {
                    PointPosition::new(
                        ChartPoint::Body(*body),
                        EclipticLongitude::from_degrees(*degrees).expect("longitude"),
                        latitude,
                        house,
                        PositionOrigin::Derived,
                    )
                })
                .collect(),
        )
        .expect("positions");
        let options = AspectOptions::full();
        let aspects = compute_aspects(&positions, &options).expect("full aspects");
        let has = |first: Body, second: Body, kind: AspectKind| {
            aspects.iter().any(|aspect| {
                aspect.kind() == kind
                    && aspect.first() == ChartPoint::Body(first)
                    && aspect.second() == ChartPoint::Body(second)
            })
        };
        assert!(has(Body::Sun, Body::Moon, AspectKind::Decile));
        assert!(has(Body::Sun, Body::Mars, AspectKind::Quindecile));
        assert!(has(Body::Sun, Body::Jupiter, AspectKind::Vigintile));
        assert!(has(Body::Sun, Body::Venus, AspectKind::Semiseptile));
        assert!(has(Body::Sun, Body::Saturn, AspectKind::Tredecile));
        assert!(has(Body::Sun, Body::Uranus, AspectKind::Binovile));
        assert!(has(Body::Sun, Body::Neptune, AspectKind::Triseptile));
        for aspect in &aspects {
            assert!(options.orb_degrees(aspect.kind()).is_some());
            assert!(aspect.orb_degrees() <= 8.0 + 1e-12);
        }
        for pair in aspects.windows(2) {
            let left = (
                pair[0].first(),
                pair[0].second(),
                aspect_kind_order(pair[0].kind()),
            );
            let right = (
                pair[1].first(),
                pair[1].second(),
                aspect_kind_order(pair[1].kind()),
            );
            assert!(left < right);
        }
        assert!(aspect_kind_order(AspectKind::Novile) < aspect_kind_order(AspectKind::Semiseptile));
        assert!(aspect_kind_order(AspectKind::Semiseptile) < aspect_kind_order(AspectKind::Decile));
        assert!(aspect_kind_order(AspectKind::Triseptile) < u8::MAX);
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

    const ALL_LOTS_IN_ORDER: [LotKind; 7] = [
        LotKind::Fortune,
        LotKind::Spirit,
        LotKind::Eros,
        LotKind::Victory,
        LotKind::Necessity,
        LotKind::Courage,
        LotKind::Nemesis,
    ];

    fn sample_lot_bodies() -> LotBodyLongitudes {
        LotBodyLongitudes {
            sun: 115.0,
            moon: 340.0,
            mercury: 30.0,
            venus: 50.0,
            mars: 200.0,
            jupiter: 250.0,
            saturn: 10.0,
        }
    }

    fn assert_lots_match(
        lots: &[(LotKind, EclipticLongitude); 7],
        expected: [(LotKind, f64); 7],
        context: &str,
    ) {
        for (index, (lot, _)) in lots.iter().enumerate() {
            assert_eq!(*lot, ALL_LOTS_IN_ORDER[index], "{context}: order");
        }
        for ((lot, longitude), (expected_lot, expected_degrees)) in lots.iter().zip(expected) {
            assert_eq!(*lot, expected_lot, "{context}: lot order");
            let actual = longitude.degrees();
            assert!(
                (actual - expected_degrees).abs() < 1e-9,
                "{context}: {lot:?} actual {actual}, expected {expected_degrees}"
            );
            assert!(
                (0.0..360.0).contains(&actual),
                "{context}: {lot:?} longitude out of range: {actual}"
            );
        }
    }

    #[test]
    fn hermetic_lots_match_documented_day_example_and_night_reversal() {
        // Пример из docs/conventions/astronomy.md §6.5: ASC = 160°,
        // Sun = 115°, Moon = 340° → Fortune = 25°, Spirit = 295°.
        let ascendant = 160.0;
        let bodies = sample_lot_bodies();
        let day = compute_hermetic_lots(ascendant, true, bodies).expect("day lots");
        assert_lots_match(
            &day,
            [
                (LotKind::Fortune, 25.0),
                (LotKind::Spirit, 295.0),
                (LotKind::Eros, 275.0),
                (LotKind::Victory, 115.0),
                (LotKind::Necessity, 155.0),
                (LotKind::Courage, 345.0),
                (LotKind::Nemesis, 175.0),
            ],
            "day",
        );
        assert_eq!(day[0].0, LotKind::Fortune);
        assert_eq!(day[1].0, LotKind::Spirit);
        assert!(
            ((day[0].1.degrees() + day[1].1.degrees() - 2.0 * ascendant).rem_euclid(360.0)).abs()
                < 1e-9
        );

        let night = compute_hermetic_lots(ascendant, false, bodies).expect("night lots");
        assert_lots_match(
            &night,
            [
                (LotKind::Fortune, 295.0),
                (LotKind::Spirit, 25.0),
                (LotKind::Eros, 135.0),
                (LotKind::Victory, 295.0),
                (LotKind::Necessity, 255.0),
                (LotKind::Courage, 65.0),
                (LotKind::Nemesis, 235.0),
            ],
            "night",
        );
        assert!(
            ((night[0].1.degrees() + night[1].1.degrees() - 2.0 * ascendant).rem_euclid(360.0))
                .abs()
                < 1e-9
        );
        // Ночной reversal: Fortune/Spirit меняются местами.
        assert_eq!(day[0].1, night[1].1);
        assert_eq!(day[1].1, night[0].1);
    }
}

#[cfg(feature = "serde")]
const CHART_SCHEMA_VERSION: u32 = 1;
/// 10 тел + 4 узла + 2 Лилит + Селена + 6 углов + 7 жребиев.
#[cfg(feature = "serde")]
const MAX_CHART_POSITIONS: usize = 30;
#[cfg(feature = "serde")]
const MAX_CHART_ASPECTS: usize = MAX_CHART_POSITIONS * (MAX_CHART_POSITIONS - 1) / 2 * 20;
#[cfg(feature = "serde")]
const MAX_CHART_WARNINGS: usize = 16;

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NatalChartRaw {
    schema_version: u32,
    options: ChartOptions,
    birth: BirthData,
    ayanamsha: genitura_core::serde_helpers::RequiredOption<AyanamshaValue>,
    /// Сдвиг зодиака в градусах `[0, 360)`; поле необязательно для
    /// обратной совместимости формата без драконического зодиака.
    #[serde(default)]
    zodiac_offset_degrees: Option<EclipticLongitude>,
    angles: Angles,
    positions: Positions,
    houses: Houses,
    aspects: Vec<Aspect>,
    warnings: Vec<Warning>,
    provenance: Provenance,
}

#[cfg(feature = "serde")]
fn invalid_chart(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
impl From<NatalChart> for NatalChartRaw {
    fn from(chart: NatalChart) -> Self {
        Self {
            schema_version: CHART_SCHEMA_VERSION,
            options: chart.options,
            birth: chart.birth,
            ayanamsha: genitura_core::serde_helpers::RequiredOption(chart.ayanamsha),
            zodiac_offset_degrees: chart.zodiac_offset,
            angles: chart.angles,
            positions: chart.positions,
            houses: chart.houses,
            aspects: chart.aspects,
            warnings: chart.warnings,
            provenance: chart.provenance,
        }
    }
}

#[cfg(feature = "serde")]
fn validate_chart_positions(
    positions: &Positions,
    options: &ChartOptions,
    angles: &Angles,
    houses: &Houses,
    expected_selena: Option<EclipticLongitude>,
) -> Result<(), Error> {
    if positions.len() > MAX_CHART_POSITIONS {
        return Err(invalid_chart("positions", "too many positions"));
    }
    for position in positions.iter() {
        if position.house() != houses.house_of(position.longitude()) {
            return Err(invalid_chart(
                "positions",
                "position house does not match houses",
            ));
        }
    }
    let expected_origin = match options.get_frame() {
        PositionFrame::ApparentGeocentric => PositionOrigin::ApparentGeocentric,
        PositionFrame::ApparentTopocentric => PositionOrigin::ApparentTopocentric,
        _ => {
            return Err(invalid_chart(
                "position_frame",
                "unsupported position frame",
            ));
        }
    };
    for body in BODIES_IN_ORDER {
        let point = ChartPoint::Body(body);
        let expected = options.get_points().contains(EphemerisPoint::Body(body));
        let Some(position) = positions.get(point) else {
            if expected {
                return Err(invalid_chart(
                    "positions",
                    "requested body is missing from positions",
                ));
            }
            continue;
        };
        if !expected {
            return Err(invalid_chart(
                "positions",
                "body not requested in point set",
            ));
        }
        if position.origin() != expected_origin
            || position.distance_au().is_none()
            || position.longitude_speed_deg_per_day().is_none()
            || position.motion().is_none()
        {
            return Err(invalid_chart(
                "positions",
                "body position does not match frame or is incomplete",
            ));
        }
    }
    for node in NODES_IN_ORDER {
        let point = ChartPoint::Node(node);
        let expected = options.get_points().contains(EphemerisPoint::Node(node));
        match (positions.get(point), expected) {
            (None, false) => {}
            (Some(position), true) => {
                if position.origin() != PositionOrigin::Derived || position.distance_au().is_some()
                {
                    return Err(invalid_chart(
                        "positions",
                        "node position has invalid origin or distance",
                    ));
                }
            }
            _ => {
                return Err(invalid_chart(
                    "positions",
                    "node positions do not match point set",
                ));
            }
        }
    }
    for kind in LILITH_KINDS_IN_ORDER {
        let point = ChartPoint::Lilith(kind);
        let expected = options.get_points().contains(EphemerisPoint::Lilith(kind));
        match (positions.get(point), expected) {
            (None, false) => {}
            (Some(position), true) => {
                if position.origin() != PositionOrigin::Derived || position.distance_au().is_some()
                {
                    return Err(invalid_chart(
                        "positions",
                        "Lilith position has invalid origin or distance",
                    ));
                }
            }
            _ => {
                return Err(invalid_chart(
                    "positions",
                    "Lilith position does not match point set",
                ));
            }
        }
    }
    let expected_selena_present = options.get_points().contains(EphemerisPoint::Selena);
    match (positions.get(ChartPoint::Selena), expected_selena) {
        (None, _) if !expected_selena_present => {}
        (Some(position), Some(expected)) => {
            if !expected_selena_present
                || position.origin() != PositionOrigin::Derived
                || position.distance_au().is_some()
                || position.latitude().degrees() != 0.0
                || position.motion() != Some(genitura_core::Motion::Direct)
            {
                return Err(invalid_chart(
                    "positions",
                    "Selena position violates origin, distance, latitude or motion invariants",
                ));
            }
            let speed = options.get_selena_convention().speed_deg_per_day();
            if !position
                .longitude_speed_deg_per_day()
                .is_some_and(|value| (value - speed).abs() <= 1e-9)
            {
                return Err(invalid_chart(
                    "positions",
                    "Selena speed does not match selena_convention",
                ));
            }
            let mut delta = (position.longitude().degrees() - expected.degrees()).abs();
            delta = delta.min(360.0 - delta);
            if delta > 1e-9 {
                return Err(invalid_chart(
                    "positions",
                    "Selena longitude does not match moment and selena_convention",
                ));
            }
        }
        _ => {
            return Err(invalid_chart(
                "positions",
                "Selena position does not match point set",
            ));
        }
    }
    let angle_points = [
        (ChartAngle::Ascendant, angles.ascendant()),
        (ChartAngle::Midheaven, angles.midheaven()),
        (ChartAngle::Descendant, angles.descendant()),
        (ChartAngle::ImumCoeli, angles.imum_coeli()),
        (ChartAngle::Vertex, angles.vertex()),
        (ChartAngle::AntiVertex, angles.anti_vertex()),
    ];
    for (angle, longitude) in angle_points {
        let point = ChartPoint::Angle(angle);
        let position = positions
            .get(point)
            .ok_or_else(|| invalid_chart("positions", "angle position is missing"))?;
        if position.longitude() != longitude
            || position.latitude().degrees() != 0.0
            || position.origin() != PositionOrigin::Derived
            || position.distance_au().is_some()
            || position.longitude_speed_deg_per_day().is_some()
            || position.motion().is_some()
        {
            return Err(invalid_chart(
                "positions",
                "angle position does not match angles or invariants",
            ));
        }
    }
    for lot in [
        LotKind::Fortune,
        LotKind::Spirit,
        LotKind::Eros,
        LotKind::Victory,
        LotKind::Necessity,
        LotKind::Courage,
        LotKind::Nemesis,
    ] {
        let point = ChartPoint::Lot(lot);
        let position = positions
            .get(point)
            .ok_or_else(|| invalid_chart("positions", "lot position is missing"))?;
        if position.latitude().degrees() != 0.0
            || position.origin() != PositionOrigin::Derived
            || position.distance_au().is_some()
            || position.longitude_speed_deg_per_day().is_some()
            || position.motion().is_some()
        {
            return Err(invalid_chart(
                "positions",
                "lot position violates invariants",
            ));
        }
    }
    Ok(())
}

#[cfg(feature = "serde")]
impl TryFrom<NatalChartRaw> for NatalChart {
    type Error = Error;

    fn try_from(raw: NatalChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != CHART_SCHEMA_VERSION {
            return Err(invalid_chart("natal_chart", "unsupported schema_version"));
        }
        if raw.aspects.len() > MAX_CHART_ASPECTS {
            return Err(invalid_chart("aspects", "too many aspects"));
        }
        if raw.warnings.len() > MAX_CHART_WARNINGS {
            return Err(invalid_chart("warnings", "too many warnings"));
        }
        let NatalChartRaw {
            schema_version: _,
            options,
            birth,
            ayanamsha,
            zodiac_offset_degrees,
            angles,
            positions,
            houses,
            aspects,
            warnings,
            provenance,
        } = raw;
        let ayanamsha = ayanamsha.0;
        let mut zodiac_offset = zodiac_offset_degrees;
        match options.get_zodiac() {
            Zodiac::Tropical => {
                if ayanamsha.is_some() {
                    return Err(invalid_chart(
                        "ayanamsha",
                        "tropical chart must not have ayanamsha",
                    ));
                }
                if zodiac_offset.is_some() {
                    return Err(invalid_chart(
                        "zodiac_offset_degrees",
                        "tropical chart must not have zodiac offset",
                    ));
                }
            }
            Zodiac::Sidereal(model) => {
                let Some(value) = ayanamsha else {
                    return Err(invalid_chart(
                        "ayanamsha",
                        "sidereal chart requires ayanamsha",
                    ));
                };
                if value.model() != model {
                    return Err(invalid_chart(
                        "ayanamsha",
                        "ayanamsha model does not match zodiac",
                    ));
                }
                let expected = ayanamsha_value(model, birth.moment().tt())?;
                if value.model() != expected.model()
                    || (value.degrees() - expected.degrees()).abs() > 1e-9
                {
                    return Err(invalid_chart(
                        "ayanamsha",
                        "ayanamsha value does not match model and moment",
                    ));
                }
                match &zodiac_offset {
                    Some(offset) => {
                        if (offset.degrees() - value.degrees()).abs() > 1e-9 {
                            return Err(invalid_chart(
                                "zodiac_offset_degrees",
                                "sidereal chart offset does not match ayanamsha",
                            ));
                        }
                    }
                    None => {
                        zodiac_offset = Some(EclipticLongitude::from_degrees(value.degrees())?);
                    }
                }
            }
            Zodiac::Draconic(_) => {
                if ayanamsha.is_some() {
                    return Err(invalid_chart(
                        "ayanamsha",
                        "draconic chart must not have ayanamsha",
                    ));
                }
                // Согласованность проекции с узлом без эфемериды не
                // пересчитывается: проверяются структурные инварианты
                // (позиции/дома/углы/аспекты) и наличие нормализованного
                // сдвига зодиака.
                if zodiac_offset.is_none() {
                    return Err(invalid_chart(
                        "zodiac_offset_degrees",
                        "draconic chart requires zodiac offset",
                    ));
                }
            }
            _ => return Err(invalid_chart("zodiac", "unsupported zodiac")),
        }
        let requested = options.get_house_system();
        let actual = houses.system();
        let fallback_used = actual != requested;
        if fallback_used {
            let allowed = matches!(
                (options.get_house_fallback(), actual),
                (HouseFallback::Porphyry, HouseSystem::Porphyry)
                    | (HouseFallback::WholeSign, HouseSystem::WholeSign)
            );
            if !allowed {
                return Err(invalid_chart(
                    "houses",
                    "house system does not match options or allowed fallback",
                ));
            }
        }
        let expected_selena = if options.get_points().contains(EphemerisPoint::Selena) {
            let derived = selena_position(birth.moment(), &options.get_selena_convention())?;
            let offset_deg = zodiac_offset.map_or(0.0, |offset| offset.degrees());
            Some(project_longitude(derived.longitude(), offset_deg)?)
        } else {
            None
        };
        validate_chart_positions(&positions, &options, &angles, &houses, expected_selena)?;
        let expected_aspects = compute_aspects(&positions, options.aspects_options())?;
        let aspects_match = expected_aspects.len() == aspects.len()
            && expected_aspects
                .iter()
                .zip(aspects.iter())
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
            return Err(invalid_chart(
                "aspects",
                "aspects do not match positions and options",
            ));
        }
        let moment_warnings = birth.moment().warnings();
        if !warnings.starts_with(moment_warnings) {
            return Err(invalid_chart(
                "warnings",
                "chart warnings must start with moment warnings",
            ));
        }
        let remaining = &warnings[moment_warnings.len()..];
        if fallback_used {
            if remaining.len() != 1 {
                return Err(invalid_chart(
                    "warnings",
                    "house fallback warning is required",
                ));
            }
            match &remaining[0] {
                Warning::HouseFallback {
                    requested: warning_requested,
                    used: warning_used,
                    ..
                } if *warning_requested == requested && *warning_used == actual => {}
                _ => {
                    return Err(invalid_chart(
                        "warnings",
                        "house fallback warning does not match houses",
                    ));
                }
            }
        } else if !remaining.is_empty() {
            return Err(invalid_chart("warnings", "unexpected warnings in chart"));
        }
        Ok(NatalChart {
            options,
            birth,
            ayanamsha,
            zodiac_offset,
            angles,
            positions,
            houses,
            aspects,
            warnings,
            provenance,
        })
    }
}

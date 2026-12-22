//! Общие внутренние операции прогнозного слоя: проекция зодиака,
//! нормализация углов, расчёт позиций точек и аспектов.

use genitura_astro::{
    DerivedPosition, apparent_position, apparent_positions, lilith_position, node_position,
    selena_position,
};
use genitura_chart::{NatalChart, ayanamsha_value, zodiac_offset_degrees};
use genitura_core::{
    Aspect, AspectKind, AspectOptions, AyanamshaValue, Body, ChartPoint, EclipticLatitude,
    EclipticLongitude, EphemerisPoint, Error, InputError, LilithKind, Motion, Node, Observer,
    PointSet, PositionFrame, PositionOrigin, SelenaConvention, Zodiac,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

/// Полный оборот в градусах.
pub(crate) const FULL_TURN_DEG: f64 = 360.0;
/// Половина оборота в градусах.
pub(crate) const HALF_TURN_DEG: f64 = 180.0;
/// Допуск включения аспекта на границе орбиса (как в `NatalChart`).
pub(crate) const ASPECT_ORB_EPSILON: f64 = 1e-12;

/// Тела в каноническом порядке перечисления [`Body`].
pub(crate) const BODIES_IN_ORDER: [Body; 10] = [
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

/// Виды Лилит в каноническом порядке перечисления [`LilithKind`].
pub(crate) const LILITH_KINDS_IN_ORDER: [LilithKind; 2] = [LilithKind::Mean, LilithKind::True];

/// Узлы в каноническом порядке перечисления [`Node`].
pub(crate) const NODES_IN_ORDER: [Node; 4] = [
    Node::MeanNorth,
    Node::MeanSouth,
    Node::TrueNorth,
    Node::TrueSouth,
];

/// Аспекты (мажорные, минорные и гармонические) в каноническом порядке
/// перечисления [`AspectKind`].
pub(crate) const ASPECT_KINDS_IN_ORDER: [AspectKind; 20] = [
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

/// Позиция прогнозной точки в выбранном зодиаке.
///
/// Используется транзитной, прогрессированной и дирекционной картами.
/// Поля приватны; все числовые значения конечны, долгота нормализована в
/// `[0, 360)`, расстояние (если задано) неотрицательно.
///
/// `Debug` печатает только точку и долготу/широту; результат карты может
/// рассматриваться как персональные данные при логировании.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "PredictivePositionRaw", into = "PredictivePositionRaw")
)]
pub struct PredictivePosition {
    point: ChartPoint,
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: Option<f64>,
    longitude_speed_deg_per_day: Option<f64>,
    motion: Option<Motion>,
    origin: PositionOrigin,
}

impl PredictivePosition {
    pub(crate) fn new(
        point: ChartPoint,
        longitude: EclipticLongitude,
        latitude: EclipticLatitude,
        distance_au: Option<f64>,
        longitude_speed_deg_per_day: Option<f64>,
        motion: Option<Motion>,
        origin: PositionOrigin,
    ) -> Result<Self, Error> {
        let distance_au = match distance_au {
            Some(distance) => {
                if !distance.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "predictive_position.distance_au",
                    }));
                }
                if distance < 0.0 {
                    return Err(Error::Input(InputError::OutOfRange {
                        field: "predictive_position.distance_au",
                    }));
                }
                Some(clear_negative_zero(distance))
            }
            None => None,
        };
        let longitude_speed_deg_per_day = match longitude_speed_deg_per_day {
            Some(speed) => {
                if !speed.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "predictive_position.longitude_speed_deg_per_day",
                    }));
                }
                Some(clear_negative_zero(speed))
            }
            None => None,
        };
        Ok(Self {
            point,
            longitude,
            latitude,
            distance_au,
            longitude_speed_deg_per_day,
            motion,
            origin,
        })
    }

    /// Точка карты.
    pub fn point(&self) -> ChartPoint {
        self.point
    }

    /// Долгота в выбранном зодиаке.
    pub fn longitude(&self) -> EclipticLongitude {
        self.longitude
    }

    /// Эклиптическая широта.
    pub fn latitude(&self) -> EclipticLatitude {
        self.latitude
    }

    /// Расстояние в астрономических единицах, если применимо.
    pub fn distance_au(&self) -> Option<f64> {
        self.distance_au
    }

    /// Скорость изменения долготы в градусах в сутки, если применимо.
    pub fn longitude_speed_deg_per_day(&self) -> Option<f64> {
        self.longitude_speed_deg_per_day
    }

    /// Направление движения по долготе, если применимо.
    pub fn motion(&self) -> Option<Motion> {
        self.motion
    }

    /// Происхождение позиции.
    pub fn origin(&self) -> PositionOrigin {
        self.origin
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PredictivePositionRaw {
    point: ChartPoint,
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: genitura_core::serde_helpers::RequiredOption<f64>,
    longitude_speed_deg_per_day: genitura_core::serde_helpers::RequiredOption<f64>,
    motion: genitura_core::serde_helpers::RequiredOption<Motion>,
    origin: PositionOrigin,
}

#[cfg(feature = "serde")]
impl From<PredictivePosition> for PredictivePositionRaw {
    fn from(position: PredictivePosition) -> Self {
        Self {
            point: position.point,
            longitude: position.longitude,
            latitude: position.latitude,
            distance_au: genitura_core::serde_helpers::RequiredOption(position.distance_au),
            longitude_speed_deg_per_day: genitura_core::serde_helpers::RequiredOption(
                position.longitude_speed_deg_per_day,
            ),
            motion: genitura_core::serde_helpers::RequiredOption(position.motion),
            origin: position.origin,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<PredictivePositionRaw> for PredictivePosition {
    type Error = Error;

    fn try_from(raw: PredictivePositionRaw) -> Result<Self, Self::Error> {
        PredictivePosition::new(
            raw.point,
            raw.longitude,
            raw.latitude,
            raw.distance_au.0,
            raw.longitude_speed_deg_per_day.0,
            raw.motion.0,
            raw.origin,
        )
    }
}

fn clear_negative_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Проверка канонического списка прогнозных позиций для карты в `frame`.
#[cfg(feature = "serde")]
pub(crate) fn validate_predictive_positions_serde(
    positions: &[PredictivePosition],
    frame: PositionFrame,
) -> Result<(), Error> {
    const MAX_PREDICTIVE_POSITIONS: usize = 17;
    if positions.len() > MAX_PREDICTIVE_POSITIONS {
        return Err(Error::Input(InputError::InvalidValue {
            field: "predictive_positions",
            message: "too many positions",
        }));
    }
    let expected_origin = match frame {
        PositionFrame::ApparentGeocentric => PositionOrigin::ApparentGeocentric,
        PositionFrame::ApparentTopocentric => PositionOrigin::ApparentTopocentric,
        _ => {
            return Err(Error::Input(InputError::InvalidValue {
                field: "position_frame",
                message: "unsupported position frame",
            }));
        }
    };
    for pair in positions.windows(2) {
        if pair[0].point() >= pair[1].point() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "predictive_positions",
                message: "positions must be in canonical order without duplicates",
            }));
        }
    }
    for position in positions {
        match position.point() {
            ChartPoint::Body(_) => {
                if position.origin() != expected_origin
                    || position.distance_au().is_none()
                    || position.longitude_speed_deg_per_day().is_none()
                    || position.motion().is_none()
                {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "predictive_positions",
                        message: "body position does not match frame or is incomplete",
                    }));
                }
            }
            ChartPoint::Node(_) | ChartPoint::Lilith(_) | ChartPoint::Selena => {
                if position.origin() != PositionOrigin::Derived || position.distance_au().is_some()
                {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "predictive_positions",
                        message: "derived position has invalid origin or distance",
                    }));
                }
            }
            _ => {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "predictive_positions",
                    message: "unsupported predictive chart point",
                }));
            }
        }
    }
    Ok(())
}

/// Нормализует угол в `[0, 360)`; `-0.0` устраняется.
pub(crate) fn normalize_degrees_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(FULL_TURN_DEG);
    if remainder.is_finite() && remainder > 0.0 && remainder < FULL_TURN_DEG {
        remainder
    } else {
        0.0
    }
}

/// Приводит знаковую разность углов к `(-180, 180]` градусов.
pub(crate) fn wrap_degrees_180(degrees: f64) -> f64 {
    let normalized = normalize_degrees_360(degrees);
    if normalized > HALF_TURN_DEG {
        normalized - FULL_TURN_DEG
    } else {
        normalized
    }
}

/// Кратчайшая дуга между двумя долготами в `[0, 180]`.
pub(crate) fn separation_degrees(first: EclipticLongitude, second: EclipticLongitude) -> f64 {
    let difference = (first.degrees() - second.degrees()).abs();
    difference
        .min(FULL_TURN_DEG - difference)
        .clamp(0.0, HALF_TURN_DEG)
}

/// Проекция зодиака на заданный момент: значение айанамши (`Some` только для
/// сидерического зодиака) и сдвиг долгот в градусах `[0, 360)`.
///
/// Для сидерического — истинная айанамша момента; для драконического —
/// долгота Северного лунного узла на момент (среднего или истинного по
/// [`Zodiac::Draconic`]); для тропического — `0`.
pub(crate) fn zodiac_projection(
    ephemeris: &dyn Ephemeris,
    zodiac: Zodiac,
    moment: &Moment,
) -> Result<(Option<AyanamshaValue>, f64), Error> {
    match zodiac {
        Zodiac::Sidereal(model) => {
            let value = ayanamsha_value(model, moment.tt())?;
            Ok((Some(value), value.degrees()))
        }
        _ => Ok((None, zodiac_offset_degrees(ephemeris, moment, zodiac)?)),
    }
}

/// Проверка согласованности `ayanamsha` с зодиаком при десериализации без
/// эфемериды.
///
/// Для тропического и драконического зодиака `ayanamsha` должен быть `None`
/// (драконический сдвиг по узлу без эфемериды не пересчитывается); для
/// сидерического — совпадать с моделью и значением на момент карты.
#[cfg(feature = "serde")]
pub(crate) fn ayanamsha_matches_zodiac_serde(
    zodiac: Zodiac,
    moment: &Moment,
    ayanamsha: Option<AyanamshaValue>,
) -> Result<bool, Error> {
    match zodiac {
        Zodiac::Tropical | Zodiac::Draconic(_) => Ok(ayanamsha.is_none()),
        Zodiac::Sidereal(model) => {
            let Some(actual) = ayanamsha else {
                return Ok(false);
            };
            if actual.model() != model {
                return Ok(false);
            }
            let expected = ayanamsha_value(model, moment.tt())?;
            Ok(actual.model() == expected.model()
                && (actual.degrees() - expected.degrees()).abs() <= 1e-9)
        }
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "zodiac",
            message: "unsupported zodiac",
        })),
    }
}

/// Проецирует тропическую долготу в выбранный зодиак вычитанием сдвига
/// зодиака (айанамши или долготы Северного узла).
pub(crate) fn project_longitude(
    tropical: EclipticLongitude,
    offset_deg: f64,
) -> Result<EclipticLongitude, Error> {
    let degrees = tropical.degrees() - offset_deg;
    if !degrees.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "ecliptic_longitude",
        }));
    }
    EclipticLongitude::from_degrees(degrees)
}

/// Эффективные наблюдатель и origin для [`PositionFrame`].
///
/// Для [`PositionFrame::ApparentTopocentric`] при отсутствии явного
/// наблюдателя используется наблюдатель натальной карты.
pub(crate) fn frame_settings<'a>(
    frame: PositionFrame,
    explicit_observer: Option<&'a Observer>,
    natal_observer: &'a Observer,
) -> Result<(Option<&'a Observer>, PositionOrigin), Error> {
    match frame {
        PositionFrame::ApparentGeocentric => Ok((None, PositionOrigin::ApparentGeocentric)),
        PositionFrame::ApparentTopocentric => Ok((
            Some(explicit_observer.unwrap_or(natal_observer)),
            PositionOrigin::ApparentTopocentric,
        )),
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "position_frame",
            message: "unsupported position frame",
        })),
    }
}

fn position_from_derived(
    point: ChartPoint,
    derived: DerivedPosition,
    ayanamsha_deg: f64,
) -> Result<PredictivePosition, Error> {
    let longitude = project_longitude(derived.longitude(), ayanamsha_deg)?;
    PredictivePosition::new(
        point,
        longitude,
        derived.latitude(),
        None,
        derived.longitude_speed_deg_per_day(),
        derived.motion(),
        PositionOrigin::Derived,
    )
}

/// Рассчитывает позиции выбранных точек на момент в выбранном зодиаке.
///
/// Тела считаются пакетно через
/// [`apparent_positions`](genitura_astro::apparent_positions); узлы — через
/// [`node_position`](genitura_astro::node_position), Лилит выбранного вида
/// (`Mean`/`True`) — через
/// [`lilith_position`](genitura_astro::lilith_position). Порядок результата —
/// канонический порядок [`ChartPoint`].
pub(crate) fn compute_predictive_positions(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    points: PointSet,
    frame_observer: Option<&Observer>,
    frame_origin: PositionOrigin,
    ayanamsha_deg: f64,
    selena_convention: SelenaConvention,
) -> Result<Vec<PredictivePosition>, Error> {
    let mut positions = Vec::new();

    let bodies: Vec<Body> = BODIES_IN_ORDER
        .iter()
        .copied()
        .filter(|body| points.contains(EphemerisPoint::Body(*body)))
        .collect();
    if !bodies.is_empty() {
        let apparent = apparent_positions(
            ephemeris,
            std::slice::from_ref(moment),
            &bodies,
            frame_observer,
        )?;
        for (body, position) in bodies.into_iter().zip(apparent) {
            let longitude = project_longitude(position.longitude(), ayanamsha_deg)?;
            positions.push(PredictivePosition::new(
                ChartPoint::Body(body),
                longitude,
                position.latitude(),
                Some(position.distance_au()),
                Some(position.longitude_speed_deg_per_day()),
                Some(position.motion()),
                frame_origin,
            )?);
        }
    }

    for node in NODES_IN_ORDER {
        if !points.contains(EphemerisPoint::Node(node)) {
            continue;
        }
        let derived = node_position(ephemeris, moment, node)?;
        positions.push(position_from_derived(
            ChartPoint::Node(node),
            derived,
            ayanamsha_deg,
        )?);
    }

    for kind in LILITH_KINDS_IN_ORDER {
        if !points.contains(EphemerisPoint::Lilith(kind)) {
            continue;
        }
        let derived = lilith_position(ephemeris, moment, kind)?;
        positions.push(position_from_derived(
            ChartPoint::Lilith(kind),
            derived,
            ayanamsha_deg,
        )?);
    }

    if points.contains(EphemerisPoint::Selena) {
        let derived = selena_position(moment, &selena_convention)?;
        positions.push(position_from_derived(
            ChartPoint::Selena,
            derived,
            ayanamsha_deg,
        )?);
    }

    Ok(positions)
}

/// Правила участия точки в аспектах (как в `NatalChart`).
pub(crate) fn point_included_in_aspects(point: ChartPoint, options: &AspectOptions) -> bool {
    match point {
        ChartPoint::Body(_) => true,
        ChartPoint::Lilith(_) | ChartPoint::Selena => true,
        ChartPoint::Node(_) => options.includes_nodes(),
        ChartPoint::Lot(_) => options.includes_lots(),
        ChartPoint::Angle(_) => options.includes_angles(),
        _ => false,
    }
}

/// Канонический порядок видов аспектов.
pub(crate) const fn aspect_kind_order(kind: AspectKind) -> u8 {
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

/// Считает аспекты между точками по правилам участия `NatalChart`.
///
/// Возвращает детерминированно отсортированный список: по `(first, second)`
/// в каноническом порядке [`ChartPoint`], затем по порядку [`AspectKind`].
pub(crate) fn compute_point_aspects(
    entries: &[(ChartPoint, EclipticLongitude)],
    options: &AspectOptions,
) -> Result<Vec<Aspect>, Error> {
    let participants: Vec<(ChartPoint, EclipticLongitude)> = entries
        .iter()
        .copied()
        .filter(|(point, _)| point_included_in_aspects(*point, options))
        .collect();
    let mut aspects = Vec::new();

    for (index, (first_point, first_longitude)) in participants.iter().enumerate() {
        for (second_point, second_longitude) in participants.iter().skip(index + 1) {
            let separation = separation_degrees(*first_longitude, *second_longitude);
            for kind in ASPECT_KINDS_IN_ORDER {
                let Some(orb) = options.orb_degrees(kind) else {
                    continue;
                };
                let exact = kind.exact_degrees();
                if (separation - exact).abs() <= orb + ASPECT_ORB_EPSILON {
                    aspects.push(Aspect::new(*first_point, *second_point, kind, separation)?);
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

/// Долгота натального тела в зодиаке натальной карты.
///
/// Берётся из `NatalChart::position`; если тело отсутствует в позициях
/// карты (например, исключено `PointSet`), положение пересчитывается на
/// натальный момент в системе позиций и зодиаке карты.
pub(crate) fn natal_body_longitude(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    body: Body,
) -> Result<EclipticLongitude, Error> {
    if let Some(position) = natal.position(ChartPoint::Body(body)) {
        return Ok(position.longitude());
    }
    let zodiac = natal.zodiac();
    let (_, offset_deg) = zodiac_projection(ephemeris, zodiac, natal.moment())?;
    let frame = natal.options().get_frame();
    let (frame_observer, _) = frame_settings(frame, None, natal.birth().observer())?;
    let apparent = apparent_position(ephemeris, natal.moment(), frame_observer, body)?;
    project_longitude(apparent.longitude(), offset_deg)
}

/// Видимая геоцентрическая тропическая долгота натального тела.
///
/// Для геоцентрической натальной карты восстанавливается из сохранённой
/// позиции и сдвига зодиака натального момента
/// ([`NatalChart::zodiac_offset_degrees`]: айанамша для сидерической карты,
/// долгота Северного узла для драконической, `0` для тропической). Для
/// топоцентрической карты (где сохранённая долгота топоцентрическая) либо при
/// отсутствии тела в позициях положение пересчитывается геоцентрически через
/// [`apparent_position`](genitura_astro::apparent_position).
pub(crate) fn natal_tropical_geocentric_longitude(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    body: Body,
) -> Result<EclipticLongitude, Error> {
    if matches!(
        natal.options().get_frame(),
        PositionFrame::ApparentGeocentric
    ) {
        if let Some(position) = natal.position(ChartPoint::Body(body)) {
            let offset_deg = natal.zodiac_offset_degrees().unwrap_or(0.0);
            let degrees = position.longitude().degrees() + offset_deg;
            if !degrees.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "ecliptic_longitude",
                }));
            }
            return EclipticLongitude::from_degrees(degrees);
        }
    }
    let apparent = apparent_position(ephemeris, natal.moment(), None, body)?;
    Ok(apparent.longitude())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(body: Body, degrees: f64) -> (ChartPoint, EclipticLongitude) {
        (
            ChartPoint::Body(body),
            EclipticLongitude::from_degrees(degrees).expect("longitude"),
        )
    }

    #[test]
    fn harmonic_aspects_are_detected_with_complete_and_harmonics_profiles() {
        let entries = [
            entry(Body::Sun, 0.0),
            entry(Body::Moon, 360.0 / 7.0),
            entry(Body::Mars, 40.0),
        ];

        let complete =
            compute_point_aspects(&entries, &AspectOptions::complete()).expect("complete aspects");
        let have_pair_kind = |first: Body, second: Body, kind: AspectKind| {
            complete.iter().any(|aspect| {
                (aspect.first() == ChartPoint::Body(first)
                    && aspect.second() == ChartPoint::Body(second)
                    || aspect.first() == ChartPoint::Body(second)
                        && aspect.second() == ChartPoint::Body(first))
                    && aspect.kind() == kind
            })
        };
        assert!(have_pair_kind(Body::Moon, Body::Sun, AspectKind::Septile));
        assert!(have_pair_kind(Body::Mars, Body::Sun, AspectKind::Novile));

        let harmonics =
            compute_point_aspects(&entries, &AspectOptions::harmonics()).expect("harmonic aspects");
        assert!(!harmonics.is_empty());
        for aspect in &harmonics {
            assert!(matches!(
                aspect.kind(),
                AspectKind::Septile | AspectKind::Novile
            ));
        }
        assert!(
            harmonics
                .iter()
                .any(|aspect| aspect.kind() == AspectKind::Septile)
        );
        assert!(
            harmonics
                .iter()
                .any(|aspect| aspect.kind() == AspectKind::Novile)
        );

        let all = compute_point_aspects(&entries, &AspectOptions::all()).expect("all aspects");
        assert!(
            all.iter()
                .all(|aspect| !matches!(aspect.kind(), AspectKind::Septile | AspectKind::Novile))
        );
    }

    #[test]
    fn extended_harmonics_detected_with_full_and_extended_profiles() {
        let sun = entry(Body::Sun, 0.0);
        let cases = [
            (Body::Moon, AspectKind::Semiseptile, 360.0 / 14.0),
            (Body::Mercury, AspectKind::Decile, 36.0),
            (Body::Venus, AspectKind::Tredecile, 108.0),
            (Body::Mars, AspectKind::Quindecile, 24.0),
            (Body::Jupiter, AspectKind::Vigintile, 18.0),
            (Body::Saturn, AspectKind::Binovile, 80.0),
            (Body::Uranus, AspectKind::Triseptile, 3.0 * 360.0 / 7.0),
        ];
        let full_options = AspectOptions::full();
        let extended_options = AspectOptions::extended_harmonics();
        let complete_options = AspectOptions::complete();
        for (body, kind, degrees) in cases {
            assert_eq!(kind.exact_degrees(), degrees, "{kind:?}");
            let entries = [sun, entry(body, degrees)];
            let full = compute_point_aspects(&entries, &full_options).expect("full aspects");
            let expected = full
                .iter()
                .find(|aspect| aspect.kind() == kind)
                .unwrap_or_else(|| panic!("full profile must detect {kind:?}"));
            assert_eq!(expected.separation_degrees(), degrees);
            assert!(expected.orb_degrees() <= 1e-12);
            assert_eq!(full_options.orb_degrees(kind), Some(kind_orb(kind)));

            let extended = compute_point_aspects(&entries, &extended_options)
                .expect("extended harmonic aspects");
            assert!(
                extended.iter().any(|aspect| aspect.kind() == kind),
                "extended_harmonics must detect {kind:?}"
            );
            for aspect in &extended {
                assert!(
                    matches!(
                        aspect.kind(),
                        AspectKind::Semiseptile
                            | AspectKind::Decile
                            | AspectKind::Tredecile
                            | AspectKind::Quindecile
                            | AspectKind::Vigintile
                            | AspectKind::Binovile
                            | AspectKind::Triseptile
                    ),
                    "unexpected kind in extended harmonics: {:?}",
                    aspect.kind()
                );
            }
            let complete =
                compute_point_aspects(&entries, &complete_options).expect("complete aspects");
            assert!(
                complete.iter().all(|aspect| aspect.kind() != kind),
                "complete profile must not include {kind:?}"
            );
        }
    }

    fn kind_orb(kind: AspectKind) -> f64 {
        match kind {
            AspectKind::Semiseptile => 1.0,
            AspectKind::Decile => 1.5,
            AspectKind::Tredecile => 1.5,
            AspectKind::Quindecile => 1.5,
            AspectKind::Vigintile => 1.0,
            AspectKind::Binovile => 1.5,
            AspectKind::Triseptile => 1.0,
            _ => f64::NAN,
        }
    }
}

//! Позиции точек карты и их канонически упорядоченный набор.

#[cfg(feature = "serde")]
use std::fmt;

use crate::error::{Error, InputError};
use crate::houses::HouseNumber;
use crate::points::{ChartPoint, Motion};
use crate::units::{EclipticLatitude, EclipticLongitude};

/// Происхождение позиции точки.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PositionOrigin {
    /// Видимая геоцентрическая позиция.
    ApparentGeocentric,
    /// Видимая топоцентрическая позиция.
    ApparentTopocentric,
    /// Производная/фиктивная точка (узел, Лилит, Селена, угол, жребий).
    Derived,
}

/// Положение точки карты в выбранном зодиаке.
///
/// Содержит результат карты и может рассматриваться как персональные данные
/// при логировании/сериализации.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "PointPositionRaw", into = "PointPositionRaw")
)]
pub struct PointPosition {
    point: ChartPoint,
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: Option<f64>,
    longitude_speed_deg_per_day: Option<f64>,
    motion: Option<Motion>,
    house: HouseNumber,
    origin: PositionOrigin,
}

impl PointPosition {
    /// Создаёт позицию без расстояния, скорости и направления движения.
    pub fn new(
        point: ChartPoint,
        longitude: EclipticLongitude,
        latitude: EclipticLatitude,
        house: HouseNumber,
        origin: PositionOrigin,
    ) -> Self {
        Self {
            point,
            longitude,
            latitude,
            distance_au: None,
            longitude_speed_deg_per_day: None,
            motion: None,
            house,
            origin,
        }
    }

    /// Задаёт расстояние в AU; значение, если задано, должно быть конечным и `>= 0`.
    pub fn with_distance_au(mut self, distance_au: Option<f64>) -> Result<Self, Error> {
        if let Some(distance) = distance_au {
            if !distance.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "point_position.distance_au",
                }));
            }
            if distance < 0.0 {
                return Err(Error::Input(InputError::OutOfRange {
                    field: "point_position.distance_au",
                }));
            }
        }
        self.distance_au = distance_au.map(|distance| if distance == 0.0 { 0.0 } else { distance });
        Ok(self)
    }

    /// Задаёт скорость изменения долготы; значение, если задано, должно быть конечным.
    pub fn with_longitude_speed_deg_per_day(
        mut self,
        speed_deg_per_day: Option<f64>,
    ) -> Result<Self, Error> {
        if let Some(speed) = speed_deg_per_day {
            if !speed.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "point_position.longitude_speed_deg_per_day",
                }));
            }
        }
        self.longitude_speed_deg_per_day =
            speed_deg_per_day.map(|speed| if speed == 0.0 { 0.0 } else { speed });
        Ok(self)
    }

    /// Задаёт направление движения по долготе.
    pub fn with_motion(mut self, motion: Option<Motion>) -> Self {
        self.motion = motion;
        self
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

    /// Номер дома по полуоткрытому правилу.
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Происхождение позиции.
    pub fn origin(&self) -> PositionOrigin {
        self.origin
    }
}

/// Позиции точек в каноническом порядке перечисления [`ChartPoint`].
///
/// Содержит результат карты и может рассматриваться как персональные данные
/// при логировании/сериализации.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Positions(Vec<PointPosition>);

impl Positions {
    /// Создаёт набор позиций, сортируя по каноническому порядку точек.
    ///
    /// Повторяющиеся точки отклоняются; число позиций ограничено числом
    /// известных точек [`ChartPoint`].
    pub fn new(mut positions: Vec<PointPosition>) -> Result<Self, Error> {
        positions.sort_by_key(|position| position.point);
        if positions
            .windows(2)
            .any(|pair| pair[0].point == pair[1].point)
        {
            return Err(Error::Input(InputError::InvalidValue {
                field: "positions",
                message: "duplicate chart point",
            }));
        }
        Ok(Self(positions))
    }

    /// Возвращает позицию указанной точки.
    pub fn get(&self, point: ChartPoint) -> Option<&PointPosition> {
        self.0
            .binary_search_by_key(&point, |position| position.point)
            .ok()
            .map(|index| &self.0[index])
    }

    /// Итерирует позиции в каноническом порядке.
    pub fn iter(&self) -> impl Iterator<Item = &PointPosition> {
        self.0.iter()
    }

    /// Количество позиций.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Пуст ли набор позиций.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PointPositionRaw {
    point: ChartPoint,
    longitude: EclipticLongitude,
    latitude: EclipticLatitude,
    distance_au: crate::serde_helpers::RequiredOption<f64>,
    longitude_speed_deg_per_day: crate::serde_helpers::RequiredOption<f64>,
    motion: crate::serde_helpers::RequiredOption<Motion>,
    house: HouseNumber,
    origin: PositionOrigin,
}

#[cfg(feature = "serde")]
impl From<PointPosition> for PointPositionRaw {
    fn from(position: PointPosition) -> Self {
        Self {
            point: position.point,
            longitude: position.longitude,
            latitude: position.latitude,
            distance_au: crate::serde_helpers::RequiredOption(position.distance_au),
            longitude_speed_deg_per_day: crate::serde_helpers::RequiredOption(
                position.longitude_speed_deg_per_day,
            ),
            motion: crate::serde_helpers::RequiredOption(position.motion),
            house: position.house,
            origin: position.origin,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<PointPositionRaw> for PointPosition {
    type Error = Error;

    fn try_from(raw: PointPositionRaw) -> Result<Self, Self::Error> {
        let position = PointPosition::new(
            raw.point,
            raw.longitude,
            raw.latitude,
            raw.house,
            raw.origin,
        )
        .with_distance_au(raw.distance_au.0)?
        .with_longitude_speed_deg_per_day(raw.longitude_speed_deg_per_day.0)?
        .with_motion(raw.motion.0);
        Ok(position)
    }
}

/// 10 тел + 4 узла + 2 Лилит + Селена + 6 углов + 7 жребиев.
#[cfg(feature = "serde")]
const MAX_POSITIONS: usize = 30;

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Positions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PositionsVisitor;

        impl<'de> serde::de::Visitor<'de> for PositionsVisitor {
            type Value = Positions;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a canonically ordered sequence of unique point positions")
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                let capacity = seq.size_hint().unwrap_or(0).min(MAX_POSITIONS);
                let mut positions = Vec::with_capacity(capacity);
                let mut previous: Option<ChartPoint> = None;
                while let Some(position) = seq.next_element::<PointPosition>()? {
                    if positions.len() >= MAX_POSITIONS {
                        return Err(serde::de::Error::custom("too many positions"));
                    }
                    let point = position.point();
                    if let Some(previous) = previous {
                        if point <= previous {
                            return Err(serde::de::Error::custom(
                                "positions must be canonically ordered without duplicates",
                            ));
                        }
                    }
                    previous = Some(point);
                    positions.push(position);
                }
                Positions::new(positions).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_seq(PositionsVisitor)
    }
}

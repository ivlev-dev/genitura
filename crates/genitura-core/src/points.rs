//! Тела, расчётные точки, точки карты, наборы точек и режимы позиций.

use std::fmt;

/// Сырое тело, для которого эфемеридный движок даёт состояние.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Body {
    /// Солнце.
    Sun,
    /// Луна.
    Moon,
    /// Меркурий.
    Mercury,
    /// Венера.
    Venus,
    /// Марс.
    Mars,
    /// Юпитер.
    Jupiter,
    /// Сатурн.
    Saturn,
    /// Уран.
    Uranus,
    /// Нептун.
    Neptune,
    /// Плутон (только явный opt-in через внешние данные).
    Pluto,
}

impl Body {
    const COUNT: u16 = 10;
    const BODIES: [Self; 10] = [
        Self::Sun,
        Self::Moon,
        Self::Mercury,
        Self::Venus,
        Self::Mars,
        Self::Jupiter,
        Self::Saturn,
        Self::Uranus,
        Self::Neptune,
        Self::Pluto,
    ];

    fn index(self) -> u16 {
        match self {
            Self::Sun => 0,
            Self::Moon => 1,
            Self::Mercury => 2,
            Self::Venus => 3,
            Self::Mars => 4,
            Self::Jupiter => 5,
            Self::Saturn => 6,
            Self::Uranus => 7,
            Self::Neptune => 8,
            Self::Pluto => 9,
        }
    }
}

impl fmt::Display for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sun => f.write_str("Sun"),
            Self::Moon => f.write_str("Moon"),
            Self::Mercury => f.write_str("Mercury"),
            Self::Venus => f.write_str("Venus"),
            Self::Mars => f.write_str("Mars"),
            Self::Jupiter => f.write_str("Jupiter"),
            Self::Saturn => f.write_str("Saturn"),
            Self::Uranus => f.write_str("Uranus"),
            Self::Neptune => f.write_str("Neptune"),
            Self::Pluto => f.write_str("Pluto"),
        }
    }
}

/// Лунный узел (средний или истинный, северный или южный).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Node {
    /// Средний северный узел (Раху).
    MeanNorth,
    /// Средний южный узел (Кету).
    MeanSouth,
    /// Истинный северный узел.
    TrueNorth,
    /// Истинный южный узел.
    TrueSouth,
}

impl Node {
    const COUNT: u16 = 4;
    const NODES: [Self; 4] = [
        Self::MeanNorth,
        Self::MeanSouth,
        Self::TrueNorth,
        Self::TrueSouth,
    ];

    fn index(self) -> u16 {
        match self {
            Self::MeanNorth => 0,
            Self::MeanSouth => 1,
            Self::TrueNorth => 2,
            Self::TrueSouth => 3,
        }
    }
}

/// Вид Лилит.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LilithKind {
    /// Средняя Лилит (средний апогей лунной орбиты).
    Mean,
    /// Истинная/оскулирующая Лилит — апогей мгновенной оскулирующей
    /// орбиты Луны. Колеблется вокруг средней Лилит с амплитудой порядка
    /// ±30° из-за возмущений Солнцем; это свойство определения, а не
    /// ошибка.
    True,
}

impl fmt::Display for LilithKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mean => f.write_str("Mean"),
            Self::True => f.write_str("True"),
        }
    }
}

/// Угол карты.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChartAngle {
    /// Асцендент.
    Ascendant,
    /// Середина неба (MC).
    Midheaven,
    /// Десцендент.
    Descendant,
    /// Основание неба (IC).
    ImumCoeli,
    /// Вертекс.
    Vertex,
    /// Антивертекс.
    AntiVertex,
}

/// Жребий.
///
/// Семь герметических жребиев Павла Александринского (см.
/// `docs/conventions/astronomy.md` §6.5). Порядок вариантов — канонический
/// порядок [`ChartPoint::Lot`] в `Ord`/сериализуемых наборах позиций:
/// `Fortune`, `Spirit`, `Eros`, `Victory`, `Necessity`, `Courage`, `Nemesis`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LotKind {
    /// Жребий Счастья (Фортуны): днём `ASC + Moon − Sun`, ночью
    /// `ASC + Sun − Moon`.
    Fortune,
    /// Жребий Духа: днём `ASC + Sun − Moon`, ночью `ASC + Moon − Sun`.
    Spirit,
    /// Эрос: днём `ASC + Venus − Spirit`, ночью `ASC + Spirit − Venus`.
    Eros,
    /// Победа: днём `ASC + Jupiter − Spirit`, ночью `ASC + Spirit − Jupiter`.
    Victory,
    /// Необходимость: днём `ASC + Fortune − Mercury`, ночью
    /// `ASC + Mercury − Fortune`.
    Necessity,
    /// Смелость: днём `ASC + Fortune − Mars`, ночью `ASC + Mars − Fortune`.
    Courage,
    /// Немезида: днём `ASC + Fortune − Saturn`, ночью
    /// `ASC + Saturn − Fortune`.
    Nemesis,
}

/// Точка карты, доступная в `Positions` и для аспектов.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChartPoint {
    /// Сырое тело.
    Body(Body),
    /// Лунный узел.
    Node(Node),
    /// Лилит.
    Lilith(LilithKind),
    /// Селена (Белая Луна) — фиктивная точка по явной конвенции
    /// ([`crate::SelenaConvention`]), а не астрономическое тело.
    Selena,
    /// Угол карты.
    Angle(ChartAngle),
    /// Жребий.
    Lot(LotKind),
}

/// Подмножество расчётных точек: тела, узлы, Лилит и Селена.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EphemerisPoint {
    /// Сырое тело.
    Body(Body),
    /// Лунный узел.
    Node(Node),
    /// Лилит.
    Lilith(LilithKind),
    /// Селена (Белая Луна) — фиктивная точка по явной конвенции.
    Selena,
}

impl EphemerisPoint {
    const LILITH_MEAN_BIT: u32 = Body::COUNT as u32 + Node::COUNT as u32;
    const LILITH_TRUE_BIT: u32 = Self::LILITH_MEAN_BIT + 1;
    const SELENA_BIT: u32 = Self::LILITH_TRUE_BIT + 1;

    fn bit(self) -> u32 {
        let index = match self {
            Self::Body(body) => u32::from(body.index()),
            Self::Node(node) => u32::from(Body::COUNT) + u32::from(node.index()),
            Self::Lilith(LilithKind::Mean) => Self::LILITH_MEAN_BIT,
            Self::Lilith(LilithKind::True) => Self::LILITH_TRUE_BIT,
            Self::Selena => Self::SELENA_BIT,
        };
        1_u32 << index
    }
}

impl From<EphemerisPoint> for ChartPoint {
    fn from(point: EphemerisPoint) -> Self {
        match point {
            EphemerisPoint::Body(body) => Self::Body(body),
            EphemerisPoint::Node(node) => Self::Node(node),
            EphemerisPoint::Lilith(kind) => Self::Lilith(kind),
            EphemerisPoint::Selena => Self::Selena,
        }
    }
}

/// Набор расчётных точек (`EphemerisPoint`), хранимый как битовая маска
/// (`u32`; заняты 17 битов: 10 тел + 4 узла + 2 Лилит + Селена).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointSet(u32);

impl PointSet {
    /// Sun, Moon, Mercury..Neptune, все четыре узла, Mean Lilith. Без Pluto,
    /// True Lilith и Селены.
    pub fn default_chart() -> Self {
        let bodies = [
            Body::Sun,
            Body::Moon,
            Body::Mercury,
            Body::Venus,
            Body::Mars,
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
        ];
        let mut set = Self(0);
        for body in bodies {
            set = set.with(EphemerisPoint::Body(body));
        }
        for node in Node::NODES {
            set = set.with(EphemerisPoint::Node(node));
        }
        set.with(EphemerisPoint::Lilith(LilithKind::Mean))
    }

    /// Sun..Pluto (включая Pluto), без узлов, Лилит и Селены.
    ///
    /// Запрос неподдерживаемого тела — ошибка при построении карты.
    pub fn all_bodies() -> Self {
        let mut set = Self(0);
        for body in Body::BODIES {
            set = set.with(EphemerisPoint::Body(body));
        }
        set
    }

    /// Добавляет точку в набор.
    pub fn with(mut self, point: EphemerisPoint) -> Self {
        self.0 |= point.bit();
        self
    }

    /// Удаляет точку из набора.
    pub fn without(mut self, point: EphemerisPoint) -> Self {
        self.0 &= !point.bit();
        self
    }

    /// Проверяет наличие точки в наборе.
    pub fn contains(&self, point: EphemerisPoint) -> bool {
        (self.0 & point.bit()) != 0
    }
}

/// Система позиций (геоцентрическая или топоцентрическая, видимая).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PositionFrame {
    /// Видимое геоцентрическое положение.
    ApparentGeocentric,
    /// Видимое топоцентрическое положение.
    ApparentTopocentric,
}

/// Направление движения по долготе.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Motion {
    /// Прямое движение.
    Direct,
    /// Ретроградное движение.
    Retrograde,
}

#[cfg(feature = "serde")]
const ALL_EPHEMERIS_POINTS: [EphemerisPoint; 17] = [
    EphemerisPoint::Body(Body::Sun),
    EphemerisPoint::Body(Body::Moon),
    EphemerisPoint::Body(Body::Mercury),
    EphemerisPoint::Body(Body::Venus),
    EphemerisPoint::Body(Body::Mars),
    EphemerisPoint::Body(Body::Jupiter),
    EphemerisPoint::Body(Body::Saturn),
    EphemerisPoint::Body(Body::Uranus),
    EphemerisPoint::Body(Body::Neptune),
    EphemerisPoint::Body(Body::Pluto),
    EphemerisPoint::Node(Node::MeanNorth),
    EphemerisPoint::Node(Node::MeanSouth),
    EphemerisPoint::Node(Node::TrueNorth),
    EphemerisPoint::Node(Node::TrueSouth),
    EphemerisPoint::Lilith(LilithKind::Mean),
    EphemerisPoint::Lilith(LilithKind::True),
    EphemerisPoint::Selena,
];

#[cfg(feature = "serde")]
impl serde::Serialize for PointSet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(None)?;
        for point in ALL_EPHEMERIS_POINTS {
            if self.contains(point) {
                seq.serialize_element(&point)?;
            }
        }
        seq.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for PointSet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PointSetVisitor;

        impl<'de> serde::de::Visitor<'de> for PointSetVisitor {
            type Value = PointSet;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a sequence of ephemeris points")
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                let mut set = PointSet(0);
                let mut previous: Option<EphemerisPoint> = None;
                let mut count = 0usize;
                while let Some(point) = seq.next_element::<EphemerisPoint>()? {
                    count += 1;
                    if count > ALL_EPHEMERIS_POINTS.len() {
                        return Err(serde::de::Error::custom("point set has too many elements"));
                    }
                    if let Some(previous) = previous {
                        if point <= previous {
                            return Err(serde::de::Error::custom(
                                "point set must be canonically ordered without duplicates",
                            ));
                        }
                    }
                    previous = Some(point);
                    set = set.with(point);
                }
                Ok(set)
            }
        }

        deserializer.deserialize_seq(PointSetVisitor)
    }
}

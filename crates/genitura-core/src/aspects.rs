//! Мажорные аспекты и опции их расчёта.

use crate::error::{Error, InputError};
use crate::points::ChartPoint;

/// Орбис конъюнкции по умолчанию (градусы).
///
/// Временное значение из `docs/conventions/astronomy.md` §7.2; уточняется
/// по мере заморозки соглашений (Q8).
pub const DEFAULT_ORB_CONJUNCTION_DEG: f64 = 8.0;
/// Орбис секстиля по умолчанию (градусы).
pub const DEFAULT_ORB_SEXTILE_DEG: f64 = 5.0;
/// Орбис квадрата по умолчанию (градусы).
pub const DEFAULT_ORB_SQUARE_DEG: f64 = 7.0;
/// Орбис трина по умолчанию (градусы).
pub const DEFAULT_ORB_TRINE_DEG: f64 = 7.0;
/// Орбис оппозиции по умолчанию (градусы).
pub const DEFAULT_ORB_OPPOSITION_DEG: f64 = 8.0;

/// Вид мажорного аспекта.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AspectKind {
    /// Соединение, 0°.
    Conjunction,
    /// Секстиль, 60°.
    Sextile,
    /// Квадрат, 90°.
    Square,
    /// Трин, 120°.
    Trine,
    /// Оппозиция, 180°.
    Opposition,
}

impl AspectKind {
    /// Точный угол аспекта в градусах.
    pub fn exact_degrees(self) -> f64 {
        match self {
            Self::Conjunction => 0.0,
            Self::Sextile => 60.0,
            Self::Square => 90.0,
            Self::Trine => 120.0,
            Self::Opposition => 180.0,
        }
    }

    const fn slot(self) -> usize {
        match self {
            Self::Conjunction => 0,
            Self::Sextile => 1,
            Self::Square => 2,
            Self::Trine => 3,
            Self::Opposition => 4,
        }
    }
}

/// Найденный аспект между двумя точками карты.
///
/// Инварианты: пара точек упорядочена канонически и не совпадает;
/// `separation_degrees ∈ [0, 180]`; `orb_degrees = |separation − exact| >= 0`;
/// все числовые поля конечны.
#[derive(Clone, Debug, PartialEq)]
pub struct Aspect {
    first: ChartPoint,
    second: ChartPoint,
    kind: AspectKind,
    exact_degrees: f64,
    separation_degrees: f64,
    orb_degrees: f64,
}

impl Aspect {
    /// Создаёт аспект, проверяя диапазон разделения и канонический порядок пары.
    ///
    /// Если точки переданы в обратном порядке, они меняются местами.
    /// `exact_degrees` и `orb_degrees` вычисляются из вида аспекта и
    /// `separation_degrees`.
    pub fn new(
        first: ChartPoint,
        second: ChartPoint,
        kind: AspectKind,
        separation_degrees: f64,
    ) -> Result<Self, Error> {
        if first == second {
            return Err(Error::Input(InputError::InvalidValue {
                field: "aspect",
                message: "points must be distinct",
            }));
        }
        if !separation_degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "aspect_separation_degrees",
            }));
        }
        if !(0.0..=180.0).contains(&separation_degrees) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "aspect_separation_degrees",
            }));
        }
        let separation_degrees = if separation_degrees == 0.0 {
            0.0
        } else {
            separation_degrees
        };
        let (first, second) = if first <= second {
            (first, second)
        } else {
            (second, first)
        };
        let exact_degrees = kind.exact_degrees();
        let orb_degrees = (separation_degrees - exact_degrees).abs();
        Ok(Self {
            first,
            second,
            kind,
            exact_degrees,
            separation_degrees,
            orb_degrees,
        })
    }

    /// Первая точка в каноническом порядке.
    pub fn first(&self) -> ChartPoint {
        self.first
    }

    /// Вторая точка в каноническом порядке.
    pub fn second(&self) -> ChartPoint {
        self.second
    }

    /// Вид аспекта.
    pub fn kind(&self) -> AspectKind {
        self.kind
    }

    /// Точный угол аспекта в градусах.
    pub fn exact_degrees(&self) -> f64 {
        self.exact_degrees
    }

    /// Фактическое кратчайшее угловое расстояние в `[0, 180]` градусов.
    pub fn separation_degrees(&self) -> f64 {
        self.separation_degrees
    }

    /// Отклонение от точного аспекта в градусах.
    pub fn orb_degrees(&self) -> f64 {
        self.orb_degrees
    }
}

/// Опции расчёта аспектов.
#[derive(Clone, Debug, PartialEq)]
pub struct AspectOptions {
    orbs: [Option<f64>; 5],
    include_angles: bool,
    include_nodes: bool,
    include_lots: bool,
}

impl AspectOptions {
    /// Пять мажорных аспектов с орбисами по умолчанию.
    pub fn major() -> Self {
        Self {
            orbs: [
                Some(DEFAULT_ORB_CONJUNCTION_DEG),
                Some(DEFAULT_ORB_SEXTILE_DEG),
                Some(DEFAULT_ORB_SQUARE_DEG),
                Some(DEFAULT_ORB_TRINE_DEG),
                Some(DEFAULT_ORB_OPPOSITION_DEG),
            ],
            include_angles: false,
            include_nodes: false,
            include_lots: false,
        }
    }

    /// Ни одного аспекта.
    pub fn none() -> Self {
        Self {
            orbs: [None; 5],
            include_angles: false,
            include_nodes: false,
            include_lots: false,
        }
    }

    /// Включает вид аспекта с заданным орбисом в градусах и заменяет прежний орбис.
    ///
    /// Орбис должен быть конечным и лежать в `[0, 180]`.
    pub fn with_aspect(mut self, kind: AspectKind, orb_degrees: f64) -> Result<Self, Error> {
        if !orb_degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "aspect_orb_degrees",
            }));
        }
        if !(0.0..=180.0).contains(&orb_degrees) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "aspect_orb_degrees",
            }));
        }
        let orb_degrees = if orb_degrees == 0.0 { 0.0 } else { orb_degrees };
        self.orbs[kind.slot()] = Some(orb_degrees);
        Ok(self)
    }

    /// Учитывать углы карты в аспектах.
    pub fn include_angles(mut self, include: bool) -> Self {
        self.include_angles = include;
        self
    }

    /// Учитывать лунные узлы в аспектах.
    pub fn include_nodes(mut self, include: bool) -> Self {
        self.include_nodes = include;
        self
    }

    /// Учитывать жребии в аспектах.
    pub fn include_lots(mut self, include: bool) -> Self {
        self.include_lots = include;
        self
    }

    /// Орбис вида аспекта или `None`, если аспект отключён.
    pub fn orb_degrees(&self, kind: AspectKind) -> Option<f64> {
        self.orbs[kind.slot()]
    }

    /// Учитываются ли углы карты.
    pub fn includes_angles(&self) -> bool {
        self.include_angles
    }

    /// Учитываются ли лунные узлы.
    pub fn includes_nodes(&self) -> bool {
        self.include_nodes
    }

    /// Учитываются ли жребии.
    pub fn includes_lots(&self) -> bool {
        self.include_lots
    }
}

impl Default for AspectOptions {
    fn default() -> Self {
        Self::major()
    }
}

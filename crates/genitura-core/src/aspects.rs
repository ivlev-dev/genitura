//! Мажорные, минорные и гармонические аспекты и опции их расчёта.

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
/// Орбис полусекстиля по умолчанию (градусы).
pub const DEFAULT_ORB_SEMISEXTILE_DEG: f64 = 2.0;
/// Орбис полуквадрата по умолчанию (градусы).
pub const DEFAULT_ORB_SEMISQUARE_DEG: f64 = 2.0;
/// Орбис квинтиля по умолчанию (градусы).
pub const DEFAULT_ORB_QUINTILE_DEG: f64 = 1.5;
/// Орбис полутораквадрата (сесквиквадрата) по умолчанию (градусы).
pub const DEFAULT_ORB_SESQUIQUADRATE_DEG: f64 = 2.0;
/// Орбис биквинтиля по умолчанию (градусы).
pub const DEFAULT_ORB_BIQUINTILE_DEG: f64 = 1.5;
/// Орбис квинкункса по умолчанию (градусы).
pub const DEFAULT_ORB_QUINCUNX_DEG: f64 = 3.0;
/// Орбис септиля (`360/7° ≈ 51.4286°`) по умолчанию (градусы).
///
/// Соглашение проекта для гармонических аспектов (группа 7): `1.5°`;
/// в [`AspectOptions::all`] и [`AspectOptions::minor`] септиль не входит,
/// включайте [`AspectOptions::harmonics`] или [`AspectOptions::complete`].
pub const DEFAULT_ORB_SEPTILE_DEG: f64 = 1.5;
/// Орбис новиля (`40°`, группа 9) по умолчанию (градусы).
///
/// Соглашение проекта для гармонических аспектов (группа 9): `1.5°`;
/// в [`AspectOptions::all`] и [`AspectOptions::minor`] новиль не входит,
/// включайте [`AspectOptions::harmonics`] или [`AspectOptions::complete`].
pub const DEFAULT_ORB_NOVILE_DEG: f64 = 1.5;

/// Вид аспекта (мажорный, минорный или гармонический).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
    /// Полусекстиль, 30°.
    Semisextile,
    /// Полуквадрат, 45°.
    Semisquare,
    /// Квинтиль, 72°.
    Quintile,
    /// Полутораквадрат (сесквиквадрат), 135°.
    Sesquiquadrate,
    /// Биквинтиль, 144°.
    Biquintile,
    /// Квинкункс, 150°.
    Quincunx,
    /// Септиль, `360/7° ≈ 51.42857142857143°` (гармоника 7).
    Septile,
    /// Новиль (нониль), 40° (гармоника 9).
    Novile,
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
            Self::Semisextile => 30.0,
            Self::Semisquare => 45.0,
            Self::Quintile => 72.0,
            Self::Sesquiquadrate => 135.0,
            Self::Biquintile => 144.0,
            Self::Quincunx => 150.0,
            Self::Septile => 360.0 / 7.0,
            Self::Novile => 40.0,
        }
    }

    const fn slot(self) -> usize {
        match self {
            Self::Conjunction => 0,
            Self::Sextile => 1,
            Self::Square => 2,
            Self::Trine => 3,
            Self::Opposition => 4,
            Self::Semisextile => 5,
            Self::Semisquare => 6,
            Self::Quintile => 7,
            Self::Sesquiquadrate => 8,
            Self::Biquintile => 9,
            Self::Quincunx => 10,
            Self::Septile => 11,
            Self::Novile => 12,
        }
    }
}

/// Найденный аспект между двумя точками карты.
///
/// Инварианты: пара точек упорядочена канонически и не совпадает;
/// `separation_degrees ∈ [0, 180]`; `orb_degrees = |separation − exact| >= 0`;
/// все числовые поля конечны.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "AspectRaw", into = "AspectRaw"))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "AspectOptionsRaw", into = "AspectOptionsRaw")
)]
pub struct AspectOptions {
    orbs: [Option<f64>; 13],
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
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ],
            include_angles: false,
            include_nodes: false,
            include_lots: false,
        }
    }

    /// Шесть минорных аспектов с орбисами по умолчанию.
    ///
    /// Включены [`AspectKind::Semisextile`] (2°),
    /// [`AspectKind::Semisquare`] (2°), [`AspectKind::Quintile`] (1.5°),
    /// [`AspectKind::Sesquiquadrate`] (2°), [`AspectKind::Biquintile`]
    /// (1.5°) и [`AspectKind::Quincunx`] (3°). Мажорные аспекты отключены.
    pub fn minor() -> Self {
        Self {
            orbs: [
                None,
                None,
                None,
                None,
                None,
                Some(DEFAULT_ORB_SEMISEXTILE_DEG),
                Some(DEFAULT_ORB_SEMISQUARE_DEG),
                Some(DEFAULT_ORB_QUINTILE_DEG),
                Some(DEFAULT_ORB_SESQUIQUADRATE_DEG),
                Some(DEFAULT_ORB_BIQUINTILE_DEG),
                Some(DEFAULT_ORB_QUINCUNX_DEG),
                None,
                None,
            ],
            include_angles: false,
            include_nodes: false,
            include_lots: false,
        }
    }

    /// Все одиннадцать аспектов (мажорные и минорные) с орбисами по умолчанию.
    pub fn all() -> Self {
        Self {
            orbs: [
                Some(DEFAULT_ORB_CONJUNCTION_DEG),
                Some(DEFAULT_ORB_SEXTILE_DEG),
                Some(DEFAULT_ORB_SQUARE_DEG),
                Some(DEFAULT_ORB_TRINE_DEG),
                Some(DEFAULT_ORB_OPPOSITION_DEG),
                Some(DEFAULT_ORB_SEMISEXTILE_DEG),
                Some(DEFAULT_ORB_SEMISQUARE_DEG),
                Some(DEFAULT_ORB_QUINTILE_DEG),
                Some(DEFAULT_ORB_SESQUIQUADRATE_DEG),
                Some(DEFAULT_ORB_BIQUINTILE_DEG),
                Some(DEFAULT_ORB_QUINCUNX_DEG),
                None,
                None,
            ],
            include_angles: false,
            include_nodes: false,
            include_lots: false,
        }
    }

    /// Два гармонических аспекта с орбисами по умолчанию.
    ///
    /// Включены [`AspectKind::Septile`] (1.5°) и [`AspectKind::Novile`]
    /// (1.5°); мажорные и классические минорные аспекты отключены.
    pub fn harmonics() -> Self {
        Self {
            orbs: [
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(DEFAULT_ORB_SEPTILE_DEG),
                Some(DEFAULT_ORB_NOVILE_DEG),
            ],
            include_angles: false,
            include_nodes: false,
            include_lots: false,
        }
    }

    /// Все тринадцать аспектов с орбисами по умолчанию.
    ///
    /// Мажорные и классические минорные аспекты (как в
    /// [`AspectOptions::all`]) плюс [`AspectKind::Septile`] (1.5°) и
    /// [`AspectKind::Novile`] (1.5°).
    pub fn complete() -> Self {
        Self::all()
            .with_aspect(AspectKind::Septile, DEFAULT_ORB_SEPTILE_DEG)
            .expect("default septile orb is valid")
            .with_aspect(AspectKind::Novile, DEFAULT_ORB_NOVILE_DEG)
            .expect("default novile orb is valid")
    }

    /// Ни одного аспекта.
    pub fn none() -> Self {
        Self {
            orbs: [None; 13],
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

#[cfg(feature = "serde")]
const ASPECT_KINDS_IN_ORDER: [AspectKind; 13] = [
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
];

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AspectRaw {
    first: ChartPoint,
    second: ChartPoint,
    kind: AspectKind,
    exact_degrees: f64,
    separation_degrees: f64,
    orb_degrees: f64,
}

#[cfg(feature = "serde")]
impl From<Aspect> for AspectRaw {
    fn from(aspect: Aspect) -> Self {
        Self {
            first: aspect.first,
            second: aspect.second,
            kind: aspect.kind,
            exact_degrees: aspect.exact_degrees,
            separation_degrees: aspect.separation_degrees,
            orb_degrees: aspect.orb_degrees,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AspectRaw> for Aspect {
    type Error = Error;

    fn try_from(raw: AspectRaw) -> Result<Self, Self::Error> {
        if raw.first > raw.second {
            return Err(Error::Input(InputError::InvalidValue {
                field: "aspect",
                message: "points must be in canonical order",
            }));
        }
        let aspect = Aspect::new(raw.first, raw.second, raw.kind, raw.separation_degrees)?;
        const TOLERANCE_DEG: f64 = 1e-9;
        if !raw.exact_degrees.is_finite()
            || !raw.orb_degrees.is_finite()
            || (raw.exact_degrees - aspect.exact_degrees).abs() > TOLERANCE_DEG
            || (raw.orb_degrees - aspect.orb_degrees).abs() > TOLERANCE_DEG
        {
            return Err(Error::Input(InputError::InvalidValue {
                field: "aspect",
                message: "exact/orb must match separation and kind",
            }));
        }
        Ok(aspect)
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AspectOptionsRaw {
    orbs: [Option<f64>; 13],
    include_angles: bool,
    include_nodes: bool,
    include_lots: bool,
}

#[cfg(feature = "serde")]
impl From<AspectOptions> for AspectOptionsRaw {
    fn from(options: AspectOptions) -> Self {
        Self {
            orbs: options.orbs,
            include_angles: options.include_angles,
            include_nodes: options.include_nodes,
            include_lots: options.include_lots,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AspectOptionsRaw> for AspectOptions {
    type Error = Error;

    fn try_from(raw: AspectOptionsRaw) -> Result<Self, Self::Error> {
        let mut options = AspectOptions::none()
            .include_angles(raw.include_angles)
            .include_nodes(raw.include_nodes)
            .include_lots(raw.include_lots);
        for (kind, orb) in ASPECT_KINDS_IN_ORDER.into_iter().zip(raw.orbs) {
            if let Some(orb_degrees) = orb {
                options = options.with_aspect(kind, orb_degrees)?;
            }
        }
        Ok(options)
    }
}

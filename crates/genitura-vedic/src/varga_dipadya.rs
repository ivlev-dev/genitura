//! Варга-дипадья / Vargadhipati: сила грахи по достоинству в варгах.
//!
//! # Терминология и выбранная модель
//!
//! Термин «варга-дипадья» не является общепризнанным санскритским названием
//! классической силы: поиск по BPHS, Phaladeepika и доступным
//! комментариям не даёт единого текста с таким именем. Ближайшая
//! классическая мера «силы по варгам» — **Вимшопака-бала** (BPHS 7.17–27):
//! двадцатибалльная оценка планеты по её положению в наборе варг с
//! весами, сумма которых равна 20. Здесь именно она реализована под
//! запрошенным именем [`varga_dipadya`] / [`VargaDipadyaReport`], а
//! «варгадхипати» (управитель знака варги) указан в каждой части
//! [`VargaDipadyaPart::sign_lord`] и участвует в оценке. Это **не**
//! Шадбала и не заменяет `saṭavargaja-bala` из [`mod@crate::shadbala`].
//!
//! # Схемы и веса (BPHS 7.17–25)
//!
//! * [`VargaDipadyaScheme::Shadvarga`] — D1 6, D2 2, D3 4, D9 5, D12 2,
//!   D30 1.
//! * [`VargaDipadyaScheme::Saptavarga`] — D1 5, D2 2, D3 3, D7 2.5,
//!   D9 4.5, D12 2, D30 1 (таблица, принятая в большинстве программ;
//!   порядок стихов BPHS 7.18 в переводах варьируется).
//! * [`VargaDipadyaScheme::Dasavarga`] — D1 3, D60 5, остальные восемь
//!   варг (D2, D3, D7, D9, D10, D12, D16, D30) по 1.5.
//! * [`VargaDipadyaScheme::Shodasavarga`] (по умолчанию) — D1 3.5,
//!   D2 1, D3 1, D4 0.5, D7 0.5, D9 3, D10 0.5, D12 0.5, D16 2,
//!   D20 0.5, D24 0.5, D27 0.5, D30 1, D40 0.5, D45 0.5, D60 4.
//!
//! Сумма весов каждой схемы равна 20 (проверяется тестом).
//!
//! # Оценка достоинства
//!
//! По умолчанию (`VargaDipadyaDignityMode::FullDignity`) в каждой варге:
//! экзальтация, мулатрикона и собственный знак дают 20 баллов
//! (`VargaDipadyaDignity::*`); великий друг 18, друг 15, нейтрал 10, враг 7,
//! великий враг 5, дебитация 0. Вклад варги = `вес × баллы / 20`; итог —
//! сумма вкладов (0…20). Это распространённое расширение буквального
//! BPHS 7.24–25, где перечислены только отношения к управителю знака
//! (20/18/15/10/7/5) и не выделены экзальтация/дебитация/мулатрикона.
//! Буквальный вариант доступен как
//! [`VargaDipadyaDignityMode::RelationOnly`]: в нём оценка идёт только по
//! отношению к варгадхипати знака (свой знак — 20; экзальтация и падение
//! отдельно не премируются).
//!
//! Дружба по умолчанию составная (`AvasthaFriendship::Compound`,
//! панчадха-майтри): естественная по [`crate::strength`] плюс временная по
//! знакам D-1; опция [`AvasthaFriendship::Natural`] оставляет только
//! естественную. Как и в BPHS, временная половина читается по D-1.
//! Узлы в классическую Вимшопаку не входят: отчёт строится для семи грах,
//! для Раху/Кету [`VargaDipadyaReport::planet`] возвращает `None`.
//!
//! # Порог силы и ранг
//!
//! BPHS 7.27 делит итог на диапазоны: ниже 5 — результат отсутствует,
//! выше 5 — малый, выше 10 — средний, выше 15 — полный. Здесь приняты
//! полуоткрытые границы: `< 5` `Negligible`, `[5, 10)` `Small`,
//! `[10, 15)` `Moderate`, `>= 15` `Full`. `is_strong` — итог не меньше
//! `options.strong_threshold` (по умолчанию 15.0, с допуском `1e-9`).
//! `rank` — 1 у сильнейшей грахи; равные итоги (в пределах `1e-9`) делят
//! место, следующее место пропускается (1, 2, 2, 4, …).

use genitura_core::{Error, InputError, Sign};

use crate::avastha::{AvasthaFriendship, temporary_friend};
use crate::chart::{VedicChart, VedicPoint};
use crate::drishti::Graha;
use crate::shadbala::SHADBALA_GRAHAS;
use crate::strength::{
    NaturalRelation, debilitation_sign, exaltation_sign, moolatrikona_sign, natural_relation,
    owns_sign, sign_lord,
};
use crate::varga::Varga;

const SCORE_TOLERANCE: f64 = 1e-9;

/// Веса схемы Шадварга (6 варг, сумма 20).
pub const SHADVARGA_WEIGHTS: [(Varga, f64); 6] = [
    (Varga::D1, 6.0),
    (Varga::D2, 2.0),
    (Varga::D3, 4.0),
    (Varga::D9, 5.0),
    (Varga::D12, 2.0),
    (Varga::D30, 1.0),
];

/// Веса схемы Саптаварга (7 варг, сумма 20).
pub const SAPTAVARGA_WEIGHTS: [(Varga, f64); 7] = [
    (Varga::D1, 5.0),
    (Varga::D2, 2.0),
    (Varga::D3, 3.0),
    (Varga::D7, 2.5),
    (Varga::D9, 4.5),
    (Varga::D12, 2.0),
    (Varga::D30, 1.0),
];

/// Веса схемы Дашаварга (10 варг, сумма 20).
pub const DASAVARGA_WEIGHTS: [(Varga, f64); 10] = [
    (Varga::D1, 3.0),
    (Varga::D2, 1.5),
    (Varga::D3, 1.5),
    (Varga::D7, 1.5),
    (Varga::D9, 1.5),
    (Varga::D10, 1.5),
    (Varga::D12, 1.5),
    (Varga::D16, 1.5),
    (Varga::D30, 1.5),
    (Varga::D60, 5.0),
];

/// Веса схемы Шодашаварга (все 16 варг, сумма 20).
pub const SHODASAVARGA_WEIGHTS: [(Varga, f64); 16] = [
    (Varga::D1, 3.5),
    (Varga::D2, 1.0),
    (Varga::D3, 1.0),
    (Varga::D4, 0.5),
    (Varga::D7, 0.5),
    (Varga::D9, 3.0),
    (Varga::D10, 0.5),
    (Varga::D12, 0.5),
    (Varga::D16, 2.0),
    (Varga::D20, 0.5),
    (Varga::D24, 0.5),
    (Varga::D27, 0.5),
    (Varga::D30, 1.0),
    (Varga::D40, 0.5),
    (Varga::D45, 0.5),
    (Varga::D60, 4.0),
];

/// Набор варг для варга-дипадьи (схемы Вимшопака-балы, BPHS 7.17–25).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VargaDipadyaScheme {
    /// Шесть варг: D1, D2, D3, D9, D12, D30.
    Shadvarga,
    /// Семь варг: D1, D2, D3, D7, D9, D12, D30.
    Saptavarga,
    /// Десять варг: D1, D2, D3, D7, D9, D10, D12, D16, D30, D60.
    Dasavarga,
    /// Все шестнадцать варг шодашаварги (по умолчанию).
    #[default]
    Shodasavarga,
}

impl VargaDipadyaScheme {
    /// Список весов `(varga, weight)` выбранной схемы.
    #[must_use]
    pub fn weights(self) -> &'static [(Varga, f64)] {
        match self {
            Self::Shadvarga => &SHADVARGA_WEIGHTS,
            Self::Saptavarga => &SAPTAVARGA_WEIGHTS,
            Self::Dasavarga => &DASAVARGA_WEIGHTS,
            Self::Shodasavarga => &SHODASAVARGA_WEIGHTS,
        }
    }

    /// Каноническое имя схемы.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Shadvarga => "Shadvarga",
            Self::Saptavarga => "Saptavarga",
            Self::Dasavarga => "Dasavarga",
            Self::Shodasavarga => "Shodasavarga",
        }
    }
}

/// Режим оценки достоинства в варге.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VargaDipadyaDignityMode {
    /// Экзальтация/мулатрикона/свой знак = 20, дебитация = 0 плюс
    /// лестница дружбы (по умолчанию; расширение BPHS 7.24–25).
    #[default]
    FullDignity,
    /// Только отношение к управителю знака варги (буквальная шкала
    /// BPHS 7.25: 20/18/15/10/7/5).
    RelationOnly,
}

/// Достоинство грахи в одной варге.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VargaDipadyaDignity {
    /// Экзальтация.
    Exalted,
    /// Мулатрикона.
    Moolatrikona,
    /// Собственный знак.
    OwnSign,
    /// Великий друг.
    GreatFriend,
    /// Друг.
    Friend,
    /// Нейтрал.
    Neutral,
    /// Враг.
    Enemy,
    /// Великий враг.
    GreatEnemy,
    /// Дебитация.
    Debilitated,
}

impl VargaDipadyaDignity {
    /// Все варианты в порядке от сильнейшего к слабейшему.
    pub const ALL: [Self; 9] = [
        Self::Exalted,
        Self::Moolatrikona,
        Self::OwnSign,
        Self::GreatFriend,
        Self::Friend,
        Self::Neutral,
        Self::Enemy,
        Self::GreatEnemy,
        Self::Debilitated,
    ];

    /// Баллы «варга-вишва» от 0 до 20.
    #[must_use]
    pub fn points(self) -> f64 {
        match self {
            Self::Exalted | Self::Moolatrikona | Self::OwnSign => 20.0,
            Self::GreatFriend => 18.0,
            Self::Friend => 15.0,
            Self::Neutral => 10.0,
            Self::Enemy => 7.0,
            Self::GreatEnemy => 5.0,
            Self::Debilitated => 0.0,
        }
    }

    /// Каноническое имя достоинства.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Exalted => "Exalted",
            Self::Moolatrikona => "Moolatrikona",
            Self::OwnSign => "OwnSign",
            Self::GreatFriend => "GreatFriend",
            Self::Friend => "Friend",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
            Self::GreatEnemy => "GreatEnemy",
            Self::Debilitated => "Debilitated",
        }
    }
}

/// Диапазон итоговой Вимшопака-балы (BPHS 7.27).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VargaDipadyaBand {
    /// `< 5` — результат отсутствует.
    Negligible,
    /// `[5, 10)` — малый результат.
    Small,
    /// `[10, 15)` — средний результат.
    Moderate,
    /// `>= 15` — полный результат.
    Full,
}

impl VargaDipadyaBand {
    /// Каноническое имя диапазона.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Negligible => "Negligible",
            Self::Small => "Small",
            Self::Moderate => "Moderate",
            Self::Full => "Full",
        }
    }
}

/// Опции варга-дипадьи.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VargaDipadyaOptionsRaw", into = "VargaDipadyaOptionsRaw")
)]
pub struct VargaDipadyaOptions {
    scheme: VargaDipadyaScheme,
    friendship: AvasthaFriendship,
    dignity_mode: VargaDipadyaDignityMode,
    strong_threshold: f64,
}

impl Default for VargaDipadyaOptions {
    fn default() -> Self {
        Self {
            scheme: VargaDipadyaScheme::default(),
            friendship: AvasthaFriendship::default(),
            dignity_mode: VargaDipadyaDignityMode::default(),
            strong_threshold: 15.0,
        }
    }
}

impl From<&VargaDipadyaOptions> for VargaDipadyaOptions {
    fn from(value: &VargaDipadyaOptions) -> Self {
        *value
    }
}

impl VargaDipadyaOptions {
    /// Опции по умолчанию: `Shodasavarga`, составная дружба,
    /// `FullDignity`, порог силы 15.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Схема набора варг.
    #[must_use]
    pub fn scheme(self) -> VargaDipadyaScheme {
        self.scheme
    }

    /// Задаёт схему набора варг.
    #[must_use]
    pub fn with_scheme(mut self, scheme: VargaDipadyaScheme) -> Self {
        self.scheme = scheme;
        self
    }

    /// Схема дружбы.
    #[must_use]
    pub fn friendship(self) -> AvasthaFriendship {
        self.friendship
    }

    /// Задаёт схему дружбы.
    #[must_use]
    pub fn with_friendship(mut self, friendship: AvasthaFriendship) -> Self {
        self.friendship = friendship;
        self
    }

    /// Режим оценки достоинства.
    #[must_use]
    pub fn dignity_mode(self) -> VargaDipadyaDignityMode {
        self.dignity_mode
    }

    /// Задаёт режим оценки достоинства.
    #[must_use]
    pub fn with_dignity_mode(mut self, mode: VargaDipadyaDignityMode) -> Self {
        self.dignity_mode = mode;
        self
    }

    /// Порог `is_strong` в баллах `0..=20`.
    #[must_use]
    pub fn strong_threshold(self) -> f64 {
        self.strong_threshold
    }

    /// Задаёт порог `is_strong` (конечное число в `[0, 20]`).
    #[must_use]
    pub fn with_strong_threshold(mut self, threshold: f64) -> Self {
        self.strong_threshold = threshold;
        self
    }

    fn validate(self) -> Result<(), Error> {
        if !self.strong_threshold.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "varga_dipadya.strong_threshold",
            }));
        }
        if !(0.0..=20.0).contains(&self.strong_threshold) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "varga_dipadya.strong_threshold",
            }));
        }
        Ok(())
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VargaDipadyaOptionsRaw {
    scheme: VargaDipadyaScheme,
    friendship: AvasthaFriendship,
    dignity_mode: VargaDipadyaDignityMode,
    strong_threshold: f64,
}

#[cfg(feature = "serde")]
impl From<VargaDipadyaOptions> for VargaDipadyaOptionsRaw {
    fn from(options: VargaDipadyaOptions) -> Self {
        Self {
            scheme: options.scheme,
            friendship: options.friendship,
            dignity_mode: options.dignity_mode,
            strong_threshold: options.strong_threshold,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<VargaDipadyaOptionsRaw> for VargaDipadyaOptions {
    type Error = Error;

    fn try_from(raw: VargaDipadyaOptionsRaw) -> Result<Self, Self::Error> {
        let options = Self {
            scheme: raw.scheme,
            friendship: raw.friendship,
            dignity_mode: raw.dignity_mode,
            strong_threshold: raw.strong_threshold,
        };
        options.validate()?;
        Ok(options)
    }
}

/// Вклад одной варги в силу грахи.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VargaDipadyaPart {
    varga: Varga,
    sign: Sign,
    sign_lord: Graha,
    dignity: VargaDipadyaDignity,
    weight: f64,
    varga_vishva: f64,
    score: f64,
}

impl VargaDipadyaPart {
    /// Варга.
    #[must_use]
    pub fn varga(self) -> Varga {
        self.varga
    }

    /// Знак грахи в этой варге.
    #[must_use]
    pub fn sign(self) -> Sign {
        self.sign
    }

    /// Варгадхипати — управитель знака варги.
    #[must_use]
    pub fn sign_lord(self) -> Graha {
        self.sign_lord
    }

    /// Достоинство по выбранному режиму и дружбе.
    #[must_use]
    pub fn dignity(self) -> VargaDipadyaDignity {
        self.dignity
    }

    /// Вес варги (свавишва) из схемы.
    #[must_use]
    pub fn weight(self) -> f64 {
        self.weight
    }

    /// Баллы достоинства `0..=20`.
    #[must_use]
    pub fn varga_vishva(self) -> f64 {
        self.varga_vishva
    }

    /// Вклад `weight * varga_vishva / 20`.
    #[must_use]
    pub fn score(self) -> f64 {
        self.score
    }
}

/// Итог варга-дипадьи по одной грахе.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PlanetVargaDipadya {
    graha: Graha,
    parts: Vec<VargaDipadyaPart>,
    total: f64,
    rank: u8,
    is_strong: bool,
    band: VargaDipadyaBand,
}

impl PlanetVargaDipadya {
    /// Граха.
    #[must_use]
    pub fn graha(&self) -> Graha {
        self.graha
    }

    /// Разложение по варгам в порядке весов схемы.
    #[must_use]
    pub fn parts(&self) -> &[VargaDipadyaPart] {
        &self.parts
    }

    /// Итоговая Вимшопака-бала `0..=20`.
    #[must_use]
    pub fn total(&self) -> f64 {
        self.total
    }

    /// Ранг 1 — сильнейшая граха; равные итоги делят место.
    #[must_use]
    pub fn rank(&self) -> u8 {
        self.rank
    }

    /// Достигнут ли порог `strong_threshold`.
    #[must_use]
    pub fn is_strong(&self) -> bool {
        self.is_strong
    }

    /// Диапазон BPHS 7.27.
    #[must_use]
    pub fn band(&self) -> VargaDipadyaBand {
        self.band
    }
}

fn band_for(total: f64) -> VargaDipadyaBand {
    if total < 5.0 - SCORE_TOLERANCE {
        VargaDipadyaBand::Negligible
    } else if total < 10.0 - SCORE_TOLERANCE {
        VargaDipadyaBand::Small
    } else if total < 15.0 - SCORE_TOLERANCE {
        VargaDipadyaBand::Moderate
    } else {
        VargaDipadyaBand::Full
    }
}

/// Отчёт варга-дипадьи по семи грахам.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VargaDipadyaReportRaw", into = "VargaDipadyaReportRaw")
)]
pub struct VargaDipadyaReport {
    options: VargaDipadyaOptions,
    planets: [PlanetVargaDipadya; 7],
}

impl VargaDipadyaReport {
    /// Использованные опции.
    #[must_use]
    pub fn options(&self) -> VargaDipadyaOptions {
        self.options
    }

    /// Все семь результатов в порядке [`SHADBALA_GRAHAS`].
    #[must_use]
    pub fn planets(&self) -> &[PlanetVargaDipadya; 7] {
        &self.planets
    }

    /// Итератор по семи результатам в порядке [`SHADBALA_GRAHAS`].
    pub fn iter(&self) -> impl Iterator<Item = &PlanetVargaDipadya> {
        self.planets.iter()
    }

    /// Результат для грахи; для узлов — `None`.
    #[must_use]
    pub fn planet(&self, graha: Graha) -> Option<&PlanetVargaDipadya> {
        self.planets.iter().find(|planet| planet.graha == graha)
    }

    /// Сильна ли граха по порогу; для узлов — `None`.
    #[must_use]
    pub fn is_strong(&self, graha: Graha) -> Option<bool> {
        self.planet(graha).map(PlanetVargaDipadya::is_strong)
    }

    /// Грахи, отсортированные по убыванию итога (при равенстве —
    /// канонический порядок [`SHADBALA_GRAHAS`]).
    #[must_use]
    pub fn ranked(&self) -> Vec<&PlanetVargaDipadya> {
        let mut planets: Vec<&PlanetVargaDipadya> = self.planets.iter().collect();
        planets.sort_by(|left, right| {
            right
                .total
                .partial_cmp(&left.total)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let left_index = SHADBALA_GRAHAS
                        .iter()
                        .position(|&graha| graha == left.graha)
                        .unwrap_or(usize::MAX);
                    let right_index = SHADBALA_GRAHAS
                        .iter()
                        .position(|&graha| graha == right.graha)
                        .unwrap_or(usize::MAX);
                    left_index.cmp(&right_index)
                })
        });
        planets
    }
}

fn find_graha_point(chart: &VedicChart, graha: Graha) -> Option<&VedicPoint> {
    chart
        .points()
        .iter()
        .find(|point| point.graha() == Some(graha))
}

fn relation_dignity(
    graha: Graha,
    varga_sign: Sign,
    chart: &VedicChart,
    friendship: AvasthaFriendship,
) -> VargaDipadyaDignity {
    let lord = sign_lord(varga_sign);
    if lord == graha {
        return VargaDipadyaDignity::OwnSign;
    }
    let natural = natural_relation(graha, lord);
    match friendship {
        AvasthaFriendship::Natural => match natural {
            NaturalRelation::Friend => VargaDipadyaDignity::Friend,
            NaturalRelation::Neutral => VargaDipadyaDignity::Neutral,
            NaturalRelation::Enemy => VargaDipadyaDignity::Enemy,
        },
        AvasthaFriendship::Compound => {
            let graha_sign = chart
                .graha_sign(graha)
                .expect("all seven grahas are required and validated");
            let lord_sign = chart
                .graha_sign(lord)
                .expect("sign lord is one of the seven grahas");
            let temp_friend = temporary_friend(graha_sign, lord_sign);
            match (natural, temp_friend) {
                (NaturalRelation::Friend, true) => VargaDipadyaDignity::GreatFriend,
                (NaturalRelation::Friend, false) | (NaturalRelation::Enemy, true) => {
                    VargaDipadyaDignity::Neutral
                }
                (NaturalRelation::Neutral, true) => VargaDipadyaDignity::Friend,
                (NaturalRelation::Neutral, false) => VargaDipadyaDignity::Enemy,
                (NaturalRelation::Enemy, false) => VargaDipadyaDignity::GreatEnemy,
            }
        }
    }
}

fn dignity_for_varga(
    graha: Graha,
    sign: Sign,
    chart: &VedicChart,
    options: VargaDipadyaOptions,
) -> VargaDipadyaDignity {
    if options.dignity_mode() == VargaDipadyaDignityMode::FullDignity {
        if exaltation_sign(graha) == Some(sign) {
            return VargaDipadyaDignity::Exalted;
        }
        if debilitation_sign(graha) == Some(sign) {
            return VargaDipadyaDignity::Debilitated;
        }
        if moolatrikona_sign(graha) == Some(sign) {
            return VargaDipadyaDignity::Moolatrikona;
        }
        if owns_sign(graha, sign) {
            return VargaDipadyaDignity::OwnSign;
        }
    }
    relation_dignity(graha, sign, chart, options.friendship())
}

fn compute_planet(
    chart: &VedicChart,
    graha: Graha,
    options: VargaDipadyaOptions,
) -> Result<PlanetVargaDipadya, Error> {
    let point = find_graha_point(chart, graha).ok_or(Error::Input(InputError::InvalidValue {
        field: "varga_dipadya.graha",
        message: "graha is missing in chart",
    }))?;
    let weights = options.scheme().weights();
    let mut parts = Vec::with_capacity(weights.len());
    let mut total = 0.0;
    for &(varga, weight) in weights {
        let sign = point.varga_sign(varga);
        let dignity = dignity_for_varga(graha, sign, chart, options);
        let varga_vishva = dignity.points();
        let score = weight * varga_vishva / 20.0;
        total += score;
        parts.push(VargaDipadyaPart {
            varga,
            sign,
            sign_lord: sign_lord(sign),
            dignity,
            weight,
            varga_vishva,
            score,
        });
    }
    let is_strong = total + SCORE_TOLERANCE >= options.strong_threshold();
    let band = band_for(total);
    Ok(PlanetVargaDipadya {
        graha,
        parts,
        total,
        rank: 0,
        is_strong,
        band,
    })
}

/// Считает варга-дипадью (Вимшопака-балу по выбранной схеме варг) для
/// семи грах.
///
/// # Ошибки
///
/// [`Error::Input`] с полем `varga_dipadya.graha`, если в карте нет
/// какой-либо из семи грах; `varga_dipadya.strong_threshold` при
/// некорректном пороге.
pub fn varga_dipadya(
    chart: &VedicChart,
    options: &VargaDipadyaOptions,
) -> Result<VargaDipadyaReport, Error> {
    let options = *options;
    options.validate()?;
    for graha in SHADBALA_GRAHAS {
        if find_graha_point(chart, graha).is_none() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "varga_dipadya.graha",
                message: "graha is missing in chart",
            }));
        }
    }
    let mut planets = Vec::with_capacity(7);
    for graha in SHADBALA_GRAHAS {
        planets.push(compute_planet(chart, graha, options)?);
    }
    // Ранги: 1 + число строго больших итогов (равные делят место).
    let totals: Vec<f64> = planets.iter().map(|planet| planet.total).collect();
    for planet in &mut planets {
        let greater = totals
            .iter()
            .filter(|&&other| other > planet.total + SCORE_TOLERANCE)
            .count();
        planet.rank = u8::try_from(greater + 1).expect("rank fits in u8");
    }
    let planets: [PlanetVargaDipadya; 7] = planets
        .try_into()
        .expect("SHADBALA_GRAHAS always produces seven results");
    Ok(VargaDipadyaReport { options, planets })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VargaDipadyaReportRaw {
    options: VargaDipadyaOptions,
    planets: [PlanetVargaDipadya; 7],
}

#[cfg(feature = "serde")]
impl From<VargaDipadyaReport> for VargaDipadyaReportRaw {
    fn from(report: VargaDipadyaReport) -> Self {
        Self {
            options: report.options,
            planets: report.planets,
        }
    }
}

#[cfg(feature = "serde")]
fn report_invalid(message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue {
        field: "varga_dipadya.report",
        message,
    })
}

#[cfg(feature = "serde")]
impl TryFrom<VargaDipadyaReportRaw> for VargaDipadyaReport {
    type Error = Error;

    fn try_from(raw: VargaDipadyaReportRaw) -> Result<Self, Self::Error> {
        raw.options.validate()?;
        let weights = raw.options.scheme().weights();
        let totals: Vec<f64> = raw.planets.iter().map(|planet| planet.total).collect();
        for (index, planet) in raw.planets.iter().enumerate() {
            if planet.graha != SHADBALA_GRAHAS[index] {
                return Err(report_invalid(
                    "planets must be in canonical SHADBALA_GRAHAS order",
                ));
            }
            if planet.parts.len() != weights.len() {
                return Err(report_invalid(
                    "parts count does not match the selected varga scheme",
                ));
            }
            let mut sum = 0.0;
            for (part, &(expected_varga, expected_weight)) in
                planet.parts.iter().zip(weights.iter())
            {
                if part.varga != expected_varga {
                    return Err(report_invalid(
                        "part varga does not match the selected varga scheme",
                    ));
                }
                if (part.weight - expected_weight).abs() > SCORE_TOLERANCE {
                    return Err(report_invalid("part weight does not match the scheme"));
                }
                if part.sign_lord != sign_lord(part.sign) {
                    return Err(report_invalid("part sign lord does not match its sign"));
                }
                if (part.varga_vishva - part.dignity.points()).abs() > SCORE_TOLERANCE {
                    return Err(report_invalid(
                        "part varga_vishva does not match dignity points",
                    ));
                }
                let expected_score = part.weight * part.varga_vishva / 20.0;
                if !part.score.is_finite() || (part.score - expected_score).abs() > SCORE_TOLERANCE
                {
                    return Err(report_invalid(
                        "part score does not match weight and dignity",
                    ));
                }
                sum += part.score;
            }
            if !planet.total.is_finite() || (planet.total - sum).abs() > SCORE_TOLERANCE {
                return Err(report_invalid("planet total does not match sum of parts"));
            }
            let greater = totals
                .iter()
                .filter(|&&other| other > planet.total + SCORE_TOLERANCE)
                .count();
            let expected_rank = u8::try_from(greater + 1).expect("rank fits in u8");
            if planet.rank != expected_rank {
                return Err(report_invalid("planet rank does not match totals"));
            }
            if planet.is_strong != (planet.total + SCORE_TOLERANCE >= raw.options.strong_threshold)
            {
                return Err(report_invalid("planet is_strong does not match threshold"));
            }
            if planet.band != band_for(planet.total) {
                return Err(report_invalid("planet band does not match total"));
            }
        }
        Ok(VargaDipadyaReport {
            options: raw.options,
            planets: raw.planets,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_sum_to_twenty_and_vargas_unique() {
        for scheme in [
            VargaDipadyaScheme::Shadvarga,
            VargaDipadyaScheme::Saptavarga,
            VargaDipadyaScheme::Dasavarga,
            VargaDipadyaScheme::Shodasavarga,
        ] {
            let weights = scheme.weights();
            let sum: f64 = weights.iter().map(|(_, weight)| weight).sum();
            assert!((sum - 20.0).abs() < 1e-9, "{}", scheme.name());
            for (index, &(varga, _)) in weights.iter().enumerate() {
                assert!(
                    weights[..index].iter().all(|&(other, _)| other != varga),
                    "duplicate varga in {}",
                    scheme.name()
                );
            }
        }
        assert_eq!(VargaDipadyaScheme::Shodasavarga.weights().len(), 16);
    }

    #[test]
    fn dignity_points_and_bands() {
        assert_eq!(VargaDipadyaDignity::OwnSign.points(), 20.0);
        assert_eq!(VargaDipadyaDignity::GreatFriend.points(), 18.0);
        assert_eq!(VargaDipadyaDignity::Friend.points(), 15.0);
        assert_eq!(VargaDipadyaDignity::Neutral.points(), 10.0);
        assert_eq!(VargaDipadyaDignity::Enemy.points(), 7.0);
        assert_eq!(VargaDipadyaDignity::GreatEnemy.points(), 5.0);
        assert_eq!(VargaDipadyaDignity::Debilitated.points(), 0.0);
        assert_eq!(band_for(4.999), VargaDipadyaBand::Negligible);
        assert_eq!(band_for(5.0), VargaDipadyaBand::Small);
        assert_eq!(band_for(10.0), VargaDipadyaBand::Moderate);
        assert_eq!(band_for(15.0), VargaDipadyaBand::Full);
    }
}

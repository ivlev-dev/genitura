//! Прозрачный движок силы грах для выбора соуправителей Скорпиона
//! (Марс/Кету) и Водолея (Сатурн/Раху) (`vedic.md` §4.3–4.4).
//!
//! # Два слоя силы
//!
//! 1. **Упрощённая знаковая оценка** ([`graha_strength`]) — аддитивная
//!    прозрачная оценка из трёх факторов, доступных из `VedicChart`:
//!
//!    1. **Достоинство в знаке** (`Dignity`, `vedic.md` §4.3, BPHS 3/26):
//!       экзальтация `+6`, мулатрикона `+5`, собственный знак `+4`,
//!       друг `+2`, нейтрал `0`, враг `−2`, дебитация `−6`. Достоинство
//!       определяется по знаку (без градусных подынтервалов мулатриконы).
//!       Приоритет: экзальтация → дебитация → мулатрикона → собственный знак
//!       → естественная дружба с управителем знака. Для узлов: Раху —
//!       экзальтация Телец, дебитация Скорпион, собственный (со-)знак
//!       Водолей; Кету — экзальтация Скорпион, дебитация Телец, собственный
//!       (со-)знак Скорпион. Естественные отношения узлов зафиксированы
//!       внутренней таблицей `natural_relation` (Раху: друзья Меркурий,
//!       Венера, Сатурн; нейтралы Марс, Юпитер; враги Солнце, Луна. Кету:
//!       друзья Солнце, Марс, Юпитер; нейтралы Меркурий, Венера; враги Луна,
//!       Сатурн).
//!    2. **Положение в доме** (`House`, целознаковые дома от Лагны):
//!       1-й `+5`, 5-й/9-й `+4`, 3-й/11-й `+1`, 4-й/7-й/10-й `+3`, 2-й `0`,
//!       6-й/8-й/12-й `−3`.
//!    3. **Аспекты к знаку** (`Aspects`): учитываются граха-дришти
//!       присутствующих в карте грах; каждый естественно благотворный
//!       аспект (Луна, Меркурий, Юпитер, Венера) даёт `+1`, каждый
//!       естественно вредительный (Солнце, Марс, Сатурн, Раху, Кету) — `−1`.
//!       Дубли узлов схлопываются до первой точки в каноническом порядке.
//!
//!    Эта оценка **не является Шадбалой**: стхана-бала по градусам/варгам,
//!    диг-бала, кала-бала, чешта-бала, наисиргья-бала, дрик-бала по орбисам,
//!    сожжение и прочее не учитываются. Она сохраняется для обратной
//!    совместимости [`graha_strength`] и как знаковая база узловой оценки.
//!
//! 2. **Выбор соуправителя** ([`co_lord_strength`],
//!    [`co_lord_strength_with_options`]) использует полную **Шадбалу** для
//!    планетного управителя (Марс для Скорпиона, Сатурн для Водолея) и
//!    явную **узловую вирупа-эквивалентную оценку** для узла (Кету/Раху):
//!
//!    ```text
//!    planet_virupas = shadbala(chart, options).planet(primary).total_virupas()
//!    node_virupas   = graha_strength(chart, node).total() * NODE_VIRUPAS_PER_POINT
//!    NODE_VIRUPAS_PER_POINT = VIRUPAS_PER_RUPA = 60.0
//!    ```
//!
//!    То есть один условный балл трёхфакторной знаковой оценки узла
//!    трактуется как одна рупа (60 вируп). Константа
//!    [`NODE_VIRUPAS_PER_POINT`] публична и явно фиксирует пересчёт: шкалы
//!    планетной Шадбалы и узловой оценки не смешиваются молча. Узловая
//!    оценка — соглашение реализации, а не классическая Шадбала (классическая
//!    Шадбала для Раху/Кету в BPHS не определена).
//!
//!    Сравнение идёт в вирупах: побеждает большее значение; при равенстве
//!    (с допуском `1e-9` вирупы) детерминированно выбирается основной
//!    управитель (Марс/Сатурн), а [`CoLordStrength::tie_broken`] равен
//!    `true`. При равенстве без допуска — тот же результат.
//!
//!    Опции Шадбалы можно передать через
//!    [`co_lord_strength_with_options`] или
//!    [`crate::ArudhaOptions::with_shadbala_options`]; по умолчанию
//!    используется [`ShadbalaOptions::default`].
//!
//! # Ошибки
//!
//! Если в карте отсутствует основной/дополнительный соуправитель, сначала
//! проверяется [`graha_strength`] (поле `strength.graha`). Затем для Шадбалы
//! требуются все семь грах от Солнца до Сатурна; при отсутствии любой из них
//! возвращается [`Error::Input`] с полем `shadbala.graha` (узлы для Шадбалы
//! не нужны, но оба соуправителя уже проверены выше).

use genitura_core::{Error, HouseNumber, InputError, Sign};

use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::shadbala::{PlanetShadbala, ShadbalaOptions, VIRUPAS_PER_RUPA, shadbala};
use crate::sign_index;

/// Сколько вируп приходится на один балл трёхфакторной знаковой оценки
/// узла (1 рупа = 60 вируп). См. документацию модуля.
pub const NODE_VIRUPAS_PER_POINT: f64 = VIRUPAS_PER_RUPA;

const CO_LORD_TIE_EPSILON: f64 = 1e-9;

/// Достоинство грахи в знаке (упрощённая знаковая градация).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GrahaDignity {
    /// Экзальтация.
    Exalted,
    /// Мулатрикона (знаковая, без градусного подынтервала).
    Moolatrikona,
    /// Собственный знак.
    OwnSign,
    /// Друг (по естественной дружбе с управителем знака).
    Friend,
    /// Нейтральный знак.
    Neutral,
    /// Враг.
    Enemy,
    /// Дебитация.
    Debilitated,
}

impl GrahaDignity {
    /// Балл фактора достоинства.
    #[must_use]
    pub fn points(self) -> i32 {
        match self {
            Self::Exalted => 6,
            Self::Moolatrikona => 5,
            Self::OwnSign => 4,
            Self::Friend => 2,
            Self::Neutral => 0,
            Self::Enemy => -2,
            Self::Debilitated => -6,
        }
    }

    /// Каноническое имя достоинства.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Exalted => "Exalted",
            Self::Moolatrikona => "Moolatrikona",
            Self::OwnSign => "OwnSign",
            Self::Friend => "Friend",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
            Self::Debilitated => "Debilitated",
        }
    }
}

/// Вид фактора силы.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StrengthFactorKind {
    /// Достоинство в знаке.
    Dignity,
    /// Положение в целознаковом доме.
    House,
    /// Полученные граха-дришти (естественные благотворные/вредительные).
    Aspects,
}

/// Причина/детализация фактора силы.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StrengthReason {
    /// Экзальтация.
    Exaltation,
    /// Мулатрикона.
    Moolatrikona,
    /// Собственный знак.
    OwnSign,
    /// Дружественный знак.
    FriendSign,
    /// Нейтральный знак.
    NeutralSign,
    /// Враждебный знак.
    EnemySign,
    /// Дебитация.
    Debilitation,
    /// 1-й дом: кендра и трикона.
    KendraTrikona,
    /// Трикона (5-й/9-й).
    Trikona,
    /// Кендра (4-й/7-й/10-й).
    Kendra,
    /// Упачайя (3-й/11-й).
    Upachaya,
    /// Нейтральный дом (2-й).
    NeutralHouse,
    /// Дустхана (6-й/8-й/12-й).
    Dusthana,
    /// Полученные аспекты: число благотворных и вредительных.
    Aspected {
        /// Число аспектирующих естественно благотворных грах.
        benefic: u8,
        /// Число аспектирующих естественно вредительных грах.
        malefic: u8,
    },
}

impl StrengthReason {
    /// Краткое человекочитаемое описание причины.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Exaltation => "exaltation",
            Self::Moolatrikona => "moolatrikona",
            Self::OwnSign => "own sign",
            Self::FriendSign => "friendly sign",
            Self::NeutralSign => "neutral sign",
            Self::EnemySign => "enemy sign",
            Self::Debilitation => "debilitation",
            Self::KendraTrikona => "kendra-trikona house",
            Self::Trikona => "trikona house",
            Self::Kendra => "kendra house",
            Self::Upachaya => "upachaya house",
            Self::NeutralHouse => "neutral house",
            Self::Dusthana => "dusthana house",
            Self::Aspected { .. } => "received aspects",
        }
    }
}

/// Один фактор силы: вид, баллы и причина.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct StrengthFactor {
    kind: StrengthFactorKind,
    points: i32,
    reason: StrengthReason,
}

impl StrengthFactor {
    /// Вид фактора.
    #[must_use]
    pub fn kind(self) -> StrengthFactorKind {
        self.kind
    }

    /// Баллы фактора.
    #[must_use]
    pub fn points(self) -> i32 {
        self.points
    }

    /// Причина/детализация.
    #[must_use]
    pub fn reason(self) -> StrengthReason {
        self.reason
    }
}

/// Разложение силы грахи по факторам.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct GrahaStrength {
    graha: Graha,
    sign: Sign,
    house: HouseNumber,
    dignity: GrahaDignity,
    total: i32,
    factors: Vec<StrengthFactor>,
}

impl GrahaStrength {
    /// Оцениваемая граха.
    #[must_use]
    pub fn graha(&self) -> Graha {
        self.graha
    }

    /// Знак грахи D-1.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Целознаковый дом грахи от Лагны.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Достоинство в знаке.
    #[must_use]
    pub fn dignity(&self) -> GrahaDignity {
        self.dignity
    }

    /// Итоговый балл (сумма факторов).
    #[must_use]
    pub fn total(&self) -> i32 {
        self.total
    }

    /// Все факторы в порядке `Dignity`, `House`, `Aspects`.
    #[must_use]
    pub fn factors(&self) -> &[StrengthFactor] {
        &self.factors
    }

    /// Баллы фактора указанного вида.
    #[must_use]
    pub fn factor_points(&self, kind: StrengthFactorKind) -> Option<i32> {
        self.factors
            .iter()
            .find(|factor| factor.kind == kind)
            .map(|factor| factor.points)
    }
}

/// Результат сравнения соуправителей Скорпиона или Водолея.
///
/// Поля `primary_strength`/`co_lord_strength` — упрощённая знаковая оценка
/// ([`graha_strength`]), сохранённая для обратной совместимости и разложения
/// узловой оценки. Для выбора используется сравнение вируп:
/// `primary_virupas` — полная Шадбала планеты (Марс/Сатурн),
/// `co_lord_virupas` — пересчитанная узловая оценка
/// (`co_lord_strength.total() * NODE_VIRUPAS_PER_POINT`).
#[derive(Clone, Debug, PartialEq)]
pub struct CoLordStrength {
    sign: Sign,
    primary: Graha,
    co_lord: Graha,
    primary_strength: GrahaStrength,
    co_lord_strength: GrahaStrength,
    primary_shadbala: Option<PlanetShadbala>,
    primary_virupas: f64,
    co_lord_virupas: f64,
    selected: Graha,
    tie_broken: bool,
}

impl CoLordStrength {
    /// Знак с соуправителями (Скорпион или Водолей).
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Основной управитель (Марс для Скорпиона, Сатурн для Водолея).
    #[must_use]
    pub fn primary(&self) -> Graha {
        self.primary
    }

    /// Дополнительный соуправитель (Кету для Скорпиона, Раху для Водолея).
    #[must_use]
    pub fn co_lord(&self) -> Graha {
        self.co_lord
    }

    /// Разложение упрощённой знаковой силы основного управителя.
    #[must_use]
    pub fn primary_strength(&self) -> &GrahaStrength {
        &self.primary_strength
    }

    /// Разложение упрощённой знаковой силы дополнительного соуправителя.
    #[must_use]
    pub fn co_lord_strength(&self) -> &GrahaStrength {
        &self.co_lord_strength
    }

    /// Полная Шадбала планетного соуправителя (Марс/Сатурн), использованная
    /// для сравнения. Для старых serde-данных без Шадбалы — `None`.
    #[must_use]
    pub fn primary_shadbala(&self) -> Option<&PlanetShadbala> {
        self.primary_shadbala.as_ref()
    }

    /// Эффективная сила основного управителя в вирупах (полная Шадбала).
    #[must_use]
    pub fn primary_virupas(&self) -> f64 {
        self.primary_virupas
    }

    /// Эффективная сила дополнительного (узлового) соуправителя в вирупах:
    /// `co_lord_strength.total() * NODE_VIRUPAS_PER_POINT`.
    #[must_use]
    pub fn co_lord_virupas(&self) -> f64 {
        self.co_lord_virupas
    }

    /// Выбранный управитель (при равенстве — основной).
    #[must_use]
    pub fn selected(&self) -> Graha {
        self.selected
    }

    /// Был ли применён tie-break в пользу основного управителя.
    #[must_use]
    pub fn tie_broken(&self) -> bool {
        self.tie_broken
    }
}

pub(crate) fn sign_lord(sign: Sign) -> Graha {
    match sign {
        Sign::Aries => Graha::Mars,
        Sign::Taurus => Graha::Venus,
        Sign::Gemini => Graha::Mercury,
        Sign::Cancer => Graha::Moon,
        Sign::Leo => Graha::Sun,
        Sign::Virgo => Graha::Mercury,
        Sign::Libra => Graha::Venus,
        Sign::Scorpio => Graha::Mars,
        Sign::Sagittarius => Graha::Jupiter,
        Sign::Capricorn => Graha::Saturn,
        Sign::Aquarius => Graha::Saturn,
        Sign::Pisces => Graha::Jupiter,
        _ => Graha::Sun,
    }
}

pub(crate) fn exaltation_sign(graha: Graha) -> Option<Sign> {
    match graha {
        Graha::Sun => Some(Sign::Aries),
        Graha::Moon => Some(Sign::Taurus),
        Graha::Mars => Some(Sign::Capricorn),
        Graha::Mercury => Some(Sign::Virgo),
        Graha::Jupiter => Some(Sign::Cancer),
        Graha::Venus => Some(Sign::Pisces),
        Graha::Saturn => Some(Sign::Libra),
        Graha::Rahu => Some(Sign::Taurus),
        Graha::Ketu => Some(Sign::Scorpio),
    }
}

pub(crate) fn debilitation_sign(graha: Graha) -> Option<Sign> {
    exaltation_sign(graha).map(|sign| {
        let index = (u16::from(sign_index(sign)) + 6) % 12;
        crate::sign_from_index(u8::try_from(index).expect("sign index fits in u8"))
    })
}

pub(crate) fn moolatrikona_sign(graha: Graha) -> Option<Sign> {
    match graha {
        Graha::Sun => Some(Sign::Leo),
        Graha::Moon => Some(Sign::Taurus),
        Graha::Mars => Some(Sign::Aries),
        Graha::Mercury => Some(Sign::Virgo),
        Graha::Jupiter => Some(Sign::Sagittarius),
        Graha::Venus => Some(Sign::Libra),
        Graha::Saturn => Some(Sign::Aquarius),
        Graha::Rahu | Graha::Ketu => None,
    }
}

pub(crate) fn owns_sign(graha: Graha, sign: Sign) -> bool {
    match graha {
        Graha::Sun => sign == Sign::Leo,
        Graha::Moon => sign == Sign::Cancer,
        Graha::Mars => matches!(sign, Sign::Aries | Sign::Scorpio),
        Graha::Mercury => matches!(sign, Sign::Gemini | Sign::Virgo),
        Graha::Jupiter => matches!(sign, Sign::Sagittarius | Sign::Pisces),
        Graha::Venus => matches!(sign, Sign::Taurus | Sign::Libra),
        Graha::Saturn => matches!(sign, Sign::Capricorn | Sign::Aquarius),
        Graha::Rahu => sign == Sign::Aquarius,
        Graha::Ketu => sign == Sign::Scorpio,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NaturalRelation {
    Friend,
    Neutral,
    Enemy,
}

fn natural_friends(graha: Graha) -> &'static [Graha] {
    match graha {
        Graha::Sun => &[Graha::Moon, Graha::Mars, Graha::Jupiter],
        Graha::Moon => &[Graha::Sun, Graha::Mercury],
        Graha::Mercury => &[Graha::Sun, Graha::Venus],
        Graha::Venus => &[Graha::Mercury, Graha::Saturn],
        Graha::Mars => &[Graha::Sun, Graha::Moon, Graha::Jupiter],
        Graha::Jupiter => &[Graha::Sun, Graha::Moon, Graha::Mars],
        Graha::Saturn => &[Graha::Mercury, Graha::Venus],
        Graha::Rahu => &[Graha::Mercury, Graha::Venus, Graha::Saturn],
        Graha::Ketu => &[Graha::Sun, Graha::Mars, Graha::Jupiter],
    }
}

fn natural_enemies(graha: Graha) -> &'static [Graha] {
    match graha {
        Graha::Sun => &[Graha::Venus, Graha::Saturn],
        Graha::Moon => &[],
        Graha::Mercury => &[Graha::Moon],
        Graha::Venus => &[Graha::Sun, Graha::Moon],
        Graha::Mars => &[Graha::Mercury],
        Graha::Jupiter => &[Graha::Mercury, Graha::Venus],
        Graha::Saturn => &[Graha::Sun, Graha::Moon, Graha::Mars],
        Graha::Rahu => &[Graha::Sun, Graha::Moon],
        Graha::Ketu => &[Graha::Moon, Graha::Saturn],
    }
}

/// Естественное отношение планеты `graha` к планете-управителю `lord`.
pub(crate) fn natural_relation(graha: Graha, lord: Graha) -> NaturalRelation {
    if natural_friends(graha).contains(&lord) {
        NaturalRelation::Friend
    } else if natural_enemies(graha).contains(&lord) {
        NaturalRelation::Enemy
    } else {
        NaturalRelation::Neutral
    }
}

pub(crate) fn dignity_in_sign(graha: Graha, sign: Sign) -> GrahaDignity {
    if exaltation_sign(graha) == Some(sign) {
        GrahaDignity::Exalted
    } else if debilitation_sign(graha) == Some(sign) {
        GrahaDignity::Debilitated
    } else if moolatrikona_sign(graha) == Some(sign) {
        GrahaDignity::Moolatrikona
    } else if owns_sign(graha, sign) {
        GrahaDignity::OwnSign
    } else {
        match natural_relation(graha, sign_lord(sign)) {
            NaturalRelation::Friend => GrahaDignity::Friend,
            NaturalRelation::Neutral => GrahaDignity::Neutral,
            NaturalRelation::Enemy => GrahaDignity::Enemy,
        }
    }
}

fn dignity_reason(dignity: GrahaDignity) -> StrengthReason {
    match dignity {
        GrahaDignity::Exalted => StrengthReason::Exaltation,
        GrahaDignity::Moolatrikona => StrengthReason::Moolatrikona,
        GrahaDignity::OwnSign => StrengthReason::OwnSign,
        GrahaDignity::Friend => StrengthReason::FriendSign,
        GrahaDignity::Neutral => StrengthReason::NeutralSign,
        GrahaDignity::Enemy => StrengthReason::EnemySign,
        GrahaDignity::Debilitated => StrengthReason::Debilitation,
    }
}

fn house_factor(house: HouseNumber) -> (i32, StrengthReason) {
    match house.get() {
        1 => (5, StrengthReason::KendraTrikona),
        5 | 9 => (4, StrengthReason::Trikona),
        4 | 7 | 10 => (3, StrengthReason::Kendra),
        3 | 11 => (1, StrengthReason::Upachaya),
        6 | 8 | 12 => (-3, StrengthReason::Dusthana),
        _ => (0, StrengthReason::NeutralHouse),
    }
}

pub(crate) fn is_natural_benefic(graha: Graha) -> bool {
    matches!(
        graha,
        Graha::Moon | Graha::Mercury | Graha::Jupiter | Graha::Venus
    )
}

fn find_graha_point(chart: &VedicChart, graha: Graha) -> Option<&crate::chart::VedicPoint> {
    chart
        .points()
        .iter()
        .find(|point| point.graha() == Some(graha))
}

/// Считает упрощённую силу грахи по карте с разложением по факторам.
///
/// # Ошибки
///
/// [`Error::Input`] с `field = "strength.graha"`, если граха отсутствует в
/// карте.
pub fn graha_strength(chart: &VedicChart, graha: Graha) -> Result<GrahaStrength, Error> {
    let point = find_graha_point(chart, graha).ok_or(Error::Input(InputError::InvalidValue {
        field: "strength.graha",
        message: "graha is missing in chart",
    }))?;
    let sign = point.sign();
    let house = point.house();
    let dignity = dignity_in_sign(graha, sign);
    let dignity_points = dignity.points();
    let (house_points, house_reason) = house_factor(house);

    let target_index = usize::from(sign_index(sign));
    let mut benefic: u8 = 0;
    let mut malefic: u8 = 0;
    for aspector in Graha::ALL {
        if aspector == graha {
            continue;
        }
        let Some(aspector_point) = find_graha_point(chart, aspector) else {
            continue;
        };
        if aspector_point.graha_drishti_signs()[target_index] {
            if is_natural_benefic(aspector) {
                benefic = benefic.saturating_add(1);
            } else {
                malefic = malefic.saturating_add(1);
            }
        }
    }
    let aspect_points = i32::from(benefic) - i32::from(malefic);
    let total = dignity_points + house_points + aspect_points;
    let factors = vec![
        StrengthFactor {
            kind: StrengthFactorKind::Dignity,
            points: dignity_points,
            reason: dignity_reason(dignity),
        },
        StrengthFactor {
            kind: StrengthFactorKind::House,
            points: house_points,
            reason: house_reason,
        },
        StrengthFactor {
            kind: StrengthFactorKind::Aspects,
            points: aspect_points,
            reason: StrengthReason::Aspected { benefic, malefic },
        },
    ];
    Ok(GrahaStrength {
        graha,
        sign,
        house,
        dignity,
        total,
        factors,
    })
}

fn select_by_virupas(primary_virupas: f64, co_lord_virupas: f64) -> (bool, bool) {
    let diff = primary_virupas - co_lord_virupas;
    if diff.abs() <= CO_LORD_TIE_EPSILON {
        (true, true)
    } else {
        (diff > 0.0, false)
    }
}

fn co_lord_pair(sign: Sign) -> Result<(Graha, Graha), Error> {
    match sign {
        Sign::Scorpio => Ok((Graha::Mars, Graha::Ketu)),
        Sign::Aquarius => Ok((Graha::Saturn, Graha::Rahu)),
        _ => Err(Error::Input(InputError::InvalidValue {
            field: "strength.sign",
            message: "co-lord strength is defined only for Scorpio and Aquarius",
        })),
    }
}

/// Сравнивает основного и дополнительного соуправителя Скорпиона или
/// Водолея с опциями Шадбалы по умолчанию.
///
/// Планетный управитель оценивается полной Шадбалой, узел — приведённой к
/// вирупам знаковой оценкой (`NODE_VIRUPAS_PER_POINT` за балл). При равенстве
/// выбирается основной управитель (Марс для Скорпиона, Сатурн для Водолея) и
/// [`CoLordStrength::tie_broken`] равен `true`.
///
/// # Ошибки
///
/// [`Error::Input`] с `field = "strength.sign"` для знаков, кроме Скорпиона и
/// Водолея; `strength.graha` при отсутствии одной из грах в карте;
/// `shadbala.*` при отсутствии любой из семи грах/некорректных опциях
/// Шадбалы.
pub fn co_lord_strength(chart: &VedicChart, sign: Sign) -> Result<CoLordStrength, Error> {
    co_lord_strength_with_options(chart, sign, &ShadbalaOptions::default())
}

/// Сравнивает основного и дополнительного соуправителя Скорпиона или
/// Водолея с явными опциями Шадбалы.
///
/// См. [`co_lord_strength`] и документацию модуля о модели сравнения.
///
/// # Ошибки
///
/// См. [`co_lord_strength`].
pub fn co_lord_strength_with_options(
    chart: &VedicChart,
    sign: Sign,
    shadbala_options: &ShadbalaOptions,
) -> Result<CoLordStrength, Error> {
    let (primary, co_lord) = co_lord_pair(sign)?;
    let primary_strength = graha_strength(chart, primary)?;
    let co_lord_strength = graha_strength(chart, co_lord)?;
    let computed = shadbala(chart, shadbala_options)?;
    let planet = computed
        .planet(primary)
        .expect("primary co-lord is always one of the seven Shadbala grahas");
    let primary_virupas = planet.total_virupas();
    let co_lord_virupas = f64::from(co_lord_strength.total()) * NODE_VIRUPAS_PER_POINT;
    let (primary_wins, tie_broken) = select_by_virupas(primary_virupas, co_lord_virupas);
    let selected = if primary_wins { primary } else { co_lord };
    Ok(CoLordStrength {
        sign,
        primary,
        co_lord,
        primary_strength,
        co_lord_strength,
        primary_shadbala: Some(planet.clone()),
        primary_virupas,
        co_lord_virupas,
        selected,
        tie_broken,
    })
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::*;
    use genitura_core::{Error, InputError};

    #[derive(Clone, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct CoLordStrengthRaw {
        sign: Sign,
        primary: Graha,
        co_lord: Graha,
        primary_strength: GrahaStrength,
        co_lord_strength: GrahaStrength,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        primary_shadbala: Option<PlanetShadbala>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        primary_virupas: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        co_lord_virupas: Option<f64>,
        selected: Graha,
        tie_broken: bool,
    }

    fn invalid(message: &'static str) -> Error {
        Error::Input(InputError::InvalidValue {
            field: "strength.co_lord",
            message,
        })
    }

    impl From<CoLordStrength> for CoLordStrengthRaw {
        fn from(value: CoLordStrength) -> Self {
            Self {
                sign: value.sign,
                primary: value.primary,
                co_lord: value.co_lord,
                primary_strength: value.primary_strength,
                co_lord_strength: value.co_lord_strength,
                primary_shadbala: value.primary_shadbala,
                primary_virupas: Some(value.primary_virupas),
                co_lord_virupas: Some(value.co_lord_virupas),
                selected: value.selected,
                tie_broken: value.tie_broken,
            }
        }
    }

    impl TryFrom<CoLordStrengthRaw> for CoLordStrength {
        type Error = Error;

        fn try_from(raw: CoLordStrengthRaw) -> Result<Self, Self::Error> {
            let (expected_primary, expected_co_lord) = co_lord_pair(raw.sign)?;
            if raw.primary != expected_primary || raw.co_lord != expected_co_lord {
                return Err(invalid(
                    "primary/co-lord do not match the sign pair for Scorpio/Aquarius",
                ));
            }
            if raw.primary_strength.graha() != raw.primary
                || raw.co_lord_strength.graha() != raw.co_lord
            {
                return Err(invalid(
                    "embedded strength breakdown does not match co-lord grahas",
                ));
            }
            if let Some(shadbala) = &raw.primary_shadbala {
                if shadbala.graha() != raw.primary {
                    return Err(invalid("Shadbala graha does not match primary co-lord"));
                }
                if let Some(primary_virupas) = raw.primary_virupas {
                    if !primary_virupas.is_finite()
                        || (primary_virupas - shadbala.total_virupas()).abs() > 1e-9
                    {
                        return Err(invalid(
                            "primary_virupas does not match embedded Shadbala total",
                        ));
                    }
                }
            }
            let primary_virupas = match (raw.primary_virupas, &raw.primary_shadbala) {
                (Some(value), _) => value,
                (None, Some(shadbala)) => shadbala.total_virupas(),
                (None, None) => {
                    // Совместимость со старым JSON без полей Шадбалы: обе
                    // стороны приводятся к вирупам через ту же константу.
                    f64::from(raw.primary_strength.total()) * NODE_VIRUPAS_PER_POINT
                }
            };
            let co_lord_virupas = raw.co_lord_virupas.unwrap_or_else(|| {
                f64::from(raw.co_lord_strength.total()) * NODE_VIRUPAS_PER_POINT
            });
            if !primary_virupas.is_finite() || !co_lord_virupas.is_finite() {
                return Err(invalid("effective co-lord virupas must be finite"));
            }
            let (primary_wins, tie_broken) = select_by_virupas(primary_virupas, co_lord_virupas);
            let selected = if primary_wins {
                raw.primary
            } else {
                raw.co_lord
            };
            if raw.selected != selected || raw.tie_broken != tie_broken {
                return Err(invalid(
                    "selected/tie_broken do not match effective virupas comparison",
                ));
            }
            Ok(CoLordStrength {
                sign: raw.sign,
                primary: raw.primary,
                co_lord: raw.co_lord,
                primary_strength: raw.primary_strength,
                co_lord_strength: raw.co_lord_strength,
                primary_shadbala: raw.primary_shadbala,
                primary_virupas,
                co_lord_virupas,
                selected,
                tie_broken,
            })
        }
    }

    impl serde::Serialize for CoLordStrength {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            CoLordStrengthRaw::from(self.clone()).serialize(serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CoLordStrength {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            let raw = CoLordStrengthRaw::deserialize(deserializer)?;
            CoLordStrength::try_from(raw).map_err(serde::de::Error::custom)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virupas_comparison_and_tie_break() {
        assert_eq!(select_by_virupas(420.0, 360.0), (true, false));
        assert_eq!(select_by_virupas(300.0, 420.0), (false, false));
        assert_eq!(select_by_virupas(360.0, 360.0), (true, true));
        assert_eq!(select_by_virupas(360.0, 360.0 + 1e-10), (true, true));
    }

    #[test]
    fn node_virupas_scale_is_explicit() {
        assert_eq!(NODE_VIRUPAS_PER_POINT, 60.0);
        assert_eq!(VIRUPAS_PER_RUPA, 60.0);
    }
}

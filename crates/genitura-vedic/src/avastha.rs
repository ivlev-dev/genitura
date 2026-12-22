//! Деептади-авастхи (дīptādi-avasthā) для семи грах.
//!
//! # Что реализовано
//!
//! Классический ряд состояний `dīptādi` (BPHS 45.7–10 и Phaladeepika
//! 3.18–19) в текстах и переводах перечисляется по-разному: в переводе
//! Сантханама названы восемь имён при обещанных девяти, а Phaladeepika
//! даёт более длинный ряд и иначе распределяет имена `Vikala`/`Kopa`.
//! Чтобы не смешивать редакции молча, здесь принята следующая **явная
//! модель** (все варианты перечисления [`DeeptadiAvastha`]):
//!
//! * **Состояния по знаку D-1** (приоритет: экзальтация → дебитация →
//!   мулатрикона/собственный знак → друг/нейтрал/враг):
//!   * `Deepta` — знак экзальтации (без учёта точного градуса, как и в
//!     [`crate::strength`]);
//!   * `Swastha` — собственный знак (мулатрикона также даёт `Swastha` и
//!     помечается [`AvasthaDignity::Moolatrikona`] по умолчанию; при
//!     `with_moolatrikona_as_swastha(false)` она помечается как `OwnSign` —
//!     для семи грах знак мулатриконы, кроме Тельца Луны, всё равно
//!     собственный, а Телец Луны сначала попадает в экзальтацию);
//!   * `Pramudita` — знак великого друга (адхимитры) при составной
//!     панчадха-дружбе;
//!   * `Santa` — дружественный знак;
//!   * `Deena` — нейтральный знак;
//!   * `Khala` — вражеский знак;
//!   * `Atikhala` — знак великого врага (адхишатру); расширение для
//!     полной лестницы панчадха-дружбы;
//!   * `Duhkhita` — знак дебитации (в BPHS 45 имя не названо, в
//!     Phaladeepika это «Atibhita/Heena»; добавлено, чтобы падение имело
//!     именованное состояние).
//! * **Аффликтующие/движенческие состояния** (накладываются поверх
//!   знаковой лестницы, как в классике состояния могут сосуществовать):
//!   * `Kopa` — сожжение Солнцем (BPHS 45.10: «eclipsed by the Sun»;
//!     используются те же орбисы [`CombustionPolicy::Standard`], что и в
//!     [`mod@crate::shadbala`], включая уменьшенные орбисы Меркурия/Венеры в
//!     ретроградном движении);
//!   * `Vikala` — соединение в одном знаке с естественным вредителем
//!     (Солнце, Марс, Сатурн; BPHS 45.9: «in the company of a malefic»;
//!     узлы в классической семичленной схеме не учитываются);
//!   * `Vakra` — ретроградное движение Марса–Сатурна (расширение:
//!     в Phaladeepika 9.20 ретроградность усиливает планету; здесь это
//!     отдельное состояние, включаемое опцией).
//!
//! # Приоритет правил
//!
//! В классике состояние по знаку и аффликция не взаимоисключающи; для
//! одного значения [`DeeptadiAvastha`] нужен детерминированный приоритет:
//!
//! * [`AvasthaPriority::AfflictionFirst`] (по умолчанию):
//!   `Kopa` → `Vikala` → `Vakra` → состояние по знаку. Сожжение важнее
//!   достоинства (Phaladeepika 3.4: даже экзальтированная планета слаба,
//!   если её лучи затмевает Солнце).
//! * [`AvasthaPriority::DignityFirst`]: состояние по знаку имеет
//!   приоритет, а сожжение/вредитель/ретроградность остаются в
//!   [`PlanetAvastha`] флагами.
//!
//! Полная картина всегда доступна в [`Avasthas`] / [`PlanetAvastha`]:
//! `avastha()` — выбранное основное состояние, `dignity()` — знаковая
//! ступень, `combustion()`/`combust()`, `retrograde()`/`retrograde_known()`,
//! `malefic_company()`.
//!
//! # Дружба и данные движения
//!
//! По умолчанию используется составная дружба (панчадха-майтри): естественная
//! дружба по таблицам [`crate::strength`] плюс временная по знакам D-1
//! (2, 3, 4, 10, 11, 12-й знак от планеты — временный друг; 1, 5, 6, 7, 8,
//! 9-й — временный враг). Опция [`AvasthaFriendship::Natural`] оставляет
//! только естественную дружбу; тогда состояния `Pramudita`/`Atikhala`
//! недостижимы.
//!
//! Ретроградность берётся из эфемеридных сведений точки
//! ([`VedicPoint::motion`] или отрицательная [`VedicPoint::speed_deg_per_day`];
//! для Солнца и Луны ретроградность не применяется). Если данных о движении
//! нет: [`RetrogradeMissingPolicy::Ignore`] (по умолчанию) считает планету
//! неретроградной, [`RetrogradeMissingPolicy::Error`] возвращает
//! [`Error::Input`] с полем `avastha.retrograde`.
//!
//! Узлы (Раху/Кету) в деептади-схему семи грах не входят: запрос для них
//! возвращает [`Error::Input`] с полем `avastha.graha`.

use genitura_core::{Error, HouseNumber, InputError, Motion, Sign};

use crate::chart::{VedicChart, VedicPoint};
use crate::drishti::Graha;
use crate::shadbala::{CombustionInfo, CombustionPolicy, SHADBALA_GRAHAS, combustion_info};
use crate::sign_index;
use crate::strength::{
    NaturalRelation, debilitation_sign, exaltation_sign, moolatrikona_sign, natural_relation,
    owns_sign, sign_lord,
};

/// Дружба, используемая для знаковой ступени деептади-авастхи.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AvasthaFriendship {
    /// Панчадха-майтри: естественная + временная дружба по D-1 (по умолчанию).
    #[default]
    Compound,
    /// Только естественная дружба (без временной).
    Natural,
}

/// Поведение, когда для ретроградности не хватает скорости/направления.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RetrogradeMissingPolicy {
    /// Считать планету неретроградной, выставив `retrograde_known = false`
    /// (по умолчанию).
    #[default]
    Ignore,
    /// Вернуть [`Error::Input`] с полем `avastha.retrograde`.
    Error,
}

/// Приоритет знаковой ступени и аффликций при выборе одного
/// [`DeeptadiAvastha`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AvasthaPriority {
    /// Сначала аффликции: сожжение → соединение с вредителем →
    /// ретроградность → знак (по умолчанию).
    #[default]
    AfflictionFirst,
    /// Сначала знак D-1; аффликции остаются флагами в [`PlanetAvastha`].
    DignityFirst,
}

/// Одно из состояний ряда деептади-авастх.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DeeptadiAvastha {
    /// Экзальтация (знак экзальтации).
    Deepta,
    /// Собственный знак или мулатрикона.
    Swastha,
    /// Знак великого друга (адхимитры).
    Pramudita,
    /// Дружественный знак.
    Santa,
    /// Нейтральный знак.
    Deena,
    /// Вражеский знак.
    Khala,
    /// Знак великого врага (адхишатру); расширение модели.
    Atikhala,
    /// Дебитация (падение).
    Duhkhita,
    /// Соединение с естественным вредителем (Солнце, Марс или Сатурн).
    Vikala,
    /// Сожжение Солнцем.
    Kopa,
    /// Ретроградное движение (расширение модели).
    Vakra,
}

impl DeeptadiAvastha {
    /// Все варианты в каноническом порядке.
    pub const ALL: [Self; 11] = [
        Self::Deepta,
        Self::Swastha,
        Self::Pramudita,
        Self::Santa,
        Self::Deena,
        Self::Khala,
        Self::Atikhala,
        Self::Duhkhita,
        Self::Vikala,
        Self::Kopa,
        Self::Vakra,
    ];

    /// Каноническое имя состояния.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Deepta => "Deepta",
            Self::Swastha => "Swastha",
            Self::Pramudita => "Pramudita",
            Self::Santa => "Santa",
            Self::Deena => "Deena",
            Self::Khala => "Khala",
            Self::Atikhala => "Atikhala",
            Self::Duhkhita => "Duhkhita",
            Self::Vikala => "Vikala",
            Self::Kopa => "Kopa",
            Self::Vakra => "Vakra",
        }
    }
}

/// Знаковая ступень планеты (полная лестница панчадха-дружбы и
/// экзальтация/дебитация).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AvasthaDignity {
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

impl AvasthaDignity {
    /// Каноническое имя ступени.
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

    fn avastha(self) -> DeeptadiAvastha {
        match self {
            Self::Exalted => DeeptadiAvastha::Deepta,
            Self::Moolatrikona | Self::OwnSign => DeeptadiAvastha::Swastha,
            Self::GreatFriend => DeeptadiAvastha::Pramudita,
            Self::Friend => DeeptadiAvastha::Santa,
            Self::Neutral => DeeptadiAvastha::Deena,
            Self::Enemy => DeeptadiAvastha::Khala,
            Self::GreatEnemy => DeeptadiAvastha::Atikhala,
            Self::Debilitated => DeeptadiAvastha::Duhkhita,
        }
    }
}

/// Опции расчёта деептади-авастх.
///
/// Поля приватные; используйте [`Default`]/[`AvasthaOptions::new`] и
/// `with_*`-сеттеры.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct AvasthaOptions {
    combustion_policy: CombustionPolicy,
    friendship: AvasthaFriendship,
    moolatrikona_as_swastha: bool,
    malefic_company: bool,
    retrograde_state: bool,
    missing_retrograde: RetrogradeMissingPolicy,
    priority: AvasthaPriority,
}

impl Default for AvasthaOptions {
    fn default() -> Self {
        Self {
            combustion_policy: CombustionPolicy::Standard,
            friendship: AvasthaFriendship::Compound,
            moolatrikona_as_swastha: true,
            malefic_company: true,
            retrograde_state: true,
            missing_retrograde: RetrogradeMissingPolicy::Ignore,
            priority: AvasthaPriority::AfflictionFirst,
        }
    }
}

impl From<&AvasthaOptions> for AvasthaOptions {
    fn from(value: &AvasthaOptions) -> Self {
        *value
    }
}

impl AvasthaOptions {
    /// Опции по умолчанию (см. документацию модуля).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Политика сожжения.
    #[must_use]
    pub fn combustion_policy(self) -> CombustionPolicy {
        self.combustion_policy
    }

    /// Задаёт политику сожжения.
    #[must_use]
    pub fn with_combustion_policy(mut self, policy: CombustionPolicy) -> Self {
        self.combustion_policy = policy;
        self
    }

    /// Используемая дружба.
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

    /// Помечается ли знак мулатриконы как [`AvasthaDignity::Moolatrikona`]
    /// (по умолчанию да; иначе — как [`AvasthaDignity::OwnSign`]).
    #[must_use]
    pub fn moolatrikona_as_swastha(self) -> bool {
        self.moolatrikona_as_swastha
    }

    /// Управляет различением мулатриконы и собственного знака в
    /// [`PlanetAvastha::dignity`] (состояние `Swastha` сохраняется).
    #[must_use]
    pub fn with_moolatrikona_as_swastha(mut self, value: bool) -> Self {
        self.moolatrikona_as_swastha = value;
        self
    }

    /// Учитывается ли соединение с естественным вредителем (`Vikala`).
    #[must_use]
    pub fn malefic_company(self) -> bool {
        self.malefic_company
    }

    /// Включает/отключает состояние `Vikala`.
    #[must_use]
    pub fn with_malefic_company(mut self, value: bool) -> Self {
        self.malefic_company = value;
        self
    }

    /// Учитывается ли ретроградность (`Vakra`).
    #[must_use]
    pub fn retrograde_state(self) -> bool {
        self.retrograde_state
    }

    /// Включает/отключает состояние `Vakra`.
    #[must_use]
    pub fn with_retrograde_state(mut self, value: bool) -> Self {
        self.retrograde_state = value;
        self
    }

    /// Поведение при отсутствии данных скорости/направления.
    #[must_use]
    pub fn missing_retrograde(self) -> RetrogradeMissingPolicy {
        self.missing_retrograde
    }

    /// Задаёт поведение при отсутствии данных движения.
    #[must_use]
    pub fn with_missing_retrograde(mut self, policy: RetrogradeMissingPolicy) -> Self {
        self.missing_retrograde = policy;
        self
    }

    /// Приоритет правил.
    #[must_use]
    pub fn priority(self) -> AvasthaPriority {
        self.priority
    }

    /// Задаёт приоритет правил.
    #[must_use]
    pub fn with_priority(mut self, priority: AvasthaPriority) -> Self {
        self.priority = priority;
        self
    }
}

/// Деептади-авастха одной грахи с раскрытием факторов.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PlanetAvastha {
    graha: Graha,
    sign: Sign,
    house: HouseNumber,
    dignity: AvasthaDignity,
    avastha: DeeptadiAvastha,
    combust: bool,
    combustion: Option<CombustionInfo>,
    retrograde: bool,
    retrograde_known: bool,
    malefic_company: bool,
}

impl PlanetAvastha {
    /// Граха.
    #[must_use]
    pub fn graha(&self) -> Graha {
        self.graha
    }

    /// Знак D-1.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Целознаковый дом от Лагны.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Знаковая ступень (достоинство).
    #[must_use]
    pub fn dignity(&self) -> AvasthaDignity {
        self.dignity
    }

    /// Выбранное основное состояние по приоритету опций.
    #[must_use]
    pub fn avastha(&self) -> DeeptadiAvastha {
        self.avastha
    }

    /// Сожжена ли граха (при включённой политике сожжения).
    #[must_use]
    pub fn combust(&self) -> bool {
        self.combust
    }

    /// Подробности сожжения; `None` для Солнца и при `Disabled`.
    #[must_use]
    pub fn combustion(&self) -> Option<CombustionInfo> {
        self.combustion
    }

    /// Ретроградна ли граха по доступным данным.
    #[must_use]
    pub fn retrograde(&self) -> bool {
        self.retrograde
    }

    /// Были ли доступны данные о движении (скорость или `Motion`).
    #[must_use]
    pub fn retrograde_known(&self) -> bool {
        self.retrograde_known
    }

    /// Есть ли соединение с естественным вредителем.
    #[must_use]
    pub fn malefic_company(&self) -> bool {
        self.malefic_company
    }
}

/// Деептади-авастхи всех семи грах.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Avasthas {
    options: AvasthaOptions,
    planets: [PlanetAvastha; 7],
}

impl Avasthas {
    /// Использованные опции.
    #[must_use]
    pub fn options(&self) -> AvasthaOptions {
        self.options
    }

    /// Все семь результатов в порядке [`SHADBALA_GRAHAS`].
    #[must_use]
    pub fn planets(&self) -> &[PlanetAvastha; 7] {
        &self.planets
    }

    /// Итератор по семи результатам в порядке [`SHADBALA_GRAHAS`].
    pub fn iter(&self) -> impl Iterator<Item = &PlanetAvastha> {
        self.planets.iter()
    }

    /// Результат для грахи; для узлов — `None`.
    #[must_use]
    pub fn planet(&self, graha: Graha) -> Option<&PlanetAvastha> {
        self.planets.iter().find(|planet| planet.graha == graha)
    }

    /// Основная авастха грахи; для узлов — `None`.
    #[must_use]
    pub fn avastha(&self, graha: Graha) -> Option<DeeptadiAvastha> {
        self.planet(graha).map(PlanetAvastha::avastha)
    }
}

fn find_graha_point(chart: &VedicChart, graha: Graha) -> Option<&VedicPoint> {
    chart
        .points()
        .iter()
        .find(|point| point.graha() == Some(graha))
}

fn validate_graha(graha: Graha) -> Result<(), Error> {
    if graha.is_node() {
        return Err(Error::Input(InputError::InvalidValue {
            field: "avastha.graha",
            message: "deeptadi avastha is defined only for the seven grahas",
        }));
    }
    Ok(())
}

fn is_retrograde_candidate(graha: Graha) -> bool {
    matches!(
        graha,
        Graha::Mars | Graha::Mercury | Graha::Jupiter | Graha::Venus | Graha::Saturn
    )
}

fn retrograde_state(
    graha: Graha,
    point: &VedicPoint,
    options: AvasthaOptions,
) -> Result<(bool, bool), Error> {
    let known = point.motion().is_some() || point.speed_deg_per_day().is_some();
    if !is_retrograde_candidate(graha) {
        return Ok((false, known));
    }
    let retrograde = point.motion() == Some(Motion::Retrograde)
        || point.speed_deg_per_day().is_some_and(|speed| speed < 0.0);
    if !known
        && options.retrograde_state()
        && options.missing_retrograde() == RetrogradeMissingPolicy::Error
    {
        return Err(Error::Input(InputError::InvalidValue {
            field: "avastha.retrograde",
            message: "speed/motion data is missing for retrograde avastha",
        }));
    }
    Ok((retrograde, known))
}

pub(crate) fn temporary_friend(graha_sign: Sign, lord_sign: Sign) -> bool {
    let offset = (sign_index(lord_sign) + 12 - sign_index(graha_sign)) % 12;
    // Дома 2, 3, 4, 10, 11, 12 от планеты — временные друзья;
    // 1, 5, 6, 7, 8, 9 — временные враги.
    matches!(offset, 1 | 2 | 3 | 9 | 10 | 11)
}

fn compound_dignity(graha: Graha, sign: Sign, chart: &VedicChart) -> Result<AvasthaDignity, Error> {
    if exaltation_sign(graha) == Some(sign) {
        return Ok(AvasthaDignity::Exalted);
    }
    if debilitation_sign(graha) == Some(sign) {
        return Ok(AvasthaDignity::Debilitated);
    }
    if moolatrikona_sign(graha) == Some(sign) {
        return Ok(AvasthaDignity::Moolatrikona);
    }
    if owns_sign(graha, sign) {
        return Ok(AvasthaDignity::OwnSign);
    }
    let lord = sign_lord(sign);
    if lord == graha {
        return Ok(AvasthaDignity::OwnSign);
    }
    let Some(lord_point) = find_graha_point(chart, lord) else {
        return Err(Error::Input(InputError::InvalidValue {
            field: "avastha.graha",
            message: "sign lord is missing for compound friendship",
        }));
    };
    let natural = natural_relation(graha, lord);
    let temp_friend = temporary_friend(sign, lord_point.sign());
    Ok(match (natural, temp_friend) {
        (NaturalRelation::Friend, true) => AvasthaDignity::GreatFriend,
        (NaturalRelation::Friend, false) | (NaturalRelation::Enemy, true) => {
            AvasthaDignity::Neutral
        }
        (NaturalRelation::Neutral, true) => AvasthaDignity::Friend,
        (NaturalRelation::Neutral, false) => AvasthaDignity::Enemy,
        (NaturalRelation::Enemy, false) => AvasthaDignity::GreatEnemy,
    })
}

fn natural_dignity(graha: Graha, sign: Sign) -> Result<AvasthaDignity, Error> {
    if exaltation_sign(graha) == Some(sign) {
        return Ok(AvasthaDignity::Exalted);
    }
    if debilitation_sign(graha) == Some(sign) {
        return Ok(AvasthaDignity::Debilitated);
    }
    if moolatrikona_sign(graha) == Some(sign) {
        return Ok(AvasthaDignity::Moolatrikona);
    }
    if owns_sign(graha, sign) {
        return Ok(AvasthaDignity::OwnSign);
    }
    let lord = sign_lord(sign);
    if lord == graha {
        return Ok(AvasthaDignity::OwnSign);
    }
    Ok(match natural_relation(graha, lord) {
        NaturalRelation::Friend => AvasthaDignity::Friend,
        NaturalRelation::Neutral => AvasthaDignity::Neutral,
        NaturalRelation::Enemy => AvasthaDignity::Enemy,
    })
}

fn dignity_for(
    graha: Graha,
    sign: Sign,
    chart: &VedicChart,
    options: AvasthaOptions,
) -> Result<AvasthaDignity, Error> {
    let raw = match options.friendship() {
        AvasthaFriendship::Compound => compound_dignity(graha, sign, chart)?,
        AvasthaFriendship::Natural => natural_dignity(graha, sign)?,
    };
    if !options.moolatrikona_as_swastha() && raw == AvasthaDignity::Moolatrikona {
        // Без привилегии мулатриконы знак оценивается по отношению к
        // его управителю (для большинства планет это всё равно свой знак,
        // кроме Луны в Тельце).
        return match options.friendship() {
            AvasthaFriendship::Compound => compound_relation_dignity(graha, sign, chart),
            AvasthaFriendship::Natural => natural_relation_dignity(graha, sign),
        };
    }
    Ok(raw)
}

fn compound_relation_dignity(
    graha: Graha,
    sign: Sign,
    chart: &VedicChart,
) -> Result<AvasthaDignity, Error> {
    let lord = sign_lord(sign);
    if lord == graha || owns_sign(graha, sign) {
        return Ok(AvasthaDignity::OwnSign);
    }
    let Some(lord_point) = find_graha_point(chart, lord) else {
        return Err(Error::Input(InputError::InvalidValue {
            field: "avastha.graha",
            message: "sign lord is missing for compound friendship",
        }));
    };
    let natural = natural_relation(graha, lord);
    let temp_friend = temporary_friend(sign, lord_point.sign());
    Ok(match (natural, temp_friend) {
        (NaturalRelation::Friend, true) => AvasthaDignity::GreatFriend,
        (NaturalRelation::Friend, false) | (NaturalRelation::Enemy, true) => {
            AvasthaDignity::Neutral
        }
        (NaturalRelation::Neutral, true) => AvasthaDignity::Friend,
        (NaturalRelation::Neutral, false) => AvasthaDignity::Enemy,
        (NaturalRelation::Enemy, false) => AvasthaDignity::GreatEnemy,
    })
}

fn natural_relation_dignity(graha: Graha, sign: Sign) -> Result<AvasthaDignity, Error> {
    let lord = sign_lord(sign);
    if lord == graha || owns_sign(graha, sign) {
        return Ok(AvasthaDignity::OwnSign);
    }
    Ok(match natural_relation(graha, lord) {
        NaturalRelation::Friend => AvasthaDignity::Friend,
        NaturalRelation::Neutral => AvasthaDignity::Neutral,
        NaturalRelation::Enemy => AvasthaDignity::Enemy,
    })
}

fn compute_planet(
    chart: &VedicChart,
    graha: Graha,
    options: AvasthaOptions,
) -> Result<PlanetAvastha, Error> {
    validate_graha(graha)?;
    let point = find_graha_point(chart, graha).ok_or(Error::Input(InputError::InvalidValue {
        field: "avastha.graha",
        message: "graha is missing in chart",
    }))?;
    let sign = point.sign();
    let house = point.house();
    let dignity = dignity_for(graha, sign, chart, options)?;
    let (retrograde, retrograde_known) = retrograde_state(graha, point, options)?;

    let sun_lon = if options.combustion_policy() == CombustionPolicy::Disabled
        || graha == Graha::Sun
    {
        None
    } else {
        let sun =
            find_graha_point(chart, Graha::Sun).ok_or(Error::Input(InputError::InvalidValue {
                field: "avastha.sun",
                message: "Sun is missing in chart for combustion",
            }))?;
        Some(sun.longitude().degrees())
    };
    let combustion = match (graha, sun_lon) {
        (Graha::Sun, _) | (_, None) => None,
        (_, Some(sun_lon)) => combustion_info(
            graha,
            sun_lon,
            point.longitude().degrees(),
            retrograde,
            options.combustion_policy(),
        ),
    };
    let combust = combustion.is_some_and(|info| info.is_combust());

    let malefic_company = options.malefic_company() && {
        let mut found = false;
        for malefic in [Graha::Sun, Graha::Mars, Graha::Saturn] {
            if malefic == graha {
                continue;
            }
            if chart.graha_sign(malefic) == Some(sign) {
                found = true;
                break;
            }
        }
        found
    };

    let sign_state = dignity.avastha();
    let avastha = match options.priority() {
        AvasthaPriority::DignityFirst => sign_state,
        AvasthaPriority::AfflictionFirst => {
            if combust {
                DeeptadiAvastha::Kopa
            } else if malefic_company {
                DeeptadiAvastha::Vikala
            } else if options.retrograde_state() && retrograde {
                DeeptadiAvastha::Vakra
            } else {
                sign_state
            }
        }
    };

    Ok(PlanetAvastha {
        graha,
        sign,
        house,
        dignity,
        avastha,
        combust,
        combustion,
        retrograde,
        retrograde_known,
        malefic_company,
    })
}

/// Считает деептади-авастху одной из семи грах.
///
/// # Ошибки
///
/// [`Error::Input`] с полем `avastha.graha`, если граха — узел или
/// отсутствует в карте; `avastha.sun` — если для сожжения нужен, но
/// отсутствует в карте; `avastha.retrograde` — если требуется
/// [`RetrogradeMissingPolicy::Error`] и нет данных движения.
pub fn deeptadi_avastha(
    chart: &VedicChart,
    graha: Graha,
    options: &AvasthaOptions,
) -> Result<DeeptadiAvastha, Error> {
    Ok(compute_planet(chart, graha, *options)?.avastha())
}

/// Считает деептади-авастхи всех семи грах в порядке
/// [`SHADBALA_GRAHAS`].
///
/// # Ошибки
///
/// См. [`deeptadi_avastha`]: если хотя бы одна из семи грах отсутствует
/// или данных движения недостаточно при строгой политике, возвращается
/// ошибка.
pub fn avasthas(chart: &VedicChart, options: &AvasthaOptions) -> Result<Avasthas, Error> {
    let options = *options;
    let mut planets = Vec::with_capacity(7);
    for graha in SHADBALA_GRAHAS {
        planets.push(compute_planet(chart, graha, options)?);
    }
    let planets: [PlanetAvastha; 7] = planets
        .try_into()
        .expect("SHADBALA_GRAHAS always produces seven results");
    Ok(Avasthas { options, planets })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avastha_names_and_progressions() {
        for value in DeeptadiAvastha::ALL {
            assert!(!value.name().is_empty());
        }
        for value in [
            AvasthaDignity::Exalted,
            AvasthaDignity::Moolatrikona,
            AvasthaDignity::OwnSign,
            AvasthaDignity::GreatFriend,
            AvasthaDignity::Friend,
            AvasthaDignity::Neutral,
            AvasthaDignity::Enemy,
            AvasthaDignity::GreatEnemy,
            AvasthaDignity::Debilitated,
        ] {
            assert!(!value.name().is_empty());
        }
        assert_eq!(DeeptadiAvastha::Deepta.name(), "Deepta");
    }

    #[test]
    fn temporary_friendship_house_sets() {
        // Овен -> знаки 2,3,4,10,11,12 от него: Ta, Ge, Cn, Cp, Aq, Pi.
        for (offset, sign) in [
            (1_u8, Sign::Taurus),
            (2, Sign::Gemini),
            (3, Sign::Cancer),
            (9, Sign::Capricorn),
            (10, Sign::Aquarius),
            (11, Sign::Pisces),
        ] {
            assert_eq!(sign_index(sign), offset);
            assert!(temporary_friend(Sign::Aries, sign));
        }
        for sign in [
            Sign::Aries,
            Sign::Leo,
            Sign::Virgo,
            Sign::Libra,
            Sign::Scorpio,
            Sign::Sagittarius,
        ] {
            assert!(!temporary_friend(Sign::Aries, sign));
        }
    }
}

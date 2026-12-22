//! Йоги (yogas) по целознаковой сидерической карте D-1.
//!
//! Модуль возвращает **только обнаруженные** йоги в детерминированном
//! порядке. Все расчёты опираются на [`VedicChart`]: знаки D-1, целознаковые
//! дома от Лагны (Whole Sign), граха-дришти из карты (схема узлов — из
//! `VedicOptions`) и, для Budhaditya, стандартные орбисы сожжения из
//! [`mod@crate::shadbala`].
//!
//! # Реализованные йоги и правила
//!
//! * **Панча-Махапуруша**: `Ruchaka` (Марс), `Bhadra` (Меркурий),
//!   `Hamsa` (Юпитер), `Malavya` (Венера), `Sasa` (Сатурн) — граха в
//!   кендре от Лагны (`1/4/7/10`) и в собственном, экзальтированном или
//!   мулатриконном знаке. Включение экзальтации и мулатриконы —
//!   отдельные опции (по умолчанию обе включены). Точные градусы
//!   экзальтации/мулатриконы не проверяются (знаковая модель).
//! * **Gajakesari** — Юпитер в кендре от Луны (`1/4/7/10`, включая
//!   соединение). Дополнительные условия силы Юпитера не проверяются.
//! * **Budhaditya** — Солнце и Меркурий в одном знаке; по умолчанию
//!   требуется несожжённый Меркурий (стандартные орбисы Шадбалы 14°,
//!   для ретроградного Меркурия 12° по данным эфемерид карты). Отмена —
//!   [`YogaOptions::with_budhaditya_require_uncombust_mercury`].
//! * **ChandraMangala** — Луна и Марс в одном знаке.
//! * **Sunapha / Anapha / Durudhura / Kemadruma** — от Луны, считая только
//!   грах без Солнца и без Луны (узлы — при `include_nodes`, по умолчанию
//!   нет): планеты во 2-м от Луны → `Sunapha`, в 12-м → `Anapha`, в обоих
//!   → `Durudhura` (отдельные Sunapha/Anapha при этом не выдаются).
//!   `Kemadruma`: нет планет ни во 2-м, ни в 12-м от Луны и нет планет
//!   вместе с Луной (кроме Солнца). Отмена (`kemadruma_cancellation`,
//!   по умолчанию включена): Луна в кендре от Лагны; любая граха в кендре
//!   от Луны; Луна в своём/экзальтационном/мулатриконном знаке; Юпитер
//!   соединён с Луной или аспектирует её знак.
//! * **Vesi / Vasi / Ubhayachari** — планеты (без Солнца и Луны; узлы при
//!   `include_nodes`) во 2-м от Солнца (`Vesi`), в 12-м (`Vasi`), в обоих
//!   (`Ubhayachari`; отдельные Vesi/Vasi не выдаются).
//! * **RajaYoga** — связь управителя кендры (`1/4/7/10`) и управителя
//!   триконы (`1/5/9`): соединение в одном знаке, взаимный полный
//!   аспект (по дришти карты) или обмен знаками (первый стоит в знаке
//!   дома второго, и наоборот). Пары с одним и тем же управителем
//!   (йогакарака) и «скрещённое» положение без связи не выдаются;
//!   соуправители Скорпиона/Водолея не используются — только основные
//!   управители (Марс/Сатурн). Набор типов связи настраивается
//!   [`YogaConnectionOptions`].
//! * **DhanaYoga** — связь управителей домов богатства `2/5/9/11`
//!   (разные управители; соединение/взаимный аспект/обмен знаками,
//!   типография та же, что у RajaYoga; свои опции связи).
//! * **ViparitaRajaYoga** — по Phaladeepika 6.57: `Harsha` — управитель
//!   6-го в дустхане (`6/8/12`), `Sarala` — управитель 8-го в дустхане,
//!   `Vimala` — управитель 12-го в дустхане (включая собственный дом).
//!   Дополнительно (опция `viparita_include_associations`, по умолчанию
//!   включена) — связь между разными управителями дустхан (`6/8/12`);
//!   условие изоляции из Uttarakalamrita не проверяется и явно помечено
//!   в `notes`. Вариант Harsha/Sarala/Vimala указывается в описании и
//!   `notes`.
//! * **Amala** — в 10-м доме от Лагны или от Луны находятся только
//!   естественно благотворные грахи (Луна, Меркурий, Юпитер, Венера) и
//!   хотя бы одна из них; вредители (Солнце, Марс, Сатурн; узлы — при
//!   `include_nodes`) в этом знаке отсутствуют. Если 10-е от Лагны и
//!   Луны совпадают, выдаётся одна запись с указанием обеих опор.
//! * **Saraswati** — Венера, Юпитер и Меркурий в кендре, триконе или
//!   2-м доме (`1/2/4/5/7/9/10`). По умолчанию (Phaladeepika 6.26)
//!   дополнительно требуется Юпитер в собственном, экзальтированном,
//!   мулатриконном или дружественном знаке (естественная дружба);
//!   отключается опцией.
//! * **Lakshmi** — по умолчанию (`LakshmiScheme::Phaladeepika`):
//!   управитель 9-го и Венера оба в собственном/экзальтационном/
//!   мулатриконном знаке и оба в кендре или триконе (`1/4/5/7/9/10`).
//!   `LakshmiScheme::Bphs36` — управитель 9-го в кендре (`1/4/7/10`) и
//!   в собственном/экзальтационном/мулатриконном знаке; сила Лагнеши
//!   в этой упрощённой реализации не оценивается (отдельный слой
//!   Шадбалы) — это помечено в `notes`.
//! * **Chatussagara** — заняты все четыре кендры (`1/4/7/10`) хотя бы
//!   одной грахой. Опция `chatussagara_require_all_planets_in_kendras`
//!   требует, чтобы все учтённые грахи (семь, плюс узлы при
//!   `include_nodes`) находились в кендрах.
//! * **KalaSarpa** — все семь грах строго по одну сторону оси
//!   Раху–Кету (в открытой полуокружности между долготами узлов).
//!   **Спорная/современная йога**: в BPHS и Phaladeepika не найдена,
//!   поэтому по умолчанию выключена
//!   (`include_kala_sarpa = false`); при включении в `notes` ставится
//!   предупреждение. Планеты на оси не допускаются; Лагна не
//!   проверяется.
//!
//! # Что сознательно не реализовано
//!
//! Полный набор 32 Набхаса-йог, все 66/30 иных йог обмена (Phaladeepika
//! 6.32), Нeecha-Bhanga, Гаджа-Кесари с дополнительными условиями силы,
//! Панча-Махапуруша с дробными варгами, арудха-лагна/каракамша-йоги,
//! йоги с учётом точных градусов/орбисов (кроме сожжения Меркурия),
//! йоги от Луны в варгах и т. п. — не реализованы.
//!
//! # Узлы и аспекты
//!
//! По умолчанию узлы не считаются занимающими знаки для правил занятия
//! домов (Sunapha, Amala, Chatussagara и т. д.): `include_nodes = false`.
//! Аспектные связи Raja/Dhana/Viparita считаются по полным граха-дришти
//! семи грах из карты (схема узлов из `VedicOptions` на эти связи не
//! влияет, поскольку управители домов — всегда семь грах). Общую
//! аспектную связь можно выключить опцией `include_aspects = false`
//! (остаются соединение и обмен). Для KalaSarpa узлы всегда задают ось.
//!
//! # Детерминизм и serde
//!
//! Все `grahas` в [`YogaOccurrence`] отсортированы по каноническому
//! порядку [`Graha::ALL`], `houses` — по возрастанию, `signs` — по
//! зодиакальному порядку; повторяющиеся элементы удалены. Список
//! `occurrences` отсортирован по `(kind, grahas, houses, signs,
//! connection, description, notes)`. При десериализации проверяются
//! `schema_version` ([`YOGA_REPORT_SCHEMA_VERSION`]), сортировка и
//! отсутствие дублей; некорректный JSON отклоняется с [`Error::Input`].

use std::cmp::Ordering;

#[cfg(feature = "serde")]
use genitura_core::InputError;
use genitura_core::{Error, HouseNumber, Motion, Sign};

use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::shadbala::{CombustionPolicy, SHADBALA_GRAHAS, combustion_info};
use crate::strength::{
    GrahaDignity, dignity_in_sign, exaltation_sign, is_natural_benefic, moolatrikona_sign,
    owns_sign, sign_lord,
};

const TOLERANCE: f64 = 1e-9;

/// Версия схемы serde-отчёта [`YogaReport`].
pub const YOGA_REPORT_SCHEMA_VERSION: u32 = 1;

/// Вид йоги. Порядок вариантов — канонический порядок выдачи.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum YogaKind {
    /// Панча-Махапуруша: Марс.
    Ruchaka,
    /// Панча-Махапуруша: Меркурий.
    Bhadra,
    /// Панча-Махапуруша: Юпитер.
    Hamsa,
    /// Панча-Махапуруша: Венера.
    Malavya,
    /// Панча-Махапуруша: Сатурн.
    Sasa,
    /// Юпитер в кендре от Луны.
    Gajakesari,
    /// Солнце и Меркурий в одном знаке.
    Budhaditya,
    /// Луна и Марс в одном знаке.
    ChandraMangala,
    /// Планеты во 2-м от Луны.
    Sunapha,
    /// Планеты в 12-м от Луны.
    Anapha,
    /// Планеты и во 2-м, и в 12-м от Луны.
    Durudhura,
    /// Нет планет во 2-м/12-м и с Луной (кроме Солнца).
    Kemadruma,
    /// Планеты во 2-м от Солнца.
    Vesi,
    /// Планеты в 12-м от Солнца.
    Vasi,
    /// Планеты и во 2-м, и в 12-м от Солнца.
    Ubhayachari,
    /// Связь управителей кендры и триконы.
    RajaYoga,
    /// Связь управителей домов богатства 2/5/9/11.
    DhanaYoga,
    /// Viparita Raja Yoga (Harsha/Sarala/Vimala и ассоциации дустхан).
    ViparitaRajaYoga,
    /// Только благотворные в 10-м от Лагны или Луны.
    Amala,
    /// Венера, Юпитер и Меркурий в кендре/триконе/2-м.
    Saraswati,
    /// Управитель 9-го (и Венера) в сильном положении.
    Lakshmi,
    /// Заняты все четыре кендры.
    Chatussagara,
    /// Все семь грах по одну сторону оси Раху–Кету (спорная).
    KalaSarpa,
}

impl YogaKind {
    /// Все виды йог в каноническом порядке.
    pub const ALL: [Self; 23] = [
        Self::Ruchaka,
        Self::Bhadra,
        Self::Hamsa,
        Self::Malavya,
        Self::Sasa,
        Self::Gajakesari,
        Self::Budhaditya,
        Self::ChandraMangala,
        Self::Sunapha,
        Self::Anapha,
        Self::Durudhura,
        Self::Kemadruma,
        Self::Vesi,
        Self::Vasi,
        Self::Ubhayachari,
        Self::RajaYoga,
        Self::DhanaYoga,
        Self::ViparitaRajaYoga,
        Self::Amala,
        Self::Saraswati,
        Self::Lakshmi,
        Self::Chatussagara,
        Self::KalaSarpa,
    ];

    /// Каноническое имя вида.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Ruchaka => "Ruchaka",
            Self::Bhadra => "Bhadra",
            Self::Hamsa => "Hamsa",
            Self::Malavya => "Malavya",
            Self::Sasa => "Sasa",
            Self::Gajakesari => "Gajakesari",
            Self::Budhaditya => "Budhaditya",
            Self::ChandraMangala => "ChandraMangala",
            Self::Sunapha => "Sunapha",
            Self::Anapha => "Anapha",
            Self::Durudhura => "Durudhura",
            Self::Kemadruma => "Kemadruma",
            Self::Vesi => "Vesi",
            Self::Vasi => "Vasi",
            Self::Ubhayachari => "Ubhayachari",
            Self::RajaYoga => "RajaYoga",
            Self::DhanaYoga => "DhanaYoga",
            Self::ViparitaRajaYoga => "ViparitaRajaYoga",
            Self::Amala => "Amala",
            Self::Saraswati => "Saraswati",
            Self::Lakshmi => "Lakshmi",
            Self::Chatussagara => "Chatussagara",
            Self::KalaSarpa => "KalaSarpa",
        }
    }
}

/// Тип связи между грахами (или управителями домов).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum YogaConnection {
    /// Соединение в одном знаке.
    Conjunction,
    /// Взаимный полный граха-аспект.
    MutualAspect,
    /// Взаимный обмен знаками домов.
    Exchange,
}

impl YogaConnection {
    /// Каноническое имя связи.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Conjunction => "conjunction",
            Self::MutualAspect => "mutual aspect",
            Self::Exchange => "exchange",
        }
    }
}

/// Набор разрешённых типов связи для Raja/Dhana/Viparita.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct YogaConnectionOptions {
    conjunction: bool,
    mutual_aspect: bool,
    exchange: bool,
}

impl Default for YogaConnectionOptions {
    fn default() -> Self {
        Self {
            conjunction: true,
            mutual_aspect: true,
            exchange: true,
        }
    }
}

impl From<&YogaConnectionOptions> for YogaConnectionOptions {
    fn from(value: &YogaConnectionOptions) -> Self {
        *value
    }
}

impl YogaConnectionOptions {
    /// Все три типа связи включены.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Разрешено ли соединение.
    #[must_use]
    pub fn conjunction(self) -> bool {
        self.conjunction
    }

    /// Управляет соединением.
    #[must_use]
    pub fn with_conjunction(mut self, enabled: bool) -> Self {
        self.conjunction = enabled;
        self
    }

    /// Разрешён ли взаимный аспект.
    #[must_use]
    pub fn mutual_aspect(self) -> bool {
        self.mutual_aspect
    }

    /// Управляет взаимным аспектом.
    #[must_use]
    pub fn with_mutual_aspect(mut self, enabled: bool) -> Self {
        self.mutual_aspect = enabled;
        self
    }

    /// Разрешён ли обмен знаками.
    #[must_use]
    pub fn exchange(self) -> bool {
        self.exchange
    }

    /// Управляет обменом знаками.
    #[must_use]
    pub fn with_exchange(mut self, enabled: bool) -> Self {
        self.exchange = enabled;
        self
    }

    /// Разрешён ли указанный тип связи.
    #[must_use]
    pub fn allows(self, connection: YogaConnection) -> bool {
        match connection {
            YogaConnection::Conjunction => self.conjunction,
            YogaConnection::MutualAspect => self.mutual_aspect,
            YogaConnection::Exchange => self.exchange,
        }
    }
}

/// Правило Lakshmi-йоги.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LakshmiScheme {
    /// Phaladeepika 6.21: управитель 9-го и Венера в собственном/
    /// экзальтационном знаке в кендре или триконе (по умолчанию).
    #[default]
    Phaladeepika,
    /// BPHS 36.27 в упрощении: управитель 9-го в кендре в собственном/
    /// экзальтационном/мулатриконном знаке; сила Лагнеши не проверяется.
    Bphs36,
}

/// Опции расчёта йог.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct YogaOptions {
    mahapurusha_include_exaltation: bool,
    mahapurusha_include_moolatrikona: bool,
    budhaditya_require_uncombust_mercury: bool,
    kemadruma_cancellation: bool,
    include_nodes: bool,
    include_aspects: bool,
    raja_connections: YogaConnectionOptions,
    dhana_connections: YogaConnectionOptions,
    viparita_include_associations: bool,
    viparita_connections: YogaConnectionOptions,
    saraswati_require_jupiter_dignity: bool,
    lakshmi_scheme: LakshmiScheme,
    chatussagara_require_all_planets_in_kendras: bool,
    include_kala_sarpa: bool,
}

impl Default for YogaOptions {
    fn default() -> Self {
        Self {
            mahapurusha_include_exaltation: true,
            mahapurusha_include_moolatrikona: true,
            budhaditya_require_uncombust_mercury: true,
            kemadruma_cancellation: true,
            include_nodes: false,
            include_aspects: true,
            raja_connections: YogaConnectionOptions::default(),
            dhana_connections: YogaConnectionOptions::default(),
            viparita_include_associations: true,
            viparita_connections: YogaConnectionOptions::default(),
            saraswati_require_jupiter_dignity: true,
            lakshmi_scheme: LakshmiScheme::default(),
            chatussagara_require_all_planets_in_kendras: false,
            include_kala_sarpa: false,
        }
    }
}

impl From<&YogaOptions> for YogaOptions {
    fn from(value: &YogaOptions) -> Self {
        *value
    }
}

impl YogaOptions {
    /// Опции по умолчанию (см. документацию модуля).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Учитывается ли экзальтация для Панча-Махапуруши.
    #[must_use]
    pub fn mahapurusha_include_exaltation(self) -> bool {
        self.mahapurusha_include_exaltation
    }

    /// Управляет учётом экзальтации для Панча-Махапуруши.
    #[must_use]
    pub fn with_mahapurusha_include_exaltation(mut self, enabled: bool) -> Self {
        self.mahapurusha_include_exaltation = enabled;
        self
    }

    /// Учитывается ли мулатрикона для Панча-Махапуруши.
    #[must_use]
    pub fn mahapurusha_include_moolatrikona(self) -> bool {
        self.mahapurusha_include_moolatrikona
    }

    /// Управляет учётом мулатриконы для Панча-Махапуруши.
    #[must_use]
    pub fn with_mahapurusha_include_moolatrikona(mut self, enabled: bool) -> Self {
        self.mahapurusha_include_moolatrikona = enabled;
        self
    }

    /// Требуется ли несожжённый Меркурий для Budhaditya.
    #[must_use]
    pub fn budhaditya_require_uncombust_mercury(self) -> bool {
        self.budhaditya_require_uncombust_mercury
    }

    /// Управляет требованием несожжённого Меркурия.
    #[must_use]
    pub fn with_budhaditya_require_uncombust_mercury(mut self, required: bool) -> Self {
        self.budhaditya_require_uncombust_mercury = required;
        self
    }

    /// Учитываются ли отмены Kemadruma.
    #[must_use]
    pub fn kemadruma_cancellation(self) -> bool {
        self.kemadruma_cancellation
    }

    /// Управляет отменами Kemadruma.
    #[must_use]
    pub fn with_kemadruma_cancellation(mut self, enabled: bool) -> Self {
        self.kemadruma_cancellation = enabled;
        self
    }

    /// Учитываются ли узлы как занимающие знак.
    #[must_use]
    pub fn include_nodes(self) -> bool {
        self.include_nodes
    }

    /// Управляет учётом узлов в занятости знаков.
    #[must_use]
    pub fn with_include_nodes(mut self, enabled: bool) -> Self {
        self.include_nodes = enabled;
        self
    }

    /// Учитываются ли взаимные аспекты в йогах связи (Raja/Dhana/Viparita).
    #[must_use]
    pub fn include_aspects(self) -> bool {
        self.include_aspects
    }

    /// Включает/выключает взаимные аспектные связи (соединение и обмен
    /// остаются независимо управляемыми своими опциями).
    #[must_use]
    pub fn with_include_aspects(mut self, enabled: bool) -> Self {
        self.include_aspects = enabled;
        self
    }

    /// Типы связи для RajaYoga.
    #[must_use]
    pub fn raja_connections(self) -> YogaConnectionOptions {
        self.raja_connections
    }

    /// Задаёт типы связи для RajaYoga.
    #[must_use]
    pub fn with_raja_connections(mut self, connections: YogaConnectionOptions) -> Self {
        self.raja_connections = connections;
        self
    }

    /// Типы связи для DhanaYoga.
    #[must_use]
    pub fn dhana_connections(self) -> YogaConnectionOptions {
        self.dhana_connections
    }

    /// Задаёт типы связи для DhanaYoga.
    #[must_use]
    pub fn with_dhana_connections(mut self, connections: YogaConnectionOptions) -> Self {
        self.dhana_connections = connections;
        self
    }

    /// Учитываются ли ассоциации управителей дустхан для ViparitaRajaYoga.
    #[must_use]
    pub fn viparita_include_associations(self) -> bool {
        self.viparita_include_associations
    }

    /// Управляет ассоциациями управителей дустхан.
    #[must_use]
    pub fn with_viparita_include_associations(mut self, enabled: bool) -> Self {
        self.viparita_include_associations = enabled;
        self
    }

    /// Типы связи для ассоциаций ViparitaRajaYoga.
    #[must_use]
    pub fn viparita_connections(self) -> YogaConnectionOptions {
        self.viparita_connections
    }

    /// Задаёт типы связи для ассоциаций ViparitaRajaYoga.
    #[must_use]
    pub fn with_viparita_connections(mut self, connections: YogaConnectionOptions) -> Self {
        self.viparita_connections = connections;
        self
    }

    /// Требуется ли достоинство Юпитера для Saraswati.
    #[must_use]
    pub fn saraswati_require_jupiter_dignity(self) -> bool {
        self.saraswati_require_jupiter_dignity
    }

    /// Управляет требованием достоинства Юпитера для Saraswati.
    #[must_use]
    pub fn with_saraswati_require_jupiter_dignity(mut self, required: bool) -> Self {
        self.saraswati_require_jupiter_dignity = required;
        self
    }

    /// Правило Lakshmi-йоги.
    #[must_use]
    pub fn lakshmi_scheme(self) -> LakshmiScheme {
        self.lakshmi_scheme
    }

    /// Задаёт правило Lakshmi-йоги.
    #[must_use]
    pub fn with_lakshmi_scheme(mut self, scheme: LakshmiScheme) -> Self {
        self.lakshmi_scheme = scheme;
        self
    }

    /// Требует ли Chatussagara все учтённые грахи в кендрах.
    #[must_use]
    pub fn chatussagara_require_all_planets_in_kendras(self) -> bool {
        self.chatussagara_require_all_planets_in_kendras
    }

    /// Управляет требованием «все грахи в кендрах» для Chatussagara.
    #[must_use]
    pub fn with_chatussagara_require_all_planets_in_kendras(mut self, required: bool) -> Self {
        self.chatussagara_require_all_planets_in_kendras = required;
        self
    }

    /// Включена ли спорная KalaSarpa-йога.
    #[must_use]
    pub fn include_kala_sarpa(self) -> bool {
        self.include_kala_sarpa
    }

    /// Включает спорную KalaSarpa-йогу.
    #[must_use]
    pub fn with_include_kala_sarpa(mut self, enabled: bool) -> Self {
        self.include_kala_sarpa = enabled;
        self
    }
}

/// Обнаруженная йога с деталями.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct YogaOccurrence {
    kind: YogaKind,
    grahas: Vec<Graha>,
    houses: Vec<u8>,
    signs: Vec<Sign>,
    connection: Option<YogaConnection>,
    description: String,
    notes: Vec<String>,
}

/// Синоним [`YogaOccurrence`] (имя из постановки задачи); реэкспортируется
/// в корне как `YogaOccurrence`, чтобы не конфликтовать с `panchanga::Yoga`.
pub type Yoga = YogaOccurrence;

impl YogaOccurrence {
    /// Вид йоги.
    #[must_use]
    pub fn kind(&self) -> YogaKind {
        self.kind
    }

    /// Участвующие грахи в каноническом порядке [`Graha::ALL`].
    #[must_use]
    pub fn grahas(&self) -> &[Graha] {
        &self.grahas
    }

    /// Участвующие дома `1..=12` по возрастанию.
    #[must_use]
    pub fn houses(&self) -> &[u8] {
        &self.houses
    }

    /// Участвующие знаки в зодиакальном порядке.
    #[must_use]
    pub fn signs(&self) -> &[Sign] {
        &self.signs
    }

    /// Тип связи для йог связи; для позиционных йог — `None`.
    #[must_use]
    pub fn connection(&self) -> Option<YogaConnection> {
        self.connection
    }

    /// Краткое описание/причина срабатывания.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Дополнительные заметки (вариант, спорность, ограничения).
    #[must_use]
    pub fn notes(&self) -> &[String] {
        &self.notes
    }
}

/// Отчёт о найденных йогах.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "YogaReportRaw", into = "YogaReportRaw")
)]
pub struct YogaReport {
    options: YogaOptions,
    occurrences: Vec<YogaOccurrence>,
}

impl YogaReport {
    /// Версия схемы представления.
    #[must_use]
    pub fn schema_version(&self) -> u32 {
        YOGA_REPORT_SCHEMA_VERSION
    }

    /// Использованные опции.
    #[must_use]
    pub fn options(&self) -> YogaOptions {
        self.options
    }

    /// Все обнаруженные йоги в детерминированном порядке.
    #[must_use]
    pub fn occurrences(&self) -> &[YogaOccurrence] {
        &self.occurrences
    }

    /// Итератор по обнаруженным йогам.
    pub fn iter(&self) -> impl Iterator<Item = &YogaOccurrence> {
        self.occurrences.iter()
    }

    /// Есть ли хотя бы одно вхождение йоги указанного вида.
    #[must_use]
    pub fn has(&self, kind: YogaKind) -> bool {
        self.occurrences.iter().any(|yoga| yoga.kind == kind)
    }

    /// Все вхождения йоги указанного вида.
    pub fn occurrences_of(&self, kind: YogaKind) -> impl Iterator<Item = &YogaOccurrence> {
        self.occurrences
            .iter()
            .filter(move |yoga| yoga.kind == kind)
    }

    /// Нет ли обнаруженных йог.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.occurrences.is_empty()
    }

    /// Число обнаруженных вхождений.
    #[must_use]
    pub fn len(&self) -> usize {
        self.occurrences.len()
    }
}

fn find_point(chart: &VedicChart, graha: Graha) -> Option<&crate::chart::VedicPoint> {
    chart
        .points()
        .iter()
        .find(|point| point.graha() == Some(graha))
}

fn sign_of(chart: &VedicChart, graha: Graha) -> Option<Sign> {
    chart.graha_sign(graha)
}

fn house_of(chart: &VedicChart, sign: Sign) -> u8 {
    chart.house_of_sign(sign).get()
}

fn house_from(reference: Sign, sign: Sign) -> u8 {
    let diff = (u8::from(sign) + 12 - u8::from(reference)) % 12;
    diff + 1
}

fn sign_of_house(chart: &VedicChart, house: u8) -> Sign {
    let number = HouseNumber::new(house).expect("house is in 1..=12");
    chart.sign_of_house(number)
}

fn lord_of_house(chart: &VedicChart, house: u8) -> Graha {
    sign_lord(sign_of_house(chart, house))
}

fn is_kendra(house: u8) -> bool {
    matches!(house, 1 | 4 | 7 | 10)
}

fn is_trikona(house: u8) -> bool {
    matches!(house, 1 | 5 | 9)
}

fn is_dusthana(house: u8) -> bool {
    matches!(house, 6 | 8 | 12)
}

fn is_considered(graha: Graha, options: YogaOptions) -> bool {
    !graha.is_node() || options.include_nodes()
}

fn grahas_in_sign(chart: &VedicChart, sign: Sign, options: YogaOptions) -> Vec<Graha> {
    let mut result: Vec<Graha> = Graha::ALL
        .iter()
        .copied()
        .filter(|&graha| is_considered(graha, options) && sign_of(chart, graha) == Some(sign))
        .collect();
    result.sort();
    result
}

fn aspects(chart: &VedicChart, aspector: Graha, target_sign: Sign) -> bool {
    let Some(point) = find_point(chart, aspector) else {
        return false;
    };
    point.aspects_sign(target_sign)
}

fn mutual_aspect(chart: &VedicChart, first: Graha, second: Graha, options: YogaOptions) -> bool {
    if !options.include_aspects() {
        return false;
    }
    let (Some(first_sign), Some(second_sign)) = (sign_of(chart, first), sign_of(chart, second))
    else {
        return false;
    };
    aspects(chart, first, second_sign) && aspects(chart, second, first_sign)
}

fn house_pair_connections(
    chart: &VedicChart,
    first_house: u8,
    first_lord: Graha,
    second_house: u8,
    second_lord: Graha,
    connections: YogaConnectionOptions,
    options: YogaOptions,
) -> Vec<YogaConnection> {
    let (Some(first_sign), Some(second_sign)) =
        (sign_of(chart, first_lord), sign_of(chart, second_lord))
    else {
        return Vec::new();
    };
    let mut result = Vec::new();
    if connections.allows(YogaConnection::Conjunction) && first_sign == second_sign {
        result.push(YogaConnection::Conjunction);
    }
    if connections.allows(YogaConnection::MutualAspect)
        && mutual_aspect(chart, first_lord, second_lord, options)
    {
        result.push(YogaConnection::MutualAspect);
    }
    if connections.allows(YogaConnection::Exchange)
        && first_sign == sign_of_house(chart, second_house)
        && second_sign == sign_of_house(chart, first_house)
    {
        result.push(YogaConnection::Exchange);
    }
    result
}

fn make_occurrence(
    kind: YogaKind,
    mut grahas: Vec<Graha>,
    mut houses: Vec<u8>,
    mut signs: Vec<Sign>,
    connection: Option<YogaConnection>,
    description: String,
    notes: Vec<String>,
) -> YogaOccurrence {
    grahas.sort();
    grahas.dedup();
    houses.sort_unstable();
    houses.dedup();
    signs.sort();
    signs.dedup();
    YogaOccurrence {
        kind,
        grahas,
        houses,
        signs,
        connection,
        description,
        notes,
    }
}

fn compare_occurrences(left: &YogaOccurrence, right: &YogaOccurrence) -> Ordering {
    left.kind
        .cmp(&right.kind)
        .then_with(|| left.grahas.cmp(&right.grahas))
        .then_with(|| left.houses.cmp(&right.houses))
        .then_with(|| left.signs.cmp(&right.signs))
        .then_with(|| left.connection.cmp(&right.connection))
        .then_with(|| left.description.cmp(&right.description))
        .then_with(|| left.notes.cmp(&right.notes))
}

fn detected_grahas_signs(chart: &VedicChart, grahas: &[Graha]) -> Option<Vec<Sign>> {
    let mut signs = Vec::with_capacity(grahas.len());
    for &graha in grahas {
        signs.push(sign_of(chart, graha)?);
    }
    Some(signs)
}

fn push_mahapurusha(
    chart: &VedicChart,
    options: YogaOptions,
    graha: Graha,
    kind: YogaKind,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let Some(sign) = sign_of(chart, graha) else {
        return;
    };
    let house = house_of(chart, sign);
    if !is_kendra(house) {
        return;
    }
    let dignified = owns_sign(graha, sign)
        || (options.mahapurusha_include_exaltation() && exaltation_sign(graha) == Some(sign))
        || (options.mahapurusha_include_moolatrikona() && moolatrikona_sign(graha) == Some(sign));
    if !dignified {
        return;
    }
    occurrences.push(make_occurrence(
        kind,
        vec![graha],
        vec![house],
        vec![sign],
        None,
        format!(
            "{graha:?} is in kendra (house {house}) in own/exalted/moolatrikona sign {sign:?}, forming {}.",
            kind.name()
        ),
        Vec::new(),
    ));
}

fn detect_pancha_mahapurusha(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    for (graha, kind) in [
        (Graha::Mars, YogaKind::Ruchaka),
        (Graha::Mercury, YogaKind::Bhadra),
        (Graha::Jupiter, YogaKind::Hamsa),
        (Graha::Venus, YogaKind::Malavya),
        (Graha::Saturn, YogaKind::Sasa),
    ] {
        push_mahapurusha(chart, options, graha, kind, occurrences);
    }
}

fn detect_gajakesari(chart: &VedicChart, occurrences: &mut Vec<YogaOccurrence>) {
    let (Some(moon_sign), Some(jupiter_sign)) =
        (sign_of(chart, Graha::Moon), sign_of(chart, Graha::Jupiter))
    else {
        return;
    };
    let house = house_from(moon_sign, jupiter_sign);
    if !is_kendra(house) {
        return;
    }
    occurrences.push(make_occurrence(
        YogaKind::Gajakesari,
        vec![Graha::Moon, Graha::Jupiter],
        vec![house],
        vec![moon_sign, jupiter_sign],
        None,
        format!("Jupiter is in kendra (house {house} from Moon) from Moon, forming Gajakesari."),
        Vec::new(),
    ));
}

fn mercury_combust(chart: &VedicChart) -> Option<bool> {
    let sun = find_point(chart, Graha::Sun)?;
    let mercury = find_point(chart, Graha::Mercury)?;
    let retrograde = mercury.motion() == Some(Motion::Retrograde)
        || mercury.speed_deg_per_day().is_some_and(|speed| speed < 0.0);
    let info = combustion_info(
        Graha::Mercury,
        sun.longitude().degrees(),
        mercury.longitude().degrees(),
        retrograde,
        CombustionPolicy::Standard,
    )?;
    Some(info.is_combust())
}

fn detect_budhaditya(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let (Some(sun_sign), Some(mercury_sign)) =
        (sign_of(chart, Graha::Sun), sign_of(chart, Graha::Mercury))
    else {
        return;
    };
    if sun_sign != mercury_sign {
        return;
    }
    if options.budhaditya_require_uncombust_mercury() && mercury_combust(chart) == Some(true) {
        return;
    }
    let house = house_of(chart, sun_sign);
    occurrences.push(make_occurrence(
        YogaKind::Budhaditya,
        vec![Graha::Sun, Graha::Mercury],
        vec![house],
        vec![sun_sign],
        None,
        format!(
            "Sun and Mercury occupy the same sign {sun_sign:?} (house {house}), forming Budhaditya."
        ),
        Vec::new(),
    ));
}

fn detect_chandra_mangala(chart: &VedicChart, occurrences: &mut Vec<YogaOccurrence>) {
    let (Some(moon_sign), Some(mars_sign)) =
        (sign_of(chart, Graha::Moon), sign_of(chart, Graha::Mars))
    else {
        return;
    };
    if moon_sign != mars_sign {
        return;
    }
    let house = house_of(chart, moon_sign);
    occurrences.push(make_occurrence(
        YogaKind::ChandraMangala,
        vec![Graha::Moon, Graha::Mars],
        vec![house],
        vec![moon_sign],
        None,
        format!(
            "Moon and Mars occupy the same sign {moon_sign:?} (house {house}), forming ChandraMangala."
        ),
        Vec::new(),
    ));
}

fn moon_family_planets(chart: &VedicChart, options: YogaOptions) -> Vec<Graha> {
    Graha::ALL
        .iter()
        .copied()
        .filter(|&graha| graha != Graha::Moon && graha != Graha::Sun)
        .filter(|&graha| is_considered(graha, options))
        .filter(|&graha| sign_of(chart, graha).is_some())
        .collect()
}

fn kemadruma_cancelled(chart: &VedicChart, moon_sign: Sign, options: YogaOptions) -> bool {
    let moon_house = house_of(chart, moon_sign);
    if is_kendra(moon_house) {
        return true;
    }
    if owns_sign(Graha::Moon, moon_sign)
        || exaltation_sign(Graha::Moon) == Some(moon_sign)
        || moolatrikona_sign(Graha::Moon) == Some(moon_sign)
    {
        return true;
    }
    if let Some(jupiter_sign) = sign_of(chart, Graha::Jupiter) {
        if jupiter_sign == moon_sign || aspects(chart, Graha::Jupiter, moon_sign) {
            return true;
        }
    }
    for graha in Graha::ALL {
        if graha == Graha::Moon || !is_considered(graha, options) {
            continue;
        }
        let Some(sign) = sign_of(chart, graha) else {
            continue;
        };
        let house = house_from(moon_sign, sign);
        if is_kendra(house) {
            return true;
        }
    }
    false
}

fn detect_moon_yogas(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let Some(moon_sign) = sign_of(chart, Graha::Moon) else {
        return;
    };
    let planets = moon_family_planets(chart, options);
    let mut second = Vec::new();
    let mut twelfth = Vec::new();
    let mut conjunct = Vec::new();
    for graha in &planets {
        if let Some(sign) = sign_of(chart, *graha) {
            match house_from(moon_sign, sign) {
                1 => conjunct.push(*graha),
                2 => second.push(*graha),
                12 => twelfth.push(*graha),
                _ => {}
            }
        }
    }
    if !second.is_empty() && !twelfth.is_empty() {
        let mut grahas = second.clone();
        grahas.extend(twelfth.iter().copied());
        let mut signs = Vec::new();
        for &graha in &grahas {
            if let Some(sign) = sign_of(chart, graha) {
                signs.push(sign);
            }
        }
        occurrences.push(make_occurrence(
            YogaKind::Durudhura,
            grahas,
            vec![2, 12],
            signs,
            None,
            "Planets occupy both the 2nd and 12th houses from Moon, forming Durudhura.".to_string(),
            Vec::new(),
        ));
    } else if !second.is_empty() {
        let signs = detected_grahas_signs(chart, &second).unwrap_or_default();
        occurrences.push(make_occurrence(
            YogaKind::Sunapha,
            second,
            vec![2],
            signs,
            None,
            "Planet(s) occupy the 2nd house from Moon, forming Sunapha.".to_string(),
            Vec::new(),
        ));
    } else if !twelfth.is_empty() {
        let signs = detected_grahas_signs(chart, &twelfth).unwrap_or_default();
        occurrences.push(make_occurrence(
            YogaKind::Anapha,
            twelfth,
            vec![12],
            signs,
            None,
            "Planet(s) occupy the 12th house from Moon, forming Anapha.".to_string(),
            Vec::new(),
        ));
    } else if conjunct.is_empty() {
        let cancelled =
            options.kemadruma_cancellation() && kemadruma_cancelled(chart, moon_sign, options);
        if !cancelled {
            let house = house_of(chart, moon_sign);
            let notes = if options.kemadruma_cancellation() {
                Vec::new()
            } else {
                vec!["Kemadruma cancellation rules disabled by options.".to_string()]
            };
            occurrences.push(make_occurrence(
                YogaKind::Kemadruma,
                vec![Graha::Moon],
                vec![house],
                vec![moon_sign],
                None,
                "No planet (except Sun) occupies the 2nd or 12th from Moon or joins Moon, forming Kemadruma.".to_string(),
                notes,
            ));
        }
    }
}

fn detect_sun_yogas(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let Some(sun_sign) = sign_of(chart, Graha::Sun) else {
        return;
    };
    let planets: Vec<Graha> = Graha::ALL
        .iter()
        .copied()
        .filter(|&graha| graha != Graha::Sun && graha != Graha::Moon)
        .filter(|&graha| is_considered(graha, options))
        .filter(|&graha| sign_of(chart, graha).is_some())
        .collect();
    let mut second = Vec::new();
    let mut twelfth = Vec::new();
    for graha in &planets {
        if let Some(sign) = sign_of(chart, *graha) {
            match house_from(sun_sign, sign) {
                2 => second.push(*graha),
                12 => twelfth.push(*graha),
                _ => {}
            }
        }
    }
    if !second.is_empty() && !twelfth.is_empty() {
        let mut grahas = second.clone();
        grahas.extend(twelfth.iter().copied());
        let signs = detected_grahas_signs(chart, &grahas).unwrap_or_default();
        occurrences.push(make_occurrence(
            YogaKind::Ubhayachari,
            grahas,
            vec![2, 12],
            signs,
            None,
            "Planets occupy both the 2nd and 12th houses from Sun, forming Ubhayachari."
                .to_string(),
            Vec::new(),
        ));
    } else if !second.is_empty() {
        let signs = detected_grahas_signs(chart, &second).unwrap_or_default();
        occurrences.push(make_occurrence(
            YogaKind::Vesi,
            second,
            vec![2],
            signs,
            None,
            "Planet(s) occupy the 2nd house from Sun, forming Vesi.".to_string(),
            Vec::new(),
        ));
    } else if !twelfth.is_empty() {
        let signs = detected_grahas_signs(chart, &twelfth).unwrap_or_default();
        occurrences.push(make_occurrence(
            YogaKind::Vasi,
            twelfth,
            vec![12],
            signs,
            None,
            "Planet(s) occupy the 12th house from Sun, forming Vasi.".to_string(),
            Vec::new(),
        ));
    }
}

fn detect_raja_yoga(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    for kendra_house in [1_u8, 4, 7, 10] {
        let kendra_lord = lord_of_house(chart, kendra_house);
        for trikona_house in [1_u8, 5, 9] {
            let trikona_lord = lord_of_house(chart, trikona_house);
            if kendra_lord == trikona_lord {
                continue;
            }
            let connections = house_pair_connections(
                chart,
                kendra_house,
                kendra_lord,
                trikona_house,
                trikona_lord,
                options.raja_connections(),
                options,
            );
            if connections.is_empty() {
                continue;
            }
            let (Some(lord_k_sign), Some(lord_t_sign)) =
                (sign_of(chart, kendra_lord), sign_of(chart, trikona_lord))
            else {
                continue;
            };
            for connection in connections {
                occurrences.push(make_occurrence(
                    YogaKind::RajaYoga,
                    vec![kendra_lord, trikona_lord],
                    vec![kendra_house, trikona_house],
                    vec![lord_k_sign, lord_t_sign],
                    Some(connection),
                    format!(
                        "Lord of kendra house {kendra_house} ({kendra_lord:?}) and lord of trikona house {trikona_house} ({trikona_lord:?}) are connected by {} forming Raja yoga.",
                        connection.name()
                    ),
                    Vec::new(),
                ));
            }
        }
    }
}

fn detect_dhana_yoga(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let houses = [2_u8, 5, 9, 11];
    for (first_index, &first_house) in houses.iter().enumerate() {
        let first_lord = lord_of_house(chart, first_house);
        for &second_house in &houses[first_index + 1..] {
            let second_lord = lord_of_house(chart, second_house);
            if first_lord == second_lord {
                continue;
            }
            let connections = house_pair_connections(
                chart,
                first_house,
                first_lord,
                second_house,
                second_lord,
                options.dhana_connections(),
                options,
            );
            if connections.is_empty() {
                continue;
            }
            let (Some(first_sign), Some(second_sign)) =
                (sign_of(chart, first_lord), sign_of(chart, second_lord))
            else {
                continue;
            };
            for connection in connections {
                occurrences.push(make_occurrence(
                    YogaKind::DhanaYoga,
                    vec![first_lord, second_lord],
                    vec![first_house, second_house],
                    vec![first_sign, second_sign],
                    Some(connection),
                    format!(
                        "Lord of wealth house {first_house} ({first_lord:?}) and lord of wealth house {second_house} ({second_lord:?}) are connected by {} forming Dhana yoga.",
                        connection.name()
                    ),
                    Vec::new(),
                ));
            }
        }
    }
}

fn detect_viparita_raja_yoga(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    for (house, variant) in [(6_u8, "Harsha"), (8, "Sarala"), (12, "Vimala")] {
        let lord = lord_of_house(chart, house);
        let Some(sign) = sign_of(chart, lord) else {
            continue;
        };
        let occupied_house = house_of(chart, sign);
        if !is_dusthana(occupied_house) {
            continue;
        }
        occurrences.push(make_occurrence(
            YogaKind::ViparitaRajaYoga,
            vec![lord],
            vec![house, occupied_house],
            vec![sign],
            None,
            format!(
                "{variant} Viparita Raja yoga: lord of the {house}th ({lord:?}) occupies dusthana house {occupied_house}."
            ),
            vec![format!("Variant: {variant} (Phaladeepika 6.57).")],
        ));
    }
    if !options.viparita_include_associations() {
        return;
    }
    let dusthana_houses = [6_u8, 8, 12];
    for (first_index, &first_house) in dusthana_houses.iter().enumerate() {
        let first_lord = lord_of_house(chart, first_house);
        for &second_house in &dusthana_houses[first_index + 1..] {
            let second_lord = lord_of_house(chart, second_house);
            if first_lord == second_lord {
                continue;
            }
            let connections = house_pair_connections(
                chart,
                first_house,
                first_lord,
                second_house,
                second_lord,
                options.viparita_connections(),
                options,
            );
            if connections.is_empty() {
                continue;
            }
            let (Some(first_sign), Some(second_sign)) =
                (sign_of(chart, first_lord), sign_of(chart, second_lord))
            else {
                continue;
            };
            for connection in connections {
                occurrences.push(make_occurrence(
                    YogaKind::ViparitaRajaYoga,
                    vec![first_lord, second_lord],
                    vec![first_house, second_house],
                    vec![first_sign, second_sign],
                    Some(connection),
                    format!(
                        "Lords of dusthana houses {first_house} ({first_lord:?}) and {second_house} ({second_lord:?}) are connected by {} forming Viparita Raja yoga association.",
                        connection.name()
                    ),
                    vec!["Variant: dusthana-lord association (Uttarakalamrita-type; isolation condition not checked).".to_string()],
                ));
            }
        }
    }
}

fn detect_amala(chart: &VedicChart, options: YogaOptions, occurrences: &mut Vec<YogaOccurrence>) {
    let mut targets: Vec<(Sign, Vec<&'static str>)> = Vec::new();
    let lagna_tenth = sign_of_house(chart, 10); // 10th from Lagna sign.
    targets.push((lagna_tenth, vec!["Lagna"]));
    if let Some(moon_sign) = sign_of(chart, Graha::Moon) {
        let tenth_sign = crate::sign_from_index((u8::from(moon_sign) + 9) % 12);
        if let Some((_, labels)) = targets.iter_mut().find(|(sign, _)| *sign == tenth_sign) {
            labels.push("Moon");
        } else {
            targets.push((tenth_sign, vec!["Moon"]));
        }
    }
    for (target_sign, labels) in targets {
        let occupants = grahas_in_sign(chart, target_sign, options);
        let benefics: Vec<Graha> = occupants
            .iter()
            .copied()
            .filter(|&graha| is_natural_benefic(graha))
            .collect();
        let has_malefic = occupants.iter().any(|&graha| !is_natural_benefic(graha));
        if benefics.is_empty() || has_malefic {
            continue;
        }
        let reference = labels.join(" and ");
        occurrences.push(make_occurrence(
            YogaKind::Amala,
            benefics,
            vec![10],
            vec![target_sign],
            None,
            format!(
                "Only benefics occupy the 10th house ({target_sign:?}) from {reference}, forming Amala."
            ),
            Vec::new(),
        ));
    }
}

fn detect_saraswati(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let required = [Graha::Mercury, Graha::Venus, Graha::Jupiter];
    let mut houses = Vec::with_capacity(3);
    let mut signs = Vec::with_capacity(3);
    for &graha in &required {
        let Some(sign) = sign_of(chart, graha) else {
            return;
        };
        let house = house_of(chart, sign);
        if !(matches!(house, 1 | 2 | 4 | 5 | 7 | 9 | 10)) {
            return;
        }
        houses.push(house);
        signs.push(sign);
    }
    if options.saraswati_require_jupiter_dignity() {
        let jupiter_sign = signs[2];
        let dignity = dignity_in_sign(Graha::Jupiter, jupiter_sign);
        if !matches!(
            dignity,
            GrahaDignity::Exalted
                | GrahaDignity::Moolatrikona
                | GrahaDignity::OwnSign
                | GrahaDignity::Friend
        ) {
            return;
        }
    }
    occurrences.push(make_occurrence(
        YogaKind::Saraswati,
        required.to_vec(),
        houses,
        signs,
        None,
        "Mercury, Venus and Jupiter occupy kendras, trikonas or the 2nd house, forming Saraswati yoga.".to_string(),
        Vec::new(),
    ));
}

fn is_own_or_exalted_dignity(graha: Graha, sign: Sign) -> bool {
    matches!(
        dignity_in_sign(graha, sign),
        GrahaDignity::Exalted | GrahaDignity::Moolatrikona | GrahaDignity::OwnSign
    )
}

fn detect_lakshmi(chart: &VedicChart, options: YogaOptions, occurrences: &mut Vec<YogaOccurrence>) {
    let ninth_lord = lord_of_house(chart, 9);
    let Some(ninth_lord_sign) = sign_of(chart, ninth_lord) else {
        return;
    };
    match options.lakshmi_scheme() {
        LakshmiScheme::Phaladeepika => {
            let Some(venus_sign) = sign_of(chart, Graha::Venus) else {
                return;
            };
            let ninth_house = house_of(chart, ninth_lord_sign);
            let venus_house = house_of(chart, venus_sign);
            let allowed = |house: u8| is_kendra(house) || is_trikona(house);
            if !allowed(ninth_house) || !allowed(venus_house) {
                return;
            }
            if !is_own_or_exalted_dignity(ninth_lord, ninth_lord_sign)
                || !is_own_or_exalted_dignity(Graha::Venus, venus_sign)
            {
                return;
            }
            occurrences.push(make_occurrence(
                YogaKind::Lakshmi,
                vec![ninth_lord, Graha::Venus],
                vec![ninth_house, venus_house],
                vec![ninth_lord_sign, venus_sign],
                None,
                format!(
                    "Lord of the 9th ({ninth_lord:?}) and Venus are in own/exalted signs in kendras or trikonas, forming Lakshmi yoga (Phaladeepika 6.21)."
                ),
                Vec::new(),
            ));
        }
        LakshmiScheme::Bphs36 => {
            let ninth_house = house_of(chart, ninth_lord_sign);
            if !is_kendra(ninth_house) || !is_own_or_exalted_dignity(ninth_lord, ninth_lord_sign) {
                return;
            }
            occurrences.push(make_occurrence(
                YogaKind::Lakshmi,
                vec![ninth_lord],
                vec![ninth_house],
                vec![ninth_lord_sign],
                None,
                format!(
                    "Lord of the 9th ({ninth_lord:?}) is in kendra house {ninth_house} in own/exalted/moolatrikona sign, forming Lakshmi yoga (BPHS 36.27, simplified)."
                ),
                vec!["BPHS 36.27 requires a strong Lagna lord; lagna-lord strength is not evaluated in this layer.".to_string()],
            ));
        }
    }
}

fn detect_chatussagara(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    let mut occupants = Vec::new();
    let mut occupied_houses = Vec::new();
    for house in [1_u8, 4, 7, 10] {
        let sign = sign_of_house(chart, house);
        let in_house = grahas_in_sign(chart, sign, options);
        if !in_house.is_empty() {
            occupied_houses.push(house);
            occupants.extend(in_house);
        }
    }
    if occupied_houses.len() != 4 {
        return;
    }
    if options.chatussagara_require_all_planets_in_kendras() {
        for graha in Graha::ALL {
            if !is_considered(graha, options) {
                continue;
            }
            let Some(sign) = sign_of(chart, graha) else {
                continue;
            };
            if !is_kendra(house_of(chart, sign)) {
                return;
            }
        }
    }
    let signs = detected_grahas_signs(chart, &occupants).unwrap_or_default();
    occurrences.push(make_occurrence(
        YogaKind::Chatussagara,
        occupants,
        vec![1, 4, 7, 10],
        signs,
        None,
        "All four kendras (houses 1, 4, 7, 10) are occupied, forming Chatussagara yoga."
            .to_string(),
        Vec::new(),
    ));
}

fn detect_kala_sarpa(
    chart: &VedicChart,
    options: YogaOptions,
    occurrences: &mut Vec<YogaOccurrence>,
) {
    if !options.include_kala_sarpa() {
        return;
    }
    let (Some(rahu), Some(ketu)) = (
        find_point(chart, Graha::Rahu),
        find_point(chart, Graha::Ketu),
    ) else {
        return;
    };
    let rahu_lon = rahu.longitude().degrees();
    let ketu_lon = ketu.longitude().degrees();
    let forward = (ketu_lon - rahu_lon).rem_euclid(360.0);
    if forward <= TOLERANCE || forward >= 360.0 - TOLERANCE {
        return;
    }
    let mut all_first = true;
    let mut all_second = true;
    let mut grahas = Vec::with_capacity(7);
    let mut signs = Vec::with_capacity(7);
    for graha in SHADBALA_GRAHAS {
        let Some(point) = find_point(chart, graha) else {
            return;
        };
        grahas.push(graha);
        signs.push(point.sign());
        let delta = (point.longitude().degrees() - rahu_lon).rem_euclid(360.0);
        let on_axis = delta <= TOLERANCE || (delta - forward).abs() <= TOLERANCE;
        if on_axis {
            return;
        }
        if delta > 0.0 && delta < forward {
            all_second = false;
        } else {
            all_first = false;
        }
    }
    if !all_first && !all_second {
        return;
    }
    let side = if all_first {
        "Rahu-to-Ketu"
    } else {
        "Ketu-to-Rahu"
    };
    occurrences.push(make_occurrence(
        YogaKind::KalaSarpa,
        grahas,
        Vec::new(),
        signs,
        None,
        format!(
            "All seven grahas lie strictly in the {side} half of the Rahu-Ketu axis, forming KalaSarpa (modern/disputed)."
        ),
        vec![
            "KalaSarpa is a modern/disputed yoga not found in BPHS or Phaladeepika; treat as a pattern, not a verdict.".to_string(),
            format!("Axis half: {side}; planets on the nodal axis are rejected; Lagna not checked."),
        ],
    ));
}

/// Считает йоги по карте D-1.
///
/// # Ошибки
///
/// В текущей версии валидация опций не имеет числовых полей; функция
/// возвращает `Ok`. Ошибка типа [`Error::Input`] предусмотрена контрактом
/// и используется при десериализации [`YogaReport`].
pub fn yogas(chart: &VedicChart, options: &YogaOptions) -> Result<YogaReport, Error> {
    let options = *options;
    let mut occurrences = Vec::new();
    detect_pancha_mahapurusha(chart, options, &mut occurrences);
    detect_gajakesari(chart, &mut occurrences);
    detect_budhaditya(chart, options, &mut occurrences);
    detect_chandra_mangala(chart, &mut occurrences);
    detect_moon_yogas(chart, options, &mut occurrences);
    detect_sun_yogas(chart, options, &mut occurrences);
    detect_raja_yoga(chart, options, &mut occurrences);
    detect_dhana_yoga(chart, options, &mut occurrences);
    detect_viparita_raja_yoga(chart, options, &mut occurrences);
    detect_amala(chart, options, &mut occurrences);
    detect_saraswati(chart, options, &mut occurrences);
    detect_lakshmi(chart, options, &mut occurrences);
    detect_chatussagara(chart, options, &mut occurrences);
    detect_kala_sarpa(chart, options, &mut occurrences);
    occurrences.sort_by(compare_occurrences);
    occurrences.dedup();
    Ok(YogaReport {
        options,
        occurrences,
    })
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct YogaReportRaw {
    schema_version: u32,
    options: YogaOptions,
    occurrences: Vec<YogaOccurrence>,
}

#[cfg(feature = "serde")]
impl From<YogaReport> for YogaReportRaw {
    fn from(report: YogaReport) -> Self {
        Self {
            schema_version: YOGA_REPORT_SCHEMA_VERSION,
            options: report.options,
            occurrences: report.occurrences,
        }
    }
}

#[cfg(feature = "serde")]
fn report_invalid(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
impl TryFrom<YogaReportRaw> for YogaReport {
    type Error = Error;

    fn try_from(raw: YogaReportRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != YOGA_REPORT_SCHEMA_VERSION {
            return Err(report_invalid(
                "yoga_report.schema_version",
                "unsupported schema_version",
            ));
        }
        for yoga in &raw.occurrences {
            if yoga.description.trim().is_empty() {
                return Err(report_invalid(
                    "yoga_report.occurrences",
                    "occurrence description must not be empty",
                ));
            }
            if yoga.grahas.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(report_invalid(
                    "yoga_report.occurrences",
                    "occurrence grahas must be sorted and unique",
                ));
            }
            if yoga.houses.windows(2).any(|pair| pair[0] >= pair[1])
                || yoga.houses.iter().any(|&house| !(1..=12).contains(&house))
            {
                return Err(report_invalid(
                    "yoga_report.occurrences",
                    "occurrence houses must be sorted unique values in 1..=12",
                ));
            }
            if yoga.signs.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(report_invalid(
                    "yoga_report.occurrences",
                    "occurrence signs must be sorted and unique",
                ));
            }
        }
        if raw
            .occurrences
            .windows(2)
            .any(|pair| compare_occurrences(&pair[0], &pair[1]) != Ordering::Less)
        {
            return Err(report_invalid(
                "yoga_report.occurrences",
                "occurrences must be sorted deterministically without duplicates",
            ));
        }
        Ok(YogaReport {
            options: raw.options,
            occurrences: raw.occurrences,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_have_unique_names_and_canonical_order() {
        let mut names = std::collections::HashSet::new();
        for (index, kind) in YogaKind::ALL.iter().enumerate() {
            assert!(!kind.name().is_empty());
            assert!(names.insert(kind.name()));
            if index > 0 {
                assert!(YogaKind::ALL[index - 1] < *kind);
            }
        }
        assert_eq!(YogaKind::ALL.len(), 23);
    }

    #[test]
    fn connection_options_default_all_enabled() {
        let options = YogaConnectionOptions::default();
        for connection in [
            YogaConnection::Conjunction,
            YogaConnection::MutualAspect,
            YogaConnection::Exchange,
        ] {
            assert!(options.allows(connection));
        }
        let only_exchange = options.with_conjunction(false).with_mutual_aspect(false);
        assert!(!only_exchange.allows(YogaConnection::Conjunction));
        assert!(!only_exchange.allows(YogaConnection::MutualAspect));
        assert!(only_exchange.allows(YogaConnection::Exchange));
    }
}

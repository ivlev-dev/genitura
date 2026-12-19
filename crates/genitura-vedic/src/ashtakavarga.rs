//! Аштакаварга: BAV/PAV/SAV по таблицам Парашары (BPHS, гл. 66) с
//! альтернативой Варахамихиры (`docs/conventions/vedic.md` §10).
//!
//! # Термины и соглашения
//!
//! * 8 вкладчиков: Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn, Lagna.
//!   Раху/Кету не участвуют.
//! * Вкладчик даёт бинду в дом `((target — contributor) mod 12) + 1` от
//!   своего знака, если дом отмечен в таблице цели.
//! * BAV (бхиннаштакаварга) — 12 чисел `0..=8` по знакам; PAV — исходные
//!   0/1 по вкладчикам; SAV — сумма BAV **семи планет** (без BAV Лагны),
//!   контрольная сумма 337. BAV Лагны считается всегда (Σ 49), но в SAV по
//!   умолчанию не входит; нестандартное включение — явная опция
//!   [`AshtakavargaOptions::with_lagna_bav_in_sav`] (Σ 386).
//! * Порядок целей и вкладчиков в таблицах — как в §10.2:
//!   `[Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn, Lagna]`.
//! * По умолчанию — традиция Парашара/BPHS. Традиция Варахамихиры
//!   (Brihat Jataka IX) меняет 4 строки (Moon/Moon, Moon/Mars, Moon/Jupiter,
//!   Venus/Mars) при тех же контрольных суммах.
//! * Шодхана (трикона/экадхипати) и шодхья-пинда реализованы отдельным
//!   опциональным слоем [`crate::ashtakavarga_shodhana`] и не меняют
//!   результаты/API этого модуля.

use genitura_core::{Error, InputError, Sign};

use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::sign_index;

/// Цель или вкладчик Аштакаварги: 7 планет и Лагна.
///
/// Порядок вариантов совпадает с порядком таблиц §10.2
/// (`Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn, Lagna`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AshtakavargaPlanet {
    /// Солнце.
    Sun,
    /// Луна.
    Moon,
    /// Марс.
    Mars,
    /// Меркурий.
    Mercury,
    /// Юпитер.
    Jupiter,
    /// Венера.
    Venus,
    /// Сатурн.
    Saturn,
    /// Лагна.
    Lagna,
}

impl AshtakavargaPlanet {
    /// Все 8 целей/вкладчиков в порядке таблиц §10.2.
    pub const ALL: [AshtakavargaPlanet; 8] = [
        Self::Sun,
        Self::Moon,
        Self::Mars,
        Self::Mercury,
        Self::Jupiter,
        Self::Venus,
        Self::Saturn,
        Self::Lagna,
    ];

    /// Индекс `0..8` в порядке таблиц.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Sun => 0,
            Self::Moon => 1,
            Self::Mars => 2,
            Self::Mercury => 3,
            Self::Jupiter => 4,
            Self::Venus => 5,
            Self::Saturn => 6,
            Self::Lagna => 7,
        }
    }

    /// Преобразует граху в цель/вкладчика; для узлов — `None`.
    #[must_use]
    pub fn from_graha(graha: Graha) -> Option<Self> {
        match graha {
            Graha::Sun => Some(Self::Sun),
            Graha::Moon => Some(Self::Moon),
            Graha::Mars => Some(Self::Mars),
            Graha::Mercury => Some(Self::Mercury),
            Graha::Jupiter => Some(Self::Jupiter),
            Graha::Venus => Some(Self::Venus),
            Graha::Saturn => Some(Self::Saturn),
            Graha::Rahu | Graha::Ketu => None,
        }
    }

    /// Обратное преобразование для 7 планет; для Лагны — `None`.
    #[must_use]
    pub fn as_graha(self) -> Option<Graha> {
        match self {
            Self::Sun => Some(Graha::Sun),
            Self::Moon => Some(Graha::Moon),
            Self::Mars => Some(Graha::Mars),
            Self::Mercury => Some(Graha::Mercury),
            Self::Jupiter => Some(Graha::Jupiter),
            Self::Venus => Some(Graha::Venus),
            Self::Saturn => Some(Graha::Saturn),
            Self::Lagna => None,
        }
    }

    /// Является ли элемент Лагной.
    #[must_use]
    pub fn is_lagna(self) -> bool {
        matches!(self, Self::Lagna)
    }

    /// Каноническое имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Sun => "Sun",
            Self::Moon => "Moon",
            Self::Mars => "Mars",
            Self::Mercury => "Mercury",
            Self::Jupiter => "Jupiter",
            Self::Venus => "Venus",
            Self::Saturn => "Saturn",
            Self::Lagna => "Lagna",
        }
    }
}

/// Традиция таблиц Аштакаварги.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AshtakavargaTradition {
    /// Парашара / BPHS, гл. 66 (default).
    #[default]
    ParasharaBphs,
    /// Варахамихира / Brihat Jataka IX (4 изменённые строки).
    VarahamihiraBrihatJataka,
    /// Пользовательские таблицы.
    Custom,
}

impl AshtakavargaTradition {
    /// Каноническое имя традиции.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::ParasharaBphs => "ParasharaBphs",
            Self::VarahamihiraBrihatJataka => "VarahamihiraBrihatJataka",
            Self::Custom => "Custom",
        }
    }
}

/// Ожидаемые суммы BAV по целям в порядке [`AshtakavargaPlanet::ALL`].
pub const ASHTAKAVARGA_BAV_TOTALS: [u16; 8] = [48, 49, 39, 54, 56, 52, 39, 49];
/// Сумма SAV без BAV Лагны (7 планет).
pub const ASHTAKAVARGA_SAV_TOTAL: u16 = 337;
/// Сумма SAV с BAV Лагны (нестандартный research-режим).
pub const ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL: u16 = 386;
/// Сумма вкладов Лагны в семи планетных BAV.
pub const ASHTAKAVARGA_LAGNA_CONTRIBUTIONS: u16 = 45;

const PARASHARA_MASKS: [[u16; 8]; 8] = [
    [
        // Sun
        0x7CB, 0x624, 0x7CB, 0xF34, 0x530, 0x860, 0x7CB, 0xE2C,
    ],
    [
        // Moon
        0x6E4, 0x765, 0x636, 0x6DD, 0x6CB, 0x75C, 0x434, 0x624,
    ],
    [
        // Mars
        0x634, 0x424, 0x6CB, 0x434, 0xE20, 0xCA0, 0x7C9, 0x625,
    ],
    [
        // Mercury
        0xD30, 0x6AA, 0x7CB, 0xF35, 0xCA0, 0x59F, 0x7CB, 0x6AB,
    ],
    [
        // Jupiter
        0x7CF, 0x552, 0x6CB, 0x73B, 0x6CF, 0x732, 0x834, 0x77B,
    ],
    [
        // Venus
        0xC80, 0xD9F, 0xD2C, 0x534, 0x790, 0x79F, 0x79C, 0x59F,
    ],
    [
        // Saturn
        0x6CB, 0x424, 0xE34, 0xFA0, 0xC30, 0xC20, 0x434, 0x62D,
    ],
    [
        // Lagna
        0xE2C, 0xE24, 0x625, 0x6AB, 0x77B, 0x19F, 0x62D, 0x624,
    ],
];

/// Таблицы Аштакаварги: маски домов `1..=12` (биты `0..11`).
///
/// `masks[target][contributor]` — маска домов от знака вкладчика для данной
/// цели. Таблицы валидируются при создании: младшие 12 бит и контрольные
/// суммы целей (`[48, 49, 39, 54, 56, 52, 39, 49]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "AshtakavargaTablesRaw", into = "AshtakavargaTablesRaw")
)]
pub struct AshtakavargaTables {
    masks: [[u16; 8]; 8],
    tradition: AshtakavargaTradition,
}

fn validate_tables(masks: &[[u16; 8]; 8]) -> Result<(), Error> {
    for (target_index, row) in masks.iter().enumerate() {
        let mut total: u16 = 0;
        for &mask in row {
            if mask & !0x0FFF != 0 {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "ashtakavarga.tables",
                    message: "house mask must use only 12 bits",
                }));
            }
            total += u16::from(mask.count_ones() as u8);
        }
        if total != ASHTAKAVARGA_BAV_TOTALS[target_index] {
            return Err(Error::Input(InputError::InvalidValue {
                field: "ashtakavarga.tables",
                message: "BAV table total does not match the expected checksum",
            }));
        }
    }
    Ok(())
}

impl AshtakavargaTables {
    /// Таблицы Парашары / BPHS (default).
    #[must_use]
    pub fn parashara_bphs() -> Self {
        Self {
            masks: PARASHARA_MASKS,
            tradition: AshtakavargaTradition::ParasharaBphs,
        }
    }

    /// Таблицы Варахамихиры / Brihat Jataka IX.
    #[must_use]
    pub fn varahamihira_brihat_jataka() -> Self {
        let mut masks = PARASHARA_MASKS;
        let moon_target = AshtakavargaPlanet::Moon.index();
        let moon = AshtakavargaPlanet::Moon.index();
        let mars = AshtakavargaPlanet::Mars.index();
        let jupiter = AshtakavargaPlanet::Jupiter.index();
        let venus_target = AshtakavargaPlanet::Venus.index();
        // Moon/Moon: убрать 9-й дом.
        masks[moon_target][moon] &= !(1 << 8);
        // Moon/Mars: добавить 9-й дом.
        masks[moon_target][mars] |= 1 << 8;
        // Moon/Jupiter: 2-й дом заменить на 12-й.
        masks[moon_target][jupiter] = (masks[moon_target][jupiter] & !(1 << 1)) | (1 << 11);
        // Venus/Mars: 4-й дом заменить на 5-й.
        masks[venus_target][mars] = (masks[venus_target][mars] & !(1 << 3)) | (1 << 4);
        Self {
            masks,
            tradition: AshtakavargaTradition::VarahamihiraBrihatJataka,
        }
    }

    /// Создаёт пользовательские таблицы с проверкой инвариантов.
    ///
    /// # Ошибки
    ///
    /// [`Error::Input`] с `field = "ashtakavarga.tables"` при выходе за
    /// 12 бит или несовпадении контрольных сумм.
    pub fn new(masks: [[u16; 8]; 8], tradition: AshtakavargaTradition) -> Result<Self, Error> {
        validate_tables(&masks)?;
        Ok(Self { masks, tradition })
    }

    /// Маски домов `[target][contributor]`.
    #[must_use]
    pub fn masks(&self) -> &[[u16; 8]; 8] {
        &self.masks
    }

    /// Маска домов для пары цель/вкладчик.
    #[must_use]
    pub fn mask(&self, target: AshtakavargaPlanet, contributor: AshtakavargaPlanet) -> u16 {
        self.masks[target.index()][contributor.index()]
    }

    /// Традиция таблиц.
    #[must_use]
    pub fn tradition(&self) -> AshtakavargaTradition {
        self.tradition
    }
}

/// Опции Аштакаварги (`vedic.md` §10.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct AshtakavargaOptions {
    tables: AshtakavargaTables,
    include_lagna_bav_in_sav: bool,
}

impl Default for AshtakavargaOptions {
    fn default() -> Self {
        Self {
            tables: AshtakavargaTables::parashara_bphs(),
            include_lagna_bav_in_sav: false,
        }
    }
}

impl AshtakavargaOptions {
    /// Опции по умолчанию: таблицы Парашары, BAV Лагны не входит в SAV.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Таблицы.
    #[must_use]
    pub fn tables(self) -> AshtakavargaTables {
        self.tables
    }

    /// Заменяет таблицы.
    #[must_use]
    pub fn with_tables(mut self, tables: AshtakavargaTables) -> Self {
        self.tables = tables;
        self
    }

    /// Традиция таблиц.
    #[must_use]
    pub fn tradition(self) -> AshtakavargaTradition {
        self.tables.tradition
    }

    /// Заменяет традицию встроенными таблицами.
    ///
    /// Для [`AshtakavargaTradition::Custom`] маски сохраняются, меняется
    /// только метка традиции.
    #[must_use]
    pub fn with_tradition(mut self, tradition: AshtakavargaTradition) -> Self {
        match tradition {
            AshtakavargaTradition::ParasharaBphs => {
                self.tables = AshtakavargaTables::parashara_bphs();
            }
            AshtakavargaTradition::VarahamihiraBrihatJataka => {
                self.tables = AshtakavargaTables::varahamihira_brihat_jataka();
            }
            AshtakavargaTradition::Custom => {
                self.tables.tradition = AshtakavargaTradition::Custom;
            }
        }
        self
    }

    /// Включать ли BAV Лагны в SAV (нестандартно, Σ 386; по умолчанию
    /// `false`).
    #[must_use]
    pub fn include_lagna_bav_in_sav(self) -> bool {
        self.include_lagna_bav_in_sav
    }

    /// Управляет включением BAV Лагны в SAV.
    #[must_use]
    pub fn with_lagna_bav_in_sav(mut self, include: bool) -> Self {
        self.include_lagna_bav_in_sav = include;
        self
    }
}

/// Контрольные суммы и инварианты результата Аштакаварги.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "AshtakavargaChecksRaw", into = "AshtakavargaChecksRaw")
)]
pub struct AshtakavargaChecks {
    bav_totals: [u16; 8],
    sav_total: u16,
    sav_without_lagna_total: u16,
    lagna_contributor_bindus: u16,
    expected_sav_total: u16,
    valid: bool,
}

impl AshtakavargaChecks {
    /// Суммы BAV по целям в порядке [`AshtakavargaPlanet::ALL`] (включая
    /// Лагну).
    #[must_use]
    pub fn bav_totals(self) -> [u16; 8] {
        self.bav_totals
    }

    /// Сумма SAV по 12 знакам с учётом опции включения BAV Лагны.
    #[must_use]
    pub fn sav_total(self) -> u16 {
        self.sav_total
    }

    /// Сумма SAV семи планет без BAV Лагны (всегда 337 для корректных таблиц).
    #[must_use]
    pub fn sav_without_lagna_total(self) -> u16 {
        self.sav_without_lagna_total
    }

    /// Ожидаемая сумма SAV (`337` или `386` при включённой BAV Лагны).
    #[must_use]
    pub fn expected_sav_total(self) -> u16 {
        self.expected_sav_total
    }

    /// Сумма вкладов Лагны в семи планетных таблицах (45).
    #[must_use]
    pub fn lagna_contributor_bindus(self) -> u16 {
        self.lagna_contributor_bindus
    }

    /// Все контрольные суммы и инварианты выполнены.
    #[must_use]
    pub fn valid(self) -> bool {
        self.valid
    }
}

/// Результат Аштакаварги: BAV 7 планет, BAV Лагны, PAV и SAV.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "AshtakavargaRaw", into = "AshtakavargaRaw")
)]
pub struct Ashtakavarga {
    bav: [[u8; 12]; 7],
    lagna_bav: [u8; 12],
    sav: [u16; 12],
    pav: [[[u8; 12]; 8]; 8],
    options: AshtakavargaOptions,
    checks: AshtakavargaChecks,
}

impl Ashtakavarga {
    /// BAV цели: для 7 планет — из массива, для Лагны — `lagna_bav`.
    #[must_use]
    pub fn bav(&self, planet: AshtakavargaPlanet) -> &[u8; 12] {
        if planet.is_lagna() {
            &self.lagna_bav
        } else {
            &self.bav[planet.index()]
        }
    }

    /// BAV планеты по [`Graha`]; для узлов — `None`.
    #[must_use]
    pub fn bav_for_graha(&self, graha: Graha) -> Option<&[u8; 12]> {
        AshtakavargaPlanet::from_graha(graha).map(|planet| self.bav(planet))
    }

    /// BAV Лагны (Σ 49; в SAV по умолчанию не входит).
    #[must_use]
    pub fn lagna_bav(&self) -> &[u8; 12] {
        &self.lagna_bav
    }

    /// SAV — сумма BAV семи планет (и BAV Лагны, если опция включена).
    #[must_use]
    pub fn sav(&self) -> &[u16; 12] {
        &self.sav
    }

    /// Бинду BAV цели в знаке.
    #[must_use]
    pub fn bindus(&self, planet: AshtakavargaPlanet, sign: Sign) -> u8 {
        self.bav(planet)[usize::from(sign_index(sign))]
    }

    /// Бинду SAV в знаке.
    #[must_use]
    pub fn sav_bindus(&self, sign: Sign) -> u16 {
        self.sav[usize::from(sign_index(sign))]
    }

    /// Бинду PAV: дал ли вкладчик бинду цели в знаке (`0` или `1`).
    #[must_use]
    pub fn pav_bit(
        &self,
        target: AshtakavargaPlanet,
        contributor: AshtakavargaPlanet,
        sign: Sign,
    ) -> u8 {
        self.pav[target.index()][contributor.index()][usize::from(sign_index(sign))]
    }

    /// Срез PAV для пары цель/вкладчик по 12 знакам.
    #[must_use]
    pub fn pav(&self, target: AshtakavargaPlanet, contributor: AshtakavargaPlanet) -> &[u8; 12] {
        &self.pav[target.index()][contributor.index()]
    }

    /// Полная таблица PAV `[target][contributor][sign]`.
    #[must_use]
    pub fn pav_all(&self) -> &[[[u8; 12]; 8]; 8] {
        &self.pav
    }

    /// Использованные опции.
    #[must_use]
    pub fn options(&self) -> AshtakavargaOptions {
        self.options
    }

    /// Использованные таблицы.
    #[must_use]
    pub fn tables(&self) -> AshtakavargaTables {
        self.options.tables
    }

    /// Традиция таблиц.
    #[must_use]
    pub fn tradition(&self) -> AshtakavargaTradition {
        self.options.tables.tradition
    }

    /// Контрольные суммы и инварианты.
    #[must_use]
    pub fn checks(&self) -> AshtakavargaChecks {
        self.checks
    }
}

fn compute_ashtakavarga(signs: &[Sign; 8], options: AshtakavargaOptions) -> Ashtakavarga {
    let tables = options.tables;
    let masks = tables.masks;
    let mut pav = [[[0_u8; 12]; 8]; 8];
    let mut bav_all = [[0_u8; 12]; 8];

    for target in 0..8_usize {
        for contributor in 0..8_usize {
            let contributor_index = sign_index(signs[contributor]);
            let mask = masks[target][contributor];
            for sign_offset in 0..12_usize {
                let sign_idx = (usize::from(contributor_index) + sign_offset) % 12;
                let relative = ((sign_idx + 12 - usize::from(contributor_index)) % 12) as u32;
                let bit = ((mask >> relative) & 1) as u8;
                pav[target][contributor][sign_idx] = bit;
                bav_all[target][sign_idx] += bit;
            }
        }
    }

    let mut bav = [[0_u8; 12]; 7];
    bav.copy_from_slice(&bav_all[..7]);
    let lagna_bav = bav_all[7];

    let mut sav = [0_u16; 12];
    for sign_idx in 0..12_usize {
        let mut total: u16 = 0;
        for row in &bav_all[..7] {
            total += u16::from(row[sign_idx]);
        }
        if options.include_lagna_bav_in_sav {
            total += u16::from(lagna_bav[sign_idx]);
        }
        sav[sign_idx] = total;
    }

    let mut bav_totals = [0_u16; 8];
    for (target, total) in bav_totals.iter_mut().enumerate() {
        *total = bav_all[target].iter().map(|value| u16::from(*value)).sum();
    }
    let sav_without_lagna_total: u16 = bav_totals[..7].iter().sum();
    let sav_total: u16 = sav.iter().sum();
    let expected_sav_total = if options.include_lagna_bav_in_sav {
        ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL
    } else {
        ASHTAKAVARGA_SAV_TOTAL
    };
    let lagna_contributor_bindus: u16 = (0..7_usize)
        .map(|target| u16::from(masks[target][7].count_ones() as u8))
        .sum();
    let valid = bav_totals == ASHTAKAVARGA_BAV_TOTALS
        && sav_without_lagna_total == ASHTAKAVARGA_SAV_TOTAL
        && sav_total == expected_sav_total
        && lagna_contributor_bindus == ASHTAKAVARGA_LAGNA_CONTRIBUTIONS;

    Ashtakavarga {
        bav,
        lagna_bav,
        sav,
        pav,
        options,
        checks: AshtakavargaChecks {
            bav_totals,
            sav_total,
            sav_without_lagna_total,
            lagna_contributor_bindus,
            expected_sav_total,
            valid,
        },
    }
}

/// Строит Аштакаваргу по сидерической D-1 карте [`VedicChart`].
///
/// # Ошибки
///
/// [`Error::Input`] с `field = "ashtakavarga.graha_signs"` — в карте
/// отсутствует одна из 7 планет (Sun..Saturn). Узлы и внешние планеты не
/// участвуют.
pub fn ashtakavarga(chart: &VedicChart) -> Result<Ashtakavarga, Error> {
    ashtakavarga_with_options(chart, &AshtakavargaOptions::default())
}

/// Строит Аштакаваргу с выбранными опциями/традицией.
///
/// # Ошибки
///
/// См. [`ashtakavarga`].
pub fn ashtakavarga_with_options(
    chart: &VedicChart,
    options: &AshtakavargaOptions,
) -> Result<Ashtakavarga, Error> {
    let mut signs = [Sign::Aries; 8];
    for planet in [
        AshtakavargaPlanet::Sun,
        AshtakavargaPlanet::Moon,
        AshtakavargaPlanet::Mars,
        AshtakavargaPlanet::Mercury,
        AshtakavargaPlanet::Jupiter,
        AshtakavargaPlanet::Venus,
        AshtakavargaPlanet::Saturn,
    ] {
        let graha = planet.as_graha().expect("planet maps to graha");
        signs[planet.index()] =
            chart
                .graha_sign(graha)
                .ok_or(Error::Input(InputError::InvalidValue {
                    field: "ashtakavarga.graha_signs",
                    message: "missing required graha sign",
                }))?;
    }
    signs[AshtakavargaPlanet::Lagna.index()] = chart.lagna_sign();
    Ok(compute_ashtakavarga(&signs, *options))
}

/// Строит Аштакаваргу по знакам выбранной варги (`vedic.md` §10; расширение).
///
/// Знаки семи грах и Лагны берутся из карты в варге `varga` (с учётом
/// настроек варг карты): те же позиции подставляются в таблицы BAV/SAV
/// вместо D-1. Это соглашение «варга-Аштакаварга»: отдельные классические
/// таблицы для варг не используются, поэтому контрольные суммы те же
/// (BAV Σ 48…56, SAV 337).
///
/// # Ошибки
///
/// [`Error::Input`] с `field = "ashtakavarga.graha_signs"`, если в карте
/// отсутствует одна из семи грах.
pub fn ashtakavarga_for_varga(
    chart: &VedicChart,
    varga: crate::varga::Varga,
) -> Result<Ashtakavarga, Error> {
    ashtakavarga_for_varga_with_options(chart, varga, &AshtakavargaOptions::default())
}

/// Строит Аштакаваргу по знакам выбранной варги с опциями.
///
/// # Ошибки
///
/// См. [`ashtakavarga_for_varga`].
pub fn ashtakavarga_for_varga_with_options(
    chart: &VedicChart,
    varga: crate::varga::Varga,
    options: &AshtakavargaOptions,
) -> Result<Ashtakavarga, Error> {
    let mut signs = [Sign::Aries; 8];
    for planet in [
        AshtakavargaPlanet::Sun,
        AshtakavargaPlanet::Moon,
        AshtakavargaPlanet::Mars,
        AshtakavargaPlanet::Mercury,
        AshtakavargaPlanet::Jupiter,
        AshtakavargaPlanet::Venus,
        AshtakavargaPlanet::Saturn,
    ] {
        let graha = planet.as_graha().expect("planet maps to graha");
        let point = chart
            .points()
            .iter()
            .find(|point| point.graha() == Some(graha))
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "ashtakavarga.graha_signs",
                message: "missing required graha sign",
            }))?;
        signs[planet.index()] = point.varga_sign(varga);
    }
    signs[AshtakavargaPlanet::Lagna.index()] = chart.lagna_varga_sign(varga);
    Ok(compute_ashtakavarga(&signs, *options))
}

/// Строит Аштакаваргу из явного знака Лагны и знаков грах (чистое ядро).
///
/// Узлы в `graha_signs` игнорируются. Дубликат или отсутствие одной из 7
/// планет — [`Error::Input`] с `field = "ashtakavarga.graha_signs"`.
pub fn ashtakavarga_from_signs(
    lagna_sign: Sign,
    graha_signs: &[(Graha, Sign)],
    options: &AshtakavargaOptions,
) -> Result<Ashtakavarga, Error> {
    let mut signs = [None; 8];
    for &(graha, sign) in graha_signs {
        let Some(planet) = AshtakavargaPlanet::from_graha(graha) else {
            continue;
        };
        let slot = &mut signs[planet.index()];
        if slot.is_some() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "ashtakavarga.graha_signs",
                message: "duplicate graha in graha_signs",
            }));
        }
        *slot = Some(sign);
    }
    let mut resolved = [Sign::Aries; 8];
    for planet in [
        AshtakavargaPlanet::Sun,
        AshtakavargaPlanet::Moon,
        AshtakavargaPlanet::Mars,
        AshtakavargaPlanet::Mercury,
        AshtakavargaPlanet::Jupiter,
        AshtakavargaPlanet::Venus,
        AshtakavargaPlanet::Saturn,
    ] {
        resolved[planet.index()] =
            signs[planet.index()].ok_or(Error::Input(InputError::InvalidValue {
                field: "ashtakavarga.graha_signs",
                message: "missing required graha sign",
            }))?;
    }
    resolved[AshtakavargaPlanet::Lagna.index()] = lagna_sign;
    Ok(compute_ashtakavarga(&resolved, *options))
}

#[cfg(feature = "serde")]
const ASHTAKAVARGA_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
fn invalid_ashtakavarga(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AshtakavargaTablesRaw {
    masks: [[u16; 8]; 8],
    tradition: AshtakavargaTradition,
}

#[cfg(feature = "serde")]
impl From<AshtakavargaTables> for AshtakavargaTablesRaw {
    fn from(tables: AshtakavargaTables) -> Self {
        Self {
            masks: tables.masks,
            tradition: tables.tradition,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AshtakavargaTablesRaw> for AshtakavargaTables {
    type Error = Error;

    fn try_from(raw: AshtakavargaTablesRaw) -> Result<Self, Self::Error> {
        AshtakavargaTables::new(raw.masks, raw.tradition)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AshtakavargaChecksRaw {
    bav_totals: [u16; 8],
    sav_total: u16,
    sav_without_lagna_total: u16,
    lagna_contributor_bindus: u16,
    expected_sav_total: u16,
    valid: bool,
}

#[cfg(feature = "serde")]
impl From<AshtakavargaChecks> for AshtakavargaChecksRaw {
    fn from(checks: AshtakavargaChecks) -> Self {
        Self {
            bav_totals: checks.bav_totals,
            sav_total: checks.sav_total,
            sav_without_lagna_total: checks.sav_without_lagna_total,
            lagna_contributor_bindus: checks.lagna_contributor_bindus,
            expected_sav_total: checks.expected_sav_total,
            valid: checks.valid,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AshtakavargaChecksRaw> for AshtakavargaChecks {
    type Error = Error;

    fn try_from(raw: AshtakavargaChecksRaw) -> Result<Self, Self::Error> {
        if raw.bav_totals != ASHTAKAVARGA_BAV_TOTALS {
            return Err(invalid_ashtakavarga(
                "ashtakavarga_checks.bav_totals",
                "BAV totals do not match checksums",
            ));
        }
        if raw.sav_without_lagna_total != ASHTAKAVARGA_SAV_TOTAL {
            return Err(invalid_ashtakavarga(
                "ashtakavarga_checks.sav_without_lagna_total",
                "SAV total without lagna must be 337",
            ));
        }
        if raw.lagna_contributor_bindus != ASHTAKAVARGA_LAGNA_CONTRIBUTIONS {
            return Err(invalid_ashtakavarga(
                "ashtakavarga_checks.lagna_contributor_bindus",
                "lagna contributor checksum must be 45",
            ));
        }
        if raw.expected_sav_total != ASHTAKAVARGA_SAV_TOTAL
            && raw.expected_sav_total != ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL
        {
            return Err(invalid_ashtakavarga(
                "ashtakavarga_checks.expected_sav_total",
                "expected SAV total must be 337 or 386",
            ));
        }
        if raw.sav_total != raw.expected_sav_total {
            return Err(invalid_ashtakavarga(
                "ashtakavarga_checks.sav_total",
                "SAV total does not match expected total",
            ));
        }
        if !raw.valid {
            return Err(invalid_ashtakavarga(
                "ashtakavarga_checks.valid",
                "checks must describe a valid result",
            ));
        }
        Ok(AshtakavargaChecks {
            bav_totals: raw.bav_totals,
            sav_total: raw.sav_total,
            sav_without_lagna_total: raw.sav_without_lagna_total,
            lagna_contributor_bindus: raw.lagna_contributor_bindus,
            expected_sav_total: raw.expected_sav_total,
            valid: raw.valid,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AshtakavargaRaw {
    schema_version: u32,
    bav: [[u8; 12]; 7],
    lagna_bav: [u8; 12],
    sav: [u16; 12],
    pav: [[[u8; 12]; 8]; 8],
    options: AshtakavargaOptions,
    checks: AshtakavargaChecks,
}

#[cfg(feature = "serde")]
impl From<Ashtakavarga> for AshtakavargaRaw {
    fn from(av: Ashtakavarga) -> Self {
        Self {
            schema_version: ASHTAKAVARGA_SCHEMA_VERSION,
            bav: av.bav,
            lagna_bav: av.lagna_bav,
            sav: av.sav,
            pav: av.pav,
            options: av.options,
            checks: av.checks,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<AshtakavargaRaw> for Ashtakavarga {
    type Error = Error;

    fn try_from(raw: AshtakavargaRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != ASHTAKAVARGA_SCHEMA_VERSION {
            return Err(invalid_ashtakavarga(
                "ashtakavarga",
                "unsupported schema_version",
            ));
        }
        let tables = raw.options.tables;
        let masks = tables.masks;
        for target in 0..8_usize {
            for contributor in 0..8_usize {
                let mask = masks[target][contributor];
                let mut matched = false;
                for candidate_sign in 0..12_u16 {
                    let mut ok = true;
                    for (sign_idx, value) in
                        raw.pav[target][contributor].iter().copied().enumerate()
                    {
                        let relative = (sign_idx as u16 + 12 - candidate_sign) % 12;
                        let expected_bit = ((mask >> relative) & 1) as u8;
                        if value != expected_bit {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        matched = true;
                        break;
                    }
                }
                if !matched {
                    return Err(invalid_ashtakavarga(
                        "ashtakavarga.pav",
                        "PAV row does not match table masks",
                    ));
                }
            }
        }
        for target in 0..8_usize {
            for sign_idx in 0..12_usize {
                let mut total: u8 = 0;
                for row in &raw.pav[target] {
                    let bit = row[sign_idx];
                    if bit > 1 {
                        return Err(invalid_ashtakavarga(
                            "ashtakavarga.pav",
                            "PAV entries must be 0 or 1",
                        ));
                    }
                    total += bit;
                }
                if target < 7 {
                    if raw.bav[target][sign_idx] != total {
                        return Err(invalid_ashtakavarga(
                            "ashtakavarga.bav",
                            "BAV does not equal sum of PAV contributors",
                        ));
                    }
                } else if raw.lagna_bav[sign_idx] != total {
                    return Err(invalid_ashtakavarga(
                        "ashtakavarga.lagna_bav",
                        "lagna BAV does not equal sum of PAV contributors",
                    ));
                }
            }
        }
        for sign_idx in 0..12_usize {
            let mut total: u16 = 0;
            for row in &raw.bav {
                total += u16::from(row[sign_idx]);
            }
            if raw.options.include_lagna_bav_in_sav {
                total += u16::from(raw.lagna_bav[sign_idx]);
            }
            if raw.sav[sign_idx] != total {
                return Err(invalid_ashtakavarga(
                    "ashtakavarga.sav",
                    "SAV does not equal sum of BAV rows",
                ));
            }
        }
        let mut bav_totals = [0_u16; 8];
        for (target, total) in bav_totals.iter_mut().enumerate() {
            let row: &[u8; 12] = if target < 7 {
                &raw.bav[target]
            } else {
                &raw.lagna_bav
            };
            *total = row.iter().map(|value| u16::from(*value)).sum();
        }
        let sav_without_lagna_total: u16 = bav_totals[..7].iter().sum();
        let sav_total: u16 = raw.sav.iter().sum();
        let expected_sav_total = if raw.options.include_lagna_bav_in_sav {
            ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL
        } else {
            ASHTAKAVARGA_SAV_TOTAL
        };
        let lagna_contributor_bindus: u16 = (0..7_usize)
            .map(|target| u16::from(masks[target][7].count_ones() as u8))
            .sum();
        let valid = bav_totals == ASHTAKAVARGA_BAV_TOTALS
            && sav_without_lagna_total == ASHTAKAVARGA_SAV_TOTAL
            && sav_total == expected_sav_total
            && lagna_contributor_bindus == ASHTAKAVARGA_LAGNA_CONTRIBUTIONS;
        let expected_checks = AshtakavargaChecks {
            bav_totals,
            sav_total,
            sav_without_lagna_total,
            lagna_contributor_bindus,
            expected_sav_total,
            valid,
        };
        if !valid || raw.checks != expected_checks {
            return Err(invalid_ashtakavarga(
                "ashtakavarga.checks",
                "stored checks do not match result invariants",
            ));
        }
        Ok(Ashtakavarga {
            bav: raw.bav,
            lagna_bav: raw.lagna_bav,
            sav: raw.sav,
            pav: raw.pav,
            options: raw.options,
            checks: raw.checks,
        })
    }
}

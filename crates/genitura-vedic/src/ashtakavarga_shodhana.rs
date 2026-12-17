//! Шодхана (трикона и экадхипати) и шодхья-пинда Аштакаварги
//! (`docs/conventions/vedic.md` §10.6, PVR §12.7, BPHS).
//!
//! Слой опциональный и не меняет базовый [`crate::Ashtakavarga`]:
//! [`shodhana`] принимает готовую BAV и возвращает [`ShodhanaAshtakavarga`] с
//! промежуточными и итоговыми строками, а [`shodhya_pinda`] считает
//! шодхья-пинду.
//!
//! # Правила (по `vedic.md` §10.6)
//!
//! ## Трикона-шодхана
//!
//! Для каждой BAV отдельно, по четырём тройкам знаков:
//! `(Ar, Le, Sg)`, `(Ta, Vi, Cp)`, `(Ge, Li, Aq)`, `(Cn, Sc, Pi)`.
//!
//! 1. Если хотя бы в одном знаке тройки `0` — тройка не меняется (правило PVR
//!    по умолчанию, [`TrikonaZeroRule::PreserveIfAnyZero`]).
//! 2. Если все три значения равны — они обнуляются.
//! 3. Иначе из всех трёх вычитается минимальное значение тройки.
//!
//! Вариант [`TrikonaZeroRule::ZeroThirdIfTwoZeros`]: при ровно одном нуле
//! тройка не меняется; при двух нулях третий знак также обнуляется.
//!
//! ## Экадхипати-шодхана
//!
//! Применяется после триконы к парам знаков одного управителя:
//! `(Ar, Sc)` — Марс, `(Ta, Li)` — Венера, `(Ge, Vi)` — Меркурий,
//! `(Sg, Pi)` — Юпитер, `(Cp, Aq)` — Сатурн. Лев/Рак (Солнце/Луна) пары не
//! имеют. Для каждой пары:
//!
//! 1. Если хотя бы один знак пары равен `0` — пара не меняется.
//! 2. Если оба знака заняты грахами — пара не меняется.
//! 3. Если один знак занят, другой пуст:
//!    - пустой имеет меньшее значение — пустой обнуляется;
//!    - пустой имеет большее значение — пустой становится равным занятому;
//!    - значения равны — пара не меняется.
//! 4. Если оба знака пусты:
//!    - значения равны — оба обнуляются;
//!    - различны — оба становятся равны меньшему.
//!
//! Занятость знаков задаётся в [`ShodhanaOptions`] (по умолчанию все знаки
//! пусты); [`shodhana_from_chart`] и [`ashtakavarga_with_shodhana`]
//! заполняют её по карте. По умолчанию занятость учитывает все 9 грах,
//! включая Раху/Кету; флаг [`ShodhanaOptions::with_nodes_occupy_signs`]
//! позволяет исключить узлы (в `vedic.md` §10.6 это помечено как спорный
//! вопрос). Дубли средних/истинных узлов схлопываются до первой точки в
//! каноническом порядке [`VedicChart::graha_sign`].
//!
//! ## Шодхья-пинда
//!
//! Считается по итоговой BAV после обеих шодхан (если соответствующая
//! редукция включена):
//!
//! * **Раши-пинда** = `Σ_sign SoAV[sign] * rasi_multiplier[sign]`,
//!   множители PVR Table 28: `[7, 10, 8, 4, 10, 6, 7, 8, 9, 5, 11, 12]`
//!   (Ar..Pi).
//! * **Граха-пинда** = `Σ_planet SoAV[sign_of_planet] * graha_multiplier[planet]`,
//!   множители PVR Table 29 для `[Sun, Moon, Mars, Mercury, Jupiter, Venus,
//!   Saturn]`: `[5, 5, 8, 5, 10, 7, 5]`.
//! * **Шодхья-пинда** = раши-пинда + граха-пинда.
//!
//! Пинда считается для 7 планетных BAV; BAV Лагны также проходит шодхану и
//! доступна через `soav`/`ekadhipati`, но пинда для неё не определяется.
//!
//! # Термины полей результата
//!
//! В [`ShodhanaAshtakavarga`] поле/геттер `soav` хранит строки **после
//! трикона-шодханы** (или равные исходным, если трикона выключена);
//! `ekadhipati` — строки **после экадхипати-шодханы** (итоговая SoAV, если
//! экадхипати включена). [`ShodhanaAshtakavarga::rav`] — синоним `soav`.

use genitura_core::{Error, InputError, Sign};

use crate::ashtakavarga::{
    Ashtakavarga, AshtakavargaOptions, AshtakavargaPlanet, AshtakavargaTables,
    AshtakavargaTradition, ashtakavarga_with_options,
};
use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::sign_index;

/// Множители раши-пинды по знакам Ar..Pi (PVR Table 28, `vedic.md` §10.6).
pub const SHODHYA_RASI_MULTIPLIERS: [u16; 12] = [7, 10, 8, 4, 10, 6, 7, 8, 9, 5, 11, 12];

/// Множители граха-пинды для `[Sun, Moon, Mars, Mercury, Jupiter, Venus,
/// Saturn]` (PVR Table 29, `vedic.md` §10.6).
pub const SHODHYA_GRAHA_MULTIPLIERS: [u16; 7] = [5, 5, 8, 5, 10, 7, 5];

const TRIKONA_INDICES: [[usize; 3]; 4] = [[0, 4, 8], [1, 5, 9], [2, 6, 10], [3, 7, 11]];

const EKADHIPATI_PAIRS: [[usize; 2]; 5] = [[0, 7], [1, 6], [2, 5], [8, 11], [9, 10]];

/// Вариант обработки нулей в трикона-шодхане (`vedic.md` §10.6).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TrikonaZeroRule {
    /// Если в тройке есть хотя бы один ноль — тройка не меняется (PVR,
    /// default).
    #[default]
    PreserveIfAnyZero,
    /// Если ноль ровно один — тройка не меняется; если нулей два — третий
    /// знак также обнуляется.
    ZeroThirdIfTwoZeros,
}

/// Опции шодханы и шодхья-пинды.
///
/// Поля приватные; используйте [`Default`]/[`ShodhanaOptions::new`] и
/// `with_*`-сеттеры.
///
/// `occupied_signs` и `graha_signs` — данные карты, необходимые для
/// экадхипати-шодханы и граха-пинды. В [`shodhana`] они берутся из опций
/// как есть (по умолчанию все знаки пусты, знаки грах не заданы);
/// [`shodhana_from_chart`] и [`ashtakavarga_with_shodhana`] заполняют их
/// автоматически по [`VedicChart`]. Традиция и таблицы BAV берутся из
/// исходной [`Ashtakavarga`] (см. [`ShodhanaAshtakavarga::tables`] и
/// [`ShodhanaAshtakavarga::tradition`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ShodhanaOptions {
    trikona_shodhana: bool,
    ekadhipati_shodhana: bool,
    pinda: bool,
    trikona_zero_rule: TrikonaZeroRule,
    occupied_signs: [bool; 12],
    graha_signs: Option<[Sign; 7]>,
    nodes_occupy_signs: bool,
}

/// Синоним [`ShodhanaOptions`] (имя из эскиза API §10.7).
pub type AshtakavargaReductionOptions = ShodhanaOptions;

impl Default for ShodhanaOptions {
    fn default() -> Self {
        Self {
            trikona_shodhana: true,
            ekadhipati_shodhana: true,
            pinda: false,
            trikona_zero_rule: TrikonaZeroRule::PreserveIfAnyZero,
            occupied_signs: [false; 12],
            graha_signs: None,
            nodes_occupy_signs: true,
        }
    }
}

impl ShodhanaOptions {
    /// Опции по умолчанию: трикона и экадхипати включены, пинда выключена
    /// (для неё нужны знаки грах), правило нулей — `PreserveIfAnyZero`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Применяется ли трикона-шодхана.
    #[must_use]
    pub fn trikona_shodhana(self) -> bool {
        self.trikona_shodhana
    }

    /// Включает/выключает трикона-шодхану.
    #[must_use]
    pub fn with_trikona_shodhana(mut self, enabled: bool) -> Self {
        self.trikona_shodhana = enabled;
        self
    }

    /// Применяется ли экадхипати-шодхана.
    #[must_use]
    pub fn ekadhipati_shodhana(self) -> bool {
        self.ekadhipati_shodhana
    }

    /// Включает/выключает экадхипати-шодхану.
    #[must_use]
    pub fn with_ekadhipati_shodhana(mut self, enabled: bool) -> Self {
        self.ekadhipati_shodhana = enabled;
        self
    }

    /// Считать ли шодхья-пинду в результате [`shodhana`].
    #[must_use]
    pub fn pinda(self) -> bool {
        self.pinda
    }

    /// Включает/выключает расчёт шодхья-пинды.
    #[must_use]
    pub fn with_pinda(mut self, enabled: bool) -> Self {
        self.pinda = enabled;
        self
    }

    /// Вариант обработки нулей в трикона-шодхане.
    #[must_use]
    pub fn trikona_zero_rule(self) -> TrikonaZeroRule {
        self.trikona_zero_rule
    }

    /// Заменяет правило нулей трикона-шодханы.
    #[must_use]
    pub fn with_trikona_zero_rule(mut self, rule: TrikonaZeroRule) -> Self {
        self.trikona_zero_rule = rule;
        self
    }

    /// Занятость знаков грахами `[Ar..Pi]` для экадхипати-шодханы.
    #[must_use]
    pub fn occupied_signs(self) -> [bool; 12] {
        self.occupied_signs
    }

    /// Заменяет занятость знаков грахами.
    #[must_use]
    pub fn with_occupied_signs(mut self, occupied_signs: [bool; 12]) -> Self {
        self.occupied_signs = occupied_signs;
        self
    }

    /// Заменяет занятость знаков 12-битной маской (бит `0` — Овен).
    #[must_use]
    pub fn with_occupied_signs_mask(mut self, mask: u16) -> Self {
        for (index, occupied) in self.occupied_signs.iter_mut().enumerate() {
            *occupied = ((mask >> index) & 1) != 0;
        }
        self
    }

    /// Занятость знаков 12-битной маской.
    #[must_use]
    pub fn occupied_signs_mask(self) -> u16 {
        let mut mask: u16 = 0;
        for (index, occupied) in self.occupied_signs.iter().enumerate() {
            if *occupied {
                mask |= 1 << index;
            }
        }
        mask
    }

    /// Знаки семи планет `[Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn]`
    /// для граха-пинды, если заданы.
    #[must_use]
    pub fn graha_signs(self) -> Option<[Sign; 7]> {
        self.graha_signs
    }

    /// Задаёт знаки семи планет для граха-пинды.
    #[must_use]
    pub fn with_graha_signs(mut self, graha_signs: [Sign; 7]) -> Self {
        self.graha_signs = Some(graha_signs);
        self
    }

    /// Учитывать ли Раху/Кету как занимающих знак при заполнении занятости
    /// по карте (по умолчанию `true`).
    #[must_use]
    pub fn nodes_occupy_signs(self) -> bool {
        self.nodes_occupy_signs
    }

    /// Управляет учётом Раху/Кету в занятости знаков по карте.
    #[must_use]
    pub fn with_nodes_occupy_signs(mut self, include: bool) -> Self {
        self.nodes_occupy_signs = include;
        self
    }
}

/// Раши-пинда, граха-пинда и их сумма для одной планетной BAV.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ShodhyaPindaRaw", into = "ShodhyaPindaRaw")
)]
pub struct ShodhyaPinda {
    rasi_pinda: u16,
    graha_pinda: u16,
    total: u16,
}

impl ShodhyaPinda {
    fn new(rasi_pinda: u16, graha_pinda: u16) -> Self {
        let total = rasi_pinda
            .checked_add(graha_pinda)
            .expect("shodhya pinda fits in u16");
        Self {
            rasi_pinda,
            graha_pinda,
            total,
        }
    }

    /// Раши-пинда.
    #[must_use]
    pub fn rasi_pinda(self) -> u16 {
        self.rasi_pinda
    }

    /// Граха-пинда.
    #[must_use]
    pub fn graha_pinda(self) -> u16 {
        self.graha_pinda
    }

    /// Сумма раши-пинды и граха-пинды.
    #[must_use]
    pub fn total(self) -> u16 {
        self.total
    }
}

/// Контрольные суммы и инварианты шодханы.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ShodhanaChecksRaw", into = "ShodhanaChecksRaw")
)]
pub struct ShodhanaChecks {
    source_totals: [u16; 8],
    trikona_totals: [u16; 8],
    ekadhipati_totals: [u16; 8],
    pinda_totals: Option<[u16; 7]>,
    valid: bool,
}

impl ShodhanaChecks {
    /// Суммы исходных BAV `[Sun..Saturn, Lagna]`.
    #[must_use]
    pub fn source_totals(self) -> [u16; 8] {
        self.source_totals
    }

    /// Суммы строк после трикона-шодханы `[Sun..Saturn, Lagna]`.
    #[must_use]
    pub fn trikona_totals(self) -> [u16; 8] {
        self.trikona_totals
    }

    /// Суммы строк после экадхипати-шодханы `[Sun..Saturn, Lagna]`.
    #[must_use]
    pub fn ekadhipati_totals(self) -> [u16; 8] {
        self.ekadhipati_totals
    }

    /// Суммы итоговых шодхья-пинд по 7 планетам, если пинда считалась.
    #[must_use]
    pub fn pinda_totals(self) -> Option<[u16; 7]> {
        self.pinda_totals
    }

    /// Все контрольные суммы и инварианты выполнены.
    #[must_use]
    pub fn valid(self) -> bool {
        self.valid
    }
}

/// Итог шодханы: исходная Аштакаварга, строки после триконы и экадхипати,
/// пинды (если запрошены), опции и проверки.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ShodhanaAshtakavargaRaw", into = "ShodhanaAshtakavargaRaw")
)]
pub struct ShodhanaAshtakavarga {
    source: Ashtakavarga,
    soav: [[u8; 12]; 8],
    ekadhipati: [[u8; 12]; 8],
    pindas: Option<[ShodhyaPinda; 7]>,
    options: ShodhanaOptions,
    checks: ShodhanaChecks,
}

impl ShodhanaAshtakavarga {
    /// Исходная Аштакаварга.
    #[must_use]
    pub fn source(&self) -> &Ashtakavarga {
        &self.source
    }

    /// Использованные опции шодханы.
    #[must_use]
    pub fn options(&self) -> ShodhanaOptions {
        self.options
    }

    /// Таблицы исходной Аштакаварги.
    #[must_use]
    pub fn tables(&self) -> AshtakavargaTables {
        self.source.tables()
    }

    /// Традиция таблиц исходной Аштакаварги.
    #[must_use]
    pub fn tradition(&self) -> AshtakavargaTradition {
        self.source.tradition()
    }

    /// Контрольные суммы и инварианты.
    #[must_use]
    pub fn checks(&self) -> ShodhanaChecks {
        self.checks
    }

    /// Строка после трикона-шодханы для цели (7 планет или Лагна).
    #[must_use]
    pub fn soav(&self, planet: AshtakavargaPlanet) -> &[u8; 12] {
        &self.soav[planet.index()]
    }

    /// Синоним [`Self::soav`] (строка после трикона-шодханы).
    #[must_use]
    pub fn rav(&self, planet: AshtakavargaPlanet) -> &[u8; 12] {
        self.soav(planet)
    }

    /// Все строки после трикона-шодханы `[Sun..Saturn, Lagna]`.
    #[must_use]
    pub fn soav_all(&self) -> &[[u8; 12]; 8] {
        &self.soav
    }

    /// Строка после экадхипати-шодханы (итоговая SoAV) для цели.
    #[must_use]
    pub fn ekadhipati(&self, planet: AshtakavargaPlanet) -> &[u8; 12] {
        &self.ekadhipati[planet.index()]
    }

    /// Все строки после экадхипати-шодханы `[Sun..Saturn, Lagna]`.
    #[must_use]
    pub fn ekadhipati_all(&self) -> &[[u8; 12]; 8] {
        &self.ekadhipati
    }

    /// Пинды 7 планет `[Sun..Saturn]`, если пинда запрошена и посчитана.
    #[must_use]
    pub fn pindas(&self) -> Option<&[ShodhyaPinda; 7]> {
        self.pindas.as_ref()
    }

    /// Пинда конкретной планеты из сохранённого результата.
    #[must_use]
    pub fn pinda(&self, planet: AshtakavargaPlanet) -> Option<ShodhyaPinda> {
        if planet.is_lagna() {
            return None;
        }
        self.pindas.as_ref().map(|pindas| pindas[planet.index()])
    }

    /// Шодхья-пинда указанной планеты (вычисляется по итоговой строке и
    /// знакам грах из опций; для Лагны не определяется).
    ///
    /// # Ошибки
    ///
    /// [`Error::Input`] с полем `ashtakavarga_shodhana.pinda`, если запрошена
    /// Лагна или в опциях не заданы знаки грах.
    pub fn shodhya_pinda(&self, planet: AshtakavargaPlanet) -> Result<ShodhyaPinda, Error> {
        shodhya_pinda(self, planet)
    }

    /// Итерирует итоговые строки `(цель, бинду после экадхипати)`.
    pub fn iter(&self) -> impl Iterator<Item = (AshtakavargaPlanet, &[u8; 12])> {
        AshtakavargaPlanet::ALL
            .into_iter()
            .enumerate()
            .map(|(index, planet)| (planet, &self.ekadhipati[index]))
    }

    /// Итерирует строки после триконы `(цель, бинду после триконы)`.
    pub fn iter_soav(&self) -> impl Iterator<Item = (AshtakavargaPlanet, &[u8; 12])> {
        AshtakavargaPlanet::ALL
            .into_iter()
            .enumerate()
            .map(|(index, planet)| (planet, &self.soav[index]))
    }
}

/// Трикона-шодхана одной строки BAV по 12 знакам Ar..Pi.
///
/// Правило и порядок применения — см. модульную документацию.
#[must_use]
pub fn trikona_shodhana_row(row: &[u8; 12], rule: TrikonaZeroRule) -> [u8; 12] {
    let mut out = [0_u8; 12];
    for triple in TRIKONA_INDICES {
        let values = [row[triple[0]], row[triple[1]], row[triple[2]]];
        match rule {
            TrikonaZeroRule::PreserveIfAnyZero => {
                if values.contains(&0) {
                    for (offset, &value) in values.iter().enumerate() {
                        out[triple[offset]] = value;
                    }
                } else {
                    let min = values[0].min(values[1]).min(values[2]);
                    for (offset, &value) in values.iter().enumerate() {
                        out[triple[offset]] = value - min;
                    }
                }
            }
            TrikonaZeroRule::ZeroThirdIfTwoZeros => {
                let zero_count = values.iter().filter(|&&value| value == 0).count();
                if zero_count == 1 {
                    for (offset, &value) in values.iter().enumerate() {
                        out[triple[offset]] = value;
                    }
                } else if zero_count >= 2 {
                    for &index in &triple {
                        out[index] = 0;
                    }
                } else {
                    let min = values[0].min(values[1]).min(values[2]);
                    for (offset, &value) in values.iter().enumerate() {
                        out[triple[offset]] = value - min;
                    }
                }
            }
        }
    }
    out
}

/// Экадхипати-шодхана одной строки BAV по 12 знакам Ar..Pi.
///
/// `occupied_signs[i]` — занят ли знак `i` грахой (для правил 2–4). Порядок
/// пар и правило — см. модульную документацию.
#[must_use]
pub fn ekadhipati_shodhana_row(row: &[u8; 12], occupied_signs: &[bool; 12]) -> [u8; 12] {
    let mut out = *row;
    for [first, second] in EKADHIPATI_PAIRS {
        let first_value = out[first];
        let second_value = out[second];
        if first_value == 0 || second_value == 0 {
            continue;
        }
        let first_occupied = occupied_signs[first];
        let second_occupied = occupied_signs[second];
        match (first_occupied, second_occupied) {
            (true, true) => {}
            (true, false) => {
                if second_value < first_value {
                    out[second] = 0;
                } else if second_value > first_value {
                    out[second] = first_value;
                }
            }
            (false, true) => {
                if first_value < second_value {
                    out[first] = 0;
                } else if first_value > second_value {
                    out[first] = second_value;
                }
            }
            (false, false) => {
                if first_value == second_value {
                    out[first] = 0;
                    out[second] = 0;
                } else {
                    let min = first_value.min(second_value);
                    out[first] = min;
                    out[second] = min;
                }
            }
        }
    }
    out
}

/// Занятость знаков грахами карты `[Ar..Pi]`.
///
/// Для каждой грахи берётся первая точка в каноническом порядке
/// ([`VedicChart::graha_sign`]); углы, жребии и внешние точки не участвуют.
/// По умолчанию учитываются все 9 грах (включая Раху/Кету); при
/// `include_nodes = false` — только 7 планет.
#[must_use]
pub fn occupied_signs_from_chart(chart: &VedicChart, include_nodes: bool) -> [bool; 12] {
    let mut occupied = [false; 12];
    for graha in Graha::ALL {
        if !include_nodes && graha.is_node() {
            continue;
        }
        if let Some(sign) = chart.graha_sign(graha) {
            occupied[usize::from(sign_index(sign))] = true;
        }
    }
    occupied
}

/// Знаки 7 планет `[Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn]` из
/// карты для граха-пинды.
///
/// # Ошибки
///
/// [`Error::Input`] с полем `ashtakavarga_shodhana.graha_signs`, если в карте
/// отсутствует одна из 7 планет.
pub fn graha_signs_from_chart(chart: &VedicChart) -> Result<[Sign; 7], Error> {
    let mut signs = [Sign::Aries; 7];
    for (index, planet) in AshtakavargaPlanet::ALL.into_iter().take(7).enumerate() {
        let graha = planet.as_graha().expect("planet maps to graha");
        signs[index] = chart
            .graha_sign(graha)
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "ashtakavarga_shodhana.graha_signs",
                message: "missing required graha sign",
            }))?;
    }
    Ok(signs)
}

fn rows_from_source(source: &Ashtakavarga) -> [[u8; 12]; 8] {
    let mut rows = [[0_u8; 12]; 8];
    for (index, planet) in AshtakavargaPlanet::ALL.into_iter().enumerate() {
        rows[index] = *source.bav(planet);
    }
    rows
}

fn row_totals(rows: &[[u8; 12]; 8]) -> [u16; 8] {
    let mut totals = [0_u16; 8];
    for (index, row) in rows.iter().enumerate() {
        totals[index] = row.iter().map(|&value| u16::from(value)).sum();
    }
    totals
}

fn compute_pinda_row(row: &[u8; 12], graha_signs: &[Sign; 7]) -> ShodhyaPinda {
    let rasi: u32 = row
        .iter()
        .enumerate()
        .map(|(index, &value)| u32::from(value) * u32::from(SHODHYA_RASI_MULTIPLIERS[index]))
        .sum();
    let graha: u32 = graha_signs
        .iter()
        .enumerate()
        .map(|(index, sign)| {
            u32::from(row[usize::from(sign_index(*sign))])
                * u32::from(SHODHYA_GRAHA_MULTIPLIERS[index])
        })
        .sum();
    ShodhyaPinda::new(
        u16::try_from(rasi).expect("rasi pinda fits in u16"),
        u16::try_from(graha).expect("graha pinda fits in u16"),
    )
}

fn compute_checks(
    source: &Ashtakavarga,
    source_rows: &[[u8; 12]; 8],
    soav: &[[u8; 12]; 8],
    ekadhipati: &[[u8; 12]; 8],
    pindas: Option<&[ShodhyaPinda; 7]>,
    options: ShodhanaOptions,
) -> ShodhanaChecks {
    let source_totals = row_totals(source_rows);
    let trikona_totals = row_totals(soav);
    let ekadhipati_totals = row_totals(ekadhipati);
    let pinda_totals = pindas.map(|pindas| {
        let mut totals = [0_u16; 7];
        for (index, pinda) in pindas.iter().enumerate() {
            totals[index] = pinda.total();
        }
        totals
    });
    let source_ok = source.checks().valid();
    let stage_ok = (0..8_usize).all(|target| {
        (0..12_usize).all(|sign| {
            let source_value = source_rows[target][sign];
            let trikona_value = soav[target][sign];
            let ekadhipati_value = ekadhipati[target][sign];
            let trikona_ok = if options.trikona_shodhana() {
                trikona_value <= source_value
            } else {
                trikona_value == source_value
            };
            let ekadhipati_ok = if options.ekadhipati_shodhana() {
                ekadhipati_value <= trikona_value
            } else {
                ekadhipati_value == trikona_value
            };
            trikona_ok && ekadhipati_ok
        })
    });
    let pinda_ok = match (&pindas, &pinda_totals) {
        (Some(pindas), Some(totals)) => pindas
            .iter()
            .zip(totals.iter())
            .all(|(pinda, total)| pinda.total() == *total),
        (None, None) => true,
        _ => false,
    };
    ShodhanaChecks {
        source_totals,
        trikona_totals,
        ekadhipati_totals,
        pinda_totals,
        valid: source_ok && stage_ok && pinda_ok && (pindas.is_some() == options.pinda()),
    }
}

fn invalid_shodhana(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

fn compute_shodhana(
    source: &Ashtakavarga,
    options: &ShodhanaOptions,
) -> Result<ShodhanaAshtakavarga, Error> {
    let source_rows = rows_from_source(source);

    let mut soav = [[0_u8; 12]; 8];
    for (target, row) in source_rows.iter().enumerate() {
        soav[target] = if options.trikona_shodhana() {
            trikona_shodhana_row(row, options.trikona_zero_rule())
        } else {
            *row
        };
    }

    let occupied = options.occupied_signs();
    let mut ekadhipati = [[0_u8; 12]; 8];
    for (target, row) in soav.iter().enumerate() {
        ekadhipati[target] = if options.ekadhipati_shodhana() {
            ekadhipati_shodhana_row(row, &occupied)
        } else {
            *row
        };
    }

    let pindas = if options.pinda() {
        let graha_signs = options.graha_signs().ok_or_else(|| {
            invalid_shodhana(
                "ashtakavarga_shodhana.options",
                "pinda requires graha signs from chart or options",
            )
        })?;
        let mut pindas = [ShodhyaPinda::new(0, 0); 7];
        for (target, pinda) in pindas.iter_mut().enumerate() {
            *pinda = compute_pinda_row(&ekadhipati[target], &graha_signs);
        }
        Some(pindas)
    } else {
        None
    };

    let checks = compute_checks(
        source,
        &source_rows,
        &soav,
        &ekadhipati,
        pindas.as_ref(),
        *options,
    );

    Ok(ShodhanaAshtakavarga {
        source: source.clone(),
        soav,
        ekadhipati,
        pindas,
        options: *options,
        checks,
    })
}

/// Применяет выбранные шодханы к готовой Аштакаварге.
///
/// Занятость знаков для экадхипати и знаки грах для пинды берутся из
/// [`ShodhanaOptions`]; для автоматического заполнения по карте используйте
/// [`shodhana_from_chart`] или [`ashtakavarga_with_shodhana`].
///
/// # Ошибки
///
/// [`Error::Input`] с полем `ashtakavarga_shodhana.options`, если включена
/// пинда, но не заданы знаки грах.
pub fn shodhana(
    source: &Ashtakavarga,
    options: &ShodhanaOptions,
) -> Result<ShodhanaAshtakavarga, Error> {
    compute_shodhana(source, options)
}

/// Применяет шодхану, заполняя занятость знаков и знаки грах по карте.
///
/// Занятость знаков вычисляется по [`occupied_signs_from_chart`] (с учётом
/// [`ShodhanaOptions::nodes_occupy_signs`]); если включена пинда, знаки грах
/// берутся из [`graha_signs_from_chart`].
///
/// # Ошибки
///
/// См. [`shodhana`] и [`graha_signs_from_chart`].
pub fn shodhana_from_chart(
    chart: &VedicChart,
    source: &Ashtakavarga,
    options: &ShodhanaOptions,
) -> Result<ShodhanaAshtakavarga, Error> {
    let mut effective = *options;
    if effective.ekadhipati_shodhana() {
        effective = effective.with_occupied_signs(occupied_signs_from_chart(
            chart,
            effective.nodes_occupy_signs(),
        ));
    }
    if effective.pinda() {
        effective = effective.with_graha_signs(graha_signs_from_chart(chart)?);
    }
    compute_shodhana(source, &effective)
}

/// Строит Аштакаваргу по карте и сразу применяет выбранную шодхану.
///
/// Занятость знаков и знаки грах извлекаются из `chart`.
///
/// # Ошибки
///
/// См. [`ashtakavarga_with_options`], [`shodhana_from_chart`].
pub fn ashtakavarga_with_shodhana(
    chart: &VedicChart,
    av_options: &AshtakavargaOptions,
    shodhana_options: &ShodhanaOptions,
) -> Result<ShodhanaAshtakavarga, Error> {
    let source = ashtakavarga_with_options(chart, av_options)?;
    shodhana_from_chart(chart, &source, shodhana_options)
}

/// Шодхья-пинда указанной планеты по итоговой строке [`ShodhanaAshtakavarga`]
/// (после экадхипати, если она включена) и знакам грах из опций результата.
///
/// # Ошибки
///
/// [`Error::Input`] с полем `ashtakavarga_shodhana.pinda`, если запрошена
/// Лагна; [`Error::Input`] с полем `ashtakavarga_shodhana.options`, если в
/// опциях результата не заданы знаки грах.
pub fn shodhya_pinda(
    shodhana: &ShodhanaAshtakavarga,
    planet: AshtakavargaPlanet,
) -> Result<ShodhyaPinda, Error> {
    if planet.is_lagna() {
        return Err(invalid_shodhana(
            "ashtakavarga_shodhana.pinda",
            "shodhya pinda is defined only for seven planets, not Lagna",
        ));
    }
    let graha_signs = shodhana.options().graha_signs().ok_or_else(|| {
        invalid_shodhana(
            "ashtakavarga_shodhana.options",
            "shodhya pinda requires graha signs",
        )
    })?;
    Ok(compute_pinda_row(shodhana.ekadhipati(planet), &graha_signs))
}

/// Шодхья-пинды всех 7 планет `[Sun..Saturn]`.
///
/// # Ошибки
///
/// См. [`shodhya_pinda`].
pub fn shodhya_pindas(shodhana: &ShodhanaAshtakavarga) -> Result<[ShodhyaPinda; 7], Error> {
    let mut pindas = [ShodhyaPinda::new(0, 0); 7];
    for (index, pinda) in pindas.iter_mut().enumerate() {
        let planet = AshtakavargaPlanet::ALL[index];
        *pinda = shodhya_pinda(shodhana, planet)?;
    }
    Ok(pindas)
}

#[cfg(feature = "serde")]
const SHODHANA_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ShodhyaPindaRaw {
    rasi_pinda: u16,
    graha_pinda: u16,
    total: u16,
}

#[cfg(feature = "serde")]
impl From<ShodhyaPinda> for ShodhyaPindaRaw {
    fn from(pinda: ShodhyaPinda) -> Self {
        Self {
            rasi_pinda: pinda.rasi_pinda,
            graha_pinda: pinda.graha_pinda,
            total: pinda.total,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ShodhyaPindaRaw> for ShodhyaPinda {
    type Error = Error;

    fn try_from(raw: ShodhyaPindaRaw) -> Result<Self, Self::Error> {
        let expected_total = raw.rasi_pinda.checked_add(raw.graha_pinda).ok_or_else(|| {
            invalid_shodhana("shodhya_pinda.total", "shodhya pinda total overflows u16")
        })?;
        if raw.total != expected_total {
            return Err(invalid_shodhana(
                "shodhya_pinda.total",
                "shodhya pinda total must equal rasi + graha pinda",
            ));
        }
        Ok(ShodhyaPinda {
            rasi_pinda: raw.rasi_pinda,
            graha_pinda: raw.graha_pinda,
            total: raw.total,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ShodhanaChecksRaw {
    source_totals: [u16; 8],
    trikona_totals: [u16; 8],
    ekadhipati_totals: [u16; 8],
    pinda_totals: Option<[u16; 7]>,
    valid: bool,
}

#[cfg(feature = "serde")]
impl From<ShodhanaChecks> for ShodhanaChecksRaw {
    fn from(checks: ShodhanaChecks) -> Self {
        Self {
            source_totals: checks.source_totals,
            trikona_totals: checks.trikona_totals,
            ekadhipati_totals: checks.ekadhipati_totals,
            pinda_totals: checks.pinda_totals,
            valid: checks.valid,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ShodhanaChecksRaw> for ShodhanaChecks {
    type Error = Error;

    fn try_from(raw: ShodhanaChecksRaw) -> Result<Self, Self::Error> {
        if !raw.valid {
            return Err(invalid_shodhana(
                "ashtakavarga_shodhana.checks.valid",
                "checks must describe a valid result",
            ));
        }
        Ok(ShodhanaChecks {
            source_totals: raw.source_totals,
            trikona_totals: raw.trikona_totals,
            ekadhipati_totals: raw.ekadhipati_totals,
            pinda_totals: raw.pinda_totals,
            valid: raw.valid,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ShodhanaAshtakavargaRaw {
    schema_version: u32,
    source: Ashtakavarga,
    soav: [[u8; 12]; 8],
    ekadhipati: [[u8; 12]; 8],
    pindas: Option<[ShodhyaPinda; 7]>,
    options: ShodhanaOptions,
    checks: ShodhanaChecks,
}

#[cfg(feature = "serde")]
impl From<ShodhanaAshtakavarga> for ShodhanaAshtakavargaRaw {
    fn from(shodhana: ShodhanaAshtakavarga) -> Self {
        Self {
            schema_version: SHODHANA_SCHEMA_VERSION,
            source: shodhana.source,
            soav: shodhana.soav,
            ekadhipati: shodhana.ekadhipati,
            pindas: shodhana.pindas,
            options: shodhana.options,
            checks: shodhana.checks,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ShodhanaAshtakavargaRaw> for ShodhanaAshtakavarga {
    type Error = Error;

    fn try_from(raw: ShodhanaAshtakavargaRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != SHODHANA_SCHEMA_VERSION {
            return Err(invalid_shodhana(
                "ashtakavarga_shodhana",
                "unsupported schema_version",
            ));
        }
        let computed = compute_shodhana(&raw.source, &raw.options)?;
        if raw.soav != computed.soav {
            return Err(invalid_shodhana(
                "ashtakavarga_shodhana.soav",
                "stored trikona rows do not match source and options",
            ));
        }
        if raw.ekadhipati != computed.ekadhipati {
            return Err(invalid_shodhana(
                "ashtakavarga_shodhana.ekadhipati",
                "stored ekadhipati rows do not match source and options",
            ));
        }
        if raw.pindas != computed.pindas {
            return Err(invalid_shodhana(
                "ashtakavarga_shodhana.pindas",
                "stored pindas do not match source and options",
            ));
        }
        if raw.checks != computed.checks {
            return Err(invalid_shodhana(
                "ashtakavarga_shodhana.checks",
                "stored checks do not match result invariants",
            ));
        }
        Ok(computed)
    }
}

//! Сударшана-даша (`docs/conventions/vedic.md` §7.2).
//!
//! # Правила
//!
//! * 12 домов-дат по 1 году: в `k`-й год жизни (с 1-го) активен дом
//!   `((k − 1) mod 12) + 1`; период = 1 год на дом/знак. Полный цикл — 12
//!   лет, после чего последовательность повторяется (`cycles`, по умолчанию 1).
//! * Антардаши: 12 равных частей даша-года; первая антардаша — знак даши
//!   (тот же дом), далее по 12 знакам вперёд по зодиаку. Пратьянтардаши
//!   делят каждую антардашу так же (`levels` `1..=3`, по умолчанию 3).
//! * Длина года — [`YearLength`], по умолчанию `FixedDays(365.25)`, как в
//!   остальных дашах (`vedic.md` §8.6). Переменные модели года требуют
//!   календаря [`crate::year::YearArithmetic`] и передаются в
//!   `sudarshana_dasha_with_calendar` / `sudarshana_dasha_from_signs_with_calendar`;
//!   без календаря они дают [`Error::Input`] (`field = "year_length"`).
//! * Старт — момент карты (`chart.moment().utc()`), для чистой функции —
//!   явный `JulianDate<Utc>`.
//! * Границы полуоткрытые `[start, end)`; `end` одного периода равен `start`
//!   следующего; внутренние границы считаются от якоря без накопления
//!   округлений.
//!
//! # Три колеса и `SudarshanaAnchor`
//!
//! Дом `h` соответствует трём знакам:
//! `sign_from_lagna(h)`, `sign_from_moon(h)`, `sign_from_sun(h)`.
//!
//! * [`SudarshanaAnchor::AllThree`] (по умолчанию) — период объединяет все три
//!   колеса: `wheel() == None`, `signs()` возвращает три знака дома, `sign()`
//!   — знак от Лагны (внутреннее колесо).
//! * [`SudarshanaAnchor::Lagna`] — только колесо Лагны
//!   (`wheel() == Some(SudarshanaWheel::Lagna)`).
//! * [`SudarshanaAnchor::StrongestOfThree`] — выбирается одно колесо. Полный
//!   движок силы в этой задаче не реализуется, поэтому используется явное
//!   детерминированное соглашение: выбирается опорный знак (Лагна/Луна/Солнце)
//!   с наибольшим числом грах (`point.graha().is_some()`), при равенстве —
//!   Лагна, затем Луна, затем Солнце. Для [`sudarshana_dasha_from_signs`]
//!   занятость неизвестна (все нули), поэтому `StrongestOfThree` вырождается в
//!   Лагну.
//!
//! Собственный тип результата [`SudarshanaDasha`] используется вместо
//! [`crate::dasha::DashaTree`], чтобы не смешивать системы даш и не зависеть
//! от правил Чара-даши для корневых знаков Скорпиона/Водолея.

use std::fmt;

use genitura_core::{Body, ChartPoint, Error, HouseNumber, InputError, JulianDate, Sign, Utc};

use crate::chart::VedicChart;
use crate::dasha::{ResolvedYear, YearLength};
use crate::sudarshana::SudarshanaWheel;
use crate::year::YearArithmetic;
use crate::{sign_from_index, sign_index};

/// Длительность полного цикла Сударшана-даши, лет.
pub const SUDARSHANA_CYCLE_YEARS: u16 = 12;

const DAYS_TOLERANCE: f64 = 1e-6;
const MAX_SUDARSHANA_LEVELS: u8 = 3;

/// Выбор опорного колеса Сударшана-даши (`vedic.md` §7.2).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SudarshanaAnchor {
    /// Все три колеса одновременно (Лагна, Луна, Солнце); по умолчанию.
    #[default]
    AllThree,
    /// Одно колесо, выбранное детерминированно по занятости знаков
    /// (упрощённое соглашение; см. модуль).
    StrongestOfThree,
    /// Только колесо Лагны.
    Lagna,
}

impl SudarshanaAnchor {
    /// Каноническое имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::AllThree => "AllThree",
            Self::StrongestOfThree => "StrongestOfThree",
            Self::Lagna => "Lagna",
        }
    }
}

impl fmt::Display for SudarshanaAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Опции Сударшана-даши (`vedic.md` §7.2).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        try_from = "SudarshanaDashaOptionsRaw",
        into = "SudarshanaDashaOptionsRaw"
    )
)]
pub struct SudarshanaDashaOptions {
    year_length: YearLength,
    levels: u8,
    cycles: u8,
    anchor: SudarshanaAnchor,
}

impl Default for SudarshanaDashaOptions {
    fn default() -> Self {
        Self {
            year_length: YearLength::default(),
            levels: 3,
            cycles: 1,
            anchor: SudarshanaAnchor::AllThree,
        }
    }
}

impl SudarshanaDashaOptions {
    /// Опции по умолчанию: 365.25 суток, 3 уровня, 1 цикл, `AllThree`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Длина года.
    #[must_use]
    pub fn year_length(self) -> YearLength {
        self.year_length
    }

    /// Заменяет длину года.
    #[must_use]
    pub fn with_year_length(mut self, year_length: YearLength) -> Self {
        self.year_length = year_length;
        self
    }

    /// Число уровней `1..=3` (MD, AD, PD).
    #[must_use]
    pub fn levels(self) -> u8 {
        self.levels
    }

    /// Заменяет число уровней.
    #[must_use]
    pub fn with_levels(mut self, levels: u8) -> Self {
        self.levels = levels;
        self
    }

    /// Число 12-летних циклов (по умолчанию 1).
    #[must_use]
    pub fn cycles(self) -> u8 {
        self.cycles
    }

    /// Заменяет число циклов.
    #[must_use]
    pub fn with_cycles(mut self, cycles: u8) -> Self {
        self.cycles = cycles;
        self
    }

    /// Опора (колесо/колёса).
    #[must_use]
    pub fn anchor(self) -> SudarshanaAnchor {
        self.anchor
    }

    /// Заменяет опору.
    #[must_use]
    pub fn with_anchor(mut self, anchor: SudarshanaAnchor) -> Self {
        self.anchor = anchor;
        self
    }
}

/// Один период Сударшана-даши (дом/год и вложенные антардаши).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SudarshanaPeriodRaw", into = "SudarshanaPeriodRaw")
)]
pub struct SudarshanaPeriod {
    house: HouseNumber,
    level: u8,
    start: JulianDate<Utc>,
    end: JulianDate<Utc>,
    fraction: f64,
    signs: [Sign; 3],
    wheel: Option<SudarshanaWheel>,
    children: Vec<SudarshanaPeriod>,
}

impl SudarshanaPeriod {
    /// Номер дома `1..=12`, относительно которого отсчитан знак периода
    /// (для корня — дом года, для подпериода — знак-дом в колесе).
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Уровень: 1 — махадаша, 2 — антардаша, 3 — пратьянтардаша.
    #[must_use]
    pub fn level(&self) -> u8 {
        self.level
    }

    /// Начало периода (включительно), UTC.
    #[must_use]
    pub fn start(&self) -> JulianDate<Utc> {
        self.start
    }

    /// Конец периода (исключительно), UTC.
    #[must_use]
    pub fn end(&self) -> JulianDate<Utc> {
        self.end
    }

    /// Длительность периода в сутках (`end − start`).
    #[must_use]
    pub fn duration_days(&self) -> f64 {
        self.end.to_jd() - self.start.to_jd()
    }

    /// Доля родительского периода (для корней — 1/12 цикла).
    #[must_use]
    pub fn fraction(&self) -> f64 {
        self.fraction
    }

    /// Три знака дома периода: `[от Лагны, от Луны, от Солнца]`.
    #[must_use]
    pub fn signs(&self) -> [Sign; 3] {
        self.signs
    }

    /// Основной знак периода: для одного колеса — знак этого колеса; для
    /// `AllThree` — знак от Лагны (внутреннее колесо).
    #[must_use]
    pub fn sign(&self) -> Sign {
        match self.wheel {
            Some(wheel) => self.signs[wheel.index()],
            None => self.signs[0],
        }
    }

    /// Знак периода в указанном колесе.
    #[must_use]
    pub fn sign_for_wheel(&self, wheel: SudarshanaWheel) -> Sign {
        self.signs[wheel.index()]
    }

    /// Активное колесо: `None` для `AllThree` (все три), `Some(wheel)` для
    /// одной опоры.
    #[must_use]
    pub fn wheel(&self) -> Option<SudarshanaWheel> {
        self.wheel
    }

    /// Вложенные подпериоды.
    #[must_use]
    pub fn children(&self) -> &[SudarshanaPeriod] {
        &self.children
    }

    /// Попадает ли момент `instant` в полуоткрытый интервал `[start, end)`.
    #[must_use]
    pub fn contains(&self, instant: JulianDate<Utc>) -> bool {
        self.start <= instant && instant < self.end
    }
}

/// Проверки инвариантов дерева Сударшана-даши.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        try_from = "SudarshanaDashaChecksRaw",
        into = "SudarshanaDashaChecksRaw"
    )
)]
pub struct SudarshanaDashaChecks {
    period_count: usize,
    root_count: usize,
    levels: u8,
    continuous: bool,
    children_sum_ok: bool,
    bounds_valid: bool,
    root_span_ok: bool,
    root_total_days: f64,
    nominal_root_days: f64,
    valid: bool,
}

impl SudarshanaDashaChecks {
    /// Общее число периодов всех уровней.
    #[must_use]
    pub fn period_count(self) -> usize {
        self.period_count
    }

    /// Число корневых периодов.
    #[must_use]
    pub fn root_count(self) -> usize {
        self.root_count
    }

    /// Число уровней дерева.
    #[must_use]
    pub fn levels(self) -> u8 {
        self.levels
    }

    /// Непрерывны ли корни (`end[i] == start[i+1]`).
    #[must_use]
    pub fn continuous(self) -> bool {
        self.continuous
    }

    /// Покрывают ли дети каждый период без зазоров/перекрытий.
    #[must_use]
    pub fn children_sum_ok(self) -> bool {
        self.children_sum_ok
    }

    /// Корректны ли границы (`start < end`, конечность, уровни).
    #[must_use]
    pub fn bounds_valid(self) -> bool {
        self.bounds_valid
    }

    /// Совпадает ли суммарная длительность корней с номинальной.
    #[must_use]
    pub fn root_span_ok(self) -> bool {
        self.root_span_ok
    }

    /// Сумма длительностей корней, сутки.
    #[must_use]
    pub fn root_total_days(self) -> f64 {
        self.root_total_days
    }

    /// Номинальная длительность корней (`cycles * 12 * year_days`), сутки.
    #[must_use]
    pub fn nominal_root_days(self) -> f64 {
        self.nominal_root_days
    }

    /// Все инварианты выполнены.
    #[must_use]
    pub fn valid(self) -> bool {
        self.valid
    }
}

/// Дерево Сударшана-даши.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SudarshanaDashaRaw", into = "SudarshanaDashaRaw")
)]
pub struct SudarshanaDasha {
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    anchor: SudarshanaAnchor,
    effective_wheel: Option<SudarshanaWheel>,
    options: SudarshanaDashaOptions,
    year_length: YearLength,
    year_days: f64,
    anchor_instant: JulianDate<Utc>,
    levels: u8,
    roots: Vec<SudarshanaPeriod>,
    checks: SudarshanaDashaChecks,
}

impl SudarshanaDasha {
    /// Знак Лагны (опора колеса `Lagna`).
    #[must_use]
    pub fn lagna_sign(&self) -> Sign {
        self.lagna_sign
    }

    /// Знак Луны (опора колеса `Moon`).
    #[must_use]
    pub fn moon_sign(&self) -> Sign {
        self.moon_sign
    }

    /// Знак Солнца (опора колеса `Sun`).
    #[must_use]
    pub fn sun_sign(&self) -> Sign {
        self.sun_sign
    }

    /// Режим опоры из опций.
    #[must_use]
    pub fn anchor_mode(&self) -> SudarshanaAnchor {
        self.anchor
    }

    /// Фактически выбранное колесо: `None` для `AllThree`, `Some(wheel)` для
    /// одной опоры (`Lagna` или выбранной `StrongestOfThree`).
    #[must_use]
    pub fn effective_wheel(&self) -> Option<SudarshanaWheel> {
        self.effective_wheel
    }

    /// Опции, с которыми построено дерево.
    #[must_use]
    pub fn options(&self) -> &SudarshanaDashaOptions {
        &self.options
    }

    /// Эффективная длина года.
    #[must_use]
    pub fn year_length(&self) -> YearLength {
        self.year_length
    }

    /// Длина года в сутках.
    ///
    /// Для `FixedDays` — точная длина года; для переменных моделей — средняя
    /// длина года за номинальный пролёт дерева (`номинальные сутки / (циклы ·
    /// 12)`).
    #[must_use]
    pub fn year_days(&self) -> f64 {
        self.year_days
    }

    /// Момент рождения — якорь дерева, UTC.
    #[must_use]
    pub fn anchor(&self) -> JulianDate<Utc> {
        self.anchor_instant
    }

    /// Синоним [`Self::anchor`].
    #[must_use]
    pub fn anchor_instant(&self) -> JulianDate<Utc> {
        self.anchor_instant
    }

    /// Число уровней.
    #[must_use]
    pub fn levels(&self) -> u8 {
        self.levels
    }

    /// Корневые (махадаша) периоды.
    #[must_use]
    pub fn roots(&self) -> &[SudarshanaPeriod] {
        &self.roots
    }

    /// Опора (знак 1-го дома) указанного колеса.
    #[must_use]
    pub fn reference_sign(&self, wheel: SudarshanaWheel) -> Sign {
        match wheel {
            SudarshanaWheel::Lagna => self.lagna_sign,
            SudarshanaWheel::Moon => self.moon_sign,
            SudarshanaWheel::Sun => self.sun_sign,
        }
    }

    /// Знак дома `house` в указанном колесе.
    #[must_use]
    pub fn sign_in_house(&self, wheel: SudarshanaWheel, house: HouseNumber) -> Sign {
        wheel_sign(self.reference_sign(wheel), house)
    }

    /// Номер дома знака `sign` в указанном колесе.
    #[must_use]
    pub fn house_of_sign(&self, wheel: SudarshanaWheel, sign: Sign) -> HouseNumber {
        house_of(self.reference_sign(wheel), sign)
    }

    /// Три знака дома `house` в порядке `[Lagna, Moon, Sun]`.
    #[must_use]
    pub fn house_signs(&self, house: HouseNumber) -> [Sign; 3] {
        [
            self.sign_in_house(SudarshanaWheel::Lagna, house),
            self.sign_in_house(SudarshanaWheel::Moon, house),
            self.sign_in_house(SudarshanaWheel::Sun, house),
        ]
    }

    /// Плоский список всех периодов дерева (в порядке обхода).
    #[must_use]
    pub fn periods(&self) -> Vec<&SudarshanaPeriod> {
        let mut out = Vec::new();
        for root in &self.roots {
            collect_periods(root, &mut out);
        }
        out
    }

    /// Итератор по всем периодам дерева.
    pub fn iter(&self) -> impl Iterator<Item = &SudarshanaPeriod> {
        self.periods().into_iter()
    }

    /// Цепочка активных периодов в момент `instant`: от махадаши к текущему
    /// уровню. Вне покрытия дерева — пустой вектор; точка на границе
    /// принадлежит следующему периоду (`[start, end)`).
    #[must_use]
    pub fn active_periods_at(&self, instant: JulianDate<Utc>) -> Vec<&SudarshanaPeriod> {
        let mut out = Vec::new();
        let mut level = self.roots.as_slice();
        while let Some(found) = level.iter().find(|period| period.contains(instant)) {
            out.push(found);
            level = found.children.as_slice();
        }
        out
    }

    /// Синоним [`Self::active_periods_at`].
    #[must_use]
    pub fn active_at(&self, instant: JulianDate<Utc>) -> Vec<&SudarshanaPeriod> {
        self.active_periods_at(instant)
    }

    /// Проверки инвариантов дерева.
    #[must_use]
    pub fn checks(&self) -> SudarshanaDashaChecks {
        self.checks
    }

    /// Сумма длительностей корней, сутки.
    #[must_use]
    pub fn total_root_days(&self) -> f64 {
        self.checks.root_total_days
    }
}

fn collect_periods<'a>(period: &'a SudarshanaPeriod, out: &mut Vec<&'a SudarshanaPeriod>) {
    out.push(period);
    for child in &period.children {
        collect_periods(child, out);
    }
}

fn wheel_sign(reference: Sign, house: HouseNumber) -> Sign {
    sign_from_index((sign_index(reference) + (house.get() - 1)) % 12)
}

fn signs_for_house(
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    house: HouseNumber,
) -> [Sign; 3] {
    [
        wheel_sign(lagna_sign, house),
        wheel_sign(moon_sign, house),
        wheel_sign(sun_sign, house),
    ]
}

fn house_of(reference: Sign, sign: Sign) -> HouseNumber {
    let distance = (sign_index(sign) + 12 - sign_index(reference)) % 12;
    HouseNumber::new(distance + 1).expect("whole-sign house is in 1..=12")
}

fn jd_from(value: f64) -> Result<JulianDate<Utc>, Error> {
    JulianDate::<Utc>::from_jd(value)
}

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() <= DAYS_TOLERANCE
}

fn validate_levels(levels: u8) -> Result<(), Error> {
    if levels == 0 || levels > MAX_SUDARSHANA_LEVELS {
        return Err(Error::Input(InputError::InvalidValue {
            field: "sudarshana.levels",
            message: "levels must be in 1..=3",
        }));
    }
    Ok(())
}

fn validate_cycles(cycles: u8) -> Result<(), Error> {
    if cycles == 0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "sudarshana.cycles",
            message: "cycles must be >= 1",
        }));
    }
    Ok(())
}

fn select_effective_wheel(
    anchor: SudarshanaAnchor,
    reference_signs: [Sign; 3],
    occupancy: &[u8; 12],
) -> Option<SudarshanaWheel> {
    match anchor {
        SudarshanaAnchor::AllThree => None,
        SudarshanaAnchor::Lagna => Some(SudarshanaWheel::Lagna),
        SudarshanaAnchor::StrongestOfThree => {
            // Детерминированный выбор: максимум грах в опорном знаке,
            // tie-break в порядке Lagna → Moon → Sun.
            let mut best = SudarshanaWheel::Lagna;
            let mut best_count = occupancy[usize::from(sign_index(reference_signs[0]))];
            for wheel in [SudarshanaWheel::Moon, SudarshanaWheel::Sun] {
                let count = occupancy[usize::from(sign_index(reference_signs[wheel.index()]))];
                if count > best_count {
                    best = wheel;
                    best_count = count;
                }
            }
            Some(best)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_subperiods(
    parent_house: HouseNumber,
    start_jd: f64,
    end_jd: f64,
    level: u8,
    max_level: u8,
    reference_signs: [Sign; 3],
    effective_wheel: Option<SudarshanaWheel>,
) -> Result<Vec<SudarshanaPeriod>, Error> {
    if level > max_level {
        return Ok(Vec::new());
    }
    let duration = end_jd - start_jd;
    let parent_index = parent_house.get() - 1;
    let mut children = Vec::with_capacity(12);
    for step in 0..12_u8 {
        let house_index = (parent_index + step) % 12;
        let house = HouseNumber::new(house_index + 1).expect("house is in 1..=12");
        let step_start = if step == 0 {
            start_jd
        } else {
            start_jd + duration * (f64::from(step) / 12.0)
        };
        let step_end = if step == 11 {
            end_jd
        } else {
            start_jd + duration * (f64::from(step + 1) / 12.0)
        };
        let start = jd_from(step_start)?;
        let end = jd_from(step_end)?;
        let nested = if level < max_level {
            build_subperiods(
                house,
                step_start,
                step_end,
                level + 1,
                max_level,
                reference_signs,
                effective_wheel,
            )?
        } else {
            Vec::new()
        };
        children.push(SudarshanaPeriod {
            house,
            level,
            start,
            end,
            fraction: 1.0 / 12.0,
            signs: signs_for_house(
                reference_signs[0],
                reference_signs[1],
                reference_signs[2],
                house,
            ),
            wheel: effective_wheel,
            children: nested,
        });
    }
    Ok(children)
}

fn count_periods(periods: &[SudarshanaPeriod]) -> usize {
    periods
        .iter()
        .map(|period| 1 + count_periods(&period.children))
        .sum()
}

fn validate_period_bounds(period: &SudarshanaPeriod, levels: u8) -> bool {
    if period.level == 0 || period.level > levels {
        return false;
    }
    let start = period.start.to_jd();
    let end = period.end.to_jd();
    if !start.is_finite() || !end.is_finite() || start >= end {
        return false;
    }
    if !period.fraction.is_finite() || period.fraction <= 0.0 || period.fraction > 1.0 {
        return false;
    }
    period
        .children
        .iter()
        .all(|child| child.level == period.level + 1 && validate_period_bounds(child, levels))
}

fn siblings_continuous(periods: &[SudarshanaPeriod]) -> bool {
    periods
        .windows(2)
        .all(|pair| approx_eq(pair[0].end.to_jd(), pair[1].start.to_jd()))
}

fn children_cover_parent(period: &SudarshanaPeriod) -> bool {
    if period.children.is_empty() {
        return true;
    }
    let first = &period.children[0];
    let last = &period.children[period.children.len() - 1];
    if !approx_eq(first.start.to_jd(), period.start.to_jd()) {
        return false;
    }
    if !approx_eq(last.end.to_jd(), period.end.to_jd()) {
        return false;
    }
    if !siblings_continuous(&period.children) {
        return false;
    }
    period.children.iter().all(children_cover_parent)
}

fn compute_checks(
    roots: &[SudarshanaPeriod],
    levels: u8,
    nominal_root_days: f64,
) -> SudarshanaDashaChecks {
    let root_total_days: f64 = roots.iter().map(SudarshanaPeriod::duration_days).sum();
    let continuous = siblings_continuous(roots);
    let children_sum_ok = roots.iter().all(children_cover_parent);
    let bounds_valid = !roots.is_empty()
        && roots
            .iter()
            .all(|root| root.level == 1 && validate_period_bounds(root, levels));
    let root_span_ok = approx_eq(root_total_days, nominal_root_days);
    let valid = continuous && children_sum_ok && bounds_valid && root_span_ok;
    SudarshanaDashaChecks {
        period_count: count_periods(roots),
        root_count: roots.len(),
        levels,
        continuous,
        children_sum_ok,
        bounds_valid,
        root_span_ok,
        root_total_days,
        nominal_root_days,
        valid,
    }
}

fn sudarshana_dasha_from_parts(
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    occupancy: &[u8; 12],
    anchor_instant: JulianDate<Utc>,
    options: &SudarshanaDashaOptions,
    calendar: Option<&dyn YearArithmetic>,
) -> Result<SudarshanaDasha, Error> {
    validate_levels(options.levels)?;
    validate_cycles(options.cycles)?;
    let resolved = ResolvedYear::resolve(options.year_length, anchor_instant, calendar)?;
    let reference_signs = [lagna_sign, moon_sign, sun_sign];
    let effective_wheel = select_effective_wheel(options.anchor, reference_signs, occupancy);
    let total_roots = usize::from(options.cycles) * usize::from(SUDARSHANA_CYCLE_YEARS);
    let mut roots = Vec::with_capacity(total_roots);
    for cycle in 0..usize::from(options.cycles) {
        let cycle_start_offset = (cycle as f64) * f64::from(SUDARSHANA_CYCLE_YEARS);
        let cycle_end_offset = cycle_start_offset + f64::from(SUDARSHANA_CYCLE_YEARS);
        let cycle_start = resolved.scale.instant_at(cycle_start_offset)?;
        let cycle_end = resolved.scale.instant_at(cycle_end_offset)?;
        let cycle_days = cycle_end.to_jd() - cycle_start.to_jd();
        let mut previous_end = cycle_start;
        for house_index in 0..usize::from(SUDARSHANA_CYCLE_YEARS) {
            let house =
                HouseNumber::new(u8::try_from(house_index).expect("house index fits in u8") + 1)
                    .expect("house is in 1..=12");
            let start = previous_end;
            let end = if house_index + 1 == usize::from(SUDARSHANA_CYCLE_YEARS) {
                cycle_end
            } else {
                resolved
                    .scale
                    .instant_at(cycle_start_offset + (house_index + 1) as f64)?
            };
            let start_jd = start.to_jd();
            let end_jd = end.to_jd();
            let fraction = (end_jd - start_jd) / cycle_days;
            let children = if options.levels >= 2 {
                build_subperiods(
                    house,
                    start_jd,
                    end_jd,
                    2,
                    options.levels,
                    reference_signs,
                    effective_wheel,
                )?
            } else {
                Vec::new()
            };
            roots.push(SudarshanaPeriod {
                house,
                level: 1,
                start,
                end,
                fraction,
                signs: signs_for_house(lagna_sign, moon_sign, sun_sign, house),
                wheel: effective_wheel,
                children,
            });
            previous_end = end;
        }
    }
    let nominal_root_days = resolved.scale.span_days(
        0.0,
        f64::from(options.cycles) * f64::from(SUDARSHANA_CYCLE_YEARS),
    )?;
    let year_days =
        nominal_root_days / (f64::from(options.cycles) * f64::from(SUDARSHANA_CYCLE_YEARS));
    let checks = compute_checks(&roots, options.levels, nominal_root_days);
    Ok(SudarshanaDasha {
        lagna_sign,
        moon_sign,
        sun_sign,
        anchor: options.anchor,
        effective_wheel,
        options: *options,
        year_length: options.year_length,
        year_days,
        anchor_instant,
        levels: options.levels,
        roots,
        checks,
    })
}

/// Строит Сударшана-дашу из явных знаков Лагны/Луны/Солнца и момента
/// (чистое ядро без астрономии).
///
/// Для `StrongestOfThree` занятость знаков неизвестна, поэтому выбирается
/// Лагна (см. модуль).
///
/// # Ошибки
///
/// * [`Error::Input`] с полем `sudarshana.levels` — уровни вне `1..=3`.
/// * [`Error::Input`] с полем `sudarshana.cycles` — `cycles == 0`.
/// * [`Error::Input`] с полем `year_length` — неподдерживаемая модель года.
pub fn sudarshana_dasha_from_signs(
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    birth: JulianDate<Utc>,
    options: &SudarshanaDashaOptions,
) -> Result<SudarshanaDasha, Error> {
    sudarshana_dasha_from_parts(
        lagna_sign, moon_sign, sun_sign, &[0; 12], birth, options, None,
    )
}

/// Строит Сударшана-дашу из явных знаков с календарём переменной длины
/// года (`vedic.md` §7.2, §8.6).
///
/// # Ошибки
///
/// См. [`sudarshana_dasha_from_signs`]; плюс [`Error::Input`] с полем
/// `dasha.year_calendar` при несовпадении модели/якоря календаря.
pub fn sudarshana_dasha_from_signs_with_calendar(
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    birth: JulianDate<Utc>,
    options: &SudarshanaDashaOptions,
    calendar: &dyn YearArithmetic,
) -> Result<SudarshanaDasha, Error> {
    sudarshana_dasha_from_parts(
        lagna_sign,
        moon_sign,
        sun_sign,
        &[0; 12],
        birth,
        options,
        Some(calendar),
    )
}

/// Строит Сударшана-дашу по сидерической D-1 карте (`vedic.md` §7.2).
///
/// # Ошибки
///
/// * [`Error::Input`] с полем `moon` — в карте нет Луны.
/// * [`Error::Input`] с полем `sun` — в карте нет Солнца.
/// * Остальные ошибки — см. [`sudarshana_dasha_from_signs`].
pub fn sudarshana_dasha_with_options(
    chart: &VedicChart,
    options: &SudarshanaDashaOptions,
) -> Result<SudarshanaDasha, Error> {
    sudarshana_dasha_with_calendar_inner(chart, options, None)
}

/// Строит Сударшана-дашу с календарём переменной длины года
/// (`vedic.md` §7.2, §8.6).
///
/// # Ошибки
///
/// См. [`sudarshana_dasha_with_options`]; плюс [`Error::Input`] с полем
/// `dasha.year_calendar` при несовпадении модели/якоря календаря.
pub fn sudarshana_dasha_with_calendar(
    chart: &VedicChart,
    options: &SudarshanaDashaOptions,
    calendar: &dyn YearArithmetic,
) -> Result<SudarshanaDasha, Error> {
    sudarshana_dasha_with_calendar_inner(chart, options, Some(calendar))
}

fn sudarshana_dasha_with_calendar_inner(
    chart: &VedicChart,
    options: &SudarshanaDashaOptions,
    calendar: Option<&dyn YearArithmetic>,
) -> Result<SudarshanaDasha, Error> {
    let moon = chart
        .point(ChartPoint::Body(Body::Moon))
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "moon",
            message: "Moon position is required for Sudarshana dasha",
        }))?;
    let sun = chart
        .point(ChartPoint::Body(Body::Sun))
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "sun",
            message: "Sun position is required for Sudarshana dasha",
        }))?;
    let mut occupancy = [0_u8; 12];
    for point in chart.points() {
        if point.graha().is_some() {
            let slot = &mut occupancy[usize::from(sign_index(point.sign()))];
            *slot = slot.saturating_add(1);
        }
    }
    sudarshana_dasha_from_parts(
        chart.lagna_sign(),
        moon.sign(),
        sun.sign(),
        &occupancy,
        chart.moment().utc(),
        options,
        calendar,
    )
}

/// Строит Сударшана-дашу по карте с опциями по умолчанию (365.25 суток,
/// 3 уровня, 1 цикл, `AllThree`).
///
/// # Ошибки
///
/// См. [`sudarshana_dasha_with_options`].
pub fn sudarshana_dasha(chart: &VedicChart) -> Result<SudarshanaDasha, Error> {
    sudarshana_dasha_with_options(chart, &SudarshanaDashaOptions::default())
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SudarshanaDashaOptionsRaw {
    year_length: YearLength,
    levels: u8,
    cycles: u8,
    anchor: SudarshanaAnchor,
}

#[cfg(feature = "serde")]
impl From<SudarshanaDashaOptions> for SudarshanaDashaOptionsRaw {
    fn from(options: SudarshanaDashaOptions) -> Self {
        Self {
            year_length: options.year_length,
            levels: options.levels,
            cycles: options.cycles,
            anchor: options.anchor,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SudarshanaDashaOptionsRaw> for SudarshanaDashaOptions {
    type Error = Error;

    fn try_from(raw: SudarshanaDashaOptionsRaw) -> Result<Self, Self::Error> {
        validate_levels(raw.levels)?;
        validate_cycles(raw.cycles)?;
        Ok(SudarshanaDashaOptions {
            year_length: raw.year_length,
            levels: raw.levels,
            cycles: raw.cycles,
            anchor: raw.anchor,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SudarshanaPeriodRaw {
    house: HouseNumber,
    level: u8,
    start: JulianDate<Utc>,
    end: JulianDate<Utc>,
    fraction: f64,
    signs: [Sign; 3],
    wheel: Option<SudarshanaWheel>,
    children: Vec<SudarshanaPeriod>,
}

#[cfg(feature = "serde")]
fn invalid_sudarshana(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
impl From<SudarshanaPeriod> for SudarshanaPeriodRaw {
    fn from(period: SudarshanaPeriod) -> Self {
        Self {
            house: period.house,
            level: period.level,
            start: period.start,
            end: period.end,
            fraction: period.fraction,
            signs: period.signs,
            wheel: period.wheel,
            children: period.children,
        }
    }
}

#[cfg(feature = "serde")]
fn validate_serde_period(period: &SudarshanaPeriod) -> Result<(), Error> {
    if !validate_period_bounds(period, MAX_SUDARSHANA_LEVELS) {
        return Err(invalid_sudarshana(
            "sudarshana_period",
            "period bounds, level or fraction are invalid",
        ));
    }
    for child in &period.children {
        if child.level != period.level + 1 {
            return Err(invalid_sudarshana(
                "sudarshana_period.children",
                "child level must follow parent level",
            ));
        }
    }
    if !children_cover_parent(period) {
        return Err(invalid_sudarshana(
            "sudarshana_period.children",
            "children do not cover parent period continuously",
        ));
    }
    Ok(())
}

#[cfg(feature = "serde")]
impl TryFrom<SudarshanaPeriodRaw> for SudarshanaPeriod {
    type Error = Error;

    fn try_from(raw: SudarshanaPeriodRaw) -> Result<Self, Self::Error> {
        let period = SudarshanaPeriod {
            house: raw.house,
            level: raw.level,
            start: raw.start,
            end: raw.end,
            fraction: raw.fraction,
            signs: raw.signs,
            wheel: raw.wheel,
            children: raw.children,
        };
        validate_serde_period(&period)?;
        Ok(period)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SudarshanaDashaChecksRaw {
    period_count: usize,
    root_count: usize,
    levels: u8,
    continuous: bool,
    children_sum_ok: bool,
    bounds_valid: bool,
    root_span_ok: bool,
    root_total_days: f64,
    nominal_root_days: f64,
    valid: bool,
}

#[cfg(feature = "serde")]
impl From<SudarshanaDashaChecks> for SudarshanaDashaChecksRaw {
    fn from(checks: SudarshanaDashaChecks) -> Self {
        Self {
            period_count: checks.period_count,
            root_count: checks.root_count,
            levels: checks.levels,
            continuous: checks.continuous,
            children_sum_ok: checks.children_sum_ok,
            bounds_valid: checks.bounds_valid,
            root_span_ok: checks.root_span_ok,
            root_total_days: checks.root_total_days,
            nominal_root_days: checks.nominal_root_days,
            valid: checks.valid,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SudarshanaDashaChecksRaw> for SudarshanaDashaChecks {
    type Error = Error;

    fn try_from(raw: SudarshanaDashaChecksRaw) -> Result<Self, Self::Error> {
        if raw.levels == 0 || raw.levels > MAX_SUDARSHANA_LEVELS {
            return Err(invalid_sudarshana(
                "sudarshana_checks",
                "levels must be in 1..=3",
            ));
        }
        if raw.period_count == 0 || raw.root_count == 0 || raw.root_count > raw.period_count {
            return Err(invalid_sudarshana(
                "sudarshana_checks",
                "period counts are invalid",
            ));
        }
        if !raw.root_total_days.is_finite()
            || raw.root_total_days <= 0.0
            || !raw.nominal_root_days.is_finite()
            || raw.nominal_root_days <= 0.0
        {
            return Err(invalid_sudarshana(
                "sudarshana_checks",
                "day totals are invalid",
            ));
        }
        if !raw.continuous
            || !raw.children_sum_ok
            || !raw.bounds_valid
            || !raw.root_span_ok
            || !raw.valid
        {
            return Err(invalid_sudarshana(
                "sudarshana_checks",
                "checks must describe a valid tree",
            ));
        }
        if raw.root_total_days > raw.nominal_root_days + DAYS_TOLERANCE {
            return Err(invalid_sudarshana(
                "sudarshana_checks",
                "root total exceeds nominal duration",
            ));
        }
        Ok(SudarshanaDashaChecks {
            period_count: raw.period_count,
            root_count: raw.root_count,
            levels: raw.levels,
            continuous: raw.continuous,
            children_sum_ok: raw.children_sum_ok,
            bounds_valid: raw.bounds_valid,
            root_span_ok: raw.root_span_ok,
            root_total_days: raw.root_total_days,
            nominal_root_days: raw.nominal_root_days,
            valid: raw.valid,
        })
    }
}

#[cfg(feature = "serde")]
const SUDARSHANA_DASHA_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SudarshanaDashaRaw {
    schema_version: u32,
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    anchor: SudarshanaAnchor,
    effective_wheel: Option<SudarshanaWheel>,
    options: SudarshanaDashaOptions,
    year_length: YearLength,
    year_days: f64,
    anchor_instant: JulianDate<Utc>,
    levels: u8,
    roots: Vec<SudarshanaPeriod>,
    checks: SudarshanaDashaChecks,
}

#[cfg(feature = "serde")]
impl From<SudarshanaDasha> for SudarshanaDashaRaw {
    fn from(tree: SudarshanaDasha) -> Self {
        Self {
            schema_version: SUDARSHANA_DASHA_SCHEMA_VERSION,
            lagna_sign: tree.lagna_sign,
            moon_sign: tree.moon_sign,
            sun_sign: tree.sun_sign,
            anchor: tree.anchor,
            effective_wheel: tree.effective_wheel,
            options: tree.options,
            year_length: tree.year_length,
            year_days: tree.year_days,
            anchor_instant: tree.anchor_instant,
            levels: tree.levels,
            roots: tree.roots,
            checks: tree.checks,
        }
    }
}

#[cfg(feature = "serde")]
fn validate_serde_signs(
    period: &SudarshanaPeriod,
    reference_signs: [Sign; 3],
    effective_wheel: Option<SudarshanaWheel>,
    max_levels: u8,
) -> Result<(), Error> {
    if period.signs
        != signs_for_house(
            reference_signs[0],
            reference_signs[1],
            reference_signs[2],
            period.house,
        )
    {
        return Err(invalid_sudarshana(
            "sudarshana_dasha.periods",
            "period signs do not match house and reference signs",
        ));
    }
    if period.wheel != effective_wheel {
        return Err(invalid_sudarshana(
            "sudarshana_dasha.periods",
            "period wheel does not match tree effective wheel",
        ));
    }
    if period.level < max_levels {
        if period.children.len() != 12 {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.periods",
                "non-terminal period must have 12 children",
            ));
        }
        let parent_house = period.house.get() - 1;
        for (step, child) in period.children.iter().enumerate() {
            let expected_house = u8::try_from((usize::from(parent_house) + step) % 12)
                .expect("house index fits in u8")
                + 1;
            if child.house.get() != expected_house {
                return Err(invalid_sudarshana(
                    "sudarshana_dasha.periods",
                    "child houses do not follow zodiacal order from parent house",
                ));
            }
            validate_serde_signs(child, reference_signs, effective_wheel, max_levels)?;
        }
    } else if !period.children.is_empty() {
        return Err(invalid_sudarshana(
            "sudarshana_dasha.periods",
            "terminal period must not have children",
        ));
    }
    Ok(())
}

#[cfg(feature = "serde")]
impl TryFrom<SudarshanaDashaRaw> for SudarshanaDasha {
    type Error = Error;

    fn try_from(raw: SudarshanaDashaRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != SUDARSHANA_DASHA_SCHEMA_VERSION {
            return Err(invalid_sudarshana(
                "sudarshana_dasha",
                "unsupported schema_version",
            ));
        }
        validate_levels(raw.levels)?;
        validate_cycles(raw.options.cycles)?;
        if raw.options.levels != raw.levels {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.options",
                "options levels do not match tree levels",
            ));
        }
        if raw.options.year_length != raw.year_length {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.options",
                "options year length does not match tree year length",
            ));
        }
        if raw.options.anchor != raw.anchor {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.options",
                "options anchor does not match tree anchor",
            ));
        }
        let is_fixed = matches!(raw.year_length, YearLength::FixedDays(_));
        if is_fixed {
            let expected_year_days = raw.year_length.days()?;
            if !raw.year_days.is_finite() || !approx_eq(raw.year_days, expected_year_days) {
                return Err(invalid_sudarshana(
                    "sudarshana_dasha.year_days",
                    "year_days does not match year_length",
                ));
            }
        } else if !raw.year_days.is_finite() || raw.year_days <= 0.0 {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.year_days",
                "average year_days must be finite and positive",
            ));
        }
        if !matches!(
            (raw.anchor, raw.effective_wheel),
            (SudarshanaAnchor::AllThree, None)
                | (SudarshanaAnchor::Lagna, Some(SudarshanaWheel::Lagna))
                | (SudarshanaAnchor::StrongestOfThree, Some(_))
        ) {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.effective_wheel",
                "effective wheel does not match anchor",
            ));
        }
        let expected_roots = usize::from(raw.options.cycles) * usize::from(SUDARSHANA_CYCLE_YEARS);
        if raw.roots.len() != expected_roots {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.roots",
                "root count does not match cycles",
            ));
        }
        let reference_signs = [raw.lagna_sign, raw.moon_sign, raw.sun_sign];
        let birth_jd = raw.anchor_instant.to_jd();
        for (index, root) in raw.roots.iter().enumerate() {
            if root.level != 1 {
                return Err(invalid_sudarshana(
                    "sudarshana_dasha.roots",
                    "root period must have level 1",
                ));
            }
            let expected_house =
                u8::try_from(index % usize::from(SUDARSHANA_CYCLE_YEARS)).expect("fits") + 1;
            if root.house.get() != expected_house {
                return Err(invalid_sudarshana(
                    "sudarshana_dasha.roots",
                    "root houses do not follow 1..=12 cycle",
                ));
            }
            validate_serde_signs(root, reference_signs, raw.effective_wheel, raw.levels)?;
            if root.level < raw.levels && root.children.len() != 12 {
                return Err(invalid_sudarshana(
                    "sudarshana_dasha.roots",
                    "non-terminal root must have 12 children",
                ));
            }
            if is_fixed {
                let expected_start = birth_jd + index as f64 * raw.year_days;
                let expected_end = birth_jd + (index + 1) as f64 * raw.year_days;
                if !approx_eq(root.start.to_jd(), expected_start)
                    || !approx_eq(root.end.to_jd(), expected_end)
                {
                    return Err(invalid_sudarshana(
                        "sudarshana_dasha.roots",
                        "root bounds do not match anchor and year length",
                    ));
                }
            }
        }
        if !is_fixed
            && (!approx_eq(raw.roots[0].start.to_jd(), birth_jd)
                || !siblings_continuous(&raw.roots))
        {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.roots",
                "variable year roots must start at anchor and be continuous",
            ));
        }
        let root_total_days: f64 = raw.roots.iter().map(SudarshanaPeriod::duration_days).sum();
        let nominal_root_days = if is_fixed {
            f64::from(raw.options.cycles) * f64::from(SUDARSHANA_CYCLE_YEARS) * raw.year_days
        } else {
            root_total_days
        };
        let computed = compute_checks(&raw.roots, raw.levels, nominal_root_days);
        if raw.checks != computed {
            return Err(invalid_sudarshana(
                "sudarshana_dasha.checks",
                "checks do not match tree contents",
            ));
        }
        Ok(SudarshanaDasha {
            lagna_sign: raw.lagna_sign,
            moon_sign: raw.moon_sign,
            sun_sign: raw.sun_sign,
            anchor: raw.anchor,
            effective_wheel: raw.effective_wheel,
            options: raw.options,
            year_length: raw.year_length,
            year_days: raw.year_days,
            anchor_instant: raw.anchor_instant,
            levels: raw.levels,
            roots: raw.roots,
            checks: raw.checks,
        })
    }
}

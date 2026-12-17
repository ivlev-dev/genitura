//! Гочара (транзиты, `docs/conventions/vedic.md` §9).
//!
//! Дома считаются целознаково от опорного знака (по умолчанию — натальная
//! Луна D-1; опционально Лагна или обе опоры). Транзитные позиции берутся из
//! сидерических D-1 знаков [`VedicChart`].
//!
//! # Таблицы и политики
//!
//! * Благоприятные дома и ведха-пары — таблица 9.1 Phaladeepika 26.2–8 /
//!   PVR Table 63.
//! * Узлы: по умолчанию [`NodeGocharaScheme::SaturnMarsLike`] (`3,6,11`;
//!   ведха `12,9,5`); доступны [`NodeGocharaScheme::SunLike`] (`3,6,10,11`;
//!   ведха `9,12,4,5`) и [`NodeGocharaScheme::None`] (узлы не участвуют ни в
//!   транзитах, ни в ведхе).
//! * Исключения ведхи (Sun↔Saturn, Moon↔Mercury) включены по умолчанию.
//!   Ведха блокирует благоприятный результат, а не инвертирует его.
//! * Випарита-ведха (нейтрализация неблагоприятного дома планетой в
//!   парном благоприятном) по умолчанию выключена (§9.2).
//! * `vedha_reference`: по умолчанию ведха считается от той же опоры, что и
//!   дома (натальная Луна при `reference = Moon`). Вариант
//!   [`VedhaReference::TransitingPlanetSign`] — детерминированное прочтение
//!   спорного Muhurta Chintamani 4.5: партнёрская позиция другой планеты
//!   отсчитывается от знака транзитной планеты `P`.
//! * Бинду BAV/SAV подставляются только при вызове
//!   [`gochara_with_ashtakavarga`]; в простой [`gochara`] они `None`.

use genitura_core::{Error, HouseNumber, InputError, Sign};

use crate::ashtakavarga::Ashtakavarga;
use crate::chart::VedicChart;
use crate::drishti::Graha;
use crate::sign_index;

const SUN_FAV: [u8; 4] = [3, 6, 10, 11];
const SUN_VEDHA: [u8; 4] = [9, 12, 4, 5];
const MOON_FAV: [u8; 6] = [1, 3, 6, 7, 10, 11];
const MOON_VEDHA: [u8; 6] = [5, 9, 12, 2, 4, 8];
const MARS_FAV: [u8; 3] = [3, 6, 11];
const MARS_VEDHA: [u8; 3] = [12, 9, 5];
const MERCURY_FAV: [u8; 6] = [2, 4, 6, 8, 10, 11];
const MERCURY_VEDHA: [u8; 6] = [5, 3, 9, 1, 8, 12];
const JUPITER_FAV: [u8; 5] = [2, 5, 7, 9, 11];
const JUPITER_VEDHA: [u8; 5] = [12, 4, 3, 10, 8];
const VENUS_FAV: [u8; 9] = [1, 2, 3, 4, 5, 8, 9, 11, 12];
const VENUS_VEDHA: [u8; 9] = [8, 7, 1, 10, 9, 5, 11, 6, 3];
const SATURN_FAV: [u8; 3] = [3, 6, 11];
const SATURN_VEDHA: [u8; 3] = [12, 9, 5];
const NODE_SUN_LIKE_VEDHA: [u8; 4] = [9, 12, 4, 5];

/// Опорная точка для домов гочары (`vedic.md` §9.1).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GocharaReference {
    /// Натальная Луна (D-1) — классический default.
    #[default]
    Moon,
    /// Лагна.
    Lagna,
    /// Обе опоры: в результате сохраняются дома от Луны и от Лагны, а
    /// `favourable` требует благоприятности по обеим опорам.
    Both,
}

impl GocharaReference {
    /// Включает ли опора натальную Луну.
    #[must_use]
    pub fn includes_moon(self) -> bool {
        matches!(self, Self::Moon | Self::Both)
    }

    /// Включает ли опора Лагну.
    #[must_use]
    pub fn includes_lagna(self) -> bool {
        matches!(self, Self::Lagna | Self::Both)
    }
}

/// Схема транзитов Раху/Кету (`vedic.md` §9.1).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeGocharaScheme {
    /// `3, 6, 11`; ведха `12, 9, 5` (default, современная таблица).
    #[default]
    SaturnMarsLike,
    /// `3, 6, 10, 11`; ведха `9, 12, 4, 5` (Phaladeepika 26.2: «как Солнце»).
    SunLike,
    /// Узлы не считаются в гочаре и ведхе.
    None,
}

/// Опорный знак для расчёта ведхи (`vedic.md` §9.2).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VedhaReference {
    /// От той же опоры, что и дома (по умолчанию натальная Луна; §9.2).
    #[default]
    NatalMoon,
    /// От знака транзитной планеты `P` (непроверенный поздний вариант
    /// Muhurta Chintamani 4.5; реализовано детерминированное прочтение).
    TransitingPlanetSign,
}

/// Опции гочары (`vedic.md` §9.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct GocharaOptions {
    reference: GocharaReference,
    node_scheme: NodeGocharaScheme,
    vedha: bool,
    exceptions: bool,
    include_viparita_vedha: bool,
    vedha_reference: VedhaReference,
}

impl Default for GocharaOptions {
    fn default() -> Self {
        Self {
            reference: GocharaReference::Moon,
            node_scheme: NodeGocharaScheme::SaturnMarsLike,
            vedha: true,
            exceptions: true,
            include_viparita_vedha: false,
            vedha_reference: VedhaReference::NatalMoon,
        }
    }
}

impl GocharaOptions {
    /// Опции по умолчанию: опора Луна, узлы `SaturnMarsLike`, ведха и
    /// исключения включены, випарита-ведха выключена, ведха от натальной
    /// Луны (выбранной опоры).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Опорная точка домов.
    #[must_use]
    pub fn reference(self) -> GocharaReference {
        self.reference
    }

    /// Заменяет опорную точку.
    #[must_use]
    pub fn with_reference(mut self, reference: GocharaReference) -> Self {
        self.reference = reference;
        self
    }

    /// Схема узлов.
    #[must_use]
    pub fn node_scheme(self) -> NodeGocharaScheme {
        self.node_scheme
    }

    /// Заменяет схему узлов.
    #[must_use]
    pub fn with_node_scheme(mut self, node_scheme: NodeGocharaScheme) -> Self {
        self.node_scheme = node_scheme;
        self
    }

    /// Включена ли прямая ведха.
    #[must_use]
    pub fn vedha(self) -> bool {
        self.vedha
    }

    /// Управляет прямой ведхой.
    #[must_use]
    pub fn with_vedha(mut self, vedha: bool) -> Self {
        self.vedha = vedha;
        self
    }

    /// Включены ли исключения Sun↔Saturn, Moon↔Mercury.
    #[must_use]
    pub fn exceptions(self) -> bool {
        self.exceptions
    }

    /// Управляет исключениями ведхи.
    #[must_use]
    pub fn with_exceptions(mut self, exceptions: bool) -> Self {
        self.exceptions = exceptions;
        self
    }

    /// Включена ли випарита-ведха.
    #[must_use]
    pub fn include_viparita_vedha(self) -> bool {
        self.include_viparita_vedha
    }

    /// Управляет випарита-ведхой.
    #[must_use]
    pub fn with_viparita_vedha(mut self, include: bool) -> Self {
        self.include_viparita_vedha = include;
        self
    }

    /// Опорный знак ведхи.
    #[must_use]
    pub fn vedha_reference(self) -> VedhaReference {
        self.vedha_reference
    }

    /// Заменяет опорный знак ведхи.
    #[must_use]
    pub fn with_vedha_reference(mut self, reference: VedhaReference) -> Self {
        self.vedha_reference = reference;
        self
    }
}

/// Причина прямой ведхи (блокировки благоприятного транзита).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VedhaCauseRaw", into = "VedhaCauseRaw")
)]
pub struct VedhaCause {
    by: Graha,
    transit_sign: Sign,
    house: HouseNumber,
    reference: GocharaReference,
}

impl VedhaCause {
    /// Планета, создающая ведху.
    #[must_use]
    pub fn by(&self) -> Graha {
        self.by
    }

    /// Сидерический знак блокирующей планеты.
    #[must_use]
    pub fn transit_sign(&self) -> Sign {
        self.transit_sign
    }

    /// Дом блокирующей планеты относительно опоры.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Опора, относительно которой посчитана ведха (`Moon` или `Lagna`).
    #[must_use]
    pub fn reference(&self) -> GocharaReference {
        self.reference
    }
}

/// Причина випарита-ведхи (нейтрализации неблагоприятного транзита).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ViparitaCauseRaw", into = "ViparitaCauseRaw")
)]
pub struct ViparitaCause {
    by: Graha,
    transit_sign: Sign,
    house: HouseNumber,
    target_house: HouseNumber,
    reference: GocharaReference,
}

impl ViparitaCause {
    /// Планета, нейтрализующая негатив (в парном благоприятном доме).
    #[must_use]
    pub fn by(&self) -> Graha {
        self.by
    }

    /// Знак нейтрализующей планеты.
    #[must_use]
    pub fn transit_sign(&self) -> Sign {
        self.transit_sign
    }

    /// Благоприятный дом, занятый нейтрализующей планетой.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Неблагоприятный дом транзитной планеты, который нейтрализуется.
    #[must_use]
    pub fn target_house(&self) -> HouseNumber {
        self.target_house
    }

    /// Опора расчёта.
    #[must_use]
    pub fn reference(&self) -> GocharaReference {
        self.reference
    }
}

/// Транзит одной грахи.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "GocharaEntryRaw", into = "GocharaEntryRaw")
)]
pub struct GocharaEntry {
    graha: Graha,
    transit_sign: Sign,
    house_from_moon: HouseNumber,
    house_from_lagna: Option<HouseNumber>,
    in_favourable_house: bool,
    favourable: bool,
    vedha: Vec<VedhaCause>,
    viparita: Option<ViparitaCause>,
    bindus: Option<u8>,
    sav_bindus: Option<u16>,
}

impl GocharaEntry {
    /// Транзитная граха.
    #[must_use]
    pub fn graha(&self) -> Graha {
        self.graha
    }

    /// Сидерический знак D-1 транзитной грахи.
    #[must_use]
    pub fn transit_sign(&self) -> Sign {
        self.transit_sign
    }

    /// Дом от натальной Луны (`1..=12`).
    #[must_use]
    pub fn house_from_moon(&self) -> HouseNumber {
        self.house_from_moon
    }

    /// Дом от натальной Лагны, если опора включает Лагну.
    #[must_use]
    pub fn house_from_lagna(&self) -> Option<HouseNumber> {
        self.house_from_lagna
    }

    /// Попадает ли транзит в благоприятный дом по таблице (до ведхи).
    #[must_use]
    pub fn in_favourable_house(&self) -> bool {
        self.in_favourable_house
    }

    /// Итоговая благоприятность (с учётом ведхи/випарита-ведхи).
    #[must_use]
    pub fn favourable(&self) -> bool {
        self.favourable
    }

    /// Синоним [`Self::favourable`].
    #[must_use]
    pub fn is_favourable(&self) -> bool {
        self.favourable
    }

    /// Причины прямой ведхи (пусто, если не блокируется).
    #[must_use]
    pub fn vedha(&self) -> &[VedhaCause] {
        &self.vedha
    }

    /// Есть ли прямая ведха.
    #[must_use]
    pub fn is_vedha(&self) -> bool {
        !self.vedha.is_empty()
    }

    /// Планеты, создающие ведху (в порядке обнаружения).
    #[must_use]
    pub fn vedha_planets(&self) -> Vec<Graha> {
        self.vedha.iter().map(|cause| cause.by).collect()
    }

    /// Випарита-ведха, если сработала.
    #[must_use]
    pub fn viparita_vedha(&self) -> Option<&ViparitaCause> {
        self.viparita.as_ref()
    }

    /// Синоним [`Self::viparita_vedha`] (термин «пративедха»).
    #[must_use]
    pub fn prativedha(&self) -> Option<&ViparitaCause> {
        self.viparita.as_ref()
    }

    /// Синоним [`Self::is_viparita`].
    #[must_use]
    pub fn is_prativedha(&self) -> bool {
        self.is_viparita()
    }

    /// Есть ли випарита-ведха.
    #[must_use]
    pub fn is_viparita(&self) -> bool {
        self.viparita.is_some()
    }

    /// Синоним [`Self::is_viparita`].
    #[must_use]
    pub fn viparita(&self) -> bool {
        self.is_viparita()
    }

    /// Бинду BAV транзитной планеты в знаке транзита (если передана
    /// Аштакаварга и это 7 планет).
    #[must_use]
    pub fn bindus(&self) -> Option<u8> {
        self.bindus
    }

    /// Бинду SAV знака транзита (если передана Аштакаварга).
    #[must_use]
    pub fn sav_bindus(&self) -> Option<u16> {
        self.sav_bindus
    }
}

/// Результат гочары.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "GocharaResultRaw", into = "GocharaResultRaw")
)]
pub struct GocharaResult {
    options: GocharaOptions,
    natal_moon_sign: Sign,
    natal_lagna_sign: Sign,
    transits: Vec<GocharaEntry>,
}

impl GocharaResult {
    /// Использованные опции.
    #[must_use]
    pub fn options(&self) -> GocharaOptions {
        self.options
    }

    /// Знак натальной Луны, использованный как опора.
    #[must_use]
    pub fn natal_moon_sign(&self) -> Sign {
        self.natal_moon_sign
    }

    /// Знак натальной Лагны.
    #[must_use]
    pub fn natal_lagna_sign(&self) -> Sign {
        self.natal_lagna_sign
    }

    /// Транзиты в порядке [`Graha::ALL`] (узлы исключены при
    /// [`NodeGocharaScheme::None`]).
    #[must_use]
    pub fn transits(&self) -> &[GocharaEntry] {
        &self.transits
    }

    /// Итератор по транзитам.
    pub fn iter(&self) -> impl Iterator<Item = &GocharaEntry> {
        self.transits.iter()
    }

    /// Транзит указанной грахи, если она участвовала в расчёте.
    #[must_use]
    pub fn get(&self, graha: Graha) -> Option<&GocharaEntry> {
        self.transits.iter().find(|entry| entry.graha == graha)
    }
}

fn graha_index(graha: Graha) -> usize {
    match graha {
        Graha::Sun => 0,
        Graha::Moon => 1,
        Graha::Mercury => 2,
        Graha::Venus => 3,
        Graha::Mars => 4,
        Graha::Jupiter => 5,
        Graha::Saturn => 6,
        Graha::Rahu => 7,
        Graha::Ketu => 8,
    }
}

fn house_from_signs(reference: Sign, sign: Sign) -> HouseNumber {
    let ref_idx = sign_index(reference);
    let idx = sign_index(sign);
    let offset = (idx + 12 - ref_idx) % 12;
    HouseNumber::new(offset + 1).expect("whole-sign house is in 1..=12")
}

fn table_for(
    graha: Graha,
    node_scheme: NodeGocharaScheme,
) -> Option<(&'static [u8], &'static [u8])> {
    match graha {
        Graha::Sun => Some((&SUN_FAV, &SUN_VEDHA)),
        Graha::Moon => Some((&MOON_FAV, &MOON_VEDHA)),
        Graha::Mars => Some((&MARS_FAV, &MARS_VEDHA)),
        Graha::Mercury => Some((&MERCURY_FAV, &MERCURY_VEDHA)),
        Graha::Jupiter => Some((&JUPITER_FAV, &JUPITER_VEDHA)),
        Graha::Venus => Some((&VENUS_FAV, &VENUS_VEDHA)),
        Graha::Saturn => Some((&SATURN_FAV, &SATURN_VEDHA)),
        Graha::Rahu | Graha::Ketu => match node_scheme {
            NodeGocharaScheme::SaturnMarsLike => Some((&SATURN_FAV, &SATURN_VEDHA)),
            NodeGocharaScheme::SunLike => Some((&SUN_FAV, &NODE_SUN_LIKE_VEDHA)),
            NodeGocharaScheme::None => None,
        },
    }
}

fn is_vedha_exception(planet: Graha, blocker: Graha) -> bool {
    matches!(
        (planet, blocker),
        (Graha::Sun, Graha::Saturn)
            | (Graha::Saturn, Graha::Sun)
            | (Graha::Moon, Graha::Mercury)
            | (Graha::Mercury, Graha::Moon)
    )
}

struct ReferenceEvaluation {
    raw_favourable: bool,
    favourable: bool,
    vedha: Vec<VedhaCause>,
    viparita: Option<ViparitaCause>,
}

#[allow(clippy::too_many_arguments)]
fn evaluate_reference(
    planet: Graha,
    reference_sign: Sign,
    reference_label: GocharaReference,
    transit_sign: Sign,
    transit_signs: &[Option<Sign>; 9],
    active: &[Graha],
    favourites: &[u8],
    vedha_partners: &[u8],
    options: GocharaOptions,
) -> ReferenceEvaluation {
    let house = house_from_signs(reference_sign, transit_sign);
    let house_number = house.get();
    let raw_favourable = favourites.contains(&house_number);
    let mut vedha = Vec::new();
    let mut viparita = None;

    let other_house_sign = match options.vedha_reference {
        VedhaReference::NatalMoon => reference_sign,
        VedhaReference::TransitingPlanetSign => transit_sign,
    };

    if raw_favourable {
        if let Some(position) = favourites.iter().position(|value| *value == house_number) {
            let partner = vedha_partners[position];
            if options.vedha {
                for &other in active {
                    if other == planet {
                        continue;
                    }
                    if options.exceptions && is_vedha_exception(planet, other) {
                        continue;
                    }
                    let Some(other_sign) = transit_signs[graha_index(other)] else {
                        continue;
                    };
                    let other_house = house_from_signs(other_house_sign, other_sign);
                    if other_house.get() == partner {
                        vedha.push(VedhaCause {
                            by: other,
                            transit_sign: other_sign,
                            house: other_house,
                            reference: reference_label,
                        });
                    }
                }
            }
        }
    } else if options.include_viparita_vedha {
        if let Some(position) = vedha_partners
            .iter()
            .position(|value| *value == house_number)
        {
            let partner_good = favourites[position];
            for &other in active {
                if other == planet {
                    continue;
                }
                if options.exceptions && is_vedha_exception(planet, other) {
                    continue;
                }
                let Some(other_sign) = transit_signs[graha_index(other)] else {
                    continue;
                };
                let other_house = house_from_signs(other_house_sign, other_sign);
                if other_house.get() == partner_good {
                    viparita = Some(ViparitaCause {
                        by: other,
                        transit_sign: other_sign,
                        house: other_house,
                        target_house: house,
                        reference: reference_label,
                    });
                    break;
                }
            }
        }
    }

    let favourable = if raw_favourable {
        vedha.is_empty()
    } else {
        viparita.is_some()
    };

    ReferenceEvaluation {
        raw_favourable,
        favourable,
        vedha,
        viparita,
    }
}

fn compute_gochara(
    transit: &VedicChart,
    natal: &VedicChart,
    options: &GocharaOptions,
    ashtakavarga: Option<&Ashtakavarga>,
) -> Result<GocharaResult, Error> {
    let natal_moon_sign =
        natal
            .moon()
            .map(|point| point.sign())
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "gochara.natal",
                message: "natal Moon is required for gochara",
            }))?;
    let natal_lagna_sign = natal.lagna_sign();

    let mut active: Vec<Graha> = Graha::ALL[..7].to_vec();
    if options.node_scheme != NodeGocharaScheme::None {
        for node in [Graha::Rahu, Graha::Ketu] {
            if transit.graha_sign(node).is_some() {
                active.push(node);
            }
        }
    }

    let mut transit_signs = [None; 9];
    for &graha in &active {
        let sign = transit
            .graha_sign(graha)
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "gochara.transit",
                message: "missing required transiting graha sign",
            }))?;
        transit_signs[graha_index(graha)] = Some(sign);
    }

    let mut entries = Vec::with_capacity(active.len());
    for &planet in &active {
        let transit_sign =
            transit_signs[graha_index(planet)].expect("active graha sign was resolved");
        let (favourites, vedha_partners) =
            table_for(planet, options.node_scheme).expect("active graha has a table");

        let mut evaluations = Vec::with_capacity(2);
        if options.reference.includes_moon() {
            evaluations.push(evaluate_reference(
                planet,
                natal_moon_sign,
                GocharaReference::Moon,
                transit_sign,
                &transit_signs,
                &active,
                favourites,
                vedha_partners,
                *options,
            ));
        }
        if options.reference.includes_lagna() {
            evaluations.push(evaluate_reference(
                planet,
                natal_lagna_sign,
                GocharaReference::Lagna,
                transit_sign,
                &transit_signs,
                &active,
                favourites,
                vedha_partners,
                *options,
            ));
        }

        let in_favourable_house = evaluations.iter().all(|item| item.raw_favourable);
        let favourable = evaluations.iter().all(|item| item.favourable);
        let mut vedha = Vec::new();
        for evaluation in &evaluations {
            vedha.extend(evaluation.vedha.iter().copied());
        }
        let viparita = evaluations.iter().find_map(|item| item.viparita);

        let (bindus, sav_bindus) = match ashtakavarga {
            Some(av) => match av.bav_for_graha(planet) {
                Some(bav) => {
                    let idx = usize::from(sign_index(transit_sign));
                    (Some(bav[idx]), Some(av.sav()[idx]))
                }
                None => (None, Some(av.sav()[usize::from(sign_index(transit_sign))])),
            },
            None => (None, None),
        };

        let house_from_lagna = if options.reference.includes_lagna() {
            Some(house_from_signs(natal_lagna_sign, transit_sign))
        } else {
            None
        };

        entries.push(GocharaEntry {
            graha: planet,
            transit_sign,
            house_from_moon: house_from_signs(natal_moon_sign, transit_sign),
            house_from_lagna,
            in_favourable_house,
            favourable,
            vedha,
            viparita,
            bindus,
            sav_bindus,
        });
    }

    Ok(GocharaResult {
        options: *options,
        natal_moon_sign,
        natal_lagna_sign,
        transits: entries,
    })
}

/// Рассчитывает гочару по сидерическим D-1 картам транзита и натальной
/// карты (`vedic.md` §9).
///
/// Транзитная карта задаёт сидерические знаки грах; натальная — знак Луны
/// (и Лагну при соответствующей опоре). Дома дробных систем не
/// используются.
///
/// # Ошибки
///
/// * [`Error::Input`] с `field = "gochara.natal"` — в натальной карте нет
///   Луны.
/// * [`Error::Input`] с `field = "gochara.transit"` — в транзитной карте нет
///   одной из 7 планет. Узлы участвуют, если схема узлов не `None` и они
///   присутствуют в транзитной карте.
pub fn gochara(
    transit: &VedicChart,
    natal: &VedicChart,
    options: &GocharaOptions,
) -> Result<GocharaResult, Error> {
    compute_gochara(transit, natal, options, None)
}

/// Гочара с подстановкой бинду BAV/SAV из переданной Аштакаварги.
///
/// `ashtakavarga` обычно строится по натальной карте. Для узлов `bindus`
/// остаётся `None`; `sav_bindus` заполняется для всех грах.
///
/// # Ошибки
///
/// См. [`gochara`].
pub fn gochara_with_ashtakavarga(
    transit: &VedicChart,
    natal: &VedicChart,
    options: &GocharaOptions,
    ashtakavarga: &Ashtakavarga,
) -> Result<GocharaResult, Error> {
    compute_gochara(transit, natal, options, Some(ashtakavarga))
}

#[cfg(feature = "serde")]
const GOCHARA_RESULT_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
fn invalid_gochara(field: &'static str, message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue { field, message })
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VedhaCauseRaw {
    by: Graha,
    transit_sign: Sign,
    house: HouseNumber,
    reference: GocharaReference,
}

#[cfg(feature = "serde")]
impl From<VedhaCause> for VedhaCauseRaw {
    fn from(cause: VedhaCause) -> Self {
        Self {
            by: cause.by,
            transit_sign: cause.transit_sign,
            house: cause.house,
            reference: cause.reference,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<VedhaCauseRaw> for VedhaCause {
    type Error = Error;

    fn try_from(raw: VedhaCauseRaw) -> Result<Self, Self::Error> {
        if matches!(raw.reference, GocharaReference::Both) {
            return Err(invalid_gochara(
                "vedha_cause",
                "reference must be Moon or Lagna",
            ));
        }
        Ok(VedhaCause {
            by: raw.by,
            transit_sign: raw.transit_sign,
            house: raw.house,
            reference: raw.reference,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ViparitaCauseRaw {
    by: Graha,
    transit_sign: Sign,
    house: HouseNumber,
    target_house: HouseNumber,
    reference: GocharaReference,
}

#[cfg(feature = "serde")]
impl From<ViparitaCause> for ViparitaCauseRaw {
    fn from(cause: ViparitaCause) -> Self {
        Self {
            by: cause.by,
            transit_sign: cause.transit_sign,
            house: cause.house,
            target_house: cause.target_house,
            reference: cause.reference,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ViparitaCauseRaw> for ViparitaCause {
    type Error = Error;

    fn try_from(raw: ViparitaCauseRaw) -> Result<Self, Self::Error> {
        if matches!(raw.reference, GocharaReference::Both) {
            return Err(invalid_gochara(
                "viparita_cause",
                "reference must be Moon or Lagna",
            ));
        }
        Ok(ViparitaCause {
            by: raw.by,
            transit_sign: raw.transit_sign,
            house: raw.house,
            target_house: raw.target_house,
            reference: raw.reference,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct GocharaEntryRaw {
    graha: Graha,
    transit_sign: Sign,
    house_from_moon: HouseNumber,
    house_from_lagna: genitura_core::serde_helpers::RequiredOption<HouseNumber>,
    in_favourable_house: bool,
    favourable: bool,
    vedha: Vec<VedhaCause>,
    viparita: genitura_core::serde_helpers::RequiredOption<ViparitaCause>,
    bindus: genitura_core::serde_helpers::RequiredOption<u8>,
    sav_bindus: genitura_core::serde_helpers::RequiredOption<u16>,
}

#[cfg(feature = "serde")]
impl From<GocharaEntry> for GocharaEntryRaw {
    fn from(entry: GocharaEntry) -> Self {
        Self {
            graha: entry.graha,
            transit_sign: entry.transit_sign,
            house_from_moon: entry.house_from_moon,
            house_from_lagna: genitura_core::serde_helpers::RequiredOption(entry.house_from_lagna),
            in_favourable_house: entry.in_favourable_house,
            favourable: entry.favourable,
            vedha: entry.vedha,
            viparita: genitura_core::serde_helpers::RequiredOption(entry.viparita),
            bindus: genitura_core::serde_helpers::RequiredOption(entry.bindus),
            sav_bindus: genitura_core::serde_helpers::RequiredOption(entry.sav_bindus),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<GocharaEntryRaw> for GocharaEntry {
    type Error = Error;

    fn try_from(raw: GocharaEntryRaw) -> Result<Self, Self::Error> {
        let bindus = raw.bindus.0;
        let sav_bindus = raw.sav_bindus.0;
        if let Some(value) = bindus {
            if raw.graha.is_node() || value > 8 {
                return Err(invalid_gochara(
                    "gochara_entry.bindus",
                    "BAV bindus are only allowed for seven planets in 0..=8",
                ));
            }
            if sav_bindus.is_none() {
                return Err(invalid_gochara(
                    "gochara_entry.bindus",
                    "BAV bindus require SAV bindus",
                ));
            }
        }
        if let Some(value) = sav_bindus {
            if value > 64 {
                return Err(invalid_gochara(
                    "gochara_entry.sav_bindus",
                    "SAV bindus are out of range",
                ));
            }
        }
        let viparita = raw.viparita.0;
        if raw.in_favourable_house {
            if viparita.is_some() || raw.favourable != raw.vedha.is_empty() {
                return Err(invalid_gochara(
                    "gochara_entry",
                    "favourable house flags are inconsistent with vedha",
                ));
            }
        } else if raw.favourable && viparita.is_none() {
            return Err(invalid_gochara(
                "gochara_entry",
                "favourable viparita result requires viparita cause",
            ));
        }
        if raw.in_favourable_house && !raw.vedha.is_empty() && raw.favourable {
            return Err(invalid_gochara(
                "gochara_entry",
                "vedha must block favourable result",
            ));
        }
        Ok(GocharaEntry {
            graha: raw.graha,
            transit_sign: raw.transit_sign,
            house_from_moon: raw.house_from_moon,
            house_from_lagna: raw.house_from_lagna.0,
            in_favourable_house: raw.in_favourable_house,
            favourable: raw.favourable,
            vedha: raw.vedha,
            viparita,
            bindus,
            sav_bindus,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct GocharaResultRaw {
    schema_version: u32,
    options: GocharaOptions,
    natal_moon_sign: Sign,
    natal_lagna_sign: Sign,
    transits: Vec<GocharaEntry>,
}

#[cfg(feature = "serde")]
impl From<GocharaResult> for GocharaResultRaw {
    fn from(result: GocharaResult) -> Self {
        Self {
            schema_version: GOCHARA_RESULT_SCHEMA_VERSION,
            options: result.options,
            natal_moon_sign: result.natal_moon_sign,
            natal_lagna_sign: result.natal_lagna_sign,
            transits: result.transits,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<GocharaResultRaw> for GocharaResult {
    type Error = Error;

    fn try_from(raw: GocharaResultRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != GOCHARA_RESULT_SCHEMA_VERSION {
            return Err(invalid_gochara(
                "gochara_result",
                "unsupported schema_version",
            ));
        }
        let mut transit_signs = [None; 9];
        let mut active: Vec<Graha> = Graha::ALL[..7].to_vec();
        if raw.options.node_scheme != NodeGocharaScheme::None {
            for entry in raw.transits.iter().skip(7) {
                if !matches!(entry.graha, Graha::Rahu | Graha::Ketu) {
                    return Err(invalid_gochara(
                        "gochara_result.transits",
                        "unexpected graha after seven planets",
                    ));
                }
            }
            for node in [Graha::Rahu, Graha::Ketu] {
                if raw.transits.iter().any(|entry| entry.graha == node) {
                    active.push(node);
                }
            }
        }
        if raw.transits.len() != active.len() {
            return Err(invalid_gochara(
                "gochara_result.transits",
                "transit count does not match active grahas",
            ));
        }
        for (expected, entry) in active.iter().zip(raw.transits.iter()) {
            if entry.graha != *expected {
                return Err(invalid_gochara(
                    "gochara_result.transits",
                    "transits are not in canonical graha order",
                ));
            }
            let slot = &mut transit_signs[graha_index(*expected)];
            if slot.is_some() {
                return Err(invalid_gochara(
                    "gochara_result.transits",
                    "duplicate graha transit",
                ));
            }
            *slot = Some(entry.transit_sign);
        }
        for entry in &raw.transits {
            let (favourites, vedha_partners) = table_for(entry.graha, raw.options.node_scheme)
                .ok_or_else(|| {
                    invalid_gochara("gochara_result.transits", "no table for active graha")
                })?;
            let mut evaluations = Vec::with_capacity(2);
            if raw.options.reference.includes_moon() {
                evaluations.push(evaluate_reference(
                    entry.graha,
                    raw.natal_moon_sign,
                    GocharaReference::Moon,
                    entry.transit_sign,
                    &transit_signs,
                    &active,
                    favourites,
                    vedha_partners,
                    raw.options,
                ));
            }
            if raw.options.reference.includes_lagna() {
                evaluations.push(evaluate_reference(
                    entry.graha,
                    raw.natal_lagna_sign,
                    GocharaReference::Lagna,
                    entry.transit_sign,
                    &transit_signs,
                    &active,
                    favourites,
                    vedha_partners,
                    raw.options,
                ));
            }
            let expected_in_favourable = evaluations.iter().all(|item| item.raw_favourable);
            let expected_favourable = evaluations.iter().all(|item| item.favourable);
            let mut expected_vedha = Vec::new();
            for evaluation in &evaluations {
                expected_vedha.extend(evaluation.vedha.iter().copied());
            }
            let expected_viparita = evaluations.iter().find_map(|item| item.viparita);
            let expected_house_from_lagna = if raw.options.reference.includes_lagna() {
                Some(house_from_signs(raw.natal_lagna_sign, entry.transit_sign))
            } else {
                None
            };
            if entry.house_from_moon != house_from_signs(raw.natal_moon_sign, entry.transit_sign)
                || entry.house_from_lagna != expected_house_from_lagna
                || entry.in_favourable_house != expected_in_favourable
                || entry.favourable != expected_favourable
                || entry.vedha != expected_vedha
                || entry.viparita != expected_viparita
            {
                return Err(invalid_gochara(
                    "gochara_result.transits",
                    "transit entry does not match chart signs and options",
                ));
            }
        }
        Ok(GocharaResult {
            options: raw.options,
            natal_moon_sign: raw.natal_moon_sign,
            natal_lagna_sign: raw.natal_lagna_sign,
            transits: raw.transits,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vedha_tables_have_matching_lengths() {
        for graha in Graha::ALL {
            let (fav, vedha) = table_for(graha, NodeGocharaScheme::SaturnMarsLike).unwrap();
            assert_eq!(fav.len(), vedha.len(), "{graha:?}");
        }
        let (fav, vedha) = table_for(Graha::Rahu, NodeGocharaScheme::SunLike).unwrap();
        assert_eq!(fav, &SUN_FAV);
        assert_eq!(vedha, &SUN_VEDHA);
        assert!(table_for(Graha::Rahu, NodeGocharaScheme::None).is_none());
    }

    #[test]
    fn house_counting_is_forward_across_pisces() {
        let house = house_from_signs(Sign::Pisces, Sign::Aries);
        assert_eq!(house.get(), 2);
        assert_eq!(house_from_signs(Sign::Aries, Sign::Aries).get(), 1);
        assert_eq!(house_from_signs(Sign::Aries, Sign::Pisces).get(), 12);
    }
}

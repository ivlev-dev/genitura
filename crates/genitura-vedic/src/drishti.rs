//! Дришти: граха-аспекты по знакам и джаймини-раши-дришти
//! (`docs/conventions/vedic.md` §6).
//!
//! **Важно:** ведические аспекты считаются по сидерическим **знакам**
//! (целознаковая модель), а не по орбисам градусов. Планета в знаке `S`
//! аспектирует весь целевой знак `T` целиком и все точки в нём; орбисов и
//! частичных долей в базовом булевом API нет.

use genitura_core::{Body, Sign};

use crate::sign_index;

/// Ведическая граха (7 планет + Раху + Кету).
///
/// В [`Body`] ядра нет узлов, а Уран/Нептун/Плутон не входят в классическую
/// джйотиш-схему; [`Graha::from_body`] возвращает `None` для внешних планет.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Graha {
    /// Солнце.
    Sun,
    /// Луна.
    Moon,
    /// Меркурий.
    Mercury,
    /// Венера.
    Venus,
    /// Марс.
    Mars,
    /// Юпитер.
    Jupiter,
    /// Сатурн.
    Saturn,
    /// Раху (восходящий узел).
    Rahu,
    /// Кету (нисходящий узел).
    Ketu,
}

impl Graha {
    /// Все 9 грах в порядке, принятом в API.
    pub const ALL: [Graha; 9] = [
        Self::Sun,
        Self::Moon,
        Self::Mercury,
        Self::Venus,
        Self::Mars,
        Self::Jupiter,
        Self::Saturn,
        Self::Rahu,
        Self::Ketu,
    ];

    /// Преобразует [`Body`] в граху; для Урана, Нептуна и Плутона — `None`.
    #[must_use]
    pub fn from_body(body: Body) -> Option<Self> {
        match body {
            Body::Sun => Some(Self::Sun),
            Body::Moon => Some(Self::Moon),
            Body::Mercury => Some(Self::Mercury),
            Body::Venus => Some(Self::Venus),
            Body::Mars => Some(Self::Mars),
            Body::Jupiter => Some(Self::Jupiter),
            Body::Saturn => Some(Self::Saturn),
            _ => None,
        }
    }

    /// Обратное преобразование для семи планет; для узлов — `None`.
    #[must_use]
    pub fn as_body(self) -> Option<Body> {
        match self {
            Self::Sun => Some(Body::Sun),
            Self::Moon => Some(Body::Moon),
            Self::Mercury => Some(Body::Mercury),
            Self::Venus => Some(Body::Venus),
            Self::Mars => Some(Body::Mars),
            Self::Jupiter => Some(Body::Jupiter),
            Self::Saturn => Some(Body::Saturn),
            Self::Rahu | Self::Ketu => None,
        }
    }

    /// Является ли граха узлом (Раху/Кету).
    #[must_use]
    pub fn is_node(self) -> bool {
        matches!(self, Self::Rahu | Self::Ketu)
    }
}

/// Схема аспектов Раху/Кету (`vedic.md` §6.2).
///
/// BPHS 26 не даёт узлам особых аспектов. По умолчанию используется
/// компромиссная схема [`NodeAspectScheme::SeventhOnly`] («как все планеты
/// смотрят в 7-й»); это соглашение, а не буква BPHS.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeAspectScheme {
    /// Узлы не аспектируют (консервативная традиция).
    None,
    /// Только 7-й дом от узла (default).
    #[default]
    SeventhOnly,
    /// 5-й, 7-й и 9-й дома (по аналогии с Юпитером).
    JupiterLike5_7_9,
    /// 5-й, 7-й, 9-й и 12-й дома (редкий школьный вариант).
    JupiterLike5_7_9_12,
    /// 3-й, 7-й и 10-й дома (по аналогии с Сатурном).
    SaturnLike3_7_10,
}

/// Опции ведических дришти.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VedicAspectOptions {
    node_aspects: NodeAspectScheme,
    include_rashi: bool,
}

impl Default for VedicAspectOptions {
    fn default() -> Self {
        Self {
            node_aspects: NodeAspectScheme::SeventhOnly,
            include_rashi: false,
        }
    }
}

impl From<&VedicAspectOptions> for VedicAspectOptions {
    fn from(value: &VedicAspectOptions) -> Self {
        *value
    }
}

impl VedicAspectOptions {
    /// Опции по умолчанию: узлы — `SeventhOnly`, раши-дришти выключены.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Схема аспектов Раху/Кету.
    #[must_use]
    pub fn node_aspects(self) -> NodeAspectScheme {
        self.node_aspects
    }

    /// Заменяет схему аспектов Раху/Кету.
    #[must_use]
    pub fn with_node_aspects(mut self, scheme: NodeAspectScheme) -> Self {
        self.node_aspects = scheme;
        self
    }

    /// Включать ли раши-дришти в [`crate::VedicChart`].
    #[must_use]
    pub fn include_rashi(self) -> bool {
        self.include_rashi
    }

    /// Управляет включением раши-дришти в [`crate::VedicChart`].
    #[must_use]
    pub fn with_rashi_aspects(mut self, include: bool) -> Self {
        self.include_rashi = include;
        self
    }
}

/// Дома от аспектора (смещения `0..12`, где `0` — собственный знак), в
/// которые смотрит граха.
fn graha_offset_mask(graha: Graha, options: VedicAspectOptions) -> [bool; 12] {
    let mut mask = [false; 12];
    let offsets: &[u8] = match graha {
        Graha::Sun | Graha::Moon | Graha::Mercury | Graha::Venus => &[6],
        Graha::Mars => &[3, 6, 7],
        Graha::Jupiter => &[4, 6, 8],
        Graha::Saturn => &[2, 6, 9],
        Graha::Rahu | Graha::Ketu => match options.node_aspects {
            NodeAspectScheme::None => &[],
            NodeAspectScheme::SeventhOnly => &[6],
            NodeAspectScheme::JupiterLike5_7_9 => &[4, 6, 8],
            NodeAspectScheme::JupiterLike5_7_9_12 => &[4, 6, 8, 11],
            NodeAspectScheme::SaturnLike3_7_10 => &[2, 6, 9],
        },
    };
    for &offset in offsets {
        mask[usize::from(offset)] = true;
    }
    mask
}

/// Знаки, аспектируемые грахой из `from_sign`, в виде массива по знакам
/// `0..12` (индекс — [`Sign`] от Овна).
///
/// Аспекты считаются по сидерическим знакам; `from_sign` и целевой знак
/// задаются в сидерическом зодиаке D1.
#[must_use]
pub fn graha_drishti_signs_for_graha(
    aspector: Graha,
    from_sign: Sign,
    options: impl Into<VedicAspectOptions>,
) -> [bool; 12] {
    let options = options.into();
    let offsets = graha_offset_mask(aspector, options);
    let from = sign_index(from_sign);
    let mut result = [false; 12];
    for (offset, aspected) in offsets.iter().enumerate() {
        if *aspected {
            let target = (usize::from(from) + offset) % 12;
            result[target] = true;
        }
    }
    result
}

/// Проверяет, аспектирует ли граха знак `to_sign` из знака `from_sign`.
///
/// Учитывает полные аспекты BPHS 26.4: все грахи смотрят в 7-й знак; Марс —
/// также в 4-й и 8-й; Юпитер — в 5-й и 9-й; Сатурн — в 3-й и 10-й. Аспекты
/// узлов зависят от [`NodeAspectScheme`] в [`VedicAspectOptions`].
#[must_use]
pub fn graha_drishti_for_graha(
    aspector: Graha,
    from_sign: Sign,
    to_sign: Sign,
    options: impl Into<VedicAspectOptions>,
) -> bool {
    let options = options.into();
    let offset = (usize::from(sign_index(to_sign)) + 12 - usize::from(sign_index(from_sign))) % 12;
    graha_offset_mask(aspector, options)[offset]
}

/// Знаки, аспектируемые телом [`Body`] из `from_sign` (массив по знакам
/// `0..12`).
///
/// Уран, Нептун и Плутон не входят в классическую джйотиш-схему и не
/// аспектируют ни один знак (все элементы `false`); для узлов используйте
/// [`Graha`] или [`graha_drishti_signs_for_graha`].
#[must_use]
pub fn graha_drishti_signs(
    aspector: Body,
    from_sign: Sign,
    options: impl Into<VedicAspectOptions>,
) -> [bool; 12] {
    let options = options.into();
    match Graha::from_body(aspector) {
        Some(graha) => graha_drishti_signs_for_graha(graha, from_sign, options),
        None => [false; 12],
    }
}

/// Проверяет граха-дришти от [`Body`] к знаку `to_sign`.
///
/// Для Урана, Нептуна и Плутона всегда `false` (не грахи джйотиша). Для
/// узлов используйте [`graha_drishti_for_graha`].
#[must_use]
pub fn graha_drishti(
    aspector: Body,
    from_sign: Sign,
    to_sign: Sign,
    options: impl Into<VedicAspectOptions>,
) -> bool {
    let options = options.into();
    match Graha::from_body(aspector) {
        Some(graha) => graha_drishti_for_graha(graha, from_sign, to_sign, options),
        None => false,
    }
}

/// Тип модальности знака в джаймини-раши-дришти.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RashiModality {
    Movable,
    Fixed,
    Dual,
}

fn rashi_modality(sign_index: u8) -> RashiModality {
    match sign_index % 3 {
        0 => RashiModality::Movable,
        1 => RashiModality::Fixed,
        _ => RashiModality::Dual,
    }
}

/// Джаймини-раши-дришти: аспектирует ли знак `from_sign` знак `to_sign`
/// (`vedic.md` §6.3).
///
/// * подвижный знак аспектирует все фиксированные, кроме соседнего
///   (следующего по зодиаку);
/// * фиксированный — все подвижные, кроме соседнего (предыдущего);
/// * двойственный — три других двойственных знака;
/// * аспекты взаимны.
///
/// Это отдельная система; не смешивайте её с [`graha_drishti`].
#[must_use]
pub fn rashi_drishti(from_sign: Sign, to_sign: Sign) -> bool {
    let from = sign_index(from_sign);
    let to = sign_index(to_sign);
    if from == to {
        return false;
    }
    match (rashi_modality(from), rashi_modality(to)) {
        (RashiModality::Movable, RashiModality::Fixed) => to != (from + 1) % 12,
        (RashiModality::Fixed, RashiModality::Movable) => to != (from + 11) % 12,
        (RashiModality::Dual, RashiModality::Dual) => true,
        _ => false,
    }
}

/// Знаки, аспектируемые знаком `from_sign` по джаймини-раши-дришти (массив
/// по знакам `0..12`).
#[must_use]
pub fn rashi_drishti_signs(from_sign: Sign) -> [bool; 12] {
    let mut result = [false; 12];
    for index in 0..12_u8 {
        if rashi_drishti(from_sign, crate::sign_from_index(index)) {
            result[usize::from(index)] = true;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNS: [Sign; 12] = [
        Sign::Aries,
        Sign::Taurus,
        Sign::Gemini,
        Sign::Cancer,
        Sign::Leo,
        Sign::Virgo,
        Sign::Libra,
        Sign::Scorpio,
        Sign::Sagittarius,
        Sign::Capricorn,
        Sign::Aquarius,
        Sign::Pisces,
    ];

    #[test]
    fn graha_drishti_all_planets_and_signs() {
        let options = VedicAspectOptions::default();
        let expected_offsets: [(Body, &[u8]); 7] = [
            (Body::Sun, &[6]),
            (Body::Moon, &[6]),
            (Body::Mercury, &[6]),
            (Body::Venus, &[6]),
            (Body::Mars, &[3, 6, 7]),
            (Body::Jupiter, &[4, 6, 8]),
            (Body::Saturn, &[2, 6, 9]),
        ];
        for (body, offsets) in expected_offsets {
            for (from_index, from) in SIGNS.iter().enumerate() {
                let from = *from;
                let signs = graha_drishti_signs(body, from, options);
                for to_index in 0..12_usize {
                    let to = SIGNS[to_index];
                    let offset = (to_index + 12 - from_index) % 12;
                    let expected = offsets.contains(&(offset as u8));
                    assert_eq!(
                        signs[to_index], expected,
                        "{body} from {from:?} offset {offset}"
                    );
                    assert_eq!(
                        graha_drishti(body, from, to, options),
                        expected,
                        "{body} from {from:?} to {to:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn mars_jupiter_saturn_special_aspects() {
        let options = VedicAspectOptions::default();
        let aries = Sign::Aries;
        // Mars из Овна: 4-й (Cancer), 7-й (Libra), 8-й (Scorpio).
        assert!(graha_drishti(Body::Mars, aries, Sign::Cancer, options));
        assert!(graha_drishti(Body::Mars, aries, Sign::Libra, options));
        assert!(graha_drishti(Body::Mars, aries, Sign::Scorpio, options));
        assert!(!graha_drishti(Body::Mars, aries, Sign::Aries, options));
        assert!(!graha_drishti(Body::Mars, aries, Sign::Taurus, options));

        // Jupiter из Овна: 5-й (Leo), 7-й (Libra), 9-й (Sagittarius).
        assert!(graha_drishti(Body::Jupiter, aries, Sign::Leo, options));
        assert!(graha_drishti(Body::Jupiter, aries, Sign::Libra, options));
        assert!(graha_drishti(
            Body::Jupiter,
            aries,
            Sign::Sagittarius,
            options
        ));
        assert!(!graha_drishti(Body::Jupiter, aries, Sign::Scorpio, options));

        // Saturn из Овна: 3-й (Gemini), 7-й (Libra), 10-й (Capricorn).
        assert!(graha_drishti(Body::Saturn, aries, Sign::Gemini, options));
        assert!(graha_drishti(Body::Saturn, aries, Sign::Libra, options));
        assert!(graha_drishti(Body::Saturn, aries, Sign::Capricorn, options));
        assert!(!graha_drishti(
            Body::Saturn,
            aries,
            Sign::Sagittarius,
            options
        ));
    }

    #[test]
    fn nodes_all_schemes() {
        let cases: [(NodeAspectScheme, &[u8]); 5] = [
            (NodeAspectScheme::None, &[]),
            (NodeAspectScheme::SeventhOnly, &[6]),
            (NodeAspectScheme::JupiterLike5_7_9, &[4, 6, 8]),
            (NodeAspectScheme::JupiterLike5_7_9_12, &[4, 6, 8, 11]),
            (NodeAspectScheme::SaturnLike3_7_10, &[2, 6, 9]),
        ];
        for (scheme, offsets) in cases {
            let options = VedicAspectOptions::default().with_node_aspects(scheme);
            for node in [Graha::Rahu, Graha::Ketu] {
                for (from_index, from) in SIGNS.iter().enumerate() {
                    let from = *from;
                    let signs = graha_drishti_signs_for_graha(node, from, options);
                    for to_index in 0..12_usize {
                        let offset = ((to_index + 12 - from_index) % 12) as u8;
                        let expected = offsets.contains(&offset);
                        assert_eq!(
                            signs[to_index], expected,
                            "{node:?} {scheme:?} from {from:?} offset {offset}"
                        );
                        assert_eq!(
                            graha_drishti_for_graha(node, from, SIGNS[to_index], options),
                            expected
                        );
                    }
                }
            }
        }
        // Default — SeventhOnly.
        assert_eq!(
            VedicAspectOptions::default().node_aspects(),
            NodeAspectScheme::SeventhOnly
        );
    }

    #[test]
    fn outer_planets_are_not_grahas_and_have_no_aspects() {
        let options = VedicAspectOptions::default();
        for body in [Body::Uranus, Body::Neptune, Body::Pluto] {
            assert_eq!(Graha::from_body(body), None);
            for from in SIGNS {
                assert_eq!(graha_drishti_signs(body, from, options), [false; 12]);
                for to in SIGNS {
                    assert!(!graha_drishti(body, from, to, options));
                }
            }
        }
        assert_eq!(Graha::from_body(Body::Sun), Some(Graha::Sun));
        assert_eq!(Graha::Sun.as_body(), Some(Body::Sun));
        assert_eq!(Graha::Rahu.as_body(), None);
        assert!(Graha::Rahu.is_node());
        assert!(Graha::Ketu.is_node());
        assert!(!Graha::Mars.is_node());
    }

    #[test]
    fn rashi_drishti_table_6_3() {
        let expected: [&[Sign]; 12] = [
            &[Sign::Leo, Sign::Scorpio, Sign::Aquarius], // Ar: 5,8,11
            &[Sign::Cancer, Sign::Libra, Sign::Capricorn], // Ta: 3,6,9
            &[Sign::Virgo, Sign::Sagittarius, Sign::Pisces], // Ge: 4,7,10
            &[Sign::Taurus, Sign::Scorpio, Sign::Aquarius], // Cn: 5,8,11
            &[Sign::Aries, Sign::Libra, Sign::Capricorn], // Le: 3,6,9
            &[Sign::Gemini, Sign::Sagittarius, Sign::Pisces], // Vi: 4,7,10
            &[Sign::Taurus, Sign::Leo, Sign::Aquarius],  // Li: 5,8,11
            &[Sign::Aries, Sign::Cancer, Sign::Capricorn], // Sc: 3,6,9
            &[Sign::Gemini, Sign::Virgo, Sign::Pisces],  // Sg: 4,7,10
            &[Sign::Taurus, Sign::Leo, Sign::Scorpio],   // Cp: 5,8,11
            &[Sign::Aries, Sign::Cancer, Sign::Libra],   // Aq: 3,6,9
            &[Sign::Gemini, Sign::Virgo, Sign::Sagittarius], // Pi: 4,7,10
        ];
        for (from_index, from) in SIGNS.iter().enumerate() {
            let aspected = expected[from_index];
            let mask = rashi_drishti_signs(*from);
            for (to_index, to) in SIGNS.iter().enumerate() {
                let should = aspected.contains(to);
                assert_eq!(
                    rashi_drishti(*from, *to),
                    should,
                    "rashi drishti {from:?} -> {to:?}"
                );
                assert_eq!(mask[to_index], should);
            }
            // Знак не аспектирует сам себя.
            assert!(!rashi_drishti(*from, *from));
        }
    }

    #[test]
    fn rashi_drishti_symmetry_and_adjacent_exclusion() {
        for from in SIGNS {
            for to in SIGNS {
                assert_eq!(
                    rashi_drishti(from, to),
                    rashi_drishti(to, from),
                    "symmetry {from:?} <-> {to:?}"
                );
            }
        }
        // Исключение соседнего: Ar не аспектирует Ta (2-й от Ar), Ta не
        // аспектирует Ar (12-й от Ta), хотя Ar подвижный, а Ta фиксированный.
        assert!(!rashi_drishti(Sign::Aries, Sign::Taurus));
        assert!(!rashi_drishti(Sign::Taurus, Sign::Aries));
        assert!(!rashi_drishti(Sign::Cancer, Sign::Leo));
        assert!(!rashi_drishti(Sign::Leo, Sign::Cancer));
        // Остальные пары подвижный↔фиксированный проходят.
        assert!(rashi_drishti(Sign::Aries, Sign::Leo));
        assert!(rashi_drishti(Sign::Aries, Sign::Scorpio));
        assert!(rashi_drishti(Sign::Aries, Sign::Aquarius));
        // Двойственные — только на три других двойственных.
        assert!(rashi_drishti(Sign::Gemini, Sign::Virgo));
        assert!(rashi_drishti(Sign::Gemini, Sign::Sagittarius));
        assert!(rashi_drishti(Sign::Gemini, Sign::Pisces));
        assert!(!rashi_drishti(Sign::Gemini, Sign::Aries));
        assert!(!rashi_drishti(Sign::Gemini, Sign::Taurus));
    }
}

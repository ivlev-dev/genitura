//! Таблицы деканов (лиц) и терминов (пределов) с происхождением.
//!
//! * Деканы — халдейские лица по 10° внутри знака (порядок управителей
//!   Марс → Солнце → Венера → Меркурий → Луна → Сатурн → Юпитер непрерывно
//!   от 0° Овна). Источник: `docs/conventions/astronomy.md` §6.6 (таблица
//!   сверена с Swiss/astro.com и Moira, аль-Бируни §§449–451).
//! * Термины — египетская схема (Ptolemy, *Tetrabiblos* I; Moira Lexicon;
//!   аль-Бируни) и птолемеева схема в редакции Гефестиона по
//!   D. Houlding, «The Transmission of Ptolemy's Terms» (Culture and Cosmos,
//!   2007, Fig. 7). Источник: `docs/conventions/astronomy.md` §6.7.
//!
//! Все границы — целые градусы внутри знака; отрезки полуоткрытые
//! `[start, end)`, на точной границе действует следующий декан/терм.
//! Таблицы проиндексированы в порядке знаков
//! `Aries, Taurus, Gemini, Cancer, Leo, Virgo, Libra, Scorpio,
//! Sagittarius, Capricorn, Aquarius, Pisces` (совпадает с
//! `u8::from(Sign)` в `genitura-core`).

use genitura_core::ClassicalPlanet;

/// Дата фиксации таблиц (ISO 8601).
pub const TABLES_RETRIEVED: &str = "2026-12-17";

/// Источник таблицы халдейских деканов.
pub const DECAN_TABLE_SOURCE: &str =
    "docs/conventions/astronomy.md §6.6 (Swiss/astro.com, Moira; аль-Бируни §§449–451)";

/// Источник таблицы египетских терминов.
pub const EGYPTIAN_TERMS_SOURCE: &str =
    "docs/conventions/astronomy.md §6.7 (Ptolemy, Tetrabiblos I; Moira Lexicon; аль-Бируни)";

/// Источник таблицы птолемеевых терминов (редакция Гефестиона).
pub const PTOLEMAIC_TERMS_SOURCE: &str = "docs/conventions/astronomy.md §6.7 (Hephaistion, по D. Houlding, Culture and Cosmos 2007, Fig. 7)";

/// Управители халдейских деканов: `[знак][декан 1..=3]`.
///
/// Индекс знака — `u8::from(Sign)` (Овен = 0, …, Рыбы = 11); второй индекс —
/// номер декана внутри знака минус один (`0..=2`).
pub const DECAN_RULERS: [[ClassicalPlanet; 3]; 12] = [
    // Aries: 0–10, 10–20, 20–30
    [
        ClassicalPlanet::Mars,
        ClassicalPlanet::Sun,
        ClassicalPlanet::Venus,
    ],
    // Taurus
    [
        ClassicalPlanet::Mercury,
        ClassicalPlanet::Moon,
        ClassicalPlanet::Saturn,
    ],
    // Gemini
    [
        ClassicalPlanet::Jupiter,
        ClassicalPlanet::Mars,
        ClassicalPlanet::Sun,
    ],
    // Cancer
    [
        ClassicalPlanet::Venus,
        ClassicalPlanet::Mercury,
        ClassicalPlanet::Moon,
    ],
    // Leo
    [
        ClassicalPlanet::Saturn,
        ClassicalPlanet::Jupiter,
        ClassicalPlanet::Mars,
    ],
    // Virgo
    [
        ClassicalPlanet::Sun,
        ClassicalPlanet::Venus,
        ClassicalPlanet::Mercury,
    ],
    // Libra
    [
        ClassicalPlanet::Moon,
        ClassicalPlanet::Saturn,
        ClassicalPlanet::Jupiter,
    ],
    // Scorpio
    [
        ClassicalPlanet::Mars,
        ClassicalPlanet::Sun,
        ClassicalPlanet::Venus,
    ],
    // Sagittarius
    [
        ClassicalPlanet::Mercury,
        ClassicalPlanet::Moon,
        ClassicalPlanet::Saturn,
    ],
    // Capricorn
    [
        ClassicalPlanet::Jupiter,
        ClassicalPlanet::Mars,
        ClassicalPlanet::Sun,
    ],
    // Aquarius
    [
        ClassicalPlanet::Venus,
        ClassicalPlanet::Mercury,
        ClassicalPlanet::Moon,
    ],
    // Pisces
    [
        ClassicalPlanet::Saturn,
        ClassicalPlanet::Jupiter,
        ClassicalPlanet::Mars,
    ],
];

/// Терм (предел) в таблице знака: полуоткрытый отрезок `[start, end)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermBoundary {
    /// Начало терма внутри знака, градусы (целое).
    pub start_degree: u8,
    /// Конец терма внутри знака, градусы (целое, исключительно).
    pub end_degree: u8,
    /// Управитель терма.
    pub ruler: ClassicalPlanet,
}

const EGYPTIAN_TERMS_RAW: [[TermBoundary; 5]; 12] = [
    // Aries
    [
        term(0, 6, ClassicalPlanet::Jupiter),
        term(6, 12, ClassicalPlanet::Venus),
        term(12, 20, ClassicalPlanet::Mercury),
        term(20, 25, ClassicalPlanet::Mars),
        term(25, 30, ClassicalPlanet::Saturn),
    ],
    // Taurus
    [
        term(0, 8, ClassicalPlanet::Venus),
        term(8, 14, ClassicalPlanet::Mercury),
        term(14, 22, ClassicalPlanet::Jupiter),
        term(22, 27, ClassicalPlanet::Saturn),
        term(27, 30, ClassicalPlanet::Mars),
    ],
    // Gemini
    [
        term(0, 6, ClassicalPlanet::Mercury),
        term(6, 12, ClassicalPlanet::Jupiter),
        term(12, 17, ClassicalPlanet::Venus),
        term(17, 24, ClassicalPlanet::Mars),
        term(24, 30, ClassicalPlanet::Saturn),
    ],
    // Cancer
    [
        term(0, 7, ClassicalPlanet::Mars),
        term(7, 13, ClassicalPlanet::Venus),
        term(13, 19, ClassicalPlanet::Mercury),
        term(19, 26, ClassicalPlanet::Jupiter),
        term(26, 30, ClassicalPlanet::Saturn),
    ],
    // Leo
    [
        term(0, 6, ClassicalPlanet::Jupiter),
        term(6, 11, ClassicalPlanet::Venus),
        term(11, 18, ClassicalPlanet::Saturn),
        term(18, 24, ClassicalPlanet::Mercury),
        term(24, 30, ClassicalPlanet::Mars),
    ],
    // Virgo
    [
        term(0, 7, ClassicalPlanet::Mercury),
        term(7, 17, ClassicalPlanet::Venus),
        term(17, 21, ClassicalPlanet::Jupiter),
        term(21, 28, ClassicalPlanet::Mars),
        term(28, 30, ClassicalPlanet::Saturn),
    ],
    // Libra
    [
        term(0, 6, ClassicalPlanet::Saturn),
        term(6, 14, ClassicalPlanet::Mercury),
        term(14, 21, ClassicalPlanet::Jupiter),
        term(21, 28, ClassicalPlanet::Venus),
        term(28, 30, ClassicalPlanet::Mars),
    ],
    // Scorpio
    [
        term(0, 7, ClassicalPlanet::Mars),
        term(7, 11, ClassicalPlanet::Venus),
        term(11, 19, ClassicalPlanet::Mercury),
        term(19, 24, ClassicalPlanet::Jupiter),
        term(24, 30, ClassicalPlanet::Saturn),
    ],
    // Sagittarius
    [
        term(0, 12, ClassicalPlanet::Jupiter),
        term(12, 17, ClassicalPlanet::Venus),
        term(17, 21, ClassicalPlanet::Mercury),
        term(21, 26, ClassicalPlanet::Saturn),
        term(26, 30, ClassicalPlanet::Mars),
    ],
    // Capricorn
    [
        term(0, 7, ClassicalPlanet::Mercury),
        term(7, 14, ClassicalPlanet::Jupiter),
        term(14, 22, ClassicalPlanet::Venus),
        term(22, 26, ClassicalPlanet::Saturn),
        term(26, 30, ClassicalPlanet::Mars),
    ],
    // Aquarius
    [
        term(0, 7, ClassicalPlanet::Mercury),
        term(7, 13, ClassicalPlanet::Venus),
        term(13, 20, ClassicalPlanet::Jupiter),
        term(20, 25, ClassicalPlanet::Mars),
        term(25, 30, ClassicalPlanet::Saturn),
    ],
    // Pisces
    [
        term(0, 12, ClassicalPlanet::Venus),
        term(12, 16, ClassicalPlanet::Jupiter),
        term(16, 19, ClassicalPlanet::Mercury),
        term(19, 28, ClassicalPlanet::Mars),
        term(28, 30, ClassicalPlanet::Saturn),
    ],
];

const PTOLEMAIC_TERMS_RAW: [[TermBoundary; 5]; 12] = [
    // Aries
    [
        term(0, 6, ClassicalPlanet::Jupiter),
        term(6, 14, ClassicalPlanet::Venus),
        term(14, 21, ClassicalPlanet::Mercury),
        term(21, 26, ClassicalPlanet::Mars),
        term(26, 30, ClassicalPlanet::Saturn),
    ],
    // Taurus
    [
        term(0, 8, ClassicalPlanet::Venus),
        term(8, 15, ClassicalPlanet::Mercury),
        term(15, 22, ClassicalPlanet::Jupiter),
        term(22, 28, ClassicalPlanet::Mars),
        term(28, 30, ClassicalPlanet::Saturn),
    ],
    // Gemini
    [
        term(0, 7, ClassicalPlanet::Mercury),
        term(7, 13, ClassicalPlanet::Jupiter),
        term(13, 20, ClassicalPlanet::Venus),
        term(20, 26, ClassicalPlanet::Mars),
        term(26, 30, ClassicalPlanet::Saturn),
    ],
    // Cancer
    [
        term(0, 6, ClassicalPlanet::Mars),
        term(6, 13, ClassicalPlanet::Jupiter),
        term(13, 20, ClassicalPlanet::Mercury),
        term(20, 27, ClassicalPlanet::Venus),
        term(27, 30, ClassicalPlanet::Saturn),
    ],
    // Leo
    [
        term(0, 6, ClassicalPlanet::Jupiter),
        term(6, 12, ClassicalPlanet::Venus),
        term(12, 19, ClassicalPlanet::Mercury),
        term(19, 25, ClassicalPlanet::Saturn),
        term(25, 30, ClassicalPlanet::Mars),
    ],
    // Virgo
    [
        term(0, 7, ClassicalPlanet::Mercury),
        term(7, 13, ClassicalPlanet::Venus),
        term(13, 18, ClassicalPlanet::Jupiter),
        term(18, 24, ClassicalPlanet::Saturn),
        term(24, 30, ClassicalPlanet::Mars),
    ],
    // Libra
    [
        term(0, 6, ClassicalPlanet::Saturn),
        term(6, 11, ClassicalPlanet::Venus),
        term(11, 16, ClassicalPlanet::Mercury),
        term(16, 24, ClassicalPlanet::Jupiter),
        term(24, 30, ClassicalPlanet::Mars),
    ],
    // Scorpio
    [
        term(0, 6, ClassicalPlanet::Mars),
        term(6, 13, ClassicalPlanet::Venus),
        term(13, 21, ClassicalPlanet::Jupiter),
        term(21, 27, ClassicalPlanet::Mercury),
        term(27, 30, ClassicalPlanet::Saturn),
    ],
    // Sagittarius
    [
        term(0, 8, ClassicalPlanet::Jupiter),
        term(8, 13, ClassicalPlanet::Venus),
        term(13, 18, ClassicalPlanet::Mercury),
        term(18, 24, ClassicalPlanet::Saturn),
        term(24, 30, ClassicalPlanet::Mars),
    ],
    // Capricorn
    [
        term(0, 6, ClassicalPlanet::Venus),
        term(6, 12, ClassicalPlanet::Mercury),
        term(12, 19, ClassicalPlanet::Jupiter),
        term(19, 25, ClassicalPlanet::Saturn),
        term(25, 30, ClassicalPlanet::Mars),
    ],
    // Aquarius
    [
        term(0, 6, ClassicalPlanet::Saturn),
        term(6, 12, ClassicalPlanet::Mercury),
        term(12, 20, ClassicalPlanet::Venus),
        term(20, 25, ClassicalPlanet::Jupiter),
        term(25, 30, ClassicalPlanet::Mars),
    ],
    // Pisces
    [
        term(0, 8, ClassicalPlanet::Venus),
        term(8, 14, ClassicalPlanet::Jupiter),
        term(14, 20, ClassicalPlanet::Mercury),
        term(20, 25, ClassicalPlanet::Mars),
        term(25, 30, ClassicalPlanet::Saturn),
    ],
];

const fn term(start_degree: u8, end_degree: u8, ruler: ClassicalPlanet) -> TermBoundary {
    TermBoundary {
        start_degree,
        end_degree,
        ruler,
    }
}

/// Египетские термины: `[знак][терм 1..=5]`.
pub const EGYPTIAN_TERMS: [[TermBoundary; 5]; 12] = EGYPTIAN_TERMS_RAW;

/// Птолемеевы термины (версия Гефестиона по Houlding 2007, Fig. 7):
/// `[знак][терм 1..=5]`.
///
/// Это одна из нескольких исторических редакций; выбор зафиксирован в
/// `docs/conventions/astronomy.md` §6.7. Остальные редакции (вульгата Лилли,
/// Кардан/Юнктин и т. п.) не смешиваются с этой таблицей.
pub const PTOLEMAIC_TERMS: [[TermBoundary; 5]; 12] = PTOLEMAIC_TERMS_RAW;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn term_tables_cover_each_sign_without_gaps_or_overlaps() {
        for table in [&EGYPTIAN_TERMS, &PTOLEMAIC_TERMS] {
            for sign_terms in table {
                assert_eq!(sign_terms[0].start_degree, 0);
                assert_eq!(sign_terms[4].end_degree, 30);
                for index in 0..4 {
                    assert_eq!(
                        sign_terms[index].end_degree,
                        sign_terms[index + 1].start_degree
                    );
                }
                for boundary in sign_terms {
                    assert!(boundary.start_degree < boundary.end_degree);
                    assert!(boundary.end_degree <= 30);
                }
            }
        }
    }

    #[test]
    fn chaldean_decans_follow_continuous_cycle() {
        let cycle = [
            ClassicalPlanet::Mars,
            ClassicalPlanet::Sun,
            ClassicalPlanet::Venus,
            ClassicalPlanet::Mercury,
            ClassicalPlanet::Moon,
            ClassicalPlanet::Saturn,
            ClassicalPlanet::Jupiter,
        ];
        let mut position = 0;
        for sign_rulers in &DECAN_RULERS {
            for &ruler in sign_rulers {
                assert_eq!(ruler, cycle[position % cycle.len()]);
                position += 1;
            }
        }
        assert_eq!(position, 36);
    }

    #[test]
    fn egyptian_term_totals_match_documented_planetary_sums() {
        use ClassicalPlanet::{Jupiter, Mars, Mercury, Saturn, Venus};
        let mut totals = [
            (Saturn, 0_u32),
            (Jupiter, 0_u32),
            (Mars, 0_u32),
            (Venus, 0_u32),
            (Mercury, 0_u32),
        ];
        for sign_terms in &EGYPTIAN_TERMS {
            for boundary in sign_terms {
                let length = u32::from(boundary.end_degree - boundary.start_degree);
                for (planet, total) in &mut totals {
                    if *planet == boundary.ruler {
                        *total += length;
                    }
                }
            }
        }
        assert_eq!(
            totals,
            [
                (Saturn, 57),
                (Jupiter, 79),
                (Mars, 66),
                (Venus, 82),
                (Mercury, 76)
            ]
        );
    }
}

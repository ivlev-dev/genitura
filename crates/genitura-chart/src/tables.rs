//! Деканы и термины: чистые функции над эклиптической долготой.
//!
//! Таблицы хранятся в `genitura-data` с происхождением
//! (`docs/conventions/astronomy.md` §6.6–6.7):
//! * [`decan_at`] — халдейские лица по 10° внутри знака; управители идут
//!   непрерывным циклом Марс → Солнце → Венера → Меркурий → Луна → Сатурн →
//!   Юпитер от 0° Овна;
//! * [`term_at`] — египетские и птолемеевы термины (птолемеевы — редакция
//!   Гефестиона по Houlding 2007, Fig. 7, см. `docs/conventions/astronomy.md`
//!   §6.7).
//!
//! Все отрезки полуоткрытые `[start, end)`; на точной границе (10°, 20°,
//! граница терма) действует следующий декан/терм. Для сидерического зодиака
//! функции применяются к сидерической долготе (после вычитания айанамши).

use genitura_core::{Decan, EclipticLongitude, Term, TermsScheme};
use genitura_data::{DECAN_RULERS, EGYPTIAN_TERMS, PTOLEMAIC_TERMS, TermBoundary};

/// Возвращает халдейский декан, содержащий долготу.
///
/// Деканы делят каждый знак на три равных отрезка по 10°:
/// `[0, 10)`, `[10, 20)`, `[20, 30)`. На точной границе 10°/20°/30°
/// действует следующий декан/знак.
#[must_use]
pub fn decan_at(longitude: EclipticLongitude) -> Decan {
    let sign = longitude.sign();
    let sign_index = usize::from(u8::from(sign));
    let degree_in_sign = longitude.degree_in_sign();
    let decan_index = ((degree_in_sign / 10.0).floor() as u8).min(2);
    let ruler = DECAN_RULERS[sign_index][usize::from(decan_index)];
    Decan::new(sign, decan_index + 1, ruler)
        .expect("static decan table index is guaranteed in 1..=3")
}

/// Возвращает терм (предел), содержащий долготу, по выбранной схеме.
///
/// Границы таблицы — целые градусы внутри знака, отрезки полуоткрытые
/// `[start, end)`: на точной границе действует следующий терм. Египетская
/// схема — стабильная традиция (`Tetrabiblos` I); птолемеева схема —
/// редакция Гефестиона по D. Houlding (2007), Fig. 7 (см. §6.7).
///
/// `TermsScheme` помечен `#[non_exhaustive]`; для будущих вариантов, не
/// известных v0.1, используется египетская таблица (в v0.1 вариантов ровно
/// два: [`TermsScheme::Egyptian`] и [`TermsScheme::Ptolemaic`]).
#[must_use]
pub fn term_at(longitude: EclipticLongitude, scheme: TermsScheme) -> Term {
    let sign = longitude.sign();
    let sign_index = usize::from(u8::from(sign));
    let degree_in_sign = longitude.degree_in_sign();
    let table: &[[TermBoundary; 5]; 12] = match scheme {
        TermsScheme::Egyptian => &EGYPTIAN_TERMS,
        TermsScheme::Ptolemaic => &PTOLEMAIC_TERMS,
        _ => &EGYPTIAN_TERMS,
    };
    let terms = &table[sign_index];
    let mut selected = terms[0];
    for &boundary in &terms[1..] {
        if degree_in_sign >= f64::from(boundary.start_degree) {
            selected = boundary;
        }
    }
    Term::new(
        sign,
        f64::from(selected.start_degree),
        f64::from(selected.end_degree),
        selected.ruler,
    )
    .expect("static term table satisfies 0 <= start < end <= 30")
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_core::{ClassicalPlanet, Sign};
    use genitura_data::{EGYPTIAN_TERMS, PTOLEMAIC_TERMS};

    fn longitude(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("valid longitude")
    }

    const SIGN_ORDER: [Sign; 12] = [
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
    fn decan_boundaries_and_signs() {
        let cases = [
            (0.0, Sign::Aries, 1, ClassicalPlanet::Mars),
            (9.999, Sign::Aries, 1, ClassicalPlanet::Mars),
            (10.0, Sign::Aries, 2, ClassicalPlanet::Sun),
            (20.0, Sign::Aries, 3, ClassicalPlanet::Venus),
            (29.999, Sign::Aries, 3, ClassicalPlanet::Venus),
            (30.0, Sign::Taurus, 1, ClassicalPlanet::Mercury),
            (30.0 + 9.999, Sign::Taurus, 1, ClassicalPlanet::Mercury),
            (30.0 + 10.0, Sign::Taurus, 2, ClassicalPlanet::Moon),
            (359.999, Sign::Pisces, 3, ClassicalPlanet::Mars),
        ];
        for (degrees, expected_sign, expected_index, expected_ruler) in cases {
            let decan = decan_at(longitude(degrees));
            assert_eq!(decan.sign(), expected_sign, "at {degrees}");
            assert_eq!(decan.index(), expected_index, "at {degrees}");
            assert_eq!(decan.ruler(), expected_ruler, "at {degrees}");
        }
    }

    #[test]
    fn all_thirty_six_decans_match_table_and_boundaries() {
        // Expect exact table mapping sign/index/ruler, and half-open
        // behavior at every 10° boundary of every sign.
        for (sign_index, sign) in SIGN_ORDER.iter().enumerate() {
            for decan_offset in 0..3_u32 {
                let start = f64::from(sign_index as u32) * 30.0 + f64::from(decan_offset) * 10.0;
                let decan = decan_at(longitude(start));
                assert_eq!(decan.sign(), *sign);
                assert_eq!(decan.index(), (decan_offset + 1) as u8);
                assert_eq!(
                    decan.ruler(),
                    DECAN_RULERS[sign_index][decan_offset as usize]
                );

                // Точка непосредственно перед границей относится к тому же
                // декану; сама граница — к следующему (кроме 0°).
                let before = decan_at(longitude(start - 0.001));
                let expected_before_index = if decan_offset == 0 {
                    3
                } else {
                    decan_offset as u8
                };
                assert_eq!(before.index(), expected_before_index);
                if decan_offset == 0 {
                    assert_eq!(before.sign(), SIGN_ORDER[(sign_index + 11) % 12]);
                } else {
                    assert_eq!(before.sign(), *sign);
                }
            }
        }
    }

    #[test]
    fn decan_at_handles_full_circle_and_boundaries() {
        let full = [
            (0.0, 1, ClassicalPlanet::Mars),
            (9.999, 1, ClassicalPlanet::Mars),
            (10.0, 2, ClassicalPlanet::Sun),
            (20.0, 3, ClassicalPlanet::Venus),
            (29.999, 3, ClassicalPlanet::Venus),
            (30.0, 1, ClassicalPlanet::Mercury),
            (359.999, 3, ClassicalPlanet::Mars),
        ];
        for (degrees, index, ruler) in full {
            let decan = decan_at(longitude(degrees));
            assert_eq!(decan.index(), index);
            assert_eq!(decan.ruler(), ruler);
        }
    }

    #[test]
    fn term_boundaries_follow_half_open_rule() {
        // Aries Egyptian: Jupiter 0-6, Venus 6-12, Mercury 12-20,
        // Mars 20-25, Saturn 25-30.
        let cases = [
            (0.0, 0.0, 6.0, ClassicalPlanet::Jupiter),
            (5.999, 0.0, 6.0, ClassicalPlanet::Jupiter),
            (6.0, 6.0, 12.0, ClassicalPlanet::Venus),
            (11.999, 6.0, 12.0, ClassicalPlanet::Venus),
            (12.0, 12.0, 20.0, ClassicalPlanet::Mercury),
            (20.0, 20.0, 25.0, ClassicalPlanet::Mars),
            (25.0, 25.0, 30.0, ClassicalPlanet::Saturn),
            (29.999, 25.0, 30.0, ClassicalPlanet::Saturn),
        ];
        for (degrees, start, end, ruler) in cases {
            let term = term_at(longitude(degrees), TermsScheme::Egyptian);
            assert_eq!(term.sign(), Sign::Aries, "at {degrees}");
            assert_eq!(term.start_degree(), start, "at {degrees}");
            assert_eq!(term.end_degree(), end, "at {degrees}");
            assert_eq!(term.ruler(), ruler, "at {degrees}");
        }

        // Aries Ptolemaic (Hephaistion: 0-6, 6-14, 14-21, 21-26, 26-30).
        let ptolemaic_cases = [
            (0.0, 0.0, 6.0, ClassicalPlanet::Jupiter),
            (6.0, 6.0, 14.0, ClassicalPlanet::Venus),
            (13.999, 6.0, 14.0, ClassicalPlanet::Venus),
            (14.0, 14.0, 21.0, ClassicalPlanet::Mercury),
            (21.0, 21.0, 26.0, ClassicalPlanet::Mars),
            (26.0, 26.0, 30.0, ClassicalPlanet::Saturn),
            (29.999, 26.0, 30.0, ClassicalPlanet::Saturn),
        ];
        for (degrees, start, end, ruler) in ptolemaic_cases {
            let term = term_at(longitude(degrees), TermsScheme::Ptolemaic);
            assert_eq!(term.sign(), Sign::Aries, "at {degrees}");
            assert_eq!(term.start_degree(), start, "at {degrees}");
            assert_eq!(term.end_degree(), end, "at {degrees}");
            assert_eq!(term.ruler(), ruler, "at {degrees}");
        }
    }

    #[test]
    fn terms_cover_0_to_360_continuously_for_both_schemes() {
        for (scheme, table) in [
            (TermsScheme::Egyptian, &EGYPTIAN_TERMS),
            (TermsScheme::Ptolemaic, &PTOLEMAIC_TERMS),
        ] {
            let mut previous_end = 0.0;
            for (sign_index, sign) in SIGN_ORDER.iter().enumerate() {
                let sign_base = f64::from(sign_index as u32) * 30.0;
                for boundary in &table[sign_index] {
                    let start = f64::from(boundary.start_degree);
                    let end = f64::from(boundary.end_degree);
                    assert_eq!(start, previous_end, "{scheme:?} {sign:?}");
                    assert!(start < end, "{scheme:?} {sign:?}");
                    assert!(end <= 30.0, "{scheme:?} {sign:?}");
                    previous_end = end;

                    // Начало терма (точная граница) и точка внутри.
                    let at_start = term_at(longitude(sign_base + start), scheme);
                    let inside_degree = start + (end - start) / 2.0;
                    let inside = term_at(longitude(sign_base + inside_degree), scheme);
                    let before_end = term_at(longitude(sign_base + end - 0.0001), scheme);
                    for term in [at_start, inside, before_end] {
                        assert_eq!(term.sign(), *sign, "{scheme:?} sign {sign:?}");
                        assert_eq!(term.start_degree(), start, "{scheme:?} {sign:?}");
                        assert_eq!(term.end_degree(), end, "{scheme:?} {sign:?}");
                        assert_eq!(term.ruler(), boundary.ruler, "{scheme:?} {sign:?}");
                    }
                }
                assert_eq!(previous_end, 30.0, "{scheme:?} {sign:?}");
                previous_end = 0.0;
            }
        }
    }

    #[test]
    fn full_circle_boundaries() {
        // 0°, 30°, 359.999° etc. for terms.
        let at_zero = term_at(longitude(0.0), TermsScheme::Egyptian);
        assert_eq!(
            (at_zero.sign(), at_zero.start_degree(), at_zero.end_degree()),
            (Sign::Aries, 0.0, 6.0)
        );
        let at_30 = term_at(longitude(30.0), TermsScheme::Egyptian);
        assert_eq!(
            (at_30.sign(), at_30.start_degree(), at_30.end_degree()),
            (Sign::Taurus, 0.0, 8.0)
        );
        let at_359_999 = term_at(longitude(359.999), TermsScheme::Egyptian);
        assert_eq!(
            (
                at_359_999.sign(),
                at_359_999.start_degree(),
                at_359_999.end_degree()
            ),
            (Sign::Pisces, 28.0, 30.0)
        );

        let p_at_359_999 = term_at(longitude(359.999), TermsScheme::Ptolemaic);
        assert_eq!(
            (
                p_at_359_999.sign(),
                p_at_359_999.start_degree(),
                p_at_359_999.end_degree()
            ),
            (Sign::Pisces, 25.0, 30.0)
        );
    }

    #[test]
    fn decan_and_term_types_expose_invariants() {
        let decan = decan_at(longitude(359.999));
        assert!((1..=3).contains(&decan.index()));
        let term = term_at(longitude(0.0), TermsScheme::Ptolemaic);
        assert!(term.start_degree() < term.end_degree());
        assert!(term.end_degree() <= 30.0);
    }
}

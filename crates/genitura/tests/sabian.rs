//! Интеграционные тесты Сабианских градусов: экспорт через фасад/prelude,
//! границы и соглашение индексации, пользовательский источник текстов.

use genitura::prelude::*;

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

#[test]
fn sabian_degree_is_exported_and_indexes_correctly() {
    let cases = [
        (0.0, Sign::Aries, 0, 1, 1),
        (0.0 + 59.0 / 60.0, Sign::Aries, 0, 1, 1),
        (1.0, Sign::Aries, 1, 2, 2),
        (29.0 + 59.0 / 60.0, Sign::Aries, 29, 30, 30),
        (30.0, Sign::Taurus, 0, 1, 31),
        (30.0 + 59.0 / 60.0, Sign::Taurus, 0, 1, 31),
        (359.0 + 59.0 / 60.0, Sign::Pisces, 29, 30, 360),
    ];
    for (degrees, sign, degree_in_sign, degree_number, index) in cases {
        let degree = sabian_degree(longitude(degrees));
        assert_eq!(degree.sign(), sign, "at {degrees}");
        assert_eq!(degree.degree_in_sign(), degree_in_sign, "at {degrees}");
        assert_eq!(degree.degree_number(), degree_number, "at {degrees}");
        assert_eq!(degree.index(), index, "at {degrees}");
        assert_eq!(degree.longitude(), longitude(degrees));
    }
    assert_eq!(sabian_degree(longitude(360.0)).index(), 1);
}

#[test]
fn sabian_degree_covers_360_unique_indices() {
    let mut seen = std::collections::HashSet::new();
    for index in 0..360 {
        let degree = sabian_degree(longitude(f64::from(index) + 0.5));
        assert_eq!(degree.index(), (index + 1) as u16);
        assert!((1..=360).contains(&degree.index()));
        assert!(degree.degree_in_sign() <= 29);
        assert!((1..=30).contains(&degree.degree_number()));
        assert!(seen.insert(degree.index()));
    }
    assert_eq!(seen.len(), 360);
}

struct NoSymbols;
impl SabianSymbolSource for NoSymbols {
    fn symbol(&self, _degree: &SabianDegree) -> Option<&str> {
        None
    }
}

struct DummySource;
impl SabianSymbolSource for DummySource {
    fn symbol(&self, degree: &SabianDegree) -> Option<&str> {
        match degree.index() {
            1 => Some("placeholder for Aries 1"),
            31 => Some("placeholder for Taurus 1"),
            360 => Some("placeholder for Pisces 30"),
            _ => None,
        }
    }
}

#[test]
fn sabian_symbol_uses_external_source_without_builtin_texts() {
    assert_eq!(sabian_symbol(longitude(0.5), &NoSymbols), None);

    let source = DummySource;
    assert_eq!(
        sabian_symbol(longitude(0.0), &source),
        Some("placeholder for Aries 1")
    );
    assert_eq!(
        sabian_symbol(longitude(59.0 / 60.0), &source),
        Some("placeholder for Aries 1")
    );
    assert_eq!(
        sabian_symbol(longitude(30.0), &source),
        Some("placeholder for Taurus 1")
    );
    assert_eq!(
        sabian_symbol(longitude(359.5), &source),
        Some("placeholder for Pisces 30")
    );
    assert_eq!(sabian_symbol(longitude(15.0), &source), None);
}

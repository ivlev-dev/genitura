//! Интеграционные тесты йог (`yogas.rs`).

use genitura_core::{Body, ChartPoint, EclipticLongitude, Node, Sign};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};
use genitura_vedic::{
    Graha, LakshmiScheme, VedicChart, VedicOptions, YOGA_REPORT_SCHEMA_VERSION, YogaConnection,
    YogaConnectionOptions, YogaKind, YogaOptions, YogaReport, yogas,
};

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment() -> Moment {
    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn point_for(graha: Graha) -> ChartPoint {
    match graha {
        Graha::Sun => ChartPoint::Body(Body::Sun),
        Graha::Moon => ChartPoint::Body(Body::Moon),
        Graha::Mercury => ChartPoint::Body(Body::Mercury),
        Graha::Venus => ChartPoint::Body(Body::Venus),
        Graha::Mars => ChartPoint::Body(Body::Mars),
        Graha::Jupiter => ChartPoint::Body(Body::Jupiter),
        Graha::Saturn => ChartPoint::Body(Body::Saturn),
        Graha::Rahu => ChartPoint::Node(Node::MeanNorth),
        Graha::Ketu => ChartPoint::Node(Node::MeanSouth),
        other => panic!("unexpected graha {other:?}"),
    }
}

fn chart(lagna: f64, placements: &[(Graha, f64)]) -> VedicChart {
    let points: Vec<(ChartPoint, EclipticLongitude)> = placements
        .iter()
        .map(|&(graha, degrees)| (point_for(graha), longitude(degrees)))
        .collect();
    VedicChart::from_placements(moment(), longitude(lagna), &points, VedicOptions::default())
        .expect("chart")
}

fn assert_no_kind(report: &YogaReport, kind: YogaKind) {
    assert!(!report.has(kind), "unexpected {}: {report:?}", kind.name());
}

fn assert_has_kind(report: &YogaReport, kind: YogaKind) {
    assert!(report.has(kind), "missing {}: {report:?}", kind.name());
}

fn find_occurrence<'a>(
    report: &'a YogaReport,
    kind: YogaKind,
    grahas: &[Graha],
    houses: &[u8],
    connection: Option<YogaConnection>,
) -> &'a genitura_vedic::YogaOccurrence {
    report
        .occurrences_of(kind)
        .find(|yoga| {
            yoga.grahas() == grahas
                && yoga.houses() == houses
                && yoga.connection() == connection
        })
        .unwrap_or_else(|| panic!("occurrence not found: {kind:?} {grahas:?} {houses:?} {connection:?}; report={report:?}"))
}

#[test]
fn pancha_mahapurusha_present_absent_and_options() {
    let cases = [
        (Graha::Mars, 0.0, 0.0, YogaKind::Ruchaka), // Mars in Aries, lagna Aries
        (Graha::Mercury, 60.0, 60.0, YogaKind::Bhadra), // Mercury in Gemini, lagna Gemini
        (Graha::Jupiter, 240.0, 240.0, YogaKind::Hamsa), // Jupiter in Sagittarius, lagna Sagittarius
        (Graha::Venus, 30.0, 30.0, YogaKind::Malavya),   // Venus in Taurus, lagna Taurus
        (Graha::Saturn, 270.0, 270.0, YogaKind::Sasa),   // Saturn in Capricorn, lagna Capricorn
    ];
    for (graha, lagna, degrees, kind) in cases {
        let report = yogas(&chart(lagna, &[(graha, degrees)]), &YogaOptions::default()).unwrap();
        assert_has_kind(&report, kind);
        let occurrence = find_occurrence(&report, kind, &[graha], &[1], None);
        assert_eq!(occurrence.signs(), &[longitude(degrees).sign()]);
        assert!(!occurrence.description().is_empty());
    }

    // Экзальтация: Марс в Козероге (10-й дом от Овна).
    let exalted = chart(0.0, &[(Graha::Mars, 280.0)]);
    let report = yogas(&exalted, &YogaOptions::default()).unwrap();
    assert_has_kind(&report, YogaKind::Ruchaka);
    let no_exalt = YogaOptions::default().with_mahapurusha_include_exaltation(false);
    let report = yogas(&exalted, &no_exalt).unwrap();
    assert_no_kind(&report, YogaKind::Ruchaka);

    // Дебитация в кендре не даёт Махапурушу.
    let debilitated = chart(0.0, &[(Graha::Mars, 100.0)]); // Cancer, 4-й дом
    let report = yogas(&debilitated, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Ruchaka);

    // Не-кендра (5-й дом) не даёт Махапурушу, даже в собственном знаке.
    let trikona = chart(150.0, &[(Graha::Mars, 0.0)]); // Virgo lagna -> Aries 8th? actually house 8
    let report = yogas(&trikona, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Ruchaka);
}

#[test]
fn gajakesari_budhaditya_and_chandra_mangala() {
    // Gajakesari: Юпитер в 4-м от Луны (кендра).
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 0.0), (Graha::Jupiter, 90.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Gajakesari);
    let occurrence = find_occurrence(
        &report,
        YogaKind::Gajakesari,
        &[Graha::Moon, Graha::Jupiter],
        &[4],
        None,
    );
    assert_eq!(occurrence.signs(), &[Sign::Aries, Sign::Cancer]);

    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 0.0), (Graha::Jupiter, 120.0)]), // 5-й от Луны
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Gajakesari);

    // Budhaditya: Солнце и Меркурий в одном знаке.
    let uncombust = chart(0.0, &[(Graha::Sun, 0.0), (Graha::Mercury, 20.0)]);
    let report = yogas(&uncombust, &YogaOptions::default()).unwrap();
    assert_has_kind(&report, YogaKind::Budhaditya);
    let occurrence = find_occurrence(
        &report,
        YogaKind::Budhaditya,
        &[Graha::Sun, Graha::Mercury],
        &[1],
        None,
    );
    assert_eq!(occurrence.signs(), &[Sign::Aries]);

    // Сожжённый Меркурий (10° от Солнца): по умолчанию йоги нет, опция отмены — есть.
    let combust = chart(0.0, &[(Graha::Sun, 0.0), (Graha::Mercury, 10.0)]);
    let report = yogas(&combust, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Budhaditya);
    let relaxed = YogaOptions::default().with_budhaditya_require_uncombust_mercury(false);
    let report = yogas(&combust, &relaxed).unwrap();
    assert_has_kind(&report, YogaKind::Budhaditya);

    let different_signs = chart(0.0, &[(Graha::Sun, 0.0), (Graha::Mercury, 35.0)]);
    let report = yogas(&different_signs, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Budhaditya);

    // ChandraMangala: Луна и Марс в одном знаке.
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 10.0), (Graha::Mars, 25.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::ChandraMangala);
    let occurrence = find_occurrence(
        &report,
        YogaKind::ChandraMangala,
        &[Graha::Moon, Graha::Mars],
        &[1],
        None,
    );
    assert_eq!(occurrence.signs(), &[Sign::Aries]);

    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 10.0), (Graha::Mars, 35.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::ChandraMangala);
}

#[test]
fn moon_family_yogas_and_kemadruma_cancellation() {
    // Sunapha: Марс во 2-м от Луны (Луна в Близнецах, Марс в Раке).
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 60.0), (Graha::Mars, 90.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Sunapha);
    let occurrence = find_occurrence(&report, YogaKind::Sunapha, &[Graha::Mars], &[2], None);
    assert_eq!(occurrence.signs(), &[Sign::Cancer]);
    assert_no_kind(&report, YogaKind::Anapha);
    assert_no_kind(&report, YogaKind::Durudhura);
    assert_no_kind(&report, YogaKind::Kemadruma);

    // Anapha: Марс в 12-м от Луны.
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 60.0), (Graha::Mars, 30.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Anapha);
    find_occurrence(&report, YogaKind::Anapha, &[Graha::Mars], &[12], None);
    assert_no_kind(&report, YogaKind::Sunapha);
    assert_no_kind(&report, YogaKind::Durudhura);
    assert_no_kind(&report, YogaKind::Kemadruma);

    // Durudhura: и 2-й, и 12-й от Луны; отдельные Sunapha/Anapha не выдаются.
    let report = yogas(
        &chart(
            0.0,
            &[
                (Graha::Moon, 60.0),
                (Graha::Mars, 90.0),
                (Graha::Venus, 30.0),
            ],
        ),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Durudhura);
    find_occurrence(
        &report,
        YogaKind::Durudhura,
        &[Graha::Venus, Graha::Mars],
        &[2, 12],
        None,
    );
    assert_no_kind(&report, YogaKind::Sunapha);
    assert_no_kind(&report, YogaKind::Anapha);
    assert_no_kind(&report, YogaKind::Kemadruma);

    // Солнце не учитывается в Sunapha/Anapha, но и Kemadruma с ним
    // остаётся (Солнце во 2-м от Луны не отменяет йогу).
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 60.0), (Graha::Sun, 90.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Sunapha);
    assert_has_kind(&report, YogaKind::Kemadruma);

    // Kemadruma: Луна в Близнецах (3-й дом от Овна), других грах нет.
    let report = yogas(&chart(0.0, &[(Graha::Moon, 60.0)]), &YogaOptions::default()).unwrap();
    assert_has_kind(&report, YogaKind::Kemadruma);
    let occurrence = find_occurrence(&report, YogaKind::Kemadruma, &[Graha::Moon], &[3], None);
    assert_eq!(occurrence.signs(), &[Sign::Gemini]);
}

#[test]
fn kemadruma_cancellations_explicit() {
    // Луна в кендре от Лагны (Овен, Рак = 4-й дом) — отмена.
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 100.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Kemadruma);

    // Любая граха в кендре от Луны (Меркурий в 4-м от Луны в Близнецах).
    let report = yogas(
        &chart(0.0, &[(Graha::Moon, 60.0), (Graha::Mercury, 150.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Kemadruma);

    // Луна в собственном знаке (Рак), Лагна Дева (не кендра для Луны).
    let report = yogas(
        &chart(150.0, &[(Graha::Moon, 100.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Kemadruma);

    // Юпитер аспектирует знак Луны (Юпитер в Весах, 9-й аспект на Близнецы).
    let jupiter_aspect = chart(0.0, &[(Graha::Moon, 60.0), (Graha::Jupiter, 180.0)]);
    let report = yogas(&jupiter_aspect, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Kemadruma);
    // Та же карта без отмен даёт Kemadruma (Юпитер не во 2-м/12-м от Луны).
    let disabled = YogaOptions::default().with_kemadruma_cancellation(false);
    let report = yogas(&jupiter_aspect, &disabled).unwrap();
    assert_has_kind(&report, YogaKind::Kemadruma);
    let occurrence = report.occurrences_of(YogaKind::Kemadruma).next().unwrap();
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("disabled"))
    );

    // Узлы по умолчанию игнорируются; с include_nodes Раху в Раке
    // (2-й от Луны в Близнецах) даёт Sunapha и убирает Kemadruma.
    let nodes = chart(
        0.0,
        &[
            (Graha::Moon, 60.0),
            (Graha::Rahu, 90.0),
            (Graha::Ketu, 270.0),
        ],
    );
    let report = yogas(&nodes, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Sunapha);
    assert_has_kind(&report, YogaKind::Kemadruma);
    let with_nodes = YogaOptions::default().with_include_nodes(true);
    let report = yogas(&nodes, &with_nodes).unwrap();
    assert_has_kind(&report, YogaKind::Sunapha);
    assert_no_kind(&report, YogaKind::Kemadruma);
}

#[test]
fn sun_family_vesi_vasi_ubhayachari() {
    // Vesi: Меркурий во 2-м от Солнца.
    let report = yogas(
        &chart(0.0, &[(Graha::Sun, 0.0), (Graha::Mercury, 40.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Vesi);
    find_occurrence(&report, YogaKind::Vesi, &[Graha::Mercury], &[2], None);
    assert_no_kind(&report, YogaKind::Vasi);
    assert_no_kind(&report, YogaKind::Ubhayachari);

    // Vasi: Меркурий в 12-м от Солнца.
    let report = yogas(
        &chart(0.0, &[(Graha::Sun, 0.0), (Graha::Mercury, 340.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Vasi);
    find_occurrence(&report, YogaKind::Vasi, &[Graha::Mercury], &[12], None);
    assert_no_kind(&report, YogaKind::Vesi);
    assert_no_kind(&report, YogaKind::Ubhayachari);

    // Ubhayachari: и 2-й, и 12-й.
    let report = yogas(
        &chart(
            0.0,
            &[
                (Graha::Sun, 0.0),
                (Graha::Mercury, 40.0),
                (Graha::Venus, 340.0),
            ],
        ),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_has_kind(&report, YogaKind::Ubhayachari);
    find_occurrence(
        &report,
        YogaKind::Ubhayachari,
        &[Graha::Mercury, Graha::Venus],
        &[2, 12],
        None,
    );
    assert_no_kind(&report, YogaKind::Vesi);
    assert_no_kind(&report, YogaKind::Vasi);

    // Луна не учитывается в Vesi/Vasi.
    let report = yogas(
        &chart(0.0, &[(Graha::Sun, 0.0), (Graha::Moon, 40.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Vesi);
    assert_no_kind(&report, YogaKind::Vasi);
    assert_no_kind(&report, YogaKind::Ubhayachari);

    // Узлы игнорируются по умолчанию, но включаются опцией include_nodes.
    let nodes = chart(
        0.0,
        &[(Graha::Sun, 0.0), (Graha::Rahu, 40.0), (Graha::Ketu, 220.0)],
    );
    let report = yogas(&nodes, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Vesi);
    let report = yogas(&nodes, &YogaOptions::default().with_include_nodes(true)).unwrap();
    assert_has_kind(&report, YogaKind::Vesi);
}

#[test]
fn raja_yoga_conjunction_aspect_exchange_and_options() {
    // Соединение: Луна (упр. 4) и Солнце (упр. 5) в одном знаке.
    let conjunction = chart(0.0, &[(Graha::Moon, 120.0), (Graha::Sun, 120.0)]);
    let report = yogas(&conjunction, &YogaOptions::default()).unwrap();
    assert_has_kind(&report, YogaKind::RajaYoga);
    let occurrence = find_occurrence(
        &report,
        YogaKind::RajaYoga,
        &[Graha::Sun, Graha::Moon],
        &[4, 5],
        Some(YogaConnection::Conjunction),
    );
    assert_eq!(occurrence.signs(), &[Sign::Leo]);

    let no_conjunction = YogaOptions::default()
        .with_raja_connections(YogaConnectionOptions::new().with_conjunction(false));
    let report = yogas(&conjunction, &no_conjunction).unwrap();
    assert_no_kind(&report, YogaKind::RajaYoga);

    // Взаимный аспект: Венера (упр. 7) в Овне и Юпитер (упр. 9) в Весах.
    let aspect = chart(0.0, &[(Graha::Venus, 0.0), (Graha::Jupiter, 180.0)]);
    let report = yogas(&aspect, &YogaOptions::default()).unwrap();
    find_occurrence(
        &report,
        YogaKind::RajaYoga,
        &[Graha::Venus, Graha::Jupiter],
        &[7, 9],
        Some(YogaConnection::MutualAspect),
    );
    let no_aspect = YogaOptions::default()
        .with_raja_connections(YogaConnectionOptions::new().with_mutual_aspect(false));
    let report = yogas(&aspect, &no_aspect).unwrap();
    // Обмена здесь нет (знаки Венера/Юпитер не совпадают с домами 9/7).
    assert_no_kind(&report, YogaKind::RajaYoga);
    let no_global_aspects = YogaOptions::default().with_include_aspects(false);
    let report = yogas(&aspect, &no_global_aspects).unwrap();
    assert_no_kind(&report, YogaKind::RajaYoga);

    // Обмен: Луна (упр. 4) в Льве (знак 5-го), Солнце (упр. 5) в Раке (знак 4-го).
    let exchange = chart(0.0, &[(Graha::Moon, 120.0), (Graha::Sun, 100.0)]);
    let report = yogas(&exchange, &YogaOptions::default()).unwrap();
    find_occurrence(
        &report,
        YogaKind::RajaYoga,
        &[Graha::Sun, Graha::Moon],
        &[4, 5],
        Some(YogaConnection::Exchange),
    );
    let no_exchange = YogaOptions::default()
        .with_raja_connections(YogaConnectionOptions::new().with_exchange(false));
    let report = yogas(&exchange, &no_exchange).unwrap();
    assert_no_kind(&report, YogaKind::RajaYoga);

    // Один управитель для кендры и триконы (йогакарака) не выдаётся.
    let same_lord = chart(90.0, &[(Graha::Mars, 0.0)]); // Cancer lagna: Mars rules 5 & 10
    let report = yogas(&same_lord, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::RajaYoga);
}

#[test]
fn dhana_yoga_connections() {
    // Соединение: Венера (упр. 2) и Сатурн (упр. 11) вместе.
    let report = yogas(
        &chart(0.0, &[(Graha::Venus, 40.0), (Graha::Saturn, 50.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    find_occurrence(
        &report,
        YogaKind::DhanaYoga,
        &[Graha::Venus, Graha::Saturn],
        &[2, 11],
        Some(YogaConnection::Conjunction),
    );

    // Обмен: Солнце (упр. 5) в Стрельце (9-й), Юпитер (упр. 9) во Льве (5-й).
    let exchange = chart(0.0, &[(Graha::Sun, 240.0), (Graha::Jupiter, 120.0)]);
    let report = yogas(&exchange, &YogaOptions::default()).unwrap();
    find_occurrence(
        &report,
        YogaKind::DhanaYoga,
        &[Graha::Sun, Graha::Jupiter],
        &[5, 9],
        Some(YogaConnection::Exchange),
    );

    // Взаимный аспект: Венера (упр. 2) и Юпитер (упр. 9) в противоположных знаках.
    let aspect = chart(0.0, &[(Graha::Venus, 0.0), (Graha::Jupiter, 180.0)]);
    let report = yogas(&aspect, &YogaOptions::default()).unwrap();
    find_occurrence(
        &report,
        YogaKind::DhanaYoga,
        &[Graha::Venus, Graha::Jupiter],
        &[2, 9],
        Some(YogaConnection::MutualAspect),
    );

    // Все типы связи можно отключить.
    let disabled = YogaOptions::default().with_dhana_connections(
        YogaConnectionOptions::new()
            .with_conjunction(false)
            .with_mutual_aspect(false)
            .with_exchange(false),
    );
    let report = yogas(&exchange, &disabled).unwrap();
    assert_no_kind(&report, YogaKind::DhanaYoga);
}

#[test]
fn viparita_raja_yoga_variants_and_association() {
    // Harsha: управитель 6-го (Меркурий) в 6-м доме (Дева), Лагна Овен.
    let report = yogas(
        &chart(0.0, &[(Graha::Mercury, 160.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::ViparitaRajaYoga,
        &[Graha::Mercury],
        &[6],
        None,
    );
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("Harsha"))
    );
    assert_eq!(occurrence.signs(), &[Sign::Virgo]);

    // Sarala: управитель 8-го (Марс) в 8-м доме (Скорпион).
    let report = yogas(
        &chart(0.0, &[(Graha::Mars, 220.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::ViparitaRajaYoga,
        &[Graha::Mars],
        &[8],
        None,
    );
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("Sarala"))
    );

    // Vimala: управитель 12-го (Юпитер) в 12-м доме (Рыбы).
    let report = yogas(
        &chart(0.0, &[(Graha::Jupiter, 340.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::ViparitaRajaYoga,
        &[Graha::Jupiter],
        &[12],
        None,
    );
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("Vimala"))
    );

    // Ассоциация: Меркурий (упр. 6) в Скорпионе (8-й), Марс (упр. 8) в Деве (6-й).
    let association = chart(0.0, &[(Graha::Mercury, 220.0), (Graha::Mars, 160.0)]);
    let report = yogas(&association, &YogaOptions::default()).unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::ViparitaRajaYoga,
        &[Graha::Mercury, Graha::Mars],
        &[6, 8],
        Some(YogaConnection::Exchange),
    );
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("association"))
    );
    let no_assoc = YogaOptions::default().with_viparita_include_associations(false);
    let report = yogas(&association, &no_assoc).unwrap();
    assert!(
        report
            .occurrences_of(YogaKind::ViparitaRajaYoga)
            .all(|yoga| yoga.connection().is_none())
    );

    // Нет дустхана-положений — нет йоги.
    let report = yogas(
        &chart(0.0, &[(Graha::Mercury, 0.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::ViparitaRajaYoga);
}

#[test]
fn amala_yoga_from_lagna_and_moon_and_nodes() {
    // 10-й от Овна — Козерог; Юпитер там — благотворный.
    let lagna = chart(0.0, &[(Graha::Jupiter, 280.0)]);
    let report = yogas(&lagna, &YogaOptions::default()).unwrap();
    let occurrence = find_occurrence(&report, YogaKind::Amala, &[Graha::Jupiter], &[10], None);
    assert_eq!(occurrence.signs(), &[Sign::Capricorn]);
    assert!(occurrence.description().contains("Lagna"));

    // Вредитель в 10-м (Солнце) обнуляет Amala.
    let with_malefic = chart(0.0, &[(Graha::Jupiter, 280.0), (Graha::Sun, 290.0)]);
    let report = yogas(&with_malefic, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Amala);

    // 10-й от Луны в Близнецах — Рыбы; Венера там — благотворная.
    let from_moon = chart(0.0, &[(Graha::Moon, 60.0), (Graha::Venus, 340.0)]);
    let report = yogas(&from_moon, &YogaOptions::default()).unwrap();
    let occurrence = find_occurrence(&report, YogaKind::Amala, &[Graha::Venus], &[10], None);
    assert_eq!(occurrence.signs(), &[Sign::Pisces]);
    assert!(occurrence.description().contains("Moon"));

    // Пустой 10-й — нет йоги.
    let report = yogas(
        &chart(0.0, &[(Graha::Mars, 280.0)]),
        &YogaOptions::default(),
    )
    .unwrap();
    assert_no_kind(&report, YogaKind::Amala);

    // Раху в 10-м: по умолчанию узел игнорируется, с include_nodes — вредитель.
    let nodes = chart(0.0, &[(Graha::Jupiter, 280.0), (Graha::Rahu, 280.0)]);
    let report = yogas(&nodes, &YogaOptions::default()).unwrap();
    assert_has_kind(&report, YogaKind::Amala);
    let report = yogas(&nodes, &YogaOptions::default().with_include_nodes(true)).unwrap();
    assert_no_kind(&report, YogaKind::Amala);
}

#[test]
fn saraswati_yoga_positions_and_jupiter_dignity() {
    // Все трое в 4-м доме (Рак), Юпитер экзальтирован.
    let good = chart(
        0.0,
        &[
            (Graha::Mercury, 95.0),
            (Graha::Venus, 100.0),
            (Graha::Jupiter, 110.0),
        ],
    );
    let report = yogas(&good, &YogaOptions::default()).unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::Saraswati,
        &[Graha::Mercury, Graha::Venus, Graha::Jupiter],
        &[4],
        None,
    );
    assert_eq!(occurrence.signs(), &[Sign::Cancer]);

    // Юпитер в нейтральном для себя знаке (Козерог, 10-й дом): без
    // требования достоинства йога есть, с требованием — нет.
    let neutral_jupiter = chart(
        0.0,
        &[
            (Graha::Mercury, 275.0),
            (Graha::Venus, 280.0),
            (Graha::Jupiter, 285.0),
        ],
    );
    let report = yogas(&neutral_jupiter, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Saraswati);
    let relaxed = YogaOptions::default().with_saraswati_require_jupiter_dignity(false);
    let report = yogas(&neutral_jupiter, &relaxed).unwrap();
    assert_has_kind(&report, YogaKind::Saraswati);

    // Неподходящий дом (3-й, Близнецы) — нет йоги даже без требования достоинства.
    let wrong_house = chart(
        0.0,
        &[
            (Graha::Mercury, 65.0),
            (Graha::Venus, 70.0),
            (Graha::Jupiter, 75.0),
        ],
    );
    let report = yogas(&wrong_house, &relaxed).unwrap();
    assert_no_kind(&report, YogaKind::Saraswati);
}

#[test]
fn lakshmi_yoga_schemes() {
    // Phaladeepika: Лагна Лев (5-й дом Лев); 9-й дом — Овен (Марс),
    // Марс в Овне (свой, 9-й дом), Венера в Тельце (свой, 10-й дом).
    let phaladeepika = chart(120.0, &[(Graha::Mars, 0.0), (Graha::Venus, 35.0)]);
    let report = yogas(&phaladeepika, &YogaOptions::default()).unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::Lakshmi,
        &[Graha::Venus, Graha::Mars],
        &[9, 10],
        None,
    );
    assert!(occurrence.description().contains("Phaladeepika"));
    assert_eq!(occurrence.signs(), &[Sign::Aries, Sign::Taurus]);

    // Без Венеры Phaladeepika не срабатывает, BPHS-схема — срабатывает.
    let no_venus = chart(120.0, &[(Graha::Mars, 0.0)]);
    let report = yogas(&no_venus, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Lakshmi);
    let bphs = YogaOptions::default().with_lakshmi_scheme(LakshmiScheme::Bphs36);
    let report = yogas(&no_venus, &bphs).unwrap();
    // В Bphs36 нужна кендра; Марс в Овне — 9-й дом от Льва, не кендра.
    assert_no_kind(&report, YogaKind::Lakshmi);

    // Bphs36: Лагна Овен, 9-й управитель Юпитер в Раке (4-й дом, экзальтация).
    let bphs_good = chart(0.0, &[(Graha::Jupiter, 95.0)]);
    let report = yogas(&bphs_good, &bphs).unwrap();
    let occurrence = find_occurrence(&report, YogaKind::Lakshmi, &[Graha::Jupiter], &[4], None);
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("Lagna lord"))
    );
    // Phaladeepika требует Венеру — её нет.
    let report = yogas(&bphs_good, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Lakshmi);

    // Венера не в своем/экзальтированном знаке — Phaladeepika не срабатывает.
    let weak_venus = chart(120.0, &[(Graha::Mars, 0.0), (Graha::Venus, 0.0)]);
    let report = yogas(&weak_venus, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Lakshmi);
}

#[test]
fn chatussagara_yoga_kendras_and_all_planets_option() {
    let four_kendras = chart(
        0.0,
        &[
            (Graha::Mars, 10.0),    // 1-й дом Овен
            (Graha::Moon, 100.0),   // 4-й дом Рак
            (Graha::Venus, 190.0),  // 7-й дом Весы
            (Graha::Saturn, 280.0), // 10-й дом Козерог
        ],
    );
    let report = yogas(&four_kendras, &YogaOptions::default()).unwrap();
    let occurrence = find_occurrence(
        &report,
        YogaKind::Chatussagara,
        &[Graha::Moon, Graha::Venus, Graha::Mars, Graha::Saturn],
        &[1, 4, 7, 10],
        None,
    );
    assert_eq!(
        occurrence.signs(),
        &[Sign::Aries, Sign::Cancer, Sign::Libra, Sign::Capricorn]
    );

    // Одна кендра пуста — нет йоги.
    let three_kendras = chart(
        0.0,
        &[
            (Graha::Mars, 10.0),
            (Graha::Moon, 100.0),
            (Graha::Venus, 190.0),
        ],
    );
    let report = yogas(&three_kendras, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::Chatussagara);

    // Меркурий вне кендры: базовая модель йогу видит, строгая — нет.
    let extra_outside = chart(
        0.0,
        &[
            (Graha::Mars, 10.0),
            (Graha::Moon, 100.0),
            (Graha::Venus, 190.0),
            (Graha::Saturn, 280.0),
            (Graha::Mercury, 65.0), // 3-й дом Близнецы
        ],
    );
    let report = yogas(&extra_outside, &YogaOptions::default()).unwrap();
    assert_has_kind(&report, YogaKind::Chatussagara);
    let strict = YogaOptions::default().with_chatussagara_require_all_planets_in_kendras(true);
    let report = yogas(&extra_outside, &strict).unwrap();
    assert_no_kind(&report, YogaKind::Chatussagara);
}

#[test]
fn kala_sarpa_yoga_geometry_options_and_strict_axis() {
    let enabled = YogaOptions::default().with_include_kala_sarpa(true);
    let first_half = chart(
        0.0,
        &[
            (Graha::Sun, 10.0),
            (Graha::Moon, 20.0),
            (Graha::Mercury, 30.0),
            (Graha::Venus, 40.0),
            (Graha::Mars, 50.0),
            (Graha::Jupiter, 60.0),
            (Graha::Saturn, 70.0),
            (Graha::Rahu, 0.0),
            (Graha::Ketu, 180.0),
        ],
    );
    // По умолчанию йога выключена.
    let report = yogas(&first_half, &YogaOptions::default()).unwrap();
    assert_no_kind(&report, YogaKind::KalaSarpa);

    let report = yogas(&first_half, &enabled).unwrap();
    let occurrence = report
        .occurrences_of(YogaKind::KalaSarpa)
        .next()
        .expect("kala sarpa");
    assert_eq!(occurrence.grahas().len(), 7);
    assert!(occurrence.description().contains("Rahu-to-Ketu"));
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("modern/disputed"))
    );
    assert!(
        occurrence
            .notes()
            .iter()
            .any(|note| note.contains("Lagna not checked"))
    );

    // Все во второй половине (Кету → Раху).
    let second_half = chart(
        0.0,
        &[
            (Graha::Sun, 190.0),
            (Graha::Moon, 200.0),
            (Graha::Mercury, 210.0),
            (Graha::Venus, 220.0),
            (Graha::Mars, 230.0),
            (Graha::Jupiter, 240.0),
            (Graha::Saturn, 250.0),
            (Graha::Rahu, 0.0),
            (Graha::Ketu, 180.0),
        ],
    );
    let report = yogas(&second_half, &enabled).unwrap();
    let occurrence = report
        .occurrences_of(YogaKind::KalaSarpa)
        .next()
        .expect("kala sarpa");
    assert!(occurrence.description().contains("Ketu-to-Rahu"));

    // Одна граха на другой стороне — нет йоги.
    let split = chart(
        0.0,
        &[
            (Graha::Sun, 10.0),
            (Graha::Moon, 20.0),
            (Graha::Mercury, 30.0),
            (Graha::Venus, 40.0),
            (Graha::Mars, 50.0),
            (Graha::Jupiter, 60.0),
            (Graha::Saturn, 200.0),
            (Graha::Rahu, 0.0),
            (Graha::Ketu, 180.0),
        ],
    );
    let report = yogas(&split, &enabled).unwrap();
    assert_no_kind(&report, YogaKind::KalaSarpa);

    // Планета точно на оси (совпадает с Раху) отклоняется.
    let on_axis = chart(
        0.0,
        &[
            (Graha::Sun, 10.0),
            (Graha::Moon, 20.0),
            (Graha::Mercury, 30.0),
            (Graha::Venus, 40.0),
            (Graha::Mars, 50.0),
            (Graha::Jupiter, 60.0),
            (Graha::Saturn, 0.0),
            (Graha::Rahu, 0.0),
            (Graha::Ketu, 180.0),
        ],
    );
    let report = yogas(&on_axis, &enabled).unwrap();
    assert_no_kind(&report, YogaKind::KalaSarpa);

    // Без узлов йога не определяется.
    let no_nodes = chart(
        0.0,
        &[
            (Graha::Sun, 10.0),
            (Graha::Moon, 20.0),
            (Graha::Mercury, 30.0),
            (Graha::Venus, 40.0),
            (Graha::Mars, 50.0),
            (Graha::Jupiter, 60.0),
            (Graha::Saturn, 70.0),
        ],
    );
    let report = yogas(&no_nodes, &enabled).unwrap();
    assert_no_kind(&report, YogaKind::KalaSarpa);
}

#[test]
fn report_determinism_options_and_accessors() {
    let rich = chart(
        0.0,
        &[
            (Graha::Mars, 280.0),    // Ruchaka (10-й дом, экзальтация)
            (Graha::Sun, 95.0),      // Budhaditya: Солнце и Меркурий в Раке,
            (Graha::Mercury, 115.0), // разделение 20° > 14° (не сожжён)
            (Graha::Venus, 35.0),    // 2-й дом
            (Graha::Saturn, 190.0),  // 7-й дом (Весы)
        ],
    );
    let options = YogaOptions::new()
        .with_mahapurusha_include_exaltation(true)
        .with_mahapurusha_include_moolatrikona(true)
        .with_budhaditya_require_uncombust_mercury(true)
        .with_kemadruma_cancellation(true)
        .with_include_nodes(false)
        .with_include_aspects(true)
        .with_viparita_include_associations(true)
        .with_saraswati_require_jupiter_dignity(true)
        .with_lakshmi_scheme(LakshmiScheme::Phaladeepika)
        .with_chatussagara_require_all_planets_in_kendras(false)
        .with_include_kala_sarpa(false);
    assert_eq!(options, YogaOptions::default());
    let first = yogas(&rich, &options).unwrap();
    let second = yogas(&rich, &options).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.schema_version(), YOGA_REPORT_SCHEMA_VERSION);
    assert_eq!(first.options(), options);
    assert_eq!(first.occurrences().len(), first.len());
    assert_eq!(first.iter().count(), first.len());
    assert!(!first.is_empty());
    assert_has_kind(&first, YogaKind::Ruchaka);
    assert_has_kind(&first, YogaKind::Budhaditya);
    // Порядок kinds монотонен.
    for pair in first.occurrences().windows(2) {
        assert!(pair[0].kind() <= pair[1].kind());
    }
    for yoga in first.iter() {
        assert!(!yoga.description().is_empty());
        assert!(yoga.grahas().windows(2).all(|pair| pair[0] < pair[1]));
        assert!(yoga.houses().windows(2).all(|pair| pair[0] < pair[1]));
        assert!(yoga.signs().windows(2).all(|pair| pair[0] < pair[1]));
    }
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let value_json = serde_json::to_value(value).expect("serialize");
        let back: T = serde_json::from_value(value_json).expect("deserialize");
        assert_eq!(&back, value);
    }

    fn rich_chart() -> VedicChart {
        chart(
            0.0,
            &[
                (Graha::Mars, 280.0),
                (Graha::Sun, 95.0),
                (Graha::Mercury, 115.0),
                (Graha::Venus, 35.0),
                (Graha::Saturn, 190.0),
            ],
        )
    }

    #[test]
    fn yoga_serde_roundtrip() {
        assert_roundtrip(&YogaOptions::default());
        let options = YogaOptions::new()
            .with_mahapurusha_include_exaltation(false)
            .with_mahapurusha_include_moolatrikona(false)
            .with_budhaditya_require_uncombust_mercury(false)
            .with_kemadruma_cancellation(false)
            .with_include_nodes(true)
            .with_include_aspects(false)
            .with_raja_connections(
                YogaConnectionOptions::new()
                    .with_conjunction(false)
                    .with_exchange(false),
            )
            .with_dhana_connections(
                YogaConnectionOptions::new()
                    .with_mutual_aspect(false)
                    .with_exchange(false),
            )
            .with_viparita_include_associations(false)
            .with_viparita_connections(YogaConnectionOptions::new().with_conjunction(false))
            .with_saraswati_require_jupiter_dignity(false)
            .with_lakshmi_scheme(LakshmiScheme::Bphs36)
            .with_chatussagara_require_all_planets_in_kendras(true)
            .with_include_kala_sarpa(true);
        assert_roundtrip(&options);
        assert_roundtrip(&YogaConnectionOptions::new().with_conjunction(false));
        assert_roundtrip(&LakshmiScheme::Phaladeepika);
        assert_roundtrip(&LakshmiScheme::Bphs36);
        for kind in YogaKind::ALL {
            assert_roundtrip(&kind);
            assert!(!kind.name().is_empty());
        }
        for connection in [
            YogaConnection::Conjunction,
            YogaConnection::MutualAspect,
            YogaConnection::Exchange,
        ] {
            assert_roundtrip(&connection);
            assert!(!connection.name().is_empty());
        }

        let report = yogas(&rich_chart(), &YogaOptions::default()).expect("report");
        assert!(report.len() >= 2);
        assert_roundtrip(&report);
        for occurrence in report.iter() {
            assert_roundtrip(occurrence);
        }

        // Options negative JSON.
        let base = serde_json::to_value(YogaOptions::default()).unwrap();
        for (key, bad) in [
            ("include_nodes", json!("yes")),
            ("lahshmi_scheme", json!("Unknown")),
            ("lakshmi_scheme", json!("Unknown")),
            ("extra", json!(1)),
        ] {
            let mut value = base.clone();
            value[key] = bad;
            assert!(
                serde_json::from_value::<YogaOptions>(value).is_err(),
                "options field {key} should be rejected"
            );
        }

        // Report negative JSON.
        let report_value = serde_json::to_value(&report).unwrap();
        let mut value = report_value.clone();
        value["schema_version"] = json!(0);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["schema_version"] = json!(2);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["extra"] = json!(1);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value: Value = report_value.clone();
        value.as_object_mut().unwrap().remove("options");
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        let occurrences = value["occurrences"].as_array_mut().unwrap();
        occurrences.reverse();
        if occurrences.len() >= 2 {
            assert!(serde_json::from_value::<YogaReport>(value).is_err());
        }

        let mut value = report_value.clone();
        let occurrences = value["occurrences"].as_array_mut().unwrap();
        let duplicate = occurrences[0].clone();
        occurrences.push(duplicate);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["kind"] = json!("UnknownYoga");
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["description"] = json!("");
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["extra"] = json!(true);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        // Нарушения порядка/дублей grahas, houses, signs.
        let mut value = report_value.clone();
        value["occurrences"][0]["grahas"] = json!(["Moon", "Sun"]);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["grahas"] = json!(["Sun", "Sun"]);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["houses"] = json!([10, 4]);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["houses"] = json!([0]);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value.clone();
        value["occurrences"][0]["signs"] = json!(["Taurus", "Aries"]);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());

        let mut value = report_value;
        value["occurrences"][0]["signs"] = json!(["Aries", "Aries"]);
        assert!(serde_json::from_value::<YogaReport>(value).is_err());
    }

    #[test]
    fn yoga_report_schema_version_constant() {
        assert_eq!(YOGA_REPORT_SCHEMA_VERSION, 1);
    }
}

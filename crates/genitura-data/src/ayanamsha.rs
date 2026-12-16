//! Якорные значения айанамш на эпоху J2000.0 TT с происхождением.
//!
//! В v0.1 поддерживаются пять моделей [`genitura_core::Ayanamsha`]:
//! Лахири, Фаган–Брэдли, Раман, Кришнамурти и Юктешвар. Для каждой модели
//! хранится одно **среднее** (без нутации) значение на J2000.0 TT
//! (`JD 2451545.0 TT`). Накопление прецессии от J2000 к дате и добавление
//! нутации для «истинной» айанамши выполняет `genitura-chart::ayanamsha`.
//!
//! Происхождение (см. `crates/genitura-data/PROVENANCE.md`):
//! * значения воспроизведены Swiss Ephemeris 2.10.04 (сверено с
//!   `swetest`/`pyswisseph` 2.10.03) и зафиксированы в
//!   `docs/conventions/astronomy.md` §4.2 (таблица «J2000 TT mean»,
//!   снято 2026-12-16);
//! * определения моделей и их особенности (`prec_offset` Newcomb/IAU 1976
//!   у Рамана, Кришнамурти и Юктешвара; ID 1 против ID 46/45/27) описаны
//!   в `docs/conventions/astronomy.md` §4.2–4.3.
//!
//! Таблицы Swiss Ephemeris не копируются: хранятся только пять якорных
//! чисел с явным источником; прецессия и нутация считаются собственными
//! моделями IAU 2006 (P03) / IAU 2000B.

use genitura_core::Ayanamsha;

/// Эпоха якорей: J2000.0 TT, `JD 2451545.0 TT`.
pub const AYANAMSHA_ANCHOR_EPOCH_TT_JD: f64 = 2_451_545.0;

/// Строковое обозначение эпохи якорей.
pub const AYANAMSHA_ANCHOR_EPOCH: &str = "J2000.0 TT";

/// Строковое обозначение модели прецессии для накопления айанамши.
pub const AYANAMSHA_PRECESSION_MODEL: &str = "IAU 2006 (P03), mean ecliptic of J2000";

/// Строковое обозначение модели нутации для истинной айанамши.
pub const AYANAMSHA_NUTATION_MODEL: &str = "IAU 2000B (77 terms)";

/// Дата снятия якорных значений (ISO 8601).
pub const AYANAMSHA_RETRIEVED: &str = "2026-12-16";

/// Общий источник якорных значений (J2000 TT mean).
pub const AYANAMSHA_SOURCE: &str =
    "docs/conventions/astronomy.md §4.2 (Swiss Ephemeris 2.10.04, 2026-12-16)";

/// Якорное среднее значение айанамши одной модели на J2000.0 TT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AyanamshaAnchor {
    /// Модель айанамши.
    pub model: Ayanamsha,
    /// Средняя айанамша на [`AYANAMSHA_ANCHOR_EPOCH_TT_JD`] в градусах
    /// `[0, 360)` (без нутации).
    pub mean_degrees: f64,
    /// Происхождение значения (источник, версия, дата снятия).
    pub source: &'static str,
}

/// Якорные значения всех моделей v0.1 на J2000.0 TT (средние, без нутации).
///
/// Значения переведены из градусов/минут/секунд таблицы
/// `docs/conventions/astronomy.md` §4.2:
/// * Lahiri — 23°51′25.5324″;
/// * FaganBradley — 24°44′25.0799″;
/// * Raman — 22°24′38.8476″;
/// * Krishnamurti — 23°45′36.8640″;
/// * Yukteshwar — 22°28′43.6908″.
pub const AYANAMSHA_ANCHORS: [AyanamshaAnchor; 5] = [
    AyanamshaAnchor {
        model: Ayanamsha::Lahiri,
        mean_degrees: 23.857_092_333_333_334,
        source: "docs/conventions/astronomy.md §4.2: Lahiri (Swiss ID 1, ICRC 1955/1956); Swiss Ephemeris 2.10.04, снято 2026-12-16",
    },
    AyanamshaAnchor {
        model: Ayanamsha::FaganBradley,
        mean_degrees: 24.740_299_972_222_225,
        source: "docs/conventions/astronomy.md §4.2: Fagan/Bradley (Swiss ID 0, Synetic Vernal Point); Swiss Ephemeris 2.10.04, снято 2026-12-16",
    },
    AyanamshaAnchor {
        model: Ayanamsha::Raman,
        mean_degrees: 22.410_791,
        source: "docs/conventions/astronomy.md §4.2: Raman (Swiss ID 3, J1900 21°00′52″); Swiss Ephemeris 2.10.04, снято 2026-12-16",
    },
    AyanamshaAnchor {
        model: Ayanamsha::Krishnamurti,
        mean_degrees: 23.760_24,
        source: "docs/conventions/astronomy.md §4.2: Krishnamurti (Swiss ID 5, J1900 22°21′50″); Swiss Ephemeris 2.10.04, снято 2026-12-16",
    },
    AyanamshaAnchor {
        model: Ayanamsha::Yukteshwar,
        mean_degrees: 22.478_803,
        source: "docs/conventions/astronomy.md §4.2: Yukteshwar (Swiss ID 7, J1900 21°04′56″); Swiss Ephemeris 2.10.04, снято 2026-12-16",
    },
];

/// Возвращает якорь модели на J2000.0 TT или `None` для неизвестной
/// (будущей) модели `#[non_exhaustive]` перечисления.
#[must_use]
pub fn ayanamsha_anchor(model: Ayanamsha) -> Option<AyanamshaAnchor> {
    AYANAMSHA_ANCHORS
        .iter()
        .copied()
        .find(|anchor| anchor.model == model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_v1_models_have_anchor_within_first_revolution() {
        for model in [
            Ayanamsha::Lahiri,
            Ayanamsha::Raman,
            Ayanamsha::Krishnamurti,
            Ayanamsha::FaganBradley,
            Ayanamsha::Yukteshwar,
        ] {
            let anchor = ayanamsha_anchor(model).expect("anchor for v0.1 model");
            assert_eq!(anchor.model, model);
            assert!(anchor.mean_degrees.is_finite());
            assert!((0.0..360.0).contains(&anchor.mean_degrees));
            assert!(!anchor.source.is_empty());
        }
    }

    #[test]
    fn anchors_match_documented_j2000_values() {
        let expected = [
            (Ayanamsha::Lahiri, 23.0 + 51.0 / 60.0 + 25.5324 / 3600.0),
            (
                Ayanamsha::FaganBradley,
                24.0 + 44.0 / 60.0 + 25.0799 / 3600.0,
            ),
            (Ayanamsha::Raman, 22.0 + 24.0 / 60.0 + 38.8476 / 3600.0),
            (
                Ayanamsha::Krishnamurti,
                23.0 + 45.0 / 60.0 + 36.8640 / 3600.0,
            ),
            (Ayanamsha::Yukteshwar, 22.0 + 28.0 / 60.0 + 43.6908 / 3600.0),
        ];
        for (model, degrees) in expected {
            let anchor = ayanamsha_anchor(model).expect("anchor for v0.1 model");
            assert!(
                (anchor.mean_degrees - degrees).abs() < 1e-12,
                "{model:?}: {} vs {degrees}",
                anchor.mean_degrees
            );
        }
    }
}

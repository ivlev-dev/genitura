//! `genitura` — офлайн-библиотека расчёта астрологических карт с
//! воспроизводимым происхождением результата.
//!
//! Единственный публичный фасад workspace. Доступны типы предметного ядра,
//! контракт [`Ephemeris`], типизированные шкалы времени и API этап M1
//! (`CivilDateTime`, `TimeZone`/`TzId`/`FixedOffset`, `AmbiguityPolicy`,
//! `Moment`, `DeltaT`), а также айанамши ([`ayanamsha_value`],
//! [`mean_ayanamsha_value`]) и таблицы ([`decan_at`], [`term_at`]) этапа M4.
//! Алгоритмы эфемерид, астрономии, домов и сборки карты подключаются на
//! следующих этапах.
//!
//! # Пример: ядро
//!
//! ```
//! use genitura::prelude::*;
//!
//! let longitude = EclipticLongitude::from_degrees(370.0).unwrap();
//! assert_eq!(longitude.degrees(), 10.0);
//! assert_eq!(longitude.sign(), Sign::Aries);
//!
//! let points = PointSet::default_chart();
//! assert!(points.contains(EphemerisPoint::Body(Body::Sun)));
//! assert!(!points.contains(EphemerisPoint::Body(Body::Pluto)));
//! ```
//!
//! # Пример: локальное время Москвы и LMT
//!
//! ```
//! use genitura::prelude::*;
//!
//! let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00").unwrap();
//! let moscow = TimeZone::Iana(TzId::new("Europe/Moscow").unwrap());
//! let moment = Moment::from_local(civil, moscow, None, AmbiguityPolicy::default()).unwrap();
//! assert_eq!(moment.resolution().kind(), ResolutionKind::Unambiguous);
//! assert_eq!(moment.resolution().utc_offset_seconds(), Some(3 * 3600));
//! // 12:30 UTC+3 = 09:30 UTC.
//! let utc_civil = CivilDateTime::new(2024, 7, 15, 9, 30, 0).unwrap();
//! let expected_utc = utc_civil.julian_date();
//! assert!((moment.utc().to_jd() - expected_utc).abs() < 1e-6);
//!
//! // LMT для Москвы (37.6173° в.д.): UT1 = local − 37.6173°/15° часов.
//! let lat = GeographicLatitude::from_degrees(55.7558).unwrap();
//! let lon = GeographicLongitude::from_degrees(37.6173).unwrap();
//! let observer = Observer::new(lat, lon, 0.0).unwrap();
//! let lmt = Moment::from_local(civil, TimeZone::Lmt, Some(&observer), AmbiguityPolicy::default()).unwrap();
//! assert_eq!(lmt.resolution().kind(), ResolutionKind::Lmt);
//! assert_eq!(lmt.resolution().utc_offset_seconds(), None);
//! assert!((lmt.ut1().to_jd() - (civil.julian_date() - 37.6173 / 360.0)).abs() < 1e-9);
//! ```
//!
//! # Пример: айанамша, деканы и термины
//!
//! ```
//! use genitura::prelude::*;
//!
//! let j2000 = JulianDate::<Tt>::from_jd(2_451_545.0).unwrap();
//! let ayanamsha = ayanamsha_value(Ayanamsha::Lahiri, j2000).unwrap();
//! assert!((ayanamsha.degrees() - (23.0 + 51.0 / 60.0 + 11.6008 / 3600.0)).abs() < 1e-4);
//!
//! let longitude = EclipticLongitude::from_degrees(10.5).unwrap();
//! let decan = decan_at(longitude);
//! assert_eq!(decan.sign(), Sign::Aries);
//! assert_eq!(decan.index(), 2);
//! assert_eq!(decan.ruler(), ClassicalPlanet::Sun);
//!
//! let term = term_at(longitude, TermsScheme::Egyptian);
//! assert_eq!(term.ruler(), ClassicalPlanet::Venus);
//! assert_eq!((term.start_degree(), term.end_degree()), (6.0, 12.0));
//! ```

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura requires the `std` feature; no_std is not supported in v0.1");

pub use genitura_chart::{ayanamsha_value, decan_at, mean_ayanamsha_value, term_at};
pub use genitura_core::*;
pub use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
pub use genitura_time::{
    AmbiguityPolicy, CivilDateTime, DeltaT, FixedOffset, FoldChoice, GapChoice, Moment,
    ResolutionKind, TimeResolution, TimeZone, TzId, civil_from_julian_date, days_in_month, delta_t,
    is_leap_year, julian_date_from_civil,
};

// Фиксируем зависимость DAG фасада уже на этапе M0.
use genitura_astro as _;

/// Предметные типы-значения, инварианты, ошибки и предупреждения.
pub mod core {
    pub use genitura_core::*;
}

/// Шкалы времени и календарные типы.
pub mod time {
    pub use genitura_time::*;
}

/// Трейт [`Ephemeris`] и типы контракта сырого эфемеридного слоя.
pub mod ephemeris {
    pub use genitura_ephemeris::*;
}

pub mod astro {
    //! Астрономические преобразования и модели.
    //!
    //! Публичные функции и типы появятся на этапах M3–M5.
}

/// Сборка натальной карты и производных представлений.
pub mod chart {
    pub use genitura_chart::*;
}

/// Адаптер Octant (включается фичей `octant`).
#[cfg(feature = "octant")]
pub mod octant {
    //! Публичный адаптер `OctantEphemeris` появится на этапе M2.
}

/// Часто используемые типы и трейты.
pub mod prelude {
    pub use crate::{
        Accuracy, AmbiguityPolicy, Aspect, AspectKind, AspectOptions, Ayanamsha, AyanamshaValue,
        BarycentricState, Body, BodyInfo, ChartOptions, ChartPoint, CivilDateTime, ClassicalPlanet,
        Decan, DeltaT, DeltaTSource, EclipticLatitude, EclipticLongitude, Ephemeris,
        EphemerisPoint, Error, FixedOffset, FoldChoice, GapChoice, GeographicLatitude,
        GeographicLongitude, HouseFallback, HouseNumber, HouseOptions, HouseSystem, Houses,
        JulianDate, LilithKind, LotKind, Moment, Motion, Node, Observer, PointPosition, PointSet,
        PositionFrame, PositionOrigin, Positions, Provenance, ResolutionKind, Sign, Tdb, Term,
        TermsScheme, TimeError, TimeResolution, TimeScale, TimeZone, Tt, TzId, Ut1, Utc,
        ValidityWindow, Warning, Zodiac, ayanamsha_value, decan_at, mean_ayanamsha_value, term_at,
    };
}

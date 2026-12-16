//! `genitura` — офлайн-библиотека расчёта астрологических карт с
//! воспроизводимым происхождением результата.
//!
//! Единственный публичный фасад workspace. Доступны типы предметного ядра,
//! контракт [`Ephemeris`], типизированные шкалы времени и API этапа M1
//! (`CivilDateTime`, `TimeZone`/`TzId`/`FixedOffset`, `AmbiguityPolicy`,
//! `Moment`, `DeltaT`). Алгоритмы эфемерид, астрономии, домов и сборки карты
//! подключаются на следующих этапах.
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

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura requires the `std` feature; no_std is not supported in v0.1");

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
        BarycentricState, Body, BodyInfo, ChartOptions, ChartPoint, CivilDateTime, DeltaT,
        DeltaTSource, EclipticLatitude, EclipticLongitude, Ephemeris, EphemerisPoint, Error,
        FixedOffset, FoldChoice, GapChoice, GeographicLatitude, GeographicLongitude, HouseFallback,
        HouseNumber, HouseOptions, HouseSystem, Houses, JulianDate, LilithKind, LotKind, Moment,
        Motion, Node, Observer, PointPosition, PointSet, PositionFrame, PositionOrigin, Positions,
        Provenance, ResolutionKind, Sign, Tdb, TimeError, TimeResolution, TimeScale, TimeZone, Tt,
        TzId, Ut1, Utc, ValidityWindow, Warning, Zodiac,
    };
}

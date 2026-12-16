//! `genitura` — офлайн-библиотека расчёта астрологических карт с
//! воспроизводимым происхождением результата.
//!
//! Единственный публичный фасад workspace. На этапе M0 доступны типы
//! предметного ядра, контракт [`Ephemeris`] и типизированные шкалы времени;
//! алгоритмы расчёта времени, эфемерид, астрономии, домов и сборки карты
//! подключаются на следующих этапах.
//!
//! # Пример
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

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura requires the `std` feature; no_std is not supported in v0.1");

pub use genitura_core::*;
pub use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};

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
        Accuracy, Aspect, AspectKind, AspectOptions, Ayanamsha, AyanamshaValue, BarycentricState,
        Body, BodyInfo, ChartOptions, ChartPoint, EclipticLatitude, EclipticLongitude, Ephemeris,
        EphemerisPoint, Error, GeographicLatitude, GeographicLongitude, HouseFallback, HouseNumber,
        HouseOptions, HouseSystem, Houses, JulianDate, LilithKind, LotKind, Motion, Node, Observer,
        PointPosition, PointSet, PositionFrame, PositionOrigin, Positions, Provenance, Sign, Tdb,
        TimeScale, Tt, Ut1, Utc, ValidityWindow, Warning, Zodiac,
    };
}

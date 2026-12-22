//! Предметные типы-значения, инварианты, ошибки и предупреждения `genitura`.
//!
//! Крейт не зависит от внешних библиотек и не содержит алгоритмов расчёта
//! времени, эфемерид, астрономии или домов. Публичный контракт v0.1
//! формируется фасадом `genitura`; этот крейт является внутренним.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura requires the `std` feature; no_std is not supported in v0.1");

mod aspects;
mod error;
mod houses;
mod observer;
mod options;
mod points;
mod positions;
mod provenance;
mod selena;
mod tables;
mod time_scale;
mod units;
mod warning;

pub use aspects::{
    Aspect, AspectKind, AspectOptions, DEFAULT_ORB_BINOVILE_DEG, DEFAULT_ORB_BIQUINTILE_DEG,
    DEFAULT_ORB_CONJUNCTION_DEG, DEFAULT_ORB_DECILE_DEG, DEFAULT_ORB_NOVILE_DEG,
    DEFAULT_ORB_OPPOSITION_DEG, DEFAULT_ORB_QUINCUNX_DEG, DEFAULT_ORB_QUINDECILE_DEG,
    DEFAULT_ORB_QUINTILE_DEG, DEFAULT_ORB_SEMISEPTILE_DEG, DEFAULT_ORB_SEMISEXTILE_DEG,
    DEFAULT_ORB_SEMISQUARE_DEG, DEFAULT_ORB_SEPTILE_DEG, DEFAULT_ORB_SESQUIQUADRATE_DEG,
    DEFAULT_ORB_SEXTILE_DEG, DEFAULT_ORB_SQUARE_DEG, DEFAULT_ORB_TREDECILE_DEG,
    DEFAULT_ORB_TRINE_DEG, DEFAULT_ORB_TRISEPTILE_DEG, DEFAULT_ORB_VIGINTILE_DEG,
};
pub use error::{
    DataError, EphemerisError, Error, HouseError, HouseUndefinedReason, InputError, ObserverError,
    RangeError, TimeError,
};
pub use houses::{HouseFallback, HouseNumber, HouseOptions, HouseSystem, Houses};
pub use observer::{Observer, WGS84_FLATTENING, WGS84_SEMI_MAJOR_AXIS_M};
pub use options::ChartOptions;
pub use points::{
    Body, ChartAngle, ChartPoint, EphemerisPoint, LilithKind, LotKind, Motion, Node, PointSet,
    PositionFrame,
};
pub use positions::{PointPosition, PositionOrigin, Positions};
pub use provenance::{EphemerisInfo, ModelVersions, Provenance};
pub use selena::{
    SELENA_DEFAULT_EPOCH_JD_TT, SELENA_DEFAULT_LONGITUDE_AT_EPOCH_DEG, SELENA_DEFAULT_PERIOD_DAYS,
    SelenaConvention,
};
pub use tables::{ClassicalPlanet, Decan, Term, TermsScheme};
pub use time_scale::{JulianDate, Tdb, TimeScale, Tt, Ut1, Utc};
pub use units::{
    Ayanamsha, AyanamshaValue, DraconicNode, EclipticLatitude, EclipticLongitude,
    GeographicLatitude, GeographicLongitude, Sign, Zodiac,
};
pub use warning::{DeltaTSource, Warning};

#[cfg(feature = "serde")]
#[doc(hidden)]
pub mod serde_helpers {
    //! Внутренние помощники serde для обязательных nullable-полей.

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    /// Поле, которое обязано присутствовать в JSON (как значение или `null`).
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct RequiredOption<T>(pub Option<T>);

    impl<T: Serialize> Serialize for RequiredOption<T> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match &self.0 {
                Some(value) => serializer.serialize_some(value),
                None => serializer.serialize_none(),
            }
        }
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum RequiredOptionProxy<T> {
        Null(()),
        Some(T),
    }

    impl<'de, T: Deserialize<'de>> Deserialize<'de> for RequiredOption<T> {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let proxy = RequiredOptionProxy::<T>::deserialize(deserializer)?;
            Ok(match proxy {
                RequiredOptionProxy::Null(()) => Self(None),
                RequiredOptionProxy::Some(value) => Self(Some(value)),
            })
        }
    }
}

#[cfg(test)]
mod tests;

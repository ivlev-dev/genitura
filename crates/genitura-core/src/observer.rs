//! Наблюдатель на эллипсоиде WGS84.

use std::fmt;

use crate::error::{Error, ObserverError};
use crate::units::{GeographicLatitude, GeographicLongitude};

/// Большая полуось эллипсоида WGS84 в метрах.
pub const WGS84_SEMI_MAJOR_AXIS_M: f64 = 6_378_137.0;
/// Сжатие эллипсоида WGS84.
pub const WGS84_FLATTENING: f64 = 1.0 / 298.257_223_563;

const MAX_ELEVATION_M: f64 = 1_000_000.0;

/// Геодезические координаты наблюдателя на эллипсоиде WGS84.
///
/// `Debug` намеренно редактирует координаты и высоту, чтобы случайное
/// логирование не раскрывало данные рождения.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ObserverRaw", into = "ObserverRaw")
)]
pub struct Observer {
    latitude: GeographicLatitude,
    longitude: GeographicLongitude,
    elevation_m: f64,
}

impl fmt::Debug for Observer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Observer")
            .field("location", &"<redacted>")
            .finish()
    }
}

impl Observer {
    /// Создаёт наблюдателя, проверяя высоту над эллипсоидом.
    ///
    /// Широта и долгота уже валидированы своими типами. Высота должна быть
    /// конечной и лежать в `[-1_000_000, 1_000_000]` метров.
    pub fn new(
        latitude: GeographicLatitude,
        longitude: GeographicLongitude,
        elevation_m: f64,
    ) -> Result<Self, Error> {
        if !elevation_m.is_finite() || elevation_m.abs() > MAX_ELEVATION_M {
            return Err(Error::Observer(ObserverError::ElevationOutOfRange));
        }
        let elevation_m = if elevation_m == 0.0 { 0.0 } else { elevation_m };
        Ok(Self {
            latitude,
            longitude,
            elevation_m,
        })
    }

    /// Геодезическая широта.
    pub fn latitude(&self) -> GeographicLatitude {
        self.latitude
    }

    /// Географическая долгота (восток положительный).
    pub fn longitude(&self) -> GeographicLongitude {
        self.longitude
    }

    /// Высота над эллипсоидом в метрах.
    pub fn elevation_m(&self) -> f64 {
        self.elevation_m
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ObserverRaw {
    latitude: GeographicLatitude,
    longitude: GeographicLongitude,
    elevation_m: f64,
}

#[cfg(feature = "serde")]
impl From<Observer> for ObserverRaw {
    fn from(observer: Observer) -> Self {
        Self {
            latitude: observer.latitude,
            longitude: observer.longitude,
            elevation_m: observer.elevation_m,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ObserverRaw> for Observer {
    type Error = Error;

    fn try_from(raw: ObserverRaw) -> Result<Self, Self::Error> {
        Observer::new(raw.latitude, raw.longitude, raw.elevation_m)
    }
}

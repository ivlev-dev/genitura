//! Типизированные маркеры шкал времени и конечное юлианское число.
//!
//! Низкоуровневые типы шкал размещены в `genitura-core`, чтобы контракт
//! [`crate::EphemerisError`] и сигнатуры других крейтов могли ссылаться на
//! [`JulianDate`] без нарушения DAG workspace. Алгоритмы календаря, часовых
//! поясов и преобразований шкал живут в `genitura-time`.

use std::fmt;
use std::marker::PhantomData;

use crate::error::{Error, InputError};

mod sealed {
    pub trait Sealed {}
}

/// Запечатанный маркер шкалы времени.
pub trait TimeScale: sealed::Sealed + Copy + 'static {}

/// Всемирное координированное время (непрерывная гражданская шкала).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Utc;

/// Земное время.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tt;

/// Динамическое барицентрическое время (эпоха сырых эфемерид).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tdb;

/// Всемирное время UT1 (используется для звёздного времени и LMT).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ut1;

impl sealed::Sealed for Utc {}
impl sealed::Sealed for Tt {}
impl sealed::Sealed for Tdb {}
impl sealed::Sealed for Ut1 {}

impl TimeScale for Utc {}
impl TimeScale for Tt {}
impl TimeScale for Tdb {}
impl TimeScale for Ut1 {}

/// Конечное юлианское число в шкале `S`.
pub struct JulianDate<S: TimeScale> {
    jd: f64,
    scale: PhantomData<fn() -> S>,
}

impl<S: TimeScale> JulianDate<S> {
    /// Создаёт JD из конечного числа; `NaN` и бесконечности отклоняются.
    pub fn from_jd(jd: f64) -> Result<Self, Error> {
        if !jd.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "julian_date",
            }));
        }
        Ok(Self {
            jd: if jd == 0.0 { 0.0 } else { jd },
            scale: PhantomData,
        })
    }

    /// Возвращает юлианское число.
    pub fn to_jd(self) -> f64 {
        self.jd
    }
}

impl<S: TimeScale> Clone for JulianDate<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: TimeScale> Copy for JulianDate<S> {}

impl<S: TimeScale> fmt::Debug for JulianDate<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("JulianDate").field(&self.jd).finish()
    }
}

impl<S: TimeScale> PartialEq for JulianDate<S> {
    fn eq(&self, other: &Self) -> bool {
        self.jd == other.jd
    }
}

impl<S: TimeScale> PartialOrd for JulianDate<S> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.jd.partial_cmp(&other.jd)
    }
}

#[cfg(feature = "serde")]
impl<S: TimeScale> serde::Serialize for JulianDate<S> {
    fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
        serializer.serialize_f64(self.jd)
    }
}

#[cfg(feature = "serde")]
impl<'de, S: TimeScale> serde::Deserialize<'de> for JulianDate<S> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let jd = f64::deserialize(deserializer)?;
        JulianDate::from_jd(jd).map_err(serde::de::Error::custom)
    }
}

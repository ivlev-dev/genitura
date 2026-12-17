//! Горизонтальные координаты: азимут (от севера по часовой стрелке,
//! `[0, 360)`) и геометрическая высота (`[-90, 90]`, без рефракции).

use genitura_core::{Body, Error, InputError, Observer};
use genitura_ephemeris::Ephemeris;
use genitura_time::Moment;

use crate::apparent::apparent_ecliptic_instant;
use crate::epoch::Epoch;
use crate::frames::ecliptic_to_equatorial;
use crate::math::{
    DEG_TO_RAD, RAD_TO_DEG, Spherical, cartesian_to_spherical, clear_negative_zero,
    normalize_radians, require_finite_value, spherical_to_cartesian, wrap_radians_pi,
};
use crate::precession::true_obliquity_iau2006;
use crate::sidereal::sidereal_time_at;
use crate::topocentric::validate_observer;

/// Горизонтальные координаты: азимут от севера по часовой стрелке и
/// геометрическая (без рефракции) высота.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "HorizontalPositionRaw", into = "HorizontalPositionRaw")
)]
pub struct HorizontalPosition {
    azimuth_deg: f64,
    altitude_deg: f64,
}

impl HorizontalPosition {
    /// Создаёт горизонтальные координаты, проверяя конечность и диапазоны.
    pub fn new(azimuth_deg: f64, altitude_deg: f64) -> Result<Self, Error> {
        require_finite_value(azimuth_deg, "horizontal.azimuth_deg")?;
        require_finite_value(altitude_deg, "horizontal.altitude_deg")?;
        if !(-90.0..=90.0).contains(&altitude_deg) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "horizontal.altitude_deg",
            }));
        }
        let normalized = azimuth_deg.rem_euclid(360.0);
        let azimuth_deg = if normalized.is_finite() && normalized > 0.0 && normalized < 360.0 {
            normalized
        } else {
            0.0
        };
        Ok(Self {
            azimuth_deg: clear_negative_zero(azimuth_deg),
            altitude_deg: clear_negative_zero(altitude_deg),
        })
    }

    /// Азимут в градусах, `[0, 360)`, от севера по часовой стрелке.
    #[must_use]
    pub fn azimuth_deg(self) -> f64 {
        self.azimuth_deg
    }

    /// Геометрическая высота в градусах, `[-90, 90]`.
    #[must_use]
    pub fn altitude_deg(self) -> f64 {
        self.altitude_deg
    }
}

/// Горизонтальные координаты и часовой угол видимого топоцентрического центра
/// тела (для внутренних итерационных поисков событий горизонта).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HorizontalGeometry {
    pub(crate) position: HorizontalPosition,
    pub(crate) hour_angle_rad: f64,
}

/// Горизонтальные координаты видимого топоцентрического центра тела и его
/// часовой угол `LST − α` в `(-π, π]`.
pub(crate) fn horizontal_geometry_at(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    observer: &Observer,
    body: Body,
) -> Result<HorizontalGeometry, Error> {
    validate_observer(observer)?;
    let (longitude, latitude, _) =
        apparent_ecliptic_instant(ephemeris, epoch, Some(observer), body)?;
    let lon_rad = longitude.degrees() * DEG_TO_RAD;
    let lat_rad = latitude.degrees() * DEG_TO_RAD;
    let spherical = Spherical::new(1.0, lon_rad, lat_rad)?;
    let ecliptic_vec = spherical_to_cartesian(spherical);
    let eps_true = true_obliquity_iau2006(epoch.tt())?;
    let equatorial_vec = ecliptic_to_equatorial(ecliptic_vec, eps_true)?;
    let equatorial = cartesian_to_spherical(equatorial_vec)?;
    let ra = equatorial.longitude_rad();
    let dec = equatorial.latitude_rad();

    let sidereal = sidereal_time_at(epoch.ut1(), epoch.tt())?;
    let lst = sidereal.local_sidereal_radians(observer.longitude().degrees())?;
    let hour_angle = wrap_radians_pi(lst - ra)?;

    let phi = observer.latitude().degrees() * DEG_TO_RAD;
    let (sin_phi, cos_phi) = phi.sin_cos();
    let (sin_dec, cos_dec) = dec.sin_cos();
    let (sin_h, cos_h) = hour_angle.sin_cos();

    let sin_altitude = (sin_phi * sin_dec + cos_phi * cos_dec * cos_h).clamp(-1.0, 1.0);
    let altitude_rad = sin_altitude.asin();
    let east = -cos_dec * sin_h;
    let north = sin_dec * cos_phi - cos_dec * sin_phi * cos_h;
    let azimuth_rad = normalize_radians(east.atan2(north))?;
    let position = HorizontalPosition::new(azimuth_rad * RAD_TO_DEG, altitude_rad * RAD_TO_DEG)?;
    Ok(HorizontalGeometry {
        position,
        hour_angle_rad: hour_angle,
    })
}

/// Горизонтальные координаты видимого топоцентрического центра тела на момент
/// `epoch` (геометрическая высота без рефракции).
pub fn horizontal_position_at(
    ephemeris: &dyn Ephemeris,
    epoch: Epoch,
    observer: &Observer,
    body: Body,
) -> Result<HorizontalPosition, Error> {
    Ok(horizontal_geometry_at(ephemeris, epoch, observer, body)?.position)
}

/// Горизонтальные координаты видимого топоцентрического центра тела для
/// разрешённого [`Moment`] (геометрическая высота без рефракции).
pub fn horizontal_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    observer: &Observer,
    body: Body,
) -> Result<HorizontalPosition, Error> {
    horizontal_position_at(ephemeris, Epoch::from_moment(moment)?, observer, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizontal_position_validates_ranges() {
        let p = HorizontalPosition::new(-0.0, -0.0).unwrap();
        assert_eq!(p.azimuth_deg(), 0.0);
        assert_eq!(p.altitude_deg(), 0.0);
        assert!(p.azimuth_deg().is_sign_positive());
        assert!(p.altitude_deg().is_sign_positive());
        let p = HorizontalPosition::new(370.0, 10.0).unwrap();
        assert!((p.azimuth_deg() - 10.0).abs() < 1e-12);
        assert!(HorizontalPosition::new(0.0, 91.0).is_err());
        assert!(HorizontalPosition::new(0.0, -91.0).is_err());
        assert!(HorizontalPosition::new(f64::NAN, 0.0).is_err());
        assert!(HorizontalPosition::new(0.0, f64::INFINITY).is_err());
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HorizontalPositionRaw {
    azimuth_deg: f64,
    altitude_deg: f64,
}

#[cfg(feature = "serde")]
impl From<HorizontalPosition> for HorizontalPositionRaw {
    fn from(position: HorizontalPosition) -> Self {
        Self {
            azimuth_deg: position.azimuth_deg,
            altitude_deg: position.altitude_deg,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<HorizontalPositionRaw> for HorizontalPosition {
    type Error = Error;

    fn try_from(raw: HorizontalPositionRaw) -> Result<Self, Self::Error> {
        HorizontalPosition::new(raw.azimuth_deg, raw.altitude_deg)
    }
}

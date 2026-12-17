//! Вращение Земли и звёздное время: ERA (IAU 2000), GMST (IAU 2006),
//! GAST = GMST + уравнение равноденствий, LST = GAST + восточная долгота.
//!
//! Формулы:
//! * ERA — Capitaine, Guinot & McCarthy (2000), A&A 355, 398; IERS
//!   Conventions 2010, гл. 5; численная схема с разбиением JD на части,
//!   как в SOFA/ERFA `era00`;
//! * GMST IAU 2006 — Capitaine, Wallace & Chapront (2005), A&A 432, 355;
//!   согласована с прецессией P03 (`docs/conventions/astronomy.md` §1.5);
//! * уравнение равноденствий: `Δψ · cos ε_true` (допущение зафиксировано:
//!   комплементарные члены порядка ≤0.003″ опущены; при целевой точности
//!   1″ это допустимо, остаточное расхождение с `GAST — GMST` SOFA
//!   составляет ~0.002–0.003″).

use genitura_core::{Error, JulianDate, Observer, Tt, Ut1};
use genitura_time::Moment;

use crate::epoch::validate_tt_range;
use crate::math::{
    ARCSEC_TO_RAD, DAYS_PER_JULIAN_CENTURY, JD_J2000, TAU, clear_negative_zero, normalize_radians,
    require_finite_value,
};
use crate::nutation::{Nutation, nutation_iau2000b};
use crate::precession::true_obliquity_iau2006;

/// Earth Rotation Angle (IAU 2000) для момента UT1, радианы в `[0, 2π)`.
pub fn earth_rotation_angle(ut1: JulianDate<Ut1>) -> Result<f64, Error> {
    let jd = ut1.to_jd();
    // Разбиение на две части, как в SOFA iauEra00: минимизирует потерю
    // точности при вычитании целой части J2000.
    let dj1 = JD_J2000;
    let dj2 = jd - JD_J2000;
    let (d1, d2) = if dj1 < dj2 { (dj1, dj2) } else { (dj2, dj1) };
    let t = d1 + (d2 - JD_J2000);
    let f = (d1 % 1.0) + (d2 % 1.0);
    let theta = TAU * (f + 0.779_057_273_264_0 + 0.002_737_811_911_354_48 * t);
    normalize_radians(theta)
}

/// Greenwich Mean Sidereal Time (IAU 2006) для UT1 и TT, радианы в `[0, 2π)`.
pub fn gmst_iau2006(ut1: JulianDate<Ut1>, tt: JulianDate<Tt>) -> Result<f64, Error> {
    validate_tt_range(tt)?;
    let era = earth_rotation_angle(ut1)?;
    let t = (tt.to_jd() - JD_J2000) / DAYS_PER_JULIAN_CENTURY;
    let polynomial_arcsec = 0.014_506
        + (4_612.156_534
            + (1.391_581_7 + (-0.000_000_44 + (-0.000_029_956 + (-0.000_000_036_8) * t) * t) * t)
                * t)
            * t;
    normalize_radians(era + polynomial_arcsec * ARCSEC_TO_RAD)
}

/// Уравнение равноденствий в принятом приближении `Δψ · cos ε_true`, радианы.
pub(crate) fn equation_of_equinoxes_approx(nutation: Nutation, true_obliquity_rad: f64) -> f64 {
    nutation.delta_psi_rad() * true_obliquity_rad.cos()
}

/// GAST по уже вычисленным GMST, нутации и истинной наклонности.
pub(crate) fn gast_from_parts(
    gmst_rad: f64,
    nutation: Nutation,
    true_obliquity_rad: f64,
) -> Result<f64, Error> {
    normalize_radians(gmst_rad + equation_of_equinoxes_approx(nutation, true_obliquity_rad))
}

/// Greenwich Apparent Sidereal Time (IAU 2006 GMST + нутация IAU 2000B),
/// радианы в `[0, 2π)`.
pub fn gast_iau2006(ut1: JulianDate<Ut1>, tt: JulianDate<Tt>) -> Result<f64, Error> {
    let gmst = gmst_iau2006(ut1, tt)?;
    let nutation = nutation_iau2000b(tt)?;
    let eps_true = true_obliquity_iau2006(tt)?;
    gast_from_parts(gmst, nutation, eps_true)
}

/// Звёздное время Гринвича (GAST) в градусах, `[0, 360)`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SiderealTimeRaw", into = "SiderealTimeRaw")
)]
pub struct SiderealTime {
    gast_deg: f64,
}

impl SiderealTime {
    /// Создаёт значение из радиан, нормализуя в `[0, 360)`.
    pub fn from_gast_radians(gast_rad: f64) -> Result<Self, Error> {
        require_finite_value(gast_rad, "sidereal_time.gast_rad")?;
        let gast_deg = crate::math::normalize_degrees_360(
            normalize_radians(gast_rad)? * crate::math::RAD_TO_DEG,
        )?;
        Ok(Self {
            gast_deg: clear_negative_zero(gast_deg),
        })
    }

    /// GAST в градусах, `[0, 360)`.
    #[must_use]
    pub fn gast_degrees(self) -> f64 {
        self.gast_deg
    }

    /// GAST в радианах, `[0, 2π)`.
    #[must_use]
    pub fn gast_radians(self) -> f64 {
        self.gast_deg * crate::math::DEG_TO_RAD
    }

    /// Местное звёздное время (LST = GAST + восточная долгота), градусы
    /// в `[0, 360)`.
    pub fn local_sidereal_degrees(self, east_longitude_deg: f64) -> Result<f64, Error> {
        require_finite_value(east_longitude_deg, "sidereal_time.east_longitude_deg")?;
        let local = self.gast_deg + east_longitude_deg;
        let normalized = local.rem_euclid(360.0);
        let normalized = if normalized.is_finite() && normalized > 0.0 && normalized < 360.0 {
            normalized
        } else {
            0.0
        };
        Ok(clear_negative_zero(normalized))
    }

    /// Местное звёздное время (LST) в радианах, `[0, 2π)`.
    pub fn local_sidereal_radians(self, east_longitude_deg: f64) -> Result<f64, Error> {
        let degrees = self.local_sidereal_degrees(east_longitude_deg)?;
        Ok(degrees * crate::math::DEG_TO_RAD)
    }
}

/// Звёздное время Гринвича (GAST) по явным шкалам UT1 и TT.
///
/// Для вызовов с разрешённым [`Moment`] используйте [`sidereal_time`].
pub fn sidereal_time_at(ut1: JulianDate<Ut1>, tt: JulianDate<Tt>) -> Result<SiderealTime, Error> {
    let gast = gast_iau2006(ut1, tt)?;
    SiderealTime::from_gast_radians(gast)
}

/// Звёздное время Гринвича (GAST) для разрешённого [`Moment`].
///
/// Использует UT1 (вращение Земли) и TT (нутация и прецессия).
pub fn sidereal_time(moment: &Moment) -> Result<SiderealTime, Error> {
    sidereal_time_at(moment.ut1(), moment.tt())
}

/// ARMC = LST = GAST + восточная долгота, градусы `[0, 360)`.
pub fn armc_degrees(
    ut1: JulianDate<Ut1>,
    tt: JulianDate<Tt>,
    east_longitude_deg: f64,
) -> Result<f64, Error> {
    require_finite_value(east_longitude_deg, "armc.east_longitude_deg")?;
    let sid = sidereal_time_at(ut1, tt)?;
    sid.local_sidereal_degrees(east_longitude_deg)
}

/// Местное звёздное время LST = GAST + восточная долгота, градусы `[0, 360)`.
pub fn local_sidereal_time(moment: &Moment, east_longitude_deg: f64) -> Result<f64, Error> {
    require_finite_value(east_longitude_deg, "sidereal_time.east_longitude_deg")?;
    sidereal_time(moment)?.local_sidereal_degrees(east_longitude_deg)
}

/// ARMC (Right Ascension of the Medium Coeli) = LST наблюдателя, градусы
/// `[0, 360)`.
pub fn armc(moment: &Moment, observer: &Observer) -> Result<f64, Error> {
    local_sidereal_time(moment, observer.longitude().degrees())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::ARCSEC_TO_RAD;

    fn ut1(jd: f64) -> JulianDate<Ut1> {
        JulianDate::from_jd(jd).unwrap()
    }

    fn tt(jd: f64) -> JulianDate<Tt> {
        JulianDate::from_jd(jd).unwrap()
    }

    #[test]
    fn sidereal_time_example_2000_01_01_noon() {
        // Swiss Ephemeris 2.10.04, 2000-01-01 12:00 UT, Greenwich:
        // ARMC = 280°27′25.4608″ = 280.457072444...°, ΔT = 63.828915 с.
        let jd_ut1 = 2_451_545.0;
        let jd_tt = jd_ut1 + 63.828_915 / 86_400.0;
        let sid = sidereal_time_at(ut1(jd_ut1), tt(jd_tt)).unwrap();
        let expected = 280.0 + 27.0 / 60.0 + 25.4608 / 3600.0;
        let diff_arcsec = (sid.gast_degrees() - expected).abs() * 3600.0;
        assert!(
            diff_arcsec < 0.01,
            "GAST={} deg, expected={} deg, diff={} arcsec",
            sid.gast_degrees(),
            expected,
            diff_arcsec
        );
        let armc = armc_degrees(ut1(jd_ut1), tt(jd_tt), 0.0).unwrap();
        assert!((armc - sid.gast_degrees()).abs() < 1e-12);
        let local = armc_degrees(ut1(jd_ut1), tt(jd_tt), 151.2093).unwrap();
        let diff = (local - armc - 151.2093).rem_euclid(360.0);
        assert!(diff < 1e-10 || (360.0 - diff) < 1e-10);
    }

    #[test]
    fn era_matches_iau_formula_at_j2000() {
        let era = earth_rotation_angle(ut1(JD_J2000)).unwrap();
        let expected = TAU * 0.779_057_273_264_0;
        assert!((era - expected).abs() < 1e-14);
    }

    #[test]
    fn sidereal_time_rejects_out_of_range_and_non_finite() {
        assert!(sidereal_time_at(ut1(2_451_545.0), tt(2_598_007.5)).is_err());
        assert!(JulianDate::<Ut1>::from_jd(f64::NAN).is_err());
        let sid = sidereal_time_at(ut1(JD_J2000), tt(JD_J2000)).unwrap();
        assert!(sid.local_sidereal_degrees(f64::NAN).is_err());
        assert!((sid.gast_radians() / ARCSEC_TO_RAD - sid.gast_degrees() * 3600.0).abs() < 1e-6);
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SiderealTimeRaw {
    gast_degrees: f64,
}

#[cfg(feature = "serde")]
impl From<SiderealTime> for SiderealTimeRaw {
    fn from(value: SiderealTime) -> Self {
        Self {
            gast_degrees: value.gast_deg,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SiderealTimeRaw> for SiderealTime {
    type Error = Error;

    fn try_from(raw: SiderealTimeRaw) -> Result<Self, Self::Error> {
        let value = raw.gast_degrees;
        require_finite_value(value, "sidereal_time.gast_degrees")?;
        let gast_deg = if (0.0..360.0).contains(&value) {
            if value == 0.0 { 0.0 } else { value }
        } else {
            let normalized = value.rem_euclid(360.0);
            if normalized.is_finite() && normalized > 0.0 && normalized < 360.0 {
                normalized
            } else {
                0.0
            }
        };
        Ok(SiderealTime { gast_deg })
    }
}

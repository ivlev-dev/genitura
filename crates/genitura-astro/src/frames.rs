//! Преобразования систем координат: эклиптика ↔ экватор, эклиптика J2000
//! ↔ эклиптика/экватор даты, сферические ↔ декартовы.
//!
//! Порядок перехода от сырой эклиптики J2000 (контракт `Ephemeris`) к
//! истинной эклиптике даты:
//! 1. эклиптика J2000 → средний экватор J2000 поворотом `R1(-ε0)`,
//!    `ε0 = 84381.406″` (IAU 2006);
//! 2. средний экватор J2000 → GCRS — обратный frame bias `Bᵀ` (IAU 2006);
//! 3. GCRS → истинный экватор даты — матрица прецессии–нутации
//!    IAU 2006 (P03) + IAU 2000B (`fw2m` с `ψ = ψ̄ + Δψ`, `ε = εA + Δε`);
//! 4. истинный экватор даты → истинная эклиптика даты — `R1(+ε_true)`.
//!
//! Все матрицы — активные преобразования координат векторов-столбцов.

use genitura_core::{Error, JulianDate, Tt};

use crate::math::{
    ARCSEC_TO_RAD, DEG_TO_RAD, Matrix3, Spherical, cartesian_to_spherical, clear_negative_zero,
    rotation_x, rotation_x_inner, spherical_to_cartesian,
};
use crate::nutation::nutation_iau2000b;
use crate::precession::{
    EPS0_J2000_IAU2006_RAD, frame_bias_matrix, fw2m, precession_angles_iau2006,
    true_obliquity_iau2006,
};
use crate::require_finite_value;
use genitura_core::EclipticLatitude;
use genitura_core::EclipticLongitude;

/// Эклиптика → экватор для общей наклонности `obliquity_rad`:
/// `x_eq = x_ecl`, `y_eq = y_ecl cos ε − z_ecl sin ε`,
/// `z_eq = y_ecl sin ε + z_ecl cos ε`.
pub fn ecliptic_to_equatorial(vector: [f64; 3], obliquity_rad: f64) -> Result<[f64; 3], Error> {
    require_finite_value(obliquity_rad, "obliquity_rad")?;
    rotation_x(-obliquity_rad)?.mul_vec(vector)
}

/// Экватор → эклиптика для общей наклонности `obliquity_rad`:
/// `x_ecl = x_eq`, `y_ecl = y_eq cos ε + z_eq sin ε`,
/// `z_ecl = −y_eq sin ε + z_eq cos ε`.
pub fn equatorial_to_ecliptic(vector: [f64; 3], obliquity_rad: f64) -> Result<[f64; 3], Error> {
    require_finite_value(obliquity_rad, "obliquity_rad")?;
    rotation_x(obliquity_rad)?.mul_vec(vector)
}

/// Эклиптика J2000 → средний экватор J2000 (поворот `R1(-ε0)`, IAU 2006).
pub fn ecliptic_j2000_to_mean_equatorial_j2000(vector: [f64; 3]) -> Result<[f64; 3], Error> {
    ecliptic_to_equatorial(vector, EPS0_J2000_IAU2006_RAD)
}

/// Средний экватор J2000 → эклиптика J2000.
pub fn mean_equatorial_j2000_to_ecliptic_j2000(vector: [f64; 3]) -> Result<[f64; 3], Error> {
    equatorial_to_ecliptic(vector, EPS0_J2000_IAU2006_RAD)
}

/// Эклиптика J2000 → GCRS (через средний экватор J2000 и обратный frame bias).
pub fn ecliptic_j2000_to_gcrs(vector: [f64; 3]) -> Result<[f64; 3], Error> {
    let eq = ecliptic_j2000_to_mean_equatorial_j2000(vector)?;
    frame_bias_matrix().transpose().mul_vec(eq)
}

/// Матрица «эклиптика J2000 → истинный экватор даты» (frame bias + P03 +
/// IAU 2000B, включая нутацию).
pub fn ecliptic_j2000_to_true_equatorial_matrix(tt: JulianDate<Tt>) -> Result<Matrix3, Error> {
    let angles = precession_angles_iau2006(tt)?;
    let nutation = nutation_iau2000b(tt)?;
    let pn = fw2m(
        angles.gamb(),
        angles.phib(),
        angles.psib() + nutation.delta_psi_rad(),
        angles.epsa() + nutation.delta_eps_rad(),
    );
    Ok(ecliptic_j2000_to_true_equatorial_matrix_from_parts(&pn))
}

pub(crate) fn ecliptic_j2000_to_true_equatorial_matrix_from_parts(
    precession_nutation_gcrs_to_tod: &Matrix3,
) -> Matrix3 {
    let mean_j2000_to_gcrs = frame_bias_matrix().transpose();
    let ecl_j2000_to_eq_j2000 = rotation_x_inner(-EPS0_J2000_IAU2006_RAD);
    precession_nutation_gcrs_to_tod
        .mul_mat(mean_j2000_to_gcrs)
        .mul_mat(ecl_j2000_to_eq_j2000)
}

/// Матрица «истинный экватор даты → истинная эклиптика даты» (`R1(+ε_true)`).
pub(crate) fn true_equatorial_to_true_ecliptic_matrix(true_obliquity_rad: f64) -> Matrix3 {
    rotation_x_inner(true_obliquity_rad)
}

/// Матрица «эклиптика J2000 → истинная эклиптика даты» (frame bias, P03,
/// IAU 2000B, истинная наклонность).
pub fn ecliptic_j2000_to_ecliptic_of_date_matrix(tt: JulianDate<Tt>) -> Result<Matrix3, Error> {
    let eps_true = true_obliquity_iau2006(tt)?;
    let angles = precession_angles_iau2006(tt)?;
    let nutation = nutation_iau2000b(tt)?;
    let pn = fw2m(
        angles.gamb(),
        angles.phib(),
        angles.psib() + nutation.delta_psi_rad(),
        angles.epsa() + nutation.delta_eps_rad(),
    );
    Ok(true_equatorial_to_true_ecliptic_matrix(eps_true)
        .mul_mat(ecliptic_j2000_to_true_equatorial_matrix_from_parts(&pn)))
}

/// Преобразует вектор из эклиптики J2000 в истинную эклиптику даты.
pub fn ecliptic_j2000_to_ecliptic_of_date(
    tt: JulianDate<Tt>,
    vector: [f64; 3],
) -> Result<[f64; 3], Error> {
    let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(tt)?;
    matrix.mul_vec(vector)
}

/// Сферические → декартовы с углами в градусах на входе.
pub fn spherical_degrees_to_cartesian(
    radius: f64,
    longitude_deg: f64,
    latitude_deg: f64,
) -> Result<[f64; 3], Error> {
    require_finite_value(radius, "radius")?;
    require_finite_value(longitude_deg, "longitude_deg")?;
    require_finite_value(latitude_deg, "latitude_deg")?;
    if radius < 0.0 {
        return Err(Error::Input(genitura_core::InputError::OutOfRange {
            field: "radius",
        }));
    }
    let spherical = Spherical::new(
        radius,
        longitude_deg * DEG_TO_RAD,
        latitude_deg * DEG_TO_RAD,
    )?;
    Ok(spherical_to_cartesian(spherical))
}

/// Декартовы → сферические с углами в градусах на выходе.
///
/// Возвращает структуру с долготой в `[0, 360)` и широтой в `[-90, 90]`.
pub fn cartesian_to_spherical_degrees(vector: [f64; 3]) -> Result<EclipticSphericalDegrees, Error> {
    let spherical = cartesian_to_spherical(vector)?;
    Ok(EclipticSphericalDegrees {
        radius: spherical.radius(),
        longitude_deg: clear_negative_zero(spherical.longitude_rad() * crate::math::RAD_TO_DEG),
        latitude_deg: clear_negative_zero(spherical.latitude_rad() * crate::math::RAD_TO_DEG),
    })
}

/// Сферические координаты в градусах (результат преобразования).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EclipticSphericalDegrees {
    radius: f64,
    longitude_deg: f64,
    latitude_deg: f64,
}

impl EclipticSphericalDegrees {
    /// Радиус.
    #[must_use]
    pub fn radius(self) -> f64 {
        self.radius
    }

    /// Долгота в градусах, `[0, 360)`.
    #[must_use]
    pub fn longitude_deg(self) -> f64 {
        self.longitude_deg
    }

    /// Широта в градусах, `[-90, 90]`.
    #[must_use]
    pub fn latitude_deg(self) -> f64 {
        self.latitude_deg
    }

    /// Типизированная долгота `EclipticLongitude`.
    pub fn longitude(self) -> Result<EclipticLongitude, Error> {
        EclipticLongitude::from_degrees(self.longitude_deg)
    }

    /// Типизированная широта `EclipticLatitude`.
    pub fn latitude(self) -> Result<EclipticLatitude, Error> {
        EclipticLatitude::from_degrees(self.latitude_deg)
    }
}

/// Угловая секунда в радианах (реэкспорт для тестов и пользователей).
pub const ARCSEC_RAD: f64 = ARCSEC_TO_RAD;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{dot_product, vector_length};

    #[test]
    fn ecliptic_equator_round_trip_and_axis_convention() {
        let eps = 23.439_291_1 * DEG_TO_RAD;
        for vector in [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.3, -0.7, 0.2],
        ] {
            let eq = ecliptic_to_equatorial(vector, eps).unwrap();
            let back = equatorial_to_ecliptic(eq, eps).unwrap();
            for i in 0..3 {
                assert!((back[i] - vector[i]).abs() < 1e-15);
            }
        }
        // Точка λ=90°, β=0 (0,1,0) переходит в α=90°, δ=+ε.
        let eq = ecliptic_to_equatorial([0.0, 1.0, 0.0], eps).unwrap();
        assert!((eq[1] - eps.cos()).abs() < 1e-15);
        assert!((eq[2] - eps.sin()).abs() < 1e-15);
        assert!(eq[0].abs() < 1e-15);
        // Вектор сохраняет длину и скалярные произведения.
        let v = [0.3, -0.7, 0.2];
        assert!(
            (vector_length(ecliptic_to_equatorial(v, eps).unwrap()).unwrap()
                - vector_length(v).unwrap())
            .abs()
                < 1e-15
        );
        let other = [1.1, 0.4, -0.3];
        let a = dot_product(v, other).unwrap();
        let b = dot_product(
            ecliptic_to_equatorial(v, eps).unwrap(),
            ecliptic_to_equatorial(other, eps).unwrap(),
        )
        .unwrap();
        assert!((a - b).abs() < 1e-15);
    }

    #[test]
    fn j2000_identity_and_date_matrix_rotation() {
        let v = [0.2, 0.8, -0.1];
        let matrix =
            ecliptic_j2000_to_ecliptic_of_date_matrix(JulianDate::from_jd(2_451_545.0).unwrap())
                .unwrap();
        let out = matrix.mul_vec(v).unwrap();
        // На J2000 нутация/прецессия малы: направление отличается на ~0.005°.
        let lon_in = cartesian_to_spherical_degrees(v).unwrap();
        let lon_out = cartesian_to_spherical_degrees(out).unwrap();
        assert!((lon_in.longitude_deg() - lon_out.longitude_deg()).abs() < 0.01);
        let back = matrix.transpose().mul_vec(out).unwrap();
        for i in 0..3 {
            assert!((back[i] - v[i]).abs() < 1e-14);
        }
    }

    #[test]
    fn spherical_degree_conversions() {
        let cart = spherical_degrees_to_cartesian(2.0, 90.0, 30.0).unwrap();
        assert!((cart[0]).abs() < 1e-15);
        assert!((cart[1] - 2.0 * (30.0_f64 * DEG_TO_RAD).cos()).abs() < 1e-15);
        assert!((cart[2] - 1.0).abs() < 1e-15);
        let back = cartesian_to_spherical_degrees(cart).unwrap();
        assert!((back.radius() - 2.0).abs() < 1e-15);
        assert!((back.longitude_deg() - 90.0).abs() < 1e-12);
        assert!((back.latitude_deg() - 30.0).abs() < 1e-12);
        assert!(cartesian_to_spherical_degrees([0.0; 3]).is_err());
        assert!(cartesian_to_spherical_degrees([f64::NAN, 0.0, 0.0]).is_err());
        assert!(spherical_degrees_to_cartesian(f64::NAN, 0.0, 0.0).is_err());
    }
}

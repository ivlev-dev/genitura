//! Прецессия IAU 2006 (P03), frame bias IAU 2006 и средняя/истинная
//! наклонность эклиптики.
//!
//! Формулы:
//! * углы Фукусимы–Вильямса `pfw06` — Capitaine & Wallace (2006), A&A 450,
//!   855; Hilton et al. (2006), Cel. Mech. Dyn. Astron. 94, 351;
//! * `fw2m` — сборка матрицы вращения из четырёх углов
//!   `R1(-eps) R3(-psi) R1(phib) R3(gamb)` (соглашение SOFA/ERFA);
//! * средняя наклонность `obl06` — Hilton et al. (2006), IAU 2006;
//! * нутация — IAU 2000B (`crate::nutation`).
//!
//! Все матрицы действуют на векторы-столбцы: `v_after = M * v_before`.

use genitura_core::{Error, JulianDate, Tt};

use crate::epoch::validate_tt_range;
use crate::math::{
    ARCSEC_TO_RAD, DAYS_PER_JULIAN_CENTURY, JD_J2000, Matrix3, rotation_x_inner, rotation_z_inner,
};
use crate::nutation::{nutation_iau2000b, nutations_iau2000b};

/// Наклонность средней эклиптики J2000 по IAU 2006: 84381.406″.
pub const EPS0_J2000_IAU2006_RAD: f64 = 84_381.406 * ARCSEC_TO_RAD;

/// Углы прецессии Фукусимы–Вильямса (радианы).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrecessionAngles {
    gamb: f64,
    phib: f64,
    psib: f64,
    epsa: f64,
}

impl PrecessionAngles {
    /// `gamma_bar`, радианы.
    #[must_use]
    pub fn gamb(self) -> f64 {
        self.gamb
    }

    /// `phi_bar`, радианы.
    #[must_use]
    pub fn phib(self) -> f64 {
        self.phib
    }

    /// `psi_bar`, радианы.
    #[must_use]
    pub fn psib(self) -> f64 {
        self.psib
    }

    /// `epsilon_A` (средняя наклонность), радианы.
    #[must_use]
    pub fn epsa(self) -> f64 {
        self.epsa
    }
}

fn pfw06_raw(t: f64) -> PrecessionAngles {
    let gamb = (-0.052_928
        + (10.556_378
            + (0.493_204_4 + (-0.000_312_38 + (-0.000_002_788 + (0.000_000_026_0) * t) * t) * t)
                * t)
            * t)
        * ARCSEC_TO_RAD;
    let phib = (84_381.412_819
        + (-46.811_016
            + (0.051_126_8 + (0.000_532_89 + (-0.000_000_440 + (-0.000_000_017_6) * t) * t) * t)
                * t)
            * t)
        * ARCSEC_TO_RAD;
    let psib = (-0.041_775
        + (5_038.481_484
            + (1.558_417_5 + (-0.000_185_22 + (-0.000_026_452 + (-0.000_000_014_8) * t) * t) * t)
                * t)
            * t)
        * ARCSEC_TO_RAD;
    let epsa = mean_obliquity_raw(t);
    PrecessionAngles {
        gamb,
        phib,
        psib,
        epsa,
    }
}

fn mean_obliquity_raw(t: f64) -> f64 {
    (84_381.406
        + (-46.836_769
            + (-0.000_183_1 + (0.002_003_40 + (-0.000_000_576 + (-0.000_000_043_4) * t) * t) * t)
                * t)
            * t)
        * ARCSEC_TO_RAD
}

/// Углы прецессии IAU 2006 (P03, включая frame bias) на момент TT.
pub fn precession_angles_iau2006(tt: JulianDate<Tt>) -> Result<PrecessionAngles, Error> {
    validate_tt_range(tt)?;
    let t = (tt.to_jd() - JD_J2000) / DAYS_PER_JULIAN_CENTURY;
    Ok(pfw06_raw(t))
}

/// Средняя наклонность эклиптики IAU 2006 на момент TT, радианы.
pub fn mean_obliquity_iau2006(tt: JulianDate<Tt>) -> Result<f64, Error> {
    validate_tt_range(tt)?;
    let t = (tt.to_jd() - JD_J2000) / DAYS_PER_JULIAN_CENTURY;
    Ok(mean_obliquity_raw(t))
}

/// Истинная наклонность эклиптики IAU 2006 + IAU 2000B, радианы.
pub fn true_obliquity_iau2006(tt: JulianDate<Tt>) -> Result<f64, Error> {
    let mean = mean_obliquity_iau2006(tt)?;
    let nutation = nutation_iau2000b(tt)?;
    Ok(mean + nutation.delta_eps_rad())
}

/// Собирает матрицу из углов Фукусимы–Вильямса:
/// `R1(-eps) * R3(-psi) * R1(phi) * R3(gamma)` (соглашение SOFA `fw2m`).
pub(crate) fn fw2m(gamb: f64, phib: f64, psi: f64, eps: f64) -> Matrix3 {
    let r = rotation_z_inner(gamb);
    let r = rotation_x_inner(phib).mul_mat(r);
    let r = rotation_z_inner(-psi).mul_mat(r);
    rotation_x_inner(-eps).mul_mat(r)
}

/// Матрица frame bias IAU 2006: GCRS → средний экватор/равноденствие J2000.
#[must_use]
pub fn frame_bias_matrix() -> Matrix3 {
    let angles = pfw06_raw(0.0);
    fw2m(angles.gamb, angles.phib, angles.psib, angles.epsa)
}

/// Матрица frame bias + прецессия IAU 2006: GCRS → средний экватор даты.
pub fn bias_precession_matrix(tt: JulianDate<Tt>) -> Result<Matrix3, Error> {
    let angles = precession_angles_iau2006(tt)?;
    Ok(fw2m(angles.gamb, angles.phib, angles.psib, angles.epsa))
}

/// Чистая матрица прецессии IAU 2006: средний экватор J2000 → средний
/// экватор даты (без frame bias и без нутации).
pub fn precession_matrix(tt: JulianDate<Tt>) -> Result<Matrix3, Error> {
    let bp = bias_precession_matrix(tt)?;
    Ok(bp.mul_mat(frame_bias_matrix().transpose()))
}

/// Матрица нутации IAU 2000B: средний экватор даты → истинный экватор даты.
pub fn nutation_matrix(tt: JulianDate<Tt>) -> Result<Matrix3, Error> {
    let angles = precession_angles_iau2006(tt)?;
    let nutation = nutation_iau2000b(tt)?;
    let bp = fw2m(angles.gamb, angles.phib, angles.psib, angles.epsa);
    let pn = fw2m(
        angles.gamb,
        angles.phib,
        angles.psib + nutation.delta_psi_rad(),
        angles.epsa + nutation.delta_eps_rad(),
    );
    Ok(pn.mul_mat(bp.transpose()))
}

/// Матрица прецессии–нутации IAU 2006/2000B (с frame bias):
/// GCRS → истинный экватор и равноденствие даты.
pub fn precession_nutation_matrix(tt: JulianDate<Tt>) -> Result<Matrix3, Error> {
    let angles = precession_angles_iau2006(tt)?;
    let nutation = nutation_iau2000b(tt)?;
    Ok(fw2m(
        angles.gamb,
        angles.phib,
        angles.psib + nutation.delta_psi_rad(),
        angles.epsa + nutation.delta_eps_rad(),
    ))
}

/// Пакетно вычисляет матрицы прецессии–нутации (GCRS → истинный экватор
/// даты). Нутация считается пакетно через SIMD-ядра.
pub fn precession_nutation_matrices(
    times: &[JulianDate<Tt>],
    out: &mut [Matrix3],
) -> Result<(), Error> {
    if times.len() != out.len() {
        return Err(Error::Input(genitura_core::InputError::InvalidValue {
            field: "precession_nutation_matrices",
            message: "times and out must have equal length",
        }));
    }
    if times.is_empty() {
        return Ok(());
    }
    let mut nutations = vec![crate::Nutation::new(0.0, 0.0)?; times.len()];
    nutations_iau2000b(times, &mut nutations)?;
    for (index, &tt) in times.iter().enumerate() {
        let angles = precession_angles_iau2006(tt)?;
        let nutation = nutations[index];
        out[index] = fw2m(
            angles.gamb,
            angles.phib,
            angles.psib + nutation.delta_psi_rad(),
            angles.epsa + nutation.delta_eps_rad(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tt(jd: f64) -> JulianDate<Tt> {
        JulianDate::from_jd(jd).unwrap()
    }

    fn assert_matrix_close(a: Matrix3, b: Matrix3, tol: f64) {
        let ra = a.rows();
        let rb = b.rows();
        for i in 0..3 {
            for j in 0..3 {
                assert!(
                    (ra[i][j] - rb[i][j]).abs() <= tol,
                    "matrix[{i}][{j}]: {} vs {}",
                    ra[i][j],
                    rb[i][j]
                );
            }
        }
    }

    #[test]
    fn obliquity_at_j2000_is_iau2006_value() {
        let eps = mean_obliquity_iau2006(tt(JD_J2000)).unwrap();
        assert!((eps / ARCSEC_TO_RAD - 84_381.406).abs() < 1e-9);
    }

    #[test]
    fn frame_bias_is_near_identity_and_small_rotation() {
        let b = frame_bias_matrix();
        let rows = b.rows();
        assert!((rows[0][0] - 1.0).abs() < 1e-8);
        assert!((rows[1][1] - 1.0).abs() < 1e-8);
        assert!((rows[2][2] - 1.0).abs() < 1e-8);
        // Внедиагональные элементы порядка 10^-7 рад (~20 mas).
        for (i, row) in rows.iter().enumerate() {
            for (j, &value) in row.iter().enumerate() {
                if i != j {
                    assert!(value.abs() < 1e-6);
                }
            }
        }
        let product = b.mul_mat(b.transpose());
        assert_matrix_close(product, Matrix3::identity(), 1e-15);
    }

    #[test]
    fn precession_is_identity_at_j2000_minus_bias() {
        let p = precession_matrix(tt(JD_J2000)).unwrap();
        assert_matrix_close(p, Matrix3::identity(), 1e-12);
    }

    #[test]
    fn nutation_matrix_is_orthogonal() {
        for jd in [JD_J2000, JD_J2000 + 1000.0, JD_J2000 - 36525.0] {
            let n = nutation_matrix(tt(jd)).unwrap();
            assert_matrix_close(n.mul_mat(n.transpose()), Matrix3::identity(), 1e-14);
            let p = precession_matrix(tt(jd)).unwrap();
            assert_matrix_close(p.mul_mat(p.transpose()), Matrix3::identity(), 1e-14);
            let pn = precession_nutation_matrix(tt(jd)).unwrap();
            assert_matrix_close(pn.mul_mat(pn.transpose()), Matrix3::identity(), 1e-14);
        }
    }

    #[test]
    fn batch_precession_nutation_matches_single() {
        let times = [
            tt(JD_J2000),
            tt(JD_J2000 - 36_525.0),
            tt(JD_J2000 + 9_497.5),
        ];
        let mut out = [Matrix3::identity(); 3];
        precession_nutation_matrices(&times, &mut out).unwrap();
        for (matrix, &time) in out.iter().zip(&times) {
            let single = precession_nutation_matrix(time).unwrap();
            assert_matrix_close(*matrix, single, 1e-15);
        }
    }
}

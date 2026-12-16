//! Специально-релятивистская аберрация света.
//!
//! Формула: для единичного направления на источник `s` в барицентрической
//! инерциальной системе и скорости наблюдателя `v` (β = v/c) видимое
//! направление в системе наблюдателя:
//!
//! `s' = [ s/γ + (1 + (γ−1)(s·β)/β²) β ] / (1 + s·β)`,
//!
//! где `γ = 1/√(1−β²)`. В первом порядке `s' ≈ s + β − (s·β)s`, что
//! совпадает с классической формулой годовой аберрации (максимум ~20.4955″
//! при скорости Земли ~29.8 км/с). Знак: направление смещается к вектору
//! скорости наблюдателя.

use genitura_core::{Error, InputError};

use crate::math::{SPEED_OF_LIGHT_AU_PER_DAY, require_finite_vec, vector_norm};

/// Применяет аберрацию к единичному направлению `direction` при скорости
/// наблюдателя `observer_velocity_au_per_day` (AU/сутки, барицентрическая
/// инерциальная система).
pub fn aberrate_direction(
    direction: [f64; 3],
    observer_velocity_au_per_day: [f64; 3],
) -> Result<[f64; 3], Error> {
    require_finite_vec(direction, "aberration.direction")?;
    require_finite_vec(observer_velocity_au_per_day, "aberration.observer_velocity")?;
    let norm = vector_norm(direction);
    if !norm.is_finite() || norm == 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "aberration.direction",
            message: "direction must be a non-zero finite vector",
        }));
    }
    let s = [
        direction[0] / norm,
        direction[1] / norm,
        direction[2] / norm,
    ];
    let beta = [
        observer_velocity_au_per_day[0] / SPEED_OF_LIGHT_AU_PER_DAY,
        observer_velocity_au_per_day[1] / SPEED_OF_LIGHT_AU_PER_DAY,
        observer_velocity_au_per_day[2] / SPEED_OF_LIGHT_AU_PER_DAY,
    ];
    let beta_sq = beta[0] * beta[0] + beta[1] * beta[1] + beta[2] * beta[2];
    if !beta_sq.is_finite() || beta_sq >= 1.0 {
        return Err(Error::Input(InputError::OutOfRange {
            field: "aberration.observer_velocity",
        }));
    }
    let gamma = 1.0 / (1.0 - beta_sq).sqrt();
    let s_dot_beta = s[0] * beta[0] + s[1] * beta[1] + s[2] * beta[2];
    let denominator = 1.0 + s_dot_beta;
    if denominator <= 0.0 {
        return Err(Error::Input(InputError::OutOfRange {
            field: "aberration.observer_velocity",
        }));
    }
    let alpha = if beta_sq > 1.0e-24 {
        (gamma - 1.0) / beta_sq
    } else {
        0.5
    };
    let coefficient = alpha * s_dot_beta + 1.0;
    let mut out = [
        (s[0] / gamma + coefficient * beta[0]) / denominator,
        (s[1] / gamma + coefficient * beta[1]) / denominator,
        (s[2] / gamma + coefficient * beta[2]) / denominator,
    ];
    let out_norm = vector_norm(out);
    if !out_norm.is_finite() || out_norm == 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "aberration.result",
            message: "non-finite aberrated direction",
        }));
    }
    out = [out[0] / out_norm, out[1] / out_norm, out[2] / out_norm];
    require_finite_vec(out, "aberration.result")?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{SPEED_OF_LIGHT_AU_PER_DAY, dot_product, vector_length};

    #[test]
    fn zero_velocity_is_identity() {
        let s = [0.3, -0.5, 0.8];
        let normalized = crate::math::normalize_vector(s).unwrap();
        let out = aberrate_direction(s, [0.0; 3]).unwrap();
        for i in 0..3 {
            assert!((out[i] - normalized[i]).abs() < 1e-15);
        }
    }

    #[test]
    fn matches_first_order_for_small_beta() {
        let s = [1.0, 0.0, 0.0];
        let beta = 1.0e-4_f64;
        let velocity = [beta * SPEED_OF_LIGHT_AU_PER_DAY, 0.0, 0.0];
        let exact = aberrate_direction(s, velocity).unwrap();
        // При s || β аберрация не меняет направление.
        for i in 0..3 {
            assert!((exact[i] - s[i]).abs() < 1e-10);
        }
        let s_perp = [0.0, 1.0, 0.0];
        let exact = aberrate_direction(s_perp, velocity).unwrap();
        // Первый порядок: s' ≈ (β, 1 - β²/2, 0).
        assert!((exact[0] - beta).abs() < 1e-12);
        assert!((exact[1] - (1.0 - beta * beta / 2.0)).abs() < 1e-12);
        assert!((vector_length(exact).unwrap() - 1.0).abs() < 1e-15);
    }

    #[test]
    fn annual_aberration_magnitude_is_about_20_arcsec() {
        let beta = 29.78e3 / 299_792_458.0;
        let velocity = [beta * SPEED_OF_LIGHT_AU_PER_DAY, 0.0, 0.0];
        let s = [0.0, 1.0, 0.0];
        let out = aberrate_direction(s, velocity).unwrap();
        let angle = out[0].asin().abs(); // угол около β радиан
        let arcsec = angle / crate::math::ARCSEC_TO_RAD;
        assert!((arcsec - 20.4955).abs() < 0.01, "arcsec={arcsec}");
    }

    #[test]
    fn preserves_unit_length_and_direction_bias() {
        let velocity = [1.0e-4, -2.0e-4, 0.5e-4];
        for raw in [
            [1.0, 0.0, 0.0],
            [0.3, 0.4, 0.5],
            [-0.7, 0.2, -0.6],
            [0.0, 0.0, 1.0],
        ] {
            let s = crate::math::normalize_vector(raw).unwrap();
            let out = aberrate_direction(raw, velocity).unwrap();
            assert!((vector_length(out).unwrap() - 1.0).abs() < 1e-15);
            // Вектор сдвига направлен вдоль β.
            let delta = [out[0] - s[0], out[1] - s[1], out[2] - s[2]];
            let velocity_norm = vector_length(velocity).unwrap();
            let expected_projection = dot_product(delta, velocity).unwrap() / velocity_norm;
            assert!(expected_projection > 0.0);
        }
    }

    #[test]
    fn rejects_bad_inputs() {
        assert!(aberrate_direction([0.0; 3], [0.0; 3]).is_err());
        assert!(aberrate_direction([f64::NAN, 0.0, 0.0], [0.0; 3]).is_err());
        assert!(aberrate_direction([1.0, 0.0, 0.0], [f64::INFINITY, 0.0, 0.0]).is_err());
        assert!(aberrate_direction([1.0, 0.0, 0.0], [1.0e9, 0.0, 0.0]).is_err());
    }
}

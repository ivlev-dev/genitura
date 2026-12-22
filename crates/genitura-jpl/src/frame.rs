//! Преобразование ICRF/J2000 equatorial → барицентрическая эклиптика J2000.
//!
//! `octant-jpl` отдаёт геометрические состояния в ICRF/J2000 equatorial
//! (оси GCRS/ICRF). Наш сырой контракт [`genitura_ephemeris::Ephemeris`] —
//! «барицентрическая эклиптика J2000», которую конвейер `genitura-astro`
//! трактует как среднюю эклиптику/равноденствие J2000:
//!
//! 1. `genitura-astro` переводит сырой вектор в средний экватор J2000
//!    поворотом `R1(-ε0)`, `ε0 = 84 381.406″` (IAU 2006);
//! 2. затем применяет обратный frame bias `Bᵀ` (GCRS → средний экватор
//!    J2000), где `B` — матрица frame bias IAU 2006 (P03).
//!
//! Поэтому обратное преобразование из ICRF/J2000 equatorial в наш сырой
//! фрейм — `R1(+ε0) · B`:
//!
//! ```text
//! raw = R1(+ε0) · B · icrf
//! Bᵀ · R1(-ε0) · raw = Bᵀ · R1(-ε0) · R1(+ε0) · B · icrf = icrf
//! ```
//!
//! Так исключается двойной frame bias: при применении только `R1(+ε0)`
//! конвейер добавил бы `Bᵀ` к уже ICRF-вектору и дал бы систематический
//! сдвиг ~0.02″. Позиция и скорость поворачиваются одной и той же матрицей.
//!
//! Матрицы действуют на векторы-столбцы; `R1` — пассивное вращение
//! SOFA/ERFA:
//! `[[1, 0, 0], [0, cos a, sin a], [0, -sin a, cos a]]`.

use std::f64::consts::PI;

/// Угловая секунда в радианах.
const ARCSEC_TO_RAD: f64 = PI / (180.0 * 3600.0);

/// Средняя наклонность эклиптики J2000 по IAU 2006: 84 381.406″.
pub(crate) const EPS0_J2000_IAU2006_RAD: f64 = 84_381.406 * ARCSEC_TO_RAD;

/// Матрица 3×3, действующая на векторы-столбцы.
type Matrix3 = [[f64; 3]; 3];

/// Пассивное вращение вокруг оси X (соглашение SOFA/ERFA `Rx`).
fn rotation_x(angle_rad: f64) -> Matrix3 {
    let (sin, cos) = angle_rad.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, cos, sin], [0.0, -sin, cos]]
}

/// Пассивное вращение вокруг оси Z (соглашение SOFA/ERFA `Rz`).
fn rotation_z(angle_rad: f64) -> Matrix3 {
    let (sin, cos) = angle_rad.sin_cos();
    [[cos, sin, 0.0], [-sin, cos, 0.0], [0.0, 0.0, 1.0]]
}

fn multiply(left: Matrix3, right: Matrix3) -> Matrix3 {
    let mut out = [[0.0_f64; 3]; 3];
    for (row_index, row) in out.iter_mut().enumerate() {
        for (column_index, cell) in row.iter_mut().enumerate() {
            *cell = (0..3)
                .map(|k| left[row_index][k] * right[k][column_index])
                .sum();
        }
    }
    out
}

/// Матрица frame bias IAU 2006 (P03) `GCRS → средний экватор/равноденствие
/// J2000`, собранная `fw2m(gamb, phib, psib, epsa)` при `t = 0`.
pub(crate) fn frame_bias_matrix() -> Matrix3 {
    let gamb = -0.052_928 * ARCSEC_TO_RAD;
    let phib = 84_381.412_819 * ARCSEC_TO_RAD;
    let psib = -0.041_775 * ARCSEC_TO_RAD;
    let epsa = 84_381.406 * ARCSEC_TO_RAD;
    // fw2m = R1(-eps) · R3(-psi) · R1(phi) · R3(gamma).
    let matrix = rotation_z(gamb);
    let matrix = multiply(rotation_x(phib), matrix);
    let matrix = multiply(rotation_z(-psib), matrix);
    multiply(rotation_x(-epsa), matrix)
}

/// Готовая матрица `ICRF/J2000 equatorial → барицентрическая эклиптика J2000`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameRotation {
    matrix: Matrix3,
}

impl FrameRotation {
    /// Собирает матрицу `R1(+ε0) · B`.
    pub(crate) fn new() -> Self {
        let matrix = multiply(rotation_x(EPS0_J2000_IAU2006_RAD), frame_bias_matrix());
        Self { matrix }
    }

    /// Поворачивает вектор (позицию или скорость).
    pub(crate) fn apply(&self, vector: [f64; 3]) -> [f64; 3] {
        let mut out = [0.0_f64; 3];
        for (row_index, cell) in out.iter_mut().enumerate() {
            *cell = (0..3).map(|k| self.matrix[row_index][k] * vector[k]).sum();
        }
        out
    }

    /// Поворачивает позицию и скорость одной и той же матрицей.
    pub(crate) fn apply_state(
        &self,
        position: [f64; 3],
        velocity: [f64; 3],
    ) -> ([f64; 3], [f64; 3]) {
        (self.apply(position), self.apply(velocity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_astro::{
        ecliptic_j2000_to_gcrs, frame_bias_matrix as astro_bias,
        mean_equatorial_j2000_to_ecliptic_j2000,
    };

    #[test]
    fn bias_matches_genitura_astro() {
        let ours = frame_bias_matrix();
        let theirs = astro_bias().rows();
        for i in 0..3 {
            for j in 0..3 {
                assert!(
                    (ours[i][j] - theirs[i][j]).abs() <= 1e-15,
                    "bias[{i}][{j}]: {} vs {}",
                    ours[i][j],
                    theirs[i][j]
                );
            }
        }
    }

    #[test]
    fn rotation_is_orthogonal_and_round_trips_through_astro_pipeline() {
        let rotation = FrameRotation::new();
        let matrix = rotation.matrix;
        for i in 0..3 {
            for j in 0..3 {
                let dot: f64 = (0..3).map(|k| matrix[k][i] * matrix[k][j]).sum();
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((dot - expected).abs() <= 1e-15, "orthogonality {i},{j}");
            }
        }

        let sample = [
            0.314_159_265_358_979_3,
            -0.271_828_182_845_904_5,
            0.618_033_988_749_894_8,
        ];
        let raw = rotation.apply(sample);
        // Конвейер genitura-astro: сырая эклиптика → GCRS.
        let recovered = ecliptic_j2000_to_gcrs(raw).expect("finite vector");
        for (actual, expected) in recovered.into_iter().zip(sample) {
            assert!((actual - expected).abs() <= 1e-15, "{actual} vs {expected}");
        }
    }

    #[test]
    fn without_bias_differs_by_expected_frame_bias_only() {
        let rotation = FrameRotation::new();
        let sample = [0.3, -0.7, 0.2];
        let with_bias = rotation.apply(sample);
        let no_bias = genitura_astro::rotation_x(EPS0_J2000_IAU2006_RAD).expect("finite angle");
        let without_bias = no_bias.mul_vec(sample).expect("finite vector");
        let angle = ((with_bias[0] - without_bias[0]).powi(2)
            + (with_bias[1] - without_bias[1]).powi(2)
            + (with_bias[2] - without_bias[2]).powi(2))
        .sqrt();
        // Frame bias ~20 mas = ~1e-7 рад; убеждаемся, что это малый сдвиг, а
        // не ошибочный поворот/потеря ε0.
        assert!(angle > 1e-8 && angle < 1e-6, "bias delta {angle}");

        // Проверка эклиптики: (0, 1, 0) в среднем экваторе J2000 после
        // обратного поворота даёт ось эклиптики; базовый поворот совпадает с
        // genitura-astro.
        let eq = [0.0, 1.0, 0.0];
        let ecl = mean_equatorial_j2000_to_ecliptic_j2000(eq).expect("finite vector");
        let back =
            genitura_astro::ecliptic_j2000_to_mean_equatorial_j2000(ecl).expect("finite vector");
        for (a, b) in back.into_iter().zip(eq) {
            assert!((a - b).abs() <= 1e-15);
        }
    }
}

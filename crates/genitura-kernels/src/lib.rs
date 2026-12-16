//! Runtime-dispatch вычислительные ядра `genitura`.
//!
//! Крейт содержит переносимые scalar-ядра (эталон корректности), а также
//! SIMD-ядра x86_64 (AVX2+FMA, SSE4.1, SSE2), изолированные в приватном
//! модуле `x86_64`. Runtime-dispatch выбирается чистой функцией
//! [`select_tier`] и передаётся явно через [`Kernels`]; глобального
//! изменяемого состояния нет.
//!
//! Единственный файл с `unsafe` в нашем коде — `x86_64.rs`; в нём стоит
//! `#![allow(unsafe_code)]`, тогда как остальной крейт остаётся под
//! `deny(unsafe_code)` из workspace (именно `deny`, а не `forbid`: на уровне
//! crate `forbid` нельзя ослабить `allow` в дочернем модуле `x86_64`).
//! Публичные обёртки в этом файле безопасны, проверяют длины и конечность
//! входов до вызова ядра.
//!
//! # Фичи
//!
//! * `simd` (по умолчанию) — компилирует x86_64-ядра и runtime-dispatch;
//!   без неё используется только [`Tier::Scalar`].
//! * `force-scalar` — заставляет [`select_tier`] всегда возвращать
//!   [`Tier::Scalar`], не удаляя SIMD-код из сборки (он остаётся
//!   проверяемым линтером и тестами).
//! * `std` — обязательна (v0.1 не поддерживает `no_std`).

#![deny(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-kernels requires the `std` feature; no_std is not supported in v0.1");

use std::fmt;

mod x86_64;

/// Определение возможностей CPU для runtime-dispatch.
///
/// Значения не читаются из окружения: на x86_64 используется
/// `std::is_x86_feature_detected!`; на остальных архитектурах все поля
/// `false`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuCaps {
    /// AVX2.
    pub avx2: bool,
    /// FMA.
    pub fma: bool,
    /// SSE4.1.
    pub sse41: bool,
    /// SSE2.
    pub sse2: bool,
}

impl CpuCaps {
    /// Возможности без SIMD (скалярный эталон).
    pub const fn none() -> Self {
        Self {
            avx2: false,
            fma: false,
            sse41: false,
            sse2: false,
        }
    }

    /// Определяет возможности текущего CPU.
    #[cfg(target_arch = "x86_64")]
    #[must_use]
    pub fn detect() -> Self {
        if cfg!(feature = "simd") {
            Self {
                avx2: std::is_x86_feature_detected!("avx2"),
                fma: std::is_x86_feature_detected!("fma"),
                sse41: std::is_x86_feature_detected!("sse4.1"),
                sse2: std::is_x86_feature_detected!("sse2"),
            }
        } else {
            Self::none()
        }
    }

    /// Определяет возможности текущего CPU.
    #[cfg(not(target_arch = "x86_64"))]
    #[must_use]
    pub fn detect() -> Self {
        Self::none()
    }
}

/// Уровень SIMD-ядер, выбранный для вызова.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tier {
    /// 4×`f64` (AVX2+FMA).
    Avx2Fma,
    /// 2×`f64` (SSE4.1).
    Sse41,
    /// 2×`f64` (SSE2).
    Sse2,
    /// Переносимый скалярный эталон.
    Scalar,
}

/// Чисто выбирает уровень ядер по возможностям CPU.
///
/// При `force_scalar = true`, включённой фиче `force-scalar` или выключенной
/// фиче `simd` всегда возвращается [`Tier::Scalar`]. Глобального состояния
/// нет; результат зависит только от аргументов и фич компиляции.
#[must_use]
pub fn select_tier(caps: CpuCaps, force_scalar: bool) -> Tier {
    if force_scalar || cfg!(feature = "force-scalar") || cfg!(not(feature = "simd")) {
        return Tier::Scalar;
    }
    if caps.avx2 && caps.fma {
        Tier::Avx2Fma
    } else if caps.sse41 {
        Tier::Sse41
    } else if caps.sse2 {
        Tier::Sse2
    } else {
        Tier::Scalar
    }
}

/// Ошибка вызова ядра (несовпадение длин или не-конечный вход).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelError {
    /// Длины входных/выходных срезов не совпадают.
    LengthMismatch {
        /// Ожидаемая длина.
        expected: usize,
        /// Фактическая длина.
        found: usize,
    },
    /// Вход содержит `NaN` или бесконечность.
    NonFinite {
        /// Имя входа.
        input: &'static str,
    },
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, found } => {
                write!(
                    f,
                    "slice length mismatch: expected {expected}, found {found}"
                )
            }
            Self::NonFinite { input } => write!(f, "non-finite value in {input}"),
        }
    }
}

impl std::error::Error for KernelError {}

/// Набор выбранных ядер; выбирается один раз на верхнеуровневый вызов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kernels {
    tier: Tier,
}

impl Kernels {
    /// Выбирает ядра по текущему CPU и фичам (`force-scalar`/`simd`).
    #[must_use]
    pub fn detect() -> Self {
        let tier = select_tier(CpuCaps::detect(), false);
        Self { tier }
    }

    /// Выбирает ядра по текущему CPU; `force_scalar = true` даёт [`Tier::Scalar`].
    #[must_use]
    pub fn new(force_scalar: bool) -> Self {
        let tier = select_tier(CpuCaps::detect(), force_scalar);
        Self { tier }
    }

    /// Явно задаёт уровень (для тестов и бенчмарков); при фичах
    /// `force-scalar`/отсутствии `simd` и на неподдерживаемом CPU безопасно
    /// используется scalar.
    #[must_use]
    pub fn with_tier(tier: Tier) -> Self {
        let tier = if cfg!(feature = "force-scalar") || cfg!(not(feature = "simd")) {
            Tier::Scalar
        } else {
            tier
        };
        Self { tier }
    }

    /// Принудительно скалярный набор.
    #[must_use]
    pub fn scalar() -> Self {
        Self { tier: Tier::Scalar }
    }

    /// Выбранный уровень.
    #[must_use]
    pub fn tier(self) -> Tier {
        self.tier
    }

    /// Нормализует пакет углов в градусах в `[0, 360)`.
    ///
    /// `-0.0` приводится к `0.0`, `360.0` — к `0.0`; огромные конечные
    /// значения обрабатываются скалярным путём без приведения к целому.
    pub fn normalize_degrees_360(&self, input: &[f64], out: &mut [f64]) -> Result<(), KernelError> {
        if input.len() != out.len() {
            return Err(KernelError::LengthMismatch {
                expected: input.len(),
                found: out.len(),
            });
        }
        validate_finite(input, "normalize_degrees_360.input")?;
        if input.is_empty() {
            return Ok(());
        }
        x86_64::normalize_degrees_360(self.tier, input, out);
        Ok(())
    }

    /// Вычисляет `sin` и `cos` пакета углов в радианах.
    pub fn sin_cos_radians(
        &self,
        input: &[f64],
        sin_out: &mut [f64],
        cos_out: &mut [f64],
    ) -> Result<(), KernelError> {
        if input.len() != sin_out.len() {
            return Err(KernelError::LengthMismatch {
                expected: input.len(),
                found: sin_out.len(),
            });
        }
        if input.len() != cos_out.len() {
            return Err(KernelError::LengthMismatch {
                expected: input.len(),
                found: cos_out.len(),
            });
        }
        validate_finite(input, "sin_cos_radians.input")?;
        if input.is_empty() {
            return Ok(());
        }
        x86_64::sin_cos_radians(self.tier, input, sin_out, cos_out);
        Ok(())
    }

    /// Умножает матрицу 3×3 на пакет векторов в SoA-раскладке.
    ///
    /// `out_i[k] = m[i][0]*x[k] + m[i][1]*y[k] + m[i][2]*z[k]`.
    #[allow(clippy::too_many_arguments)]
    pub fn mul_mat3_vec3_soa(
        &self,
        matrix: &[[f64; 3]; 3],
        x: &[f64],
        y: &[f64],
        z: &[f64],
        out_x: &mut [f64],
        out_y: &mut [f64],
        out_z: &mut [f64],
    ) -> Result<(), KernelError> {
        let expected = x.len();
        for (found, len) in [
            (y.len(), "y"),
            (z.len(), "z"),
            (out_x.len(), "out_x"),
            (out_y.len(), "out_y"),
            (out_z.len(), "out_z"),
        ] {
            if found != expected {
                let _ = len;
                return Err(KernelError::LengthMismatch { expected, found });
            }
        }
        for row in matrix {
            validate_finite(row, "mul_mat3_vec3_soa.matrix")?;
        }
        validate_finite(x, "mul_mat3_vec3_soa.x")?;
        validate_finite(y, "mul_mat3_vec3_soa.y")?;
        validate_finite(z, "mul_mat3_vec3_soa.z")?;
        if expected == 0 {
            return Ok(());
        }
        x86_64::mul_mat3_vec3_soa(self.tier, matrix, x, y, z, out_x, out_y, out_z);
        Ok(())
    }
}

fn validate_finite(values: &[f64], input: &'static str) -> Result<(), KernelError> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(KernelError::NonFinite { input });
    }
    Ok(())
}

/// Скалярная нормализация одного угла в градусах в `[0, 360)`.
#[inline]
pub(crate) fn normalize_degree_scalar(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    let normalized = if remainder.is_finite() && remainder > 0.0 && remainder < 360.0 {
        remainder
    } else {
        0.0
    };
    if normalized == 0.0 { 0.0 } else { normalized }
}

pub(crate) fn normalize_degrees_360_scalar(input: &[f64], out: &mut [f64]) {
    for (dst, &src) in out.iter_mut().zip(input) {
        *dst = normalize_degree_scalar(src);
    }
}

pub(crate) fn sin_cos_radians_scalar(input: &[f64], sin_out: &mut [f64], cos_out: &mut [f64]) {
    for ((s, c), &x) in sin_out.iter_mut().zip(cos_out.iter_mut()).zip(input) {
        let (sin, cos) = x.sin_cos();
        *s = sin;
        *c = cos;
    }
}

pub(crate) fn mul_mat3_vec3_soa_scalar(
    matrix: &[[f64; 3]; 3],
    x: &[f64],
    y: &[f64],
    z: &[f64],
    out_x: &mut [f64],
    out_y: &mut [f64],
    out_z: &mut [f64],
) {
    for index in 0..x.len() {
        let vx = x[index];
        let vy = y[index];
        let vz = z[index];
        out_x[index] = matrix[0][0] * vx + matrix[0][1] * vy + matrix[0][2] * vz;
        out_y[index] = matrix[1][0] * vx + matrix[1][1] * vy + matrix[1][2] * vz;
        out_z[index] = matrix[2][0] * vx + matrix[2][1] * vy + matrix[2][2] * vz;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finite_caps() -> CpuCaps {
        CpuCaps {
            avx2: true,
            fma: true,
            sse41: true,
            sse2: true,
        }
    }

    #[test]
    fn select_tier_covers_all_combinations() {
        let caps = CpuCaps {
            avx2: false,
            fma: false,
            sse41: false,
            sse2: false,
        };
        assert_eq!(
            select_tier(caps, true),
            Tier::Scalar,
            "force_scalar always wins"
        );

        let count = 16;
        for mask in 0..count {
            let caps = CpuCaps {
                avx2: mask & 1 != 0,
                fma: mask & 2 != 0,
                sse41: mask & 4 != 0,
                sse2: mask & 8 != 0,
            };
            let tier = select_tier(caps, false);
            let expected = if cfg!(not(feature = "simd")) || cfg!(feature = "force-scalar") {
                Tier::Scalar
            } else if caps.avx2 && caps.fma {
                Tier::Avx2Fma
            } else if caps.sse41 {
                Tier::Sse41
            } else if caps.sse2 {
                Tier::Sse2
            } else {
                Tier::Scalar
            };
            assert_eq!(tier, expected, "mask={mask:#06b}, caps={caps:?}");
            assert_eq!(
                select_tier(caps, true),
                Tier::Scalar,
                "force_scalar with mask={mask:#06b}"
            );
        }
    }

    #[test]
    fn force_scalar_argument_and_feature_select_scalar() {
        let kernels = Kernels::new(true);
        assert_eq!(kernels.tier(), Tier::Scalar);
        assert_eq!(Kernels::scalar().tier(), Tier::Scalar);
        if cfg!(feature = "force-scalar") || cfg!(not(feature = "simd")) {
            assert_eq!(Kernels::detect().tier(), Tier::Scalar);
            assert_eq!(Kernels::new(false).tier(), Tier::Scalar);
            assert_eq!(select_tier(finite_caps(), false), Tier::Scalar);
        }
    }

    fn sample_angles() -> Vec<f64> {
        let mut values = vec![
            0.0,
            -0.0,
            360.0,
            -360.0,
            720.0,
            359.999_999_999,
            -1e-300,
            1e-300,
            0.5,
            -0.5,
            45.0,
            90.0,
            180.0,
            270.0,
            12.345_678_9,
            -123_456.789,
            1e8 - 0.1,
            -(1e8 - 0.1),
            1e20,
            -1e20,
            f64::MAX,
            f64::MIN_POSITIVE,
        ];
        // Deterministic pseudo-random angles spanning several turns and signs.
        let mut state = 0x1234_5678_9abc_def0_u64;
        for _ in 0..257 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let unit = ((state >> 11) as f64) / ((1_u64 << 53) as f64);
            values.push((unit - 0.5) * 1.0e6);
        }
        values
    }

    fn assert_close(actual: &[f64], expected: &[f64], tol: f64, label: &str) {
        assert_eq!(actual.len(), expected.len());
        for (index, (&a, &e)) in actual.iter().zip(expected).enumerate() {
            let diff = (a - e).abs();
            let scale = a.abs().max(e.abs()).max(1.0);
            assert!(
                diff <= tol * scale,
                "{label}[{index}]: actual={a:?}, expected={e:?}, diff={diff:?}"
            );
        }
    }

    fn tiers_to_check() -> Vec<Tier> {
        let mut tiers = vec![Tier::Scalar];
        if cfg!(feature = "simd") && !cfg!(feature = "force-scalar") {
            let caps = CpuCaps::detect();
            if caps.sse2 {
                tiers.push(Tier::Sse2);
            }
            if caps.sse41 {
                tiers.push(Tier::Sse41);
            }
            if caps.avx2 && caps.fma {
                tiers.push(Tier::Avx2Fma);
            }
        }
        tiers
    }

    #[test]
    fn normalize_degrees_matches_scalar_and_reference() {
        let input = sample_angles();
        let mut reference = vec![0.0; input.len()];
        normalize_degrees_360_scalar(&input, &mut reference);

        // Scalar must match rem_euclid semantics with -0.0/360 -> 0.0.
        for (index, (&x, &r)) in input.iter().zip(&reference).enumerate() {
            assert!((0.0..360.0).contains(&r), "index={index}, x={x}, r={r}");
            assert!(!(r == 0.0 && r.is_sign_negative()), "negative zero");
            let expected = x.rem_euclid(360.0);
            let expected = if expected > 0.0 && expected < 360.0 {
                expected
            } else {
                0.0
            };
            assert_eq!(r, expected, "index={index}, x={x}");
        }

        for tier in tiers_to_check() {
            let kernels = Kernels::with_tier(tier);
            let mut out = vec![f64::NAN; input.len()];
            kernels
                .normalize_degrees_360(&input, &mut out)
                .expect("valid input");
            assert_close(&out, &reference, 1e-12, &format!("normalize {tier:?}"));
        }
    }

    #[test]
    fn sin_cos_matches_scalar_within_tolerance() {
        let mut input: Vec<f64> = vec![
            0.0,
            -0.0,
            1e-12,
            -1e-12,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
            -std::f64::consts::PI,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI / 4.0,
            -3.0 * std::f64::consts::PI / 4.0,
            1.234_567_89,
            -98.765_432_1,
            1e4,
            -1e4,
            99999.0,
            -99999.0,
            1e7,
            -1e7,
            1e300,
        ];
        let mut state = 0x0fed_cba9_8765_4321_u64;
        for _ in 0..257 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let unit = ((state >> 11) as f64) / ((1_u64 << 53) as f64);
            input.push((unit - 0.5) * 2.0 * std::f64::consts::PI * 100.0);
        }

        let mut ref_sin = vec![0.0; input.len()];
        let mut ref_cos = vec![0.0; input.len()];
        sin_cos_radians_scalar(&input, &mut ref_sin, &mut ref_cos);

        for tier in tiers_to_check() {
            let kernels = Kernels::with_tier(tier);
            let mut sin = vec![f64::NAN; input.len()];
            let mut cos = vec![f64::NAN; input.len()];
            kernels
                .sin_cos_radians(&input, &mut sin, &mut cos)
                .expect("valid input");
            assert_close(&sin, &ref_sin, 1e-12, &format!("sin {tier:?}"));
            assert_close(&cos, &ref_cos, 1e-12, &format!("cos {tier:?}"));
        }
    }

    #[test]
    fn mat3_vec3_soa_matches_scalar_and_is_linear() {
        let theta = 0.73_f64;
        let matrix = [
            [theta.cos(), -theta.sin(), 0.123_456_789_012_345],
            [theta.sin(), theta.cos(), -0.987_654_321_098_765],
            [0.0, 0.0, 1.0],
        ];
        let mut x = Vec::with_capacity(259);
        let mut y = Vec::with_capacity(259);
        let mut z = Vec::with_capacity(259);
        for index in 0..259_usize {
            let angle = index as f64 * 0.071;
            x.push(angle.cos() * 3.0);
            y.push(angle.sin() * 2.0);
            z.push((index as f64 * 0.13).sin());
        }

        let mut ref_x = vec![0.0; x.len()];
        let mut ref_y = vec![0.0; y.len()];
        let mut ref_z = vec![0.0; z.len()];
        mul_mat3_vec3_soa_scalar(&matrix, &x, &y, &z, &mut ref_x, &mut ref_y, &mut ref_z);

        for tier in tiers_to_check() {
            let kernels = Kernels::with_tier(tier);
            let mut out_x = vec![f64::NAN; x.len()];
            let mut out_y = vec![f64::NAN; y.len()];
            let mut out_z = vec![f64::NAN; z.len()];
            kernels
                .mul_mat3_vec3_soa(&matrix, &x, &y, &z, &mut out_x, &mut out_y, &mut out_z)
                .expect("valid input");
            assert_close(&out_x, &ref_x, 1e-12, &format!("mat3 x {tier:?}"));
            assert_close(&out_y, &ref_y, 1e-12, &format!("mat3 y {tier:?}"));
            assert_close(&out_z, &ref_z, 1e-12, &format!("mat3 z {tier:?}"));
        }
    }

    #[test]
    fn wrappers_reject_length_mismatch_and_non_finite_before_kernels() {
        let kernels = Kernels::detect();
        let mut out = [0.0; 2];
        assert_eq!(
            kernels.normalize_degrees_360(&[1.0, 2.0, 3.0], &mut out),
            Err(KernelError::LengthMismatch {
                expected: 3,
                found: 2
            })
        );
        let mut a = [0.0; 2];
        let mut b = [0.0; 2];
        assert_eq!(
            kernels.sin_cos_radians(&[0.0, 1.0, 2.0], &mut a, &mut b),
            Err(KernelError::LengthMismatch {
                expected: 3,
                found: 2
            })
        );
        assert_eq!(
            kernels.sin_cos_radians(&[0.0], &mut a[..1], &mut b[..2]),
            Err(KernelError::LengthMismatch {
                expected: 1,
                found: 2
            })
        );
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut out = [0.0; 1];
            assert_eq!(
                kernels.normalize_degrees_360(&[bad], &mut out),
                Err(KernelError::NonFinite {
                    input: "normalize_degrees_360.input"
                })
            );
            let mut s = [0.0; 1];
            let mut c = [0.0; 1];
            assert_eq!(
                kernels.sin_cos_radians(&[bad], &mut s, &mut c),
                Err(KernelError::NonFinite {
                    input: "sin_cos_radians.input"
                })
            );
        }
        let matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut ox = [0.0; 1];
        let mut oy = [0.0; 1];
        let mut oz = [0.0; 1];
        assert_eq!(
            kernels.mul_mat3_vec3_soa(
                &matrix,
                &[f64::NAN],
                &[0.0],
                &[0.0],
                &mut ox,
                &mut oy,
                &mut oz
            ),
            Err(KernelError::NonFinite {
                input: "mul_mat3_vec3_soa.x"
            })
        );
    }

    #[test]
    fn empty_batches_and_tails_are_handled() {
        let kernels = Kernels::detect();
        let mut empty_a: [f64; 0] = [];
        let mut empty_b: [f64; 0] = [];
        let mut empty_c: [f64; 0] = [];
        let mut empty_d: [f64; 0] = [];
        let mut empty_e: [f64; 0] = [];
        let mut empty_f: [f64; 0] = [];
        kernels
            .normalize_degrees_360(&[], &mut empty_a)
            .expect("empty normalize");
        kernels
            .sin_cos_radians(&[], &mut empty_b, &mut empty_c)
            .expect("empty sin_cos");
        let matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        kernels
            .mul_mat3_vec3_soa(
                &matrix,
                &[],
                &[],
                &[],
                &mut empty_d,
                &mut empty_e,
                &mut empty_f,
            )
            .expect("empty mat3");

        // Odd lengths exercise SIMD chunks plus scalar tail for every tier.
        for len in [1_usize, 2, 3, 4, 5, 6, 7, 9, 17] {
            let input: Vec<f64> = (0..len).map(|i| i as f64 * -123.456 + 720.0).collect();
            let mut reference = vec![0.0; len];
            normalize_degrees_360_scalar(&input, &mut reference);
            for tier in tiers_to_check() {
                let mut out = vec![f64::NAN; len];
                Kernels::with_tier(tier)
                    .normalize_degrees_360(&input, &mut out)
                    .expect("valid");
                assert_close(&out, &reference, 1e-12, &format!("tail len={len} {tier:?}"));
            }
        }
    }
}

//! x86_64 SIMD-ядра: AVX2+FMA, SSE4.1, SSE2.
//!
//! Это единственный файл в нашем коде с `unsafe`: он содержит вызовы
//! интринсиков и `#[target_feature]`-функции. Внешние функции модуля
//! безопасны, проверяют доступность CPU перед вызовом `target_feature`-кода
//! и откатываются на scalar-эталон, если инструкции недоступны.

#![allow(unsafe_code)]

use crate::{Tier, mul_mat3_vec3_soa_scalar, normalize_degrees_360_scalar, sin_cos_radians_scalar};

/// Порог, до которого SIMD-нормализация точно воспроизводит `rem_euclid`.
#[cfg(all(target_arch = "x86_64", feature = "simd"))]
const NORMALIZE_SIMD_LIMIT: f64 = 1.0e8;
/// Порог аргумента для полиномиального SIMD `sin/cos`.
#[cfg(all(target_arch = "x86_64", feature = "simd"))]
const SIN_COS_SIMD_LIMIT: f64 = 1.0e6;

pub(crate) fn normalize_degrees_360(tier: Tier, input: &[f64], out: &mut [f64]) {
    #[cfg(not(all(target_arch = "x86_64", feature = "simd")))]
    let _ = tier;
    #[cfg(all(target_arch = "x86_64", feature = "simd"))]
    {
        if input.iter().all(|value| value.abs() < NORMALIZE_SIMD_LIMIT) {
            match tier {
                Tier::Avx2Fma
                    if std::is_x86_feature_detected!("avx2")
                        && std::is_x86_feature_detected!("fma") =>
                {
                    // SAFETY: доступность avx2 и fma проверена выше; длины
                    // срезов равны (проверено безопасной обёрткой), а сами
                    // функции используют chunks_exact и скалярный хвост.
                    unsafe { normalize_degrees_360_avx2(input, out) };
                    return;
                }
                Tier::Sse41 if std::is_x86_feature_detected!("sse4.1") => {
                    // SAFETY: доступность sse4.1 проверена выше; длины и
                    // границы обеспечиваются chunks_exact и скалярным хвостом.
                    unsafe { normalize_degrees_360_sse41(input, out) };
                    return;
                }
                Tier::Sse2 if std::is_x86_feature_detected!("sse2") => {
                    // SAFETY: доступность sse2 проверена выше; длины и
                    // границы обеспечиваются chunks_exact и скалярным хвостом.
                    unsafe { normalize_degrees_360_sse2(input, out) };
                    return;
                }
                _ => {}
            }
        }
    }
    normalize_degrees_360_scalar(input, out);
}

pub(crate) fn sin_cos_radians(tier: Tier, input: &[f64], sin_out: &mut [f64], cos_out: &mut [f64]) {
    #[cfg(not(all(target_arch = "x86_64", feature = "simd")))]
    let _ = tier;
    #[cfg(all(target_arch = "x86_64", feature = "simd"))]
    {
        if input.iter().all(|value| value.abs() < SIN_COS_SIMD_LIMIT) {
            match tier {
                Tier::Avx2Fma
                    if std::is_x86_feature_detected!("avx2")
                        && std::is_x86_feature_detected!("fma") =>
                {
                    // SAFETY: доступность avx2 и fma проверена выше; длины
                    // всех трёх срезов равны; доступ к памяти ограничен
                    // chunks_exact и локальными буферами.
                    unsafe { sin_cos_radians_avx2(input, sin_out, cos_out) };
                    return;
                }
                Tier::Sse41 if std::is_x86_feature_detected!("sse4.1") => {
                    // SAFETY: доступность sse4.1 проверена выше; длины всех
                    // трёх срезов равны; доступ к памяти ограничен chunks_exact.
                    unsafe { sin_cos_radians_sse41(input, sin_out, cos_out) };
                    return;
                }
                Tier::Sse2 if std::is_x86_feature_detected!("sse2") => {
                    // SAFETY: доступность sse2 проверена выше; длины всех трёх
                    // срезов равны; доступ к памяти ограничен chunks_exact.
                    unsafe { sin_cos_radians_sse2(input, sin_out, cos_out) };
                    return;
                }
                _ => {}
            }
        }
    }
    sin_cos_radians_scalar(input, sin_out, cos_out);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn mul_mat3_vec3_soa(
    tier: Tier,
    matrix: &[[f64; 3]; 3],
    x: &[f64],
    y: &[f64],
    z: &[f64],
    out_x: &mut [f64],
    out_y: &mut [f64],
    out_z: &mut [f64],
) {
    #[cfg(not(all(target_arch = "x86_64", feature = "simd")))]
    let _ = tier;
    #[cfg(all(target_arch = "x86_64", feature = "simd"))]
    {
        match tier {
            Tier::Avx2Fma
                if std::is_x86_feature_detected!("avx2")
                    && std::is_x86_feature_detected!("fma") =>
            {
                // SAFETY: доступность avx2 и fma проверена; длины всех
                // срезов равны; чтение/запись идут через chunks_exact и
                // локальные массивы.
                unsafe {
                    mul_mat3_vec3_soa_avx2(matrix, x, y, z, out_x, out_y, out_z);
                }
                return;
            }
            Tier::Sse41 if std::is_x86_feature_detected!("sse4.1") => {
                // SAFETY: доступность sse4.1 проверена; длины всех срезов
                // равны; чтение/запись идут через chunks_exact.
                unsafe {
                    mul_mat3_vec3_soa_sse41(matrix, x, y, z, out_x, out_y, out_z);
                }
                return;
            }
            Tier::Sse2 if std::is_x86_feature_detected!("sse2") => {
                // SAFETY: доступность sse2 проверена; длины всех срезов равны;
                // чтение/запись идут через chunks_exact.
                unsafe {
                    mul_mat3_vec3_soa_sse2(matrix, x, y, z, out_x, out_y, out_z);
                }
                return;
            }
            _ => {}
        }
    }
    mul_mat3_vec3_soa_scalar(matrix, x, y, z, out_x, out_y, out_z);
}

#[cfg(all(target_arch = "x86_64", feature = "simd"))]
mod imp {
    use std::arch::x86_64::*;

    use crate::{mul_mat3_vec3_soa_scalar, normalize_degree_scalar};

    /// `pi/2`, разбитое на три части для точного восстановления аргумента.
    const PIO2_1: f64 = 1.570_796_326_734_125_6;
    const PIO2_2: f64 = 6.077_100_506_506_192e-11;
    const PIO2_3: f64 = 2.022_266_248_795_950_7e-21;
    /// `2/pi`.
    const FRAC_2_PI: f64 = 0.636_619_772_367_581_3;
    /// `1.5 * 2^52`: округление к ближайшему целому для |x| < 2^51.
    const ROUND_MAGIC: f64 = 6_755_399_441_055_744.0;

    #[inline]
    fn tail_normalize(input: &[f64], out: &mut [f64]) {
        for (dst, &src) in out.iter_mut().zip(input) {
            *dst = normalize_degree_scalar(src);
        }
    }

    // ===================== AVX2 + FMA =====================

    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn normalize_degrees_360_avx2(input: &[f64], out: &mut [f64]) {
        // SAFETY: функция вызывается только после проверки avx2+fma.
        // Все обращения к памяти выполняются к срезам равной длины через
        // chunks_exact(4); хвост обрабатывается scalar-кодом. Локальный
        // массив [f64; 4] имеет достаточный размер для loadu/storeu.
        unsafe {
            let v360 = _mm256_set1_pd(360.0);
            let vzero = _mm256_setzero_pd();
            let mut offset = 0_usize;
            for chunk in input.chunks_exact(4) {
                let x = _mm256_loadu_pd(chunk.as_ptr());
                let q = _mm256_floor_pd(_mm256_div_pd(x, v360));
                let r = _mm256_fnmadd_pd(q, v360, x);
                let bad_hi = _mm256_cmp_pd::<_CMP_GE_OQ>(r, v360);
                let bad_lo = _mm256_cmp_pd::<_CMP_LE_OQ>(r, vzero);
                let bad = _mm256_or_pd(bad_hi, bad_lo);
                let fixed = _mm256_blendv_pd(r, vzero, bad);
                let mut tmp = [0.0_f64; 4];
                _mm256_storeu_pd(tmp.as_mut_ptr(), fixed);
                out[offset..offset + 4].copy_from_slice(&tmp);
                offset += 4;
            }
            tail_normalize(&input[offset..], &mut out[offset..]);
        }
    }

    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn sin_cos_radians_avx2(
        input: &[f64],
        sin_out: &mut [f64],
        cos_out: &mut [f64],
    ) {
        // SAFETY: функция вызывается только после проверки avx2+fma.
        // Срезы равной длины; chunks_exact(4) гарантирует валидные указатели
        // на 4 элемента, локальные буферы [f64; 4] достаточны для storeu.
        unsafe {
            let inv_pi2 = _mm256_set1_pd(FRAC_2_PI);
            let magic = _mm256_set1_pd(ROUND_MAGIC);
            let p1 = _mm256_set1_pd(PIO2_1);
            let p2 = _mm256_set1_pd(PIO2_2);
            let p3 = _mm256_set1_pd(PIO2_3);
            let one = _mm256_set1_pd(1.0);
            let sign_mask = _mm256_set1_pd(-0.0);

            let s_c7 = _mm256_set1_pd(-1.0 / 1_307_674_368_000.0);
            let s_c6 = _mm256_set1_pd(1.0 / 6_227_020_800.0);
            let s_c5 = _mm256_set1_pd(-1.0 / 39_916_800.0);
            let s_c4 = _mm256_set1_pd(1.0 / 362_880.0);
            let s_c3 = _mm256_set1_pd(-1.0 / 5_040.0);
            let s_c2 = _mm256_set1_pd(1.0 / 120.0);
            let s_c1 = _mm256_set1_pd(-1.0 / 6.0);

            let c_c8 = _mm256_set1_pd(1.0 / 20_922_789_888_000.0);
            let c_c7 = _mm256_set1_pd(-1.0 / 87_178_291_200.0);
            let c_c6 = _mm256_set1_pd(1.0 / 479_001_600.0);
            let c_c5 = _mm256_set1_pd(-1.0 / 3_628_800.0);
            let c_c4 = _mm256_set1_pd(1.0 / 40_320.0);
            let c_c3 = _mm256_set1_pd(-1.0 / 720.0);
            let c_c2 = _mm256_set1_pd(1.0 / 24.0);
            let c_c1 = _mm256_set1_pd(-0.5);

            let mask3 = _mm_set1_epi32(3);
            let mut offset = 0_usize;
            for chunk in input.chunks_exact(4) {
                let x = _mm256_loadu_pd(chunk.as_ptr());
                // n = round_nearest(x * 2/pi)
                let n = _mm256_sub_pd(_mm256_add_pd(_mm256_mul_pd(x, inv_pi2), magic), magic);
                let n_int = _mm256_cvttpd_epi32(n);
                let q_int = _mm_and_si128(n_int, mask3);
                let q = _mm256_cvtepi32_pd(q_int);

                let y = _mm256_fnmadd_pd(n, p1, x);
                let y = _mm256_fnmadd_pd(n, p2, y);
                let y = _mm256_fnmadd_pd(n, p3, y);
                let y2 = _mm256_mul_pd(y, y);

                let mut s = _mm256_fmadd_pd(s_c7, y2, s_c6);
                s = _mm256_fmadd_pd(s, y2, s_c5);
                s = _mm256_fmadd_pd(s, y2, s_c4);
                s = _mm256_fmadd_pd(s, y2, s_c3);
                s = _mm256_fmadd_pd(s, y2, s_c2);
                s = _mm256_fmadd_pd(s, y2, s_c1);
                s = _mm256_fmadd_pd(s, y2, one);
                let s = _mm256_mul_pd(s, y);

                let mut c = _mm256_fmadd_pd(c_c8, y2, c_c7);
                c = _mm256_fmadd_pd(c, y2, c_c6);
                c = _mm256_fmadd_pd(c, y2, c_c5);
                c = _mm256_fmadd_pd(c, y2, c_c4);
                c = _mm256_fmadd_pd(c, y2, c_c3);
                c = _mm256_fmadd_pd(c, y2, c_c2);
                c = _mm256_fmadd_pd(c, y2, c_c1);
                c = _mm256_fmadd_pd(c, y2, one);

                let q1 = _mm256_cmp_pd::<_CMP_EQ_OQ>(q, _mm256_set1_pd(1.0));
                let q2 = _mm256_cmp_pd::<_CMP_EQ_OQ>(q, _mm256_set1_pd(2.0));
                let q3 = _mm256_cmp_pd::<_CMP_EQ_OQ>(q, _mm256_set1_pd(3.0));
                let swap = _mm256_or_pd(q1, q3);
                let neg_sin = _mm256_or_pd(q2, q3);
                let neg_cos = _mm256_or_pd(q1, q2);

                let s_swapped = _mm256_blendv_pd(s, c, swap);
                let c_swapped = _mm256_blendv_pd(c, s, swap);
                let s_final = _mm256_xor_pd(s_swapped, _mm256_and_pd(neg_sin, sign_mask));
                let c_final = _mm256_xor_pd(c_swapped, _mm256_and_pd(neg_cos, sign_mask));

                let mut tmp_s = [0.0_f64; 4];
                let mut tmp_c = [0.0_f64; 4];
                _mm256_storeu_pd(tmp_s.as_mut_ptr(), s_final);
                _mm256_storeu_pd(tmp_c.as_mut_ptr(), c_final);
                sin_out[offset..offset + 4].copy_from_slice(&tmp_s);
                cos_out[offset..offset + 4].copy_from_slice(&tmp_c);
                offset += 4;
            }
            for index in offset..input.len() {
                let (s, c) = input[index].sin_cos();
                sin_out[index] = s;
                cos_out[index] = c;
            }
        }
    }

    #[target_feature(enable = "avx2,fma")]
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn mul_mat3_vec3_soa_avx2(
        matrix: &[[f64; 3]; 3],
        x: &[f64],
        y: &[f64],
        z: &[f64],
        out_x: &mut [f64],
        out_y: &mut [f64],
        out_z: &mut [f64],
    ) {
        // SAFETY: функция вызывается после проверки avx2+fma; все срезы
        // равной длины; chunks_exact(4) даёт валидные указатели на 4 f64;
        // локальные буферы достаточны для storeu.
        unsafe {
            let m00 = _mm256_set1_pd(matrix[0][0]);
            let m01 = _mm256_set1_pd(matrix[0][1]);
            let m02 = _mm256_set1_pd(matrix[0][2]);
            let m10 = _mm256_set1_pd(matrix[1][0]);
            let m11 = _mm256_set1_pd(matrix[1][1]);
            let m12 = _mm256_set1_pd(matrix[1][2]);
            let m20 = _mm256_set1_pd(matrix[2][0]);
            let m21 = _mm256_set1_pd(matrix[2][1]);
            let m22 = _mm256_set1_pd(matrix[2][2]);

            for (((cx, cy), cz), ((ox, oy), oz)) in x
                .chunks_exact(4)
                .zip(y.chunks_exact(4))
                .zip(z.chunks_exact(4))
                .zip(
                    out_x
                        .chunks_exact_mut(4)
                        .zip(out_y.chunks_exact_mut(4))
                        .zip(out_z.chunks_exact_mut(4)),
                )
            {
                let vx = _mm256_loadu_pd(cx.as_ptr());
                let vy = _mm256_loadu_pd(cy.as_ptr());
                let vz = _mm256_loadu_pd(cz.as_ptr());
                let rx = _mm256_fmadd_pd(m00, vx, _mm256_fmadd_pd(m01, vy, _mm256_mul_pd(m02, vz)));
                let ry = _mm256_fmadd_pd(m10, vx, _mm256_fmadd_pd(m11, vy, _mm256_mul_pd(m12, vz)));
                let rz = _mm256_fmadd_pd(m20, vx, _mm256_fmadd_pd(m21, vy, _mm256_mul_pd(m22, vz)));
                let mut tmp = [0.0_f64; 4];
                _mm256_storeu_pd(tmp.as_mut_ptr(), rx);
                ox.copy_from_slice(&tmp);
                _mm256_storeu_pd(tmp.as_mut_ptr(), ry);
                oy.copy_from_slice(&tmp);
                _mm256_storeu_pd(tmp.as_mut_ptr(), rz);
                oz.copy_from_slice(&tmp);
            }
            // Хвост: индексация по общей длине (равенство длин проверено).
            let start = x.len() - x.len() % 4;
            mul_mat3_vec3_soa_scalar(
                matrix,
                &x[start..],
                &y[start..],
                &z[start..],
                &mut out_x[start..],
                &mut out_y[start..],
                &mut out_z[start..],
            );
        }
    }

    // ===================== SSE4.1 =====================

    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn normalize_degrees_360_sse41(input: &[f64], out: &mut [f64]) {
        // SAFETY: функция вызывается после проверки sse4.1; срезы равной
        // длины; chunks_exact(2) и локальный буфер [f64; 2] обеспечивают
        // корректные границы памяти.
        unsafe {
            let v360 = _mm_set1_pd(360.0);
            let vzero = _mm_setzero_pd();
            let mut offset = 0_usize;
            for chunk in input.chunks_exact(2) {
                let x = _mm_loadu_pd(chunk.as_ptr());
                let q = _mm_floor_pd(_mm_div_pd(x, v360));
                let r = _mm_sub_pd(x, _mm_mul_pd(q, v360));
                let bad_hi = _mm_cmp_pd::<_CMP_GE_OQ>(r, v360);
                let bad_lo = _mm_cmp_pd::<_CMP_LE_OQ>(r, vzero);
                let bad = _mm_or_pd(bad_hi, bad_lo);
                let fixed = _mm_blendv_pd(r, vzero, bad);
                let mut tmp = [0.0_f64; 2];
                _mm_storeu_pd(tmp.as_mut_ptr(), fixed);
                out[offset..offset + 2].copy_from_slice(&tmp);
                offset += 2;
            }
            tail_normalize(&input[offset..], &mut out[offset..]);
        }
    }

    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn sin_cos_radians_sse41(
        input: &[f64],
        sin_out: &mut [f64],
        cos_out: &mut [f64],
    ) {
        // SAFETY: функция вызывается после проверки sse4.1; срезы равной
        // длины; chunks_exact(2) и локальные буферы [f64; 2] валидны.
        unsafe {
            let inv_pi2 = _mm_set1_pd(FRAC_2_PI);
            let magic = _mm_set1_pd(ROUND_MAGIC);
            let p1 = _mm_set1_pd(PIO2_1);
            let p2 = _mm_set1_pd(PIO2_2);
            let p3 = _mm_set1_pd(PIO2_3);
            let one = _mm_set1_pd(1.0);
            let sign_mask = _mm_set1_pd(-0.0);

            let s_c7 = _mm_set1_pd(-1.0 / 1_307_674_368_000.0);
            let s_c6 = _mm_set1_pd(1.0 / 6_227_020_800.0);
            let s_c5 = _mm_set1_pd(-1.0 / 39_916_800.0);
            let s_c4 = _mm_set1_pd(1.0 / 362_880.0);
            let s_c3 = _mm_set1_pd(-1.0 / 5_040.0);
            let s_c2 = _mm_set1_pd(1.0 / 120.0);
            let s_c1 = _mm_set1_pd(-1.0 / 6.0);

            let c_c8 = _mm_set1_pd(1.0 / 20_922_789_888_000.0);
            let c_c7 = _mm_set1_pd(-1.0 / 87_178_291_200.0);
            let c_c6 = _mm_set1_pd(1.0 / 479_001_600.0);
            let c_c5 = _mm_set1_pd(-1.0 / 3_628_800.0);
            let c_c4 = _mm_set1_pd(1.0 / 40_320.0);
            let c_c3 = _mm_set1_pd(-1.0 / 720.0);
            let c_c2 = _mm_set1_pd(1.0 / 24.0);
            let c_c1 = _mm_set1_pd(-0.5);
            let mask3 = _mm_set1_epi32(3);

            let mut offset = 0_usize;
            for chunk in input.chunks_exact(2) {
                let x = _mm_loadu_pd(chunk.as_ptr());
                let n = _mm_sub_pd(_mm_add_pd(_mm_mul_pd(x, inv_pi2), magic), magic);
                let q_int = _mm_and_si128(_mm_cvttpd_epi32(n), mask3);
                let q = _mm_cvtepi32_pd(q_int);

                let y = _mm_sub_pd(x, _mm_mul_pd(n, p1));
                let y = _mm_sub_pd(y, _mm_mul_pd(n, p2));
                let y = _mm_sub_pd(y, _mm_mul_pd(n, p3));
                let y2 = _mm_mul_pd(y, y);

                let mut s = _mm_add_pd(_mm_mul_pd(s_c7, y2), s_c6);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c5);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c4);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c3);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c2);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c1);
                s = _mm_add_pd(_mm_mul_pd(s, y2), one);
                let s = _mm_mul_pd(s, y);

                let mut c = _mm_add_pd(_mm_mul_pd(c_c8, y2), c_c7);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c6);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c5);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c4);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c3);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c2);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c1);
                c = _mm_add_pd(_mm_mul_pd(c, y2), one);

                let q1 = _mm_cmp_pd::<_CMP_EQ_OQ>(q, _mm_set1_pd(1.0));
                let q2 = _mm_cmp_pd::<_CMP_EQ_OQ>(q, _mm_set1_pd(2.0));
                let q3 = _mm_cmp_pd::<_CMP_EQ_OQ>(q, _mm_set1_pd(3.0));
                let swap = _mm_or_pd(q1, q3);
                let neg_sin = _mm_or_pd(q2, q3);
                let neg_cos = _mm_or_pd(q1, q2);

                let s_swapped = _mm_blendv_pd(s, c, swap);
                let c_swapped = _mm_blendv_pd(c, s, swap);
                let s_final = _mm_xor_pd(s_swapped, _mm_and_pd(neg_sin, sign_mask));
                let c_final = _mm_xor_pd(c_swapped, _mm_and_pd(neg_cos, sign_mask));

                let mut tmp_s = [0.0_f64; 2];
                let mut tmp_c = [0.0_f64; 2];
                _mm_storeu_pd(tmp_s.as_mut_ptr(), s_final);
                _mm_storeu_pd(tmp_c.as_mut_ptr(), c_final);
                sin_out[offset..offset + 2].copy_from_slice(&tmp_s);
                cos_out[offset..offset + 2].copy_from_slice(&tmp_c);
                offset += 2;
            }
            for index in offset..input.len() {
                let (s, c) = input[index].sin_cos();
                sin_out[index] = s;
                cos_out[index] = c;
            }
        }
    }

    #[target_feature(enable = "sse4.1")]
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn mul_mat3_vec3_soa_sse41(
        matrix: &[[f64; 3]; 3],
        x: &[f64],
        y: &[f64],
        z: &[f64],
        out_x: &mut [f64],
        out_y: &mut [f64],
        out_z: &mut [f64],
    ) {
        // SAFETY: функция вызывается после проверки sse4.1; срезы равной
        // длины; chunks_exact(2) и локальные буферы [f64; 2] валидны.
        unsafe {
            let m00 = _mm_set1_pd(matrix[0][0]);
            let m01 = _mm_set1_pd(matrix[0][1]);
            let m02 = _mm_set1_pd(matrix[0][2]);
            let m10 = _mm_set1_pd(matrix[1][0]);
            let m11 = _mm_set1_pd(matrix[1][1]);
            let m12 = _mm_set1_pd(matrix[1][2]);
            let m20 = _mm_set1_pd(matrix[2][0]);
            let m21 = _mm_set1_pd(matrix[2][1]);
            let m22 = _mm_set1_pd(matrix[2][2]);

            for (((cx, cy), cz), ((ox, oy), oz)) in x
                .chunks_exact(2)
                .zip(y.chunks_exact(2))
                .zip(z.chunks_exact(2))
                .zip(
                    out_x
                        .chunks_exact_mut(2)
                        .zip(out_y.chunks_exact_mut(2))
                        .zip(out_z.chunks_exact_mut(2)),
                )
            {
                let vx = _mm_loadu_pd(cx.as_ptr());
                let vy = _mm_loadu_pd(cy.as_ptr());
                let vz = _mm_loadu_pd(cz.as_ptr());
                let rx = _mm_add_pd(
                    _mm_mul_pd(m00, vx),
                    _mm_add_pd(_mm_mul_pd(m01, vy), _mm_mul_pd(m02, vz)),
                );
                let ry = _mm_add_pd(
                    _mm_mul_pd(m10, vx),
                    _mm_add_pd(_mm_mul_pd(m11, vy), _mm_mul_pd(m12, vz)),
                );
                let rz = _mm_add_pd(
                    _mm_mul_pd(m20, vx),
                    _mm_add_pd(_mm_mul_pd(m21, vy), _mm_mul_pd(m22, vz)),
                );
                let mut tmp = [0.0_f64; 2];
                _mm_storeu_pd(tmp.as_mut_ptr(), rx);
                ox.copy_from_slice(&tmp);
                _mm_storeu_pd(tmp.as_mut_ptr(), ry);
                oy.copy_from_slice(&tmp);
                _mm_storeu_pd(tmp.as_mut_ptr(), rz);
                oz.copy_from_slice(&tmp);
            }
            let start = x.len() - x.len() % 2;
            mul_mat3_vec3_soa_scalar(
                matrix,
                &x[start..],
                &y[start..],
                &z[start..],
                &mut out_x[start..],
                &mut out_y[start..],
                &mut out_z[start..],
            );
        }
    }

    // ===================== SSE2 =====================

    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn normalize_degrees_360_sse2(input: &[f64], out: &mut [f64]) {
        // SAFETY: функция вызывается после проверки sse2; срезы равной длины;
        // |x| < 1e8 гарантирует, что x/360 помещается в i32; chunks_exact(2)
        // и локальный буфер [f64; 2] валидны.
        unsafe {
            let v360 = _mm_set1_pd(360.0);
            let vzero = _mm_setzero_pd();
            let vone = _mm_set1_pd(1.0);
            let mut offset = 0_usize;
            for chunk in input.chunks_exact(2) {
                let x = _mm_loadu_pd(chunk.as_ptr());
                let z = _mm_div_pd(x, v360);
                let z_trunc = _mm_cvtepi32_pd(_mm_cvttpd_epi32(z));
                let negative_fraction = _mm_cmplt_pd(z, z_trunc);
                let floor = _mm_sub_pd(z_trunc, _mm_and_pd(negative_fraction, vone));
                let r = _mm_sub_pd(x, _mm_mul_pd(floor, v360));
                let bad_hi = _mm_cmp_pd::<_CMP_GE_OQ>(r, v360);
                let bad_lo = _mm_cmp_pd::<_CMP_LE_OQ>(r, vzero);
                let bad = _mm_or_pd(bad_hi, bad_lo);
                let fixed = _mm_or_pd(_mm_and_pd(bad, vzero), _mm_andnot_pd(bad, r));
                let mut tmp = [0.0_f64; 2];
                _mm_storeu_pd(tmp.as_mut_ptr(), fixed);
                out[offset..offset + 2].copy_from_slice(&tmp);
                offset += 2;
            }
            tail_normalize(&input[offset..], &mut out[offset..]);
        }
    }

    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn sin_cos_radians_sse2(
        input: &[f64],
        sin_out: &mut [f64],
        cos_out: &mut [f64],
    ) {
        // SAFETY: функция вызывается после проверки sse2; срезы равной длины;
        // |x| < 1e6 гарантирует, что n помещается в i32; chunks_exact(2) и
        // локальные буферы [f64; 2] валидны.
        unsafe {
            let inv_pi2 = _mm_set1_pd(FRAC_2_PI);
            let magic = _mm_set1_pd(ROUND_MAGIC);
            let p1 = _mm_set1_pd(PIO2_1);
            let p2 = _mm_set1_pd(PIO2_2);
            let p3 = _mm_set1_pd(PIO2_3);
            let one = _mm_set1_pd(1.0);
            let sign_mask = _mm_set1_pd(-0.0);

            let s_c7 = _mm_set1_pd(-1.0 / 1_307_674_368_000.0);
            let s_c6 = _mm_set1_pd(1.0 / 6_227_020_800.0);
            let s_c5 = _mm_set1_pd(-1.0 / 39_916_800.0);
            let s_c4 = _mm_set1_pd(1.0 / 362_880.0);
            let s_c3 = _mm_set1_pd(-1.0 / 5_040.0);
            let s_c2 = _mm_set1_pd(1.0 / 120.0);
            let s_c1 = _mm_set1_pd(-1.0 / 6.0);

            let c_c8 = _mm_set1_pd(1.0 / 20_922_789_888_000.0);
            let c_c7 = _mm_set1_pd(-1.0 / 87_178_291_200.0);
            let c_c6 = _mm_set1_pd(1.0 / 479_001_600.0);
            let c_c5 = _mm_set1_pd(-1.0 / 3_628_800.0);
            let c_c4 = _mm_set1_pd(1.0 / 40_320.0);
            let c_c3 = _mm_set1_pd(-1.0 / 720.0);
            let c_c2 = _mm_set1_pd(1.0 / 24.0);
            let c_c1 = _mm_set1_pd(-0.5);
            let mask3 = _mm_set1_epi32(3);

            let mut offset = 0_usize;
            for chunk in input.chunks_exact(2) {
                let x = _mm_loadu_pd(chunk.as_ptr());
                let n = _mm_sub_pd(_mm_add_pd(_mm_mul_pd(x, inv_pi2), magic), magic);
                let q_int = _mm_and_si128(_mm_cvttpd_epi32(n), mask3);
                let q = _mm_cvtepi32_pd(q_int);

                let y = _mm_sub_pd(x, _mm_mul_pd(n, p1));
                let y = _mm_sub_pd(y, _mm_mul_pd(n, p2));
                let y = _mm_sub_pd(y, _mm_mul_pd(n, p3));
                let y2 = _mm_mul_pd(y, y);

                let mut s = _mm_add_pd(_mm_mul_pd(s_c7, y2), s_c6);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c5);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c4);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c3);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c2);
                s = _mm_add_pd(_mm_mul_pd(s, y2), s_c1);
                s = _mm_add_pd(_mm_mul_pd(s, y2), one);
                let s = _mm_mul_pd(s, y);

                let mut c = _mm_add_pd(_mm_mul_pd(c_c8, y2), c_c7);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c6);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c5);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c4);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c3);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c2);
                c = _mm_add_pd(_mm_mul_pd(c, y2), c_c1);
                c = _mm_add_pd(_mm_mul_pd(c, y2), one);

                let q1 = _mm_cmp_pd::<_CMP_EQ_OQ>(q, _mm_set1_pd(1.0));
                let q2 = _mm_cmp_pd::<_CMP_EQ_OQ>(q, _mm_set1_pd(2.0));
                let q3 = _mm_cmp_pd::<_CMP_EQ_OQ>(q, _mm_set1_pd(3.0));
                let swap = _mm_or_pd(q1, q3);
                let neg_sin = _mm_or_pd(q2, q3);
                let neg_cos = _mm_or_pd(q1, q2);

                // blend: swap ? c : s (маска swap — все единицы или нули).
                let s_swapped = _mm_or_pd(_mm_and_pd(swap, c), _mm_andnot_pd(swap, s));
                let c_swapped = _mm_or_pd(_mm_and_pd(swap, s), _mm_andnot_pd(swap, c));
                let s_final = _mm_xor_pd(s_swapped, _mm_and_pd(neg_sin, sign_mask));
                let c_final = _mm_xor_pd(c_swapped, _mm_and_pd(neg_cos, sign_mask));

                let mut tmp_s = [0.0_f64; 2];
                let mut tmp_c = [0.0_f64; 2];
                _mm_storeu_pd(tmp_s.as_mut_ptr(), s_final);
                _mm_storeu_pd(tmp_c.as_mut_ptr(), c_final);
                sin_out[offset..offset + 2].copy_from_slice(&tmp_s);
                cos_out[offset..offset + 2].copy_from_slice(&tmp_c);
                offset += 2;
            }
            for index in offset..input.len() {
                let (s, c) = input[index].sin_cos();
                sin_out[index] = s;
                cos_out[index] = c;
            }
        }
    }

    #[target_feature(enable = "sse2")]
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn mul_mat3_vec3_soa_sse2(
        matrix: &[[f64; 3]; 3],
        x: &[f64],
        y: &[f64],
        z: &[f64],
        out_x: &mut [f64],
        out_y: &mut [f64],
        out_z: &mut [f64],
    ) {
        // SAFETY: функция вызывается после проверки sse2; срезы равной длины;
        // chunks_exact(2) и локальные буферы [f64; 2] валидны.
        unsafe {
            let m00 = _mm_set1_pd(matrix[0][0]);
            let m01 = _mm_set1_pd(matrix[0][1]);
            let m02 = _mm_set1_pd(matrix[0][2]);
            let m10 = _mm_set1_pd(matrix[1][0]);
            let m11 = _mm_set1_pd(matrix[1][1]);
            let m12 = _mm_set1_pd(matrix[1][2]);
            let m20 = _mm_set1_pd(matrix[2][0]);
            let m21 = _mm_set1_pd(matrix[2][1]);
            let m22 = _mm_set1_pd(matrix[2][2]);

            for (((cx, cy), cz), ((ox, oy), oz)) in x
                .chunks_exact(2)
                .zip(y.chunks_exact(2))
                .zip(z.chunks_exact(2))
                .zip(
                    out_x
                        .chunks_exact_mut(2)
                        .zip(out_y.chunks_exact_mut(2))
                        .zip(out_z.chunks_exact_mut(2)),
                )
            {
                let vx = _mm_loadu_pd(cx.as_ptr());
                let vy = _mm_loadu_pd(cy.as_ptr());
                let vz = _mm_loadu_pd(cz.as_ptr());
                let rx = _mm_add_pd(
                    _mm_mul_pd(m00, vx),
                    _mm_add_pd(_mm_mul_pd(m01, vy), _mm_mul_pd(m02, vz)),
                );
                let ry = _mm_add_pd(
                    _mm_mul_pd(m10, vx),
                    _mm_add_pd(_mm_mul_pd(m11, vy), _mm_mul_pd(m12, vz)),
                );
                let rz = _mm_add_pd(
                    _mm_mul_pd(m20, vx),
                    _mm_add_pd(_mm_mul_pd(m21, vy), _mm_mul_pd(m22, vz)),
                );
                let mut tmp = [0.0_f64; 2];
                _mm_storeu_pd(tmp.as_mut_ptr(), rx);
                ox.copy_from_slice(&tmp);
                _mm_storeu_pd(tmp.as_mut_ptr(), ry);
                oy.copy_from_slice(&tmp);
                _mm_storeu_pd(tmp.as_mut_ptr(), rz);
                oz.copy_from_slice(&tmp);
            }
            let start = x.len() - x.len() % 2;
            mul_mat3_vec3_soa_scalar(
                matrix,
                &x[start..],
                &y[start..],
                &z[start..],
                &mut out_x[start..],
                &mut out_y[start..],
                &mut out_z[start..],
            );
        }
    }
}

#[cfg(all(target_arch = "x86_64", feature = "simd"))]
use imp::{
    mul_mat3_vec3_soa_avx2, mul_mat3_vec3_soa_sse2, mul_mat3_vec3_soa_sse41,
    normalize_degrees_360_avx2, normalize_degrees_360_sse2, normalize_degrees_360_sse41,
    sin_cos_radians_avx2, sin_cos_radians_sse2, sin_cos_radians_sse41,
};

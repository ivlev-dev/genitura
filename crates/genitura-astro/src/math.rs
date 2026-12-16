//! Углы, векторы, матрицы 3×3 и сферические/декартовы преобразования.
//!
//! Внутри астрономического слоя все углы — в радианах; на границе
//! предметных типов (`EclipticLongitude`, `EclipticLatitude`) — в градусах.
//! Публичные функции проверяют конечность входов (S-02) и не допускают
//! `NaN`/бесконечность в результате.

use genitura_core::{Error, InputError};

/// Число `π`.
pub const PI: f64 = std::f64::consts::PI;
/// Полный оборот `2π`.
pub const TAU: f64 = std::f64::consts::TAU;
/// Перевод градусов в радианы.
pub const DEG_TO_RAD: f64 = PI / 180.0;
/// Перевод радиан в градусы.
pub const RAD_TO_DEG: f64 = 180.0 / PI;
/// Одна угловая секунда в радианах.
pub const ARCSEC_TO_RAD: f64 = PI / (180.0 * 3600.0);
/// Одна угловая секунда в градусах.
pub const ARCSEC_TO_DEG: f64 = 1.0 / 3600.0;

/// Юлианская дата J2000.0 (2000-01-01 12:00 TT).
pub const JD_J2000: f64 = 2_451_545.0;
/// Дней в юлианском веке.
pub const DAYS_PER_JULIAN_CENTURY: f64 = 36_525.0;
/// Начало гарантированного диапазона: 1600-01-01 00:00 TT (пролептический
/// григорианский календарь), JD 2305447.5.
pub const JD_GUARANTEED_START: f64 = 2_305_447.5;
/// Конец гарантированного диапазона (исключительно): 2401-01-01 00:00 TT,
/// JD 2598007.5.
pub const JD_GUARANTEED_END: f64 = 2_598_007.5;
/// Скорость света в AU/сутки: c = 299792458 м/с (точно), AU = 149597870700 м
/// (точно МАС 2012), 86400 с/сутки.
pub const SPEED_OF_LIGHT_AU_PER_DAY: f64 = 173.144_632_674_240_34;
/// Астрономическая единица в метрах (точно, IAU 2012).
pub const AU_IN_METERS: f64 = 149_597_870_700.0;

#[inline]
pub(crate) fn require_finite_value(value: f64, field: &'static str) -> Result<(), Error> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(Error::Input(InputError::NonFinite { field }))
    }
}

#[inline]
pub(crate) fn require_finite_vec(vector: [f64; 3], field: &'static str) -> Result<(), Error> {
    if vector.iter().all(|component| component.is_finite()) {
        Ok(())
    } else {
        Err(Error::Input(InputError::NonFinite { field }))
    }
}

#[inline]
pub(crate) fn clear_negative_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Нормализует градусы в `[0, 360)` без приведения к целым типам.
pub fn normalize_degrees_360(degrees: f64) -> Result<f64, Error> {
    require_finite_value(degrees, "degrees")?;
    let remainder = degrees.rem_euclid(360.0);
    let normalized = if remainder.is_finite() && remainder > 0.0 && remainder < 360.0 {
        remainder
    } else {
        0.0
    };
    Ok(clear_negative_zero(normalized))
}

/// Нормализует градусы в `[-180, 180)`.
pub fn normalize_degrees_180(degrees: f64) -> Result<f64, Error> {
    let normalized = normalize_degrees_360(degrees)?;
    let value = if normalized >= 180.0 {
        normalized - 360.0
    } else {
        normalized
    };
    Ok(clear_negative_zero(value))
}

/// Нормализует радианы в `[0, 2π)`.
pub fn normalize_radians(radians: f64) -> Result<f64, Error> {
    require_finite_value(radians, "radians")?;
    let remainder = radians.rem_euclid(TAU);
    let normalized = if remainder.is_finite() && remainder > 0.0 && remainder < TAU {
        remainder
    } else {
        0.0
    };
    Ok(clear_negative_zero(normalized))
}

/// Приводит разность углов в радианах в `(-π, π]`.
pub fn wrap_radians_pi(radians: f64) -> Result<f64, Error> {
    let normalized = normalize_radians(radians)?;
    let wrapped = if normalized > PI {
        normalized - TAU
    } else {
        normalized
    };
    Ok(clear_negative_zero(wrapped))
}

/// Приводит разность углов в градусах в `(-180, 180]`.
pub fn wrap_degrees_180(degrees: f64) -> Result<f64, Error> {
    let normalized = normalize_degrees_360(degrees)?;
    let wrapped = if normalized > 180.0 {
        normalized - 360.0
    } else {
        normalized
    };
    Ok(clear_negative_zero(wrapped))
}

/// Произведение векторов (скалярное).
pub fn dot_product(a: [f64; 3], b: [f64; 3]) -> Result<f64, Error> {
    require_finite_vec(a, "vector_a")?;
    require_finite_vec(b, "vector_b")?;
    Ok(a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
}

/// Векторное произведение.
pub fn cross_product(a: [f64; 3], b: [f64; 3]) -> Result<[f64; 3], Error> {
    require_finite_vec(a, "vector_a")?;
    require_finite_vec(b, "vector_b")?;
    Ok([
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ])
}

/// Евклидова норма вектора.
pub fn vector_length(vector: [f64; 3]) -> Result<f64, Error> {
    require_finite_vec(vector, "vector")?;
    Ok(vector_norm(vector))
}

/// Нормализует ненулевой вектор; нулевой и не-конечный вектор — ошибка.
pub fn normalize_vector(vector: [f64; 3]) -> Result<[f64; 3], Error> {
    require_finite_vec(vector, "vector")?;
    let norm = vector_norm(vector);
    if !norm.is_finite() || norm == 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "vector",
            message: "cannot normalize zero or non-finite vector",
        }));
    }
    Ok(vector_scale(vector, 1.0 / norm))
}

pub(crate) fn vector_norm(vector: [f64; 3]) -> f64 {
    (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt()
}

pub(crate) fn cross_product_inner(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn vector_add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn vector_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn vector_scale(vector: [f64; 3], factor: f64) -> [f64; 3] {
    [vector[0] * factor, vector[1] * factor, vector[2] * factor]
}

/// Матрица вращения/преобразования 3×3 с конечными элементами.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix3 {
    rows: [[f64; 3]; 3],
}

impl Matrix3 {
    /// Создаёт матрицу, проверяя конечность всех элементов.
    pub fn from_rows(rows: [[f64; 3]; 3]) -> Result<Self, Error> {
        for row in rows {
            require_finite_vec(row, "matrix3")?;
        }
        Ok(Self { rows })
    }

    /// Единичная матрица.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// Строки матрицы.
    #[must_use]
    pub fn rows(self) -> [[f64; 3]; 3] {
        self.rows
    }

    /// Транспонированная матрица.
    #[must_use]
    pub fn transpose(self) -> Self {
        Self {
            rows: [
                [self.rows[0][0], self.rows[1][0], self.rows[2][0]],
                [self.rows[0][1], self.rows[1][1], self.rows[2][1]],
                [self.rows[0][2], self.rows[1][2], self.rows[2][2]],
            ],
        }
    }

    /// Умножение матрицы на вектор-столбец.
    pub fn mul_vec(self, vector: [f64; 3]) -> Result<[f64; 3], Error> {
        require_finite_vec(vector, "vector")?;
        let out = self.mul_vec_inner(vector);
        require_finite_vec(out, "matrix3_result")?;
        Ok(out)
    }

    pub(crate) fn mul_vec_inner(self, vector: [f64; 3]) -> [f64; 3] {
        [
            self.rows[0][0] * vector[0] + self.rows[0][1] * vector[1] + self.rows[0][2] * vector[2],
            self.rows[1][0] * vector[0] + self.rows[1][1] * vector[1] + self.rows[1][2] * vector[2],
            self.rows[2][0] * vector[0] + self.rows[2][1] * vector[1] + self.rows[2][2] * vector[2],
        ]
    }

    /// Умножение двух матриц 3×3: `self * other`.
    #[must_use]
    pub fn mul_mat(self, other: Self) -> Self {
        let a = self.rows;
        let b = other.rows;
        let mut out = [[0.0; 3]; 3];
        for (row_index, out_row) in out.iter_mut().enumerate() {
            for (column_index, cell) in out_row.iter_mut().enumerate() {
                *cell = a[row_index][0] * b[0][column_index]
                    + a[row_index][1] * b[1][column_index]
                    + a[row_index][2] * b[2][column_index];
            }
        }
        Self { rows: out }
    }
}

/// Матрица пассивного вращения вокруг оси X (соглашение SOFA/ERFA `Rx`).
pub fn rotation_x(angle_rad: f64) -> Result<Matrix3, Error> {
    require_finite_value(angle_rad, "angle_rad")?;
    let (sin, cos) = angle_rad.sin_cos();
    Matrix3::from_rows([[1.0, 0.0, 0.0], [0.0, cos, sin], [0.0, -sin, cos]])
}

/// Матрица пассивного вращения вокруг оси Y (соглашение SOFA/ERFA `Ry`).
pub fn rotation_y(angle_rad: f64) -> Result<Matrix3, Error> {
    require_finite_value(angle_rad, "angle_rad")?;
    let (sin, cos) = angle_rad.sin_cos();
    Matrix3::from_rows([[cos, 0.0, -sin], [0.0, 1.0, 0.0], [sin, 0.0, cos]])
}

/// Матрица пассивного вращения вокруг оси Z (соглашение SOFA/ERFA `Rz`).
pub fn rotation_z(angle_rad: f64) -> Result<Matrix3, Error> {
    require_finite_value(angle_rad, "angle_rad")?;
    let (sin, cos) = angle_rad.sin_cos();
    Matrix3::from_rows([[cos, sin, 0.0], [-sin, cos, 0.0], [0.0, 0.0, 1.0]])
}

pub(crate) fn rotation_x_inner(angle_rad: f64) -> Matrix3 {
    let (sin, cos) = angle_rad.sin_cos();
    Matrix3 {
        rows: [[1.0, 0.0, 0.0], [0.0, cos, sin], [0.0, -sin, cos]],
    }
}

pub(crate) fn rotation_z_inner(angle_rad: f64) -> Matrix3 {
    let (sin, cos) = angle_rad.sin_cos();
    Matrix3 {
        rows: [[cos, sin, 0.0], [-sin, cos, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// Сферические координаты: радиус, долгота в `[0, 2π)`, широта в `[-π/2, π/2]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spherical {
    radius: f64,
    longitude_rad: f64,
    latitude_rad: f64,
}

impl Spherical {
    /// Создаёт сферические координаты, нормализуя долготу и проверяя диапазоны.
    pub fn new(radius: f64, longitude_rad: f64, latitude_rad: f64) -> Result<Self, Error> {
        require_finite_value(radius, "radius")?;
        require_finite_value(longitude_rad, "longitude_rad")?;
        require_finite_value(latitude_rad, "latitude_rad")?;
        if radius < 0.0 {
            return Err(Error::Input(InputError::OutOfRange { field: "radius" }));
        }
        if !(-std::f64::consts::FRAC_PI_2..=std::f64::consts::FRAC_PI_2).contains(&latitude_rad) {
            return Err(Error::Input(InputError::OutOfRange {
                field: "latitude_rad",
            }));
        }
        Ok(Self {
            radius: clear_negative_zero(radius),
            longitude_rad: normalize_radians(longitude_rad)?,
            latitude_rad: clear_negative_zero(latitude_rad),
        })
    }

    /// Радиус.
    #[must_use]
    pub fn radius(self) -> f64 {
        self.radius
    }

    /// Долгота в радианах, `[0, 2π)`.
    #[must_use]
    pub fn longitude_rad(self) -> f64 {
        self.longitude_rad
    }

    /// Широта в радианах, `[-π/2, π/2]`.
    #[must_use]
    pub fn latitude_rad(self) -> f64 {
        self.latitude_rad
    }
}

/// Переводит сферические координаты в декартовы.
pub fn spherical_to_cartesian(spherical: Spherical) -> [f64; 3] {
    let (sin_lat, cos_lat) = spherical.latitude_rad.sin_cos();
    let (sin_lon, cos_lon) = spherical.longitude_rad.sin_cos();
    [
        spherical.radius * cos_lat * cos_lon,
        spherical.radius * cos_lat * sin_lon,
        spherical.radius * sin_lat,
    ]
}

/// Переводит декартовы координаты в сферические; нулевой вектор — ошибка.
pub fn cartesian_to_spherical(vector: [f64; 3]) -> Result<Spherical, Error> {
    require_finite_vec(vector, "vector")?;
    let radius = vector_norm(vector);
    if !radius.is_finite() || radius == 0.0 {
        return Err(Error::Input(InputError::InvalidValue {
            field: "vector",
            message: "zero or non-finite vector has no spherical coordinates",
        }));
    }
    let longitude_rad = normalize_radians(vector[1].atan2(vector[0]))?;
    // FP-зажим z/r в пределах ulp, чтобы asin не получил NaN на единичном векторе.
    let sin_latitude = (vector[2] / radius).clamp(-1.0, 1.0);
    let latitude_rad = clear_negative_zero(sin_latitude.asin());
    Ok(Spherical {
        radius,
        longitude_rad,
        latitude_rad,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol, "a={a}, b={b}, diff={}", (a - b).abs());
    }

    #[test]
    fn angle_normalization_handles_extremes() {
        assert_eq!(normalize_degrees_360(-0.0).unwrap(), 0.0);
        assert!(normalize_degrees_360(-0.0).unwrap().is_sign_positive());
        assert_eq!(normalize_degrees_360(360.0).unwrap(), 0.0);
        assert_eq!(normalize_degrees_360(-360.0).unwrap(), 0.0);
        assert_eq!(normalize_degrees_360(370.0).unwrap(), 10.0);
        assert_eq!(normalize_degrees_360(-10.0).unwrap(), 350.0);
        let huge = normalize_degrees_360(1.0e308).unwrap();
        assert!(huge.is_finite() && (0.0..360.0).contains(&huge));
        assert_eq!(huge, 1.0e308_f64.rem_euclid(360.0));
        assert_eq!(normalize_degrees_180(180.0).unwrap(), -180.0);
        assert_eq!(normalize_degrees_180(-0.0).unwrap(), 0.0);
        assert_close(normalize_radians(TAU).unwrap(), 0.0, 0.0);
        assert_close(normalize_radians(-0.25).unwrap(), TAU - 0.25, 1e-15);
        assert_close(wrap_radians_pi(PI).unwrap(), PI, 0.0);
        assert_close(wrap_radians_pi(PI + 0.1).unwrap(), -PI + 0.1, 1e-14);
        assert_close(wrap_radians_pi(-PI - 0.1).unwrap(), PI - 0.1, 1e-14);
        assert_eq!(wrap_radians_pi(-0.0).unwrap(), 0.0);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(normalize_degrees_360(bad).is_err());
            assert!(normalize_radians(bad).is_err());
            assert!(normalize_degrees_180(bad).is_err());
            assert!(wrap_radians_pi(bad).is_err());
            assert!(wrap_degrees_180(bad).is_err());
        }
    }

    #[test]
    fn spherical_cartesian_round_trip() {
        for lon_deg in [-180.0, -90.0, 0.0, 45.0, 179.9, 270.0] {
            for lat_deg in [-89.0, -23.5, 0.0, 23.5, 89.0] {
                for radius in [0.002, 1.0, 30.0] {
                    let spherical =
                        Spherical::new(radius, lon_deg * DEG_TO_RAD, lat_deg * DEG_TO_RAD).unwrap();
                    let cart = spherical_to_cartesian(spherical);
                    let back = cartesian_to_spherical(cart).unwrap();
                    assert_close(back.radius(), radius, 1e-14 * radius.max(1.0));
                    assert_close(
                        wrap_radians_pi(back.longitude_rad() - spherical.longitude_rad()).unwrap(),
                        0.0,
                        1e-14,
                    );
                    assert_close(back.latitude_rad(), spherical.latitude_rad(), 1e-14);
                }
            }
        }
        assert!(cartesian_to_spherical([0.0, 0.0, 0.0]).is_err());
        assert!(cartesian_to_spherical([f64::NAN, 0.0, 0.0]).is_err());
        assert!(spherical_to_cartesian_spherical_bad());
    }

    fn spherical_to_cartesian_spherical_bad() -> bool {
        Spherical::new(-1.0, 0.0, 0.0).is_err()
            && Spherical::new(1.0, f64::NAN, 0.0).is_err()
            && Spherical::new(1.0, 0.0, 2.0).is_err()
    }

    #[test]
    fn rotations_are_orthogonal_and_invertible() {
        for angle in [-2.3, -0.5, 0.0, 0.75, 1.9, 3.1] {
            for (matrix, inverse) in [
                (rotation_x(angle).unwrap(), rotation_x(-angle).unwrap()),
                (rotation_y(angle).unwrap(), rotation_y(-angle).unwrap()),
                (rotation_z(angle).unwrap(), rotation_z(-angle).unwrap()),
            ] {
                let product = matrix.mul_mat(inverse);
                let rows = product.rows();
                for (i, row) in rows.iter().enumerate() {
                    for (j, &value) in row.iter().enumerate() {
                        let expected = if i == j { 1.0 } else { 0.0 };
                        assert_close(value, expected, 1e-15);
                    }
                }
                let transposed_product = matrix.mul_mat(matrix.transpose());
                let rows = transposed_product.rows();
                for (i, row) in rows.iter().enumerate() {
                    for (j, &value) in row.iter().enumerate() {
                        let expected = if i == j { 1.0 } else { 0.0 };
                        assert_close(value, expected, 1e-15);
                    }
                }
            }
        }
    }

    #[test]
    fn matrix_validation_and_products() {
        assert!(
            Matrix3::from_rows([[f64::NAN, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).is_err()
        );
        assert!(
            Matrix3::identity()
                .mul_vec([f64::INFINITY, 0.0, 0.0])
                .is_err()
        );
        let m = Matrix3::from_rows([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]).unwrap();
        let v = m.mul_vec([1.0, 0.0, 0.0]).unwrap();
        assert_eq!(v, [1.0, 4.0, 7.0]);
        let mt = m.transpose();
        assert_eq!(mt.rows()[0], [1.0, 4.0, 7.0]);
        let product = m.mul_mat(Matrix3::identity());
        assert_eq!(product, m);
    }
}

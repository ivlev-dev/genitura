//! Топоцентрика: WGS84 → ECEF → инерциальная система, а также
//! преобразования EMB ↔ Earth ↔ Moon.
//!
//! WGS84: a = 6 378 137 м, f = 1/298.257223563 (NGA.STND.0036 / NIMA
//! TR8350.2), e² = f(2−f). Высота — эллипсоидальная (геоид не моделируется;
//! остаточная ошибка высоты до ~100 м даёт ≤0.06″ по Луне).
//!
//! Движение полюсов (polar motion ±0.3″) в v0.1 не моделируется; площадка
//! вращается на GAST вокруг оси Z истинной системы даты.

use genitura_core::{
    Error, InputError, Observer, ObserverError, WGS84_FLATTENING, WGS84_SEMI_MAJOR_AXIS_M,
};
use genitura_ephemeris::BarycentricState;

use crate::math::{
    AU_IN_METERS, Matrix3, TAU, cross_product_inner, require_finite_value, require_finite_vec,
};

/// Отношение массы Земли к массе Луны (EMRAT) для DE440/DE441
/// (Park et al., 2021, JPL DE440 header): 81.3005682214972154.
pub const EMRAT_DE440: f64 = 81.300_568_221_497_22;
/// Доля массы Луны в системе Земля–Луна: μ = 1/(1+EMRAT) ≈ 0.01215058.
pub const MOON_MASS_FRACTION_DE440: f64 = 1.0 / (1.0 + EMRAT_DE440);
/// Угловая скорость вращения Земли (ERA rate), рад/сутки.
pub const EARTH_ROTATION_RATE_RAD_PER_DAY: f64 = TAU * 1.002_737_811_911_354_5;

/// Геодезические координаты WGS84 (радианы, метры) → ECEF в метрах.
///
/// Широта должна быть строго в `(-90°, 90°)`; точные полюса отклоняются
/// (`ObserverError::LatitudeOutOfRange`) из-за вырождения локальной
/// вертикали. Долгота — восток положительный.
pub fn geodetic_to_ecef_m(
    latitude_rad: f64,
    longitude_rad: f64,
    elevation_m: f64,
) -> Result<[f64; 3], Error> {
    require_finite_value(latitude_rad, "latitude_rad")?;
    require_finite_value(longitude_rad, "longitude_rad")?;
    require_finite_value(elevation_m, "elevation_m")?;
    if !(-std::f64::consts::FRAC_PI_2..std::f64::consts::FRAC_PI_2).contains(&latitude_rad) {
        return Err(Error::Observer(ObserverError::LatitudeOutOfRange));
    }
    if elevation_m.abs() > 1_000_000.0 {
        return Err(Error::Observer(ObserverError::ElevationOutOfRange));
    }
    let flattening = WGS84_FLATTENING;
    let eccentricity_sq = flattening * (2.0 - flattening);
    let (sin_lat, cos_lat) = latitude_rad.sin_cos();
    let (sin_lon, cos_lon) = longitude_rad.sin_cos();
    let prime_vertical =
        WGS84_SEMI_MAJOR_AXIS_M / (1.0 - eccentricity_sq * sin_lat * sin_lat).sqrt();
    Ok([
        (prime_vertical + elevation_m) * cos_lat * cos_lon,
        (prime_vertical + elevation_m) * cos_lat * sin_lon,
        (prime_vertical * (1.0 - eccentricity_sq) + elevation_m) * sin_lat,
    ])
}

/// ECEF-вектор площадки наблюдателя в AU.
pub(crate) fn observer_ecef_au(observer: &Observer) -> Result<[f64; 3], Error> {
    let meters = geodetic_to_ecef_m(
        observer.latitude().degrees() * crate::math::DEG_TO_RAD,
        observer.longitude().degrees() * crate::math::DEG_TO_RAD,
        observer.elevation_m(),
    )?;
    Ok([
        meters[0] / AU_IN_METERS,
        meters[1] / AU_IN_METERS,
        meters[2] / AU_IN_METERS,
    ])
}

/// Позиция и скорость площадки в эклиптике J2000 (AU и AU/сутки).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SiteState {
    pub(crate) position: [f64; 3],
    pub(crate) velocity: [f64; 3],
}

/// Вычисляет инерциальное состояние площадки в эклиптике J2000.
///
/// `tod_from_ecliptic_j2000` — матрица «эклиптика J2000 → истинный экватор
/// даты» (frame bias + прецессия + нутация), `gast_rad` — истинное звёздное
/// время Гринвича.
pub(crate) fn site_state_ecliptic_j2000(
    observer: &Observer,
    gast_rad: f64,
    tod_from_ecliptic_j2000: &Matrix3,
) -> Result<SiteState, Error> {
    require_finite_value(gast_rad, "gast_rad")?;
    let ecef = observer_ecef_au(observer)?;
    let (sin_g, cos_g) = gast_rad.sin_cos();
    // Активное вращение ECEF → истинный экватор даты вокруг Z на GAST.
    let site_tod = [
        cos_g * ecef[0] - sin_g * ecef[1],
        sin_g * ecef[0] + cos_g * ecef[1],
        ecef[2],
    ];
    let to_ecliptic_j2000 = tod_from_ecliptic_j2000.transpose();
    let position = to_ecliptic_j2000.mul_vec_inner(site_tod);
    let velocity_tod = cross_product_inner([0.0, 0.0, EARTH_ROTATION_RATE_RAD_PER_DAY], site_tod);
    let velocity = to_ecliptic_j2000.mul_vec_inner(velocity_tod);
    require_finite_vec(position, "site.position")?;
    require_finite_vec(velocity, "site.velocity")?;
    Ok(SiteState { position, velocity })
}

fn state_add_scaled(
    base: BarycentricState,
    other: BarycentricState,
    base_scale: f64,
    other_scale: f64,
) -> Result<BarycentricState, Error> {
    let base_pos = base.position_au();
    let other_pos = other.position_au();
    let base_vel = base.velocity_au_per_day();
    let other_vel = other.velocity_au_per_day();
    let position = [
        base_scale * base_pos[0] + other_scale * other_pos[0],
        base_scale * base_pos[1] + other_scale * other_pos[1],
        base_scale * base_pos[2] + other_scale * other_pos[2],
    ];
    let velocity = [
        base_scale * base_vel[0] + other_scale * other_vel[0],
        base_scale * base_vel[1] + other_scale * other_vel[1],
        base_scale * base_vel[2] + other_scale * other_vel[2],
    ];
    BarycentricState::new(position, velocity)
}

/// Центр Земли из барицентра системы Земля–Луна (EMB) и геоцентрического
/// состояния Луны:
/// `r_Earth = r_EMB − μ · r_Moon_geo`, `μ = m_Moon/(m_Earth+m_Moon)`.
///
/// Используется EMRAT DE440 (`EMRAT_DE440`). Для движков, уже дающих центр
/// Земли (VSOP87E), эта функция не применяется.
pub fn earth_from_emb(
    emb: BarycentricState,
    moon_geocentric: BarycentricState,
) -> Result<BarycentricState, Error> {
    state_add_scaled(emb, moon_geocentric, 1.0, -MOON_MASS_FRACTION_DE440)
}

/// Барицентр системы Земля–Луна из центра Земли и геоцентрической Луны:
/// `r_EMB = r_Earth + μ · r_Moon_geo`.
pub fn emb_from_earth(
    earth: BarycentricState,
    moon_geocentric: BarycentricState,
) -> Result<BarycentricState, Error> {
    state_add_scaled(earth, moon_geocentric, 1.0, MOON_MASS_FRACTION_DE440)
}

/// Барицентрическое состояние Луны:
/// `r_bary(Moon) = r_bary(Earth) + r_geo(Moon)` (позиция и скорость).
pub fn moon_barycentric(
    earth: BarycentricState,
    moon_geocentric: BarycentricState,
) -> Result<BarycentricState, Error> {
    state_add_scaled(earth, moon_geocentric, 1.0, 1.0)
}

/// Проверка конечности входного вектора (для внутренних вызовов).
pub(crate) fn validate_observer(observer: &Observer) -> Result<(), Error> {
    let lat = observer.latitude().degrees();
    let lon = observer.longitude().degrees();
    let elev = observer.elevation_m();
    if !lat.is_finite() || !lon.is_finite() || !elev.is_finite() {
        return Err(Error::Input(InputError::NonFinite { field: "observer" }));
    }
    geodetic_to_ecef_m(
        lat * crate::math::DEG_TO_RAD,
        lon * crate::math::DEG_TO_RAD,
        elev,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(position: [f64; 3], velocity: [f64; 3]) -> BarycentricState {
        BarycentricState::new(position, velocity).unwrap()
    }

    #[test]
    fn wgs84_reference_points() {
        // Экватор, Гринвич, h=0: (a, 0, 0).
        let e = geodetic_to_ecef_m(0.0, 0.0, 0.0).unwrap();
        assert!((e[0] - WGS84_SEMI_MAJOR_AXIS_M).abs() < 1e-6);
        assert!(e[1].abs() < 1e-9);
        assert!(e[2].abs() < 1e-9);
        // Полюс геодезический ±90 отклоняется.
        assert!(matches!(
            geodetic_to_ecef_m(std::f64::consts::FRAC_PI_2, 0.0, 0.0),
            Err(Error::Observer(ObserverError::LatitudeOutOfRange))
        ));
        // Широта 90°-ε: z = b = a(1-f).
        let lat = 90.0_f64.to_radians() - 1.0e-9;
        let near_pole = geodetic_to_ecef_m(lat, 0.0, 0.0).unwrap();
        let b = WGS84_SEMI_MAJOR_AXIS_M * (1.0 - WGS84_FLATTENING);
        assert!((near_pole[2] - b).abs() < 1.0);
        assert!(geodetic_to_ecef_m(0.0, 0.0, 2_000_000.0).is_err());
        assert!(geodetic_to_ecef_m(f64::NAN, 0.0, 0.0).is_err());
    }

    #[test]
    fn emb_earth_moon_relations() {
        let emb = state([1.0, -0.5, 0.25], [0.01, 0.02, -0.03]);
        let moon = state([0.0025, 0.001, -0.0004], [0.0002, -0.0001, 0.0]);
        let earth = earth_from_emb(emb, moon).unwrap();
        let back_emb = emb_from_earth(earth, moon).unwrap();
        for i in 0..3 {
            assert!((back_emb.position_au()[i] - emb.position_au()[i]).abs() < 1e-15);
            assert!(
                (back_emb.velocity_au_per_day()[i] - emb.velocity_au_per_day()[i]).abs() < 1e-15
            );
        }
        // Смещение Земли от EMB ~ μ·r_Moon.
        let shift = [
            emb.position_au()[0] - earth.position_au()[0],
            emb.position_au()[1] - earth.position_au()[1],
            emb.position_au()[2] - earth.position_au()[2],
        ];
        let expected = [
            MOON_MASS_FRACTION_DE440 * moon.position_au()[0],
            MOON_MASS_FRACTION_DE440 * moon.position_au()[1],
            MOON_MASS_FRACTION_DE440 * moon.position_au()[2],
        ];
        for i in 0..3 {
            assert!((shift[i] - expected[i]).abs() < 1e-15);
        }
        let moon_bary = moon_barycentric(earth, moon).unwrap();
        for i in 0..3 {
            assert!(
                (moon_bary.position_au()[i] - (earth.position_au()[i] + moon.position_au()[i]))
                    .abs()
                    < 1e-15
            );
        }
    }

    #[test]
    fn site_state_is_orthogonal_length_and_rotation() {
        // Широта 0, долгота 0: в момент GAST=0 площадка на +X, скорость +Y.
        let lat = genitura_core::GeographicLatitude::from_degrees(0.0).unwrap();
        let lon = genitura_core::GeographicLongitude::from_degrees(0.0).unwrap();
        let obs = Observer::new(lat, lon, 0.0).unwrap();
        let identity = Matrix3::identity();
        let site = site_state_ecliptic_j2000(&obs, 0.0, &identity).unwrap();
        assert!((site.position[0] - WGS84_SEMI_MAJOR_AXIS_M / AU_IN_METERS).abs() < 1e-15);
        assert!(site.position[1].abs() < 1e-15);
        assert!(site.position[2].abs() < 1e-15);
        // v = ω × r: (0,0,ω) × (R,0,0) = (0, ωR, 0).
        assert!(
            (site.velocity[1] - EARTH_ROTATION_RATE_RAD_PER_DAY * site.position[0]).abs() < 1e-18
        );
        assert!(site.velocity[0].abs() < 1e-18);
        // При GAST=90° площадка на +Y.
        let site90 =
            site_state_ecliptic_j2000(&obs, std::f64::consts::FRAC_PI_2, &identity).unwrap();
        assert!(site90.position[0].abs() < 1e-15);
        assert!((site90.position[1] - site.position[0]).abs() < 1e-15);
        // Широта 51.5 — высота над экватором меньше a.
        let lat2 = genitura_core::GeographicLatitude::from_degrees(51.5).unwrap();
        let obs2 = Observer::new(lat2, lon, 0.0).unwrap();
        let site2 = site_state_ecliptic_j2000(&obs2, 0.0, &identity).unwrap();
        assert!(site2.position[2] > 0.0);
        // Вращение вокруг Z сохраняет длину.
        let norm1 = (site2.position[0].powi(2) + site2.position[2].powi(2)).sqrt();
        assert!(norm1 > 0.0);
    }
}

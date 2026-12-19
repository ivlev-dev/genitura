//! Астрономические преобразования и модели `genitura`.
//!
//! Реализованы модели v0.1 (D7):
//! * frame bias IAU 2006, прецессия IAU 2006 (P03), нутация IAU 2000B
//!   (77 членов), средняя/истинная наклонность IAU 2006;
//! * вращение Земли и звёздное время: ERA IAU 2000, GMST IAU 2006,
//!   GAST = GMST + Δψ·cos ε_true, LST;
//! * световое время (итеративное), специально-релятивистская аберрация,
//!   топоцентрика WGS84 + GAST, EMB ↔ Earth ↔ Moon;
//! * видимые гео-/топоцентрические положения в истинной эклиптике даты,
//!   скорость долготы и ретроградность;
//! * геометрические гелиоцентрические положения тел (разность барицентрических
//!   состояний тела и Солнца) в эклиптике J2000 или истинной эклиптике даты;
//! * горизонтальные координаты (азимут от севера по часовой, высота);
//! * тонкие обёртки с [`genitura_time::Moment`] для звёздного времени,
//!   видимых и горизонтальных положений, а также расчёт по явным шкалам
//!   [`Epoch`] (`JulianDate<Tt>`, `JulianDate<Tdb>`, `JulianDate<Ut1>`);
//! * средние/истинные узлы Луны, средняя и истинная (оскулирующая) Лилит,
//!   фиктивная Селена по явной конвенции (`DerivedPosition`) и горизонтные
//!   события (восходы, закаты, кульминации) с `WithWarnings`.
//!
//! `unsafe` в крейте запрещён (`forbid(unsafe_code)`).
//!
//! # Источник состояний Земли и Луны
//!
//! Астрономический слой работает с [`genitura_ephemeris::Ephemeris`]:
//! состояние центра Земли передаётся методом `earth_state`, геоцентрическая
//! Луна — `moon_geocentric_state`, поскольку [`genitura_core::Body`] не
//! содержит `Earth`/`EMB`. См. [`apparent`] и [`topocentric`].

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-astro requires the `std` feature; no_std is not supported in v0.1");

use genitura_core::{Error, InputError};
use genitura_kernels::KernelError;

pub mod aberration;
pub mod apparent;
pub mod derived;
pub mod epoch;
pub mod frames;
pub mod heliocentric;
pub mod horizon;
pub mod horizontal;
pub mod math;
pub mod nutation;
pub mod precession;
pub mod sidereal;
pub mod topocentric;
pub mod with_warnings;

pub use aberration::aberrate_direction;
pub use apparent::{
    ApparentPosition, LIGHT_TIME_TOLERANCE_DAYS, LONGITUDE_SPEED_STEP_DAYS,
    MAX_LIGHT_TIME_ITERATIONS, apparent_position, apparent_position_at,
    apparent_position_geocentric, apparent_position_topocentric, apparent_positions,
    apparent_positions_at, apparent_positions_at_into,
};
pub use derived::{
    DerivedPosition, lilith_position, mean_lilith, node_position, selena_position, true_lilith,
};
pub use epoch::Epoch;
pub use frames::{
    EclipticSphericalDegrees, cartesian_to_spherical_degrees, ecliptic_j2000_to_ecliptic_of_date,
    ecliptic_j2000_to_ecliptic_of_date_matrix, ecliptic_j2000_to_gcrs,
    ecliptic_j2000_to_mean_equatorial_j2000, ecliptic_j2000_to_true_equatorial_matrix,
    ecliptic_to_equatorial, equatorial_to_ecliptic, mean_equatorial_j2000_to_ecliptic_j2000,
    spherical_degrees_to_cartesian,
};
pub use heliocentric::{
    HeliocentricFrame, HeliocentricPosition, heliocentric_position, heliocentric_positions,
};
pub use horizon::{
    DEFAULT_MOON_HORIZON_ALTITUDE_DEG, DEFAULT_SUN_HORIZON_ALTITUDE_DEG, HorizonEvent,
    HorizonEventKind, HorizonOptions, horizon_events,
};
pub use horizontal::{HorizontalPosition, horizontal_position, horizontal_position_at};
pub use math::{
    ARCSEC_TO_DEG, ARCSEC_TO_RAD, AU_IN_METERS, DEG_TO_RAD, JD_GUARANTEED_END, JD_GUARANTEED_START,
    JD_J2000, Matrix3, PI, RAD_TO_DEG, SPEED_OF_LIGHT_AU_PER_DAY, Spherical, TAU,
    cartesian_to_spherical, cross_product, dot_product, normalize_degrees_180,
    normalize_degrees_360, normalize_radians, normalize_vector, rotation_x, rotation_y, rotation_z,
    spherical_to_cartesian, vector_length, wrap_degrees_180, wrap_radians_pi,
};
pub use nutation::{Nutation, nutation_iau2000b, nutations_iau2000b};
pub use precession::{
    EPS0_J2000_IAU2006_RAD, PrecessionAngles, bias_precession_matrix, frame_bias_matrix,
    mean_obliquity_iau2006, nutation_matrix, precession_angles_iau2006, precession_matrix,
    precession_nutation_matrices, precession_nutation_matrix, true_obliquity_iau2006,
};
pub use sidereal::{
    SiderealTime, armc, armc_degrees, earth_rotation_angle, gast_iau2006, gmst_iau2006,
    local_sidereal_time, sidereal_time, sidereal_time_at,
};
pub use topocentric::{
    EARTH_ROTATION_RATE_RAD_PER_DAY, EMRAT_DE440, MOON_MASS_FRACTION_DE440, earth_from_emb,
    emb_from_earth, geodetic_to_ecef_m, moon_barycentric,
};
pub use with_warnings::WithWarnings;

pub(crate) fn require_finite_value(value: f64, field: &'static str) -> Result<(), Error> {
    math::require_finite_value(value, field)
}

pub(crate) fn kernel_error(error: KernelError) -> Error {
    match error {
        KernelError::NonFinite { input } => Error::Input(InputError::InvalidValue {
            field: "kernel",
            message: input,
        }),
        KernelError::LengthMismatch { .. } => Error::Input(InputError::InvalidValue {
            field: "kernel",
            message: "internal kernel length mismatch",
        }),
        _ => Error::Input(InputError::InvalidValue {
            field: "kernel",
            message: "kernel call failed",
        }),
    }
}

// Фиксируем зависимость DAG (таблицы данных используются профильными модулями).
use genitura_data as _;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_m3b;

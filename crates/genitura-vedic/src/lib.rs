//! Статические ведические слои `genitura` (v0.2-A): накшатры и пады,
//! шодашаварга (16 варг), граха- и раши-дришти, а также удобное
//! представление [`VedicChart`] над сидерической `NatalChart`.
//!
//! Астрономия (эфемериды, айанамша, тропический/сидерический зодиак, дома)
//! не дублируется: слой получает готовые сидерические долготы (или сидерическую
//! натальную карту) и применяет к ним чистые правила из
//! `docs/conventions/vedic.md`.
//!
//! # Соглашения
//!
//! * Все интервалы полуоткрытые `[start, end)`: точка на границе накшатры,
//!   пады, части варги или знака принадлежит следующей единице.
//! * «Нечётный знак» — мужской/положительный (Овен, Близнецы, Лев, Весы,
//!   Стрелец, Водолей); в нумерации с нуля от Овна это `s % 2 == 0`.
//! * Аспекты считаются по сидерическим **знакам**, а не по орбисам градусов.
//!
//! # Пример
//!
//! ```
//! use genitura_core::{EclipticLongitude, Sign};
//! use genitura_vedic::{
//!     Nakshatra, NakshatraLord, Varga, nakshatra_position, varga_sign,
//! };
//!
//! let longitude = EclipticLongitude::from_degrees(0.0).unwrap();
//! let position = nakshatra_position(longitude);
//! assert_eq!(position.nakshatra(), Nakshatra::Ashvini);
//! assert_eq!(position.pada(), 1);
//! assert_eq!(position.pada_sign(), Sign::Aries);
//! assert_eq!(position.lord(), NakshatraLord::Ketu);
//!
//! let navamsa = EclipticLongitude::from_degrees(3.0 + 20.0 / 60.0).unwrap();
//! assert_eq!(varga_sign(Varga::D9Navamsa, navamsa), Sign::Taurus);
//! assert_eq!(Varga::D9, Varga::D9Navamsa);
//! ```

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-vedic requires the `std` feature; no_std is not supported in v0.1");

pub mod chart;
pub mod drishti;
pub mod nakshatra;
pub mod varga;

pub use chart::{VedicChart, VedicOptions, VedicPoint};
pub use drishti::{
    Graha, NodeAspectScheme, VedicAspectOptions, graha_drishti, graha_drishti_for_graha,
    graha_drishti_signs, graha_drishti_signs_for_graha, rashi_drishti, rashi_drishti_signs,
};
pub use nakshatra::{
    Nakshatra, NakshatraLord, NakshatraPosition, NakshatraScheme, nakshatra_position,
    nakshatra_position_with_scheme,
};
pub use varga::{
    HoraScheme, ShashtiamsaScheme, TrimsamsaScheme, Varga, VargaLongitudeMode, VargaOptions,
    VargaPosition, VargaScheme, varga_longitude, varga_position, varga_position_with_options,
    varga_sign, varga_sign_with_options,
};

use genitura_core::Sign;

pub(crate) const SIGNS: [Sign; 12] = [
    Sign::Aries,
    Sign::Taurus,
    Sign::Gemini,
    Sign::Cancer,
    Sign::Leo,
    Sign::Virgo,
    Sign::Libra,
    Sign::Scorpio,
    Sign::Sagittarius,
    Sign::Capricorn,
    Sign::Aquarius,
    Sign::Pisces,
];

/// Знак по индексу `0..12` от Овна.
pub(crate) fn sign_from_index(index: u8) -> Sign {
    SIGNS[usize::from(index % 12)]
}

/// Индекс знака `0..12` от Овна.
pub(crate) fn sign_index(sign: Sign) -> u8 {
    u8::from(sign)
}

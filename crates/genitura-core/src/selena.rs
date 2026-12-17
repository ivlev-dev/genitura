//! Конвенция фиктивной точки Селена (Белая Луна).
//!
//! Селена — символическая точка российской астрологической традиции, а не
//! физическое тело: общепринятой астрономической эфемериды и единой фазы у
//! неё нет (Swiss Ephemeris, §2.7.6, прямо называет её «hypothetical» с
//! «obscure provenance» и круговой орбитой с периодом 7 лет). Разные школы
//! используют разные периоды (7 лет, 6.999 года, 6.957 года и др.) и разные
//! опорные долготы.
//!
//! Поэтому здесь не зашита «единственно верная» формула: [`SelenaConvention`]
//! явно задаёт равномерное движение по тропическому зодиаку даты —
//! `longitude(jd_tt) = longitude_at_epoch + 360° · (jd_tt − epoch_jd_tt) /
//! period_days`. Конвенция не применяет прецессию, нутацию, световое время,
//! аберрацию или топоцентрику: символическая долгота задаётся непосредственно
//! в тропическом зодиаке даты, широта равна `0°`.
//!
//! [`SelenaConvention::default`] — **условная** конвенция: равномерное
//! движение за 7 юлианских лет (`2556.75` суток), долгота `242.22°` на
//! `2000-01-01T00:00:00 TT` (`JD 2451544.5`). Эти параметры соответствуют
//! наиболее распространённой в русскоязычной практике модели «Селена/Белая
//! Луна» (П. Глоба; файл фиктивных тел `seorbel.txt` Swiss Ephemeris в
//! описаниях сторонних источников), но не являются авторитетным стандартом:
//! пользователь может задать свою эпоху, долготу и период через
//! [`SelenaConvention::mean_seven_year`] или [`SelenaConvention::uniform`]
//! и [`crate::ChartOptions::selena_convention`].

use crate::error::{Error, InputError};
use crate::time_scale::{JulianDate, Tt};
use crate::units::EclipticLongitude;

/// Эпоха условной конвенции по умолчанию: `2000-01-01T00:00:00 TT`,
/// юлианское число (`2000-01-01T12:00:00 TT = JD 2451545.0`).
pub const SELENA_DEFAULT_EPOCH_JD_TT: f64 = 2_451_544.5;
/// Долгота Селены на эпоху по умолчанию, градусы тропического зодиака даты.
pub const SELENA_DEFAULT_LONGITUDE_AT_EPOCH_DEG: f64 = 242.22;
/// Период условной конвенции по умолчанию: 7 юлианских лет, суток.
pub const SELENA_DEFAULT_PERIOD_DAYS: f64 = 7.0 * 365.25;

/// Явная конвенция расчёта фиктивной точки Селена (Белая Луна).
///
/// Задаёт равномерное движение по тропическому зодиаку даты с произвольной
/// эпохой, опорной долготой и периодом. Поля приватны; невалидные параметры
/// (`NaN`/бесконечности, период `<= 0`) отклоняются конструкторами и
/// десериализацией. См. документацию модуля о том, что это символическая
/// конвенция, а не астрономический объект.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SelenaConventionRaw", into = "SelenaConventionRaw")
)]
pub struct SelenaConvention {
    epoch_jd_tt: f64,
    longitude_at_epoch_deg: f64,
    period_days: f64,
}

impl Default for SelenaConvention {
    /// Условная конвенция по умолчанию: 7 юлианских лет, `242.22°` на
    /// `2000-01-01T00:00:00 TT`. Не является астрономическим стандартом;
    /// см. документацию модуля.
    fn default() -> Self {
        Self {
            epoch_jd_tt: SELENA_DEFAULT_EPOCH_JD_TT,
            longitude_at_epoch_deg: SELENA_DEFAULT_LONGITUDE_AT_EPOCH_DEG,
            period_days: SELENA_DEFAULT_PERIOD_DAYS,
        }
    }
}

impl SelenaConvention {
    /// Конвенция равномерного движения с периодом ровно 7 юлианских лет
    /// (`2556.75` суток) и заданной эпохой/опорной долготой.
    ///
    /// `epoch_jd_tt` должен быть конечным; `longitude_at_epoch_deg`
    /// нормализуется в `[0, 360)` при расчёте, но также должен быть конечным.
    pub fn mean_seven_year(epoch_jd_tt: f64, longitude_at_epoch_deg: f64) -> Result<Self, Error> {
        Self::uniform(
            epoch_jd_tt,
            longitude_at_epoch_deg,
            SELENA_DEFAULT_PERIOD_DAYS,
        )
    }

    /// Конвенция равномерного движения с произвольным периодом в сутках.
    ///
    /// Параметры должны быть конечными, `period_days > 0`. Опорная долгота
    /// может быть любым конечным числом (нормализуется в `[0, 360)`).
    pub fn uniform(
        epoch_jd_tt: f64,
        longitude_at_epoch_deg: f64,
        period_days: f64,
    ) -> Result<Self, Error> {
        validate_finite(epoch_jd_tt, "selena_convention.epoch_jd_tt")?;
        // Проверка через JulianDate фиксирует ту же область допустимых
        // значений, что и остальные моменты TT.
        JulianDate::<Tt>::from_jd(epoch_jd_tt)?;
        validate_finite(
            longitude_at_epoch_deg,
            "selena_convention.longitude_at_epoch_deg",
        )?;
        validate_finite(period_days, "selena_convention.period_days")?;
        if period_days <= 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "selena_convention.period_days",
            }));
        }
        Ok(Self {
            epoch_jd_tt: if epoch_jd_tt == 0.0 { 0.0 } else { epoch_jd_tt },
            longitude_at_epoch_deg: if longitude_at_epoch_deg == 0.0 {
                0.0
            } else {
                longitude_at_epoch_deg
            },
            period_days,
        })
    }

    /// Эпоха конвенции, юлианское число TT.
    #[must_use]
    pub fn epoch_jd_tt(self) -> f64 {
        self.epoch_jd_tt
    }

    /// Опорная долгота на эпоху (как задана, до нормализации в `[0, 360)`).
    #[must_use]
    pub fn longitude_at_epoch_deg(self) -> f64 {
        self.longitude_at_epoch_deg
    }

    /// Период полного оборота, суток.
    #[must_use]
    pub fn period_days(self) -> f64 {
        self.period_days
    }

    /// Долгота Селены на момент `jd_tt` (юлианское число TT) в тропическом
    /// зодиаке даты.
    ///
    /// Линейная модель без прецессии/нутации: долгота нормализуется в
    /// `[0, 360)`. Для неконечного `jd_tt` возвращается ошибка.
    pub fn longitude_at(self, jd_tt: f64) -> Result<EclipticLongitude, Error> {
        validate_finite(jd_tt, "selena_convention.jd_tt")?;
        let days = jd_tt - self.epoch_jd_tt;
        if !days.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "selena_convention.jd_tt",
            }));
        }
        let degrees = self.longitude_at_epoch_deg + 360.0 * (days / self.period_days);
        if !degrees.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "selena_convention.longitude",
            }));
        }
        EclipticLongitude::from_degrees(degrees)
    }

    /// Постоянная скорость долготы, градусы/сутки (`360 / period_days`).
    #[must_use]
    pub fn speed_deg_per_day(self) -> f64 {
        360.0 / self.period_days
    }
}

fn validate_finite(value: f64, field: &'static str) -> Result<(), Error> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(Error::Input(InputError::NonFinite { field }))
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SelenaConventionRaw {
    epoch_jd_tt: f64,
    longitude_at_epoch_deg: f64,
    period_days: f64,
}

#[cfg(feature = "serde")]
impl From<SelenaConvention> for SelenaConventionRaw {
    fn from(convention: SelenaConvention) -> Self {
        Self {
            epoch_jd_tt: convention.epoch_jd_tt,
            longitude_at_epoch_deg: convention.longitude_at_epoch_deg,
            period_days: convention.period_days,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SelenaConventionRaw> for SelenaConvention {
    type Error = Error;

    fn try_from(raw: SelenaConventionRaw) -> Result<Self, Self::Error> {
        SelenaConvention::uniform(raw.epoch_jd_tt, raw.longitude_at_epoch_deg, raw.period_days)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_convention_is_valid_and_normalizes() {
        let convention = SelenaConvention::default();
        assert_eq!(convention.epoch_jd_tt(), SELENA_DEFAULT_EPOCH_JD_TT);
        assert_eq!(
            convention.longitude_at_epoch_deg(),
            SELENA_DEFAULT_LONGITUDE_AT_EPOCH_DEG
        );
        assert_eq!(convention.period_days(), SELENA_DEFAULT_PERIOD_DAYS);
        let longitude = convention.longitude_at(SELENA_DEFAULT_EPOCH_JD_TT).unwrap();
        assert_eq!(longitude.degrees(), SELENA_DEFAULT_LONGITUDE_AT_EPOCH_DEG);
        let speed = convention.speed_deg_per_day();
        assert!((speed - 360.0 / (7.0 * 365.25)).abs() < 1e-15);
        assert!(speed > 0.0);
    }

    #[test]
    fn constructors_reject_invalid_parameters() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(SelenaConvention::mean_seven_year(bad, 0.0).is_err());
            assert!(SelenaConvention::mean_seven_year(0.0, bad).is_err());
            assert!(SelenaConvention::uniform(0.0, 0.0, bad).is_err());
        }
        for bad_period in [0.0, -1.0, -0.0] {
            assert!(SelenaConvention::uniform(0.0, 0.0, bad_period).is_err());
        }
        let convention = SelenaConvention::default();
        assert!(convention.longitude_at(f64::NAN).is_err());
        assert!(convention.longitude_at(f64::INFINITY).is_err());
    }
}

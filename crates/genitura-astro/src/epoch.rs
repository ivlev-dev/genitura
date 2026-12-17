//! Момент наблюдения в явных шкалах времени (без зависимости от `Moment`).
//!
//! Часть A этапа M3 работает с `JulianDate<Tt>`, `JulianDate<Tdb>` и
//! `JulianDate<Ut1>` напрямую; тонкие обёртки с `Moment` добавляются на
//! этапе B после готовности `genitura-time`.

use genitura_core::{Error, JulianDate, RangeError, Tdb, Tt, Ut1};
use genitura_time::Moment;

use crate::math::{JD_GUARANTEED_END, JD_GUARANTEED_START, require_finite_value};

/// Проверяет гарантированный диапазон `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`.
pub(crate) fn validate_tt_range(tt: JulianDate<Tt>) -> Result<(), Error> {
    let jd = tt.to_jd();
    if jd.is_finite() && (JD_GUARANTEED_START..JD_GUARANTEED_END).contains(&jd) {
        Ok(())
    } else {
        Err(Error::Range(RangeError::OutsideGuaranteedRange {
            requested_tt: tt,
        }))
    }
}

/// Момент наблюдения в трёх шкалах, необходимых астрономическому слою:
/// TT (прецессия/нутация/наклонность), TDB (вход `Ephemeris`) и UT1
/// (звёздное время и вращение Земли).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "EpochRaw", into = "EpochRaw"))]
pub struct Epoch {
    tt: JulianDate<Tt>,
    tdb: JulianDate<Tdb>,
    ut1: JulianDate<Ut1>,
}

impl Epoch {
    /// Создаёт момент из трёх типизированных шкал; TT проверяется на
    /// попадание в гарантированный диапазон `[1600, 2401)`.
    pub fn new(
        tt: JulianDate<Tt>,
        tdb: JulianDate<Tdb>,
        ut1: JulianDate<Ut1>,
    ) -> Result<Self, Error> {
        validate_tt_range(tt)?;
        Ok(Self { tt, tdb, ut1 })
    }

    /// Создаёт момент из трёх значений JD, проверяя конечность и диапазон.
    pub fn from_jds(jd_tt: f64, jd_tdb: f64, jd_ut1: f64) -> Result<Self, Error> {
        let tt = JulianDate::<Tt>::from_jd(jd_tt)?;
        let tdb = JulianDate::<Tdb>::from_jd(jd_tdb)?;
        let ut1 = JulianDate::<Ut1>::from_jd(jd_ut1)?;
        Self::new(tt, tdb, ut1)
    }

    /// Создаёт астрономический момент из разрешённого [`Moment`].
    ///
    /// TT проверяется на попадание в гарантированный диапазон `[1600, 2401)`.
    pub fn from_moment(moment: &Moment) -> Result<Self, Error> {
        Self::new(moment.tt(), moment.tdb(), moment.ut1())
    }

    /// Момент TT.
    #[must_use]
    pub fn tt(self) -> JulianDate<Tt> {
        self.tt
    }

    /// Момент TDB (вход эфемериды).
    #[must_use]
    pub fn tdb(self) -> JulianDate<Tdb> {
        self.tdb
    }

    /// Момент UT1 (вращение Земли).
    #[must_use]
    pub fn ut1(self) -> JulianDate<Ut1> {
        self.ut1
    }

    /// Сдвигает все три шкалы на `days` суток (используется для численной
    /// производной долготы центральной разностью).
    pub fn shifted(self, days: f64) -> Result<Self, Error> {
        require_finite_value(days, "epoch.shift_days")?;
        Self::from_jds(
            self.tt.to_jd() + days,
            self.tdb.to_jd() + days,
            self.ut1.to_jd() + days,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_core::InputError;

    fn tt(jd: f64) -> JulianDate<Tt> {
        JulianDate::from_jd(jd).unwrap()
    }

    #[test]
    fn epoch_validates_range_and_finiteness() {
        let start = Epoch::from_jds(2_305_447.5, 2_305_447.5, 2_305_447.5).unwrap();
        assert_eq!(start.tt().to_jd(), 2_305_447.5);
        assert!(Epoch::from_jds(2_598_007.5, 2_598_007.5, 2_598_007.5).is_err());
        assert!(matches!(
            Epoch::from_jds(2_305_447.499, 0.0, 0.0),
            Err(Error::Range(RangeError::OutsideGuaranteedRange { .. }))
        ));
        assert!(matches!(
            Epoch::from_jds(f64::NAN, 0.0, 0.0),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(validate_tt_range(tt(2_598_007.499)).is_ok());
        assert!(validate_tt_range(tt(2_598_007.5)).is_err());
        assert!(start.shifted(0.5).unwrap().tt().to_jd() == 2_305_448.0);
        assert!(start.shifted(f64::NAN).is_err());
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EpochRaw {
    tt_jd: f64,
    tdb_jd: f64,
    ut1_jd: f64,
}

#[cfg(feature = "serde")]
impl From<Epoch> for EpochRaw {
    fn from(epoch: Epoch) -> Self {
        Self {
            tt_jd: epoch.tt.to_jd(),
            tdb_jd: epoch.tdb.to_jd(),
            ut1_jd: epoch.ut1.to_jd(),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<EpochRaw> for Epoch {
    type Error = Error;

    fn try_from(raw: EpochRaw) -> Result<Self, Self::Error> {
        Epoch::from_jds(raw.tt_jd, raw.tdb_jd, raw.ut1_jd)
    }
}

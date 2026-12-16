//! Разрешённый момент времени в шкалах UTC/TT/TDB/UT1.

use std::fmt;

use genitura_core::{Error, JulianDate, Observer, Tdb, TimeError, Tt, Ut1, Utc, Warning};

use crate::civil::{CivilDateTime, invalid_civil};
use crate::delta_t::DeltaT;
use crate::jd::{civil_from_julian_date, julian_date_from_civil};
use crate::policy::AmbiguityPolicy;
use crate::scales::{
    JD_1972_01_01_UTC, SECONDS_PER_DAY, check_tt_range, delta_t_for_utc_like, early_outside_error,
    resolve_lmt_after_1972, resolve_utc_after_1972, tt_jd_to_tdb_jd,
};
use crate::zone::{TimeZone, TzId};

/// Как локальное гражданское время было разрешено в момент.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResolutionKind {
    /// IANA-зона, однозначное локальное время.
    Unambiguous,
    /// IANA-зона, fold: выбрано более раннее повторение.
    FoldEarlier,
    /// IANA-зона, fold: выбрано более позднее повторение.
    FoldLater,
    /// IANA-зона, gap: время сдвинуто вперёд на длину разрыва.
    GapShiftedForward,
    /// Гражданское время UTC.
    Utc,
    /// Фиксированное смещение.
    FixedOffset,
    /// Местное среднее время по долготе наблюдателя.
    Lmt,
}

/// Результат разрешения локального времени.
///
/// Поля приватны; доступны геттеры. `Debug` редактирует гражданское время и
/// зону (потенциально персональные данные).
#[derive(Clone, PartialEq, Eq)]
pub struct TimeResolution {
    civil: CivilDateTime,
    zone: TimeZone,
    kind: ResolutionKind,
    utc_offset_seconds: Option<i32>,
}

impl fmt::Debug for TimeResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TimeResolution")
            .field("kind", &self.kind)
            .field("utc_offset_seconds", &self.utc_offset_seconds)
            .field("civil", &"<redacted>")
            .field("zone", &"<redacted>")
            .finish()
    }
}

impl TimeResolution {
    pub(crate) fn new(
        civil: CivilDateTime,
        zone: TimeZone,
        kind: ResolutionKind,
        utc_offset_seconds: Option<i32>,
    ) -> Self {
        Self {
            civil,
            zone,
            kind,
            utc_offset_seconds,
        }
    }

    /// Способ разрешения локального времени.
    pub fn kind(&self) -> ResolutionKind {
        self.kind
    }

    /// Смещение в секундах восточнее UTC/UT1 для UTC/fixed/IANA; `None` для LMT.
    pub fn utc_offset_seconds(&self) -> Option<i32> {
        self.utc_offset_seconds
    }

    /// Исходная локальная гражданская дата-время (как передана пользователем).
    pub fn civil(&self) -> CivilDateTime {
        self.civil
    }

    /// Исходная зона.
    pub fn zone(&self) -> &TimeZone {
        &self.zone
    }
}

/// Разрешённый момент времени в четырёх шкалах.
///
/// Момент всегда лежит в гарантированном диапазоне
/// `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`. Связи:
/// - после 1972-01-01 UTC: `TT = UTC + 32.184 + (TAI−UTC)`; в наблюдаемом
///   сегменте IERS EOP (до 2026-11-16 00:00 UTC)
///   `UT1 = UTC + DUT1(t)`, `ΔT = 32.184 + (TAI−UTC) − DUT1(t)`;
/// - после последней точки EOP: `ΔT` по модели SMH 2016
///   (`PolynomialModel` + [`Warning::EstimatedDeltaT`]), `UT1 = TT − ΔT`;
/// - до 1972-01-01 гражданское время `Utc`/`FixedOffset`/`Iana` трактуется
///   как UT1 с предупреждением [`Warning::Pre1972CivilTimeApproximation`];
/// - `Lmt` всегда: `UT1 = local − longitude_east/15h`, `TT = UT1 + ΔT`;
/// - `TDB = TT + (TDB−TT)`.
///
/// `Debug` намеренно редактирует численные моменты времени и локальные
/// данные, чтобы случайное логирование не раскрывало данные рождения.
#[derive(Clone, PartialEq)]
pub struct Moment {
    utc: JulianDate<Utc>,
    tt: JulianDate<Tt>,
    tdb: JulianDate<Tdb>,
    ut1: JulianDate<Ut1>,
    delta_t: DeltaT,
    resolution: TimeResolution,
    warnings: Vec<Warning>,
}

impl fmt::Debug for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Moment")
            .field("utc", &"<redacted>")
            .field("tt", &"<redacted>")
            .field("tdb", &"<redacted>")
            .field("ut1", &"<redacted>")
            .field("delta_t_source", &self.delta_t.source())
            .field(
                "delta_t_uncertainty_seconds",
                &self.delta_t.uncertainty_seconds(),
            )
            .field("resolution", &self.resolution)
            .field("warnings", &self.warnings)
            .finish()
    }
}

impl Moment {
    /// Создаёт момент из UTC (непрерывная гражданская шкала, без смазывания
    /// високосных секунд).
    ///
    /// Для дат до 1972-01-01 UTC трактуется как UT1 с предупреждением
    /// [`Warning::Pre1972CivilTimeApproximation`].
    pub fn from_utc(utc: JulianDate<Utc>) -> Result<Self, Error> {
        let utc_jd = utc.to_jd();
        if let Some(error) = early_outside_error(utc_jd, 110.0) {
            return Err(error);
        }
        let civil = civil_from_julian_date(utc_jd)?;
        let resolution = TimeResolution::new(civil, TimeZone::Utc, ResolutionKind::Utc, Some(0));
        if utc_jd < JD_1972_01_01_UTC {
            let delta_t = delta_t_for_utc_like(utc_jd)?;
            let tt_jd = utc_jd + delta_t.seconds() / SECONDS_PER_DAY;
            check_tt_range(tt_jd)?;
            let ut1_jd = utc_jd;
            assemble(
                utc_jd,
                tt_jd,
                ut1_jd,
                delta_t,
                resolution,
                Some(civil.year()),
            )
        } else {
            let resolved = resolve_utc_after_1972(utc_jd)?;
            check_tt_range(resolved.tt_jd)?;
            assemble(
                utc_jd,
                resolved.tt_jd,
                resolved.ut1_jd,
                resolved.delta_t,
                resolution,
                None,
            )
        }
    }

    /// Разрешает локальное гражданское время в момент.
    ///
    /// - `zone = Utc`: гражданское время трактуется как UTC; до 1972-01-01 —
    ///   как UT1 + ΔT с предупреждением.
    /// - `zone = FixedOffset`: смещение вычитается; после 1972 — от UTC, до —
    ///   от UT1 с предупреждением.
    /// - `zone = Iana`: через встроенную tzdb `jiff`; fold/gap разрешаются
    ///   политикой `policy`; до 1972 смещение применяется к UT1 с
    ///   предупреждением.
    /// - `zone = Lmt`: обязателен `observer`; `UT1 = local − lon/15h`,
    ///   `TT = UT1 + ΔT` на любой дате, без pre-1972 предупреждения.
    ///
    /// if `zone == Lmt` и `observer == None` — ошибка
    /// [`TimeError::LmtRequiresObserver`]. Для остальных зон `observer`
    /// игнорируется.
    pub fn from_local(
        civil: CivilDateTime,
        zone: TimeZone,
        observer: Option<&Observer>,
        policy: AmbiguityPolicy,
    ) -> Result<Self, Error> {
        let local_jd = julian_date_from_civil(&civil);
        if let Some(error) = early_outside_error(local_jd, 110.0) {
            return Err(error);
        }
        match zone {
            TimeZone::Utc => resolve_utc(civil, local_jd),
            TimeZone::FixedOffset(offset) => resolve_fixed(civil, local_jd, offset),
            TimeZone::Iana(id) => resolve_iana(civil, id, policy),
            TimeZone::Lmt => resolve_lmt(civil, local_jd, observer),
        }
    }

    /// Момент в шкале UTC.
    pub fn utc(&self) -> JulianDate<Utc> {
        self.utc
    }

    /// Момент в шкале TT.
    pub fn tt(&self) -> JulianDate<Tt> {
        self.tt
    }

    /// Момент в шкале TDB.
    pub fn tdb(&self) -> JulianDate<Tdb> {
        self.tdb
    }

    /// Момент в шкале UT1.
    pub fn ut1(&self) -> JulianDate<Ut1> {
        self.ut1
    }

    /// ΔT = TT − UT1, использованная для этого момента.
    pub fn delta_t(&self) -> DeltaT {
        self.delta_t
    }

    /// Результат разрешения локального времени.
    pub fn resolution(&self) -> &TimeResolution {
        &self.resolution
    }

    /// Временные предупреждения (`EstimatedDeltaT`,
    /// `Pre1972CivilTimeApproximation`) в детерминированном порядке.
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }
}

fn resolve_utc(civil: CivilDateTime, local_jd: f64) -> Result<Moment, Error> {
    let resolution = TimeResolution::new(civil, TimeZone::Utc, ResolutionKind::Utc, Some(0));
    if local_jd < JD_1972_01_01_UTC {
        let delta_t = delta_t_for_utc_like(local_jd)?;
        let tt_jd = local_jd + delta_t.seconds() / SECONDS_PER_DAY;
        check_tt_range(tt_jd)?;
        assemble(
            local_jd,
            tt_jd,
            local_jd,
            delta_t,
            resolution,
            Some(civil.year()),
        )
    } else {
        let resolved = resolve_utc_after_1972(local_jd)?;
        check_tt_range(resolved.tt_jd)?;
        assemble(
            local_jd,
            resolved.tt_jd,
            resolved.ut1_jd,
            resolved.delta_t,
            resolution,
            None,
        )
    }
}

fn resolve_fixed(
    civil: CivilDateTime,
    local_jd: f64,
    offset: crate::zone::FixedOffset,
) -> Result<Moment, Error> {
    let offset_seconds = offset.seconds();
    let base_jd = local_jd - f64::from(offset_seconds) / SECONDS_PER_DAY;
    if let Some(error) = early_outside_error(base_jd, 110.0) {
        return Err(error);
    }
    let resolution = TimeResolution::new(
        civil,
        TimeZone::FixedOffset(offset),
        ResolutionKind::FixedOffset,
        Some(offset_seconds),
    );
    if base_jd < JD_1972_01_01_UTC {
        let delta_t = delta_t_for_utc_like(base_jd)?;
        let tt_jd = base_jd + delta_t.seconds() / SECONDS_PER_DAY;
        check_tt_range(tt_jd)?;
        assemble(
            base_jd,
            tt_jd,
            base_jd,
            delta_t,
            resolution,
            Some(civil.year()),
        )
    } else {
        let resolved = resolve_utc_after_1972(base_jd)?;
        check_tt_range(resolved.tt_jd)?;
        assemble(
            base_jd,
            resolved.tt_jd,
            resolved.ut1_jd,
            resolved.delta_t,
            resolution,
            None,
        )
    }
}

enum IanaOutcome {
    Resolved {
        utc_like_jd: f64,
        offset_seconds: i32,
        kind: ResolutionKind,
    },
    Ambiguous {
        earlier_offset_seconds: i32,
        later_offset_seconds: i32,
    },
    NonExistent,
}

fn resolve_iana(civil: CivilDateTime, id: TzId, policy: AmbiguityPolicy) -> Result<Moment, Error> {
    let tz = jiff::tz::TimeZone::get(id.as_str())
        .map_err(|_| Error::Time(TimeError::UnknownTimeZone))?;
    let year = i16::try_from(civil.year()).map_err(|_| invalid_civil())?;
    let month = i8::try_from(civil.month()).map_err(|_| invalid_civil())?;
    let day = i8::try_from(civil.day()).map_err(|_| invalid_civil())?;
    let hour = i8::try_from(civil.hour()).map_err(|_| invalid_civil())?;
    let minute = i8::try_from(civil.minute()).map_err(|_| invalid_civil())?;
    let second = i8::try_from(civil.second()).map_err(|_| invalid_civil())?;
    let nanosecond = i32::try_from(civil.nanosecond()).map_err(|_| invalid_civil())?;
    let jdt = jiff::civil::DateTime::new(year, month, day, hour, minute, second, nanosecond)
        .map_err(|_| invalid_civil())?;
    let ambiguous = tz.to_ambiguous_zoned_datetime(jdt);
    let outcome = match ambiguous.offset() {
        jiff::tz::AmbiguousOffset::Unambiguous { offset } => {
            let zdt = ambiguous.unambiguous().map_err(|_| invalid_civil())?;
            IanaOutcome::Resolved {
                utc_like_jd: zoned_to_unix_jd(&zdt),
                offset_seconds: offset.seconds(),
                kind: ResolutionKind::Unambiguous,
            }
        }
        jiff::tz::AmbiguousOffset::Fold { before, after } => match policy.fold_choice() {
            crate::policy::FoldChoice::Reject => IanaOutcome::Ambiguous {
                earlier_offset_seconds: before.seconds(),
                later_offset_seconds: after.seconds(),
            },
            crate::policy::FoldChoice::Earlier => {
                let zdt = ambiguous.earlier().map_err(|_| invalid_civil())?;
                IanaOutcome::Resolved {
                    utc_like_jd: zoned_to_unix_jd(&zdt),
                    offset_seconds: zdt.offset().seconds(),
                    kind: ResolutionKind::FoldEarlier,
                }
            }
            crate::policy::FoldChoice::Later => {
                let zdt = ambiguous.later().map_err(|_| invalid_civil())?;
                IanaOutcome::Resolved {
                    utc_like_jd: zoned_to_unix_jd(&zdt),
                    offset_seconds: zdt.offset().seconds(),
                    kind: ResolutionKind::FoldLater,
                }
            }
        },
        jiff::tz::AmbiguousOffset::Gap { .. } => match policy.gap_choice() {
            crate::policy::GapChoice::Reject => IanaOutcome::NonExistent,
            crate::policy::GapChoice::ShiftForward => {
                // jiff `later()` для gap — семантика Temporal compatible:
                // сдвиг вперёд на длину разрыва (например 02:30 → 03:30).
                let zdt = ambiguous.later().map_err(|_| invalid_civil())?;
                IanaOutcome::Resolved {
                    utc_like_jd: zoned_to_unix_jd(&zdt),
                    offset_seconds: zdt.offset().seconds(),
                    kind: ResolutionKind::GapShiftedForward,
                }
            }
        },
    };

    let zone = TimeZone::Iana(id);
    let (base_jd, offset_seconds, kind) = match outcome {
        IanaOutcome::Ambiguous {
            earlier_offset_seconds,
            later_offset_seconds,
        } => {
            return Err(Error::Time(TimeError::AmbiguousLocalTime {
                year: civil.year(),
                month: civil.month(),
                day: civil.day(),
                hour: civil.hour(),
                minute: civil.minute(),
                second: civil.second(),
                nanosecond: civil.nanosecond(),
                zone: zone.canonical_label(),
                earlier_offset_seconds,
                later_offset_seconds,
            }));
        }
        IanaOutcome::NonExistent => {
            return Err(Error::Time(TimeError::NonExistentLocalTime {
                year: civil.year(),
                month: civil.month(),
                day: civil.day(),
                hour: civil.hour(),
                minute: civil.minute(),
                second: civil.second(),
                nanosecond: civil.nanosecond(),
                zone: zone.canonical_label(),
            }));
        }
        IanaOutcome::Resolved {
            utc_like_jd,
            offset_seconds,
            kind,
        } => (utc_like_jd, offset_seconds, kind),
    };

    if let Some(error) = early_outside_error(base_jd, 110.0) {
        return Err(error);
    }
    let resolution = TimeResolution::new(civil, zone, kind, Some(offset_seconds));
    if base_jd < JD_1972_01_01_UTC {
        let delta_t = delta_t_for_utc_like(base_jd)?;
        let tt_jd = base_jd + delta_t.seconds() / SECONDS_PER_DAY;
        check_tt_range(tt_jd)?;
        assemble(
            base_jd,
            tt_jd,
            base_jd,
            delta_t,
            resolution,
            Some(civil.year()),
        )
    } else {
        let resolved = resolve_utc_after_1972(base_jd)?;
        check_tt_range(resolved.tt_jd)?;
        assemble(
            base_jd,
            resolved.tt_jd,
            resolved.ut1_jd,
            resolved.delta_t,
            resolution,
            None,
        )
    }
}

fn zoned_to_unix_jd(zdt: &jiff::ZonedDateTime) -> f64 {
    const UNIX_EPOCH_JD_UTC: f64 = 2_440_587.5;
    let ts = zdt.timestamp();
    let unix_seconds = ts.as_second() as f64 + f64::from(ts.subsec_nanosecond()) / 1_000_000_000.0;
    UNIX_EPOCH_JD_UTC + unix_seconds / SECONDS_PER_DAY
}

fn resolve_lmt(
    civil: CivilDateTime,
    local_jd: f64,
    observer: Option<&Observer>,
) -> Result<Moment, Error> {
    let Some(observer) = observer else {
        return Err(Error::Time(TimeError::LmtRequiresObserver));
    };
    let longitude_deg = observer.longitude().degrees();
    // LMT = UT1 + lambda_east/15h = UT1 + lambda_east/360 days.
    let ut1_jd = local_jd - longitude_deg / 360.0;
    if let Some(error) = early_outside_error(ut1_jd, 110.0) {
        return Err(error);
    }
    if ut1_jd < JD_1972_01_01_UTC {
        let delta_t = delta_t_for_utc_like(ut1_jd)?;
        let tt_jd = ut1_jd + delta_t.seconds() / SECONDS_PER_DAY;
        check_tt_range(tt_jd)?;
        // До 1972 UTC ещё не определена как секундная шкала: приближение
        // UTC = UT1 без предупреждения (LMT всегда трактуется через UT1+ΔT).
        let resolution = TimeResolution::new(civil, TimeZone::Lmt, ResolutionKind::Lmt, None);
        assemble(ut1_jd, tt_jd, ut1_jd, delta_t, resolution, None)
    } else {
        let resolved = resolve_lmt_after_1972(ut1_jd)?;
        check_tt_range(resolved.tt_jd)?;
        let resolution = TimeResolution::new(civil, TimeZone::Lmt, ResolutionKind::Lmt, None);
        assemble(
            resolved.utc_jd,
            resolved.tt_jd,
            resolved.ut1_jd,
            resolved.delta_t,
            resolution,
            None,
        )
    }
}

fn assemble(
    utc_jd: f64,
    tt_jd: f64,
    ut1_jd: f64,
    delta_t: DeltaT,
    resolution: TimeResolution,
    pre1972_warning_year: Option<i32>,
) -> Result<Moment, Error> {
    check_tt_range(tt_jd)?;
    let tdb_jd = tt_jd_to_tdb_jd(tt_jd);
    let mut warnings = delta_t.warnings();
    if let Some(year) = pre1972_warning_year {
        warnings.push(Warning::Pre1972CivilTimeApproximation { year });
    }
    Ok(Moment {
        utc: JulianDate::<Utc>::from_jd(utc_jd)?,
        tt: JulianDate::<Tt>::from_jd(tt_jd)?,
        tdb: crate::scales::jd_tdb(tdb_jd)?,
        ut1: JulianDate::<Ut1>::from_jd(ut1_jd)?,
        delta_t,
        resolution,
        warnings,
    })
}

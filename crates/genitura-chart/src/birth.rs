//! Входные данные рождения: разрешённый [`Moment`] и [`Observer`].
//!
//! [`BirthData`] объединяет момент времени (уже разрешённый в UTC/TT/TDB/UT1
//! с учётом зоны, неоднозначности, LMT и ΔT) и геодезические координаты
//! наблюдателя на WGS84. Оба поля обязательны для расчёта натальной карты:
//! наблюдатель нужен для домов, углов, горизонта и топоцентрических позиций.
//!
//! # Приватность
//!
//! `BirthData` содержит персональные данные (дату, время, координаты).
//! Ручной [`Debug`] редактирует их и печатает `BirthData(<redacted>)`.
//!
//! # Семантика [`BirthDataBuilder`]
//!
//! * Ровно один источник времени: либо [`BirthDataBuilder::local`]
//!   (локальное гражданское время + зона), либо [`BirthDataBuilder::utc`]
//!   (момент в шкале UTC). Повторная установка того же источника или
//!   установка обоих источников считается ошибкой; она фиксируется в
//!   builder и возвращается из [`BirthDataBuilder::build`] как
//!   [`Error::Input`].
//! * [`BirthDataBuilder::ambiguity`] действует только для `local`; для `utc`
//!   политика игнорируется.
//! * [`BirthDataBuilder::observer`] обязателен всегда. Для `TimeZone::Lmt`
//!   без наблюдателя возвращается [`genitura_core::TimeError::LmtRequiresObserver`];
//!   для остальных случаев отсутствие наблюдателя — [`Error::Input`].
//! * LMT переводится в момент по долготе наблюдателя
//!   (`UT1 = local − lon/15h`, `TT = UT1 + ΔT`); зона IANA использует
//!   встроенную tzdb `jiff`, системная tzdb и `TZ` не читаются.

use std::fmt;

use genitura_core::{Error, InputError, JulianDate, Observer, TimeError, Utc};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};

/// Разрешённый момент рождения и координаты наблюдателя.
///
/// Создаётся через [`BirthData::builder`]. Содержит персональные данные;
/// ручной [`Debug`] их редактирует.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "BirthDataRaw", into = "BirthDataRaw")
)]
pub struct BirthData {
    moment: Moment,
    observer: Observer,
}

impl fmt::Debug for BirthData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BirthData(<redacted>)")
    }
}

impl BirthData {
    /// Возвращает builder для пошаговой сборки входных данных.
    #[must_use]
    pub fn builder() -> BirthDataBuilder {
        BirthDataBuilder::default()
    }

    /// Разрешённый момент времени карты.
    pub fn moment(&self) -> &Moment {
        &self.moment
    }

    /// Геодезические координаты наблюдателя (WGS84).
    pub fn observer(&self) -> &Observer {
        &self.observer
    }
}

/// Builder [`BirthData`].
///
/// Содержит потенциально персональные данные; [`Debug`] редактирует их.
#[derive(Clone, Default)]
pub struct BirthDataBuilder {
    local: Option<(CivilDateTime, TimeZone)>,
    utc: Option<JulianDate<Utc>>,
    ambiguity: AmbiguityPolicy,
    observer: Option<Observer>,
    duplicate_time_source: bool,
}

impl fmt::Debug for BirthDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BirthDataBuilder(<redacted>)")
    }
}

impl BirthDataBuilder {
    /// Создаёт пустой builder (эквивалентно [`BirthData::builder`]).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт локальное гражданское время и часовой пояс.
    ///
    /// Второй вызов [`local`](Self::local) или вызов после [`utc`](Self::utc)
    /// помечает builder как конфликтующий; ошибка возвращается из
    /// [`build`](Self::build).
    #[must_use]
    pub fn local(mut self, civil: CivilDateTime, zone: TimeZone) -> Self {
        if self.local.is_some() || self.utc.is_some() {
            self.duplicate_time_source = true;
        }
        self.local = Some((civil, zone));
        self
    }

    /// Задаёт момент непосредственно в шкале UTC.
    ///
    /// Второй вызов [`utc`](Self::utc) или вызов после [`local`](Self::local)
    /// помечает builder как конфликтующий; ошибка возвращается из
    /// [`build`](Self::build).
    #[must_use]
    pub fn utc(mut self, utc: JulianDate<Utc>) -> Self {
        if self.local.is_some() || self.utc.is_some() {
            self.duplicate_time_source = true;
        }
        self.utc = Some(utc);
        self
    }

    /// Задаёт политику разрешения неоднозначного/несуществующего локального
    /// времени; действует только для [`local`](Self::local).
    #[must_use]
    pub fn ambiguity(mut self, policy: AmbiguityPolicy) -> Self {
        self.ambiguity = policy;
        self
    }

    /// Задаёт наблюдателя (обязателен для любой карты).
    #[must_use]
    pub fn observer(mut self, observer: Observer) -> Self {
        self.observer = Some(observer);
        self
    }

    /// Собирает [`BirthData`], проверяя наличие времени и наблюдателя и
    /// разрешая локальное время в [`Moment`].
    ///
    /// # Ошибки
    ///
    /// * [`Error::Input`] — время не задано, задано дважды/конфликтующим
    ///   образом или отсутствует наблюдатель (кроме LMT без наблюдателя,
    ///   для которого возвращается [`TimeError::LmtRequiresObserver`]).
    /// * Ошибки [`Moment::from_local`] / [`Moment::from_utc`] (несуществующее
    ///   или неоднозначное локальное время, выход за гарантированный
    ///   диапазон, неизвестная зона и т. п.) пробрасываются как есть.
    pub fn build(self) -> Result<BirthData, Error> {
        if self.duplicate_time_source {
            return Err(Error::Input(InputError::InvalidValue {
                field: "birth_time",
                message: "birth time must be specified exactly once",
            }));
        }

        let observer = match self.observer {
            Some(observer) => observer,
            None => {
                if matches!(
                    self.local.as_ref().map(|(_, zone)| zone),
                    Some(TimeZone::Lmt)
                ) {
                    return Err(Error::Time(TimeError::LmtRequiresObserver));
                }
                return Err(Error::Input(InputError::InvalidValue {
                    field: "observer",
                    message: "observer is required",
                }));
            }
        };

        let moment = match (self.local, self.utc) {
            (Some((civil, zone)), None) => {
                // LMT без наблюдателя уже обработан выше; для остальных зон
                // `Moment::from_local` игнорирует наблюдателя.
                Moment::from_local(civil, zone, Some(&observer), self.ambiguity)?
            }
            (None, Some(utc)) => Moment::from_utc(utc)?,
            (None, None) => {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "birth_time",
                    message: "birth time is required",
                }));
            }
            (Some(_), Some(_)) => {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "birth_time",
                    message: "birth time must be specified exactly once",
                }));
            }
        };

        Ok(BirthData { moment, observer })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use genitura_core::{GeographicLatitude, GeographicLongitude};
    use genitura_time::{FoldChoice, GapChoice, ResolutionKind, TzId};

    fn civil(text: &str) -> CivilDateTime {
        CivilDateTime::parse_iso(text).expect("valid civil datetime")
    }

    fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
        let latitude = GeographicLatitude::from_degrees(latitude_deg).expect("latitude");
        let longitude = GeographicLongitude::from_degrees(longitude_deg).expect("longitude");
        Observer::new(latitude, longitude, 0.0).expect("observer")
    }

    fn iana(name: &str) -> TimeZone {
        TimeZone::Iana(TzId::new(name).expect("valid IANA zone"))
    }

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn moscow_local_time_resolves_to_utc_plus_three() {
        let moscow = observer(55.7558, 37.6173);
        let birth = BirthData::builder()
            .local(civil("2024-07-15T12:30:00"), iana("Europe/Moscow"))
            .observer(moscow)
            .build()
            .expect("Moscow birth data");

        let resolution = birth.moment().resolution();
        assert_eq!(resolution.kind(), ResolutionKind::Unambiguous);
        assert_eq!(resolution.utc_offset_seconds(), Some(3 * 3600));
        assert_eq!(
            birth.moment(),
            &Moment::from_local(
                civil("2024-07-15T12:30:00"),
                iana("Europe/Moscow"),
                Some(&moscow),
                AmbiguityPolicy::default(),
            )
            .expect("moment")
        );
        // 12:30 UTC+3 = 09:30 UTC.
        let expected = civil("2024-07-15T09:30:00").julian_date();
        assert!((birth.moment().utc().to_jd() - expected).abs() < 1e-9);
        assert_eq!(birth.observer(), &moscow);
    }

    #[test]
    fn utc_builder_preserves_instant_and_ignores_ambiguity() {
        let utc = JulianDate::<Utc>::from_jd(2_451_545.0).expect("JD");
        let obs = observer(51.5, 0.0);
        let policy = AmbiguityPolicy::default().on_fold(FoldChoice::Later);
        let birth = BirthData::builder()
            .utc(utc)
            .ambiguity(policy)
            .observer(obs)
            .build()
            .expect("UTC birth data");

        assert_eq!(birth.moment().utc(), utc);
        assert_eq!(birth.moment().resolution().kind(), ResolutionKind::Utc);
        assert_eq!(birth.observer(), &obs);
    }

    #[test]
    fn lmt_with_observer_uses_longitude_and_without_observer_fails() {
        let moscow = observer(55.7558, 37.6173);
        let civil_time = civil("2024-07-15T12:30:00");
        let birth = BirthData::builder()
            .local(civil_time, TimeZone::Lmt)
            .observer(moscow)
            .build()
            .expect("LMT birth data");
        assert_eq!(birth.moment().resolution().kind(), ResolutionKind::Lmt);
        assert_eq!(birth.moment().resolution().utc_offset_seconds(), None);
        let expected_ut1 = civil_time.julian_date() - 37.6173 / 360.0;
        assert!((birth.moment().ut1().to_jd() - expected_ut1).abs() < 1e-9);

        let error = BirthData::builder()
            .local(civil_time, TimeZone::Lmt)
            .build()
            .expect_err("LMT without observer must fail");
        assert!(matches!(error, Error::Time(TimeError::LmtRequiresObserver)));
    }

    #[test]
    fn dst_fold_and_gap_follow_ambiguity_policy() {
        let new_york = iana("America/New_York");
        let obs = observer(40.7128, -74.0060);

        let gap_civil = civil("2021-03-14T02:30:00");
        let gap_error = BirthData::builder()
            .local(gap_civil, new_york.clone())
            .observer(obs)
            .build()
            .expect_err("gap rejected by default");
        assert!(matches!(
            gap_error,
            Error::Time(TimeError::NonExistentLocalTime { .. })
        ));
        let gap_shifted = BirthData::builder()
            .local(gap_civil, new_york.clone())
            .ambiguity(AmbiguityPolicy::default().on_gap(GapChoice::ShiftForward))
            .observer(obs)
            .build()
            .expect("gap shifted forward");
        assert_eq!(
            gap_shifted.moment().resolution().kind(),
            ResolutionKind::GapShiftedForward
        );

        let fold_civil = civil("2021-11-07T01:30:00");
        let fold_error = BirthData::builder()
            .local(fold_civil, new_york.clone())
            .observer(obs)
            .build()
            .expect_err("fold rejected by default");
        assert!(matches!(
            fold_error,
            Error::Time(TimeError::AmbiguousLocalTime { .. })
        ));
        let fold_earlier = BirthData::builder()
            .local(fold_civil, new_york.clone())
            .ambiguity(AmbiguityPolicy::default().on_fold(FoldChoice::Earlier))
            .observer(obs)
            .build()
            .expect("fold earlier");
        assert_eq!(
            fold_earlier.moment().resolution().kind(),
            ResolutionKind::FoldEarlier
        );
        let fold_later = BirthData::builder()
            .local(fold_civil, new_york)
            .ambiguity(AmbiguityPolicy::default().on_fold(FoldChoice::Later))
            .observer(obs)
            .build()
            .expect("fold later");
        assert_eq!(
            fold_later.moment().resolution().kind(),
            ResolutionKind::FoldLater
        );
        assert!(fold_later.moment().utc().to_jd() > fold_earlier.moment().utc().to_jd());
    }

    #[test]
    fn missing_time_and_missing_observer_are_clear_errors() {
        let obs = observer(51.5, 0.0);
        let missing_time = BirthData::builder()
            .observer(obs)
            .build()
            .expect_err("time is required");
        assert!(matches!(
            missing_time,
            Error::Input(InputError::InvalidValue {
                field: "birth_time",
                ..
            })
        ));

        let missing_observer = BirthData::builder()
            .local(civil("2024-07-15T12:30:00"), TimeZone::Utc)
            .build()
            .expect_err("observer is required");
        assert!(matches!(
            missing_observer,
            Error::Input(InputError::InvalidValue {
                field: "observer",
                ..
            })
        ));

        let utc = JulianDate::<Utc>::from_jd(2_451_545.0).expect("JD");
        let missing_utc_observer = BirthData::builder()
            .utc(utc)
            .build()
            .expect_err("observer is required for UTC too");
        assert!(matches!(
            missing_utc_observer,
            Error::Input(InputError::InvalidValue {
                field: "observer",
                ..
            })
        ));
    }

    #[test]
    fn duplicate_and_conflicting_time_sources_fail_at_build() {
        let obs = observer(55.7558, 37.6173);
        let local = || BirthData::builder().local(civil("2024-07-15T12:30:00"), TimeZone::Utc);
        let utc = JulianDate::<Utc>::from_jd(2_451_545.0).expect("JD");

        for error in [
            local()
                .utc(utc)
                .observer(obs)
                .build()
                .expect_err("local+utc"),
            local()
                .local(civil("2024-07-15T13:30:00"), TimeZone::Utc)
                .observer(obs)
                .build()
                .expect_err("local twice"),
            BirthData::builder()
                .utc(utc)
                .utc(utc)
                .observer(obs)
                .build()
                .expect_err("utc twice"),
        ] {
            assert!(matches!(
                error,
                Error::Input(InputError::InvalidValue {
                    field: "birth_time",
                    ..
                })
            ));
        }
    }

    #[test]
    fn debug_redacts_birth_data_and_types_are_send_sync() {
        let birth = BirthData::builder()
            .local(civil("2024-07-15T12:30:00"), TimeZone::Utc)
            .observer(observer(55.7558, 37.6173))
            .build()
            .expect("birth data");
        let debug = format!("{birth:?}");
        assert_eq!(debug, "BirthData(<redacted>)");
        assert!(!debug.contains("2024"));
        assert!(!debug.contains("55.7558"));

        let builder_debug = format!(
            "{:?}",
            BirthData::builder().observer(observer(55.7558, 37.6173))
        );
        assert_eq!(builder_debug, "BirthDataBuilder(<redacted>)");

        assert_send_sync::<BirthData>();
        assert_send_sync::<BirthDataBuilder>();
    }
}

#[cfg(feature = "serde")]
const BIRTH_DATA_SCHEMA_VERSION: u32 = 1;

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BirthDataRaw {
    schema_version: u32,
    moment: Moment,
    observer: Observer,
}

#[cfg(feature = "serde")]
impl From<BirthData> for BirthDataRaw {
    fn from(birth: BirthData) -> Self {
        Self {
            schema_version: BIRTH_DATA_SCHEMA_VERSION,
            moment: birth.moment,
            observer: birth.observer,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<BirthDataRaw> for BirthData {
    type Error = Error;

    fn try_from(raw: BirthDataRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != BIRTH_DATA_SCHEMA_VERSION {
            return Err(Error::Input(InputError::InvalidValue {
                field: "birth_data",
                message: "unsupported schema_version",
            }));
        }
        Ok(BirthData {
            moment: raw.moment,
            observer: raw.observer,
        })
    }
}

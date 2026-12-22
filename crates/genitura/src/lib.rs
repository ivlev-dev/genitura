//! `genitura` — офлайн-библиотека расчёта астрологических карт с
//! воспроизводимым происхождением результата.
//!
//! Единственный публичный фасад workspace. Доступны типы предметного ядра,
//! контракт [`Ephemeris`] (включая состояние центра Земли и геоцентрической
//! Луны), типизированные шкалы времени и API M1 (`CivilDateTime`,
//! `TimeZone`/`TzId`/`FixedOffset`, `AmbiguityPolicy`, `Moment`, `DeltaT`),
//! астрономический слой M3 ([`apparent_position`], [`horizontal_position`],
//! [`sidereal_time`], [`node_position`], [`mean_lilith`], [`true_lilith`],
//! [`lilith_position`], [`selena_position`], [`horizon_events`],
//! [`heliocentric_position`], [`heliocentric_positions`], [`HeliocentricFrame`],
//! [`HeliocentricPosition`], [`astro`]),
//! адаптер Octant v5
//! ([`octant`], [`OctantEphemeris`], [`OctantConfig`], [`BodyTheory`],
//! [`MoonTheory`], [`PlanetTheory`] под фичей `octant`: по умолчанию
//! Солнце — VSOP87E, Луна — ELP/MPP02 (LLR), планеты — VSOP2013/TOP2013;
//! для каждого тела доступна произвольная аналитическая теория или численный
//! источник), численный backend JPL DE/INPOP21a/EPM2021(H) под фичей
//! `jpl` (`jpl`, `JplEphemeris`), айанамши ([`ayanamsha_value`],
//! [`mean_ayanamsha_value`]) и
//! таблицы ([`decan_at`], [`term_at`], [`sabian_degree`], `SabianDegree`,
//! [`sabian_symbol`], а также [`SabianSymbolTable`] /
//! [`SabianSymbolMetadata`] / [`SabianError`] — загрузчик лицензируемых
//! пользователем JSON-таблиц текстов без встроенных текстов) M4, а также углы ([`angles`],
//! [`Angles`]), системы домов ([`houses()`]) и сборка карты ([`BirthData`],
//! [`NatalChart`], [`NatalChartBuilder`]) M5; ведический слой v0.2/v0.3
//! ([`vedic`]: накшатры/пады, 27- и 28-накшатровая схема с Абхиджит, 16 варг,
//! граха-/раши-дришти, [`VedicChart`], панчанга, Сударшана-карта и
//! Сударшана-даша, даши с переменной длиной года через
//! [`YearArithmetic`]/[`VariableYearCalendar`] и функции `*_with_calendar`,
//! гочара, Аштакаварга D-1 и варга-Аштакаварга
//! ([`ashtakavarga_for_varga`]), шодхана и шодхья-пинда,
//! полная Шадбала и Дрик-бала ([`shadbala()`]) с [`IshtaKashtaPhala`],
//! сожжением ([`CombustionInfo`]) и Балади-авастхой ([`BaladiAvastha`]),
//! точнодолготные арудхи ([`ArudhaLongitudePadas`]), упрощённый движок силы
//! ([`graha_strength`]) и выбор соуправителей Скорпиона/Водолея
//! ([`co_lord_strength_with_options`]: Шадбала планеты против явной узловой
//! оценки), и другие производные; [`VedicChart`] хранит
//! метаданные эфемерид точек — скорость, направление, широту/расстояние и
//! сдвиг зодиака) и
//! западный прогнозный слой v0.3 ([`predictive`]: транзиты, вторичные
//! прогрессии, солнечные дуги, соляры, лунары и планетарные возвраты
//! ([`planetary_return`], [`planetary_return_after`]), профекции
//! (`Annual`/`Monthly`/`Daily`/`Hourly` с опорой [`ProfectionAnchor`]:
//! Асцендент, Луна, Солнце или жребий), первичные дирекции
//! (прямые/converse/оба [`DirectionMode`], аспектные лучи
//! [`DirectionAspect`] и орбис `max_orb_degrees`), синастрия ([`synastry()`],
//! [`Synastry`]) и композитные карты ([`composite_chart`],
//! [`CompositeChart`]); в ядре и транзитах доступны 20 видов аспектов —
//! 5 мажорных, 6 минорных, септиль/новиль и 7 расширенных гармоник
//! (`AspectKind::{Semiseptile, Decile, Tredecile, Quindecile, Vigintile,
//! Binovile, Triseptile}`), профили `AspectOptions::{harmonics, complete,
//! extended_harmonics, extended, full, all_with_harmonics}`; истинная Лилит
//! поддержана во всех прогнозных точках).
//!
//! # Пример: ядро
//!
//! ```
//! use genitura::prelude::*;
//!
//! let longitude = EclipticLongitude::from_degrees(370.0).unwrap();
//! assert_eq!(longitude.degrees(), 10.0);
//! assert_eq!(longitude.sign(), Sign::Aries);
//!
//! let points = PointSet::default_chart();
//! assert!(points.contains(EphemerisPoint::Body(Body::Sun)));
//! assert!(!points.contains(EphemerisPoint::Body(Body::Pluto)));
//! ```
//!
//! # Пример: локальное время Москвы и LMT
//!
//! ```
//! use genitura::prelude::*;
//!
//! let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00").unwrap();
//! let moscow = TimeZone::Iana(TzId::new("Europe/Moscow").unwrap());
//! let moment = Moment::from_local(civil, moscow, None, AmbiguityPolicy::default()).unwrap();
//! assert_eq!(moment.resolution().kind(), ResolutionKind::Unambiguous);
//! assert_eq!(moment.resolution().utc_offset_seconds(), Some(3 * 3600));
//! // 12:30 UTC+3 = 09:30 UTC.
//! let utc_civil = CivilDateTime::new(2024, 7, 15, 9, 30, 0).unwrap();
//! let expected_utc = utc_civil.julian_date();
//! assert!((moment.utc().to_jd() - expected_utc).abs() < 1e-6);
//!
//! // LMT для Москвы (37.6173° в.д.): UT1 = local − 37.6173°/15° часов.
//! let lat = GeographicLatitude::from_degrees(55.7558).unwrap();
//! let lon = GeographicLongitude::from_degrees(37.6173).unwrap();
//! let observer = Observer::new(lat, lon, 0.0).unwrap();
//! let lmt = Moment::from_local(civil, TimeZone::Lmt, Some(&observer), AmbiguityPolicy::default()).unwrap();
//! assert_eq!(lmt.resolution().kind(), ResolutionKind::Lmt);
//! assert_eq!(lmt.resolution().utc_offset_seconds(), None);
//! assert!((lmt.ut1().to_jd() - (civil.julian_date() - 37.6173 / 360.0)).abs() < 1e-9);
//! ```
//!
//! # Пример: айанамша, деканы и термины
//!
//! ```
//! use genitura::prelude::*;
//!
//! let j2000 = JulianDate::<Tt>::from_jd(2_451_545.0).unwrap();
//! let ayanamsha = ayanamsha_value(Ayanamsha::Lahiri, j2000).unwrap();
//! assert!((ayanamsha.degrees() - (23.0 + 51.0 / 60.0 + 11.6008 / 3600.0)).abs() < 1e-4);
//!
//! let longitude = EclipticLongitude::from_degrees(10.5).unwrap();
//! let decan = decan_at(longitude);
//! assert_eq!(decan.sign(), Sign::Aries);
//! assert_eq!(decan.index(), 2);
//! assert_eq!(decan.ruler(), ClassicalPlanet::Sun);
//!
//! let term = term_at(longitude, TermsScheme::Egyptian);
//! assert_eq!(term.ruler(), ClassicalPlanet::Venus);
//! assert_eq!((term.start_degree(), term.end_degree()), (6.0, 12.0));
//! ```
//!
//! # Пример: углы и дома
//!
//! ```
//! use genitura::prelude::*;
//!
//! let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").unwrap();
//! let moment =
//!     Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap();
//! let observer = Observer::new(
//!     GeographicLatitude::from_degrees(51.5).unwrap(),
//!     GeographicLongitude::from_degrees(0.0).unwrap(),
//!     0.0,
//! )
//! .unwrap();
//! let angles = angles(&moment, &observer, Zodiac::Tropical).unwrap();
//! let houses = houses(
//!     &moment,
//!     &observer,
//!     Zodiac::Tropical,
//!     &HouseOptions::new(HouseSystem::Placidus),
//! )
//! .unwrap();
//! assert_eq!(houses.value.system(), HouseSystem::Placidus);
//! assert!(houses.warnings.is_empty());
//! assert!((0.0..360.0).contains(&angles.ascendant().degrees()));
//! assert!((0.0..360.0).contains(&houses.value.boundaries()[0].degrees()));
//! ```
//!
//! # Пример: данные рождения и натальная карта
//!
//! ```
//! use genitura::prelude::*;
//!
//! let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00").unwrap();
//! let zone = TimeZone::Iana(TzId::new("Europe/Moscow").unwrap());
//! let observer = Observer::new(
//!     GeographicLatitude::from_degrees(55.7558).unwrap(),
//!     GeographicLongitude::from_degrees(37.6173).unwrap(),
//!     0.0,
//! )
//! .unwrap();
//! let birth = BirthData::builder()
//!     .local(civil, zone)
//!     .observer(observer)
//!     .build()
//!     .unwrap();
//! assert_eq!(birth.moment().resolution().kind(), ResolutionKind::Unambiguous);
//! assert_eq!(birth.moment().resolution().utc_offset_seconds(), Some(3 * 3600));
//! ```
//!
//! Полный расчёт [`NatalChart`] с `OctantEphemeris` (файлы данных v5
//! передаются явно) показан в документации модуля [`octant`] (фича `octant`).
//! Численные эфемериды JPL DE440/DE440s/DE441/DE442, INPOP21a и
//! EPM2021/EPM2021H доступны через `JplEphemeris` под опциональной фичей
//! `jpl` (см. модуль `jpl`).
//!
//! # Пример: звёздное время и Лилит
//!
//! ```
//! use genitura::prelude::*;
//!
//! let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").unwrap();
//! let moment =
//!     Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap();
//! let sidereal = sidereal_time(&moment).unwrap();
//! assert!((0.0..360.0).contains(&sidereal.gast_degrees()));
//! let lilith = mean_lilith(&moment).unwrap();
//! assert!(lilith.longitude().degrees().is_finite());
//! assert!(lilith.motion().is_some());
//! // Истинная (оскулирующая) Лилит требует эфемериду: см. true_lilith/ephemeris.
//! let kind = LilithKind::True;
//! assert_ne!(kind, LilithKind::Mean);
//! ```
//!
//! Примеры с `OctantEphemeris` и каталогом данных — в документации модуля
//! [`octant`] (фича `octant`, включена по умолчанию).

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura requires the `std` feature; no_std is not supported in v0.1");

pub use genitura_astro::{
    ApparentPosition, DerivedPosition, HeliocentricFrame, HeliocentricPosition, HorizonEvent,
    HorizonEventKind, HorizonOptions, HorizontalPosition, SiderealTime, WithWarnings,
    apparent_position, apparent_positions, armc, heliocentric_position, heliocentric_positions,
    horizon_events, horizontal_position, lilith_position, local_sidereal_time, mean_lilith,
    node_position, selena_position, sidereal_time, true_lilith,
};
pub use genitura_chart::{
    Angles, BirthData, BirthDataBuilder, MAX_SABIAN_METADATA_CHARS, MAX_SABIAN_SYMBOL_CHARS,
    MAX_SABIAN_TABLE_BYTES, NatalChart, NatalChartBuilder, SABIAN_SYMBOL_COUNT, SabianDegree,
    SabianError, SabianSymbolMetadata, SabianSymbolSource, SabianSymbolTable, angles,
    angles_with_ephemeris, ayanamsha_value, decan_at, houses, houses_with_ephemeris,
    mean_ayanamsha_value, sabian_degree, sabian_symbol, term_at, zodiac_offset_degrees,
};
pub use genitura_core::*;
pub use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
#[cfg(feature = "jpl")]
pub use genitura_jpl::{
    DE440_FILE_NAME, DE440S_FILE_NAME, DE441_FILE_NAME, DE442_FILE_NAME, DE442S_FILE_NAME,
    DEFAULT_FILE_NAME, EPM2021_FILE_NAME, EPM2021H_FILE_NAME, INPOP21A_FILE_NAME, JplEphemeris,
    NumericalEphemeris, NumericalSource,
};
#[cfg(all(feature = "octant", not(feature = "jpl")))]
pub use genitura_octant::NumericalSource;
#[cfg(feature = "octant")]
pub use genitura_octant::{BodyTheory, MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory};
pub use genitura_predictive::{
    ApplyingState, CompositeChart, CompositeOptions, DEFAULT_RETURN_TOLERANCE_SECONDS,
    DirectedChart, DirectionAspect, DirectionKey, DirectionMode, HouseOverlay,
    JULIAN_PROGRESSION_YEAR_DAYS, LunarReturn, MAX_RETURN_TOLERANCE_SECONDS, MidpointPolicy,
    NAIBOD_DEGREES_PER_YEAR, PTOLEMY_DEGREES_PER_YEAR, PredictivePosition, PrimaryDirection,
    PrimaryDirectionMethod, PrimaryDirectionOptions, Profection, ProfectionAnchor, ProfectionLevel,
    ProfectionOptions, ProfectionPeriod, ProgressedAngleValues, ProgressedAngles, ProgressedChart,
    ProgressionOptions, ProgressionYearLength, ReturnChart, ReturnKind, ReturnOptions,
    SolarArcOptions, SolarReturn, Synastry, SynastryAspect, SynastryOptions,
    TROPICAL_PROGRESSION_YEAR_DAYS, TransitAspect, TransitChart, TransitOptions, annual_profection,
    composite_chart, daily_profection, hourly_profection, lunar_return, monthly_profection,
    planetary_return, planetary_return_after, primary_directions, profection,
    secondary_progressions, secondary_progressions_at, sign_lord, solar_arc_directions,
    solar_arc_directions_at, solar_return, solar_return_after, synastry, transit_chart,
};
pub use genitura_time::{
    AmbiguityPolicy, CivilDateTime, DeltaT, FixedOffset, FoldChoice, GapChoice, Moment,
    ResolutionKind, TimeResolution, TimeZone, TzId, civil_from_julian_date, days_in_month, delta_t,
    is_leap_year, julian_date_from_civil,
};
pub use genitura_vedic::{
    ABHIJIT_END_DEGREES, ABHIJIT_START_DEGREES, ArudhaLongitudePadas, ArudhaMode, ArudhaOptions,
    ArudhaPadas, Ashtakavarga, AshtakavargaChecks, AshtakavargaOptions, AshtakavargaPlanet,
    AshtakavargaReductionOptions, AshtakavargaTables, AshtakavargaTradition, AvasthaDignity,
    AvasthaFriendship, AvasthaOptions, AvasthaPriority, Avasthas, BaladiAvastha, BaladiAvasthaRule,
    CharaAntardashaScheme, CharaCoLordRule, CharaDashaOptions, CharaDurationRule, CharaScheme,
    CheshtaBala, CheshtaMotion, CheshtaSource, CoLordPolicy, CoLordReason, CoLordStrength,
    CombustionInfo, CombustionPolicy, DASAVARGA_WEIGHTS, DashaChecks, DashaLord, DashaOptions,
    DashaPeriod, DashaSeed, DashaSystem, DashaTree, DayWindow, DeeptadiAvastha, DignityAdjustment,
    DrikAspect, DrikBala, DrikBalaScheme, FirstPeriodMode, GocharaEntry, GocharaOptions,
    GocharaReference, GocharaResult, Graha, GrahaDignity, GrahaStrength, HoraScheme,
    IshtaKashtaPhala, KalaBala, Karana, LakshmiScheme, MandiScheme, MissingCheshtaPolicy,
    MoolatrikonaScope, NODE_VIRUPAS_PER_POINT, Nakshatra, NakshatraLord, NakshatraPosition,
    NakshatraScheme, NodeAspectScheme, NodeGocharaScheme, Paksha, Panchanga, PanchangaOptions,
    PartForGulika, PlanetAvastha, PlanetShadbala, PlanetVargaDipadya, PolarFallback,
    RetrogradeMissingPolicy, SAPTAVARGA_WEIGHTS, SHADBALA_GRAHAS,
    SHADBALA_REQUIRED_MINIMUM_VIRUPAS, SHADVARGA_WEIGHTS, SHODASAVARGA_WEIGHTS,
    SHODHYA_GRAHA_MULTIPLIERS, SHODHYA_RASI_MULTIPLIERS, SankataLords, SaptavargajaDignity,
    SaptavargajaPart, SaptavargajaScheme, SecondCycleRule, Shadbala, ShadbalaOptions,
    ShashtiamsaScheme, ShodhanaAshtakavarga, ShodhanaChecks, ShodhanaOptions, ShodhyaPinda,
    SolarUpagrahas, SolarYearFrame, SolarYearMode, SthanaBala, StrengthFactor, StrengthFactorKind,
    StrengthReason, SudarshanaAnchor, SudarshanaChart, SudarshanaDasha, SudarshanaDashaChecks,
    SudarshanaDashaOptions, SudarshanaPeriod, SudarshanaPoint, SudarshanaWheel, SunriseDefinition,
    TemporalUpagrahas, Tithi, TrikonaZeroRule, TrimsamsaScheme, Upagraha, UpagrahaOptions,
    UpagrahaPosition, UpagrahaUnavailable, Upagrahas, VIRUPAS_PER_RUPA, Vara, Varga,
    VargaDipadyaBand, VargaDipadyaDignity, VargaDipadyaDignityMode, VargaDipadyaOptions,
    VargaDipadyaPart, VargaDipadyaReport, VargaDipadyaScheme, VargaLongitudeMode, VargaOptions,
    VargaPosition, VargaScheme, VariableYearCalendar, VarshaMasaDinaHoraBala, VedhaCause,
    VedhaReference, VedicAspectOptions, VedicChart, VedicOptions, VedicPoint, VelaMoment,
    VimshottariOptions, VimshottariSeed, ViparitaCause, WeekdayBoundary,
    YOGA_REPORT_SCHEMA_VERSION, YearArithmetic, YearLength, YearLongitudeProvider, Yoga,
    YogaConnection, YogaConnectionOptions, YogaKind, YogaOccurrence, YogaOptions, YogaReport,
    Yogini, YoginiOptions, YoginiStartRule, YuddhaEvent, YuddhaRule, arudha_longitude_padas,
    arudha_longitude_padas_from_graha_longitudes, arudha_pada_for_sign, arudha_padas,
    arudha_padas_from_graha_signs, ashtakavarga, ashtakavarga_for_varga,
    ashtakavarga_for_varga_with_options, ashtakavarga_from_signs, ashtakavarga_with_options,
    ashtakavarga_with_shodhana, avasthas, chara_dasha, chara_dasha_from_signs,
    chara_dasha_from_signs_with_calendar, chara_dasha_with_calendar, co_lord_strength,
    co_lord_strength_with_options, deeptadi_avastha, ekadhipati_shodhana_row, gochara,
    gochara_with_ashtakavarga, graha_drishti, graha_drishti_for_graha, graha_drishti_signs,
    graha_drishti_signs_for_graha, graha_signs_from_chart, graha_strength, nakshatra_position,
    nakshatra_position_with_scheme, occupied_signs_from_chart, panchanga,
    panchanga_from_longitudes, panchanga_with_options, panchanga_with_vara, rashi_drishti,
    rashi_drishti_signs, required_minimum_virupas, shadbala, shodhana, shodhana_from_chart,
    shodhya_pinda, shodhya_pindas, solar_upagrahas, sudarshana_chart, sudarshana_dasha,
    sudarshana_dasha_from_signs, sudarshana_dasha_from_signs_with_calendar,
    sudarshana_dasha_with_calendar, sudarshana_dasha_with_options, temporal_upagrahas,
    trikona_shodhana_row, upagrahas, varga_dipadya, varga_longitude, varga_position,
    varga_position_with_options, varga_sign, varga_sign_with_options, vimshottari_dasha,
    vimshottari_dasha_with_calendar, yogas, yogini_dasha, yogini_dasha_with_calendar,
};

/// Предметные типы-значения, инварианты, ошибки и предупреждения.
pub mod core {
    pub use genitura_core::*;
}

/// Шкалы времени и календарные типы.
pub mod time {
    pub use genitura_time::*;
}

/// Трейт [`Ephemeris`] и типы контракта сырого эфемеридного слоя.
pub mod ephemeris {
    pub use genitura_ephemeris::*;
}

pub mod astro {
    //! Астрономические преобразования и модели.
    //!
    //! Полный низкоуровневый слой: прецессия/нутация, frame bias, звёздное
    //! время, световое время, аберрация, топоцентрика, EMB↔Earth, видимые и
    //! горизонтальные положения, средние/истинные узлы, средняя и истинная
    //! (оскулирующая) Лилит, горизонтные события.
    pub use genitura_astro::*;
}

/// Входные данные рождения: момент и наблюдатель.
pub mod birth {
    pub use genitura_chart::{BirthData, BirthDataBuilder};
}

/// Сборка натальной карты и производных представлений.
pub mod chart {
    pub use genitura_chart::*;
}

/// Ведический слой v0.2-A/v0.2-B/v0.3: накшатры и пады (27-схема и
/// 28-накшатровая схема с Абхиджит), шодашаварга (16 варг), граха- и
/// раши-дришти, арудха-пады (знаковые и точнодолготные
/// [`ArudhaLongitudePadas`]; включая [`CoLordPolicy::Stronger`] по движку
/// [`co_lord_strength_with_options`]: полная Шадбала планеты против явной
/// узловой вирупа-оценки `NODE_VIRUPAS_PER_POINT`), упаграхи (солнечные и
/// временные, включая [`SunriseDefinition::FixedSixEighteenLmt`]), панчанга
/// ([`panchanga()`]: титхи/пакша/накшатра/йога/карана/вара), Сударшана-карта
/// и Сударшана-даша ([`sudarshana_dasha()`]), [`VedicChart`] над
/// сидерической [`NatalChart`] (с метаданными эфемерид/скорости точек и
/// сдвигом зодиака: [`VedicPoint::ephemeris`],
/// [`VedicPoint::speed_deg_per_day`], [`VedicPoint::motion`],
/// [`VedicChart::zodiac_offset_degrees`],
/// [`VedicChart::with_point_ephemeris`],
/// [`VedicChart::with_zodiac_offset_degrees`]), полная Шадбала (шесть сил,
/// [`IshtaKashtaPhala`], сожжение [`CombustionInfo`], Балади-авастха
/// [`BaladiAvastha`], точная Чешта через
/// [`ShadbalaOptions::with_mean_longitude_and_sighrochcha`]) и Дрик-бала
/// ([`shadbala()`], [`Shadbala`], [`ShadbalaOptions`], [`PlanetShadbala`],
/// [`SthanaBala`], [`KalaBala`], [`CheshtaBala`], [`DrikBala`]), деептади-
/// авастхи ([`avasthas`], [`DeeptadiAvastha`], [`AvasthaOptions`],
/// [`Avasthas`]), варга-дипадья / Вимшопака-бала ([`varga_dipadya()`],
/// [`VargaDipadyaReport`], [`VargaDipadyaScheme`]) и йоги ([`yogas()`],
/// [`YogaKind`], [`YogaReport`], [`YogaOptions`]; 23 вида, спорная
/// KalaSarpa выключена по умолчанию), а также
/// прогнозный слой v0.3: даши ([`vimshottari_dasha`], [`yogini_dasha`],
/// [`chara_dasha`]) и их варианты с переменной длиной года через
/// [`YearArithmetic`]/[`VariableYearCalendar`] (`*_with_calendar`,
/// `YearLength::{SolarReturn, SolarLongitude360, Tithi360}`), гочара
/// ([`gochara()`]), Аштакаварга ([`ashtakavarga()`]) и варга-Аштакаварга
/// ([`ashtakavarga_for_varga`]) с шодханой и шодхья-пиндой
/// ([`ashtakavarga_with_shodhana`], [`shodhya_pinda`]),
/// даши с антардаша-схемой BPHS 51 и раздельной Санкатой, а также
/// упрощённый движок силы грах ([`graha_strength`], сохранён для обратной
/// совместимости; выбор соуправителей [`co_lord_strength_with_options`]
/// использует полную Шадбалу для планеты и явную вирупа-оценку узла).
///
/// Астрономия не дублируется: функции принимают готовые сидерические
/// долготы (`EclipticLongitude`) или сидерическую `NatalChart`. Все интервалы
/// полуоткрытые `[start, end)`; аспекты считаются по сидерическим знакам, а не
/// по орбисам градусов.
///
/// # Пример (синтетическая долгота)
///
/// ```
/// use genitura::prelude::*;
///
/// let longitude = EclipticLongitude::from_degrees(0.0).unwrap();
/// let position = nakshatra_position(longitude);
/// assert_eq!(position.nakshatra(), Nakshatra::Ashvini);
/// assert_eq!(position.pada(), 1);
/// assert_eq!(position.pada_sign(), Sign::Aries);
/// assert_eq!(position.lord(), NakshatraLord::Ketu);
///
/// assert_eq!(varga_sign(Varga::D9Navamsa, longitude), Sign::Aries);
/// let navamsa = EclipticLongitude::from_degrees(3.0 + 20.0 / 60.0).unwrap();
/// assert_eq!(varga_sign(Varga::D9Navamsa, navamsa), Sign::Taurus);
///
/// assert!(graha_drishti(
///     Body::Mars,
///     Sign::Aries,
///     Sign::Cancer,
///     VedicAspectOptions::default(),
/// ));
/// assert!(rashi_drishti(Sign::Aries, Sign::Leo));
/// ```
///
/// # Пример v0.2-B (арудхи, солнечные упаграхи, Сударшана)
///
/// ```
/// use genitura::prelude::*;
///
/// let graha_signs = [
///     (Graha::Sun, Sign::Aries),
///     (Graha::Moon, Sign::Aries),
///     (Graha::Mercury, Sign::Pisces),
///     (Graha::Venus, Sign::Aries),
///     (Graha::Mars, Sign::Aries),
///     (Graha::Jupiter, Sign::Aries),
///     (Graha::Saturn, Sign::Aries),
///     (Graha::Rahu, Sign::Aries),
///     (Graha::Ketu, Sign::Aries),
/// ];
/// let padas = arudha_padas_from_graha_signs(
///     Sign::Virgo,
///     &graha_signs,
///     &ArudhaOptions::new(),
/// )
/// .unwrap();
/// assert_eq!(padas.signs()[0], Sign::Gemini);
///
/// let solar = solar_upagrahas(EclipticLongitude::from_degrees(0.0).unwrap());
/// assert_eq!(
///     solar.upaketu(),
///     EclipticLongitude::from_degrees(330.0).unwrap()
/// );
///
/// let chart = SudarshanaChart::from_signs(Sign::Aries, Sign::Cancer, Sign::Leo, &[]);
/// assert_eq!(chart.house_signs(HouseNumber::new(1).unwrap()), [
///     Sign::Aries,
///     Sign::Cancer,
///     Sign::Leo,
/// ]);
/// ```
///
/// # Пример v0.3 (синтетическая карта: даши, гочара, Аштакаварга)
///
/// ```
/// use genitura::prelude::*;
///
/// let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").unwrap();
/// let moment =
///     Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap();
/// let lon = |degrees: f64| EclipticLongitude::from_degrees(degrees).unwrap();
/// let placements = [
///     (ChartPoint::Body(Body::Sun), lon(10.0)),
///     (ChartPoint::Body(Body::Moon), lon(0.0)),
///     (ChartPoint::Body(Body::Mercury), lon(20.0)),
///     (ChartPoint::Body(Body::Venus), lon(40.0)),
///     (ChartPoint::Body(Body::Mars), lon(70.0)),
///     (ChartPoint::Body(Body::Jupiter), lon(100.0)),
///     (ChartPoint::Body(Body::Saturn), lon(130.0)),
///     (ChartPoint::Node(Node::MeanNorth), lon(160.0)),
///     (ChartPoint::Node(Node::MeanSouth), lon(340.0)),
/// ];
/// let chart = VedicChart::from_placements(moment, lon(0.0), &placements, VedicOptions::default())
///     .unwrap();
///
/// // Луна в 0° Овна (Ашвини): первая махадаша Кету, полные 7 лет от рождения.
/// let dasha = vimshottari_dasha(&chart, &VimshottariOptions::new()).unwrap();
/// assert_eq!(dasha.roots()[0].graha(), Some(Graha::Ketu));
/// assert!(dasha.checks().valid());
///
/// // Аштакаварга: SAV = 337, BAV Лагны не входит в SAV.
/// let av = ashtakavarga(&chart).unwrap();
/// assert_eq!(av.checks().sav_total(), 337);
/// assert_eq!(av.bindus(AshtakavargaPlanet::Lagna, Sign::Aries), 3);
///
/// // Гочара: транзит по той же синтетической карте от натальной Луны.
/// let gochara = gochara(&chart, &chart, &GocharaOptions::new()).unwrap();
/// assert_eq!(gochara.transits().len(), 9);
///
/// // Шадбала: шесть сил для семи грах, все суммы в вирупах.
/// let strength = shadbala(&chart, &ShadbalaOptions::new()).unwrap();
/// assert_eq!(strength.planets().len(), 7);
/// assert!(strength.iter().all(|planet| planet.total_virupas().is_finite()));
/// ```
pub mod vedic {
    pub use genitura_vedic::*;
}

/// Западный прогнозный слой v0.3-Western: транзиты, вторичные прогрессии,
/// солнечные дуги, соляры, лунары и планетарные возвраты, профекции всех
/// четырёх уровней (`Annual`/`Monthly`/`Daily`/`Hourly`, опора
/// [`ProfectionAnchor`]), первичные дирекции (прямые/converse/оба, аспектные
/// лучи и орбис), синастрия ([`synastry()`]) и композитные карты
/// ([`composite_chart`]).
///
/// Все функции работают поверх готовой [`NatalChart`] и `&dyn Ephemeris`,
/// не дублируя астрономию, дома и айанамши. Реэкспортирует публичный API
/// `genitura-predictive`: [`transit_chart`], [`secondary_progressions`],
/// [`solar_arc_directions`], [`solar_return`], [`solar_return_after`],
/// [`lunar_return`], [`planetary_return`], [`planetary_return_after`],
/// [`annual_profection`], [`monthly_profection`], [`daily_profection`],
/// [`hourly_profection`], [`profection`], [`primary_directions()`],
/// [`synastry()`], [`composite_chart`] и их типы-опции/результаты
/// ([`ReturnKind`], [`DirectionMode`], [`DirectionAspect`],
/// [`SynastryOptions`], [`Synastry`], [`CompositeOptions`],
/// [`CompositeChart`], [`MidpointPolicy`]). В прогнозных точках поддержаны
/// средняя и истинная Лилит (`LilithKind::{Mean, True}`) и фиктивная Селена.
///
/// # Пример
///
/// ```no_run
/// use genitura::prelude::*;
///
/// fn demo(ephemeris: &dyn Ephemeris, natal: &NatalChart, moment: &Moment) {
///     let transit = transit_chart(
///         ephemeris,
///         natal,
///         moment,
///         None,
///         &TransitOptions::default(),
///     )
///     .unwrap();
///     assert!(!transit.positions().is_empty());
///
///     let target = JulianDate::<Utc>::from_jd(
///         natal.moment().utc().to_jd() + 30.0 * ProgressionYearLength::Tropical.days(),
///     )
///     .unwrap();
///     let progressed = secondary_progressions(
///         natal,
///         ephemeris,
///         target,
///         &ProgressionOptions::default(),
///     )
///     .unwrap();
///     assert!((progressed.age_years() - 30.0).abs() < 1e-9);
///
///     let solar = solar_return(natal, ephemeris, 2024, &ReturnOptions::default()).unwrap();
///     assert_eq!(solar.kind(), ReturnKind::Solar);
/// }
/// ```
pub mod predictive {
    pub use genitura_predictive::*;
}

#[cfg(feature = "octant")]
pub mod octant {
    //! Адаптер `OctantEphemeris` (Octant v5) к трейту [`crate::Ephemeris`],
    //! читающий контейнеры Octant из явно переданного каталога.
    //!
    //! По умолчанию (`OctantConfig::default()`) Солнце/Земля — VSOP87E,
    //! Меркурий–Марс — VSOP2013, Юпитер–Плутон — TOP2013, Луна —
    //! [`MoonTheory::ElpMpp02Llr`] (`elpmpp02-llr.octant`). Опционально
    //! доступны [`MoonTheory::ElpMpp02De405`] (`elpmpp02-de405.octant`),
    //! [`MoonTheory::Elp2000`] (`elp82b.octant`), [`PlanetTheory::Vsop2010`]
    //! (`vsop2010.octant`) и [`PlanetTheory::Top2010`] (`top2010.octant`).
    //! Для каждого из десяти тел можно выбрать произвольную теорию через
    //! [`BodyTheory`] (`OctantConfig::with_body_theory`/`set_body_theory`),
    //! включая численные источники `NumericalSource` (DE440/DE440s/…,
    //! INPOP21a, EPM2021(H), named `.octant`). Обязательные файлы дефолта:
    //! `vsop87e.octant`, `elpmpp02-llr.octant`, `vsop2013.octant`,
    //! `top2013.octant`.
    //!
    //! # Пример
    //!
    //! ```no_run
    //! use genitura::prelude::*;
    //!
    //! let ephemeris = OctantEphemeris::open("/path/to/octant/data").unwrap();
    //! let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").unwrap();
    //! let moment =
    //!     Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap();
    //!
    //! let sun = apparent_position(&ephemeris, &moment, None, Body::Sun).unwrap();
    //! let sidereal = sidereal_time(&moment).unwrap();
    //! let node = node_position(&ephemeris, &moment, Node::TrueNorth).unwrap();
    //! assert!(sun.longitude().degrees().is_finite());
    //! assert!((0.0..360.0).contains(&sidereal.gast_degrees()));
    //! assert!(node.longitude().degrees().is_finite());
    //!
    //! let observer = Observer::new(
    //!     GeographicLatitude::from_degrees(51.5).unwrap(),
    //!     GeographicLongitude::from_degrees(0.0).unwrap(),
    //!     0.0,
    //! )
    //! .unwrap();
    //! let birth = BirthData::builder()
    //!     .local(civil, TimeZone::Utc)
    //!     .observer(observer)
    //!     .build()
    //!     .unwrap();
    //! let chart = NatalChart::builder(&ephemeris, &birth).build().unwrap();
    //! assert!(chart.position(ChartPoint::Body(Body::Sun)).is_some());
    //! assert_eq!(chart.houses().system(), HouseSystem::Placidus);
    //! ```
    pub use genitura_octant::{
        BodyTheory, MoonTheory, NumericalSource, OctantConfig, OctantEphemeris, PlanetTheory,
    };
}

/// Численный эфемеридный backend JPL DE / INPOP21a / EPM2021(H) (фича `jpl`).
///
/// Реэкспортирует публичный API `genitura-jpl`: [`JplEphemeris`] (псевдоним
/// [`NumericalEphemeris`]) реализует [`crate::Ephemeris`] поверх
/// универсальных численных контейнеров Octant v5 (`OCTNUM4`), открываемых из
/// явно переданного каталога. Поддерживаются JPL DE440/DE440s/DE441/DE442/
/// DE442s, INPOP21a, EPM2021/EPM2021H и любые совместимые SPK-контейнеры;
/// источник выбирается [`NumericalSource`] или именем файла. Данные не входят
/// в поставку и загружаются/конвертируются отдельно.
#[cfg(feature = "jpl")]
pub mod jpl {
    pub use genitura_jpl::*;
}

/// Часто используемые типы и трейты.
pub mod prelude {
    #[cfg(all(feature = "octant", not(feature = "jpl")))]
    pub use crate::NumericalSource;
    pub use crate::{
        ABHIJIT_END_DEGREES, ABHIJIT_START_DEGREES, ArudhaLongitudePadas, ArudhaOptions,
        ArudhaPadas, AvasthaDignity, AvasthaFriendship, AvasthaOptions, AvasthaPriority, Avasthas,
        BaladiAvastha, BaladiAvasthaRule, CheshtaBala, CoLordPolicy, CoLordStrength,
        CombustionInfo, CombustionPolicy, DASAVARGA_WEIGHTS, DayWindow, DeeptadiAvastha, DrikBala,
        Graha, GrahaDignity, GrahaStrength, HoraScheme, IshtaKashtaPhala, KalaBala, Karana,
        LakshmiScheme, MandiScheme, NODE_VIRUPAS_PER_POINT, Nakshatra, NakshatraLord,
        NakshatraPosition, NakshatraScheme, NodeAspectScheme, Paksha, Panchanga, PanchangaOptions,
        PartForGulika, PlanetAvastha, PlanetShadbala, PlanetVargaDipadya, PolarFallback,
        RetrogradeMissingPolicy, SAPTAVARGA_WEIGHTS, SHADVARGA_WEIGHTS, SHODASAVARGA_WEIGHTS,
        Shadbala, ShadbalaOptions, ShashtiamsaScheme, ShodhanaAshtakavarga, ShodhanaChecks,
        ShodhanaOptions, ShodhyaPinda, SolarUpagrahas, SthanaBala, StrengthFactor,
        StrengthFactorKind, StrengthReason, SudarshanaAnchor, SudarshanaChart, SudarshanaDasha,
        SudarshanaDashaChecks, SudarshanaDashaOptions, SudarshanaPeriod, SudarshanaPoint,
        SudarshanaWheel, SunriseDefinition, TemporalUpagrahas, Tithi, TrikonaZeroRule,
        TrimsamsaScheme, Upagraha, UpagrahaOptions, UpagrahaPosition, UpagrahaUnavailable,
        Upagrahas, Vara, Varga, VargaDipadyaBand, VargaDipadyaDignity, VargaDipadyaDignityMode,
        VargaDipadyaOptions, VargaDipadyaPart, VargaDipadyaReport, VargaDipadyaScheme,
        VargaOptions, VargaPosition, VariableYearCalendar, VedicAspectOptions, VedicChart,
        VedicOptions, VedicPoint, VelaMoment, WeekdayBoundary, YOGA_REPORT_SCHEMA_VERSION,
        YearArithmetic, YearLongitudeProvider, Yoga, YogaConnection, YogaConnectionOptions,
        YogaKind, YogaOccurrence, YogaOptions, YogaReport, arudha_longitude_padas,
        arudha_longitude_padas_from_graha_longitudes, arudha_padas, arudha_padas_from_graha_signs,
        ashtakavarga_for_varga, ashtakavarga_for_varga_with_options, avasthas,
        chara_dasha_with_calendar, co_lord_strength, co_lord_strength_with_options,
        deeptadi_avastha, graha_drishti, graha_strength, nakshatra_position, panchanga,
        panchanga_from_longitudes, panchanga_with_options, panchanga_with_vara, rashi_drishti,
        shadbala, solar_upagrahas, sudarshana_chart, sudarshana_dasha,
        sudarshana_dasha_with_calendar, sudarshana_dasha_with_options, temporal_upagrahas,
        upagrahas, varga_dipadya, varga_longitude, varga_position, varga_sign,
        vimshottari_dasha_with_calendar, yogas, yogini_dasha_with_calendar,
    };
    pub use crate::{
        Accuracy, AmbiguityPolicy, Angles, ApparentPosition, Aspect, AspectKind, AspectOptions,
        Ayanamsha, AyanamshaValue, BarycentricState, BirthData, BirthDataBuilder, Body, BodyInfo,
        ChartAngle, ChartOptions, ChartPoint, CivilDateTime, ClassicalPlanet, Decan, DeltaT,
        DeltaTSource, DerivedPosition, DraconicNode, EclipticLatitude, EclipticLongitude,
        Ephemeris, EphemerisPoint, Error, FixedOffset, FoldChoice, GapChoice, GeographicLatitude,
        GeographicLongitude, HeliocentricFrame, HeliocentricPosition, HorizonEvent,
        HorizonEventKind, HorizonOptions, HorizontalPosition, HouseFallback, HouseNumber,
        HouseOptions, HouseSystem, Houses, JulianDate, LilithKind, LotKind,
        MAX_SABIAN_METADATA_CHARS, MAX_SABIAN_SYMBOL_CHARS, MAX_SABIAN_TABLE_BYTES, Moment, Motion,
        NatalChart, NatalChartBuilder, Node, Observer, PointPosition, PointSet, PositionFrame,
        PositionOrigin, Positions, Provenance, ResolutionKind, SABIAN_SYMBOL_COUNT, SabianDegree,
        SabianError, SabianSymbolMetadata, SabianSymbolSource, SabianSymbolTable, SelenaConvention,
        SiderealTime, Sign, Tdb, Term, TermsScheme, TimeError, TimeResolution, TimeScale, TimeZone,
        Tt, TzId, Ut1, Utc, ValidityWindow, Warning, WithWarnings, Zodiac, angles,
        angles_with_ephemeris, apparent_position, ayanamsha_value, decan_at, heliocentric_position,
        heliocentric_positions, horizon_events, horizontal_position, houses, houses_with_ephemeris,
        lilith_position, mean_ayanamsha_value, mean_lilith, node_position, sabian_degree,
        sabian_symbol, selena_position, sidereal_time, term_at, true_lilith, zodiac_offset_degrees,
    };
    pub use crate::{
        ApplyingState, CompositeChart, CompositeOptions, DirectedChart, DirectionAspect,
        DirectionKey, DirectionMode, HouseOverlay, MidpointPolicy, PredictivePosition,
        PrimaryDirection, PrimaryDirectionMethod, PrimaryDirectionOptions, Profection,
        ProfectionAnchor, ProfectionLevel, ProfectionOptions, ProfectionPeriod,
        ProgressedAngleValues, ProgressedAngles, ProgressedChart, ProgressionOptions,
        ProgressionYearLength, ReturnChart, ReturnKind, ReturnOptions, SolarArcOptions, Synastry,
        SynastryAspect, SynastryOptions, TransitAspect, TransitChart, TransitOptions,
        annual_profection, composite_chart, daily_profection, hourly_profection, lunar_return,
        monthly_profection, planetary_return, planetary_return_after, primary_directions,
        profection, secondary_progressions, secondary_progressions_at, sign_lord,
        solar_arc_directions, solar_arc_directions_at, solar_return, solar_return_after, synastry,
        transit_chart,
    };
    pub use crate::{
        Ashtakavarga, AshtakavargaOptions, AshtakavargaPlanet, AshtakavargaReductionOptions,
        CharaDashaOptions, DashaOptions, DashaPeriod, DashaTree, GocharaOptions, GocharaResult,
        VimshottariOptions, YearLength, YoginiOptions, ashtakavarga, ashtakavarga_with_shodhana,
        chara_dasha, gochara, shodhana, shodhana_from_chart, shodhya_pinda, shodhya_pindas,
        vimshottari_dasha, yogini_dasha,
    };
    #[cfg(feature = "octant")]
    pub use crate::{BodyTheory, MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory};
    pub use crate::{
        DEFAULT_ORB_BINOVILE_DEG, DEFAULT_ORB_BIQUINTILE_DEG, DEFAULT_ORB_CONJUNCTION_DEG,
        DEFAULT_ORB_DECILE_DEG, DEFAULT_ORB_NOVILE_DEG, DEFAULT_ORB_OPPOSITION_DEG,
        DEFAULT_ORB_QUINCUNX_DEG, DEFAULT_ORB_QUINDECILE_DEG, DEFAULT_ORB_QUINTILE_DEG,
        DEFAULT_ORB_SEMISEPTILE_DEG, DEFAULT_ORB_SEMISEXTILE_DEG, DEFAULT_ORB_SEMISQUARE_DEG,
        DEFAULT_ORB_SEPTILE_DEG, DEFAULT_ORB_SESQUIQUADRATE_DEG, DEFAULT_ORB_SEXTILE_DEG,
        DEFAULT_ORB_SQUARE_DEG, DEFAULT_ORB_TREDECILE_DEG, DEFAULT_ORB_TRINE_DEG,
        DEFAULT_ORB_TRISEPTILE_DEG, DEFAULT_ORB_VIGINTILE_DEG,
    };
    #[cfg(feature = "jpl")]
    pub use crate::{JplEphemeris, NumericalEphemeris, NumericalSource};
}

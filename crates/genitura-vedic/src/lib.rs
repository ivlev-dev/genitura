//! Ведические слои `genitura` (v0.2-A/v0.2-B/v0.3): накшатры и пады (27 и
//! 28-накшатровая схема с Абхиджит), шодашаварга (16 варг), граха- и
//! раши-дришти, арудха-пады (знаковые и точнодолготные
//! [`ArudhaLongitudePadas`]), упаграхи (включая `FixedSixEighteenLmt`),
//! Сударшана-карта и Сударшана-даша, панчанга ([`mod@panchanga`]), удобное
//! представление [`VedicChart`] над сидерической `NatalChart`, а также
//! прогнозный слой v0.3 — даши ([`mod@dasha`]) с переменной длиной года через
//! [`mod@year`] ([`YearArithmetic`], [`VariableYearCalendar`],
//! [`YearLongitudeProvider`]), гочара ([`mod@gochara`]), Аштакаварга
//! ([`mod@ashtakavarga`], включая варга-Аштакаваргу
//! [`ashtakavarga_for_varga`]) и полная Шадбала/Дрик-бала ([`mod@shadbala`],
//! включая [`IshtaKashtaPhala`], [`CombustionInfo`] и [`BaladiAvastha`]).
//! Шодхана/шодхья-пинда Аштакаварги вынесены в
//! [`mod@ashtakavarga_shodhana`], а движок силы для выбора соуправителей
//! (полная Шадбала планеты против явной вирупа-оценки узла) — в
//! [`mod@strength`]. Деептади-авастхи вынесены в [`mod@avastha`],
//! варга-дипадья (Вимшопака-бала по набору варг) — в
//! [`mod@varga_dipadya`], йоги — в [`mod@yogas`].
//!
//! Астрономия (эфемериды, айанамша, тропический/сидерический зодиак, дома)
//! не дублируется: ведические правила применяются к готовым сидерическим
//! долготам (или сидерической натальной карте). Временные упаграхи берут
//! восход/закат из `genitura_astro::horizon_events` и Лагну на момент внутри
//! части из `genitura_chart::angles`.
//!
//! # Соглашения
//!
//! * Все интервалы полуоткрытые `[start, end)`: точка на границе накшатры,
//!   пады, части варги или знака принадлежит следующей единице.
//! * «Нечётный знак» — мужской/положительный (Овен, Близнецы, Лев, Весы,
//!   Стрелец, Водолей); в нумерации с нуля от Овна это `s % 2 == 0`.
//! * Аспекты считаются по сидерическим **знакам**, а не по орбисам градусов.
//! * Дома — целознаковые (Whole Sign) от сидерической Лагны.
//!
//! # Пример
//!
//! ```
//! use genitura_core::{EclipticLongitude, Sign};
//! use genitura_vedic::{
//!     ArudhaOptions, CoLordPolicy, Graha, Nakshatra, NakshatraLord, SolarUpagrahas,
//!     Upagraha, Varga, arudha_padas_from_graha_signs, nakshatra_position,
//!     solar_upagrahas, varga_sign,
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
//!
//! let solar: SolarUpagrahas = solar_upagrahas(longitude);
//! assert!((solar.dhuma().degrees() - (133.0 + 20.0 / 60.0)).abs() < 1e-9);
//! assert_eq!(solar.get(Upagraha::Upaketu), Some(EclipticLongitude::from_degrees(330.0).unwrap()));
//!
//! let graha_signs = [
//!     (Graha::Sun, Sign::Aries),
//!     (Graha::Moon, Sign::Aries),
//!     (Graha::Mercury, Sign::Pisces),
//!     (Graha::Venus, Sign::Aries),
//!     (Graha::Mars, Sign::Aries),
//!     (Graha::Jupiter, Sign::Aries),
//!     (Graha::Saturn, Sign::Aries),
//!     (Graha::Rahu, Sign::Aries),
//!     (Graha::Ketu, Sign::Aries),
//! ];
//! let options = ArudhaOptions::new().with_co_lord_policy(CoLordPolicy::PrimaryOnly);
//! let arudhas = arudha_padas_from_graha_signs(Sign::Virgo, &graha_signs, &options).unwrap();
//! assert_eq!(arudhas.signs()[0], Sign::Gemini);
//! ```

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-vedic requires the `std` feature; no_std is not supported in v0.1");

pub mod arudha;
pub mod ashtakavarga;
pub mod ashtakavarga_shodhana;
pub mod avastha;
pub mod chart;
pub mod dasha;
pub mod drishti;
pub mod gochara;
pub mod nakshatra;
pub mod panchanga;
pub mod shadbala;
pub mod strength;
pub mod sudarshana;
pub mod sudarshana_dasha;
pub mod upagraha;
pub mod varga;
pub mod varga_dipadya;
pub mod year;
pub mod yogas;

pub use arudha::{
    ArudhaLongitudePadas, ArudhaMode, ArudhaOptions, ArudhaPadas, CoLordPolicy,
    arudha_longitude_padas, arudha_longitude_padas_from_graha_longitudes, arudha_pada_for_sign,
    arudha_padas, arudha_padas_from_graha_signs,
};
pub use ashtakavarga::{
    ASHTAKAVARGA_BAV_TOTALS, ASHTAKAVARGA_LAGNA_CONTRIBUTIONS, ASHTAKAVARGA_SAV_TOTAL,
    ASHTAKAVARGA_SAV_WITH_LAGNA_TOTAL, Ashtakavarga, AshtakavargaChecks, AshtakavargaOptions,
    AshtakavargaPlanet, AshtakavargaTables, AshtakavargaTradition, ashtakavarga,
    ashtakavarga_for_varga, ashtakavarga_for_varga_with_options, ashtakavarga_from_signs,
    ashtakavarga_with_options,
};
pub use ashtakavarga_shodhana::{
    AshtakavargaReductionOptions, SHODHYA_GRAHA_MULTIPLIERS, SHODHYA_RASI_MULTIPLIERS,
    ShodhanaAshtakavarga, ShodhanaChecks, ShodhanaOptions, ShodhyaPinda, TrikonaZeroRule,
    ashtakavarga_with_shodhana, ekadhipati_shodhana_row, graha_signs_from_chart,
    occupied_signs_from_chart, shodhana, shodhana_from_chart, shodhya_pinda, shodhya_pindas,
    trikona_shodhana_row,
};
pub use avastha::{
    AvasthaDignity, AvasthaFriendship, AvasthaOptions, AvasthaPriority, Avasthas, DeeptadiAvastha,
    PlanetAvastha, RetrogradeMissingPolicy, avasthas, deeptadi_avastha,
};
pub use chart::{PointEphemeris, VedicChart, VedicOptions, VedicPoint};
pub use dasha::{
    CharaAntardashaScheme, CharaCoLordRule, CharaDashaOptions, CharaDurationRule, CharaScheme,
    CoLordReason, DashaChecks, DashaLord, DashaOptions, DashaPeriod, DashaSeed, DashaSystem,
    DashaTree, DignityAdjustment, FirstPeriodMode, JULIAN_YEAR_DAYS, SAVANA_YEAR_DAYS,
    SankataLords, SecondCycleRule, SolarYearFrame, SolarYearMode, TROPICAL_YEAR_DAYS,
    VimshottariOptions, VimshottariSeed, YearLength, Yogini, YoginiOptions, YoginiStartRule,
    chara_dasha, chara_dasha_from_signs, chara_dasha_from_signs_with_calendar,
    chara_dasha_with_calendar, vimshottari_dasha, vimshottari_dasha_with_calendar, yogini_dasha,
    yogini_dasha_with_calendar,
};
pub use drishti::{
    Graha, NodeAspectScheme, VedicAspectOptions, graha_drishti, graha_drishti_for_graha,
    graha_drishti_signs, graha_drishti_signs_for_graha, rashi_drishti, rashi_drishti_signs,
};
pub use gochara::{
    GocharaEntry, GocharaOptions, GocharaReference, GocharaResult, NodeGocharaScheme, VedhaCause,
    VedhaReference, ViparitaCause, gochara, gochara_with_ashtakavarga,
};
pub use nakshatra::{
    ABHIJIT_END_DEGREES, ABHIJIT_SPAN_DEGREES, ABHIJIT_START_DEGREES, NAKSHATRA_COUNT,
    NAKSHATRA28_COUNT, Nakshatra, NakshatraLord, NakshatraPosition, NakshatraScheme, abhijit_span,
    nakshatra_position, nakshatra_position_with_scheme,
};
pub use panchanga::{
    Karana, Paksha, Panchanga, PanchangaOptions, Tithi, Yoga, panchanga, panchanga_from_longitudes,
    panchanga_from_longitudes_with_vara, panchanga_with_options, panchanga_with_vara,
};
pub use shadbala::{
    BaladiAvastha, BaladiAvasthaRule, CheshtaBala, CheshtaMotion, CheshtaSource, CombustionInfo,
    CombustionPolicy, DrikAspect, DrikBala, DrikBalaScheme, IshtaKashtaPhala, KalaBala,
    MissingCheshtaPolicy, MoolatrikonaScope, PlanetShadbala, SHADBALA_GRAHAS,
    SHADBALA_REQUIRED_MINIMUM_VIRUPAS, SaptavargajaDignity, SaptavargajaPart, SaptavargajaScheme,
    Shadbala, ShadbalaOptions, SthanaBala, VIRUPAS_PER_RUPA, VarshaMasaDinaHoraBala, YuddhaEvent,
    YuddhaRule, required_minimum_virupas, shadbala,
};
pub use strength::{
    CoLordStrength, GrahaDignity, GrahaStrength, NODE_VIRUPAS_PER_POINT, StrengthFactor,
    StrengthFactorKind, StrengthReason, co_lord_strength, co_lord_strength_with_options,
    graha_strength,
};
pub use sudarshana::{SudarshanaChart, SudarshanaPoint, SudarshanaWheel, sudarshana_chart};
pub use sudarshana_dasha::{
    SUDARSHANA_CYCLE_YEARS, SudarshanaAnchor, SudarshanaDasha, SudarshanaDashaChecks,
    SudarshanaDashaOptions, SudarshanaPeriod, sudarshana_dasha, sudarshana_dasha_from_signs,
    sudarshana_dasha_from_signs_with_calendar, sudarshana_dasha_with_calendar,
    sudarshana_dasha_with_options,
};
pub use upagraha::{
    DayWindow, MandiScheme, PartForGulika, PolarFallback, SolarUpagrahas, SunriseDefinition,
    TemporalUpagrahas, Upagraha, UpagrahaOptions, UpagrahaPosition, UpagrahaUnavailable, Upagrahas,
    Vara, VelaMoment, WeekdayBoundary, solar_upagrahas, temporal_upagrahas, upagrahas,
};
pub use varga::{
    HoraScheme, ShashtiamsaScheme, TrimsamsaScheme, Varga, VargaLongitudeMode, VargaOptions,
    VargaPosition, VargaScheme, varga_longitude, varga_position, varga_position_with_options,
    varga_sign, varga_sign_with_options,
};
pub use varga_dipadya::{
    DASAVARGA_WEIGHTS, PlanetVargaDipadya, SAPTAVARGA_WEIGHTS, SHADVARGA_WEIGHTS,
    SHODASAVARGA_WEIGHTS, VargaDipadyaBand, VargaDipadyaDignity, VargaDipadyaDignityMode,
    VargaDipadyaOptions, VargaDipadyaPart, VargaDipadyaReport, VargaDipadyaScheme, varga_dipadya,
};
pub use year::{VariableYearCalendar, YearArithmetic, YearLongitudeProvider};
pub use yogas::{
    LakshmiScheme, YOGA_REPORT_SCHEMA_VERSION, YogaConnection, YogaConnectionOptions, YogaKind,
    YogaOccurrence, YogaOptions, YogaReport, yogas,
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

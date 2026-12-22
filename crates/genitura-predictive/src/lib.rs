//! Прогнозные западные методы `genitura` (этап v0.3-Western):
//! транзиты, вторичные прогрессии, солнечные дуги, соляры и лунары,
//! профекции, первичные дирекции, синастрия и композитные карты.
//!
//! Крейт не дублирует астрономию, дома и айанамши: он опирается на готовые
//! [`NatalChart`](genitura_chart::NatalChart), `apparent_position(s)`,
//! `node_position`, `lilith_position` (средняя и истинная/оскулирующая
//! Лилит), `angles`, `houses` и `ayanamsha_value`.
//! Все публичные типы имеют приватные поля и геттеры (S-01), проверяют
//! конечность/диапазоны (S-02), детерминированы, реализуют `Send + Sync` и
//! не содержат `unsafe`. Ручной `Debug` прогнозных карт редактирует моменты
//! времени и не раскрывает данные рождения.
//!
//! # Модули
//!
//! * [`transits`] — [`transit_chart`], [`TransitOptions`], [`TransitChart`],
//!   [`TransitAspect`], [`ApplyingState`], [`PredictivePosition`];
//! * [`progressions`] — [`secondary_progressions`],
//!   [`secondary_progressions_at`], [`solar_arc_directions`],
//!   [`solar_arc_directions_at`], [`ProgressionOptions`],
//!   [`ProgressedChart`], [`ProgressedAngles`], [`SolarArcOptions`],
//!   [`DirectedChart`];
//! * [`returns`] — [`solar_return`], [`solar_return_after`],
//!   [`lunar_return`], [`planetary_return`], [`planetary_return_after`],
//!   [`ReturnOptions`], [`ReturnChart`], [`ReturnKind`] и синонимы
//!   [`SolarReturn`], [`LunarReturn`];
//! * [`profections`] — [`profection`], [`annual_profection`],
//!   [`monthly_profection`], [`daily_profection`], [`hourly_profection`],
//!   [`ProfectionOptions`], [`ProfectionAnchor`], [`Profection`],
//!   [`ProfectionPeriod`], [`ProfectionLevel`], [`sign_lord`];
//! * [`mod@primary_directions`] — [`primary_directions()`],
//!   [`PrimaryDirectionOptions`], [`PrimaryDirection`],
//!   [`PrimaryDirectionMethod`], [`DirectionKey`], [`DirectionMode`],
//!   [`DirectionAspect`];
//! * [`mod@synastry`] — [`synastry()`], [`SynastryOptions`], [`Synastry`],
//!   [`SynastryAspect`], [`HouseOverlay`];
//! * [`composite`] — [`composite_chart`], [`CompositeOptions`],
//!   [`CompositeChart`], [`MidpointPolicy`].
//!
//! # Пример
//!
//! ```
//! use genitura_predictive::{
//!     ProgressionOptions, ProgressionYearLength, ProgressedAngles, ReturnOptions,
//!     TransitOptions,
//! };
//!
//! let transit = TransitOptions::default();
//! assert!(transit.get_frame().is_none());
//!
//! let progression = ProgressionOptions::default();
//! assert_eq!(
//!     progression.get_year_length(),
//!     ProgressionYearLength::Tropical
//! );
//! assert_eq!(progression.get_angles(), ProgressedAngles::None);
//!
//! let returns = ReturnOptions::default();
//! assert_eq!(returns.get_tolerance_seconds(), 0.5);
//! ```

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-predictive requires the `std` feature; no_std is not supported in v0.1");

pub mod composite;
pub mod primary_directions;
pub mod profections;
pub mod progressions;
pub mod returns;
pub mod synastry;
pub mod transits;
mod util;

pub use composite::{CompositeChart, CompositeOptions, MidpointPolicy, composite_chart};
pub use primary_directions::{
    DirectionAspect, DirectionKey, DirectionMode, PTOLEMY_DEGREES_PER_YEAR, PrimaryDirection,
    PrimaryDirectionMethod, PrimaryDirectionOptions, primary_directions,
};
pub use profections::{
    Profection, ProfectionAnchor, ProfectionLevel, ProfectionOptions, ProfectionPeriod,
    annual_profection, daily_profection, hourly_profection, monthly_profection, profection,
    sign_lord,
};
pub use progressions::{
    DirectedChart, JULIAN_PROGRESSION_YEAR_DAYS, NAIBOD_DEGREES_PER_YEAR, ProgressedAngleValues,
    ProgressedAngles, ProgressedChart, ProgressionOptions, ProgressionYearLength, SolarArcOptions,
    TROPICAL_PROGRESSION_YEAR_DAYS, secondary_progressions, secondary_progressions_at,
    solar_arc_directions, solar_arc_directions_at,
};
pub use returns::{
    DEFAULT_RETURN_TOLERANCE_SECONDS, LunarReturn, MAX_RETURN_TOLERANCE_SECONDS, ReturnChart,
    ReturnKind, ReturnOptions, SolarReturn, lunar_return, planetary_return, planetary_return_after,
    solar_return, solar_return_after,
};
pub use synastry::{HouseOverlay, Synastry, SynastryAspect, SynastryOptions, synastry};
pub use transits::{ApplyingState, TransitAspect, TransitChart, TransitOptions, transit_chart};
pub use util::PredictivePosition;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn public_types_are_send_sync() {
        assert_send_sync::<TransitOptions>();
        assert_send_sync::<TransitAspect>();
        assert_send_sync::<TransitChart>();
        assert_send_sync::<PredictivePosition>();
        assert_send_sync::<ProgressionOptions>();
        assert_send_sync::<ProgressedChart>();
        assert_send_sync::<ProgressedAngleValues>();
        assert_send_sync::<SolarArcOptions>();
        assert_send_sync::<DirectedChart>();
        assert_send_sync::<ReturnOptions>();
        assert_send_sync::<ReturnChart>();
        assert_send_sync::<ProfectionOptions>();
        assert_send_sync::<Profection>();
        assert_send_sync::<ProfectionPeriod>();
        assert_send_sync::<ProfectionLevel>();
        assert_send_sync::<ProfectionAnchor>();
        assert_send_sync::<SynastryOptions>();
        assert_send_sync::<SynastryAspect>();
        assert_send_sync::<HouseOverlay>();
        assert_send_sync::<Synastry>();
        assert_send_sync::<CompositeOptions>();
        assert_send_sync::<CompositeChart>();
        assert_send_sync::<MidpointPolicy>();
        assert_send_sync::<PrimaryDirectionOptions>();
        assert_send_sync::<PrimaryDirection>();
        assert_send_sync::<PrimaryDirectionMethod>();
        assert_send_sync::<DirectionKey>();
    }
}

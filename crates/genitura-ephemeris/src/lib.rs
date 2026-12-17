//! Контракт сырого эфемеридного слоя `genitura`.
//!
//! Трейт [`Ephemeris`] отдаёт только барицентрическую геометрию в
//! эклиптике J2000 (AU и AU/сутки, шкала TDB). Световое время, аберрация,
//! прецессия/нутация, топоцентрика и звёздное время в контракт движка не
//! входят и применяются в `genitura-astro`.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-ephemeris requires the `std` feature; no_std is not supported in v0.1");

use genitura_core::{Body, Error, InputError, JulianDate, Tdb};

pub use genitura_core::{EphemerisError, EphemerisInfo};

/// Включительное окно валидности тела в шкале TDB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValidityWindow {
    start_tdb: JulianDate<Tdb>,
    end_tdb: JulianDate<Tdb>,
}

impl ValidityWindow {
    /// Создаёт окно, проверяя, что начало не позже конца.
    pub fn new(start_tdb: JulianDate<Tdb>, end_tdb: JulianDate<Tdb>) -> Result<Self, Error> {
        if start_tdb.to_jd() > end_tdb.to_jd() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "validity_window",
                message: "start must not be after end",
            }));
        }
        Ok(Self { start_tdb, end_tdb })
    }

    /// Начало окна (включительно).
    pub fn start_tdb(self) -> JulianDate<Tdb> {
        self.start_tdb
    }

    /// Конец окна (включительно).
    pub fn end_tdb(self) -> JulianDate<Tdb> {
        self.end_tdb
    }

    /// Проверяет, попадает ли момент в окно включительно.
    pub fn contains(self, time: JulianDate<Tdb>) -> bool {
        let time = time.to_jd();
        self.start_tdb.to_jd() <= time && time <= self.end_tdb.to_jd()
    }
}

/// Барицентрическое геометрическое состояние тела.
///
/// Единицы: позиция — AU, скорость — AU/сутки; фрейм — барицентрическая
/// эклиптика J2000; эпоха — TDB. Все компоненты конечны, `-0.0` устранён.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarycentricState {
    position_au: [f64; 3],
    velocity_au_per_day: [f64; 3],
}

impl BarycentricState {
    /// Создаёт состояние, проверяя конечность всех шести компонент.
    pub fn new(position_au: [f64; 3], velocity_au_per_day: [f64; 3]) -> Result<Self, Error> {
        if position_au.iter().any(|component| !component.is_finite()) {
            return Err(Error::Input(InputError::NonFinite {
                field: "barycentric_state.position_au",
            }));
        }
        if velocity_au_per_day
            .iter()
            .any(|component| !component.is_finite())
        {
            return Err(Error::Input(InputError::NonFinite {
                field: "barycentric_state.velocity_au_per_day",
            }));
        }
        Ok(Self {
            position_au: position_au.map(clear_negative_zero),
            velocity_au_per_day: velocity_au_per_day.map(clear_negative_zero),
        })
    }

    /// Позиция в AU.
    pub fn position_au(self) -> [f64; 3] {
        self.position_au
    }

    /// Скорость в AU/сутки.
    pub fn velocity_au_per_day(self) -> [f64; 3] {
        self.velocity_au_per_day
    }
}

fn clear_negative_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Заявленный класс точности движка или калибровки.
///
/// Инвариант: допуски конечны и неотрицательны.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accuracy {
    value: AccuracyValue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum AccuracyValue {
    Calibrated {
        longitude_arcsec: f64,
        latitude_arcsec: f64,
    },
    Unspecified,
}

impl Accuracy {
    /// Точность не заявлена (до калибровки).
    pub const fn unspecified() -> Self {
        Self {
            value: AccuracyValue::Unspecified,
        }
    }

    /// Прокалиброванные допуски по долготе и широте в угловых секундах.
    pub fn calibrated(longitude_arcsec: f64, latitude_arcsec: f64) -> Result<Self, Error> {
        if !longitude_arcsec.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "accuracy.longitude_arcsec",
            }));
        }
        if !latitude_arcsec.is_finite() {
            return Err(Error::Input(InputError::NonFinite {
                field: "accuracy.latitude_arcsec",
            }));
        }
        if longitude_arcsec < 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "accuracy.longitude_arcsec",
            }));
        }
        if latitude_arcsec < 0.0 {
            return Err(Error::Input(InputError::OutOfRange {
                field: "accuracy.latitude_arcsec",
            }));
        }
        Ok(Self {
            value: AccuracyValue::Calibrated {
                longitude_arcsec: clear_negative_zero(longitude_arcsec),
                latitude_arcsec: clear_negative_zero(latitude_arcsec),
            },
        })
    }

    /// Является ли точность незаявленной.
    pub fn is_unspecified(&self) -> bool {
        matches!(self.value, AccuracyValue::Unspecified)
    }

    /// Допуск по долготе в угловых секундах, если точность прокалибрована.
    pub fn longitude_arcsec(&self) -> Option<f64> {
        match self.value {
            AccuracyValue::Calibrated {
                longitude_arcsec, ..
            } => Some(longitude_arcsec),
            AccuracyValue::Unspecified => None,
        }
    }

    /// Допуск по широте в угловых секундах, если точность прокалибрована.
    pub fn latitude_arcsec(&self) -> Option<f64> {
        match self.value {
            AccuracyValue::Calibrated {
                latitude_arcsec, ..
            } => Some(latitude_arcsec),
            AccuracyValue::Unspecified => None,
        }
    }

    /// Пара допусков `(longitude_arcsec, latitude_arcsec)`, если точность прокалибрована.
    pub fn calibrated_arcsec(&self) -> Option<(f64, f64)> {
        match self.value {
            AccuracyValue::Calibrated {
                longitude_arcsec,
                latitude_arcsec,
            } => Some((longitude_arcsec, latitude_arcsec)),
            AccuracyValue::Unspecified => None,
        }
    }
}

impl Default for Accuracy {
    fn default() -> Self {
        Self::unspecified()
    }
}

/// Сведения о поддержке и валидности одного тела.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyInfo {
    body: Body,
    source: &'static str,
    validity: ValidityWindow,
    accuracy: Accuracy,
}

impl BodyInfo {
    /// Создаёт сведения о теле; `source` должен быть непустым.
    pub fn new(
        body: Body,
        source: &'static str,
        validity: ValidityWindow,
        accuracy: Accuracy,
    ) -> Result<Self, Error> {
        if source.is_empty() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "body_info.source",
                message: "must not be empty",
            }));
        }
        Ok(Self {
            body,
            source,
            validity,
            accuracy,
        })
    }

    /// Тело.
    pub fn body(&self) -> Body {
        self.body
    }

    /// Стабильный идентификатор источника, например `"VSOP87E"`.
    pub fn source(&self) -> &'static str {
        self.source
    }

    /// Включительное окно валидности.
    pub fn validity(&self) -> ValidityWindow {
        self.validity
    }

    /// Заявленная точность.
    pub fn accuracy(&self) -> Accuracy {
        self.accuracy
    }
}

/// Открытый трейт сырого эфемеридного движка.
///
/// Контракт включает барицентрическое состояние центра Земли
/// ([`Ephemeris::earth_state`]) и геоцентрическое состояние Луны
/// ([`Ephemeris::moon_geocentric_state`]); [`Body`] не содержит `Earth`, поэтому
/// Земля вынесена в отдельный обязательный метод, а не в `state`.
///
/// Реализация обязана быть `Send + Sync`, не иметь `&mut self`-кэшей в
/// публичном интерфейсе и проверять длины буферов, поддержку тел и диапазон
/// дат до первой записи в `out`. Батчевые методы используют дата-мажорный
/// порядок; ошибки валидации не изменяют `out`. Размер дата-мажорной
/// матрицы `times.len() * bodies.len()` вычисляется через `checked_mul` до
/// записи; при переполнении возвращается ошибка.
pub trait Ephemeris: Send + Sync {
    /// Метаданные движка.
    fn info(&self) -> &EphemerisInfo;

    /// Сведения о теле или `None`, если тело не поддерживается.
    fn body_info(&self, body: Body) -> Option<&BodyInfo>;

    /// Поддерживается ли тело движком.
    fn supports(&self, body: Body) -> bool {
        self.body_info(body).is_some()
    }

    /// Включительное окно валидности тела, если тело поддерживается.
    fn validity(&self, body: Body) -> Option<ValidityWindow> {
        self.body_info(body).map(|info| info.validity())
    }

    /// Барицентрическое геометрическое состояние центра Земли на момент TDB.
    ///
    /// Единицы и система координат те же, что у [`Ephemeris::state`]:
    /// эклиптика J2000, AU и AU/сутки, шкала TDB. Отдельный метод нужен
    /// потому, что [`Body`] не содержит `Earth`; вне окна валидности движок
    /// возвращает [`EphemerisError::OutOfValidity`].
    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError>;

    /// Возвращает состояние тела на момент TDB.
    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError>;

    /// Геоцентрическое геометрическое состояние Луны на момент TDB.
    ///
    /// По умолчанию вычисляется как `state(Body::Moon, time) − earth_state(time)`
    /// (позиция и скорость, эклиптика J2000, AU/AU·сут⁻¹). Движки, хранящие
    /// геоцентрическую Луну напрямую (например, ELP2000-82B), могут
    /// переопределить метод. Для движка без Луны возвращается ошибка
    /// [`EphemerisError::UnsupportedBody`] от [`Ephemeris::state`].
    fn moon_geocentric_state(
        &self,
        time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        let moon = self.state(Body::Moon, time)?;
        let earth = self.earth_state(time)?;
        let moon_position = moon.position_au();
        let earth_position = earth.position_au();
        let moon_velocity = moon.velocity_au_per_day();
        let earth_velocity = earth.velocity_au_per_day();
        let position = [
            moon_position[0] - earth_position[0],
            moon_position[1] - earth_position[1],
            moon_position[2] - earth_position[2],
        ];
        let velocity = [
            moon_velocity[0] - earth_velocity[0],
            moon_velocity[1] - earth_velocity[1],
            moon_velocity[2] - earth_velocity[2],
        ];
        BarycentricState::new(position, velocity).map_err(|_| EphemerisError::InvalidOutput {
            body: Body::Moon,
            engine: self.info().engine().to_owned(),
        })
    }

    /// Записывает состояния одного тела для последовательности дат.
    ///
    /// Требуется `out.len() == times.len()`; `out[i] = state(body, times[i])`.
    fn states_into(
        &self,
        body: Body,
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError>;

    /// Записывает дата-мажорную матрицу состояний для набора тел и дат.
    ///
    /// Требуется `out.len() == times.len() * bodies.len()`;
    /// `out[t * bodies.len() + b] = state(bodies[b], times[t])`.
    fn states_for_bodies_into(
        &self,
        bodies: &[Body],
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError>;
}

#[cfg(test)]
mod tests;

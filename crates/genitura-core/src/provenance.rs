//! Происхождение расчёта: движок эфемерид и версии моделей.

use crate::error::{Error, InputError};

fn require_non_empty(value: &'static str, field: &'static str) -> Result<(), Error> {
    if value.is_empty() {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "must not be empty",
        }));
    }
    Ok(())
}

/// Сведения об эфемеридном движке и его сыром контракте.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EphemerisInfo {
    engine: &'static str,
    model: &'static str,
    revision: Option<&'static str>,
    raw_frame: &'static str,
    raw_time_scale: &'static str,
}

impl EphemerisInfo {
    /// Создаёт сведения о движке; обязательные идентификаторы не должны быть пустыми.
    pub fn new(
        engine: &'static str,
        model: &'static str,
        revision: Option<&'static str>,
        raw_frame: &'static str,
        raw_time_scale: &'static str,
    ) -> Result<Self, Error> {
        require_non_empty(engine, "ephemeris_info.engine")?;
        require_non_empty(model, "ephemeris_info.model")?;
        if let Some(revision) = revision {
            require_non_empty(revision, "ephemeris_info.revision")?;
        }
        require_non_empty(raw_frame, "ephemeris_info.raw_frame")?;
        require_non_empty(raw_time_scale, "ephemeris_info.raw_time_scale")?;
        Ok(Self {
            engine,
            model,
            revision,
            raw_frame,
            raw_time_scale,
        })
    }

    /// Идентификатор движка, например `"octant"`.
    pub fn engine(&self) -> &'static str {
        self.engine
    }

    /// Модель/набор теорий, например `"VSOP87E+ELP2000-82B"`.
    pub fn model(&self) -> &'static str {
        self.model
    }

    /// Ревизия движка или данных, если применимо.
    pub fn revision(&self) -> Option<&'static str> {
        self.revision
    }

    /// Сырой фрейм состояний движка, например `"BarycentricEclipticJ2000"`.
    pub fn raw_frame(&self) -> &'static str {
        self.raw_frame
    }

    /// Шкала времени сырых состояний, например `"TDB"`.
    pub fn raw_time_scale(&self) -> &'static str {
        self.raw_time_scale
    }
}

/// Версии моделей, использованных при расчёте.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelVersions {
    precession: &'static str,
    nutation: &'static str,
    earth_rotation: &'static str,
    aberration: &'static str,
    frame_bias: &'static str,
    delta_t: &'static str,
    tzdb: &'static str,
}

impl ModelVersions {
    /// Создаёт набор версий моделей; идентификаторы не должны быть пустыми.
    pub fn new(
        precession: &'static str,
        nutation: &'static str,
        earth_rotation: &'static str,
        aberration: &'static str,
        frame_bias: &'static str,
        delta_t: &'static str,
        tzdb: &'static str,
    ) -> Result<Self, Error> {
        require_non_empty(precession, "model_versions.precession")?;
        require_non_empty(nutation, "model_versions.nutation")?;
        require_non_empty(earth_rotation, "model_versions.earth_rotation")?;
        require_non_empty(aberration, "model_versions.aberration")?;
        require_non_empty(frame_bias, "model_versions.frame_bias")?;
        require_non_empty(delta_t, "model_versions.delta_t")?;
        require_non_empty(tzdb, "model_versions.tzdb")?;
        Ok(Self {
            precession,
            nutation,
            earth_rotation,
            aberration,
            frame_bias,
            delta_t,
            tzdb,
        })
    }

    /// Модель прецессии.
    pub fn precession(&self) -> &'static str {
        self.precession
    }

    /// Модель нутации.
    pub fn nutation(&self) -> &'static str {
        self.nutation
    }

    /// Модель вращения Земли / звёздного времени.
    pub fn earth_rotation(&self) -> &'static str {
        self.earth_rotation
    }

    /// Модель аберрации.
    pub fn aberration(&self) -> &'static str {
        self.aberration
    }

    /// Модель frame bias.
    pub fn frame_bias(&self) -> &'static str {
        self.frame_bias
    }

    /// Идентификатор набора/модели ΔT.
    pub fn delta_t(&self) -> &'static str {
        self.delta_t
    }

    /// Версия встроенной tzdb.
    pub fn tzdb(&self) -> &'static str {
        self.tzdb
    }
}

/// Происхождение результата расчёта.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    engine: EphemerisInfo,
    models: ModelVersions,
}

impl Provenance {
    /// Создаёт сведения о происхождении.
    pub fn new(engine: EphemerisInfo, models: ModelVersions) -> Self {
        Self { engine, models }
    }

    /// Сведения об эфемеридном движке.
    pub fn engine(&self) -> &EphemerisInfo {
        &self.engine
    }

    /// Версии моделей.
    pub fn models(&self) -> &ModelVersions {
        &self.models
    }
}

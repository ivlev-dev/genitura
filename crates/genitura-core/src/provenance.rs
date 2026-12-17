//! Происхождение расчёта: движок эфемерид и версии моделей.

use crate::error::{Error, InputError};

const MAX_PROVENANCE_FIELD_LEN: usize = 256;

fn require_non_empty(value: &str, field: &'static str) -> Result<(), Error> {
    if value.is_empty() {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "must not be empty",
        }));
    }
    if value.len() > MAX_PROVENANCE_FIELD_LEN {
        return Err(Error::Input(InputError::InvalidValue {
            field,
            message: "must not exceed 256 bytes",
        }));
    }
    Ok(())
}

/// Сведения об эфемеридном движке и его сыром контракте.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EphemerisInfo {
    engine: String,
    model: String,
    revision: Option<String>,
    raw_frame: String,
    raw_time_scale: String,
}

impl EphemerisInfo {
    /// Создаёт сведения о движке; обязательные идентификаторы не должны быть пустыми.
    pub fn new(
        engine: impl Into<String>,
        model: impl Into<String>,
        revision: Option<&str>,
        raw_frame: impl Into<String>,
        raw_time_scale: impl Into<String>,
    ) -> Result<Self, Error> {
        let engine = engine.into();
        let model = model.into();
        let revision = revision.map(str::to_owned);
        let raw_frame = raw_frame.into();
        let raw_time_scale = raw_time_scale.into();
        require_non_empty(&engine, "ephemeris_info.engine")?;
        require_non_empty(&model, "ephemeris_info.model")?;
        if let Some(revision) = &revision {
            require_non_empty(revision, "ephemeris_info.revision")?;
        }
        require_non_empty(&raw_frame, "ephemeris_info.raw_frame")?;
        require_non_empty(&raw_time_scale, "ephemeris_info.raw_time_scale")?;
        Ok(Self {
            engine,
            model,
            revision,
            raw_frame,
            raw_time_scale,
        })
    }

    /// Идентификатор движка, например `"octant"`.
    pub fn engine(&self) -> &str {
        &self.engine
    }

    /// Модель/набор теорий, например `"VSOP87E+ELP2000-82B"`.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Ревизия движка или данных, если применимо.
    pub fn revision(&self) -> Option<&str> {
        self.revision.as_deref()
    }

    /// Сырой фрейм состояний движка, например `"BarycentricEclipticJ2000"`.
    pub fn raw_frame(&self) -> &str {
        &self.raw_frame
    }

    /// Шкала времени сырых состояний, например `"TDB"`.
    pub fn raw_time_scale(&self) -> &str {
        &self.raw_time_scale
    }
}

/// Версии моделей, использованных при расчёте.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelVersions {
    precession: String,
    nutation: String,
    earth_rotation: String,
    aberration: String,
    frame_bias: String,
    delta_t: String,
    tzdb: String,
}

impl ModelVersions {
    /// Создаёт набор версий моделей; идентификаторы не должны быть пустыми.
    pub fn new(
        precession: impl Into<String>,
        nutation: impl Into<String>,
        earth_rotation: impl Into<String>,
        aberration: impl Into<String>,
        frame_bias: impl Into<String>,
        delta_t: impl Into<String>,
        tzdb: impl Into<String>,
    ) -> Result<Self, Error> {
        let precession = precession.into();
        let nutation = nutation.into();
        let earth_rotation = earth_rotation.into();
        let aberration = aberration.into();
        let frame_bias = frame_bias.into();
        let delta_t = delta_t.into();
        let tzdb = tzdb.into();
        require_non_empty(&precession, "model_versions.precession")?;
        require_non_empty(&nutation, "model_versions.nutation")?;
        require_non_empty(&earth_rotation, "model_versions.earth_rotation")?;
        require_non_empty(&aberration, "model_versions.aberration")?;
        require_non_empty(&frame_bias, "model_versions.frame_bias")?;
        require_non_empty(&delta_t, "model_versions.delta_t")?;
        require_non_empty(&tzdb, "model_versions.tzdb")?;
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
    pub fn precession(&self) -> &str {
        &self.precession
    }

    /// Модель нутации.
    pub fn nutation(&self) -> &str {
        &self.nutation
    }

    /// Модель вращения Земли / звёздного времени.
    pub fn earth_rotation(&self) -> &str {
        &self.earth_rotation
    }

    /// Модель аберрации.
    pub fn aberration(&self) -> &str {
        &self.aberration
    }

    /// Модель frame bias.
    pub fn frame_bias(&self) -> &str {
        &self.frame_bias
    }

    /// Идентификатор набора/модели ΔT.
    pub fn delta_t(&self) -> &str {
        &self.delta_t
    }

    /// Версия встроенной tzdb.
    pub fn tzdb(&self) -> &str {
        &self.tzdb
    }
}

/// Происхождение результата расчёта.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ProvenanceRaw", into = "ProvenanceRaw")
)]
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

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EphemerisInfoRaw {
    engine: String,
    model: String,
    revision: crate::serde_helpers::RequiredOption<String>,
    raw_frame: String,
    raw_time_scale: String,
}

#[cfg(feature = "serde")]
impl From<&EphemerisInfo> for EphemerisInfoRaw {
    fn from(info: &EphemerisInfo) -> Self {
        Self {
            engine: info.engine.clone(),
            model: info.model.clone(),
            revision: crate::serde_helpers::RequiredOption(info.revision.clone()),
            raw_frame: info.raw_frame.clone(),
            raw_time_scale: info.raw_time_scale.clone(),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for EphemerisInfo {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        EphemerisInfoRaw::from(self).serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for EphemerisInfo {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = EphemerisInfoRaw::deserialize(deserializer)?;
        EphemerisInfo::try_from(raw).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "serde")]
impl TryFrom<EphemerisInfoRaw> for EphemerisInfo {
    type Error = Error;

    fn try_from(raw: EphemerisInfoRaw) -> Result<Self, Self::Error> {
        EphemerisInfo::new(
            raw.engine,
            raw.model,
            raw.revision.0.as_deref(),
            raw.raw_frame,
            raw.raw_time_scale,
        )
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelVersionsRaw {
    precession: String,
    nutation: String,
    earth_rotation: String,
    aberration: String,
    frame_bias: String,
    delta_t: String,
    tzdb: String,
}

#[cfg(feature = "serde")]
impl From<&ModelVersions> for ModelVersionsRaw {
    fn from(models: &ModelVersions) -> Self {
        Self {
            precession: models.precession.clone(),
            nutation: models.nutation.clone(),
            earth_rotation: models.earth_rotation.clone(),
            aberration: models.aberration.clone(),
            frame_bias: models.frame_bias.clone(),
            delta_t: models.delta_t.clone(),
            tzdb: models.tzdb.clone(),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ModelVersions {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ModelVersionsRaw::from(self).serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ModelVersions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = ModelVersionsRaw::deserialize(deserializer)?;
        ModelVersions::try_from(raw).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ModelVersionsRaw> for ModelVersions {
    type Error = Error;

    fn try_from(raw: ModelVersionsRaw) -> Result<Self, Self::Error> {
        ModelVersions::new(
            raw.precession,
            raw.nutation,
            raw.earth_rotation,
            raw.aberration,
            raw.frame_bias,
            raw.delta_t,
            raw.tzdb,
        )
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProvenanceRaw {
    engine: EphemerisInfo,
    models: ModelVersions,
}

#[cfg(feature = "serde")]
impl From<Provenance> for ProvenanceRaw {
    fn from(provenance: Provenance) -> Self {
        Self {
            engine: provenance.engine,
            models: provenance.models,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ProvenanceRaw> for Provenance {
    type Error = Error;

    fn try_from(raw: ProvenanceRaw) -> Result<Self, Self::Error> {
        Ok(Provenance::new(raw.engine, raw.models))
    }
}

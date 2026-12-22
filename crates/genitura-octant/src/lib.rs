//! Адаптер эфемеридного движка Octant к контракту [`Ephemeris`].
//!
//! Адаптер открывает контейнеры только из явно переданного каталога:
//! `vsop87e.octant` (Солнце, Земля, планеты при теории VSOP87) и один из
//! лунных контейнеров (`elpmpp02-llr.octant` по умолчанию,
//! `elpmpp02-de405.octant` или `elp82b.octant`); в зависимости от
//! [`OctantConfig`] дополнительно загружаются только нужные планетарные
//! контейнеры `vsop2010.octant`, `vsop2013.octant`, `top2010.octant`,
//! `top2013.octant`. Сырой контракт — барицентрическая геометрия в
//! эклиптике J2000, AU и AU/сутки, шкала TDB. Типы Octant не входят в
//! публичный API адаптера.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-octant requires the `std` feature; no_std is not supported in v0.1");

use std::path::Path;

use genitura_core::{
    Body, DataError as CoreDataError, EphemerisError, EphemerisInfo, Error, InputError, JulianDate,
    Tdb,
};
use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
use octant::elp2000::{Elp82b as Elp82bDataset, File as Elp2000File};
use octant::elpmpp02::{
    Elpmpp02 as Elpmpp02Dataset, File as Elpmpp02File, Variant as Elpmpp02Variant,
};
use octant::planetary::{
    Body as PlanetaryBody, File as PlanetaryFile, Planetary as PlanetaryDataset,
    Theory as PlanetaryTheory,
};
use octant::vsop87::e::{Body as VsopBody, Dataset as VsopDataset, File as VsopFile};
use octant::{Cartesian, State};

const ENGINE: &str = "octant";
const RAW_FRAME: &str = "BarycentricEclipticJ2000";
const RAW_TIME_SCALE: &str = "TDB";
const MODEL_DEFAULT: &str =
    "VSOP87E+ELP/MPP02(LLR) + VSOP2013 (Mercury..Mars) + TOP2013 (Jupiter..Pluto)";
const MODEL_CONFIGURED: &str = "VSOP87E+configured Moon/planetary theories";

const FILE_VSOP87E: &str = "vsop87e.octant";
const FILE_ELP82B: &str = "elp82b.octant";
const FILE_ELPMPP02_LLR: &str = "elpmpp02-llr.octant";
const FILE_ELPMPP02_DE405: &str = "elpmpp02-de405.octant";
const FILE_VSOP2010: &str = "vsop2010.octant";
const FILE_VSOP2013: &str = "vsop2013.octant";
const FILE_TOP2010: &str = "top2010.octant";
const FILE_TOP2013: &str = "top2013.octant";

const SOURCE_VSOP87E: &str = "VSOP87E";
const SOURCE_ELP82B: &str = "ELP2000-82B";
const SOURCE_ELPMPP02_LLR: &str = "ELP/MPP02 (LLR)";
const SOURCE_ELPMPP02_DE405: &str = "ELP/MPP02 (DE405)";
const SOURCE_VSOP2010: &str = "VSOP2010";
const SOURCE_VSOP2013: &str = "VSOP2013";
const SOURCE_TOP2010: &str = "TOP2010";
const SOURCE_TOP2013: &str = "TOP2013";

const SLOT_SUN: usize = 0;
const SLOT_MOON: usize = 1;
const SLOT_MERCURY: usize = 2;
const SLOT_VENUS: usize = 3;
const SLOT_MARS: usize = 4;
const SLOT_JUPITER: usize = 5;
const SLOT_SATURN: usize = 6;
const SLOT_URANUS: usize = 7;
const SLOT_NEPTUNE: usize = 8;
const SLOT_PLUTO: usize = 9;
const BODY_SLOT_COUNT: usize = 10;

const VSOP_BODIES: [(Body, VsopBody); 8] = [
    (Body::Sun, VsopBody::Sun),
    (Body::Mercury, VsopBody::Mercury),
    (Body::Venus, VsopBody::Venus),
    (Body::Mars, VsopBody::Mars),
    (Body::Jupiter, VsopBody::Jupiter),
    (Body::Saturn, VsopBody::Saturn),
    (Body::Uranus, VsopBody::Uranus),
    (Body::Neptune, VsopBody::Neptune),
];

const PLANET_BODIES: [(Body, PlanetaryBody); 8] = [
    (Body::Mercury, PlanetaryBody::Mercury),
    (Body::Venus, PlanetaryBody::Venus),
    (Body::Mars, PlanetaryBody::Mars),
    (Body::Jupiter, PlanetaryBody::Jupiter),
    (Body::Saturn, PlanetaryBody::Saturn),
    (Body::Uranus, PlanetaryBody::Uranus),
    (Body::Neptune, PlanetaryBody::Neptune),
    (Body::Pluto, PlanetaryBody::Pluto),
];

/// Теория расчёта положения планеты.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanetTheory {
    /// VSOP87E (`vsop87e.octant`) — барицентрические состояния.
    Vsop87,
    /// VSOP2010 (`vsop2010.octant`) — гелиоцентрические состояния.
    Vsop2010,
    /// VSOP2013 (`vsop2013.octant`) — гелиоцентрические состояния.
    Vsop2013,
    /// TOP2013 (`top2013.octant`) — гелиоцентрические состояния для
    /// Юпитера, Сатурна, Урана, Нептуна и Плутона.
    Top2013,
    /// TOP2010 (`top2010.octant`) — гелиоцентрические состояния для
    /// Юпитера, Сатурна, Урана, Нептуна и Плутона.
    Top2010,
}

/// Лунная теория, используемая для расчёта Луны.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MoonTheory {
    /// ELP/MPP02 с калибровкой LLR (`elpmpp02-llr.octant`).
    #[default]
    ElpMpp02Llr,
    /// ELP/MPP02 с калибровкой DE405 (`elpmpp02-de405.octant`).
    ElpMpp02De405,
    /// ELP2000-82B (`elp82b.octant`).
    Elp2000,
}

/// Конфигурация выбора теорий для планет и Луны.
///
/// По умолчанию Mercury, Venus и Mars используют [`PlanetTheory::Vsop2013`],
/// Jupiter, Saturn, Uranus, Neptune и Pluto — [`PlanetTheory::Top2013`],
/// Луна — [`MoonTheory::ElpMpp02Llr`]. Sun не конфигурируется.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OctantConfig {
    mercury: Option<PlanetTheory>,
    venus: Option<PlanetTheory>,
    mars: Option<PlanetTheory>,
    jupiter: Option<PlanetTheory>,
    saturn: Option<PlanetTheory>,
    uranus: Option<PlanetTheory>,
    neptune: Option<PlanetTheory>,
    pluto: Option<PlanetTheory>,
    moon: MoonTheory,
}

impl Default for OctantConfig {
    fn default() -> Self {
        Self {
            mercury: Some(PlanetTheory::Vsop2013),
            venus: Some(PlanetTheory::Vsop2013),
            mars: Some(PlanetTheory::Vsop2013),
            jupiter: Some(PlanetTheory::Top2013),
            saturn: Some(PlanetTheory::Top2013),
            uranus: Some(PlanetTheory::Top2013),
            neptune: Some(PlanetTheory::Top2013),
            pluto: Some(PlanetTheory::Top2013),
            moon: MoonTheory::ElpMpp02Llr,
        }
    }
}

impl OctantConfig {
    /// Конфигурация по умолчанию.
    pub fn new() -> Self {
        Self::default()
    }

    /// Возвращает копию конфигурации с выбранной теорией для `body`.
    pub fn with_theory(self, body: Body, theory: PlanetTheory) -> Result<Self, Error> {
        let mut config = self;
        config.set_theory(body, theory)?;
        Ok(config)
    }

    /// Возвращает копию конфигурации с выбранной лунной теорией.
    pub fn with_moon_theory(mut self, theory: MoonTheory) -> Self {
        self.moon = theory;
        self
    }

    /// Устанавливает лунную теорию.
    pub fn set_moon_theory(&mut self, theory: MoonTheory) {
        self.moon = theory;
    }

    /// Лунная теория, выбранная в конфигурации.
    pub fn moon_theory(&self) -> MoonTheory {
        self.moon
    }

    /// Устанавливает теорию для `body`, проверяя допустимость пары.
    ///
    /// Для ранее исключённой через [`OctantConfig::without_body`] планеты
    /// теория снова включается.
    pub fn set_theory(&mut self, body: Body, theory: PlanetTheory) -> Result<(), Error> {
        validate_theory(body, theory)?;
        let slot = self.configurable_slot_mut(body)?;
        *slot = Some(theory);
        Ok(())
    }

    /// Возвращает копию конфигурации без `body` (планета исключена).
    pub fn without_body(self, body: Body) -> Result<Self, Error> {
        let mut config = self;
        config.set_without_body(body)?;
        Ok(config)
    }

    /// Исключает `body` из конфигурации: теория не выбирается, контейнер для
    /// тела не требуется, движок не поддерживает тело.
    pub fn set_without_body(&mut self, body: Body) -> Result<(), Error> {
        let slot = self.configurable_slot_mut(body)?;
        *slot = None;
        Ok(())
    }

    /// Теория, выбранная для `body`; `None` для Sun/Moon, исключённых и
    /// неизвестных тел.
    pub fn theory(&self, body: Body) -> Option<PlanetTheory> {
        match body {
            Body::Mercury => self.mercury,
            Body::Venus => self.venus,
            Body::Mars => self.mars,
            Body::Jupiter => self.jupiter,
            Body::Saturn => self.saturn,
            Body::Uranus => self.uranus,
            Body::Neptune => self.neptune,
            Body::Pluto => self.pluto,
            _ => None,
        }
    }

    fn configurable_slot_mut(&mut self, body: Body) -> Result<&mut Option<PlanetTheory>, Error> {
        match body {
            Body::Mercury => Ok(&mut self.mercury),
            Body::Venus => Ok(&mut self.venus),
            Body::Mars => Ok(&mut self.mars),
            Body::Jupiter => Ok(&mut self.jupiter),
            Body::Saturn => Ok(&mut self.saturn),
            Body::Uranus => Ok(&mut self.uranus),
            Body::Neptune => Ok(&mut self.neptune),
            Body::Pluto => Ok(&mut self.pluto),
            Body::Sun | Body::Moon => Err(theory_error("Sun and Moon are not configurable")),
            _ => Err(theory_error("unsupported body")),
        }
    }
}

enum MoonFile {
    Elp2000(Elp2000File),
    Elpmpp02(Elpmpp02File),
}

impl MoonFile {
    fn open(root: &octant::DataRoot, theory: MoonTheory) -> Result<Self, Error> {
        match theory {
            MoonTheory::Elp2000 => Elp2000File::open(root)
                .map(Self::Elp2000)
                .map_err(|error| map_load_error(FILE_ELP82B, error)),
            MoonTheory::ElpMpp02Llr => Elpmpp02File::open_variant(root, Elpmpp02Variant::Llr)
                .map(Self::Elpmpp02)
                .map_err(|error| map_load_error(FILE_ELPMPP02_LLR, error)),
            MoonTheory::ElpMpp02De405 => Elpmpp02File::open_variant(root, Elpmpp02Variant::De405)
                .map(Self::Elpmpp02)
                .map_err(|error| map_load_error(FILE_ELPMPP02_DE405, error)),
        }
    }

    fn dataset(&self) -> Result<MoonDataset<'_>, octant::DataError> {
        match self {
            Self::Elp2000(file) => file.dataset().map(MoonDataset::Elp2000),
            Self::Elpmpp02(file) => file.dataset().map(MoonDataset::Elpmpp02),
        }
    }
}

fn moon_file_name(theory: MoonTheory) -> &'static str {
    match theory {
        MoonTheory::ElpMpp02Llr => FILE_ELPMPP02_LLR,
        MoonTheory::ElpMpp02De405 => FILE_ELPMPP02_DE405,
        MoonTheory::Elp2000 => FILE_ELP82B,
    }
}

fn moon_source(theory: MoonTheory) -> &'static str {
    match theory {
        MoonTheory::ElpMpp02Llr => SOURCE_ELPMPP02_LLR,
        MoonTheory::ElpMpp02De405 => SOURCE_ELPMPP02_DE405,
        MoonTheory::Elp2000 => SOURCE_ELP82B,
    }
}

// Оба заимствованных представления живут только на время вызова оценки;
// бокс добавлял бы аллокацию на каждый `state()`, поэтому допускаем
// разницу размеров enum на стеке.
#[allow(clippy::large_enum_variant)]
enum MoonDataset<'a> {
    Elp2000(Elp82bDataset<'a>),
    Elpmpp02(Elpmpp02Dataset<'a>),
}

impl MoonDataset<'_> {
    fn validity(&self) -> Option<(f64, f64)> {
        match self {
            Self::Elp2000(dataset) => dataset.validity(),
            Self::Elpmpp02(dataset) => dataset.validity(),
        }
    }
}

struct LoadedDatasets<'a> {
    vsop: VsopDataset<'a>,
    moon: Option<MoonDataset<'a>>,
    vsop2010: Option<PlanetaryDataset<'a>>,
    vsop2013: Option<PlanetaryDataset<'a>>,
    top2010: Option<PlanetaryDataset<'a>>,
    top2013: Option<PlanetaryDataset<'a>>,
}

impl LoadedDatasets<'_> {
    fn planetary(&self, theory: PlanetTheory) -> Option<&PlanetaryDataset<'_>> {
        match theory {
            PlanetTheory::Vsop2010 => self.vsop2010.as_ref(),
            PlanetTheory::Vsop2013 => self.vsop2013.as_ref(),
            PlanetTheory::Top2013 => self.top2013.as_ref(),
            PlanetTheory::Top2010 => self.top2010.as_ref(),
            PlanetTheory::Vsop87 => None,
        }
    }
}

/// Адаптер Octant, реализующий контракт [`Ephemeris`].
///
/// Хранит только открытые файлы контейнеров и метаданные; набор данных
/// Octant строится один раз на верхнеуровневый вызов. Не реализует `Debug`
/// и не сериализуется, чтобы не раскрывать путь к каталогу данных.
pub struct OctantEphemeris {
    info: EphemerisInfo,
    body_infos: Vec<Option<BodyInfo>>,
    config: OctantConfig,
    earth_window: ValidityWindow,
    vsop87e_file: VsopFile,
    moon_file: MoonFile,
    vsop2010_file: Option<PlanetaryFile>,
    vsop2013_file: Option<PlanetaryFile>,
    top2010_file: Option<PlanetaryFile>,
    top2013_file: Option<PlanetaryFile>,
}

impl OctantEphemeris {
    /// Открывает адаптер с [`OctantConfig::default`].
    ///
    /// Для конфигурации по умолчанию нужны `vsop87e.octant`,
    /// `elpmpp02-llr.octant`, `vsop2013.octant` и `top2013.octant`.
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_with_config(data_dir, &OctantConfig::default())
    }

    /// Открывает адаптер с явной конфигурацией теорий планет и Луны.
    ///
    /// Загружаются только контейнеры, необходимые выбранной конфигурации:
    /// всегда `vsop87e.octant` и один лунный контейнер (выбранный
    /// [`MoonTheory`]), затем (в порядке `vsop2010.octant`,
    /// `vsop2013.octant`, `top2010.octant`, `top2013.octant`) только
    /// используемые планетарные контейнеры. Планеты, исключённые через
    /// [`OctantConfig::without_body`], контейнеров не требуют.
    pub fn open_with_config(
        data_dir: impl AsRef<Path>,
        config: &OctantConfig,
    ) -> Result<Self, Error> {
        Self::open_internal(data_dir.as_ref(), config.clone())
    }

    fn open_internal(data_dir: &Path, config: OctantConfig) -> Result<Self, Error> {
        let root =
            octant::DataRoot::new(data_dir).map_err(|error| map_load_error(FILE_VSOP87E, error))?;
        let vsop87e_file =
            VsopFile::open(&root).map_err(|error| map_load_error(FILE_VSOP87E, error))?;
        let moon_file = MoonFile::open(&root, config.moon)?;
        let moon_file_name = moon_file_name(config.moon);

        let mut need_vsop2010 = false;
        let mut need_vsop2013 = false;
        let mut need_top2010 = false;
        let mut need_top2013 = false;
        for &(body, _) in &PLANET_BODIES {
            match config.theory(body) {
                Some(PlanetTheory::Vsop2010) => need_vsop2010 = true,
                Some(PlanetTheory::Vsop2013) => need_vsop2013 = true,
                Some(PlanetTheory::Top2010) => need_top2010 = true,
                Some(PlanetTheory::Top2013) => need_top2013 = true,
                Some(PlanetTheory::Vsop87) | None => {}
            }
        }

        // Порядок загрузки планетарных контейнеров:
        // vsop2010, vsop2013, top2010, top2013.
        let vsop2010_file = if need_vsop2010 {
            Some(
                PlanetaryFile::open(&root, PlanetaryTheory::Vsop2010)
                    .map_err(|error| map_load_error(FILE_VSOP2010, error))?,
            )
        } else {
            None
        };
        let vsop2013_file = if need_vsop2013 {
            Some(
                PlanetaryFile::open(&root, PlanetaryTheory::Vsop2013)
                    .map_err(|error| map_load_error(FILE_VSOP2013, error))?,
            )
        } else {
            None
        };
        let top2010_file = if need_top2010 {
            Some(
                PlanetaryFile::open(&root, PlanetaryTheory::Top2010)
                    .map_err(|error| map_load_error(FILE_TOP2010, error))?,
            )
        } else {
            None
        };
        let top2013_file = if need_top2013 {
            Some(
                PlanetaryFile::open(&root, PlanetaryTheory::Top2013)
                    .map_err(|error| map_load_error(FILE_TOP2013, error))?,
            )
        } else {
            None
        };

        let mut body_infos: Vec<Option<BodyInfo>> = (0..BODY_SLOT_COUNT).map(|_| None).collect();

        let (sun_window, earth_window) = {
            let dataset = vsop87e_file
                .dataset()
                .map_err(|error| map_container_error(FILE_VSOP87E, error))?;
            let sun_window =
                container_window(dataset.container(), VsopBody::Sun.body_id(), FILE_VSOP87E)?;
            let earth_window =
                container_window(dataset.container(), VsopBody::Earth.body_id(), FILE_VSOP87E)?;
            insert_body_info(&mut body_infos, Body::Sun, SOURCE_VSOP87E, sun_window)?;
            for &(body, octant_body) in &VSOP_BODIES {
                if config.theory(body) == Some(PlanetTheory::Vsop87) {
                    let window =
                        container_window(dataset.container(), octant_body.body_id(), FILE_VSOP87E)?;
                    insert_body_info(&mut body_infos, body, SOURCE_VSOP87E, window)?;
                }
            }
            (sun_window, earth_window)
        };

        {
            let dataset = moon_file
                .dataset()
                .map_err(|error| map_container_error(moon_file_name, error))?;
            let Some((start, end)) = dataset.validity() else {
                return Err(invalid_data(moon_file_name, "missing validity window"));
            };
            let lunar_window = parse_window(moon_file_name, start, end)?;
            let window = intersect_windows(moon_file_name, lunar_window, earth_window)?;
            insert_body_info(
                &mut body_infos,
                Body::Moon,
                moon_source(config.moon),
                window,
            )?;
        }

        insert_planetary_body_infos(
            &mut body_infos,
            &config,
            vsop2010_file.as_ref(),
            PlanetTheory::Vsop2010,
            sun_window,
        )?;
        insert_planetary_body_infos(
            &mut body_infos,
            &config,
            vsop2013_file.as_ref(),
            PlanetTheory::Vsop2013,
            sun_window,
        )?;
        insert_planetary_body_infos(
            &mut body_infos,
            &config,
            top2010_file.as_ref(),
            PlanetTheory::Top2010,
            sun_window,
        )?;
        insert_planetary_body_infos(
            &mut body_infos,
            &config,
            top2013_file.as_ref(),
            PlanetTheory::Top2013,
            sun_window,
        )?;

        let model = if config == OctantConfig::default() {
            MODEL_DEFAULT
        } else {
            MODEL_CONFIGURED
        };
        let info = EphemerisInfo::new(ENGINE, model, None, RAW_FRAME, RAW_TIME_SCALE)?;

        Ok(Self {
            info,
            body_infos,
            config,
            earth_window,
            vsop87e_file,
            moon_file,
            vsop2010_file,
            vsop2013_file,
            top2010_file,
            top2013_file,
        })
    }

    /// Барицентрическое состояние Земли (VSOP87E) на момент TDB.
    ///
    /// Использует окно валидности Земли из VSOP87E; вне окна возвращает
    /// [`EphemerisError::OutOfValidity`] (`body = Body::Moon`, так как
    /// отдельного варианта `Body::Earth` в контракте нет).
    pub fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let body = Body::Moon;
        validate_time(self.earth_window, body, time)?;
        let oct_time = to_octant_time(time)?;
        let dataset = self.vsop87e_file.dataset().map_err(|_| dataset_error())?;
        let state = dataset
            .state(VsopBody::Earth, oct_time)
            .map_err(|error| map_vsop_eval_error(body, self.earth_window, time, error))?;
        to_barycentric(body, state.position_array(), state.velocity_array())
    }

    fn body_info_for(&self, body: Body) -> Option<&BodyInfo> {
        let slot = body_slot(body)?;
        self.body_infos.get(slot)?.as_ref()
    }

    fn require_body_info(&self, body: Body) -> Result<&BodyInfo, EphemerisError> {
        self.body_info_for(body)
            .ok_or(EphemerisError::UnsupportedBody {
                body,
                engine: ENGINE.to_owned(),
            })
    }

    fn load_datasets(&self, bodies: &[Body]) -> Result<LoadedDatasets<'_>, EphemerisError> {
        let mut needs_moon = false;
        let mut needs_vsop2010 = false;
        let mut needs_vsop2013 = false;
        let mut needs_top2010 = false;
        let mut needs_top2013 = false;
        for &body in bodies {
            if body == Body::Moon {
                needs_moon = true;
                continue;
            }
            match self.config.theory(body) {
                Some(PlanetTheory::Vsop2010) => needs_vsop2010 = true,
                Some(PlanetTheory::Vsop2013) => needs_vsop2013 = true,
                Some(PlanetTheory::Top2010) => needs_top2010 = true,
                Some(PlanetTheory::Top2013) => needs_top2013 = true,
                Some(PlanetTheory::Vsop87) | None => {}
            }
        }

        let vsop = self.vsop87e_file.dataset().map_err(|_| dataset_error())?;
        let moon = if needs_moon {
            Some(self.moon_file.dataset().map_err(|_| dataset_error())?)
        } else {
            None
        };
        let vsop2010 = if needs_vsop2010 {
            Some(
                self.vsop2010_file
                    .as_ref()
                    .ok_or_else(dataset_error)?
                    .dataset()
                    .map_err(|_| dataset_error())?,
            )
        } else {
            None
        };
        let vsop2013 = if needs_vsop2013 {
            Some(
                self.vsop2013_file
                    .as_ref()
                    .ok_or_else(dataset_error)?
                    .dataset()
                    .map_err(|_| dataset_error())?,
            )
        } else {
            None
        };
        let top2010 = if needs_top2010 {
            Some(
                self.top2010_file
                    .as_ref()
                    .ok_or_else(dataset_error)?
                    .dataset()
                    .map_err(|_| dataset_error())?,
            )
        } else {
            None
        };
        let top2013 = if needs_top2013 {
            Some(
                self.top2013_file
                    .as_ref()
                    .ok_or_else(dataset_error)?
                    .dataset()
                    .map_err(|_| dataset_error())?,
            )
        } else {
            None
        };

        Ok(LoadedDatasets {
            vsop,
            moon,
            vsop2010,
            vsop2013,
            top2010,
            top2013,
        })
    }
}

impl Ephemeris for OctantEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.body_info_for(body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        OctantEphemeris::earth_state(self, time)
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let info = self.require_body_info(body)?;
        let window = info.validity();
        validate_time(window, body, time)?;
        let datasets = self.load_datasets(&[body])?;
        let (position, velocity) = eval_single(&datasets, &self.config, body, window, time)?;
        to_barycentric(body, position, velocity)
    }

    fn moon_geocentric_state(
        &self,
        time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        let info = self.require_body_info(Body::Moon)?;
        let window = info.validity();
        validate_time(window, Body::Moon, time)?;
        let datasets = self.load_datasets(&[Body::Moon])?;
        let Some(moon_dataset) = datasets.moon.as_ref() else {
            return Err(EphemerisError::UnsupportedBody {
                body: Body::Moon,
                engine: ENGINE.to_owned(),
            });
        };
        let oct_time = to_octant_time(time)?;
        let (position, velocity) =
            eval_moon_cartesian(moon_dataset, oct_time, Body::Moon, window, time)?;
        to_barycentric(
            Body::Moon,
            [
                position[0] / octant::AU_KM,
                position[1] / octant::AU_KM,
                position[2] / octant::AU_KM,
            ],
            [
                velocity[0] / octant::AU_KM,
                velocity[1] / octant::AU_KM,
                velocity[2] / octant::AU_KM,
            ],
        )
    }

    fn states_into(
        &self,
        body: Body,
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        if out.len() != times.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: times.len(),
                found: out.len(),
            });
        }
        let info = self.require_body_info(body)?;
        let window = info.validity();
        for &time in times {
            validate_time(window, body, time)?;
        }
        if times.is_empty() {
            return Ok(());
        }
        let datasets = self.load_datasets(&[body])?;
        let oct_times = to_octant_time_batch(times)?;
        let mut computed = Vec::with_capacity(times.len());
        eval_states_into(
            &datasets,
            &self.config,
            body,
            window,
            times,
            &oct_times,
            &mut computed,
        )?;
        for (slot, value) in out.iter_mut().zip(computed.iter()) {
            *slot = *value;
        }
        Ok(())
    }

    fn states_for_bodies_into(
        &self,
        bodies: &[Body],
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        let expected = match times.len().checked_mul(bodies.len()) {
            Some(expected) => expected,
            None => {
                return Err(EphemerisError::LengthMismatch {
                    expected: usize::MAX,
                    found: out.len(),
                });
            }
        };
        if out.len() != expected {
            return Err(EphemerisError::LengthMismatch {
                expected,
                found: out.len(),
            });
        }
        if expected == 0 {
            return Ok(());
        }

        let mut windows = Vec::with_capacity(bodies.len());
        for &body in bodies {
            let info = self.require_body_info(body)?;
            windows.push((body, info.validity()));
        }
        for &(body, window) in &windows {
            for &time in times {
                validate_time(window, body, time)?;
            }
        }

        let datasets = self.load_datasets(bodies)?;
        let oct_times = to_octant_time_batch(times)?;
        let mut columns: Vec<(Body, Vec<BarycentricState>)> = Vec::new();
        let mut body_columns: Vec<usize> = Vec::with_capacity(bodies.len());
        for &(body, window) in &windows {
            let column_index = match columns.iter().position(|(existing, _)| *existing == body) {
                Some(index) => index,
                None => {
                    let mut column = Vec::with_capacity(times.len());
                    eval_states_into(
                        &datasets,
                        &self.config,
                        body,
                        window,
                        times,
                        &oct_times,
                        &mut column,
                    )?;
                    let index = columns.len();
                    columns.push((body, column));
                    index
                }
            };
            body_columns.push(column_index);
        }

        let width = bodies.len();
        for (time_index, _) in times.iter().enumerate() {
            for (body_index, &column_index) in body_columns.iter().enumerate() {
                let Some((_, column)) = columns.get(column_index) else {
                    return Err(backend("ephemeris internal column error"));
                };
                let Some(value) = column.get(time_index) else {
                    return Err(backend("ephemeris internal row error"));
                };
                let Some(offset) = time_index
                    .checked_mul(width)
                    .and_then(|base| base.checked_add(body_index))
                else {
                    return Err(backend("ephemeris internal offset error"));
                };
                let Some(slot) = out.get_mut(offset) else {
                    return Err(backend("ephemeris internal output error"));
                };
                *slot = *value;
            }
        }
        Ok(())
    }
}

fn validate_theory(body: Body, theory: PlanetTheory) -> Result<(), Error> {
    match body {
        Body::Mercury | Body::Venus | Body::Mars => {
            if matches!(theory, PlanetTheory::Top2013 | PlanetTheory::Top2010) {
                Err(theory_error(
                    "TOP2013/TOP2010 are unavailable for Mercury, Venus and Mars",
                ))
            } else {
                Ok(())
            }
        }
        Body::Jupiter | Body::Saturn | Body::Uranus | Body::Neptune => Ok(()),
        Body::Pluto => {
            if theory == PlanetTheory::Vsop87 {
                Err(theory_error("VSOP87 does not provide Pluto"))
            } else {
                Ok(())
            }
        }
        Body::Sun | Body::Moon => Err(theory_error("Sun and Moon are not configurable")),
        _ => Err(theory_error("unsupported body")),
    }
}

fn theory_error(message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue {
        field: "octant.theory",
        message,
    })
}

fn planetary_theory(theory: PlanetTheory) -> Option<PlanetaryTheory> {
    match theory {
        PlanetTheory::Vsop87 => None,
        PlanetTheory::Vsop2010 => Some(PlanetaryTheory::Vsop2010),
        PlanetTheory::Vsop2013 => Some(PlanetaryTheory::Vsop2013),
        PlanetTheory::Top2013 => Some(PlanetaryTheory::Top2013),
        PlanetTheory::Top2010 => Some(PlanetaryTheory::Top2010),
    }
}

fn theory_file_name(theory: PlanetTheory) -> Option<&'static str> {
    match theory {
        PlanetTheory::Vsop87 => None,
        PlanetTheory::Vsop2010 => Some(FILE_VSOP2010),
        PlanetTheory::Vsop2013 => Some(FILE_VSOP2013),
        PlanetTheory::Top2010 => Some(FILE_TOP2010),
        PlanetTheory::Top2013 => Some(FILE_TOP2013),
    }
}

fn theory_source(theory: PlanetTheory) -> &'static str {
    match theory {
        PlanetTheory::Vsop87 => SOURCE_VSOP87E,
        PlanetTheory::Vsop2010 => SOURCE_VSOP2010,
        PlanetTheory::Vsop2013 => SOURCE_VSOP2013,
        PlanetTheory::Top2010 => SOURCE_TOP2010,
        PlanetTheory::Top2013 => SOURCE_TOP2013,
    }
}

fn planetary_body(body: Body) -> Option<PlanetaryBody> {
    PLANET_BODIES
        .iter()
        .find_map(|&(candidate, planetary)| (candidate == body).then_some(planetary))
}

fn eval_single(
    datasets: &LoadedDatasets<'_>,
    config: &OctantConfig,
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
) -> Result<([f64; 3], [f64; 3]), EphemerisError> {
    let oct_time = to_octant_time(requested)?;
    match body {
        Body::Sun => {
            let state = datasets
                .vsop
                .state(VsopBody::Sun, oct_time)
                .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
            Ok((state.position_array(), state.velocity_array()))
        }
        Body::Moon => {
            let Some(moon_dataset) = datasets.moon.as_ref() else {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: ENGINE.to_owned(),
                });
            };
            let earth = datasets
                .vsop
                .state(VsopBody::Earth, oct_time)
                .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
            let (lunar_position, lunar_velocity) =
                eval_moon_cartesian(moon_dataset, oct_time, body, window, requested)?;
            Ok(moon_arrays(
                earth.position_array(),
                earth.velocity_array(),
                lunar_position,
                lunar_velocity,
            ))
        }
        _ => {
            let theory = config.theory(body).ok_or(EphemerisError::UnsupportedBody {
                body,
                engine: ENGINE.to_owned(),
            })?;
            match theory {
                PlanetTheory::Vsop87 => {
                    let octant_body = vsop_body(body).ok_or(EphemerisError::UnsupportedBody {
                        body,
                        engine: ENGINE.to_owned(),
                    })?;
                    let state = datasets
                        .vsop
                        .state(octant_body, oct_time)
                        .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
                    Ok((state.position_array(), state.velocity_array()))
                }
                PlanetTheory::Vsop2010
                | PlanetTheory::Vsop2013
                | PlanetTheory::Top2013
                | PlanetTheory::Top2010 => {
                    let octant_body =
                        planetary_body(body).ok_or(EphemerisError::UnsupportedBody {
                            body,
                            engine: ENGINE.to_owned(),
                        })?;
                    let planetary_dataset = datasets
                        .planetary(theory)
                        .ok_or_else(|| backend("planetary dataset is not loaded"))?;
                    let sun = datasets
                        .vsop
                        .state(VsopBody::Sun, oct_time)
                        .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
                    let planet =
                        planetary_dataset
                            .state(octant_body, oct_time)
                            .map_err(|error| {
                                map_planetary_eval_error(body, window, requested, error)
                            })?;
                    Ok(sum_states(
                        planet.position_array(),
                        planet.velocity_array(),
                        sun.position_array(),
                        sun.velocity_array(),
                    ))
                }
            }
        }
    }
}

fn eval_states_into(
    datasets: &LoadedDatasets<'_>,
    config: &OctantConfig,
    body: Body,
    window: ValidityWindow,
    requested: &[JulianDate<Tdb>],
    oct_times: &[octant::JulianDate<octant::Tdb>],
    dest: &mut Vec<BarycentricState>,
) -> Result<(), EphemerisError> {
    let fallback = requested.first().copied().unwrap_or(window.start_tdb());
    match body {
        Body::Sun => eval_vsop_batch(
            datasets,
            body,
            VsopBody::Sun,
            window,
            fallback,
            oct_times,
            dest,
        ),
        Body::Moon => {
            let Some(moon_dataset) = datasets.moon.as_ref() else {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: ENGINE.to_owned(),
                });
            };
            let mut earth_raw = vec![zero_cartesian_state(); oct_times.len()];
            datasets
                .vsop
                .states_into(VsopBody::Earth, oct_times, &mut earth_raw)
                .map_err(|error| map_vsop_eval_error(body, window, fallback, error))?;
            for (earth, &oct_time) in earth_raw.iter().zip(oct_times.iter()) {
                let (lunar_position, lunar_velocity) =
                    eval_moon_cartesian(moon_dataset, oct_time, body, window, fallback)?;
                let (position, velocity) = moon_arrays(
                    earth.position_array(),
                    earth.velocity_array(),
                    lunar_position,
                    lunar_velocity,
                );
                dest.push(to_barycentric(body, position, velocity)?);
            }
            Ok(())
        }
        _ => {
            let theory = config.theory(body).ok_or(EphemerisError::UnsupportedBody {
                body,
                engine: ENGINE.to_owned(),
            })?;
            match theory {
                PlanetTheory::Vsop87 => {
                    let octant_body = vsop_body(body).ok_or(EphemerisError::UnsupportedBody {
                        body,
                        engine: ENGINE.to_owned(),
                    })?;
                    eval_vsop_batch(
                        datasets,
                        body,
                        octant_body,
                        window,
                        fallback,
                        oct_times,
                        dest,
                    )
                }
                PlanetTheory::Vsop2010
                | PlanetTheory::Vsop2013
                | PlanetTheory::Top2013
                | PlanetTheory::Top2010 => {
                    let octant_body =
                        planetary_body(body).ok_or(EphemerisError::UnsupportedBody {
                            body,
                            engine: ENGINE.to_owned(),
                        })?;
                    let planetary_dataset = datasets
                        .planetary(theory)
                        .ok_or_else(|| backend("planetary dataset is not loaded"))?;
                    let mut sun_raw = vec![zero_cartesian_state(); oct_times.len()];
                    let mut planet_raw = vec![zero_cartesian_state(); oct_times.len()];
                    datasets
                        .vsop
                        .states_into(VsopBody::Sun, oct_times, &mut sun_raw)
                        .map_err(|error| map_vsop_eval_error(body, window, fallback, error))?;
                    planetary_dataset
                        .state_batch(octant_body, oct_times, &mut planet_raw)
                        .map_err(|error| map_planetary_eval_error(body, window, fallback, error))?;
                    for (planet, sun) in planet_raw.iter().zip(sun_raw.iter()) {
                        let (position, velocity) = sum_states(
                            planet.position_array(),
                            planet.velocity_array(),
                            sun.position_array(),
                            sun.velocity_array(),
                        );
                        dest.push(to_barycentric(body, position, velocity)?);
                    }
                    Ok(())
                }
            }
        }
    }
}

fn eval_vsop_batch(
    datasets: &LoadedDatasets<'_>,
    body: Body,
    octant_body: VsopBody,
    window: ValidityWindow,
    fallback: JulianDate<Tdb>,
    oct_times: &[octant::JulianDate<octant::Tdb>],
    dest: &mut Vec<BarycentricState>,
) -> Result<(), EphemerisError> {
    let mut raw = vec![zero_cartesian_state(); oct_times.len()];
    datasets
        .vsop
        .states_into(octant_body, oct_times, &mut raw)
        .map_err(|error| map_vsop_eval_error(body, window, fallback, error))?;
    for state in &raw {
        dest.push(to_barycentric(
            body,
            state.position_array(),
            state.velocity_array(),
        )?);
    }
    Ok(())
}

fn container_window(
    container: &octant::Container<'_>,
    body_id: u16,
    file: &'static str,
) -> Result<ValidityWindow, Error> {
    let Some((start, end)) = container.body_validity(body_id) else {
        return Err(invalid_data(file, "required body is missing"));
    };
    parse_window(file, start, end)
}

fn insert_planetary_body_infos(
    infos: &mut [Option<BodyInfo>],
    config: &OctantConfig,
    file: Option<&PlanetaryFile>,
    theory: PlanetTheory,
    sun_window: ValidityWindow,
) -> Result<(), Error> {
    let Some(file) = file else {
        return Ok(());
    };
    let Some(file_name) = theory_file_name(theory) else {
        return Err(invalid_data(FILE_VSOP87E, "invalid planetary theory"));
    };
    let Some(expected_theory) = planetary_theory(theory) else {
        return Err(invalid_data(file_name, "invalid planetary theory"));
    };
    let dataset = file
        .dataset()
        .map_err(|error| map_container_error(file_name, error))?;
    if dataset.theory() != expected_theory {
        return Err(invalid_data(file_name, "unexpected planetary theory"));
    }
    let source = theory_source(theory);
    for &(body, planetary_body) in &PLANET_BODIES {
        if config.theory(body) != Some(theory) {
            continue;
        }
        let Some((start, end)) = dataset.validity(planetary_body) else {
            return Err(invalid_data(file_name, "required body is missing"));
        };
        let planetary_window = parse_window(file_name, start, end)?;
        let window = intersect_windows(file_name, planetary_window, sun_window)?;
        insert_body_info(infos, body, source, window)?;
    }
    Ok(())
}

fn body_slot(body: Body) -> Option<usize> {
    match body {
        Body::Sun => Some(SLOT_SUN),
        Body::Moon => Some(SLOT_MOON),
        Body::Mercury => Some(SLOT_MERCURY),
        Body::Venus => Some(SLOT_VENUS),
        Body::Mars => Some(SLOT_MARS),
        Body::Jupiter => Some(SLOT_JUPITER),
        Body::Saturn => Some(SLOT_SATURN),
        Body::Uranus => Some(SLOT_URANUS),
        Body::Neptune => Some(SLOT_NEPTUNE),
        Body::Pluto => Some(SLOT_PLUTO),
        _ => None,
    }
}

fn vsop_body(body: Body) -> Option<VsopBody> {
    match body {
        Body::Sun => Some(VsopBody::Sun),
        Body::Mercury => Some(VsopBody::Mercury),
        Body::Venus => Some(VsopBody::Venus),
        Body::Mars => Some(VsopBody::Mars),
        Body::Jupiter => Some(VsopBody::Jupiter),
        Body::Saturn => Some(VsopBody::Saturn),
        Body::Uranus => Some(VsopBody::Uranus),
        Body::Neptune => Some(VsopBody::Neptune),
        _ => None,
    }
}

fn invalid_data(file: &'static str, message: &'static str) -> Error {
    Error::Data(CoreDataError::InvalidData {
        file: file.to_owned(),
        message: message.to_owned(),
    })
}

fn map_container_error(file: &'static str, error: octant::DataError) -> Error {
    let data = match error {
        octant::DataError::ChecksumMismatch { .. } => CoreDataError::Checksum {
            file: file.to_owned(),
        },
        _ => CoreDataError::InvalidData {
            file: file.to_owned(),
            message: "container validation failed".to_owned(),
        },
    };
    Error::Data(data)
}

fn map_load_error(file: &'static str, error: octant::LoadError) -> Error {
    match error {
        octant::LoadError::Data(inner) => map_container_error(file, inner),
        octant::LoadError::FileNotFound { .. } => Error::Data(CoreDataError::NotFound {
            file: file.to_owned(),
        }),
        octant::LoadError::EmptyFile { .. } => invalid_data(file, "data file is empty"),
        octant::LoadError::InvalidFileName { .. } => invalid_data(file, "invalid data file name"),
        octant::LoadError::NotAFile { .. } => Error::Data(CoreDataError::Io {
            message: "data path is not a regular file".to_owned(),
        }),
        octant::LoadError::PathNotAllowed { .. } => Error::Data(CoreDataError::Io {
            message: "data path is outside the data directory".to_owned(),
        }),
        octant::LoadError::SymlinkNotAllowed { .. } => Error::Data(CoreDataError::Io {
            message: "symbolic links are not allowed in the data directory".to_owned(),
        }),
        octant::LoadError::SizeChanged { .. }
        | octant::LoadError::ConcurrentModification { .. } => Error::Data(CoreDataError::Io {
            message: "data file changed while opening".to_owned(),
        }),
        octant::LoadError::TooLarge { .. } => Error::Data(CoreDataError::Io {
            message: "data file exceeds the size limit".to_owned(),
        }),
        octant::LoadError::MmapFailed { .. } => Error::Data(CoreDataError::Io {
            message: "failed to map data file".to_owned(),
        }),
        octant::LoadError::Io(_) => Error::Data(CoreDataError::Io {
            message: "failed to read data file".to_owned(),
        }),
        octant::LoadError::DataDirNotSet
        | octant::LoadError::DataDirRequiredForExplicitPath { .. } => {
            Error::Data(CoreDataError::Io {
                message: "data directory is required".to_owned(),
            })
        }
        _ => Error::Data(CoreDataError::Io {
            message: "failed to open data file".to_owned(),
        }),
    }
}

fn parse_window(file: &'static str, start: f64, end: f64) -> Result<ValidityWindow, Error> {
    if !start.is_finite() || !end.is_finite() || start > end {
        return Err(invalid_data(file, "invalid validity window"));
    }
    let start_tdb = JulianDate::<Tdb>::from_jd(start)
        .map_err(|_| invalid_data(file, "invalid validity window"))?;
    let end_tdb = JulianDate::<Tdb>::from_jd(end)
        .map_err(|_| invalid_data(file, "invalid validity window"))?;
    ValidityWindow::new(start_tdb, end_tdb)
        .map_err(|_| invalid_data(file, "invalid validity window"))
}

fn intersect_windows(
    file: &'static str,
    first: ValidityWindow,
    second: ValidityWindow,
) -> Result<ValidityWindow, Error> {
    let start = if first.start_tdb().to_jd() >= second.start_tdb().to_jd() {
        first.start_tdb()
    } else {
        second.start_tdb()
    };
    let end = if first.end_tdb().to_jd() <= second.end_tdb().to_jd() {
        first.end_tdb()
    } else {
        second.end_tdb()
    };
    if start.to_jd() > end.to_jd() {
        return Err(invalid_data(file, "validity windows do not overlap"));
    }
    ValidityWindow::new(start, end).map_err(|_| invalid_data(file, "invalid validity window"))
}

fn insert_body_info(
    infos: &mut [Option<BodyInfo>],
    body: Body,
    source: &'static str,
    validity: ValidityWindow,
) -> Result<(), Error> {
    let slot = body_slot(body).ok_or_else(|| invalid_data(FILE_VSOP87E, "unsupported body"))?;
    let info = BodyInfo::new(body, source, validity, Accuracy::unspecified())?;
    let entry = infos
        .get_mut(slot)
        .ok_or_else(|| invalid_data(FILE_VSOP87E, "internal body table mismatch"))?;
    *entry = Some(info);
    Ok(())
}

fn validate_time(
    window: ValidityWindow,
    body: Body,
    time: JulianDate<Tdb>,
) -> Result<(), EphemerisError> {
    if window.contains(time) {
        Ok(())
    } else {
        Err(out_of_validity(body, time, window))
    }
}

fn out_of_validity(
    body: Body,
    requested: JulianDate<Tdb>,
    window: ValidityWindow,
) -> EphemerisError {
    EphemerisError::OutOfValidity {
        body,
        requested_tdb: requested,
        valid_start_tdb: window.start_tdb(),
        valid_end_tdb: window.end_tdb(),
    }
}

fn backend(message: &'static str) -> EphemerisError {
    EphemerisError::Backend {
        engine: ENGINE.to_owned(),
        message: message.to_owned(),
    }
}

fn dataset_error() -> EphemerisError {
    backend("failed to load ephemeris data")
}

fn to_octant_time(
    time: JulianDate<Tdb>,
) -> Result<octant::JulianDate<octant::Tdb>, EphemerisError> {
    octant::JulianDate::from_jd(time.to_jd()).map_err(|_| backend("invalid time argument"))
}

fn to_octant_time_batch(
    times: &[JulianDate<Tdb>],
) -> Result<Vec<octant::JulianDate<octant::Tdb>>, EphemerisError> {
    let mut out = Vec::with_capacity(times.len());
    for &time in times {
        out.push(to_octant_time(time)?);
    }
    Ok(out)
}

fn map_vsop_eval_error(
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
    error: octant::EvalError,
) -> EphemerisError {
    match error {
        octant::EvalError::OutOfRange { jd, .. } => {
            let requested = JulianDate::<Tdb>::from_jd(jd).unwrap_or(requested);
            out_of_validity(body, requested, window)
        }
        octant::EvalError::LengthMismatch { expected, found } => {
            EphemerisError::LengthMismatch { expected, found }
        }
        _ => backend("ephemeris evaluation failed"),
    }
}

fn map_elp_eval_error(
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
    error: octant::elp2000::EvalError,
) -> EphemerisError {
    match error {
        octant::elp2000::EvalError::OutOfRange { jd, .. } => {
            let requested = JulianDate::<Tdb>::from_jd(jd).unwrap_or(requested);
            out_of_validity(body, requested, window)
        }
        octant::elp2000::EvalError::LengthMismatch { expected, found } => {
            EphemerisError::LengthMismatch { expected, found }
        }
        _ => backend("ephemeris evaluation failed"),
    }
}

fn eval_moon_cartesian(
    dataset: &MoonDataset<'_>,
    oct_time: octant::JulianDate<octant::Tdb>,
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
) -> Result<([f64; 3], [f64; 3]), EphemerisError> {
    match dataset {
        MoonDataset::Elp2000(dataset) => {
            let lunar = dataset
                .state_cartesian(oct_time)
                .map_err(|error| map_elp_eval_error(body, window, requested, error))?;
            Ok((lunar.position(), lunar.velocity()))
        }
        MoonDataset::Elpmpp02(dataset) => {
            let lunar = dataset
                .state_cartesian(oct_time)
                .map_err(|error| map_elpmpp02_eval_error(body, window, requested, error))?;
            Ok((lunar.position(), lunar.velocity()))
        }
    }
}

fn map_elpmpp02_eval_error(
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
    error: octant::elpmpp02::EvalError,
) -> EphemerisError {
    match error {
        octant::elpmpp02::EvalError::OutOfRange { jd, .. } => {
            let requested = JulianDate::<Tdb>::from_jd(jd).unwrap_or(requested);
            out_of_validity(body, requested, window)
        }
        octant::elpmpp02::EvalError::LengthMismatch { expected, found } => {
            EphemerisError::LengthMismatch { expected, found }
        }
        _ => backend("ephemeris evaluation failed"),
    }
}

fn map_planetary_eval_error(
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
    error: octant::planetary::EvalError,
) -> EphemerisError {
    match error {
        octant::planetary::EvalError::UnsupportedBody { .. } => EphemerisError::UnsupportedBody {
            body,
            engine: ENGINE.to_owned(),
        },
        octant::planetary::EvalError::OutOfRange { jd, .. } => {
            let requested = JulianDate::<Tdb>::from_jd(jd).unwrap_or(requested);
            out_of_validity(body, requested, window)
        }
        octant::planetary::EvalError::LengthMismatch { expected, found } => {
            EphemerisError::LengthMismatch { expected, found }
        }
        octant::planetary::EvalError::Degenerate { .. } => backend("degenerate orbital elements"),
        _ => backend("ephemeris evaluation failed"),
    }
}

fn zero_cartesian_state() -> State<Cartesian> {
    State::new(Cartesian::new(0.0, 0.0, 0.0), Cartesian::new(0.0, 0.0, 0.0))
}

fn to_barycentric(
    body: Body,
    position: [f64; 3],
    velocity: [f64; 3],
) -> Result<BarycentricState, EphemerisError> {
    BarycentricState::new(position, velocity).map_err(|_| EphemerisError::InvalidOutput {
        body,
        engine: ENGINE.to_owned(),
    })
}

fn moon_arrays(
    earth_position: [f64; 3],
    earth_velocity: [f64; 3],
    lunar_position: [f64; 3],
    lunar_velocity: [f64; 3],
) -> ([f64; 3], [f64; 3]) {
    (
        [
            earth_position[0] + lunar_position[0] / octant::AU_KM,
            earth_position[1] + lunar_position[1] / octant::AU_KM,
            earth_position[2] + lunar_position[2] / octant::AU_KM,
        ],
        [
            earth_velocity[0] + lunar_velocity[0] / octant::AU_KM,
            earth_velocity[1] + lunar_velocity[1] / octant::AU_KM,
            earth_velocity[2] + lunar_velocity[2] / octant::AU_KM,
        ],
    )
}

fn sum_states(
    first_position: [f64; 3],
    first_velocity: [f64; 3],
    second_position: [f64; 3],
    second_velocity: [f64; 3],
) -> ([f64; 3], [f64; 3]) {
    (
        [
            first_position[0] + second_position[0],
            first_position[1] + second_position[1],
            first_position[2] + second_position[2],
        ],
        [
            first_velocity[0] + second_velocity[0],
            first_velocity[1] + second_velocity[1],
            first_velocity[2] + second_velocity[2],
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jd(value: f64) -> JulianDate<Tdb> {
        JulianDate::<Tdb>::from_jd(value).expect("finite JD")
    }

    #[test]
    fn non_finite_output_maps_to_invalid_output() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                to_barycentric(Body::Sun, [bad, 0.0, 0.0], [0.0; 3]),
                Err(EphemerisError::InvalidOutput {
                    body: Body::Sun,
                    engine
                }) if engine == "octant"
            ));
            assert!(matches!(
                to_barycentric(Body::Moon, [0.0; 3], [0.0, bad, 0.0]),
                Err(EphemerisError::InvalidOutput {
                    body: Body::Moon,
                    engine
                }) if engine == "octant"
            ));
        }

        let (position, velocity) = moon_arrays([0.0; 3], [0.0; 3], [f64::NAN, 0.0, 0.0], [0.0; 3]);
        assert!(matches!(
            to_barycentric(Body::Moon, position, velocity),
            Err(EphemerisError::InvalidOutput {
                body: Body::Moon,
                engine
            }) if engine == "octant"
        ));
    }

    #[test]
    fn moon_elpmpp02_errors_map_to_public_ephemeris_errors() {
        let window = ValidityWindow::new(jd(100.0), jd(200.0)).expect("valid window");
        let requested = jd(150.0);
        let out_of_range = map_elpmpp02_eval_error(
            Body::Moon,
            window,
            requested,
            octant::elpmpp02::EvalError::OutOfRange {
                body_id: 12,
                start_jd: 100.0,
                end_jd: 200.0,
                jd: 250.0,
            },
        );
        assert!(matches!(
            out_of_range,
            EphemerisError::OutOfValidity {
                body: Body::Moon,
                requested_tdb,
                ..
            } if requested_tdb.to_jd() == 250.0
        ));
        let length = map_elpmpp02_eval_error(
            Body::Moon,
            window,
            requested,
            octant::elpmpp02::EvalError::LengthMismatch {
                expected: 3,
                found: 1,
            },
        );
        assert!(matches!(
            length,
            EphemerisError::LengthMismatch {
                expected: 3,
                found: 1
            }
        ));
    }

    #[test]
    fn octant_errors_map_to_public_ephemeris_errors() {
        let window = ValidityWindow::new(jd(100.0), jd(200.0)).expect("valid window");
        let requested = jd(150.0);

        let out_of_range = map_vsop_eval_error(
            Body::Mars,
            window,
            requested,
            octant::EvalError::OutOfRange {
                body_id: 4,
                start_jd: 100.0,
                end_jd: 200.0,
                jd: 250.0,
            },
        );
        assert!(matches!(
            out_of_range,
            EphemerisError::OutOfValidity {
                body: Body::Mars,
                requested_tdb,
                valid_start_tdb,
                valid_end_tdb,
            } if requested_tdb.to_jd() == 250.0
                && valid_start_tdb.to_jd() == 100.0
                && valid_end_tdb.to_jd() == 200.0
        ));

        let length = map_vsop_eval_error(
            Body::Sun,
            window,
            requested,
            octant::EvalError::LengthMismatch {
                expected: 3,
                found: 2,
            },
        );
        assert!(matches!(
            length,
            EphemerisError::LengthMismatch {
                expected: 3,
                found: 2
            }
        ));

        let lunar_out_of_range = map_elp_eval_error(
            Body::Moon,
            window,
            requested,
            octant::elp2000::EvalError::OutOfRange {
                body_id: 12,
                start_jd: 100.0,
                end_jd: 200.0,
                jd: 250.0,
            },
        );
        assert!(matches!(
            lunar_out_of_range,
            EphemerisError::OutOfValidity {
                body: Body::Moon,
                ..
            }
        ));

        let unsupported = map_planetary_eval_error(
            Body::Pluto,
            window,
            requested,
            octant::planetary::EvalError::UnsupportedBody { body_id: 11 },
        );
        assert!(matches!(
            unsupported,
            EphemerisError::UnsupportedBody {
                body: Body::Pluto,
                engine
            } if engine == "octant"
        ));

        let degenerate = map_planetary_eval_error(
            Body::Pluto,
            window,
            requested,
            octant::planetary::EvalError::Degenerate {
                body_id: 11,
                jd: 150.0,
            },
        );
        assert!(matches!(
            degenerate,
            EphemerisError::Backend { engine, message }
                if engine == "octant" && message == "degenerate orbital elements"
        ));
    }
}

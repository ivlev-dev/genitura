//! Адаптер эфемеридного движка Octant к контракту [`Ephemeris`].
//!
//! Адаптер открывает контейнеры только из явно переданного каталога:
//! `vsop87e.octant` (Солнце и планеты Mercury..Neptune) и `elp82b.octant`
//! (Луна); [`OctantEphemeris::open_with_pluto`] дополнительно открывает
//! `vsop2013.octant` для Плутона, а [`OctantEphemeris::open_with_pluto_theory`]
//! позволяет явно выбрать VSOP2013 или TOP2013. Сырой контракт — барицентрическая
//! геометрия в эклиптике J2000, AU и AU/сутки, шкала TDB. Типы Octant не
//! входят в публичный API адаптера.

#![forbid(unsafe_code)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-octant requires the `std` feature; no_std is not supported in v0.1");

use std::path::Path;

use genitura_core::{
    Body, DataError as CoreDataError, EphemerisError, EphemerisInfo, Error, JulianDate, Tdb,
};
use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
use octant::elp2000::{Elp82b as MoonDataset, File as MoonFile, LunarCartesianState};
use octant::planetary::{
    Body as PlanetaryBody, File as PlanetaryFile, Planetary as PlanetaryDataset,
    Theory as PlanetaryTheory,
};
use octant::vsop87::e::{Body as VsopBody, Dataset as VsopDataset, File as VsopFile};
use octant::{Cartesian, State};

const ENGINE: &str = "octant";
const MODEL: &str = "VSOP87E+ELP2000-82B";
const MODEL_WITH_PLUTO: &str = "VSOP87E+ELP2000-82B+VSOP2013 (Pluto)";
const MODEL_WITH_TOP2013: &str = "VSOP87E+ELP2000-82B+TOP2013 (Pluto)";
const RAW_FRAME: &str = "BarycentricEclipticJ2000";
const RAW_TIME_SCALE: &str = "TDB";

const FILE_VSOP87E: &str = "vsop87e.octant";
const FILE_ELP82B: &str = "elp82b.octant";
const FILE_VSOP2013: &str = "vsop2013.octant";
const FILE_TOP2013: &str = "top2013.octant";

const SOURCE_VSOP87E: &str = "VSOP87E";
const SOURCE_ELP82B: &str = "ELP2000-82B";
const SOURCE_VSOP2013: &str = "VSOP2013";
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

/// Явный выбор теории для расчёта Плутона.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlutoTheory {
    /// VSOP2013 (INPOP10a), контейнер `vsop2013.octant` (по умолчанию).
    #[default]
    Vsop2013,
    /// TOP2013 (INPOP10a), контейнер `top2013.octant`.
    Top2013,
}

#[derive(Clone, Copy)]
struct PlutoConfig {
    octant_theory: PlanetaryTheory,
    file_name: &'static str,
    source: &'static str,
    model: &'static str,
}

fn pluto_config(theory: PlutoTheory) -> PlutoConfig {
    match theory {
        PlutoTheory::Vsop2013 => PlutoConfig {
            octant_theory: PlanetaryTheory::Vsop2013,
            file_name: FILE_VSOP2013,
            source: SOURCE_VSOP2013,
            model: MODEL_WITH_PLUTO,
        },
        PlutoTheory::Top2013 => PlutoConfig {
            octant_theory: PlanetaryTheory::Top2013,
            file_name: FILE_TOP2013,
            source: SOURCE_TOP2013,
            model: MODEL_WITH_TOP2013,
        },
    }
}

struct LoadedDatasets<'a> {
    vsop: VsopDataset<'a>,
    moon: Option<MoonDataset<'a>>,
    planetary: Option<PlanetaryDataset<'a>>,
}

/// Адаптер Octant, реализующий контракт [`Ephemeris`].
///
/// Хранит только открытые файлы контейнеров и метаданные; набор данных
/// Octant строится один раз на верхнеуровневый вызов. Не реализует `Debug`
/// и не сериализуется, чтобы не раскрывать путь к каталогу данных.
pub struct OctantEphemeris {
    info: EphemerisInfo,
    body_infos: Vec<Option<BodyInfo>>,
    vsop87e_file: VsopFile,
    moon_file: MoonFile,
    pluto_file: Option<PlanetaryFile>,
}

impl OctantEphemeris {
    /// Открывает `vsop87e.octant` и `elp82b.octant` из явного каталога.
    ///
    /// Поддерживаются Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn,
    /// Uranus и Neptune. Плутон не поддерживается.
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_internal(data_dir.as_ref(), None)
    }

    /// Открывает `vsop87e.octant`, `elp82b.octant` и `vsop2013.octant` из
    /// явного каталога; дополнительно поддерживает Плутон.
    ///
    /// Эквивалент [`OctantEphemeris::open_with_pluto_theory`] с
    /// [`PlutoTheory::Vsop2013`]. Без файла `vsop2013.octant` возвращает
    /// [`CoreDataError::NotFound`], не создавая частично рабочего движка.
    pub fn open_with_pluto(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_with_pluto_theory(data_dir, PlutoTheory::Vsop2013)
    }

    /// Открывает `vsop87e.octant`, `elp82b.octant` и выбранный контейнер
    /// теории Плутона (`vsop2013.octant` или `top2013.octant`).
    ///
    /// Без выбранного файла возвращает [`CoreDataError::NotFound`], не
    /// создавая частично рабочего движка.
    pub fn open_with_pluto_theory(
        data_dir: impl AsRef<Path>,
        theory: PlutoTheory,
    ) -> Result<Self, Error> {
        Self::open_internal(data_dir.as_ref(), Some(theory))
    }

    fn open_internal(data_dir: &Path, pluto_theory: Option<PlutoTheory>) -> Result<Self, Error> {
        let root =
            octant::DataRoot::new(data_dir).map_err(|error| map_load_error(FILE_VSOP87E, error))?;
        let vsop87e_file =
            VsopFile::open(&root).map_err(|error| map_load_error(FILE_VSOP87E, error))?;
        let moon_file =
            MoonFile::open(&root).map_err(|error| map_load_error(FILE_ELP82B, error))?;
        let pluto_config = pluto_theory.map(pluto_config);
        let pluto_file = match &pluto_config {
            Some(config) => Some(
                PlanetaryFile::open(&root, config.octant_theory)
                    .map_err(|error| map_load_error(config.file_name, error))?,
            ),
            None => None,
        };

        let mut body_infos: Vec<Option<BodyInfo>> = (0..BODY_SLOT_COUNT).map(|_| None).collect();

        let (sun_window, earth_window) = {
            let dataset = vsop87e_file
                .dataset()
                .map_err(|error| map_container_error(FILE_VSOP87E, error))?;
            for &(body, octant_body) in &VSOP_BODIES {
                let Some((start, end)) = dataset.container().body_validity(octant_body.body_id())
                else {
                    return Err(invalid_data(FILE_VSOP87E, "required body is missing"));
                };
                let window = parse_window(FILE_VSOP87E, start, end)?;
                insert_body_info(&mut body_infos, body, SOURCE_VSOP87E, window)?;
            }
            let Some((start, end)) = dataset.container().body_validity(VsopBody::Earth.body_id())
            else {
                return Err(invalid_data(
                    FILE_VSOP87E,
                    "required Earth state is missing",
                ));
            };
            let earth_window = parse_window(FILE_VSOP87E, start, end)?;
            let Some((start, end)) = dataset.container().body_validity(VsopBody::Sun.body_id())
            else {
                return Err(invalid_data(FILE_VSOP87E, "required Sun state is missing"));
            };
            let sun_window = parse_window(FILE_VSOP87E, start, end)?;
            (sun_window, earth_window)
        };

        let elp_window = {
            let dataset = moon_file
                .dataset()
                .map_err(|error| map_container_error(FILE_ELP82B, error))?;
            let Some((start, end)) = dataset.validity() else {
                return Err(invalid_data(FILE_ELP82B, "missing validity window"));
            };
            parse_window(FILE_ELP82B, start, end)?
        };
        let moon_window = intersect_windows(FILE_ELP82B, elp_window, earth_window)?;
        insert_body_info(&mut body_infos, Body::Moon, SOURCE_ELP82B, moon_window)?;

        if let Some(config) = &pluto_config {
            let Some(file) = &pluto_file else {
                return Err(invalid_data(
                    config.file_name,
                    "planetary container is not opened",
                ));
            };
            let planetary_window = {
                let dataset = file
                    .dataset()
                    .map_err(|error| map_container_error(config.file_name, error))?;
                if dataset.theory() != config.octant_theory {
                    return Err(invalid_data(
                        config.file_name,
                        "unexpected planetary theory",
                    ));
                }
                let Some((start, end)) = dataset.validity(PlanetaryBody::Pluto) else {
                    return Err(invalid_data(
                        config.file_name,
                        "Pluto is missing from the container",
                    ));
                };
                parse_window(config.file_name, start, end)?
            };
            let pluto_window = intersect_windows(config.file_name, planetary_window, sun_window)?;
            insert_body_info(&mut body_infos, Body::Pluto, config.source, pluto_window)?;
        }

        let model = pluto_config.as_ref().map_or(MODEL, |config| config.model);
        let info = EphemerisInfo::new(ENGINE, model, None, RAW_FRAME, RAW_TIME_SCALE)?;

        Ok(Self {
            info,
            body_infos,
            vsop87e_file,
            moon_file,
            pluto_file,
        })
    }

    fn body_info_for(&self, body: Body) -> Option<&BodyInfo> {
        let slot = body_slot(body)?;
        self.body_infos.get(slot)?.as_ref()
    }

    fn require_body_info(&self, body: Body) -> Result<&BodyInfo, EphemerisError> {
        self.body_info_for(body)
            .ok_or(EphemerisError::UnsupportedBody {
                body,
                engine: ENGINE,
            })
    }

    fn load_datasets(
        &self,
        with_moon: bool,
        with_pluto: bool,
    ) -> Result<LoadedDatasets<'_>, EphemerisError> {
        let vsop = self.vsop87e_file.dataset().map_err(|_| dataset_error())?;
        let moon = if with_moon {
            Some(self.moon_file.dataset().map_err(|_| dataset_error())?)
        } else {
            None
        };
        let planetary = if with_pluto {
            let Some(file) = self.pluto_file.as_ref() else {
                return Err(EphemerisError::UnsupportedBody {
                    body: Body::Pluto,
                    engine: ENGINE,
                });
            };
            Some(file.dataset().map_err(|_| dataset_error())?)
        } else {
            None
        };
        Ok(LoadedDatasets {
            vsop,
            moon,
            planetary,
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

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let info = self.require_body_info(body)?;
        let window = info.validity();
        validate_time(window, body, time)?;

        let requested = time;
        let oct_time = to_octant_time(time)?;
        match body {
            Body::Moon => {
                let vsop_dataset = self.vsop87e_file.dataset().map_err(|_| dataset_error())?;
                let moon_dataset = self.moon_file.dataset().map_err(|_| dataset_error())?;
                let earth = vsop_dataset
                    .state(VsopBody::Earth, oct_time)
                    .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
                let lunar = moon_dataset
                    .state_cartesian(oct_time)
                    .map_err(|error| map_elp_eval_error(body, window, requested, error))?;
                let (position, velocity) =
                    moon_arrays(earth.position_array(), earth.velocity_array(), &lunar);
                to_barycentric(body, position, velocity)
            }
            Body::Pluto => {
                let Some(file) = self.pluto_file.as_ref() else {
                    return Err(EphemerisError::UnsupportedBody {
                        body,
                        engine: ENGINE,
                    });
                };
                let vsop_dataset = self.vsop87e_file.dataset().map_err(|_| dataset_error())?;
                let planetary_dataset = file.dataset().map_err(|_| dataset_error())?;
                let sun = vsop_dataset
                    .state(VsopBody::Sun, oct_time)
                    .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
                let pluto = planetary_dataset
                    .state(PlanetaryBody::Pluto, oct_time)
                    .map_err(|error| map_planetary_eval_error(body, window, requested, error))?;
                let (position, velocity) = sum_states(
                    pluto.position_array(),
                    pluto.velocity_array(),
                    sun.position_array(),
                    sun.velocity_array(),
                );
                to_barycentric(body, position, velocity)
            }
            _ => {
                let octant_body = vsop_body(body).ok_or(EphemerisError::UnsupportedBody {
                    body,
                    engine: ENGINE,
                })?;
                let dataset = self.vsop87e_file.dataset().map_err(|_| dataset_error())?;
                let state = dataset
                    .state(octant_body, oct_time)
                    .map_err(|error| map_vsop_eval_error(body, window, requested, error))?;
                to_barycentric(body, state.position_array(), state.velocity_array())
            }
        }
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
        let datasets = self.load_datasets(body == Body::Moon, body == Body::Pluto)?;
        let oct_times = to_octant_time_batch(times)?;
        let mut computed = Vec::with_capacity(times.len());
        eval_states_into(&datasets, body, window, times, &oct_times, &mut computed)?;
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

        let needs_moon = bodies.contains(&Body::Moon);
        let needs_pluto = bodies.contains(&Body::Pluto);
        let datasets = self.load_datasets(needs_moon, needs_pluto)?;
        let oct_times = to_octant_time_batch(times)?;
        let mut columns: Vec<(Body, Vec<BarycentricState>)> = Vec::new();
        let mut body_columns: Vec<usize> = Vec::with_capacity(bodies.len());
        for &(body, window) in &windows {
            let column_index = match columns.iter().position(|(existing, _)| *existing == body) {
                Some(index) => index,
                None => {
                    let mut column = Vec::with_capacity(times.len());
                    eval_states_into(&datasets, body, window, times, &oct_times, &mut column)?;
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

fn eval_states_into(
    datasets: &LoadedDatasets<'_>,
    body: Body,
    window: ValidityWindow,
    requested: &[JulianDate<Tdb>],
    oct_times: &[octant::JulianDate<octant::Tdb>],
    dest: &mut Vec<BarycentricState>,
) -> Result<(), EphemerisError> {
    let fallback = requested.first().copied().unwrap_or(window.start_tdb());
    match body {
        Body::Moon => {
            let Some(moon_dataset) = datasets.moon.as_ref() else {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: ENGINE,
                });
            };
            let mut earth_raw = vec![zero_cartesian_state(); oct_times.len()];
            datasets
                .vsop
                .states_into(VsopBody::Earth, oct_times, &mut earth_raw)
                .map_err(|error| map_vsop_eval_error(body, window, fallback, error))?;
            for (earth, &oct_time) in earth_raw.iter().zip(oct_times.iter()) {
                let lunar = moon_dataset
                    .state_cartesian(oct_time)
                    .map_err(|error| map_elp_eval_error(body, window, fallback, error))?;
                let (position, velocity) =
                    moon_arrays(earth.position_array(), earth.velocity_array(), &lunar);
                dest.push(to_barycentric(body, position, velocity)?);
            }
            Ok(())
        }
        Body::Pluto => {
            let Some(planetary_dataset) = datasets.planetary.as_ref() else {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: ENGINE,
                });
            };
            let mut sun_raw = vec![zero_cartesian_state(); oct_times.len()];
            let mut pluto_raw = vec![zero_cartesian_state(); oct_times.len()];
            datasets
                .vsop
                .states_into(VsopBody::Sun, oct_times, &mut sun_raw)
                .map_err(|error| map_vsop_eval_error(body, window, fallback, error))?;
            planetary_dataset
                .state_batch(PlanetaryBody::Pluto, oct_times, &mut pluto_raw)
                .map_err(|error| map_planetary_eval_error(body, window, fallback, error))?;
            for (pluto, sun) in pluto_raw.iter().zip(sun_raw.iter()) {
                let (position, velocity) = sum_states(
                    pluto.position_array(),
                    pluto.velocity_array(),
                    sun.position_array(),
                    sun.velocity_array(),
                );
                dest.push(to_barycentric(body, position, velocity)?);
            }
            Ok(())
        }
        _ => {
            let octant_body = vsop_body(body).ok_or(EphemerisError::UnsupportedBody {
                body,
                engine: ENGINE,
            })?;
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
    }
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
        engine: ENGINE,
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

fn map_planetary_eval_error(
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
    error: octant::planetary::EvalError,
) -> EphemerisError {
    match error {
        octant::planetary::EvalError::UnsupportedBody { .. } => EphemerisError::UnsupportedBody {
            body,
            engine: ENGINE,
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
        engine: ENGINE,
    })
}

fn moon_arrays(
    earth_position: [f64; 3],
    earth_velocity: [f64; 3],
    lunar: &LunarCartesianState,
) -> ([f64; 3], [f64; 3]) {
    let lunar_position = lunar.position();
    let lunar_velocity = lunar.velocity();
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
                    engine: "octant"
                })
            ));
            assert!(matches!(
                to_barycentric(Body::Moon, [0.0; 3], [0.0, bad, 0.0]),
                Err(EphemerisError::InvalidOutput {
                    body: Body::Moon,
                    engine: "octant"
                })
            ));
        }

        let lunar = LunarCartesianState {
            x_km: f64::NAN,
            y_km: 0.0,
            z_km: 0.0,
            vx_km_per_day: 0.0,
            vy_km_per_day: 0.0,
            vz_km_per_day: 0.0,
        };
        let (position, velocity) = moon_arrays([0.0; 3], [0.0; 3], &lunar);
        assert!(matches!(
            to_barycentric(Body::Moon, position, velocity),
            Err(EphemerisError::InvalidOutput {
                body: Body::Moon,
                engine: "octant"
            })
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
                engine: "octant"
            }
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
            EphemerisError::Backend { engine: "octant", message }
                if message == "degenerate orbital elements"
        ));
    }
}

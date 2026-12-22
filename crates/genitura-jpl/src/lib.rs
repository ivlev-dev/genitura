//! Численный эфемеридный backend `genitura` на универсальных SPK-контейнерах
//! Octant v5: JPL DE440s/DE440/DE441/DE442 …, INPOP21a, EPM2021/EPM2021H и
//! любые другие контейнеры с совместимыми NAIF-целями.
//!
//! Публичный тип [`JplEphemeris`] (алиас [`NumericalEphemeris`]) реализует
//! контракт [`genitura_ephemeris::Ephemeris`]: барицентрическая геометрия в
//! эклиптике J2000, AU и AU/сутки, шкала TDB. Внутренне он использует
//! `octant-jpl` (фасад над `octant-spk`) через фичу `octant/jpl`; типы и
//! ошибки Octant в публичный API не попадают.
//!
//! # Источники и имена файлов
//!
//! - [`JplEphemeris::open`] открывает канонический `<data_dir>/jpl_de.octant`
//!   через allowlist `DataRoot::open` (проверка целостности payload SHA-256).
//! - [`JplEphemeris::open_named`] открывает любой одиночный файл
//!   `<data_dir>/<name>.octant` (например `de440s.octant`, `inpop21a.octant`,
//!   `epm2021.octant`, `epm2021h.octant`) через `DataRoot::open_path` с
//!   предварительной проверкой имени: без `/`, `\`, `..`, NUL и абсолютных
//!   путей; выходить за пределы каталога нельзя.
//! - Явные конструкторы: [`JplEphemeris::open_inpop21a`],
//!   [`JplEphemeris::open_epm2021`], [`JplEphemeris::open_epm2021h`],
//!   [`JplEphemeris::open_de440`], [`JplEphemeris::open_de440s`],
//!   [`JplEphemeris::open_de441`], [`JplEphemeris::open_de442`],
//!   [`JplEphemeris::open_de442s`] и [`JplEphemeris::open_source`] с
//!   [`NumericalSource`].
//! - Модель и `source` тел определяются по имени файла и метаданным
//!   контейнера (JPL DE440s/DE440/DE441/…, INPOP21a, EPM2021/EPM2021H либо
//!   «SPK numerical ephemeris» для прочих).
//!
//! # Фрейм и время
//!
//! `octant-jpl` возвращает геометрические состояния в ICRF/J2000 equatorial
//! (AU, AU/сутки). Сырой контракт `genitura` — средняя эклиптика/равноденствие
//! J2000, поэтому позиция и скорость поворачиваются одной матрицей
//! `R1(+ε0) · B`, где `ε0 = 84 381.406″` (IAU 2006), а `B` — frame bias
//! IAU 2006 `GCRS → средний экватор J2000`. Это в точности обратное
//! преобразование к тому, что `genitura-astro` применяет к сырому вектору
//! (`Bᵀ · R1(-ε0)`), поэтому двойного frame bias нет. Подробнее — в модуле
//! `frame`.
//!
//! Световое время, аберрация, прецессия/нутация и топоцентрика в контракт не
//! входят и применяются в `genitura-astro`.
//!
//! # Тела
//!
//! Поддерживаются `Body::Sun`, `Body::Moon` и `Mercury`…`Pluto` по мере
//! наличия покрытия в контейнере (`coverage`); Земля доступна через
//! [`Ephemeris::earth_state`], геоцентрическая Луна — через
//! [`Ephemeris::moon_geocentric_state`]. Вне покрытия возвращается
//! [`genitura_core::EphemerisError::OutOfValidity`] (экстраполяции нет).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(not(feature = "std"))]
compile_error!("genitura-jpl requires the `std` feature; no_std is not supported in v0.1");

mod frame;

use std::path::Path;

use genitura_core::{
    Body, DataError as CoreDataError, EphemerisError, EphemerisInfo, Error, InputError, JulianDate,
    Tdb,
};
use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
use octant::jpl::{Body as JplBody, Ephemeris as JplEphemerisRef, File as JplFile};
use octant::{DataError as OctantDataError, DataRoot, LoadError};

use crate::frame::FrameRotation;

/// Идентификатор движка в [`EphemerisInfo`].
const ENGINE: &str = "octant-jpl";
/// Имя сырого фрейма состояний.
const RAW_FRAME: &str = "BarycentricEclipticJ2000";
/// Шкала времени сырых состояний.
const RAW_TIME_SCALE: &str = "TDB";

/// Каноническое имя контейнера по умолчанию для [`JplEphemeris::open`].
pub const DEFAULT_FILE_NAME: &str = "jpl_de.octant";
/// Имя файла INPOP21a для [`JplEphemeris::open_inpop21a`].
pub const INPOP21A_FILE_NAME: &str = "inpop21a.octant";
/// Имя файла EPM2021 для [`JplEphemeris::open_epm2021`].
pub const EPM2021_FILE_NAME: &str = "epm2021.octant";
/// Имя файла EPM2021H для [`JplEphemeris::open_epm2021h`].
pub const EPM2021H_FILE_NAME: &str = "epm2021h.octant";
/// Имя файла JPL DE440 для [`JplEphemeris::open_de440`].
pub const DE440_FILE_NAME: &str = "de440.octant";
/// Имя файла JPL DE440s для [`JplEphemeris::open_de440s`].
pub const DE440S_FILE_NAME: &str = "de440s.octant";
/// Имя файла JPL DE441 для [`JplEphemeris::open_de441`].
pub const DE441_FILE_NAME: &str = "de441.octant";
/// Имя файла JPL DE442 для [`JplEphemeris::open_de442`].
pub const DE442_FILE_NAME: &str = "de442.octant";
/// Имя файла JPL DE442s для [`JplEphemeris::open_de442s`].
pub const DE442S_FILE_NAME: &str = "de442s.octant";

const BODY_MAP: [(Body, JplBody); 10] = [
    (Body::Sun, JplBody::Sun),
    (Body::Moon, JplBody::Moon),
    (Body::Mercury, JplBody::Mercury),
    (Body::Venus, JplBody::Venus),
    (Body::Mars, JplBody::Mars),
    (Body::Jupiter, JplBody::Jupiter),
    (Body::Saturn, JplBody::Saturn),
    (Body::Uranus, JplBody::Uranus),
    (Body::Neptune, JplBody::Neptune),
    (Body::Pluto, JplBody::Pluto),
];

const BODY_SLOT_COUNT: usize = BODY_MAP.len();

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

/// Известный численный источник (файл в явно переданном каталоге данных).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NumericalSource {
    /// Канонический `jpl_de.octant` (открывается через allowlist `File::open`).
    JplDe,
    /// JPL DE440 (`de440.octant`).
    De440,
    /// JPL DE440s (`de440s.octant`).
    De440s,
    /// JPL DE441 (`de441.octant`).
    De441,
    /// JPL DE442 (`de442.octant`).
    De442,
    /// JPL DE442s (`de442s.octant`).
    De442s,
    /// INPOP21a (`inpop21a.octant`).
    Inpop21a,
    /// EPM2021 (`epm2021.octant`).
    Epm2021,
    /// EPM2021H (`epm2021h.octant`).
    Epm2021h,
    /// Любое другое одиночное имя `.octant` в каталоге данных.
    Named(String),
}

impl NumericalSource {
    /// Имя файла контейнера, соответствующее источнику.
    #[must_use]
    pub fn file_name(&self) -> &str {
        match self {
            Self::JplDe => DEFAULT_FILE_NAME,
            Self::De440 => DE440_FILE_NAME,
            Self::De440s => DE440S_FILE_NAME,
            Self::De441 => DE441_FILE_NAME,
            Self::De442 => DE442_FILE_NAME,
            Self::De442s => DE442S_FILE_NAME,
            Self::Inpop21a => INPOP21A_FILE_NAME,
            Self::Epm2021 => EPM2021_FILE_NAME,
            Self::Epm2021h => EPM2021H_FILE_NAME,
            Self::Named(name) => name,
        }
    }
}

/// Адаптер численных эфемерид (`octant-jpl`) к контракту [`Ephemeris`].
///
/// Хранит только открытый файл контейнера, матрицу поворота фрейма и
/// вычисленные при открытии метаданные тел. Не реализует `Debug` и не
/// сериализуется, чтобы не раскрывать путь к каталогу данных.
pub struct JplEphemeris {
    info: EphemerisInfo,
    body_infos: Vec<Option<BodyInfo>>,
    earth_window: ValidityWindow,
    file: JplFile,
    rotation: FrameRotation,
}

/// Псевдоним [`JplEphemeris`] для явного указания на численный backend.
pub type NumericalEphemeris = JplEphemeris;

impl JplEphemeris {
    /// Открывает канонический `<data_dir>/jpl_de.octant`.
    ///
    /// Файл открывается через allowlist `DataRoot::open` с проверкой
    /// целостности payload (SHA-256). Каталог данных передаётся явно;
    /// переменные окружения не читаются.
    ///
    /// # Errors
    ///
    /// [`Error::Data`] с [`CoreDataError::NotFound`],
    /// [`CoreDataError::Checksum`], [`CoreDataError::InvalidData`] или
    /// [`CoreDataError::Io`]; сообщения не содержат путей и сырых ошибок.
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        let root = DataRoot::new_numeric(data_dir.as_ref())
            .map_err(|error| map_load_error(DEFAULT_FILE_NAME, error))?;
        let file =
            JplFile::open(&root).map_err(|error| map_load_error(DEFAULT_FILE_NAME, error))?;
        Self::finish(file, DEFAULT_FILE_NAME, DEFAULT_FILE_NAME)
    }

    /// Открывает `<data_dir>/<file_name>` с произвольным именем контейнера
    /// (`de440s.octant`, `de440.octant`, `de441.octant`, `inpop21a.octant`,
    /// `epm2021.octant`, `epm2021h.octant`, …).
    ///
    /// `file_name` обязан быть одним обычным компонентом пути с расширением
    /// `.octant`: пустое имя, абсолютные пути, `/`, `\`, NUL, `.` и `..`
    /// отклоняются как [`Error::Input`]. Файл должен находиться внутри
    /// каталога `data_dir`; символические ссылки не допускаются. Payload
    /// проверяется по SHA-256.
    ///
    /// # Errors
    ///
    /// [`Error::Input`] для недопустимого имени файла; [`Error::Data`] для
    /// ошибок поиска, чтения, контрольной суммы или структуры контейнера.
    pub fn open_named(data_dir: impl AsRef<Path>, file_name: &str) -> Result<Self, Error> {
        validate_file_name(file_name)?;
        let error_file = error_file_name(file_name);
        let root = DataRoot::new_numeric(data_dir.as_ref())
            .map_err(|error| map_load_error(error_file, error))?;
        let path = root.root().join(file_name);
        let file =
            JplFile::open_path(&root, path).map_err(|error| map_load_error(error_file, error))?;
        Self::finish(file, error_file, file_name)
    }

    /// Открывает источник [`NumericalSource`] из `data_dir`.
    ///
    /// Для [`NumericalSource::JplDe`] используется allowlist-загрузчик
    /// [`JplEphemeris::open`], для остальных — [`JplEphemeris::open_named`].
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open`] и [`JplEphemeris::open_named`].
    pub fn open_source(
        data_dir: impl AsRef<Path>,
        source: &NumericalSource,
    ) -> Result<Self, Error> {
        match source {
            NumericalSource::JplDe => Self::open(data_dir),
            other => Self::open_named(data_dir, other.file_name()),
        }
    }

    /// Открывает INPOP21a (`inpop21a.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_inpop21a(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, INPOP21A_FILE_NAME)
    }

    /// Открывает EPM2021 (`epm2021.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_epm2021(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, EPM2021_FILE_NAME)
    }

    /// Открывает EPM2021H (`epm2021h.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_epm2021h(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, EPM2021H_FILE_NAME)
    }

    /// Открывает JPL DE440 (`de440.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_de440(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, DE440_FILE_NAME)
    }

    /// Открывает JPL DE440s (`de440s.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_de440s(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, DE440S_FILE_NAME)
    }

    /// Открывает JPL DE441 (`de441.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_de441(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, DE441_FILE_NAME)
    }

    /// Открывает JPL DE442 (`de442.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_de442(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, DE442_FILE_NAME)
    }

    /// Открывает JPL DE442s (`de442s.octant`).
    ///
    /// # Errors
    ///
    /// См. [`JplEphemeris::open_named`].
    pub fn open_de442s(data_dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_named(data_dir, DE442S_FILE_NAME)
    }

    fn finish(file: JplFile, error_file: &'static str, hint: &str) -> Result<Self, Error> {
        let rotation = FrameRotation::new();
        let (info, body_infos, earth_window) = {
            let ephemeris = file
                .ephemeris()
                .map_err(|error| map_open_eval_error(error_file, error))?;
            let metadata_sources = metadata_source_text(ephemeris.container().metadata());
            let (model, source) = classify_source(hint, &metadata_sources);
            let info = EphemerisInfo::new(ENGINE, model, None, RAW_FRAME, RAW_TIME_SCALE)
                .map_err(|_| invalid_data(error_file, "invalid ephemeris metadata"))?;

            let mut body_infos: Vec<Option<BodyInfo>> = Vec::with_capacity(BODY_SLOT_COUNT);
            for &(body, jpl_body) in &BODY_MAP {
                let body_info = match coverage_for_jpl_body(&ephemeris, jpl_body) {
                    Some((start, end)) => {
                        let window = parse_window(error_file, start, end)?;
                        Some(BodyInfo::new(
                            body,
                            source,
                            window,
                            Accuracy::unspecified(),
                        )?)
                    }
                    None => None,
                };
                body_infos.push(body_info);
            }

            let earth_window = match coverage_for_jpl_body(&ephemeris, JplBody::Earth) {
                Some((start, end)) => parse_window(error_file, start, end)?,
                None => {
                    return Err(invalid_data(error_file, "required body is missing"));
                }
            };
            (info, body_infos, earth_window)
        };

        Ok(Self {
            info,
            body_infos,
            earth_window,
            file,
            rotation,
        })
    }

    fn ephemeris(&self) -> Result<JplEphemerisRef<'_>, EphemerisError> {
        self.file
            .ephemeris()
            .map_err(|_| backend("failed to load ephemeris data"))
    }

    fn body_info_for(&self, body: Body) -> Option<&BodyInfo> {
        let slot = body_slot(body)?;
        self.body_infos.get(slot)?.as_ref()
    }

    fn require_body_info(&self, body: Body) -> Result<&BodyInfo, EphemerisError> {
        self.body_info_for(body)
            .ok_or_else(|| EphemerisError::UnsupportedBody {
                body,
                engine: ENGINE.to_owned(),
            })
    }

    fn to_barycentric(
        &self,
        body: Body,
        state: octant::State<octant::Cartesian>,
    ) -> Result<BarycentricState, EphemerisError> {
        let (position, velocity) = self
            .rotation
            .apply_state(state.position_array(), state.velocity_array());
        BarycentricState::new(position, velocity).map_err(|_| EphemerisError::InvalidOutput {
            body,
            engine: ENGINE.to_owned(),
        })
    }

    fn compute_column(
        &self,
        ephemeris: &JplEphemerisRef<'_>,
        body: Body,
        window: ValidityWindow,
        oct_times: &[octant::JulianDate<octant::Tdb>],
        fallback: JulianDate<Tdb>,
    ) -> Result<Vec<BarycentricState>, EphemerisError> {
        let jpl_body = jpl_body_for_body(body).ok_or_else(|| EphemerisError::UnsupportedBody {
            body,
            engine: ENGINE.to_owned(),
        })?;
        let mut raw = vec![zero_state(); oct_times.len()];
        ephemeris
            .state_batch(jpl_body, oct_times, &mut raw)
            .map_err(|error| map_eval_error(body, window, fallback, error))?;
        let mut column = Vec::with_capacity(raw.len());
        for state in raw {
            column.push(self.to_barycentric(body, state)?);
        }
        Ok(column)
    }
}

impl Ephemeris for JplEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.body_info_for(body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        // Отдельного варианта Body::Earth в контракте нет; как и в адаптере
        // Octant, ошибки вне окна Земли сообщаются с body = Body::Moon.
        let body = Body::Moon;
        validate_time(self.earth_window, body, time)?;
        let ephemeris = self.ephemeris()?;
        let oct_time = to_octant_time(time)?;
        let state = ephemeris
            .state(JplBody::Earth, oct_time)
            .map_err(|error| map_eval_error(body, self.earth_window, time, error))?;
        self.to_barycentric(body, state)
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let info = self.require_body_info(body)?;
        let window = info.validity();
        validate_time(window, body, time)?;
        let jpl_body = jpl_body_for_body(body).ok_or_else(|| EphemerisError::UnsupportedBody {
            body,
            engine: ENGINE.to_owned(),
        })?;
        let ephemeris = self.ephemeris()?;
        let oct_time = to_octant_time(time)?;
        let state = ephemeris
            .state(jpl_body, oct_time)
            .map_err(|error| map_eval_error(body, window, time, error))?;
        self.to_barycentric(body, state)
    }

    fn moon_geocentric_state(
        &self,
        time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        let info = self.require_body_info(Body::Moon)?;
        let window = info.validity();
        validate_time(window, Body::Moon, time)?;
        let ephemeris = self.ephemeris()?;
        let oct_time = to_octant_time(time)?;
        let state = ephemeris
            .state_geo(JplBody::Moon, oct_time)
            .map_err(|error| map_eval_error(Body::Moon, window, time, error))?;
        self.to_barycentric(Body::Moon, state)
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
        let oct_times = to_octant_time_batch(times)?;
        let ephemeris = self.ephemeris()?;
        let column = self.compute_column(&ephemeris, body, window, &oct_times, times[0])?;
        if column.len() != out.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: out.len(),
                found: column.len(),
            });
        }
        out.copy_from_slice(&column);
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

        let oct_times = to_octant_time_batch(times)?;
        let ephemeris = self.ephemeris()?;
        let mut columns: Vec<(Body, Vec<BarycentricState>)> = Vec::new();
        let mut body_columns: Vec<usize> = Vec::with_capacity(bodies.len());
        for &(body, window) in &windows {
            let column_index = match columns.iter().position(|(existing, _)| *existing == body) {
                Some(index) => index,
                None => {
                    let column =
                        self.compute_column(&ephemeris, body, window, &oct_times, times[0])?;
                    let index = columns.len();
                    columns.push((body, column));
                    index
                }
            };
            body_columns.push(column_index);
        }

        let mut matrix = Vec::with_capacity(expected);
        for time_index in 0..times.len() {
            for &column_index in &body_columns {
                let Some((_, column)) = columns.get(column_index) else {
                    return Err(backend("ephemeris internal column error"));
                };
                let Some(value) = column.get(time_index) else {
                    return Err(backend("ephemeris internal row error"));
                };
                matrix.push(*value);
            }
        }
        if matrix.len() != out.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: out.len(),
                found: matrix.len(),
            });
        }
        out.copy_from_slice(&matrix);
        Ok(())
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

fn jpl_body_for_body(body: Body) -> Option<JplBody> {
    match body {
        Body::Sun => Some(JplBody::Sun),
        Body::Moon => Some(JplBody::Moon),
        Body::Mercury => Some(JplBody::Mercury),
        Body::Venus => Some(JplBody::Venus),
        Body::Mars => Some(JplBody::Mars),
        Body::Jupiter => Some(JplBody::Jupiter),
        Body::Saturn => Some(JplBody::Saturn),
        Body::Uranus => Some(JplBody::Uranus),
        Body::Neptune => Some(JplBody::Neptune),
        Body::Pluto => Some(JplBody::Pluto),
        _ => None,
    }
}

fn validate_file_name(name: &str) -> Result<(), Error> {
    let invalid = || {
        Error::Input(InputError::InvalidValue {
            field: "jpl.file_name",
            message: "must be a single .octant file name",
        })
    };
    if name.is_empty() || name.contains('\0') || name.contains('/') || name.contains('\\') {
        return Err(invalid());
    }
    let path = Path::new(name);
    let mut components = path.components();
    match (components.next(), components.next()) {
        (Some(std::path::Component::Normal(_)), None) => {}
        _ => return Err(invalid()),
    }
    if path.extension().and_then(|extension| extension.to_str()) != Some("octant") {
        return Err(invalid());
    }
    Ok(())
}

/// Известное имя для `DataError.file`; произвольные имена заменяются на
/// нейтральное allowlisted-имя, чтобы ошибки не эхоили ввод пользователя.
fn error_file_name(name: &str) -> &'static str {
    match name {
        DEFAULT_FILE_NAME => DEFAULT_FILE_NAME,
        DE440_FILE_NAME => DE440_FILE_NAME,
        DE440S_FILE_NAME => DE440S_FILE_NAME,
        DE441_FILE_NAME => DE441_FILE_NAME,
        DE442_FILE_NAME => DE442_FILE_NAME,
        DE442S_FILE_NAME => DE442S_FILE_NAME,
        INPOP21A_FILE_NAME => INPOP21A_FILE_NAME,
        EPM2021_FILE_NAME => EPM2021_FILE_NAME,
        EPM2021H_FILE_NAME => EPM2021H_FILE_NAME,
        _ => "numerical.octant",
    }
}

/// Извлекает имена исходных SPK-файлов из JSON-метаданных контейнера.
fn metadata_source_text(metadata: Option<&[u8]>) -> String {
    let Some(bytes) = metadata else {
        return String::new();
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return String::new();
    };
    let text = &text[..text.len().min(65_536)];
    let mut out = String::new();
    let mut rest = text;
    let mut files = 0_usize;
    while files < 16 {
        let Some(start) = rest.find("\"file\":\"") else {
            break;
        };
        rest = &rest[start + "\"file\":\"".len()..];
        let mut name = String::new();
        let mut chars = rest.char_indices();
        let mut end = rest.len();
        while let Some((index, character)) = chars.next() {
            match character {
                '"' => {
                    end = index + 1;
                    break;
                }
                '\\' => {
                    if let Some((_, escaped)) = chars.next() {
                        name.push(escaped);
                    }
                }
                other => name.push(other),
            }
        }
        rest = &rest[end.min(rest.len())..];
        out.push_str(&name.to_ascii_lowercase());
        out.push(' ');
        files += 1;
    }
    out
}

fn classify_source(file_name: &str, metadata_sources: &str) -> (&'static str, &'static str) {
    let name = file_name.to_ascii_lowercase();
    let hint = format!("{name} {metadata_sources}");
    if hint.contains("inpop21a") {
        return ("INPOP21a numerical ephemeris", "INPOP21a");
    }
    if hint.contains("epm2021h") {
        return ("EPM2021H numerical ephemeris", "EPM2021H");
    }
    if hint.contains("epm2021") {
        return ("EPM2021 numerical ephemeris", "EPM2021");
    }
    const DE_SOURCES: [(&str, &str, &str); 15] = [
        ("de442s", "JPL DE442s numerical ephemeris", "JPL-DE442s"),
        ("de442", "JPL DE442 numerical ephemeris", "JPL-DE442"),
        ("de441", "JPL DE441 numerical ephemeris", "JPL-DE441"),
        ("de440s", "JPL DE440s numerical ephemeris", "JPL-DE440s"),
        ("de440", "JPL DE440 numerical ephemeris", "JPL-DE440"),
        ("de438", "JPL DE438 numerical ephemeris", "JPL-DE438"),
        ("de435", "JPL DE435 numerical ephemeris", "JPL-DE435"),
        ("de432s", "JPL DE432s numerical ephemeris", "JPL-DE432s"),
        ("de431", "JPL DE431 numerical ephemeris", "JPL-DE431"),
        ("de430", "JPL DE430 numerical ephemeris", "JPL-DE430"),
        ("de423", "JPL DE423 numerical ephemeris", "JPL-DE423"),
        ("de421", "JPL DE421 numerical ephemeris", "JPL-DE421"),
        ("de418", "JPL DE418 numerical ephemeris", "JPL-DE418"),
        ("de414", "JPL DE414 numerical ephemeris", "JPL-DE414"),
        ("de405", "JPL DE405 numerical ephemeris", "JPL-DE405"),
    ];
    for &(pattern, model, source) in &DE_SOURCES {
        if hint.contains(pattern) {
            return (model, source);
        }
    }
    if name == DEFAULT_FILE_NAME || hint.contains("jpl_de") {
        return ("JPL DE numerical ephemeris", "JPL-DE");
    }
    ("SPK numerical ephemeris", "SPK")
}

fn invalid_data(file: &'static str, message: &'static str) -> Error {
    Error::Data(CoreDataError::InvalidData {
        file: file.to_owned(),
        message: message.to_owned(),
    })
}

fn map_data_error(file: &str, error: OctantDataError) -> CoreDataError {
    match error {
        OctantDataError::ChecksumMismatch { .. } => CoreDataError::Checksum {
            file: file.to_owned(),
        },
        _ => CoreDataError::InvalidData {
            file: file.to_owned(),
            message: "container validation failed".to_owned(),
        },
    }
}

fn map_load_error(file: &str, error: LoadError) -> Error {
    match error {
        LoadError::Data(inner) => Error::Data(map_data_error(file, inner)),
        LoadError::FileNotFound { .. } => Error::Data(CoreDataError::NotFound {
            file: file.to_owned(),
        }),
        LoadError::EmptyFile { .. } => invalid_data_static(file, "data file is empty"),
        LoadError::InvalidFileName { .. } => invalid_data_static(file, "invalid data file name"),
        LoadError::NotAFile { .. } => Error::Data(CoreDataError::Io {
            message: "data path is not a regular file".to_owned(),
        }),
        LoadError::PathNotAllowed { .. } => Error::Data(CoreDataError::Io {
            message: "data path is outside the data directory".to_owned(),
        }),
        LoadError::SymlinkNotAllowed { .. } => Error::Data(CoreDataError::Io {
            message: "symbolic links are not allowed in the data directory".to_owned(),
        }),
        LoadError::SizeChanged { .. } | LoadError::ConcurrentModification { .. } => {
            Error::Data(CoreDataError::Io {
                message: "data file changed while opening".to_owned(),
            })
        }
        LoadError::TooLarge { .. } => Error::Data(CoreDataError::Io {
            message: "data file exceeds the size limit".to_owned(),
        }),
        LoadError::MmapFailed { .. } => Error::Data(CoreDataError::Io {
            message: "failed to map data file".to_owned(),
        }),
        LoadError::Io(_) => Error::Data(CoreDataError::Io {
            message: "failed to read data file".to_owned(),
        }),
        LoadError::DataDirNotSet | LoadError::DataDirRequiredForExplicitPath { .. } => {
            Error::Data(CoreDataError::Io {
                message: "data directory is required".to_owned(),
            })
        }
        _ => Error::Data(CoreDataError::Io {
            message: "failed to open data file".to_owned(),
        }),
    }
}

fn invalid_data_static(file: &str, message: &'static str) -> Error {
    Error::Data(CoreDataError::InvalidData {
        file: file.to_owned(),
        message: message.to_owned(),
    })
}

fn map_open_eval_error(file: &'static str, error: octant::jpl::EvalError) -> Error {
    match error {
        octant::jpl::EvalError::Container(inner) => Error::Data(map_data_error(file, inner)),
        _ => invalid_data(file, "numerical container validation failed"),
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

fn map_eval_error(
    body: Body,
    window: ValidityWindow,
    requested: JulianDate<Tdb>,
    error: octant::jpl::EvalError,
) -> EphemerisError {
    match error {
        octant::jpl::EvalError::UnsupportedBody { .. } => EphemerisError::UnsupportedBody {
            body,
            engine: ENGINE.to_owned(),
        },
        octant::jpl::EvalError::OutOfRange { .. } => out_of_validity(body, requested, window),
        octant::jpl::EvalError::LengthMismatch { expected, found } => {
            EphemerisError::LengthMismatch { expected, found }
        }
        octant::jpl::EvalError::Container(_) => backend("ephemeris data validation failed"),
        octant::jpl::EvalError::MissingSegment { .. } => {
            backend("requested ephemeris segment is missing")
        }
        octant::jpl::EvalError::UnsupportedFrame { .. } => {
            backend("unsupported numerical reference frame")
        }
        octant::jpl::EvalError::UnsupportedEncoding { .. } => {
            backend("unsupported numerical encoding")
        }
        octant::jpl::EvalError::NonFiniteTime => backend("invalid time argument"),
        octant::jpl::EvalError::InvalidRecord => backend("invalid numerical record"),
        _ => backend("ephemeris evaluation failed"),
    }
}

fn zero_state() -> octant::State<octant::Cartesian> {
    octant::State::new(
        octant::Cartesian::new(0.0, 0.0, 0.0),
        octant::Cartesian::new(0.0, 0.0, 0.0),
    )
}

/// Окно покрытия тела: сначала штатный `octant-jpl::Ephemeris::coverage`, а
/// при `None` — обход графа численных банков (нужен для INPOP21a/EPM2021, где
/// Земля хранится как `399→0`, а Луна как `301→399`, тогда как
/// `octant-jpl::coverage` ожидает `399→3` и `301→3`).
fn coverage_for_jpl_body(ephemeris: &JplEphemerisRef<'_>, jpl_body: JplBody) -> Option<(f64, f64)> {
    if let Some(coverage) = ephemeris.coverage(jpl_body) {
        return Some(coverage);
    }
    let targets: &[i32] = match jpl_body {
        JplBody::Sun => &[10],
        JplBody::Moon => &[301],
        JplBody::Earth => &[399],
        JplBody::Emb => &[3],
        JplBody::Mercury => &[199, 1],
        JplBody::Venus => &[299, 2],
        JplBody::Mars => &[499, 4],
        JplBody::Jupiter => &[599, 5],
        JplBody::Saturn => &[699, 6],
        JplBody::Uranus => &[799, 7],
        JplBody::Neptune => &[899, 8],
        JplBody::Pluto => &[999, 9],
        JplBody::MercuryBarycenter => &[1],
        JplBody::VenusBarycenter => &[2],
        JplBody::MarsBarycenter => &[4],
        JplBody::JupiterBarycenter => &[5],
        JplBody::SaturnBarycenter => &[6],
        JplBody::UranusBarycenter => &[7],
        JplBody::NeptuneBarycenter => &[8],
        JplBody::PlutoBarycenter => &[9],
        _ => return None,
    };
    let mut union: Option<(f64, f64)> = None;
    for &target in targets {
        if let Some((start, end)) = graph_coverage(ephemeris, target, 0) {
            union = Some(match union {
                None => (start, end),
                Some((current_start, current_end)) => {
                    (current_start.min(start), current_end.max(end))
                }
            });
        }
    }
    union
}

#[derive(Clone, Copy)]
struct GraphEdge {
    target: i32,
    center: i32,
    start: f64,
    end: f64,
}

fn graph_edges(ephemeris: &JplEphemerisRef<'_>) -> Vec<GraphEdge> {
    let mut edges: Vec<GraphEdge> = Vec::new();
    for segment in ephemeris.segments() {
        if segment.target == segment.center {
            continue;
        }
        if let Some(existing) = edges
            .iter_mut()
            .find(|edge| edge.target == segment.target && edge.center == segment.center)
        {
            existing.start = existing.start.min(segment.start_jd);
            existing.end = existing.end.max(segment.end_jd);
        } else {
            edges.push(GraphEdge {
                target: segment.target,
                center: segment.center,
                start: segment.start_jd,
                end: segment.end_jd,
            });
        }
    }
    edges
}

fn graph_coverage(ephemeris: &JplEphemerisRef<'_>, target: i32, center: i32) -> Option<(f64, f64)> {
    if target == center {
        return ephemeris.validity();
    }
    let edges = graph_edges(ephemeris);
    let mut visited = vec![center];
    let mut intervals = Vec::new();
    walk_graph(center, target, &edges, None, &mut visited, &mut intervals);
    let mut merged: Option<(f64, f64)> = None;
    for &(start, end) in &intervals {
        if !start.is_finite() || !end.is_finite() || start > end {
            continue;
        }
        merged = Some(match merged {
            None => (start, end),
            Some((current_start, current_end)) => (current_start.min(start), current_end.max(end)),
        });
    }
    merged
}

fn walk_graph(
    node: i32,
    goal: i32,
    edges: &[GraphEdge],
    window: Option<(f64, f64)>,
    visited: &mut Vec<i32>,
    intervals: &mut Vec<(f64, f64)>,
) {
    if node == goal {
        if let Some(window) = window {
            intervals.push(window);
        }
        return;
    }
    if visited.len() > 16 {
        return;
    }
    for edge in edges {
        let (next, edge_start, edge_end) = if edge.center == node {
            (edge.target, edge.start, edge.end)
        } else if edge.target == node {
            (edge.center, edge.start, edge.end)
        } else {
            continue;
        };
        if visited.contains(&next) {
            continue;
        }
        if !edge_start.is_finite() || !edge_end.is_finite() || edge_start > edge_end {
            continue;
        }
        let next_window = match window {
            None => (edge_start, edge_end),
            Some((current_start, current_end)) => {
                let start = current_start.max(edge_start);
                let end = current_end.min(edge_end);
                if start > end {
                    continue;
                }
                (start, end)
            }
        };
        visited.push(next);
        walk_graph(next, goal, edges, Some(next_window), visited, intervals);
        visited.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_validation_rejects_paths_and_other_extensions() {
        for valid in [
            "jpl_de.octant",
            "de440s.octant",
            "inpop21a.octant",
            "epm2021h.octant",
            "custom-name.octant",
        ] {
            assert!(validate_file_name(valid).is_ok(), "rejected {valid}");
        }
        for invalid in [
            "",
            ".",
            "..",
            "../vsop87e.octant",
            "dir/de440s.octant",
            "dir\\de440s.octant",
            "/tmp/de440s.octant",
            "de440s.bsp",
            "de440s",
            "de440s.octant.bak",
            "de440s\0.octant",
        ] {
            assert!(validate_file_name(invalid).is_err(), "accepted {invalid}");
        }
    }

    #[test]
    fn classification_uses_metadata_and_name() {
        assert_eq!(
            classify_source("jpl_de.octant", "de440s bsp "),
            ("JPL DE440s numerical ephemeris", "JPL-DE440s")
        );
        assert_eq!(
            classify_source("jpl_de.octant", "de440 bsp "),
            ("JPL DE440 numerical ephemeris", "JPL-DE440")
        );
        assert_eq!(
            classify_source("jpl_de.octant", "inpop21a_tdb_spice bsp "),
            ("INPOP21a numerical ephemeris", "INPOP21a")
        );
        assert_eq!(
            classify_source("epm2021h.octant", "epm2021h bsp "),
            ("EPM2021H numerical ephemeris", "EPM2021H")
        );
        assert_eq!(
            classify_source("epm2021.octant", ""),
            ("EPM2021 numerical ephemeris", "EPM2021")
        );
        assert_eq!(
            classify_source("de441.octant", ""),
            ("JPL DE441 numerical ephemeris", "JPL-DE441")
        );
        assert_eq!(
            classify_source("jpl_de.octant", ""),
            ("JPL DE numerical ephemeris", "JPL-DE")
        );
        assert_eq!(
            classify_source("custom.octant", ""),
            ("SPK numerical ephemeris", "SPK")
        );
    }

    #[test]
    fn metadata_extraction_reads_source_file_names() {
        let metadata = br#"{"sources":[{"file":"de440s.bsp","bytes":1},{"file":"x\\y.bsp"}]}"#;
        let text = metadata_source_text(Some(metadata));
        assert!(text.contains("de440s.bsp"));
        assert!(text.contains("x\\y.bsp"));
        assert!(metadata_source_text(None).is_empty());
        assert!(metadata_source_text(Some(&[0xff, 0xfe])).is_empty());
    }

    #[test]
    fn error_file_names_do_not_echo_arbitrary_input() {
        assert_eq!(error_file_name("de440s.octant"), "de440s.octant");
        assert_eq!(error_file_name("inpop21a.octant"), "inpop21a.octant");
        assert_eq!(error_file_name("secret/path.octant"), "numerical.octant");
    }
}

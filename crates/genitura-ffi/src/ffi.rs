//! Реализация C ABI и JSON-контракта `genitura-ffi`.
//!
//! Все `unsafe`-операции находятся в этом модуле и сопровождаются
//! комментариями `// SAFETY:`.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use genitura::{BirthData, Body, ChartOptions, NatalChart, Warning};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(any(feature = "octant", feature = "jpl"))]
use genitura::Error;
#[cfg(feature = "jpl")]
use genitura::JplEphemeris;
#[cfg(feature = "octant")]
use genitura::{BodyTheory, MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory};
#[cfg(any(feature = "octant", feature = "jpl"))]
use genitura_jpl::NumericalSource;

const SCHEMA_VERSION: u32 = 1;

/// Предельное представление ответа при невозможности сериализовать JSON
/// (на практике недостижимо, но гарантирует отсутствие паники через FFI).
const FALLBACK_ERROR_TEXT: &str = r#"{"schema_version":1,"ok":false,"error":{"kind":"internal_error","message":"failed to encode response"}}"#;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum TheoryName {
    Vsop87,
    Vsop2010,
    Vsop2013,
    Top2013,
    Top2010,
}

#[cfg(feature = "octant")]
impl TheoryName {
    const fn to_planet_theory(self) -> PlanetTheory {
        match self {
            Self::Vsop87 => PlanetTheory::Vsop87,
            Self::Vsop2010 => PlanetTheory::Vsop2010,
            Self::Vsop2013 => PlanetTheory::Vsop2013,
            Self::Top2013 => PlanetTheory::Top2013,
            Self::Top2010 => PlanetTheory::Top2010,
        }
    }
}

/// Синтаксически разобранная теория из поля `theories`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum TheorySpec {
    Vsop87,
    Vsop2010,
    Vsop2013,
    Top2013,
    Top2010,
    ElpMpp02Llr,
    ElpMpp02De405,
    Elp2000,
    Numerical(NumericalSpec),
}

/// Синтаксически разобранный численный источник из поля `theories`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum NumericalSpec {
    JplDe,
    De440,
    De440s,
    De441,
    De442,
    De442s,
    Inpop21a,
    Epm2021,
    Epm2021h,
    Named(String),
}

#[derive(Clone, Copy, Debug, Deserialize)]
enum MoonTheoryName {
    #[serde(rename = "elpmpp02_llr")]
    ElpMpp02Llr,
    #[serde(rename = "elpmpp02_de405")]
    ElpMpp02De405,
    #[serde(rename = "elp2000")]
    Elp2000,
}

#[cfg(feature = "octant")]
impl MoonTheoryName {
    const fn to_moon_theory(self) -> MoonTheory {
        match self {
            Self::ElpMpp02Llr => MoonTheory::ElpMpp02Llr,
            Self::ElpMpp02De405 => MoonTheory::ElpMpp02De405,
            Self::Elp2000 => MoonTheory::Elp2000,
        }
    }
}

/// Выбор численного эфемеридного backend'а (`"numerical"` в запросе).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(not(feature = "jpl"), allow(dead_code))]
struct NumericalRequest {
    source: String,
    #[serde(default)]
    file: Option<String>,
}

/// Разобранный запрос к `genitura_natal_chart_json`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(not(any(feature = "octant", feature = "jpl")), allow(dead_code))]
struct Request {
    schema_version: u32,
    birth: BirthData,
    #[serde(default)]
    data_dir: Option<PathBuf>,
    #[serde(default)]
    options: Option<ChartOptions>,
    #[serde(default)]
    use_vsop87_for_all_planets: bool,
    #[serde(default)]
    exclude_bodies: Vec<Body>,
    #[serde(default)]
    planet_theories: BTreeMap<Body, TheoryName>,
    #[serde(default)]
    moon_theory: Option<MoonTheoryName>,
    #[serde(default)]
    numerical: Option<NumericalRequest>,
}

/// Внутренняя ошибка, превращаемая в JSON-ответ `ok: false`.
struct ResponseError {
    kind: &'static str,
    message: String,
}

impl ResponseError {
    fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

#[derive(Serialize)]
struct SuccessResponse<'a> {
    schema_version: u32,
    ok: bool,
    chart: &'a NatalChart,
    warnings: &'a [Warning],
}

#[derive(Serialize)]
struct ErrorResponse<'a> {
    schema_version: u32,
    ok: bool,
    error: ErrorDetail<'a>,
}

#[derive(Serialize)]
struct ErrorDetail<'a> {
    kind: &'a str,
    message: &'a str,
}

fn invalid_request(message: impl Into<String>) -> ResponseError {
    ResponseError::new("invalid_request", message)
}

// SAFETY-комментарии к указателям:
// * `request_json` должен быть либо null, либо валидным указателем на
//   NUL-терминированную строку байтов, действительную на время вызова.
// * Возвращаемые указатели получены через `CString::into_raw` и должны быть
//   освобождены ровно один раз через `genitura_string_free`.
fn json_to_c_string(json: String) -> *mut c_char {
    match CString::new(json) {
        Ok(text) => text.into_raw(),
        Err(_) => fallback_response(),
    }
}

fn fallback_response() -> *mut c_char {
    CString::new(FALLBACK_ERROR_TEXT).map_or(std::ptr::null_mut(), CString::into_raw)
}

fn error_to_c_string(kind: &'static str, message: &str) -> *mut c_char {
    let response = ErrorResponse {
        schema_version: SCHEMA_VERSION,
        ok: false,
        error: ErrorDetail { kind, message },
    };
    match serde_json::to_string(&response) {
        Ok(json) => json_to_c_string(json),
        Err(_) => fallback_response(),
    }
}

fn catch_ffi<F>(action: F) -> *mut c_char
where
    F: FnOnce() -> *mut c_char,
{
    match panic::catch_unwind(AssertUnwindSafe(action)) {
        Ok(pointer) => pointer,
        Err(_) => error_to_c_string("panic", "panic during request processing"),
    }
}

/// Возвращает версию `genitura-ffi` в виде NUL-терминированной строки.
///
/// Вызывающий владеет указателем и обязан освободить его через
/// [`genitura_string_free`]. Функция возвращает `NULL` только при
/// невозможности сформировать строку (для статической версии недостижимо).
#[unsafe(no_mangle)]
pub extern "C" fn genitura_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION")).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Рассчитывает натальную карту по JSON-запросу и возвращает JSON-ответ.
///
/// Возвращаемая строка NUL-терминирована, принадлежит вызывающему и должна
/// быть освобождена через [`genitura_string_free`]. Функция не возвращает
/// `NULL` для валидного вызова: даже при `NULL`-указателе, ошибке UTF-8,
/// невалидном JSON, ошибке расчёта или панике возвращается JSON-ответ с
/// `"ok": false` (кроме `panic=abort`, который завершает процесс).
///
/// # Safety
///
/// `request_json` должен быть либо `NULL`, либо валидным указателем на
/// NUL-терминированную строку, действительную на всё время вызова.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn genitura_natal_chart_json(request_json: *const c_char) -> *mut c_char {
    catch_ffi(|| match build_response(request_json) {
        Ok(json) => json_to_c_string(json),
        Err(error) => error_to_c_string(error.kind, &error.message),
    })
}

/// Освобождает строку, полученную из [`genitura_version`] или
/// [`genitura_natal_chart_json`].
///
/// `NULL` допускается и игнорируется. Повторный вызов с уже освобождённым
/// указателем или указателем из другого источника — неопределённое поведение.
///
/// # Safety
///
/// `ptr` должен быть либо `NULL`, либо указателем, ранее возвращённым
/// функциями этого крейта и ещё не освобождённым.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn genitura_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: контракт функции гарантирует, что ptr получен из
    // CString::into_raw в этом крейте и не был освобождён ранее.
    unsafe {
        drop(CString::from_raw(ptr));
    }
}

fn build_response(request_json: *const c_char) -> Result<String, ResponseError> {
    if request_json.is_null() {
        return Err(ResponseError::new(
            "null_pointer",
            "request_json must not be null",
        ));
    }
    // SAFETY: вызывающий передал ненулевой указатель на NUL-терминированную
    // строку, действительную на время вызова (см. контракт функции).
    let bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
    let text = std::str::from_utf8(bytes)
        .map_err(|_| ResponseError::new("invalid_utf8", "request_json is not valid UTF-8"))?;
    build_response_from_str(text)
}

fn parse_body_name(name: &str) -> Option<Body> {
    match name {
        "Sun" => Some(Body::Sun),
        "Moon" => Some(Body::Moon),
        "Mercury" => Some(Body::Mercury),
        "Venus" => Some(Body::Venus),
        "Mars" => Some(Body::Mars),
        "Jupiter" => Some(Body::Jupiter),
        "Saturn" => Some(Body::Saturn),
        "Uranus" => Some(Body::Uranus),
        "Neptune" => Some(Body::Neptune),
        "Pluto" => Some(Body::Pluto),
        _ => None,
    }
}

fn is_valid_named_file(name: &str) -> bool {
    if name.is_empty() || name.contains('\0') || name.contains('/') || name.contains('\\') {
        return false;
    }
    let path = Path::new(name);
    let mut components = path.components();
    match (components.next(), components.next()) {
        (Some(std::path::Component::Normal(_)), None) => {}
        _ => return false,
    }
    path.extension().and_then(|extension| extension.to_str()) == Some("octant")
}

fn parse_theory_spec(name: &str) -> Result<TheorySpec, ResponseError> {
    let spec = match name {
        "vsop87" => TheorySpec::Vsop87,
        "vsop2010" => TheorySpec::Vsop2010,
        "vsop2013" => TheorySpec::Vsop2013,
        "top2010" => TheorySpec::Top2010,
        "top2013" => TheorySpec::Top2013,
        "elpmpp02_llr" => TheorySpec::ElpMpp02Llr,
        "elpmpp02_de405" => TheorySpec::ElpMpp02De405,
        "elp2000" => TheorySpec::Elp2000,
        "jpl_de" => TheorySpec::Numerical(NumericalSpec::JplDe),
        "de440s" => TheorySpec::Numerical(NumericalSpec::De440s),
        "de440" => TheorySpec::Numerical(NumericalSpec::De440),
        "de441" => TheorySpec::Numerical(NumericalSpec::De441),
        "de442s" => TheorySpec::Numerical(NumericalSpec::De442s),
        "de442" => TheorySpec::Numerical(NumericalSpec::De442),
        "inpop21a" => TheorySpec::Numerical(NumericalSpec::Inpop21a),
        "epm2021" => TheorySpec::Numerical(NumericalSpec::Epm2021),
        "epm2021h" => TheorySpec::Numerical(NumericalSpec::Epm2021h),
        _ => {
            let Some(file) = name.strip_prefix("named:") else {
                return Err(invalid_request(
                    "`theories` contains an unknown theory name",
                ));
            };
            if !is_valid_named_file(file) {
                return Err(invalid_request(
                    "`theories` contains an invalid `named:` file name",
                ));
            }
            TheorySpec::Numerical(NumericalSpec::Named(file.to_owned()))
        }
    };
    Ok(spec)
}

fn validate_theory_for_body(body: Body, theory: &TheorySpec) -> Result<(), ResponseError> {
    let allowed = matches!(theory, TheorySpec::Numerical(_))
        || match body {
            Body::Sun => matches!(theory, TheorySpec::Vsop87),
            Body::Moon => matches!(
                theory,
                TheorySpec::ElpMpp02Llr | TheorySpec::ElpMpp02De405 | TheorySpec::Elp2000
            ),
            Body::Mercury | Body::Venus | Body::Mars => matches!(
                theory,
                TheorySpec::Vsop87 | TheorySpec::Vsop2010 | TheorySpec::Vsop2013
            ),
            Body::Jupiter | Body::Saturn | Body::Uranus | Body::Neptune => matches!(
                theory,
                TheorySpec::Vsop87
                    | TheorySpec::Vsop2010
                    | TheorySpec::Vsop2013
                    | TheorySpec::Top2010
                    | TheorySpec::Top2013
            ),
            Body::Pluto => matches!(
                theory,
                TheorySpec::Vsop2010
                    | TheorySpec::Vsop2013
                    | TheorySpec::Top2010
                    | TheorySpec::Top2013
            ),
            _ => false,
        };
    if allowed {
        Ok(())
    } else {
        Err(invalid_request(
            "`theories` contains a theory that is not supported for the specified body",
        ))
    }
}

fn parse_theories_request(value: &Value) -> Result<Vec<(Body, TheorySpec)>, ResponseError> {
    let Some(object) = value.as_object() else {
        return Err(invalid_request("`theories` must be a JSON object"));
    };
    let mut entries = Vec::with_capacity(object.len());
    for (body_name, raw_theory) in object {
        let Some(body) = parse_body_name(body_name) else {
            return Err(invalid_request("`theories` contains an unknown body name"));
        };
        let Some(theory_name) = raw_theory.as_str() else {
            return Err(invalid_request(
                "`theories` values must be theory name strings",
            ));
        };
        let theory = parse_theory_spec(theory_name)?;
        validate_theory_for_body(body, &theory)?;
        entries.push((body, theory));
    }
    Ok(entries)
}

fn build_response_from_str(text: &str) -> Result<String, ResponseError> {
    let mut value: Value = serde_json::from_str(text)
        .map_err(|error| ResponseError::new("invalid_json", format!("invalid JSON: {error}")))?;
    let Some(object) = value.as_object() else {
        return Err(invalid_request("request must be a JSON object"));
    };
    match object.get("schema_version") {
        None => return Err(invalid_request("missing field `schema_version`")),
        Some(version) => match version.as_u64() {
            Some(1) => {}
            Some(other) => {
                return Err(ResponseError::new(
                    "unsupported_schema_version",
                    format!("unsupported schema_version {other}; expected 1"),
                ));
            }
            None => {
                return Err(invalid_request(
                    "schema_version must be an unsigned integer",
                ));
            }
        },
    }
    let theories = match object.get("theories") {
        Some(raw) => parse_theories_request(raw)?,
        None => Vec::new(),
    };
    if let Some(object) = value.as_object_mut() {
        object.remove("theories");
    }
    let request: Request = serde_json::from_value(value).map_err(|_| {
        // Сообщение стабильно и не эхоит имена полей/значения из запроса.
        invalid_request("invalid request: request does not match the JSON schema")
    })?;
    if request.schema_version != SCHEMA_VERSION {
        return Err(ResponseError::new(
            "unsupported_schema_version",
            format!(
                "unsupported schema_version {}; expected 1",
                request.schema_version
            ),
        ));
    }
    let data_dir = request
        .data_dir
        .as_deref()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| {
            ResponseError::new(
                "missing_data_dir",
                "data_dir is required to compute a chart",
            )
        })?;
    let chart = compute_chart(&request, &theories, data_dir)?;
    let response = SuccessResponse {
        schema_version: SCHEMA_VERSION,
        ok: true,
        chart: &chart,
        warnings: chart.warnings(),
    };
    serde_json::to_string(&response).map_err(|error| {
        ResponseError::new(
            "serialization_error",
            format!("failed to serialize response: {error}"),
        )
    })
}

fn compute_chart(
    request: &Request,
    theories: &[(Body, TheorySpec)],
    data_dir: &Path,
) -> Result<NatalChart, ResponseError> {
    let options = request.options.clone().unwrap_or_default();
    if let Some(numerical) = &request.numerical {
        if has_octant_configuration(request, theories) {
            return Err(invalid_request(
                "`numerical` cannot be combined with Octant-specific fields \
                 (use_vsop87_for_all_planets, exclude_bodies, planet_theories, moon_theory, theories)",
            ));
        }
        return compute_numerical_chart(request, numerical, data_dir, &options);
    }
    compute_octant_chart(request, theories, data_dir, &options)
}

fn has_octant_configuration(request: &Request, theories: &[(Body, TheorySpec)]) -> bool {
    request.use_vsop87_for_all_planets
        || !request.exclude_bodies.is_empty()
        || !request.planet_theories.is_empty()
        || request.moon_theory.is_some()
        || !theories.is_empty()
}

#[cfg(feature = "jpl")]
fn compute_numerical_chart(
    request: &Request,
    numerical: &NumericalRequest,
    data_dir: &Path,
    options: &ChartOptions,
) -> Result<NatalChart, ResponseError> {
    let source = parse_numerical_source(numerical)?;
    let ephemeris = JplEphemeris::open_source(data_dir, &source).map_err(map_jpl_open_error)?;
    NatalChart::compute(&ephemeris, &request.birth, options)
        .map_err(|error| ResponseError::new("calculation_error", error.to_string()))
}

#[cfg(not(feature = "jpl"))]
fn compute_numerical_chart(
    _request: &Request,
    _numerical: &NumericalRequest,
    _data_dir: &Path,
    _options: &ChartOptions,
) -> Result<NatalChart, ResponseError> {
    Err(ResponseError::new(
        "jpl_unavailable",
        "`numerical` ephemeris requires the `jpl` feature of genitura-ffi",
    ))
}

#[cfg(feature = "jpl")]
fn parse_numerical_source(numerical: &NumericalRequest) -> Result<NumericalSource, ResponseError> {
    const SOURCES: &str =
        "jpl_de, de440s, de440, de441, de442s, de442, inpop21a, epm2021, epm2021h, named";
    if numerical.source == "named" {
        let file = numerical.file.as_deref().ok_or_else(|| {
            invalid_request("`numerical.file` is required when `numerical.source` is `named`")
        })?;
        if file.is_empty() {
            return Err(invalid_request("`numerical.file` must not be empty"));
        }
        return Ok(NumericalSource::Named(file.to_owned()));
    }
    if numerical.file.is_some() {
        return Err(invalid_request(
            "`numerical.file` is only allowed when `numerical.source` is `named`",
        ));
    }
    let source = match numerical.source.as_str() {
        "jpl_de" => NumericalSource::JplDe,
        "de440s" => NumericalSource::De440s,
        "de440" => NumericalSource::De440,
        "de441" => NumericalSource::De441,
        "de442s" => NumericalSource::De442s,
        "de442" => NumericalSource::De442,
        "inpop21a" => NumericalSource::Inpop21a,
        "epm2021" => NumericalSource::Epm2021,
        "epm2021h" => NumericalSource::Epm2021h,
        _ => {
            return Err(invalid_request(format!(
                "unknown `numerical.source`; expected one of: {SOURCES}"
            )));
        }
    };
    Ok(source)
}

#[cfg(feature = "jpl")]
fn map_jpl_open_error(error: Error) -> ResponseError {
    match error {
        Error::Input(_) => invalid_request("invalid `numerical.file` name"),
        other => {
            // Адаптер genitura-jpl санитизирует ошибки загрузки: пути и
            // произвольные имена файлов в сообщение не попадают.
            ResponseError::new("data_error", other.to_string())
        }
    }
}

#[cfg(feature = "octant")]
fn spec_to_body_theory(spec: &TheorySpec) -> BodyTheory {
    match spec {
        TheorySpec::Vsop87 => BodyTheory::Vsop87,
        TheorySpec::Vsop2010 => BodyTheory::Vsop2010,
        TheorySpec::Vsop2013 => BodyTheory::Vsop2013,
        TheorySpec::Top2013 => BodyTheory::Top2013,
        TheorySpec::Top2010 => BodyTheory::Top2010,
        TheorySpec::ElpMpp02Llr => BodyTheory::ElpMpp02Llr,
        TheorySpec::ElpMpp02De405 => BodyTheory::ElpMpp02De405,
        TheorySpec::Elp2000 => BodyTheory::Elp2000,
        TheorySpec::Numerical(kind) => BodyTheory::Numerical(match kind {
            NumericalSpec::JplDe => NumericalSource::JplDe,
            NumericalSpec::De440 => NumericalSource::De440,
            NumericalSpec::De440s => NumericalSource::De440s,
            NumericalSpec::De441 => NumericalSource::De441,
            NumericalSpec::De442 => NumericalSource::De442,
            NumericalSpec::De442s => NumericalSource::De442s,
            NumericalSpec::Inpop21a => NumericalSource::Inpop21a,
            NumericalSpec::Epm2021 => NumericalSource::Epm2021,
            NumericalSpec::Epm2021h => NumericalSource::Epm2021h,
            NumericalSpec::Named(file) => NumericalSource::Named(file.clone()),
        }),
    }
}

#[cfg(feature = "octant")]
fn compute_octant_chart(
    request: &Request,
    theories: &[(Body, TheorySpec)],
    data_dir: &Path,
    options: &ChartOptions,
) -> Result<NatalChart, ResponseError> {
    const VSOP87_PLANETS: [Body; 7] = [
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ];

    let mut config = OctantConfig::default();
    if request.use_vsop87_for_all_planets {
        for body in VSOP87_PLANETS {
            config
                .set_theory(body, PlanetTheory::Vsop87)
                .map_err(map_config_error)?;
        }
    }
    for (&body, theory) in &request.planet_theories {
        config
            .set_theory(body, theory.to_planet_theory())
            .map_err(map_config_error)?;
    }
    if let Some(moon_theory) = request.moon_theory {
        config.set_moon_theory(moon_theory.to_moon_theory());
    }
    for &body in &request.exclude_bodies {
        config.set_without_body(body).map_err(map_config_error)?;
    }
    for (body, theory) in theories {
        config
            .set_body_theory(*body, spec_to_body_theory(theory))
            .map_err(map_config_error)?;
    }

    let ephemeris =
        OctantEphemeris::open_with_config(data_dir, &config).map_err(|error| match error {
            Error::Input(_) => invalid_request("invalid Octant configuration"),
            // Display у Error не содержит путь data_dir (адаптер Octant
            // санитизирует ошибки загрузки данных).
            other => ResponseError::new("data_error", other.to_string()),
        })?;
    NatalChart::compute(&ephemeris, &request.birth, options)
        .map_err(|error| ResponseError::new("calculation_error", error.to_string()))
}

#[cfg(not(feature = "octant"))]
fn compute_octant_chart(
    _request: &Request,
    _theories: &[(Body, TheorySpec)],
    _data_dir: &Path,
    _options: &ChartOptions,
) -> Result<NatalChart, ResponseError> {
    Err(ResponseError::new(
        "octant_unavailable",
        "chart calculation requires the `octant` feature of genitura-ffi",
    ))
}

#[cfg(feature = "octant")]
fn map_config_error(error: Error) -> ResponseError {
    invalid_request(format!("invalid Octant configuration: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_is_caught_and_returned_as_json_error() {
        let pointer = catch_ffi(|| panic!("simulated panic"));
        assert!(!pointer.is_null());
        // SAFETY: pointer returned by catch_ffi is a valid allocated C string.
        let text = unsafe { CStr::from_ptr(pointer) }
            .to_str()
            .expect("error response is UTF-8")
            .to_owned();
        // SAFETY: pointer was returned by catch_ffi and is freed once.
        unsafe { genitura_string_free(pointer) };
        let value: Value = serde_json::from_str(&text).expect("error response is JSON");
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["ok"], false);
        assert_eq!(value["error"]["kind"], "panic");
    }

    #[test]
    fn null_free_is_noop() {
        // SAFETY: NULL is explicitly accepted and ignored by the contract.
        unsafe { genitura_string_free(std::ptr::null_mut()) };
    }
}

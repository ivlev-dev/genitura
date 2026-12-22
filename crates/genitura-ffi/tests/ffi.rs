//! Интеграционные тесты C ABI `genitura-ffi`.
//!
//! Тесты вызывают экспортированные `extern "C"` функции напрямую из Rust.
//! Успешный расчёт на vendor-данных Octant не требует `GENITURA_TEST_DATA_DIR`:
//! `vsop87e.octant` и `elp82b.octant` копируются во временный каталог, а в
//! запросе явно выбирается `"moon_theory": "elp2000"`. Дефолтная луна
//! ELP/MPP02 (LLR) проверяется только при наличии локальных данных.

// Тестовый крейт вызывает C ABI и проверяет сырые указатели, как это делает C.
#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char};
#[cfg(feature = "octant")]
use std::fs;
use std::path::Path;
#[cfg(any(feature = "octant", feature = "jpl"))]
use std::path::PathBuf;
#[cfg(feature = "octant")]
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use genitura::prelude::*;
use genitura_ffi::{genitura_natal_chart_json, genitura_string_free, genitura_version};
use serde_json::{Value, json};

#[cfg(feature = "octant")]
struct TempDataDir {
    path: PathBuf,
}

#[cfg(feature = "octant")]
impl TempDataDir {
    fn empty() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-ffi-test-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temporary data directory");
        Self { path }
    }

    fn copy_file(&self, source: &Path, target_name: &str) {
        fs::copy(source, self.path.join(target_name)).expect("copy Octant data file");
    }

    fn vendor_octant() -> Self {
        let dir = Self::empty();
        let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let files = [
            (
                "vendor/octant/data/vsop87/octant/vsop87e.octant",
                "vsop87e.octant",
            ),
            (
                "vendor/octant/data/elp82b/octant/elp82b.octant",
                "elp82b.octant",
            ),
        ];
        for (source, target) in files {
            dir.copy_file(&workspace_root.join(source), target);
        }
        dir
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(feature = "octant")]
impl Drop for TempDataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn sample_birth_value() -> Value {
    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil datetime");
    let observer = Observer::new(
        GeographicLatitude::from_degrees(51.5).expect("latitude"),
        GeographicLongitude::from_degrees(0.0).expect("longitude"),
        0.0,
    )
    .expect("observer");
    let birth = BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer)
        .build()
        .expect("birth data");
    serde_json::to_value(&birth).expect("birth data JSON")
}

fn base_request(data_dir: Option<&Path>) -> Value {
    let mut request = serde_json::Map::new();
    request.insert("schema_version".to_owned(), json!(1));
    request.insert("birth".to_owned(), sample_birth_value());
    if let Some(path) = data_dir {
        request.insert(
            "data_dir".to_owned(),
            json!(path.to_string_lossy().into_owned()),
        );
    }
    Value::Object(request)
}

fn call_raw(pointer: *const c_char) -> Value {
    // SAFETY: pointer either NULL or points to a valid NUL-terminated string
    // created by the test helpers below.
    let response_pointer = unsafe { genitura_natal_chart_json(pointer) };
    assert!(
        !response_pointer.is_null(),
        "FFI must return a non-null response pointer"
    );
    // SAFETY: response_pointer возвращён genitura_natal_chart_json и
    // действителен до вызова genitura_string_free.
    let text = unsafe { CStr::from_ptr(response_pointer) }
        .to_str()
        .expect("response must be valid UTF-8")
        .to_owned();
    // SAFETY: response_pointer was returned by the FFI and is freed once.
    unsafe { genitura_string_free(response_pointer) };
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("response is not valid JSON ({error}): {text}"))
}

fn call(request: &Value) -> Value {
    let text = serde_json::to_string(request).expect("serialize request");
    let c_text = CString::new(text).expect("request has no NUL bytes");
    call_raw(c_text.as_ptr())
}

fn assert_error(response: &Value, expected_kind: &str) {
    assert_eq!(response["schema_version"], json!(1));
    assert_eq!(response["ok"], json!(false), "{response}");
    assert_eq!(
        response["error"]["kind"],
        json!(expected_kind),
        "{response}"
    );
    assert!(
        response["error"]["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty()),
        "{response}"
    );
    assert!(response.get("chart").is_none());
}

#[test]
fn version_roundtrip_and_null_free() {
    let pointer = genitura_version();
    assert!(!pointer.is_null());
    // SAFETY: pointer возвращён genitura_version и действителен до free.
    let version = unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .expect("version is UTF-8")
        .to_owned();
    // SAFETY: pointer was returned by genitura_version and is freed once.
    unsafe { genitura_string_free(pointer) };
    assert_eq!(version, env!("CARGO_PKG_VERSION"));

    // SAFETY: NULL is explicitly accepted and ignored by the contract.
    unsafe { genitura_string_free(std::ptr::null_mut()) };
}

#[test]
fn null_pointer_returns_json_error() {
    let response = call_raw(std::ptr::null());
    assert_error(&response, "null_pointer");
}

#[test]
fn invalid_utf8_returns_json_error() {
    let bytes = b"{\"schema_version\":1,\"birth\":\"\xff\"}\0";
    let response = call_raw(bytes.as_ptr().cast::<c_char>());
    assert_error(&response, "invalid_utf8");
}

#[test]
fn invalid_json_returns_json_error() {
    let response = call_raw(c"not json".as_ptr());
    assert_error(&response, "invalid_json");
}

#[test]
fn schema_version_is_validated() {
    let mut request = base_request(None);
    request["schema_version"] = json!(2);
    assert_error(&call(&request), "unsupported_schema_version");

    let mut request = base_request(None);
    request["schema_version"] = json!("1");
    assert_error(&call(&request), "invalid_request");

    let mut request = base_request(None);
    request.as_object_mut().unwrap().remove("schema_version");
    assert_error(&call(&request), "invalid_request");
}

#[test]
fn request_shape_and_fields_are_validated() {
    assert_error(&call(&json!([1, 2, 3])), "invalid_request");

    let mut request = base_request(None);
    request["unknown_field"] = json!(true);
    assert_error(&call(&request), "invalid_request");

    let mut request = base_request(None);
    request["birth"] = json!({"schema_version": 1});
    assert_error(&call(&request), "invalid_request");

    let mut request = base_request(None);
    request["options"] = json!({"unknown": true});
    assert_error(&call(&request), "invalid_request");
}

#[test]
fn missing_data_dir_returns_error() {
    assert_error(&call(&base_request(None)), "missing_data_dir");

    let mut request = base_request(None);
    request["data_dir"] = json!("");
    assert_error(&call(&request), "missing_data_dir");
}

#[test]
fn nonexistent_data_dir_returns_sanitized_error() {
    let missing = Path::new("/genitura-ffi/does/not/exist");
    let response = call(&base_request(Some(missing)));
    #[cfg(feature = "octant")]
    {
        assert_error(&response, "data_error");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("genitura-ffi/does/not/exist"),
            "error must not echo data_dir: {message}"
        );
    }
    #[cfg(not(feature = "octant"))]
    assert_error(&response, "octant_unavailable");
}

#[test]
fn invalid_octant_config_is_rejected_before_opening_data() {
    let missing = Path::new("/genitura-ffi/does/not/exist");
    let mut request = base_request(Some(missing));
    request["planet_theories"] = json!({"Pluto": "vsop87"});
    #[cfg(feature = "octant")]
    {
        let response = call(&request);
        assert_error(&response, "invalid_request");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(!message.contains("genitura-ffi/does/not/exist"));
    }
    #[cfg(not(feature = "octant"))]
    assert_error(&call(&request), "octant_unavailable");
}

#[test]
fn unknown_body_or_theory_is_rejected() {
    let mut request = base_request(None);
    request["planet_theories"] = json!({"Mercury": "vsop87"});
    assert_error(&call(&request), "missing_data_dir");

    let mut request = base_request(Some(Path::new("/genitura-ffi/does/not/exist")));
    request["exclude_bodies"] = json!(["NotABody"]);
    assert_error(&call(&request), "invalid_request");

    let mut request = base_request(Some(Path::new("/genitura-ffi/does/not/exist")));
    request["planet_theories"] = json!({"Mercury": "not-a-theory"});
    assert_error(&call(&request), "invalid_request");
}

#[test]
fn unknown_moon_theory_is_rejected() {
    let mut request = base_request(Some(Path::new("/genitura-ffi/does/not/exist")));
    request["moon_theory"] = json!("not-a-moon-theory");
    assert_error(&call(&request), "invalid_request");

    let mut request = base_request(Some(Path::new("/genitura-ffi/does/not/exist")));
    request["moon_theory"] = json!(1);
    assert_error(&call(&request), "invalid_request");
}

#[test]
fn theories_validation_rejects_invalid_input_without_echo() {
    let missing = Path::new("/genitura-ffi/does/not/exist");

    for theories in [json!(null), json!([]), json!("vsop87"), json!(1)] {
        let mut request = base_request(Some(missing));
        request["theories"] = theories;
        let response = call(&request);
        assert_error(&response, "invalid_request");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("genitura-ffi"),
            "error must not echo data_dir: {message}"
        );
    }

    let bad_entries = [
        ("NotABody", json!({"NotABody": "vsop87"})),
        ("warp_drive", json!({"Sun": "warp_drive"})),
        ("nested", json!({"Sun": {"nested": true}})),
        ("vsop2013", json!({"Moon": "vsop2013"})),
        ("vsop87", json!({"Moon": "vsop87"})),
        ("top2013", json!({"Mars": "top2013"})),
        ("top2010", json!({"Mars": "top2010"})),
        ("elpmpp02_llr", json!({"Sun": "elpmpp02_llr"})),
        ("elp2000", json!({"Sun": "elp2000"})),
        ("vsop87", json!({"Pluto": "vsop87"})),
        ("vsop2013", json!({"Sun": "vsop2013"})),
        ("top2013", json!({"Sun": "top2013"})),
        ("elp2000", json!({"Mercury": "elp2000"})),
        ("top2010", json!({"Mercury": "top2010"})),
        ("evil", json!({"Sun": "named:../evil"})),
        ("passwd", json!({"Sun": "named:/etc/passwd"})),
        ("foo.txt", json!({"Sun": "named:foo.txt"})),
        ("a/b", json!({"Sun": "named:a/b.octant"})),
        ("evil\\bar", json!({"Sun": "named:evil\\bar.octant"})),
    ];
    for (forbidden, theories) in bad_entries {
        let mut request = base_request(Some(missing));
        request["theories"] = theories;
        let response = call(&request);
        assert_error(&response, "invalid_request");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains(forbidden),
            "error must not echo input ({forbidden}): {message}"
        );
        assert!(
            !message.contains("genitura-ffi"),
            "error must not echo data_dir: {message}"
        );
    }

    for theories in [
        json!({"Sun": 1}),
        json!({"Sun": null}),
        json!({"Sun": ["vsop87"]}),
        json!({"Sun": "named:"}),
        json!({"Sun": "named:."}),
        json!({"Sun": "named:.."}),
        json!({"Sun": "named:"}),
    ] {
        let mut request = base_request(Some(missing));
        request["theories"] = theories;
        assert_error(&call(&request), "invalid_request");
    }
}

#[test]
fn theories_conflicts_with_numerical_and_requires_octant_feature() {
    let missing = Path::new("/genitura-ffi/does/not/exist");

    let mut request = base_request(Some(missing));
    request["numerical"] = json!({"source": "de440s"});
    request["theories"] = json!({"Sun": "vsop87"});
    let response = call(&request);
    assert_error(&response, "invalid_request");
    let message = response["error"]["message"].as_str().unwrap();
    assert!(
        !message.contains("genitura-ffi"),
        "error must not echo data_dir: {message}"
    );

    // Пустой объект theories не конфликтует с numerical.
    let mut empty = base_request(Some(missing));
    empty["numerical"] = json!({"source": "de440s"});
    empty["theories"] = json!({});
    let response = call(&empty);
    #[cfg(feature = "jpl")]
    assert_error(&response, "data_error");
    #[cfg(not(feature = "jpl"))]
    assert_error(&response, "jpl_unavailable");

    // Валидные theories без фичи octant дают octant_unavailable; с фичей —
    // доходят до открытия данных (data_error на несуществующем каталоге).
    let mut request = base_request(Some(missing));
    request["theories"] = json!({"Sun": "vsop87"});
    let response = call(&request);
    #[cfg(feature = "octant")]
    assert_error(&response, "data_error");
    #[cfg(not(feature = "octant"))]
    assert_error(&response, "octant_unavailable");
}

#[cfg(all(feature = "octant", not(feature = "jpl")))]
#[test]
fn per_body_numerical_theories_do_not_require_jpl_feature() {
    let mut request = base_request(Some(Path::new("/genitura-ffi/does/not/exist")));
    request["theories"] = json!({"Sun": "de440s", "Moon": "named:de440s.octant"});
    let response = call(&request);
    assert_error(&response, "data_error");
}

#[test]
fn concurrent_calls_have_no_shared_state() {
    let handles: Vec<_> = (0..4)
        .map(|_| {
            thread::spawn(|| {
                let pointer = genitura_version();
                assert!(!pointer.is_null());
                // SAFETY: pointer returned by genitura_version.
                let version = unsafe { CStr::from_ptr(pointer) }
                    .to_str()
                    .expect("version is UTF-8")
                    .to_owned();
                // SAFETY: pointer was returned by genitura_version and is freed once.
                unsafe { genitura_string_free(pointer) };
                assert_eq!(version, env!("CARGO_PKG_VERSION"));

                let response = call_raw(std::ptr::null());
                assert_error(&response, "null_pointer");
            })
        })
        .collect();
    for handle in handles {
        handle.join().expect("worker thread must not panic");
    }
}

#[cfg(feature = "octant")]
#[test]
fn natal_chart_json_with_vendor_vsop87_data() {
    let data = TempDataDir::vendor_octant();
    let mut request = base_request(Some(data.path()));
    request["use_vsop87_for_all_planets"] = json!(true);
    request["exclude_bodies"] = json!(["Pluto"]);
    request["moon_theory"] = json!("elp2000");
    let response = call(&request);
    assert_eq!(response["schema_version"], json!(1));
    assert_eq!(response["ok"], json!(true), "{response}");
    assert!(response.get("error").is_none());
    assert!(response["warnings"].is_array());
    let chart_value = response["chart"].clone();
    assert_eq!(chart_value["schema_version"], json!(1));
    assert_eq!(chart_value["warnings"], response["warnings"]);
    let chart: NatalChart = serde_json::from_value(chart_value).expect("chart JSON deserializes");
    assert!(chart.position(ChartPoint::Body(Body::Sun)).is_some());
    assert!(chart.position(ChartPoint::Body(Body::Moon)).is_some());
    assert_eq!(chart.provenance().engine().engine(), "octant");

    let mut explicit = base_request(Some(data.path()));
    explicit["exclude_bodies"] = json!(["Pluto"]);
    explicit["moon_theory"] = json!("elp2000");
    explicit["planet_theories"] = json!({
        "Mercury": "vsop87",
        "Venus": "vsop87",
        "Mars": "vsop87",
        "Jupiter": "vsop87",
        "Saturn": "vsop87",
        "Uranus": "vsop87",
        "Neptune": "vsop87"
    });
    let explicit_response = call(&explicit);
    assert_eq!(explicit_response["ok"], json!(true), "{explicit_response}");
    assert_eq!(
        explicit_response["chart"]["positions"],
        response["chart"]["positions"]
    );
}

#[cfg(feature = "octant")]
fn sample_birth() -> BirthData {
    serde_json::from_value(sample_birth_value()).expect("sample birth data")
}

#[cfg(feature = "octant")]
fn request_with_points(data_dir: &Path, bodies: &[Body]) -> Value {
    let mut request = base_request(Some(data_dir));
    let mut options = serde_json::to_value(ChartOptions::default()).expect("serialize options");
    options["points"] = Value::Array(bodies.iter().map(|body| json!({"Body": body})).collect());
    request["options"] = options;
    request
}

#[cfg(feature = "octant")]
fn options_from_request(request: &Value) -> ChartOptions {
    serde_json::from_value(request["options"].clone()).expect("request options")
}

#[cfg(feature = "octant")]
fn assert_valid_octant_chart(response: &Value) -> NatalChart {
    assert_eq!(response["schema_version"], json!(1));
    assert_eq!(response["ok"], json!(true), "{response}");
    assert!(response.get("error").is_none());
    assert!(response["warnings"].is_array());
    let chart: NatalChart =
        serde_json::from_value(response["chart"].clone()).expect("chart JSON deserializes");
    assert_eq!(chart.provenance().engine().engine(), "octant");
    let positions = response["chart"]["positions"]
        .as_array()
        .expect("chart positions array");
    assert!(!positions.is_empty());
    for position in positions {
        let longitude = position["longitude"]
            .as_f64()
            .expect("position longitude number");
        assert!(
            longitude.is_finite() && (0.0..360.0).contains(&longitude),
            "invalid longitude: {longitude}"
        );
    }
    chart
}

#[cfg(feature = "octant")]
#[test]
fn theories_mixed_per_body_on_local_data() {
    let required = [
        "vsop87e.octant",
        "elpmpp02-de405.octant",
        "vsop2010.octant",
        "vsop2013.octant",
        "top2010.octant",
        "top2013.octant",
    ];
    let Some(data_dir) = local_octant_data_with(&required) else {
        return;
    };
    let theories = json!({
        "Sun": "vsop87",
        "Moon": "elpmpp02_de405",
        "Mercury": "vsop2010",
        "Venus": "vsop2013",
        "Mars": "vsop87",
        "Jupiter": "top2010",
        "Saturn": "top2013",
        "Uranus": "vsop2013",
        "Neptune": "top2013",
        "Pluto": "top2010"
    });
    let mut request = base_request(Some(&data_dir));
    request["theories"] = theories;
    let response = call(&request);
    let chart = assert_valid_octant_chart(&response);
    assert_eq!(
        chart.provenance().engine().model(),
        "VSOP87E+configured per-body theories"
    );

    let expected = [
        (Body::Sun, BodyTheory::Vsop87),
        (Body::Moon, BodyTheory::ElpMpp02De405),
        (Body::Mercury, BodyTheory::Vsop2010),
        (Body::Venus, BodyTheory::Vsop2013),
        (Body::Mars, BodyTheory::Vsop87),
        (Body::Jupiter, BodyTheory::Top2010),
        (Body::Saturn, BodyTheory::Top2013),
        (Body::Uranus, BodyTheory::Vsop2013),
        (Body::Neptune, BodyTheory::Top2013),
        (Body::Pluto, BodyTheory::Top2010),
    ];
    let mut config = OctantConfig::default();
    for (body, theory) in expected {
        config
            .set_body_theory(body, theory)
            .expect("valid per-body theory");
    }
    let ephemeris =
        OctantEphemeris::open_with_config(&data_dir, &config).expect("open configured Octant");
    let expected_chart = NatalChart::compute(&ephemeris, &sample_birth(), &ChartOptions::default())
        .expect("compute reference chart");
    assert_eq!(
        response["chart"],
        serde_json::to_value(&expected_chart).expect("serialize reference chart")
    );
}

#[cfg(feature = "octant")]
#[test]
fn theories_legacy_precedence_and_reenable_excluded_body() {
    let required = [
        "vsop87e.octant",
        "elpmpp02-llr.octant",
        "vsop2013.octant",
        "top2013.octant",
    ];
    let Some(data_dir) = local_octant_data_with(&required) else {
        return;
    };
    let default_response = call(&request_with_points(&data_dir, &[Body::Mercury]));
    assert_valid_octant_chart(&default_response);

    // planet_theories Mercury=vsop87 переопределяется theories Mercury=vsop2013.
    let mut legacy = request_with_points(&data_dir, &[Body::Mercury]);
    legacy["planet_theories"] = json!({"Mercury": "vsop87"});
    let legacy_response = call(&legacy);
    assert_valid_octant_chart(&legacy_response);
    assert_ne!(
        legacy_response["chart"]["positions"],
        default_response["chart"]["positions"]
    );

    let mut overridden = legacy.clone();
    overridden["theories"] = json!({"Mercury": "vsop2013"});
    let overridden_response = call(&overridden);
    assert_valid_octant_chart(&overridden_response);
    assert_eq!(overridden_response["chart"], default_response["chart"]);

    // theories переопределяет и moon_theory.
    let default_moon = call(&request_with_points(&data_dir, &[Body::Moon]));
    assert_valid_octant_chart(&default_moon);
    let mut moon = request_with_points(&data_dir, &[Body::Moon]);
    moon["moon_theory"] = json!("elp2000");
    moon["theories"] = json!({"Moon": "elpmpp02_llr"});
    let moon_response = call(&moon);
    assert_valid_octant_chart(&moon_response);
    assert_eq!(moon_response["chart"], default_moon["chart"]);

    // theories применяется после exclude_bodies и снова включает тело.
    let mut reenable = request_with_points(&data_dir, &[Body::Mars]);
    reenable["exclude_bodies"] = json!(["Mars"]);
    reenable["theories"] = json!({"Mars": "vsop87"});
    let reenable_response = call(&reenable);
    assert_valid_octant_chart(&reenable_response);
    let config = OctantConfig::default()
        .with_body_theory(Body::Mars, BodyTheory::Vsop87)
        .expect("valid Mars theory");
    let ephemeris =
        OctantEphemeris::open_with_config(&data_dir, &config).expect("open configured Octant");
    let expected_chart = NatalChart::compute(
        &ephemeris,
        &sample_birth(),
        &options_from_request(&reenable),
    )
    .expect("compute reference chart");
    assert_eq!(
        reenable_response["chart"],
        serde_json::to_value(&expected_chart).expect("serialize reference chart")
    );
}

#[cfg(feature = "octant")]
#[test]
fn theories_empty_object_matches_default() {
    let required = [
        "vsop87e.octant",
        "elpmpp02-llr.octant",
        "vsop2013.octant",
        "top2013.octant",
    ];
    let Some(data_dir) = local_octant_data_with(&required) else {
        return;
    };
    let default_response = call(&request_with_points(&data_dir, &[Body::Sun, Body::Mercury]));
    assert_valid_octant_chart(&default_response);
    let mut empty = request_with_points(&data_dir, &[Body::Sun, Body::Mercury]);
    empty["theories"] = json!({});
    let response = call(&empty);
    assert_valid_octant_chart(&response);
    assert_eq!(response["chart"], default_response["chart"]);
}

#[cfg(feature = "octant")]
#[test]
fn theories_per_body_numerical_and_named_on_local_data() {
    let required = [
        "vsop87e.octant",
        "vsop2013.octant",
        "top2013.octant",
        "de440s.octant",
    ];
    let Some(data_dir) = local_octant_data_with(&required) else {
        return;
    };
    let bodies = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Mars,
        Body::Jupiter,
    ];
    let mut request = request_with_points(&data_dir, &bodies);
    request["theories"] = json!({
        "Sun": "de440s",
        "Mars": "de440s",
        "Moon": "de440s",
        "Mercury": "vsop2013",
        "Jupiter": "top2013"
    });
    let response = call(&request);
    let chart = assert_valid_octant_chart(&response);
    assert_eq!(
        chart.provenance().engine().model(),
        "VSOP87E+configured per-body theories"
    );

    let mut named = request_with_points(&data_dir, &bodies);
    named["theories"] = json!({
        "Sun": "named:de440s.octant",
        "Mars": "named:de440s.octant",
        "Moon": "named:de440s.octant",
        "Mercury": "vsop2013",
        "Jupiter": "top2013"
    });
    let named_response = call(&named);
    assert_valid_octant_chart(&named_response);
    assert_eq!(named_response["chart"], response["chart"]);

    // Отсутствующий named-файл даёт data_error без эха имени и пути.
    let data = TempDataDir::vendor_octant();
    let mut missing_named = base_request(Some(data.path()));
    missing_named["theories"] = json!({
        "Sun": "named:missing.octant",
        "Moon": "named:missing.octant",
        "Mercury": "named:missing.octant",
        "Venus": "named:missing.octant",
        "Mars": "named:missing.octant",
        "Jupiter": "named:missing.octant",
        "Saturn": "named:missing.octant",
        "Uranus": "named:missing.octant",
        "Neptune": "named:missing.octant",
        "Pluto": "named:missing.octant"
    });
    let missing_response = call(&missing_named);
    assert_error(&missing_response, "data_error");
    let message = missing_response["error"]["message"].as_str().unwrap();
    assert!(
        !message.contains("missing.octant"),
        "error must not echo named file: {message}"
    );
    assert!(
        !message.contains("genitura-ffi-test"),
        "error must not echo data_dir: {message}"
    );
}

#[cfg(feature = "octant")]
#[test]
fn theories_per_body_inpop21a_when_available() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let inpop_path = std::env::var_os("GENITURA_TEST_INPOP21A_DIR")
        .map(|dir| PathBuf::from(dir).join("inpop21a.octant"))
        .filter(|path| path.is_file())
        .or_else(|| {
            [
                PathBuf::from("/tmp/opencode/inpop21a.octant"),
                workspace_root.join("local-data/octant/inpop21a.octant"),
            ]
            .into_iter()
            .find(|path| path.is_file())
        });
    let Some(inpop_path) = inpop_path else {
        eprintln!("skipping: inpop21a.octant is not available");
        return;
    };
    let data = TempDataDir::empty();
    data.copy_file(
        &workspace_root.join("vendor/octant/data/vsop87/octant/vsop87e.octant"),
        "vsop87e.octant",
    );
    data.copy_file(&inpop_path, "inpop21a.octant");

    let mut request = request_with_points(data.path(), &[Body::Sun, Body::Moon, Body::Mars]);
    request["exclude_bodies"] = json!(["Pluto"]);
    request["theories"] = json!({
        "Sun": "inpop21a",
        "Moon": "inpop21a",
        "Mercury": "vsop87",
        "Venus": "vsop87",
        "Mars": "vsop87",
        "Jupiter": "vsop87",
        "Saturn": "vsop87",
        "Uranus": "vsop87",
        "Neptune": "vsop87"
    });
    let response = call(&request);
    assert_valid_octant_chart(&response);
}

#[cfg(feature = "octant")]
#[test]
fn legacy_planet_theories_accepts_top2010_on_local_data() {
    let required = [
        "vsop87e.octant",
        "elpmpp02-llr.octant",
        "vsop2013.octant",
        "top2010.octant",
        "top2013.octant",
    ];
    let Some(data_dir) = local_octant_data_with(&required) else {
        return;
    };
    let mut request = request_with_points(&data_dir, &[Body::Jupiter]);
    request["planet_theories"] = json!({"Jupiter": "top2010"});
    let response = call(&request);
    assert_valid_octant_chart(&response);
}

#[cfg(feature = "octant")]
#[test]
fn natal_chart_json_default_moon_is_elp_mpp02_when_data_available() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data_dir = std::env::var_os("GENITURA_TEST_DATA_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .or_else(|| {
            let local = workspace_root.join("local-data/octant");
            local.is_dir().then_some(local)
        });
    let Some(data_dir) = data_dir else {
        eprintln!("skipping: GENITURA_TEST_DATA_DIR/local-data is not available");
        return;
    };
    let required = [
        "vsop87e.octant",
        "elpmpp02-llr.octant",
        "vsop2013.octant",
        "top2013.octant",
    ];
    if let Some(missing) = required.iter().find(|name| !data_dir.join(name).is_file()) {
        eprintln!(
            "skipping: {} does not contain {missing}",
            data_dir.display()
        );
        return;
    }
    let response = call(&base_request(Some(&data_dir)));
    assert_eq!(response["ok"], json!(true), "{response}");
    let chart: NatalChart =
        serde_json::from_value(response["chart"].clone()).expect("chart JSON deserializes");
    assert_eq!(chart.provenance().engine().engine(), "octant");
    assert!(
        chart
            .provenance()
            .engine()
            .model()
            .contains("ELP/MPP02(LLR)"),
        "unexpected default model: {}",
        chart.provenance().engine().model()
    );
    assert!(chart.position(ChartPoint::Body(Body::Moon)).is_some());
}

#[cfg(feature = "octant")]
#[test]
fn natal_chart_json_with_default_config_from_env() {
    let Some(data_dir) = std::env::var_os("GENITURA_TEST_DATA_DIR") else {
        eprintln!("skipping: GENITURA_TEST_DATA_DIR is not set");
        return;
    };
    let path = PathBuf::from(data_dir);
    if !path.is_dir() {
        eprintln!("skipping: GENITURA_TEST_DATA_DIR does not point to a directory");
        return;
    }
    let response = call(&base_request(Some(&path)));
    assert_eq!(response["ok"], json!(true), "{response}");
    let chart: NatalChart =
        serde_json::from_value(response["chart"].clone()).expect("chart JSON deserializes");
    assert!(
        chart.position(ChartPoint::Body(Body::Pluto)).is_none(),
        "Pluto is not part of default chart points"
    );
}

#[cfg(not(feature = "octant"))]
#[test]
fn chart_request_without_octant_feature_returns_error() {
    let response = call(&base_request(Some(Path::new("/tmp"))));
    assert_error(&response, "octant_unavailable");
}

#[cfg(any(feature = "octant", feature = "jpl"))]
fn local_octant_data_dir() -> Option<PathBuf> {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let local = workspace_root.join("local-data/octant");
    local.is_dir().then_some(local)
}

#[cfg(feature = "octant")]
fn local_octant_data_with(required: &[&str]) -> Option<PathBuf> {
    let dir = local_octant_data_dir()?;
    for name in required {
        if !dir.join(name).is_file() {
            eprintln!("skipping: local-data/octant does not contain {name}");
            return None;
        }
    }
    Some(dir)
}

#[cfg(feature = "jpl")]
fn assert_valid_numerical_chart(response: &Value) {
    assert_eq!(response["schema_version"], json!(1));
    assert_eq!(response["ok"], json!(true), "{response}");
    assert!(response.get("error").is_none());
    assert!(response["warnings"].is_array());
    let chart: NatalChart =
        serde_json::from_value(response["chart"].clone()).expect("chart JSON deserializes");
    assert_eq!(chart.provenance().engine().engine(), "octant-jpl");
    let sun = chart
        .position(ChartPoint::Body(Body::Sun))
        .expect("Sun position");
    let moon = chart
        .position(ChartPoint::Body(Body::Moon))
        .expect("Moon position");
    for longitude in [sun.longitude().degrees(), moon.longitude().degrees()] {
        assert!(
            longitude.is_finite(),
            "longitude must be finite: {longitude}"
        );
        assert!(
            (0.0..360.0).contains(&longitude),
            "longitude must be normalized: {longitude}"
        );
    }
}

#[cfg(feature = "jpl")]
fn assert_numerical_source_ok(data_dir: &Path, source: &str) {
    let mut request = base_request(Some(data_dir));
    request["numerical"] = json!({ "source": source });
    let response = call(&request);
    assert_valid_numerical_chart(&response);
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_de440s_calculates_chart_when_data_available() {
    let Some(data_dir) = local_octant_data_dir() else {
        eprintln!("skipping: local-data/octant is not available");
        return;
    };
    if !data_dir.join("de440s.octant").is_file() {
        eprintln!("skipping: de440s.octant is not available");
        return;
    }
    assert_numerical_source_ok(&data_dir, "de440s");
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_de440_calculates_chart_when_data_available() {
    let Some(data_dir) = local_octant_data_dir() else {
        eprintln!("skipping: local-data/octant is not available");
        return;
    };
    if !data_dir.join("de440.octant").is_file() {
        eprintln!("skipping: de440.octant is not available");
        return;
    }
    assert_numerical_source_ok(&data_dir, "de440");
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_named_de440s_calculates_chart_when_data_available() {
    let Some(data_dir) = local_octant_data_dir() else {
        eprintln!("skipping: local-data/octant is not available");
        return;
    };
    if !data_dir.join("de440s.octant").is_file() {
        eprintln!("skipping: de440s.octant is not available");
        return;
    }
    let mut request = base_request(Some(&data_dir));
    request["numerical"] = json!({ "source": "named", "file": "de440s.octant" });
    let response = call(&request);
    assert_valid_numerical_chart(&response);
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_named_file_is_validated() {
    let missing_dir = Path::new("/genitura-ffi/does/not/exist");

    let mut request = base_request(Some(missing_dir));
    request["numerical"] = json!({ "source": "named" });
    assert_error(&call(&request), "invalid_request");

    let mut request = base_request(Some(missing_dir));
    request["numerical"] = json!({ "source": "named", "file": "" });
    assert_error(&call(&request), "invalid_request");

    for invalid_name in ["../evil.octant", "..", "evil.txt", "/etc/passwd"] {
        let mut request = base_request(Some(missing_dir));
        request["numerical"] = json!({ "source": "named", "file": invalid_name });
        let response = call(&request);
        assert_error(&response, "invalid_request");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("evil") && !message.contains("passwd"),
            "error must not echo file name: {message}"
        );
    }

    let mut request = base_request(Some(missing_dir));
    request["numerical"] = json!({ "source": "named", "file": "does-not-exist.octant" });
    let response = call(&request);
    assert_error(&response, "data_error");
    let message = response["error"]["message"].as_str().unwrap();
    assert!(
        !message.contains("genitura-ffi/does/not/exist"),
        "error must not echo data_dir: {message}"
    );
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_request_shape_and_conflicts_are_validated() {
    let missing_dir = Path::new("/genitura-ffi/does/not/exist");

    for numerical in [
        json!("de440s"),
        json!({ "source": 1 }),
        json!({ "source": "de440s", "unknown": true }),
        json!({ "source": "unknown" }),
        json!({ "source": "de440s", "file": "de440s.octant" }),
    ] {
        let mut request = base_request(Some(missing_dir));
        request["numerical"] = numerical;
        let response = call(&request);
        assert_error(&response, "invalid_request");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("genitura-ffi/does/not/exist"),
            "error must not echo data_dir: {message}"
        );
    }

    let conflicts = [
        json!({ "planet_theories": { "Mercury": "vsop87" } }),
        json!({ "moon_theory": "elp2000" }),
        json!({ "exclude_bodies": ["Pluto"] }),
        json!({ "use_vsop87_for_all_planets": true }),
    ];
    for conflict in conflicts {
        let mut request = base_request(Some(missing_dir));
        request["numerical"] = json!({ "source": "de440s" });
        for (key, value) in conflict.as_object().unwrap() {
            request[key] = value.clone();
        }
        let response = call(&request);
        assert_error(&response, "invalid_request");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("genitura-ffi/does/not/exist"),
            "error must not echo data_dir: {message}"
        );
    }
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_inpop21a_calculates_chart_when_data_available() {
    let data_dir = std::env::var_os("GENITURA_TEST_INPOP21A_DIR")
        .map(PathBuf::from)
        .filter(|path| path.join("inpop21a.octant").is_file())
        .or_else(|| local_octant_data_dir().filter(|path| path.join("inpop21a.octant").is_file()));
    let Some(data_dir) = data_dir else {
        eprintln!(
            "skipping: inpop21a.octant is not available in GENITURA_TEST_INPOP21A_DIR or local-data/octant"
        );
        return;
    };
    assert_numerical_source_ok(&data_dir, "inpop21a");
}

#[cfg(feature = "jpl")]
#[test]
fn numerical_clear_input_rejects_octant_configuration() {
    let request = json!({
        "schema_version": 1,
        "birth": sample_birth_value(),
        "data_dir": "/genitura-ffi/does/not/exist",
        "numerical": { "source": "de440s" },
        "planet_theories": { "Mercury": "vsop87" }
    });
    assert_error(&call(&request), "invalid_request");
}

#[test]
fn numerical_request_without_data_dir_returns_missing_data_dir() {
    let mut request = base_request(None);
    request["numerical"] = json!({ "source": "de440s" });
    assert_error(&call(&request), "missing_data_dir");
}

#[cfg(not(feature = "jpl"))]
#[test]
fn numerical_request_without_jpl_feature_returns_jpl_unavailable() {
    let mut request = base_request(Some(Path::new("/tmp")));
    request["numerical"] = json!({ "source": "de440s" });
    assert_error(&call(&request), "jpl_unavailable");
}

#[cfg(all(feature = "jpl", feature = "octant"))]
fn angular_difference_degrees(a: f64, b: f64) -> f64 {
    let difference = (a - b).rem_euclid(360.0);
    difference.min(360.0 - difference)
}

#[cfg(all(feature = "jpl", feature = "octant"))]
#[test]
fn numerical_de440s_agrees_with_octant_within_tolerance() {
    let Some(data_dir) = local_octant_data_dir() else {
        eprintln!("skipping: local-data/octant is not available");
        return;
    };
    let required = [
        "de440s.octant",
        "vsop87e.octant",
        "vsop2013.octant",
        "top2013.octant",
        "elpmpp02-llr.octant",
    ];
    if let Some(missing) = required.iter().find(|name| !data_dir.join(name).is_file()) {
        eprintln!("skipping: local-data/octant does not contain {missing}");
        return;
    }

    let octant_response = call(&base_request(Some(&data_dir)));
    assert_eq!(octant_response["ok"], json!(true), "{octant_response}");
    let mut request = base_request(Some(&data_dir));
    request["numerical"] = json!({ "source": "de440s" });
    let numerical_response = call(&request);
    assert_valid_numerical_chart(&numerical_response);

    let octant_chart: NatalChart =
        serde_json::from_value(octant_response["chart"].clone()).expect("octant chart JSON");
    let numerical_chart: NatalChart =
        serde_json::from_value(numerical_response["chart"].clone()).expect("numerical chart JSON");
    for (label, body) in [("Sun", Body::Sun), ("Moon", Body::Moon)] {
        let octant = octant_chart
            .position(ChartPoint::Body(body))
            .expect("octant position")
            .longitude()
            .degrees();
        let numerical = numerical_chart
            .position(ChartPoint::Body(body))
            .expect("numerical position")
            .longitude()
            .degrees();
        let difference = angular_difference_degrees(octant, numerical);
        assert!(
            difference < 0.1,
            "{label} longitude differs by {difference} degrees (octant {octant}, de440s {numerical})"
        );
    }
}

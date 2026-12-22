//! Интеграционные тесты загрузки/экспорта лицензированных пользовательских
//! таблиц Сабианских символов.
//!
//! Все тексты в этом файле — синтетические заглушки вида
//! `"Synthetic symbol N"`. Реальные тексты Сабианских символов (включая
//! переводы) не входят в библиотеку и не должны попасть в репозиторий.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura_chart::{
    MAX_SABIAN_METADATA_CHARS, MAX_SABIAN_SYMBOL_CHARS, MAX_SABIAN_TABLE_BYTES,
    SABIAN_SYMBOL_COUNT, SabianError, SabianSymbolMetadata, SabianSymbolSource, SabianSymbolTable,
    sabian_degree, sabian_symbol,
};
use genitura_core::EclipticLongitude;

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn synthetic_text(index: u16) -> String {
    format!("Synthetic symbol {index}")
}

fn synthetic_entries() -> Vec<(u16, String)> {
    (1..=360u16)
        .map(|index| (index, synthetic_text(index)))
        .collect()
}

fn synthetic_metadata() -> SabianSymbolMetadata {
    SabianSymbolMetadata::new(
        "Synthetic Sabian fixture",
        "Synthetic test data (not a real symbol collection)",
        "CC0-1.0 (synthetic fixture only)",
    )
    .expect("valid metadata")
    .with_retrieved("2026-12-22")
    .expect("valid retrieved")
    .with_language("en")
    .expect("valid language")
    .with_notes("Synthetic strings only; no copyrighted symbol texts.")
    .expect("valid notes")
}

fn synthetic_table() -> SabianSymbolTable {
    SabianSymbolTable::from_entries(synthetic_metadata(), synthetic_entries())
        .expect("valid synthetic table")
}

fn canonical_json() -> String {
    synthetic_table().to_json_string().expect("serialize table")
}

#[test]
fn builds_table_and_indexes_boundaries() {
    assert_eq!(SABIAN_SYMBOL_COUNT, 360);
    let table = synthetic_table();
    let metadata = table.metadata();
    assert_eq!(metadata.name(), "Synthetic Sabian fixture");
    assert_eq!(
        metadata.source(),
        "Synthetic test data (not a real symbol collection)"
    );
    assert_eq!(metadata.license(), "CC0-1.0 (synthetic fixture only)");
    assert_eq!(metadata.retrieved(), Some("2026-12-22"));
    assert_eq!(metadata.language(), Some("en"));
    assert_eq!(
        metadata.notes(),
        Some("Synthetic strings only; no copyrighted symbol texts.")
    );

    let at_zero = sabian_degree(longitude(0.0));
    assert_eq!(at_zero.index(), 1);
    assert_eq!(table.symbol_text(&at_zero), "Synthetic symbol 1");
    assert_eq!(
        sabian_symbol(longitude(0.0), &table),
        Some("Synthetic symbol 1")
    );
    assert_eq!(
        sabian_symbol(longitude(0.5), &table),
        Some("Synthetic symbol 1")
    );

    let at_tail = sabian_degree(longitude(359.999));
    assert_eq!(at_tail.index(), 360);
    assert_eq!(table.symbol_text(&at_tail), "Synthetic symbol 360");
    assert_eq!(
        sabian_symbol(longitude(359.999), &table),
        Some("Synthetic symbol 360")
    );

    let at_taurus_first = sabian_degree(longitude(30.0));
    assert_eq!(at_taurus_first.index(), 31);
    assert_eq!(table.symbol_text(&at_taurus_first), "Synthetic symbol 31");

    assert_eq!(
        SabianSymbolSource::symbol(&table, &at_tail),
        Some("Synthetic symbol 360")
    );
}

#[test]
fn every_symbol_is_a_synthetic_fixture_marker() {
    let table = synthetic_table();
    for index in 0..360u16 {
        let middle = f64::from(index) + 0.5;
        let degree = sabian_degree(longitude(middle));
        let expected_index = index + 1;
        assert_eq!(degree.index(), expected_index);
        assert_eq!(
            table.symbol_text(&degree),
            format!("Synthetic symbol {expected_index}")
        );
        assert!(table.symbol_text(&degree).starts_with("Synthetic symbol "));
    }
}

#[test]
fn json_round_trip_preserves_table_and_metadata() {
    let table = synthetic_table();
    let json = table.to_json_string().expect("serialize");
    let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    assert_eq!(value["schema_version"], 1);
    assert!(value["symbols"].is_object());
    assert_eq!(value["symbols"]["1"], "Synthetic symbol 1");
    assert_eq!(value["symbols"]["360"], "Synthetic symbol 360");
    assert_eq!(value["retrieved"], "2026-12-22");
    assert_eq!(value["language"], "en");
    assert_eq!(
        value["notes"],
        "Synthetic strings only; no copyrighted symbol texts."
    );

    let restored = SabianSymbolTable::from_json_str(&json).expect("parse");
    assert_eq!(restored, table);
    assert_eq!(restored.metadata(), table.metadata());
    assert_eq!(
        restored.symbol_text(&sabian_degree(longitude(0.0))),
        "Synthetic symbol 1"
    );
    assert_eq!(
        restored.symbol_text(&sabian_degree(longitude(359.999))),
        "Synthetic symbol 360"
    );
    assert_eq!(restored.to_json_string().expect("re-serialize"), json);
}

#[test]
fn json_accepts_array_symbols_and_omits_absent_optional_fields() {
    let symbols: Vec<String> = (1..=360u16).map(synthetic_text).collect();
    let json = serde_json::json!({
        "schema_version": 1,
        "name": "Synthetic array fixture",
        "source": "Synthetic test data",
        "license": "CC0-1.0",
        "symbols": symbols,
    })
    .to_string();
    let table = SabianSymbolTable::from_json_str(&json).expect("array format");
    assert_eq!(table.metadata().name(), "Synthetic array fixture");
    assert_eq!(table.metadata().retrieved(), None);
    assert_eq!(table.metadata().language(), None);
    assert_eq!(table.metadata().notes(), None);
    assert_eq!(
        table.symbol_text(&sabian_degree(longitude(0.5))),
        "Synthetic symbol 1"
    );
    assert_eq!(
        table.symbol_text(&sabian_degree(longitude(359.5))),
        "Synthetic symbol 360"
    );

    let exported = table.to_json_string().expect("serialize");
    let value: serde_json::Value = serde_json::from_str(&exported).expect("valid JSON");
    assert!(value["symbols"].is_object());
    assert!(value.get("retrieved").is_none());
    assert!(value.get("language").is_none());
    assert!(value.get("notes").is_none());
    assert_eq!(
        SabianSymbolTable::from_json_str(&exported).expect("parse"),
        table
    );
}

#[test]
fn from_entries_rejects_bad_indices_and_texts() {
    let mut missing = synthetic_entries();
    missing.remove(179);
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), missing),
        Err(SabianError::MissingIndex { index: 180 })
    );

    let mut duplicate = synthetic_entries();
    duplicate.push((1, synthetic_text(1)));
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), duplicate),
        Err(SabianError::DuplicateIndex { index: 1 })
    );

    let mut index_zero = synthetic_entries();
    index_zero.push((0, synthetic_text(1)));
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), index_zero),
        Err(SabianError::InvalidIndex { index: 0 })
    );

    let mut index_361 = synthetic_entries();
    index_361.push((361, synthetic_text(1)));
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), index_361),
        Err(SabianError::InvalidIndex { index: 361 })
    );

    let mut empty = synthetic_entries();
    empty[0].1 = String::new();
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), empty),
        Err(SabianError::EmptyText { index: 1 })
    );

    let mut whitespace = synthetic_entries();
    whitespace[0].1 = " \t\n ".to_owned();
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), whitespace),
        Err(SabianError::EmptyText { index: 1 })
    );

    let mut with_nul = synthetic_entries();
    with_nul[0].1 = "Synthetic\0symbol".to_owned();
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), with_nul),
        Err(SabianError::TextContainsNul { index: 1 })
    );

    assert_eq!(MAX_SABIAN_SYMBOL_CHARS, 2000);
    let mut too_long = synthetic_entries();
    too_long[0].1 = "x".repeat(MAX_SABIAN_SYMBOL_CHARS + 1);
    assert_eq!(
        SabianSymbolTable::from_entries(synthetic_metadata(), too_long),
        Err(SabianError::TextTooLong {
            index: 1,
            actual_chars: MAX_SABIAN_SYMBOL_CHARS + 1,
            max_chars: MAX_SABIAN_SYMBOL_CHARS,
        })
    );

    // Граница лимита допустима (в том числе многобайтовые символы Unicode).
    let mut boundary = synthetic_entries();
    boundary[0].1 = "ж".repeat(MAX_SABIAN_SYMBOL_CHARS);
    let table = SabianSymbolTable::from_entries(synthetic_metadata(), boundary)
        .expect("maximum-length Unicode text is accepted");
    assert_eq!(
        table
            .symbol_text(&sabian_degree(longitude(0.0)))
            .chars()
            .count(),
        MAX_SABIAN_SYMBOL_CHARS
    );
}

#[test]
fn metadata_validation_rejects_empty_and_overlong_fields() {
    assert_eq!(
        SabianSymbolMetadata::new("", "source", "license"),
        Err(SabianError::InvalidMetadata {
            field: "name",
            message: "must not be empty",
        })
    );
    assert_eq!(
        SabianSymbolMetadata::new("name", "  ", "license"),
        Err(SabianError::InvalidMetadata {
            field: "source",
            message: "must not be empty",
        })
    );
    assert_eq!(
        SabianSymbolMetadata::new("name", "source", "\t"),
        Err(SabianError::InvalidMetadata {
            field: "license",
            message: "must not be empty",
        })
    );

    let base = || {
        SabianSymbolMetadata::new("Synthetic", "Synthetic source", "CC0-1.0")
            .expect("valid metadata")
    };
    assert_eq!(
        base().with_retrieved(""),
        Err(SabianError::InvalidMetadata {
            field: "retrieved",
            message: "must not be empty when present",
        })
    );
    assert_eq!(
        base().with_language(" "),
        Err(SabianError::InvalidMetadata {
            field: "language",
            message: "must not be empty when present",
        })
    );
    assert_eq!(
        base().with_notes(""),
        Err(SabianError::InvalidMetadata {
            field: "notes",
            message: "must not be empty when present",
        })
    );
    assert_eq!(
        base().with_notes("x".repeat(MAX_SABIAN_METADATA_CHARS + 1)),
        Err(SabianError::InvalidMetadata {
            field: "notes",
            message: "exceeds maximum length",
        })
    );
    assert_eq!(
        SabianSymbolMetadata::new(
            "x".repeat(MAX_SABIAN_METADATA_CHARS + 1),
            "source",
            "license",
        ),
        Err(SabianError::InvalidMetadata {
            field: "name",
            message: "exceeds maximum length",
        })
    );
    let boundary = base()
        .with_retrieved("r".repeat(MAX_SABIAN_METADATA_CHARS))
        .expect("boundary metadata accepted");
    assert_eq!(
        boundary.retrieved().map(str::len),
        Some(MAX_SABIAN_METADATA_CHARS)
    );
}

#[test]
fn json_rejects_bad_schema_version_and_unknown_or_invalid_fields() {
    let json = canonical_json();
    let mut value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");

    value["schema_version"] = serde_json::json!(2);
    assert_eq!(
        SabianSymbolTable::from_json_str(&value.to_string()),
        Err(SabianError::UnsupportedSchemaVersion { found: 2 })
    );

    let mut missing_version: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    missing_version
        .as_object_mut()
        .expect("object")
        .remove("schema_version");
    assert!(matches!(
        SabianSymbolTable::from_json_str(&missing_version.to_string()),
        Err(SabianError::InvalidJson { .. })
    ));

    let mut unknown_field: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    unknown_field["unexpected"] = serde_json::json!("Synthetic extra");
    assert!(matches!(
        SabianSymbolTable::from_json_str(&unknown_field.to_string()),
        Err(SabianError::InvalidJson { .. })
    ));

    assert!(matches!(
        SabianSymbolTable::from_json_str("{"),
        Err(SabianError::InvalidJson { .. })
    ));
    assert!(matches!(
        SabianSymbolTable::from_json_str(""),
        Err(SabianError::InvalidJson { .. })
    ));
    assert!(matches!(
        SabianSymbolTable::from_json_str("[]"),
        Err(SabianError::InvalidJson { .. })
    ));

    let mut non_string_text: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    non_string_text["symbols"]["1"] = serde_json::json!(123);
    assert!(matches!(
        SabianSymbolTable::from_json_str(&non_string_text.to_string()),
        Err(SabianError::InvalidJson { .. })
    ));

    let mut empty_name: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    empty_name["name"] = serde_json::json!("");
    assert_eq!(
        SabianSymbolTable::from_json_str(&empty_name.to_string()),
        Err(SabianError::InvalidMetadata {
            field: "name",
            message: "must not be empty",
        })
    );

    let mut empty_language: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    empty_language["language"] = serde_json::json!(" ");
    assert_eq!(
        SabianSymbolTable::from_json_str(&empty_language.to_string()),
        Err(SabianError::InvalidMetadata {
            field: "language",
            message: "must not be empty when present",
        })
    );
}

#[test]
fn json_rejects_bad_symbols_map_and_array_shapes() {
    let json = canonical_json();
    let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");

    let mut missing_symbol: serde_json::Value = value.clone();
    missing_symbol["symbols"]
        .as_object_mut()
        .expect("symbols object")
        .remove("1");
    assert_eq!(
        SabianSymbolTable::from_json_str(&missing_symbol.to_string()),
        Err(SabianError::MissingIndex { index: 1 })
    );

    let mut index_zero: serde_json::Value = value.clone();
    index_zero["symbols"]["0"] = serde_json::json!("Synthetic out of range");
    assert_eq!(
        SabianSymbolTable::from_json_str(&index_zero.to_string()),
        Err(SabianError::InvalidIndex { index: 0 })
    );

    let mut index_361: serde_json::Value = value.clone();
    index_361["symbols"]["361"] = serde_json::json!("Synthetic out of range");
    assert_eq!(
        SabianSymbolTable::from_json_str(&index_361.to_string()),
        Err(SabianError::InvalidIndex { index: 361 })
    );

    for key in ["01", "abc", "+1", "1.0", ""] {
        let mut bad_key: serde_json::Value = value.clone();
        bad_key["symbols"][key] = serde_json::json!("Synthetic non-canonical key");
        assert_eq!(
            SabianSymbolTable::from_json_str(&bad_key.to_string()),
            Err(SabianError::InvalidIndexKey),
            "key {key:?}"
        );
    }

    let mut empty_text: serde_json::Value = value.clone();
    empty_text["symbols"]["1"] = serde_json::json!("  ");
    assert_eq!(
        SabianSymbolTable::from_json_str(&empty_text.to_string()),
        Err(SabianError::EmptyText { index: 1 })
    );

    let mut nul_text: serde_json::Value = value.clone();
    nul_text["symbols"]["360"] = serde_json::json!("Synthetic\u{0000}symbol");
    assert_eq!(
        SabianSymbolTable::from_json_str(&nul_text.to_string()),
        Err(SabianError::TextContainsNul { index: 360 })
    );

    let mut too_long_text: serde_json::Value = value.clone();
    too_long_text["symbols"]["1"] = serde_json::json!("x".repeat(MAX_SABIAN_SYMBOL_CHARS + 1));
    assert_eq!(
        SabianSymbolTable::from_json_str(&too_long_text.to_string()),
        Err(SabianError::TextTooLong {
            index: 1,
            actual_chars: MAX_SABIAN_SYMBOL_CHARS + 1,
            max_chars: MAX_SABIAN_SYMBOL_CHARS,
        })
    );

    for count in [359usize, 361] {
        let symbols: Vec<String> = (0..count)
            .map(|i| synthetic_text((i % 360 + 1) as u16))
            .collect();
        let array_json = serde_json::json!({
            "schema_version": 1,
            "name": "Synthetic array fixture",
            "source": "Synthetic test data",
            "license": "CC0-1.0",
            "symbols": symbols,
        });
        assert_eq!(
            SabianSymbolTable::from_json_str(&array_json.to_string()),
            Err(SabianError::InvalidSymbolCount {
                found: count,
                expected: SABIAN_SYMBOL_COUNT,
            })
        );
    }

    let mut wrong_symbols_type: serde_json::Value = value;
    wrong_symbols_type["symbols"] = serde_json::json!("Synthetic wrong shape");
    assert!(matches!(
        SabianSymbolTable::from_json_str(&wrong_symbols_type.to_string()),
        Err(SabianError::InvalidJson { .. })
    ));
}

#[test]
fn json_detects_duplicate_index_keys() {
    let json = canonical_json();
    let needle = "\"symbols\":{";
    let position = json.find(needle).expect("canonical symbols object");
    let insert_at = position + needle.len();
    let duplicate = format!(
        "{}\"1\":\"Synthetic duplicate\",{}",
        &json[..insert_at],
        &json[insert_at..]
    );
    assert_eq!(
        SabianSymbolTable::from_json_str(&duplicate),
        Err(SabianError::DuplicateIndex { index: 1 })
    );
}

#[test]
fn json_and_file_size_limit_is_enforced() {
    let oversized = " ".repeat(MAX_SABIAN_TABLE_BYTES + 1);
    assert_eq!(
        SabianSymbolTable::from_json_str(&oversized),
        Err(SabianError::TooLarge {
            max_bytes: MAX_SABIAN_TABLE_BYTES,
            actual_bytes: (MAX_SABIAN_TABLE_BYTES + 1) as u64,
        })
    );
    assert_eq!(MAX_SABIAN_TABLE_BYTES, 4 * 1024 * 1024);
}

struct TempGuard {
    path: PathBuf,
}

impl TempGuard {
    fn from_bytes(label: &str, bytes: &[u8]) -> Self {
        let path = temp_path(label);
        fs::write(&path, bytes).expect("write temp file");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn temp_path(label: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "genitura-chart-sabian-{}-{id}-{label}",
        std::process::id()
    ))
}

#[test]
fn from_json_file_loads_valid_table() {
    let table = synthetic_table();
    let json = table.to_json_string().expect("serialize");
    let guard = TempGuard::from_bytes("valid.json", json.as_bytes());
    let loaded = SabianSymbolTable::from_json_file(guard.path()).expect("load table");
    assert_eq!(loaded, table);
    assert_eq!(
        loaded.symbol_text(&sabian_degree(longitude(359.5))),
        "Synthetic symbol 360"
    );
}

#[test]
fn from_json_file_reports_io_size_encoding_and_path_errors() {
    let missing = temp_path("missing.json");
    let _ = fs::remove_file(&missing);
    assert!(matches!(
        SabianSymbolTable::from_json_file(&missing),
        Err(SabianError::Io { .. })
    ));

    assert!(matches!(
        SabianSymbolTable::from_json_file(std::env::temp_dir()),
        Err(SabianError::Io { .. })
    ));

    let invalid_utf8 = TempGuard::from_bytes("invalid-utf8.json", &[0xff, 0xfe, 0x00]);
    assert!(matches!(
        SabianSymbolTable::from_json_file(invalid_utf8.path()),
        Err(SabianError::InvalidUtf8 { .. })
    ));

    let invalid_json = TempGuard::from_bytes("invalid.json", b"{");
    assert!(matches!(
        SabianSymbolTable::from_json_file(invalid_json.path()),
        Err(SabianError::InvalidJson { .. })
    ));

    let too_large_path = temp_path("too-large.json");
    {
        let file = fs::File::create(&too_large_path).expect("create sparse temp file");
        file.set_len((MAX_SABIAN_TABLE_BYTES + 1) as u64)
            .expect("extend temp file");
    }
    let too_large = TempGuard {
        path: too_large_path,
    };
    assert_eq!(
        SabianSymbolTable::from_json_file(too_large.path()),
        Err(SabianError::TooLarge {
            max_bytes: MAX_SABIAN_TABLE_BYTES,
            actual_bytes: (MAX_SABIAN_TABLE_BYTES + 1) as u64,
        })
    );
}

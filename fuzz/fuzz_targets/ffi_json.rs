#![no_main]

use std::ffi::{CStr, CString};

use genitura_ffi::{genitura_natal_chart_json, genitura_string_free};
use libfuzzer_sys::fuzz_target;
use serde_json::Value;

const MAX_INPUT: usize = 16 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT {
        return;
    }
    // NUL-байт внутри входа нельзя передать в C ABI как NUL-терминированную
    // строку без обрезания; такие входы пропускаем, а не вызываем UB.
    let Ok(request) = CString::new(data) else {
        return;
    };

    // SAFETY: `request` — валидная NUL-терминированная C-строка, живая на
    // время вызова; контракт `genitura_natal_chart_json` допускает любые
    // байты до NUL (включая невалидный UTF-8 и невалидный JSON).
    let pointer = unsafe { genitura_natal_chart_json(request.as_ptr()) };
    assert!(
        !pointer.is_null(),
        "genitura_natal_chart_json must return a non-null response"
    );
    // SAFETY: указатель возвращён FFI и валиден до `genitura_string_free`.
    let text = unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .map(str::to_owned);
    // SAFETY: указатель получен от FFI ровно один раз и освобождается здесь
    // ровно один раз (в том числе до проверок JSON, чтобы не течь при panic).
    unsafe { genitura_string_free(pointer) };
    let text = text.expect("FFI response must be valid UTF-8");

    let value: Value = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("FFI response is not valid JSON ({error}): {text}"));
    assert_eq!(
        value["schema_version"].as_u64(),
        Some(1),
        "schema_version must be 1: {value}"
    );
    let ok = value["ok"]
        .as_bool()
        .unwrap_or_else(|| panic!("`ok` must be boolean: {value}"));
    if ok {
        assert!(
            value.get("chart").is_some(),
            "success must contain chart: {value}"
        );
        assert!(
            value["warnings"].is_array(),
            "success must contain warnings array: {value}"
        );
        assert!(
            value.get("error").is_none(),
            "success must not contain error: {value}"
        );
    } else {
        assert!(
            value.get("chart").is_none(),
            "error must not contain chart: {value}"
        );
        assert!(
            value["error"]["kind"]
                .as_str()
                .is_some_and(|kind| !kind.is_empty()),
            "error must contain non-empty kind: {value}"
        );
        assert!(
            value["error"]["message"]
                .as_str()
                .is_some_and(|message| !message.is_empty()),
            "error must contain non-empty message: {value}"
        );
    }
});

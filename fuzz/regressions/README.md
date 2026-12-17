# Регрессионные входы

## `serde_types_provenance_leak`

Вход для цели `serde_types`: байт-селектор `11` (`Provenance`) + валидный
JSON `Provenance`. Раньше десериализация проходила успешно, но
`genitura-core::provenance::leak_static_str` (`Box::leak`) навсегда оставлял
строки в памяти, поэтому `cargo fuzz run serde_types` завершался с
LeakSanitizer exit 77, даже если ограничиться одним входом.

**Утечка исправлена в `3464d1a`:** `EphemerisInfo`/`ModelVersions`
переведены на owned-строки (`String`), `leak_static_str` и `Box::leak`
удалены. Вход оставлен как регрессионный тест; прогон с включённым
LeakSanitizer должен завершаться с кодом 0 без отчёта LSan:

```bash
ASAN_OPTIONS=detect_leaks=1 \
    cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak -- \
    -detect_leaks=1 -runs=1
```

Проверено после исправления: exit 0, отчёт LeakSanitizer отсутствует.

# Регрессионные входы

## `serde_types_provenance_leak`

Вход для цели `serde_types`: байт-селектор `11` (`Provenance`) + валидный
JSON `Provenance`. Раньше десериализация проходила успешно, но
`genitura-core::provenance::leak_static_str` (`Box::leak`) навсегда оставлял
строки в памяти, поэтому `cargo fuzz run serde_types` завершался с
LeakSanitizer exit 77, даже если ограничиться одним входом.

**Утечка исправлена:** `EphemerisInfo`/`ModelVersions` переведены на
owned-строки (`String`), `leak_static_str` и `Box::leak` удалены. Вход
оставлен как регрессионный тест; прогон должен завершаться без ошибок
LeakSanitizer (обычный `-runs=1` / остановка вручную):

```bash
cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak
# С явным включением детектора утечек:
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak
```

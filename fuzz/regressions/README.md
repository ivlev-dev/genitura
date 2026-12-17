# Регрессионные входы

## `serde_types_provenance_leak`

Вход для цели `serde_types`: байт-селектор `11` (`Provenance`) + валидный
JSON `Provenance`. На текущем коде десериализация проходит успешно, но
`genitura-core::provenance::leak_static_str` (`Box::leak`) навсегда оставляет
строки в памяти, поэтому `cargo fuzz run serde_types` завершается с
LeakSanitizer exit 77, даже если ограничиться одним входом:

```bash
cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak
```

Ожидаемое поведение после исправления утечки: прогон без ошибок
LeakSanitizer (обычный `-runs=1` / остановка вручную).

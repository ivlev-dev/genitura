# Фаззинг `genitura` (`cargo-fuzz`)

Отдельный Cargo-workspace (`fuzz/Cargo.toml`), не входящий в корневой
workspace. Крейт `genitura` подключается с `default-features = false` и
фичами `["std", "serde"]`: `octant`, `simd` и тяжёлые данные для целей
фаззинга не нужны. Зависимости фаззинг-крейта: `libfuzzer-sys`, `serde`,
`serde_json` (с `float_roundtrip`, как в корневом workspace — иначе
десериализация собственного JSON-вывода может менять младший бит `f64`), а
также `genitura-ffi` для цели `ffi_json`. `genitura-ffi` подключается с
фичами по умолчанию (`octant`, `jpl`), поэтому сборка фаззинг-крейта тянет
`genitura-octant`, `genitura-jpl` и `octant` с численным backend'ом: это
заметно увеличивает время первой сборки, зато цель проверяет полный
C ABI/JSON-контракт, включая `moon_theory`, `planet_theories` и
`numerical`.

## Требования

- `cargo-fuzz`: `cargo install cargo-fuzz --locked`
- nightly-тулчейн: закреплён в `fuzz/rust-toolchain.toml`, поэтому команды
  можно запускать из каталога `fuzz/` (или явно `cargo +nightly fuzz ...`).

## Запуск

Из корня репозитория:

```bash
cargo +nightly fuzz build
cargo +nightly fuzz list
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run civil_datetime -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run tzid -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_birth_data -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_types -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_natal_chart -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_vedic -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_advanced -- -detect_leaks=1 -runs=1000
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run ffi_json -- -detect_leaks=1 -runs=1000
```

LeakSanitizer включён (для ASan-сборок `detect_leaks=1` — значение по
умолчанию); флаги `ASAN_OPTIONS=detect_leaks=1` и `-detect_leaks=1` можно
указывать явно, как выше. Все цели должны проходить без отчётов
LeakSanitizer.

Быстрый smoke-прогон всех целей с включённым LeakSanitizer (корпус
копируется во временный каталог и не засоряет `fuzz/corpus/`):

```bash
scripts/fuzz-smoke.sh            # RUNS=1000 по умолчанию
RUNS=1000 scripts/fuzz-smoke.sh
```

Из каталога `fuzz/` те же команды работают без `+nightly`:

```bash
cd fuzz
ASAN_OPTIONS=detect_leaks=1 cargo fuzz run civil_datetime -- -detect_leaks=1 -runs=1000
```

Новые единицы корпуса, найденные libFuzzer, пишутся в
`fuzz/corpus/<target>/`; артефакты падений — в `fuzz/artifacts/<target>/`
(оба каталога артефактов в `.gitignore`; seed-корпус — версионируется).

## Цели и инварианты (8 целей)

| Цель | Вход | Что проверяется |
|---|---|---|
| `civil_datetime` | произвольные UTF-8 байты как строка (`from_utf8_lossy`) | `CivilDateTime::parse_iso` не паникует; для `Ok`: год `0..=9999`, месяц `1..=12`, день в пределах `days_in_month`, час ≤ 23, минута/секунда ≤ 59, наносекунды ≤ 999_999_999, `julian_date()` конечен; `Display` — ASCII длины 19..=29 и повторно парсится в то же значение. Вход > 4096 байт не парсится (проверяется только ранний отказ по длине). |
| `tzid` | байт-селектор + payload (`0` — `TzId::new`, `1` — `FixedOffset::from_seconds(i32)`, `2` — `CivilDateTime::new`) | `TzId::new` принимает только канонические ASCII-имена ≤ 64 байт, `to_string()` совпадает с `as_str()`, принятое имя принимается повторно; `FixedOffset::from_seconds` принимает ровно `-86_399..=86_399`, `Display` начинается с `UTC`; `CivilDateTime::new` проверяет диапазоны года/месяца/дня/времени и `julian_date()` конечен. Для `Err` проверяется, что вход действительно вне диапазона. |
| `serde_birth_data` | до 64 КБ JSON | `serde_json::from_slice::<BirthData>`; для `Ok`: сериализация и roundtrip равны, `moment.utc().to_jd()` конечен, широта наблюдателя `< 90°`. |
| `serde_types` | байт-селектор `% 12` + JSON | По очереди `Moment`, `Observer`, `ChartOptions`, `Houses`, `Angles`, `Positions`, `AspectOptions`, `CivilDateTime`, `TimeZone`, `Aspect`, `PointPosition`, `Provenance` (до 64 КБ). Для `Ok`: сериализация → повторная десериализация → сериализация даёт тот же канонический JSON. |
| `serde_natal_chart` | до 64 КБ JSON | `serde_json::from_slice::<NatalChart>`; для `Ok`: roundtrip и стабильная сериализация, конечность JD момента, границ домов и долгот позиций. |
| `serde_vedic` | байт-селектор `% 10` + JSON | По очереди `NakshatraPosition`, `VedicChart`, `DashaTree`, `Ashtakavarga`, `Panchanga`, `Upagrahas`, `SudarshanaChart`, `TransitChart`, `ReturnChart`, `ProgressedChart` (до 64 КБ). Для `Ok`: roundtrip и стабильная сериализация. |
| `serde_advanced` | байт-селектор `% 17` + JSON | По очереди `ShodhanaOptions`, `ShodhanaAshtakavarga`, `ShodhyaPinda`, `GrahaStrength`, `CoLordStrength`, `StrengthFactor`, `Profection`, `ProfectionPeriod`, `ProfectionOptions`, `PrimaryDirection`, `PrimaryDirectionOptions`, `SelenaConvention`, `SabianDegree`, `HeliocentricPosition`, `HeliocentricFrame`, `LotKind`, `AspectKind` (до 64 КБ). Для `Ok`: roundtrip и стабильная сериализация; дополнительно проверяются доменные инварианты валидируемых типов: `ShodhanaAshtakavarga::checks().valid()` и согласованность `pindas`/`options`, `total = rasi + graha` у `ShodhyaPinda`, дом/месяц/управитель у `Profection`, `years = arc / key` у `PrimaryDirection`, положительность `period_days` у `SelenaConvention`, согласованность полей `SabianDegree` с `sabian_degree`, положительное расстояние и `motion` по знаку скорости у `HeliocentricPosition`, точные углы 11 видов `AspectKind`. |
| `ffi_json` | до 16 КБ байтов UTF-8/произвольных байтов (входы с `NUL` пропускаются) | `genitura_ffi::genitura_natal_chart_json` не паникует и не возвращает `NULL`; ответ — валидный JSON с `schema_version: 1` и булевым `ok`: при `ok: true` есть `chart` и массив `warnings` без `error`, при `ok: false` есть `error.kind`/`error.message` и нет `chart`. Каждый указатель освобождается через `genitura_string_free`; LeakSanitizer не должен находить утечек. Покрываются валидация запроса и новые поля `moon_theory`, `planet_theories`, `numerical` (`source`/`file`, конфликты с Octant-настройками). |

Ограничение длины для JSON-целей (64 КБ) защищает от затрат памяти на
заведомо огромных входах; `-max_len` libFuzzer поднимает до размера
наибольшего seed-файла (до 46 КБ у `VedicChart`). `serde_json` имеет
встроенный лимит глубины рекурсии (128), поэтому глубокие JSON не должны
переполнять стек.

Seed-корпус `fuzz/corpus/` сгенерирован из публичного API `genitura`:
валидные ISO-даты, IANA/fixed-смещения, JSON `BirthData`, `Moment`,
`Observer`, `ChartOptions`, `Houses`, `Angles`, `Positions`, `Aspect`,
`PointPosition`, `Provenance`, профили `AspectOptions` (`major`, `minor`,
`all`, `all` с углами/узлами/жребиями), тропическая/сидерическая/драконическая
`NatalChart`, ведические и прогнозные типы, а также типы расширений
`serde_advanced`: `ShodhanaOptions`/`ShodhanaAshtakavarga`/`ShodhyaPinda`
(включая пинду), `GrahaStrength`/`CoLordStrength`/`StrengthFactor`,
профекции (годовая/месячная/период/опции), первичная дирекция и опции,
`SelenaConvention` (по умолчанию и кастомная), `SabianDegree`,
`HeliocentricPosition` (оба фрейма), `HeliocentricFrame`, `LotKind`,
`AspectKind`. Для `ffi_json` в `fuzz/corpus/ffi_json/` лежат JSON-запросы
FFI: валидные по схеме запросы с `data_dir` (несуществующий каталог, чтобы
фаззинг не читал тяжёлые контейнеры), `moon_theory` (`elpmpp02_llr`,
`elpmpp02_de405`, `elp2000`), `planet_theories`/`exclude_bodies`/
`use_vsop87_for_all_planets`, `numerical` с разными `source` (включая
`named` и все известные DE/INPOP/EPM-имена), конфликты `numerical` с
Octant-полями, невалидные имена файлов, null/пустые/огромные поля (до
14.8 КБ), глубокую вложенность, невалидный UTF-8, пустой ввод и
невалидный JSON. Для генерации `NatalChart`, `TransitChart`, `ReturnChart`,
`ProgressedChart`, `Upagrahas`, `Profection*` и `PrimaryDirection*`
одноразово использовалась фича `octant` с `vendor/octant/data`; сами цели
фаззинга, кроме `ffi_json`, `octant` не требуют.

## Исправленная находка: утечка памяти при десериализации `Provenance`

При первом же прогоне `serde_types`, `serde_natal_chart` и `serde_vedic`
LeakSanitizer обнаруживал утечку: `genitura-core::provenance`
(`crates/genitura-core/src/provenance.rs`) в `TryFrom<EphemerisInfoRaw>` и
`TryFrom<ModelVersionsRaw>` использовал `leak_static_str` → `Box::leak` для
каждой строки. Каждая успешная десериализация `Provenance` / `EphemerisInfo`
/ `ModelVersions` (в том числе через `NatalChart`, `BirthData`-производные и
прогнозные/ведические типы, содержащие `Provenance`) навсегда оставляла в
памяти строки из входного JSON; на недоверенном JSON это был неограниченный
рост памяти (DoS).

**Исправлено:** `EphemerisInfo` и `ModelVersions` хранят owned-строки
(`String`), serde-десериализация валидирует их без `Box::leak`, `leak_static_str`
удалён. Минимальный репро
`fuzz/regressions/serde_types_provenance_leak` (селектор `11` + валидный
JSON `Provenance`) оставлен как регрессионный тест и теперь должен
прогоняться с включённым LeakSanitizer:

```bash
# Ожидаемо: exit 0, без отчёта LeakSanitizer.
ASAN_OPTIONS=detect_leaks=1 \
    cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak -- \
    -detect_leaks=1 -runs=1
```

Проверено после `3464d1a`: прогон завершается с кодом 0 и без отчёта
LeakSanitizer. `detect_leaks=0` больше не требуется; его не следует
использовать для обхода этой цели.

## Прочее

- `fuzz/Cargo.lock` версионируется для воспроизводимости сборки фаззинг-крейта.
- `fuzz/target/`, `fuzz/artifacts/`, `fuzz/coverage/` игнорируются
  (`fuzz/.gitignore`).
- Корневой `cargo fmt --all`, `cargo test --workspace` и
  `scripts/check-feature-matrix.sh` каталог `fuzz/` не затрагивают: у него
  собственный `[workspace]`.

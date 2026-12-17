# Фаззинг `genitura` (`cargo-fuzz`)

Отдельный Cargo-workspace (`fuzz/Cargo.toml`), не входящий в корневой
workspace. Крейт `genitura` подключается с `default-features = false` и
фичами `["std", "serde"]`: `octant`, `simd` и тяжёлые данные для целей
фаззинга не нужны. Зависимости фаззинг-крейта: `libfuzzer-sys`, `serde`,
`serde_json` (с `float_roundtrip`, как в корневом workspace — иначе
десериализация собственного JSON-вывода может менять младший бит `f64`).

## Требования

- `cargo-fuzz`: `cargo install cargo-fuzz --locked`
- nightly-тулчейн: закреплён в `fuzz/rust-toolchain.toml`, поэтому команды
  можно запускать из каталога `fuzz/` (или явно `cargo +nightly fuzz ...`).

## Запуск

Из корня репозитория:

```bash
cargo +nightly fuzz build
cargo +nightly fuzz list
cargo +nightly fuzz run civil_datetime -- -runs=1000
cargo +nightly fuzz run tzid -- -runs=1000
cargo +nightly fuzz run serde_birth_data -- -runs=1000
cargo +nightly fuzz run serde_types -- -runs=1000
cargo +nightly fuzz run serde_natal_chart -- -runs=1000
cargo +nightly fuzz run serde_vedic -- -runs=1000
```

Быстрый smoke-прогон всех целей (корпус копируется во временный каталог и
не засоряет `fuzz/corpus/`):

```bash
scripts/fuzz-smoke.sh            # RUNS=1000 по умолчанию
RUNS=1000 scripts/fuzz-smoke.sh
```

Из каталога `fuzz/` те же команды работают без `+nightly`:

```bash
cd fuzz
cargo fuzz run civil_datetime -- -runs=1000
```

Новые единицы корпуса, найденные libFuzzer, пишутся в
`fuzz/corpus/<target>/`; артефакты падений — в `fuzz/artifacts/<target>/`
(оба каталога артефактов в `.gitignore`; seed-корпус — версионируется).

## Цели и инварианты

| Цель | Вход | Что проверяется |
|---|---|---|
| `civil_datetime` | произвольные UTF-8 байты как строка (`from_utf8_lossy`) | `CivilDateTime::parse_iso` не паникует; для `Ok`: год `0..=9999`, месяц `1..=12`, день в пределах `days_in_month`, час ≤ 23, минута/секунда ≤ 59, наносекунды ≤ 999_999_999, `julian_date()` конечен; `Display` — ASCII длины 19..=29 и повторно парсится в то же значение. Вход > 4096 байт не парсится (проверяется только ранний отказ по длине). |
| `tzid` | байт-селектор + payload (`0` — `TzId::new`, `1` — `FixedOffset::from_seconds(i32)`, `2` — `CivilDateTime::new`) | `TzId::new` принимает только канонические ASCII-имена ≤ 64 байт, `to_string()` совпадает с `as_str()`, принятое имя принимается повторно; `FixedOffset::from_seconds` принимает ровно `-86_399..=86_399`, `Display` начинается с `UTC`; `CivilDateTime::new` проверяет диапазоны года/месяца/дня/времени и `julian_date()` конечен. Для `Err` проверяется, что вход действительно вне диапазона. |
| `serde_birth_data` | до 64 КБ JSON | `serde_json::from_slice::<BirthData>`; для `Ok`: сериализация и roundtrip равны, `moment.utc().to_jd()` конечен, широта наблюдателя `< 90°`. |
| `serde_types` | байт-селектор `% 12` + JSON | По очереди `Moment`, `Observer`, `ChartOptions`, `Houses`, `Angles`, `Positions`, `AspectOptions`, `CivilDateTime`, `TimeZone`, `Aspect`, `PointPosition`, `Provenance` (до 64 КБ). Для `Ok`: сериализация → повторная десериализация → сериализация даёт тот же канонический JSON. |
| `serde_natal_chart` | до 64 КБ JSON | `serde_json::from_slice::<NatalChart>`; для `Ok`: roundtrip и стабильная сериализация, конечность JD момента, границ домов и долгот позиций. |
| `serde_vedic` | байт-селектор `% 10` + JSON | По очереди `NakshatraPosition`, `VedicChart`, `DashaTree`, `Ashtakavarga`, `Panchanga`, `Upagrahas`, `SudarshanaChart`, `TransitChart`, `ReturnChart`, `ProgressedChart` (до 64 КБ). Для `Ok`: roundtrip и стабильная сериализация. |

Ограничение длины для JSON-целей (64 КБ) защищает от затрат памяти на
заведомо огромных входах; `-max_len` libFuzzer поднимает до размера
наибольшего seed-файла (до 46 КБ у `VedicChart`). `serde_json` имеет
встроенный лимит глубины рекурсии (128), поэтому глубокие JSON не должны
переполнять стек.

Seed-корпус `fuzz/corpus/` сгенерирован из публичного API `genitura`:
валидные ISO-даты, IANA/fixed-смещения, JSON `BirthData`, `Moment`,
`Observer`, `ChartOptions`, `Houses`, `Angles`, `Positions`, `Aspect`,
`PointPosition`, `Provenance`, тропическая/сидерическая/драконическая
`NatalChart`, ведические и прогнозные типы. Для генерации `NatalChart`,
`TransitChart`, `ReturnChart`, `ProgressedChart` и `Upagrahas` одноразово
использовалась фича `octant` с `vendor/octant/data`; сами цели фаззинга
`octant` не требуют.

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
# Ожидаемо: без ошибок LeakSanitizer (exit 0; обычный -runs=1 / остановка вручную).
cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak
# Явное включение детектора утечек (значение по умолчанию для ASan-сборок):
ASAN_OPTIONS=detect_leaks=1 cargo +nightly fuzz run serde_types fuzz/regressions/serde_types_provenance_leak
```

`detect_leaks=0` больше не требуется; его можно использовать лишь как
временный обход при отладке сторонних проблем, а не для этой цели.

## Прочее

- `fuzz/Cargo.lock` версионируется для воспроизводимости сборки фаззинг-крейта.
- `fuzz/target/`, `fuzz/artifacts/`, `fuzz/coverage/` игнорируются
  (`fuzz/.gitignore`).
- Корневой `cargo fmt --all`, `cargo test --workspace` и
  `scripts/check-feature-matrix.sh` каталог `fuzz/` не затрагивают: у него
  собственный `[workspace]`.

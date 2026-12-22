# Changelog

Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/),
версии следуют [Semantic Versioning](https://semver.org/lang/ru/).

## [Unreleased]

Версия всех пакетов workspace в `Cargo.toml` пока остаётся **0.1.0**.
Разделы ниже фиксируют этапы v0.2 и v0.3, реализованные и подключённые к
фасаду; после повышения версии они станут `[0.2.0]` и `[0.3.0]`.

### Добавлено/изменено — per-body выбор теорий (`BodyTheory`) и FFI `"theories"`

- **`genitura-octant`/фасад:** единый `BodyTheory` для каждого из 10 тел
  (`Vsop87`, `Vsop2010`, `Vsop2013`, `Top2013`, `Top2010`, `ElpMpp02Llr`,
  `ElpMpp02De405`, `Elp2000`, `Numerical(NumericalSource)`), реэкспорт в
  `genitura::{BodyTheory}`, `prelude` и `genitura::octant`.
  `OctantConfig::{with_body_theory, set_body_theory, body_theory}` с
  валидацией совместимости пар «тело — теория»; дефолты сохранены (Sun —
  VSOP87E, Moon — ELP/MPP02 LLR, Mercury..Mars — VSOP2013, Jupiter..Pluto —
  TOP2013). `moon_theory()` теперь возвращает `Option<MoonTheory>` (`None`
  для численной или отключённой Луны) — **breaking change**; `theory()`/
  `with_theory`/`set_theory`/`with_moon_theory`/`set_moon_theory` сохранены.
  Установка теории для исключённой планеты снова включает её. Загружаются
  только нужные контейнеры; одинаковый численный файл открывается один раз.
  При численной Луне `earth_state`/`moon_geocentric_state` делегируются
  численному источнику. Модель настроенной конфигурации —
  `VSOP87E+configured per-body theories`.
- **`genitura-ffi`:** необязательное поле запроса верхнего уровня
  `"theories": {"Sun": "...", ...}` в Octant-режиме. Значения: аналитические
  `vsop87`, `vsop2010`, `vsop2013`, `top2010`, `top2013`; лунные
  `elpmpp02_llr`, `elpmpp02_de405`, `elp2000`; численные `jpl_de`, `de440s`,
  `de440`, `de441`, `de442s`, `de442`, `inpop21a`, `epm2021`,
  `epm2021h` и `named:<file.octant>`. Строгий парсинг: неизвестное
  тело/значение, неверный тип, лишние поля, несовместимая пара и недопустимое
  `named:`-имя → `invalid_request` со стабильным сообщением без эха ввода;
  валидное отсутствующее `named:`-имя → `data_error` без эха путей.
  `"theories": {}` допустим. Порядок применения: default →
  `use_vsop87_for_all_planets` → `planet_theories` (теперь также принимает
  `top2010`) → `moon_theory` → `exclude_bodies` → `theories` (последний слой;
  исключённая планета снова включается). Непустой `theories` с top-level
  `"numerical"` запрещён (`invalid_request`). Численные значения в
  `theories` работают при фиче `octant` даже без FFI-фичи `jpl` (адаптер
  включает `genitura-jpl`); top-level `"numerical"` по-прежнему требует
  `jpl` (`jpl_unavailable`). Валидный непустой `theories` без фичи `octant`
  → `octant_unavailable`. Обновлены `include/genitura.h` (полная схема,
  таблица совместимости, порядок, фичи, примеры) и
  `crates/genitura-ffi/README.md`.
- **Тесты:** новый `crates/genitura/tests/extensions_v9.rs` (экспорт
  `BodyTheory`, дефолты всех 10 тел, `with_body_theory`/`set_body_theory`/
  `body_theory`/`moon_theory`, валидация несовместимых пар, открытие
  смешанных аналитических и численных конфигураций с `body_info.source()`
  при наличии `local-data/octant`). В `crates/genitura-ffi/tests/ffi.rs`
  добавлены смешанный per-body `theories`, per-body численный DE440s и
  `named:`, INPOP21a при наличии файла, валидация без эха ввода, приоритет
  legacy+`theories`/повторное включение, `theories: {}` и проверки матрицы
  фич (`no-default`/`octant`/`jpl`).
- **Документация/CI:** README (раздел «Выбор теорий», FFI, фичи, команды
  тестов), CHANGELOG, краткие пометки в `docs/calibration/*`; в CI/скрипт
  матрицы добавлены `extensions_v9` (`jpl`/`serde,jpl`) и FFI-прогоны
  `--no-default-features --features octant`/`jpl`.

### Добавлено — Western-Extras: 7 гармоник, профекции Daily/Hourly, синастрия и композит

- **20 видов аспектов (`genitura-core`):** добавлены 7 гармоник
  `AspectKind::{Semiseptile (360/14°), Decile (36°), Tredecile (108°),
  Quindecile (24°), Vigintile (18°), Binovile (80°), Triseptile
  (3 × 360/7°)}` и константы `DEFAULT_ORB_{SEMISEPTILE,DECILE,TREDECILE,
  QUINDECILE,VIGINTILE,BINOVILE,TRISEPTILE}_DEG` (1.0/1.5/1.5/1.5/1.0/1.5/1.0).
  Профили `AspectOptions`: `extended_harmonics()` (синоним `extended()`) —
  7 новых, `full()` (синоним `all_with_harmonics()`) — все 20;
  `major()`/`minor()`/`all()`/`harmonics()`/`complete()` сохранены
  (`all()` — 11 классических, `complete()` — 13 с септилем/новилем).
  Внутренний лимит/формат serde `AspectOptions` — массив из **20** орбисов
  (`[Option<f64>; 20]`), формат JSON расширен с 13; прежние профили
  по-прежнему не включают новые гармоники.
- **Профекции Daily/Hourly и `ProfectionAnchor` (`genitura-predictive`):**
  `ProfectionLevel::{Annual, Monthly, Daily, Hourly}`,
  `ProfectionAnchor::{Ascendant (по умолчанию), Moon, Sun, Lot(LotKind)}`,
  универсальная `profection(natal, target, level, options)` и обёртки
  `daily_profection`/`hourly_profection`; `ProfectionOptions::anchor/get_anchor`;
  `Profection` получил `anchor()`, `day_index()`, `hour_index()`. Дневная
  профекция идёт от месячного дома по полным UTC-суткам (`day_index ∈ 0..=30`),
  часовая — от дневного по UTC-часам (`hour_index ∈ 0..=23`); границы UTC
  сдвигаются на 1 мс внутрь интервала из-за `f64`-разрешения юлианской даты.
  Serde обратно совместим: старый JSON без `anchor`/`day_index`/`hour_index`
  читается как `Ascendant`/`None`, `ProfectionOptions::default()` пишется как
  `{}`; некорректные индексы/уровни/периоды отклоняются.
- **Синастрия и композит (`genitura-predictive`):**
  `SynastryOptions`, `SynastryAspect`, `HouseOverlay`, `Synastry`,
  `synastry()` — только межкартные аспекты, флаги участия (тела всегда,
  углы по умолчанию включены, узлы/Лилит/жребии/Селена выключены), оверлеи
  домов в обе стороны, требование одинакового зодиака (`synastry.zodiac`);
  `CompositeOptions`, `CompositeChart`, `MidpointPolicy::ShortestArc`,
  `composite_chart()` — середины по кратчайшей дуге для позиций и домов
  (пересечение точек карт, `Derived` без движения), аспекты по
  `CompositeOptions::aspects()`, требование одинаковых `Zodiac` и
  `HouseSystem` (`composite.zodiac`/`composite.house_system`). Оба результата
  и опции поддерживают serde (`schema_version = 1`) с валидацией
  сортировки/инвариантов.
- **Фасад и тесты:** новые типы/функции экспортированы в корень и `prelude`
  (`genitura::predictive::*` покрывает всё); док-комментарии корня и
  `predictive` обновлены; добавлены `extensions_v8.rs` (доступ к API,
  20 видов/орбисы, сигнатуры, синтетические проверки, serde round-trip) и
  тесты `genitura-core`/`genitura-predictive`
  (`extended_harmonics.rs`, `profections.rs`, `synastry.rs`, `composite.rs`).

### Добавлено — Vedic-Extras: деептади-авастхи, варга-дипадья (Вимшопака) и йоги

- **Деептади-авастхи (`genitura-vedic::avastha`):** `DeeptadiAvastha` (11
  состояний: `Deepta`, `Swastha`, `Pramudita`, `Santa`, `Deena`, `Khala`,
  `Atikhala`, `Duhkhita`, `Vikala`, `Kopa`, `Vakra`; `Atikhala`/`Vakra` —
  расширения модели), `AvasthaDignity` (9 ступеней), `AvasthaFriendship::
  {Compound (по умолчанию), Natural}`, `AvasthaPriority::{AfflictionFirst
  (по умолчанию), DignityFirst}`, `RetrogradeMissingPolicy::{Ignore
  (по умолчанию), Error}`, `AvasthaOptions`, `PlanetAvastha`, `Avasthas`,
  `deeptadi_avastha()`, `avasthas()`; сожжение — через `CombustionPolicy`,
  опции мулатриконы/вредителя/ретро. Имена и соответствие ступеням — по
  традиции BPHS/Phaladeepika (оговорка в док-комментариях; внешний оракул не
  использовался).
- **Варга-дипадья / Вимшопака-бала (`genitura-vedic::varga_dipadya`):**
  `VargaDipadyaScheme::{Shadvarga, Saptavarga, Dasavarga, Shodasavarga
  (по умолчанию)}`, константы весов `SHADVARGA_WEIGHTS`/`SAPTAVARGA_WEIGHTS`/
  `DASAVARGA_WEIGHTS`/`SHODASAVARGA_WEIGHTS` (сумма 20),
  `VargaDipadyaDignityMode::{FullDignity (по умолчанию), RelationOnly}`,
  `VargaDipadyaDignity`, `VargaDipadyaBand` (`Negligible`/`Small`/`Moderate`/
  `Full`), `VargaDipadyaOptions`, `VargaDipadyaPart`, `PlanetVargaDipadya`,
  `VargaDipadyaReport`, `varga_dipadya()`. **Оговорка:** «варга-дипадья» —
  запрошенное имя; канонического классического фактора с таким названием нет,
  реализована **Вимшопака-бала** (BPHS 7.17–27); это не Шадбала и не заменяет
  `saptavargaja-bala`. Итоги `0…20`, ранги с делением мест, `is_strong` по
  порогу `strong_threshold` (15.0); узлы не входят.
- **Йоги (`genitura-vedic::yogas`):** `YogaKind` (23 вида: 5 Махапуруш,
  Gajakesari, Budhaditya, ChandraMangala, Sunapha/Anapha/Durudhura/Kemadruma,
  Vesi/Vasi/Ubhayachari, RajaYoga, DhanaYoga, ViparitaRajaYoga (Harsha/
  Sarala/Vimala), Amala, Saraswati, Lakshmi, Chatussagara, KalaSarpa),
  `YogaConnection`, `YogaConnectionOptions`, `LakshmiScheme::{Phaladeepika
  (по умолчанию), Bphs36}`, `YogaOptions`, `YogaOccurrence`, `YogaReport`,
  `yogas()`, `YOGA_REPORT_SCHEMA_VERSION = 1`. Правила: Панча-Махапуруша с
  опциями экзальтации/мулатриконы; Budhaditya с требованием несожжённого
  Меркурия (отключаемо); отмены Kemadruma (опция); Raja/Dhana — связь
  управителей кендры/триконы и домов `2/5/9/11` (соединение/взаимный
  аспект/обмен); Viparita — Phaladeepika 6.57 + опция ассоциаций дустхан;
  Amala/Saraswati (достоинство Юпитера опционально)/Lakshmi/Chatussagara.
  **Оговорка:** спорная KalaSarpa выключена по умолчанию
  (`include_kala_sarpa = false`) и помечается в `notes`; не реализованы
  32 Набхаса-йоги, все 66/30 обменов, Neecha-Bhanga и др. Отчёт
  детерминирован, serde валидирует сортировку/дубли/`schema_version`.
- **Фасад и тесты:** все новые типы/функции/константы экспортированы в
  корень и `prelude`; `Yoga` в корне по-прежнему из панчанги, йоги-отчёт —
  `YogaOccurrence` (алиас `yogas::Yoga` доступен только в модуле);
  `extensions_v8.rs` проверяет синтетические `avasthas`/`deeptadi_avastha`/
  `varga_dipadya`/`yogas` и serde round-trip.

### Добавлено — Sabian-License: загрузчик лицензируемых пользователем таблиц

- **`genitura-chart::sabian`:** `SabianSymbolTable`,
  `SabianSymbolMetadata`, `SabianError`, константы `SABIAN_SYMBOL_COUNT = 360`,
  `MAX_SABIAN_SYMBOL_CHARS = 2000`, `MAX_SABIAN_METADATA_CHARS = 4096`,
  `MAX_SABIAN_TABLE_BYTES = 4 МиБ`; `from_entries`, `from_json_str`,
  `from_json_file`, `to_json_string`, `metadata()`, `symbol_text()`;
  `SabianSymbolTable` реализует `SabianSymbolSource` и работает с
  `sabian_symbol`. JSON (`schema_version = 1`): обязательные `name`/`source`/
  `license`, опциональные `retrieved`/`language`/`notes`, `symbols` — объект
  `"1"`…`"360"` (канонические ключи, без пропусков/дублей) или массив из 360
  строк; текст непустой, без `\0`, ≤2000 символов Unicode; файл ≤4 МиБ.
  Экспорт всегда канонический объект. **Оговорка:** тексты Сабианских
  символов (оригинал/переводы) не вшиты и не поставляются из-за авторского
  права; библиотека предоставляет только загрузчик/индексацию, пользователь
  несёт ответственность за лицензию и соответствие текстов градусам.
- **Фасад и тесты:** новые имена в корне/prelude; тесты
  `crates/genitura-chart/tests/sabian_license.rs` и синтетическая таблица
  `"Synthetic N"` в `extensions_v8.rs` (реальные тексты не используются).

### Добавлено — FFI: численный backend в JSON и `jpl` в default-features

- **`genitura-ffi`:** необязательное поле запроса
  `"numerical": {"source": "<source>", "file": "<name>"?}`; допустимые
  `source`: `jpl_de`, `de440s`, `de440`, `de441`, `de442s`, `de442`,
  `inpop21a`, `epm2021`, `epm2021h`, `named`. Для `named` обязателен
  `file` (одиночное имя `.octant` в `data_dir`), для остальных `file`
  запрещён; конфликт с Octant-полями (`use_vsop87_for_all_planets`,
  `exclude_bodies`, `planet_theories`, `moon_theory`) → `invalid_request`;
  при выключенной фиче `jpl` → `jpl_unavailable`. Обновлены заголовок
  `include/genitura.h` и README. `default = ["octant", "jpl"]`, фичи
  `octant`/`jpl`; `--no-default-features` возвращает `octant_unavailable`/
  `jpl_unavailable`. Тесты с контейнерами пропускаются при их отсутствии
  (CI без `local-data` проходит); проверены `de440s`, `de440`, `named`,
  `jpl_de` и `inpop21a` (при наличии файла).

### Добавлено — QA JPL/Moon: fuzz `ffi_json`, property-тесты, `moon_backends` и benchmarks-v3

- **Fuzz:** добавлена восьмая цель `fuzz/fuzz_targets/ffi_json.rs` для
  C ABI/JSON-контракта `genitura-ffi` (валидный JSON-ответ, `schema_version:
  1`, `ok`, отсутствие паник/`NULL`, освобождение строк, LeakSanitizer);
  seed-корпус `fuzz/corpus/ffi_json/` — 54 файла (всего в корпусе **126**
  файлов); `fuzz/Cargo.toml` подключает `genitura-ffi` с default-фичами
  (`octant`, `jpl`); обновлены `fuzz/README.md` и `scripts/fuzz-smoke.sh`.
- **Property-тесты (`crates/genitura/tests/properties.rs`):** теперь **43**
  теста (включая serde-свойства), с фичей `jpl` — **48**; добавлены
  проверки JPL/DE440s (открытие контейнеров, состояния, окно валидности),
  ELP/MPP02-дефолта Octant и FFI JSON-фрагментов.
- **Бенчмарк `moon_backends` и отчёт `docs/calibration/benchmarks-v3.md`:**
  сравнение ELP/MPP02 LLR (дефолт), ELP/MPP02 DE405, ELP2000-82B и
  `JplEphemeris` DE440s. Ключевые цифры быстрого прогона 2026-12-22 UTC:
  `state_moon` — LLR ~473 µs, DE405 ~491 µs, ELP2000 ~1.05 ms, JPL DE440s
  ~3.28 ms; `apparent_position` Луны — LLR ~4.9 ms, JPL ~40 ms;
  `NatalChart::compute` — дефолт ~859 ms против ELP2000 ~993 ms. Машина была
  загружена, цифры шумные и не являются SLA/baseline.
- **CI/скрипт:** в job `jpl` добавлены `extensions_v8` (`jpl` и `serde,jpl`)
  и `properties` с `jpl`/`serde,jpl`; в `scripts/check-feature-matrix.sh` —
  аналогично; обновлены README/NOTICE (счётчик seed, лицензии).

### Изменено — фасад, документация и тесты v0.8

- `crates/genitura/src/lib.rs`: экспорт 7 новых `DEFAULT_ORB_*`, `Sabian*`-
  загрузчика, профекций `ProfectionAnchor`/`profection`/`daily_profection`/
  `hourly_profection`, синастрии/композита, ведических авастх/варга-дипадьи/
  йогов в корень и `prelude`; обновлены док-комментарии корня, `vedic` и
  `predictive`.
- Новый интеграционный тест `crates/genitura/tests/extensions_v8.rs` (7
  тестов; синтетика + vendor Octant, без `local-data`).
- README (разделы западных аспектов, ведических экстра-расширений, профекций,
  синастрии/композита, Сабианских символов, FFI, фаззинга, ограничений и
  дорожной карты), NOTICE (Сабианские тексты и зависимости), CHANGELOG.

### Добавлено — Octant v5 `d8b44ba`: ELP/MPP02 по умолчанию, `MoonTheory`/`Top2010` и `genitura-jpl`

- **Вендорный Octant обновлён до `d8b44ba` (v5):** контейнеры
  `format_version = 5` с чанковым SHA-256; добавлены крейты
  `octant-elpmpp02`, `octant-spk`, `octant-jpl` и поддержка INPOP21a /
  EPM2021 / EPM2021H. Вендорные данные VSOP87/ELP2000-82B пересобраны в v5.
- **Адаптер `genitura-octant`:** новый `MoonTheory::{ElpMpp02Llr (default),
  ElpMpp02De405, Elp2000}`, методы `OctantConfig::{with_moon_theory,
  set_moon_theory, moon_theory}`; `PlanetTheory::Top2010` (контейнер
  `top2010.octant`). Дефолт Луны изменён с ELP2000-82B на ELP/MPP02 (LLR);
  планетарные дефолты — VSOP2013 (Меркурий–Марс) и TOP2013 (Юпитер–Плутон) —
  сохранены. `open`/`open_with_config` загружают только нужные контейнеры:
  дефолту обязательны `vsop87e.octant`, `elpmpp02-llr.octant`,
  `vsop2013.octant`, `top2013.octant`.
- **Новый крейт `genitura-jpl`:** `JplEphemeris` (псевдоним
  `NumericalEphemeris`) реализует `Ephemeris` поверх `octant-jpl`/`octant-spk`:
  контейнеры JPL DE440/DE440s/DE441/DE442/DE442s, INPOP21a, EPM2021,
  EPM2021H и произвольные `.octant` по имени файла (`open`, `open_named`,
  `open_source`, `open_de440*`, `open_inpop21a`, `open_epm2021*`),
  `NumericalSource` и константы имён файлов. Поворот ICRF/J2000 →
  эклиптика J2000 с frame bias IAU 2006. Данные не входят в поставку.
- **Фасад (`genitura`):** фича `jpl = ["dep:genitura-jpl",
  "genitura-jpl/std"]` (не по умолчанию), модуль `jpl` и реэкспорт
  `JplEphemeris`, `NumericalEphemeris`, `NumericalSource` (и констант имён
  файлов) в корень/prelude; `MoonTheory` реэкспортирован из `genitura-octant`
  в корень/prelude/`octant`. Обновлены док-комментарии.
- **FFI (`genitura-ffi`):** необязательное поле запроса `"moon_theory"`
  (`"elpmpp02_llr"` по умолчанию, `"elpmpp02_de405"`, `"elp2000"`; неизвестное
  значение → `invalid_request`), `deny_unknown_fields` сохранён; обновлены
  `include/genitura.h` и README. Тест vendor-данных использует
  `"moon_theory": "elp2000"` без `local-data`; добавлен тест дефолтного
  ELP/MPP02 при наличии данных и негативный тест неизвестной теории.
- **Тесты и CI:** новый `crates/genitura/tests/extensions_v7.rs` (типы и
  дефолты Octant v5; экспорт/имена источников JPL и сценарий `de440s.octant`
  при наличии данных); в `.github/workflows/ci.yml` и
  `scripts/check-feature-matrix.sh` добавлены clippy с `jpl`, проверки
  `genitura --features jpl` (включая `--no-default-features --features
  std,jpl`), `cargo test -p genitura-jpl` и `extensions_v7`.
- **Документация:** README (данные v5, обязательные/опциональные файлы,
  получение и конвертация, лицензии fetch-only, `MoonTheory`/`Top2010`/
  `JplEphemeris`/`NumericalEphemeris`/`NumericalSource`, фича `jpl`,
  ограничения и дорожная карта), NOTICE (коммит Octant, ELP/MPP02,
  JPL/NAIF SPK, INPOP21a, EPM2021/EPM2021H), калибровочные отчёты
  (`accuracy-de440.md`, `v0.2-v0.3.md`) — примечание, что старые цифры
  по Луне относятся к ELP2000-82B.

### Добавлено — калибровка ELP/MPP02 (LLR) против DE440 после Octant v5

- **Пересчёт точности нового дефолта (`docs/calibration/accuracy-de440.md`
  §0):** временный Rust-harness (вне репозитория) с `OctantEphemeris::open`
  (ELP/MPP02 LLR + VSOP87E + VSOP2013/TOP2013) против
  `JplEphemeris::open_de440` (`de440.octant` v5) на 20 датах 1600–2400
  (`YYYY-01-01 12:00 UTC`, одинаковый `apparent_position`, D7 без
  гравитационного отклонения). Фактические max `|Δλ|`: Луна **0.181″**
  (было 14.917″ на ELP2000-82B; улучшение ≈82×), 1900–2026 — **0.019″**
  (было 0.746″), 1950–2026 — **0.010″** (было 0.317″); топоцентрическая
  Луна — **0.182″** (было 14.972″), 1900–2026 — **0.020″**; Солнце 0.254″,
  Меркурий 0.203″, Венера 0.643″, Марс 0.229″, Юпитер 0.063″, Сатурн
  0.053″, Уран 2.800″, Нептун 0.499″, Плутон 42.368″ (TOP2013). Оракул
  DE440/DE440s на 50 парах дал нулевые расхождения; ELP/MPP02 DE405 —
  0.249″ (хуже LLR по λ). Исторические таблицы §1–§7 помечены как
  ELP2000-82B; объяснены отличия от прежнего Skyfield-отчёта (сетка +
  реализация оракула; Jupiter 0.057″ → 0.063″, Pluto 46.952″ → 42.368″
  из-за отсутствия 1734-03-21 в новой сетке). Обновлены README (блок
  точности, дорожная карта), `docs/calibration/v0.2-v0.3.md` §12 и этот
  CHANGELOG. Runtime-код, пороги тестов, `vendor/**` и `local-data/**` не
  менялись; коммитов нет.

### Добавлено — калибровка против JPL DE440 (1600–2400)

- **Отчёт `docs/calibration/accuracy-de440.md`:** независимая калибровка
  видимых геоцентрических/топоцентрических положений (20 дат 1600–2400,
  одинаковые TT/TDB и UT1, оракул Skyfield 1.55 + полный `de440.bsp`, без
  гравитационного отклонения). Фактические максимумы `|Δλ|`: Sun 0.259″,
  Moon 14.924″ (1900–2026 — 0.746″), Mercury 0.208″, Venus 0.648″, Mars
  0.224″, Jupiter 0.057″, Saturn 0.062″, Uranus 2.807″ (дрейф TOP2013),
  Neptune 0.506″, Pluto 46.952″; топо-Луна 14.972″ (совр. 0.750″);
  `|ΔGAST|` 0.00837″, `|Δε_true|` 0.00392″, `|ΔASC|` 0.0184″, `|ΔMC|`
  0.0086″. Оговорки: без гравитационного отклонения (до ~0.54″ у Юпитера в
  1700), в DE440 нет сегментов центров Марса…Плутона (остаток спутников
  ~0.01–0.05″), сетка 20 дат, формальная таблица допусков не утверждена.
- **Документация:** `docs/calibration/accuracy-v2.md` дополнен ссылкой и
  помечен как исторический Moshier-отчёт (Swiss 2.10.03 `FLG_MOSEPH`, не
  DE440); README обновляет раздел точности — основным отчётом является
  DE440. Runtime-код и пороги тестов не менялись.

### Добавлено — Vedic-Remaining: переменная длина года, точные арудхи, Шадбала, варга-Аштакаварга

- **Переменная длина даша-года (`genitura-vedic`, `year`):** `YearLongitudeProvider`,
  `YearArithmetic`, `VariableYearCalendar::{from_ephemeris, from_provider}`;
  модели `YearLength::{SolarReturn { frame, mean_or_true }, SolarLongitude360,
  Tithi360}` (границы лет — численный поиск с кэшем, внутри года линейная
  интерполяция; `year_days()` для переменной модели — средняя длина года;
  подпериоды делят фактический интервал пропорционально долям лет).
  Функции с календарём: `vimshottari_dasha_with_calendar`,
  `yogini_dasha_with_calendar`, `chara_dasha_with_calendar`,
  `chara_dasha_from_signs_with_calendar`,
  `sudarshana_dasha_with_calendar`,
  `sudarshana_dasha_from_signs_with_calendar` (и методы `DashaOptions`).
  Старые функции без календаря для переменных моделей возвращают
  `Error::Input` с полем `year_length`.
- **Точнодолготные арудхи:** `ArudhaMode::ExactLongitude`,
  `ArudhaLongitudePadas`, `arudha_longitude_padas`,
  `arudha_longitude_padas_from_graha_longitudes` — правило
  `P = (2·L − A_h) mod 360°` с исключением по знаку (`+270°`);
  `arudha_padas` в этом режиме возвращает знаки точных пад.
- **Шадбала:** `IshtaKashtaPhala` (`ishta_kashta()`), сожжение
  `CombustionPolicy::{Standard, Disabled}` / `CombustionInfo`
  (`combustion()`), `BaladiAvastha` / `BaladiAvasthaRule::{Direct,
  OddForwardEvenReverse}` (`baladi_avastha()`), точная Чешта через
  `ShadbalaOptions::with_mean_longitude_and_sighrochcha` (кендра
  `(средняя − сигхрочча) mod 360°`, `/3`).
- **Варга-Аштакаварга:** `ashtakavarga_for_varga`,
  `ashtakavarga_for_varga_with_options` — знаки грах/Лагны выбранной варги
  подставляются в те же таблицы Парашары (соглашение, контрольные суммы
  BAV/SAV те же).
- **Упаграхи:** `SunriseDefinition::FixedSixEighteenLmt` (неклассическая
  опция JHora, окно 06:00/18:00 LMT по долготе наблюдателя) и
  `UpagrahaOptions::with_sunrise_definition`.
- **Фасад и тесты:** перечисленные типы/функции экспортированы в корень и
  `prelude` (`genitura::vedic::*` покрывает всё); обновлены док-комментарии;
  тесты `genitura-vedic` (`variable_year.rs`, `extras_v2.rs`) и фасада
  `extensions_v6.rs` (синтетика + vendor Octant).

### Добавлено — Western-Remaining: септиль/новиль, планетарные возвраты, converse/аспектные дирекции

- **Гармонические аспекты (`genitura-core`):** `AspectKind::{Septile,
  Novile}` (точные углы `360/7°` и `40°`), константы
  `DEFAULT_ORB_SEPTILE_DEG`/`DEFAULT_ORB_NOVILE_DEG` (1.5°),
  `AspectOptions::{harmonics, complete}`: `all()` по-прежнему 11 классических
  видов, `complete()` — все 13, `harmonics()` — только септиль/новиль;
  serde `AspectOptions` хранит 13 орбисов.
- **Планетарные возвраты (`genitura-predictive`):** `ReturnKind::Planetary(Body)`,
  `planetary_return`/`planetary_return_after` — первый момент `t >= target`,
  когда видимая геоцентрическая тропическая долгота тела равна натальной
  (первое пересечение в любом направлении, включая ретроградное; окна поиска
  по телам Mercury 240 сут … Pluto 92000 сут). `Sun`/`Moon` делегируют
  соляру/лунару; Pluto требует данных эфемериды. Реальные данные проверяют
  возвраты Mars, Jupiter, Saturn; остальные тела реализованы, но не все
  проверены реальными данными.
- **Первичные дирекции (`genitura-predictive`):** `DirectionMode::{Direct,
  Converse, Both}` (converse-дуга `(360° − прямая) mod 360°`),
  `DirectionAspect::{Conjunction, Sextile, Square, Trine, Opposition}` (лучи
  `±A`, кроме оппозиции `180°`), `PrimaryDirectionOptions::{direction_mode,
  aspects, max_orb_degrees}`; поля `PrimaryDirection::{direction_mode,
  aspect, ray_degrees}`. `max_orb_degrees` — фильтр по остаточной
  эклиптической долготе луча; дата и дуга дирекции остаются точными.
- **Фасад и тесты:** новые имена экспортированы в корень/prelude
  (`genitura::predictive::*` покрывает всё); обновлены док-комментарии;
  тесты `genitura-core`, `genitura-predictive`
  (`aspect_harmonics.rs`, `planetary_returns.rs`, `primary_directions.rs`),
  фасада `minor_aspects.rs` и `extensions_v6.rs`.

### Ограничения (актуально после v0.8)

- **Ведические:** переменные модели года поддержаны только через
  `*_with_calendar`/`YearArithmetic`; в `SolarReturn` модели
  `SolarYearFrame::{Sidereal, Tropical}` при постоянной айанамше дают
  одинаковые границы; нет граха-арудх и арудх варг; другие школы авастх,
  кроме Балади и Деептади (`avastha`), не реализованы; «варга-дипадья»
  (`varga_dipadya`) — запрошенное имя, фактически реализована Вимшопака-бала
  (BPHS 7.17–27); отдельных классических таблиц для варга-Аштакаварги и
  пороговой классификации BAV/SAV нет; для сожжения доступны только
  стандартные орбисы (`Standard`/`Disabled`); без явной средней
  долготы/сигхроччи Чешта Марса–Сатурна остаётся упрощённой шкалой; йоги
  реализованы для 23 видов (`yogas`) — не реализованы 32 Набхаса-йоги, все
  66/30 обменов, Neecha-Bhanga и др., спорная KalaSarpa выключена по
  умолчанию; специальные лагны не реализованы; внешний численный оракул для
  школьных правил не использовался.
- **Западные:** проверены реальными данными только возвраты Mars, Jupiter,
  Saturn (остальные тела реализованы без полной реальной проверки); Pluto
  требует контейнера/теории; экзотические гармоники сверх 20 реализованных
  видов аспектов не добавлены; интерпретаций нет; профекции — только
  `Annual`/`Monthly`/`Daily`/`Hourly` с опорой `ProfectionAnchor`
  (ASC/Луна/Солнце/жребий), произвольные опоры/домовые школы не
  поддерживаются; композит поддерживает только `MidpointPolicy::ShortestArc`
  и требует одинаковых `Zodiac`/`HouseSystem` (синастрия — одинакового
  зодиака); `ApplyingState::Unknown` сохраняется для точек без
  скорости/точного аспекта.
- **Сабианские символы:** тексты (оригинал/переводы) не входят в библиотеку
  из-за авторского права; `SabianSymbolTable` — только загрузчик/экспортёр
  пользовательских лицензированных JSON-таблиц, ответственность за лицензию
  на пользователе.
- **FFI:** `default = ["octant", "jpl"]`; `genitura-ffi` на WASM/в браузере
  не поддерживается; контейнеры `numerical` — только одиночные
  `.octant`-файлы в `data_dir`; большие DE/EPM-контейнеры открываются
  заметно дольше `de440s`.
- **Калибровка:** DE440-отчёт — сетка 20 дат без гравитационного отклонения
  и без сегментов центров Марса…Плутона; формальная таблица допусков не
  утверждена, пороги тестов на полной сетке не обновлялись; внешние
  школьные правила не калибровались; цифры `benchmarks-v3.md` сняты на
  загруженной машине и шумные (нужен baseline на выделенном раннере).

### Добавлено — Stronger через Шадбалу, BPHS 51, раздельная Санката и калибровка v2 (`genitura-vedic`, `genitura`)

- **`CoLordPolicy::Stronger` через Шадбалу (`genitura-vedic`):**
  `co_lord_strength_with_options(chart, sign, &ShadbalaOptions)` сравнивает
  планетного управителя (Марс для Скорпиона, Сатурн для Водолея) по полной
  Шадбале (`total_virupas`), а узел (Кету/Раху) — по явно документированной
  знаковой оценке `graha_strength(...).total() × NODE_VIRUPAS_PER_POINT`
  (`NODE_VIRUPAS_PER_POINT = 60.0 = VIRUPAS_PER_RUPA`). Сравнение идёт в
  вирупах; при равенстве (допуск `1e-9`) выбирается основной управитель
  (`tie_broken() == true`). `CoLordStrength` получил
  `primary_shadbala()`, `primary_virupas()`, `co_lord_virupas()` и геттеры
  (`sign`, `primary`, `co_lord`, `selected`, `tie_broken`,
  `primary_strength`, `co_lord_strength`); `ArudhaOptions` — геттеры
  `shadbala_options()`, `effective_shadbala_options()` и сеттеры
  `with_shadbala_options(...)`, `without_shadbala_options()`. `co_lord_strength`
  сохранён и вызывает вариант с `ShadbalaOptions::default()`;
  `graha_strength`/`CoLordStrength::primary_strength`/`co_lord_strength`
  сохранены для обратной совместимости. `arudha_padas` передаёт опции
  Шадбалы из `ArudhaOptions`, `arudha_padas_from_graha_signs` для `Stronger`
  по-прежнему возвращает `Error::Input` (`arudha.co_lord_policy`).
  **Поведенческое изменение:** выбранный соуправитель может отличаться от
  прежнего выбора по упрощённой трёхфакторной модели (например, Сатурн по
  Шадбале сильнее Раху в Водолее даже при дебитации Сатурна в Овне).
  **API/serde:** `CoLordStrength` и `ArudhaOptions` больше не реализуют
  `Eq` (только `PartialEq`, из-за `f64`/`ShadbalaOptions`); новое поле
  `ArudhaOptions::shadbala_options` необязательно при десериализации
  (`serde(default)`), старые JSON читаются; `CoLordStrength` сериализует
  новые поля с обратной совместимостью старых документов.
- **Раздельная Санката (`genitura-vedic`, `dasha`):**
  `SankataLords::RahuFirstHalfKetuSecond` реализован: 8-летняя Санката
  раскладывается на два последовательных 4-летних корневых периода
  `Graha(Rahu)` и `Graha(Ketu)`; у каждого свои антардаши по стандартному
  циклу йогинь от слота Санкаты (`4 · w / 36` лет); цикл — 9 корней,
  `ClipAtBirth` и `cycles > 1` поддержаны.
- **Полная антардаша-схема BPHS 51 (`genitura-vedic`, `dasha`):**
  `CharaAntardashaScheme::Bphs51` реализует классический порядок BPHS
  51.5–12 (12 равных частей): старт — сильнейший по занятости из MD-раши и
  7-й от неё (при равенстве — MD-раша), направление вперёд для нечётного
  знака и назад для чётного; подвижный знак — все 12 подряд, фиксированный —
  каждый 6-й (шаг ±5), двойственный — сам знак, кендры от него, кендры
  5-го и 9-го от него. Пресет `CharaDashaOptions::bphs_classical()`
  использует `Bphs51`.
- **Фасад (`genitura`):** `co_lord_strength_with_options` и
  `NODE_VIRUPAS_PER_POINT` добавлены в корень и `prelude` (полный API —
  `genitura::vedic::*`); обновлены док-комментарии корня и модуля `vedic`.
  Новый интеграционный тест `crates/genitura/tests/extensions_v5.rs`:
  доступ через корень/`prelude`/`vedic`, синтетический сценарий `Stronger`
  (Шадбала Марса/Сатурна, вирупа-шкала узла, `with_shadbala_options`),
  создание деревьев с `Bphs51` и раздельной Санкатой и serde round-trip
  опций/дерева под фичей `serde`.
- **Калибровка и документация:** добавлен отчёт
  `docs/calibration/accuracy-v2.md` (сетка 1600–2400, 19 дат, Swiss 2.10.03
  Moshier `FLG_MOSEPH`, не DE440: фактические максимумы по долготе — Солнце
  0.24″, Меркурий 0.21″, Венера 0.63″, Марс 0.32″, Юпитер 1.20″, Сатурн
  0.42″, Уран 0.71″, Нептун 5.52″, Плутон 54.31″, Луна 14.74″ на 2400
  (0.78″ в 1900–2026), топо-Луна 15.58″, MeanNode 0.65″, TrueNode 22.82″,
  MeanLilith 3.02″, TrueLilith 111.44″, айанамши ≤0.0181″, GAST vs ERFA
  ≤0.0083″, дома при одинаковых ARMC/ε ≤0.0005″ по куспидам, 228 полярных
  ошибок совпали, возвраты до 1.70 с; расхождение Swiss `sidtime` с ERFA до
  8.63″ — ограничение оракула). Формальная таблица допусков не утверждена,
  пороги тестов на полной сетке не обновлялись. Обновлены `README.md`
  (Stronger/Шадбала, даши, ограничения, дорожная карта, калибровка, тесты) и
  `docs/calibration/v0.2-v0.3.md` (ссылка на accuracy-v2 и короткий раздел
  о проверках Stronger/Bphs51/Санкаты).

### Добавлено — Шадбала и Дрик-бала (`genitura-vedic`, `genitura`)

- **Модуль `shadbala` (`genitura-vedic`):** полная Шадбала (шесть сил) и
  Дрик-бала для семи грах (`SHADBALA_GRAHAS`; Раху/Кету не входят).
  Реализованы стхана-бала (учча, саптаваргаджа по D1/D2/D3/D7/D9/D12/D30 с
  разложением `SaptavargajaPart`, оджа-югма-рашьянша, кендради, дреккана),
  диг-бала, кала-бала (натхоннатха, пакша, трибхага,
  варша-маса-дина-хора, аяна, юддха), чешта-бала (Солнце = аяна, Луна =
  пакша, Марс–Сатурн — кендра из опции или шкала движения по скорости),
  найсаргика-бала и дрик-бала (спхута-дришти, схема `Bphs27_19` по
  умолчанию или `QuarterOnly`). Единицы — вирупы (`VIRUPAS_PER_RUPA = 60`);
  минимумы BPHS 27.32–33 (`SHADBALA_REQUIRED_MINIMUM_VIRUPAS`,
  `required_minimum_virupas`) и `PlanetShadbala::{total_virupas,
  total_rupas, required_minimum_*, ratio, is_strong}`.
- **Опции и метаданные:** `ShadbalaOptions` с явным контекстом времени
  (`with_hours_from_midnight`, `with_day_window` по умолчанию 06:00–18:00,
  `with_vara`), явными варша/маса-управителями, айанамшой, кендрой Чешты,
  `MissingCheshtaPolicy::{Zero, Error}`, схемами `SaptavargajaScheme`
  (`BphsSanthanam`/`Sripati`), `MoolatrikonaScope` (`D1Only`/`AllVargas`),
  `YuddhaRule` и `DrikBalaScheme`. `VedicChart`/`VedicPoint` получили
  метаданные эфемерид (`PointEphemeris`: широта, расстояние, скорость,
  `Motion`) и сдвиг зодиака (`ephemeris`, `latitude`, `distance_au`,
  `speed_deg_per_day`, `motion`, `with_point_ephemeris`,
  `zodiac_offset_degrees`, `with_zodiac_offset_degrees`); `from_natal`
  заполняет их из `NatalChart`.
- **Фасад (`genitura`):** в корень реэкспортированы `Shadbala`,
  `ShadbalaOptions`, `PlanetShadbala`, `SthanaBala`, `KalaBala`,
  `CheshtaBala`, `DrikBala`, `DrikAspect`, `YuddhaEvent`, `SaptavargajaPart`,
  `SaptavargajaDignity`, `SaptavargajaScheme`, `MoolatrikonaScope`,
  `CheshtaSource`, `CheshtaMotion`, `MissingCheshtaPolicy`, `YuddhaRule`,
  `DrikBalaScheme`, `VarshaMasaDinaHoraBala`, `shadbala`,
  `required_minimum_virupas`, `SHADBALA_GRAHAS`,
  `SHADBALA_REQUIRED_MINIMUM_VIRUPAS`, `VIRUPAS_PER_RUPA`; в `prelude` —
  основное подмножество (`Shadbala`, `ShadbalaOptions`, `PlanetShadbala`,
  `SthanaBala`, `KalaBala`, `CheshtaBala`, `DrikBala`, `shadbala`).
  Документация корня/`vedic` обновлена; `genitura::vedic::*` по-прежнему
  покрывает весь API.
- **Тесты:** новый интеграционный тест фасада
  `crates/genitura/tests/shadbala.rs` (доступность через
  корень/prelude/`vedic`, инварианты 7 планет и единиц, опции и ошибки,
  метаданные `VedicChart`, реальная карта на vendor Octant без `local-data`,
  serde round-trip под `feature = "serde"`), а также 12 интеграционных
  (9 без `serde` + 3 под `serde`) и 12 юнит-тестов в `genitura-vedic` (ручные
  BPHS-расчёты, схемы, ошибки, serde).
- **Ограничения:** точная Чешта для Марса–Сатурна требует средней долготы/
  сигхроччи (без них используется явно упрощённая шкала скорости либо
  кендра); нет Ишта/Каштха-пхал, сожжения/авастх, варга-дипадьи и
  варга-Аштакаварги; внешний численный оракул не использовался — контрольные
  значения сверены с формулами BPHS и ручными расчётами. (Интеграция в
  `CoLordPolicy::Stronger` добавлена выше; узел оценивается соглашением
  `NODE_VIRUPAS_PER_POINT`.)

### Изменено — оптимизация гелиоцентрики (`genitura-astro`)

- **Кэширование матрицы фрейма на эпоху:** в
  `heliocentric_positions_for_epochs` матрица «J2000 → истинная эклиптика
  даты» и её производная (`FrameTransform`) теперь вычисляются один раз на
  момент и применяются ко всем телам эпохи (ранее — на каждое тело×эпоху, с
  повторным вычислением базовой матрицы внутри производной); состояние
  Солнца по-прежнему запрашивается один раз на момент. Публичные сигнатуры,
  семантика, дата-мажорный порядок, ошибки, границы диапазона и
  односторонняя производная у границ сохранены; батч по-прежнему бит-в-бит
  равен одиночным вызовам (добавлен unit-тест на границах диапазона).
- **Замеры (быстрый режим criterion, 2026-12-19, тот же CPU):** батч
  `8 эпох × 8 тел` в `TrueEclipticOfDate` — **441.91 µs** [393.92; 477.17]
  против **6.8945 ms** до оптимизации (~15.6×); `single_mars_of_date_x8` —
  **378.64 µs** [362.35; 400.28] против 694.57 µs; `EclipticJ2000` —
  **10.758 µs** [9.6698; 11.828] (в пределах шума быстрого прогона).
  Подробности и оговорки — `docs/calibration/benchmarks-v2.md` §2.

### Изменено — fuzz, property-тесты, бенчмарки и документация

- **Fuzz:** корпус `fuzz/` расширен до **7** целей (`serde_advanced`
  добавлена ранее) и **72** seed-файлов (6 + 12 + 2 + 17 + 3 + 10 + 22);
  `fuzz/README.md` и `README.md` отражают фактические числа и цели.
  **Property-тесты:** `crates/genitura/tests/properties.rs` содержит
  **36** тестов (**34** без `serde` + **2** под `serde`), включая
  гелиоцентрику, Селену/Сабиан, профекции/дирекции и шодхану/пинду/силу.
- **Бенчмарки и отчёты:** обновлены `docs/calibration/benchmarks-v2.md`
  (новые цифры гелиоцентрики после оптимизации), `README.md` (раздел
  «Шадбала и Дрик-бала», ограничения, дорожная карта, тестирование,
  актуальные числа fuzz/property), `docs/calibration/v0.2-v0.3.md` (§9
  «Шадбала/Дрик-бала» с фактическими проверками и замерами).
- **Ограничения (актуально):** полная Шадбала и Дрик-бала реализованы и
  интегрированы в `CoLordPolicy::Stronger` (планета — полная Шадбала, узел —
  соглашение `graha_strength × NODE_VIRUPAS_PER_POINT`); остаются
  ограничения: нет Ишта/Каштха-пхал, сожжения/авастх, точной Чешты без
  средней долготы/сигхроччи, нет варга-Аштакаварги. Упрощённые
  `graha_strength`/`co_lord_strength` сохранены для обратной совместимости.

### Добавлено — минорные аспекты, семь герметических жребиев и гелиоцентрические положения

- **Минорные аспекты (`genitura-core`, `genitura-chart`):**
  `AspectKind` расширен шестью минорными видами: `Semisextile` (30°),
  `Semisquare` (45°), `Quintile` (72°), `Sesquiquadrate` (135°),
  `Biquintile` (144°), `Quincunx` (150°); всего 11 видов. Добавлены
  константы орбисов `DEFAULT_ORB_SEMISEXTILE_DEG = 2.0`,
  `DEFAULT_ORB_SEMISQUARE_DEG = 2.0`, `DEFAULT_ORB_QUINTILE_DEG = 1.5`,
  `DEFAULT_ORB_SESQUIQUADRATE_DEG = 2.0`, `DEFAULT_ORB_BIQUINTILE_DEG = 1.5`,
  `DEFAULT_ORB_QUINCUNX_DEG = 3.0` (реэкспортированы в корень/prelude/core).
  `AspectOptions` получил профили `minor()` (только 6 минорных) и `all()`
  (все 11); `default()` и `major()` по-прежнему включают только 5 мажорных,
  поведение `NatalChart` по умолчанию не изменилось. Serde `AspectOptions`
  хранит 11 орбисов. Септиль/новиль и другие гармоники не добавлены.
- **Семь герметических жребиев (`genitura-core`, `genitura-chart`):**
  `LotKind` расширен до семи жребиев Павла Александринского в каноническом
  порядке `Fortune`, `Spirit`, `Eros`, `Victory`, `Necessity`, `Courage`,
  `Nemesis` (`docs/conventions/astronomy.md` §6.5) с формулами дня/ночи.
  Все семь всегда добавляются в `Positions` `NatalChart` (`Derived`,
  широта `0°`, без скорости/расстояния/`Motion`); если нужные тела
  исключены из `PointSet`, их долготы вычисляются отдельно в том же
  фрейме и зодиаке. Инвариант `Fortune + Spirit ≡ 2·ASC (mod 360°)`.
  Аспекты к жребиям включаются `AspectOptions::include_lots(true)`
  (по умолчанию `false`); жребии проецируются в сидерический/драконический
  зодиак сдвигом зодиака. `NatalChart::lot(lot)` работает для любого из
  семи. Serde валидирует полноту/порядок жребиев. Лимиты обновлены:
  `Positions` (serde) и `VedicChart` (serde) — до **30** позиций
  (`MAX_POSITIONS`, `MAX_VEDIC_POINTS`); `NatalChart` по умолчанию содержит
  **27** позиций (14 расчётных точек + 6 углов + 7 жребиев), с `True` Лилит
  и Селеной — 29; `all_bodies()` — 23. Произвольные арабские жребии сверх
  семи не реализованы.
- **Гелиоцентрические положения (`genitura-astro`, `genitura`):** новые
  типы `HeliocentricFrame::{EclipticJ2000, TrueEclipticOfDate}`,
  `HeliocentricPosition` (долгота, широта, расстояние AU, аналитическая
  скорость долготы, `Motion`, фрейм) и функции
  `heliocentric_position`/`heliocentric_positions` (батч дата-мажорно).
  Вычисляются геометрически как `r_bary(body) − r_bary(Sun)` и
  `v_bary(body) − v_bary(Sun)` по `Ephemeris::state` (TDB), без светового
  времени, аберрации и топоцентрики; `Ephemeris::earth_state` не
  используется. `TrueEclipticOfDate` применяет матрицу frame bias IAU 2006
  + прецессии P03 + нутации IAU 2000B + истинной наклонности даты (и её
  производную для скорости). `Motion` — знак производной гелиоцентрической
  долготы, не геоцентрическая ретроградность. Луна допустима (~1 а.е.),
  для Солнца — `EphemerisError::UnsupportedBody { body: Body::Sun, .. }`.
  Экспортированы в корень/prelude фасада и `genitura::astro`; serde
  проверяет инварианты и согласованность `Motion` со знаком скорости.
- **Фасад и тесты:** добавлены интеграционные тесты
  `crates/genitura/tests/extensions_v4.rs` (экспорт корня/prelude,
  синтетическая гелиоцентрическая геометрия, профили аспектов и константы
  орбисов, семь жребиев, лимит 30 позиций), `tests/lots.rs`,
  `tests/minor_aspects.rs`, `tests/heliocentric.rs` (реальные данные
  Octant + независимый оракул Swiss/Moshier); обновлены
  `tests/{chart,draconic,lilith,selena,serde}.rs`. Обновлены `README.md`
  (разделы о минорных аспектах, жребиях, гелиоцентрике, сводная таблица
  дефолтов/лимитов и ограничения) и
  `docs/calibration/v0.2-v0.3.md` (фактические сверки гелиоцентрики,
  ручные формулы/инварианты аспектов и жребиев).

### Добавлено — шодхана/шодхья-пинда Аштакаварги и движок силы соуправителей

- **Шодхана и пинда (`genitura-vedic`, новый модуль
  `ashtakavarga_shodhana`):** опциональный слой поверх готовой
  `Ashtakavarga`, не меняющий базовые BAV/SAV. Добавлены `ShodhanaOptions`
  (псевдоним `AshtakavargaReductionOptions`), `TrikonaZeroRule`
  (`PreserveIfAnyZero` по умолчанию, `ZeroThirdIfTwoZeros`),
  `ShodhanaAshtakavarga` (строки после триконы `soav`/`rav`, итоговые
  `ekadhipati`, пинды, опции, `checks()`), `ShodhyaPinda`
  (`rasi_pinda`, `graha_pinda`, `total`), `ShodhanaChecks` и функции
  `trikona_shodhana_row`, `ekadhipati_shodhana_row`, `shodhana`,
  `shodhana_from_chart`, `ashtakavarga_with_shodhana`, `shodhya_pinda`,
  `shodhya_pindas`, `graha_signs_from_chart`, `occupied_signs_from_chart`,
  константы `SHODHYA_RASI_MULTIPLIERS`/`SHODHYA_GRAHA_MULTIPLIERS` (PVR
  Table 28/29). Трикона/экадхипати включены по умолчанию, пинда — по
  `with_pinda(true)` и только для 7 планет (для Лагны — явная ошибка).
  Занятость знаков и знаки грах по карте заполняются автоматически;
  узлы учитываются флагом `nodes_occupy_signs` (по умолчанию `true`).
- **Движок силы и `CoLordPolicy::Stronger` (`genitura-vedic`, новый модуль
  `strength`; обновлён `arudha`):** прозрачная упрощённая оценка
  `GrahaStrength`/`CoLordStrength`/`GrahaDignity`/`StrengthFactor`/
  `StrengthFactorKind`/`StrengthReason`, функции `graha_strength` и
  `co_lord_strength` (позже выбор `Stronger` переведён на Шадбалу — см.
  верхний раздел Unreleased). Учитываются три фактора: достоинство в знаке
  (`+6/+5/+4/+2/0/−2/−6`), целознаковый дом (`+5/+4/+3/+1/0/−3`) и
  полученные граха-дришти (`+1`/`−1`); это не полная Шадбала (нет
  стхана-балы по градусам/варгам, диг/кала/чешта/найсиргья/дриг-балы,
  сожжения, варга-дипадьи). `CoLordPolicy::Stronger` в `arudha_padas`
  сравнивает Марс/Кету (Скорпион) и Сатурн/Раху (Водолей), при равенстве
  детерминированно выбирает основной управитель (`tie_broken()`); чистая
  `arudha_padas_from_graha_signs` без домов/аспектов по-прежнему возвращает
  `Error::Input` (`arudha.co_lord_policy`). Serde-поддержка новых типов с
  проверкой инвариантов.
- **Фасад и тесты:** новые имена реэкспортированы в корень `genitura` и
  `prelude` (ключевые) и доступны через `genitura::vedic::*`.
  Интеграционные тесты — `crates/genitura/tests/vedic_advanced.rs`
  (синтетические карты: экспорт, `Stronger`, контрольные суммы и пинды,
  serde), а также `crates/genitura-vedic/tests/{arudha_strength,
  ashtakavarga_shodhana}.rs`.

### Добавлено — истинная Лилит в прогнозах, профекции и первичные дирекции

- **Истинная Лилит (`LilithKind::True`) в прогнозном слое
  (`genitura-predictive`):** транзиты, вторичные прогрессии и солнечные
  дуги принимают `EphemerisPoint::Lilith(LilithKind::True)` в `PointSet`
  (`TransitOptions::points`, `ProgressionOptions::points`;
  `ChartPoint::Lilith(True)` в натальной карте для дуг); карта соляра/лунара
  получает её через `ReturnOptions::chart_options(ChartOptions::new().points(...))`.
  Расчёт идёт через `lilith_position`, точка получает
  `PositionOrigin::Derived`, широту/скорость/motion и участвует в аспектах;
  наборы точек по умолчанию Лилит не содержат. Serde-схемы прогнозных карт
  и позиций уже поддерживают `True`.
- **Профекции (`genitura-predictive`, новый модуль `profections`):**
  `ProfectionOptions`, `Profection`, `ProfectionPeriod`, `ProfectionLevel`
  (`Annual`/`Monthly`), `annual_profection`, `monthly_profection`,
  `sign_lord`. Знаки — Whole Sign от знака ASC в зодиаке карты; годовая
  профекция `house = (полных_лет mod 12) + 1`; месячная сдвигается на дом
  за полный календарный месяц от годовщины (`month_index 0..=11`). Возраст
  и периоды считаются по UTC-дате, границы периодов — `00:00 UTC`,
  `29.02 → 28.02` в невисокосный год; `lord` — основной традиционный
  управитель знака. `Profection`/`ProfectionPeriod` имеют валидирующий serde
  и редактированный `Debug`.
- **Первичные дирекции (`genitura-predictive`, новый модуль
  `primary_directions`):** `PrimaryDirectionOptions`, `PrimaryDirection`,
  `PrimaryDirectionMethod::PlacidusSemiArc`, `DirectionKey::{Naibod,
  Ptolemy}`, `PTOLEMY_DEGREES_PER_YEAR`, `primary_directions`. Прямые
  (direct) телесные конъюнкции по пропорциональным полудугам Плацида;
  ключ по умолчанию `Naibod` (`0.9856°/год`), альтернатива `Ptolemy`
  (`1°/год`); по умолчанию сигнификаторы ASC/MC, промиссоры — 7 планет,
  максимальный возраст 100 лет. Результат отсортирован по дате UTC, затем
  промиссору/сигнификатору; дата — `birth + years × 365.24219` суток;
  циркумполярные/отсутствующие точки — `Error::Input`. Ограничения: только
  direct-конъюнкции, без converse, аспектных лучей и орбиса.
- **Фасад и тесты:** новые имена реэкспортированы в корень `genitura` и
  `prelude` и доступны через `genitura::predictive::*`; обновлены
  док-комментарии. Интеграционные тесты — `crates/genitura/tests/predictive_advanced.rs`
  (профекции, дирекции, True Lilith в транзите/прогрессии/соляре/дуге,
  serde), а также `crates/genitura-predictive/tests/{predictive_true_lilith,
  profections,primary_directions}.rs`.

### Добавлено — C ABI (`genitura-ffi`) и WASM-проверка

- **Новый крейт `genitura-ffi` (`publish = false`):** C ABI/JSON-обёртка
  `schema_version = 1` для расчёта натальной карты; сборка как `cdylib`,
  `staticlib` и `rlib`. Экспорт: `genitura_version`,
  `genitura_natal_chart_json`, `genitura_string_free`; заголовок
  `crates/genitura-ffi/include/genitura.h`, документация и JSON-схемы —
  `crates/genitura-ffi/README.md`. Фича по умолчанию `octant`; без неё
  запросы карты возвращают JSON-ошибку `octant_unavailable`. Владение
  строками — за вызывающим (освобождение ровно один раз), `NULL`-запрос
  безопасен, невалидный UTF-8/JSON/запрос дают типизированные `error.kind`,
  паника ловится `catch_unwind` и превращается в JSON-ошибку `panic`;
  глобального изменяемого состояния нет. `unsafe` локализован в
  `crates/genitura-ffi/src/ffi.rs` с `// SAFETY:`-комментариями (в остальных
  крейтах `#![forbid(unsafe_code)]`). Новых сторонних зависимостей нет.
- **WASM и CI:** `genitura` собирается под `wasm32-unknown-unknown` без
  адаптера Octant с `--no-default-features --features std` и `std,serde`;
  в `.github/workflows/ci.yml` добавлены jobs `ffi` (тесты default и
  `--no-default-features`, сборка библиотек) и `wasm` (две проверки
  `cargo check`), а `scripts/check-feature-matrix.sh` дополнен FFI- и
  WASM-шагами (WASM пропускается, если target не установлен).
- **Тесты:** `crates/genitura-ffi/tests/ffi.rs` (C ABI, JSON-ошибки,
  владение, потоки, vendor-данные во временном каталоге, без
  `GENITURA_TEST_DATA_DIR`); `README.md` и CHANGELOG обновлены.

### Добавлено — fuzz-корпус `cargo-fuzz` и smoke-скрипт

- **Отдельный workspace `fuzz/` (`fuzz/Cargo.toml`):** шесть целей
  cargo-fuzz — `civil_datetime`, `tzid`, `serde_birth_data`, `serde_types`,
  `serde_natal_chart`, `serde_vedic`; seed-корпус `fuzz/corpus/` из **47**
  файлов, регрессионный вход
  `fuzz/regressions/serde_types_provenance_leak`, описание целей/инвариантов
  и ограничений — `fuzz/README.md`. `genitura` подключается с
  `default-features = false`, фичами `std,serde`; зависимости фаззинга
  (`libfuzzer-sys` и др.) — dev-only вне поставки.
- **Smoke-скрипт `scripts/fuzz-smoke.sh`:** собирает цели, копирует корпус во
  временный каталог и прогоняет все цели (`RUNS=1000` по умолчанию) с
  включённым **LeakSanitizer** (`ASAN_OPTIONS=detect_leaks=1` и
  `-detect_leaks=1`). Утечка `Provenance` при десериализации исправлена в
  `3464d1a` (owned-строки вместо `Box::leak`; см. раздел «Исправлено» ниже),
  регрессия проверяется тем же входом под LeakSanitizer.

### Изменено — актуализированы ограничения и документация

- **README и калибровка:** добавлены разделы о шодхане/пинде и упрощённом
  движке силы (не Шадбала), профекциях, первичных дирекциях, истинной Лилит в
  прогнозах, Селене, Сабианских индексах, Хироне (не поддерживается), FFI,
  WASM и fuzz; обновлены «Общие ограничения», «Дорожная карта» и
  `docs/calibration/v0.2-v0.3.md` (новый раздел с фактическими проверками
  новых слоёв). В README отражены фактические ограничения: Хирон не
  поддерживается; `no_std` не поддерживается; нет converse/аспектных
  первичных дирекций и орбисов; нет Аштакаварги варг; нет полной Шадбалы;
  нет текстов Сабианских символов; `genitura-ffi` не предназначен для
  WASM/браузера; крейты не публикуются в crates.io.
- **NOTICE:** уточнены разделы о Селене (только явная конвенция, без
  сторонних эфемерид/`seorbel.txt`), Сабианских текстах (не включены), fuzz
  (dev-only `cargo-fuzz`/`libfuzzer-sys`) и FFI (без новых сторонних
  зависимостей).

### Добавлено — Селена (Белая Луна) и Сабианские индексы

- **Модель (`genitura-core`):** добавлены `ChartPoint::Selena` и
  `EphemerisPoint::Selena`, тип `SelenaConvention` с валидируемыми
  параметрами (`mean_seven_year`, `uniform`, getters, `longitude_at`,
  `speed_deg_per_day`) и константы `SELENA_DEFAULT_*`. Селена — фиктивная
  символическая точка, а не астрономический объект; `SelenaConvention`
  задаёт равномерное движение в тропическом зодиаке даты
  (`longitude = lon0 + 360°·(jd_tt − epoch)/period_days`, без
  прецессии/нутации/светового времени/аберрации, широта `0°`). Конвенция по
  умолчанию **условная**: 7 юлианских лет (`2556.75` сут), `242.22°` на
  `2000-01-01T00:00:00 TT` (`JD 2451544.5`), как в распространённом
  описании «Селены/Белой Луны» (П. Глоба; `seorbel.txt` Swiss Ephemeris в
  сторонних источниках); это не авторитетный стандарт, параметры можно
  переопределить.
- **Хранение (`genitura-core`):** `PointSet` расширен с `u16` до `u32`
  (17 битов: 10 тел + 4 узла + `Mean`/`True` Лилит + Селена); serde
  сериализует канонический список до 17 точек (`Selena` после Лилит);
  `PointSet::default_chart()` и `PointSet::all_bodies()` Селену не включают.
  Лимиты обновлены: `Positions`/`NatalChart` — до 25 позиций (до 1500
  аспектов), прогнозные валидаторы и `VedicChart` — под 25 позиций и
  Селену.
- **Опции (`genitura-core`):** `ChartOptions::selena_convention(...)` и
  `get_selena_convention()`; в serde JSON поле `selena_convention`
  необязательно (`#[serde(default)]`) — старые документы получают
  конвенцию по умолчанию.
- **Расчёт (`genitura-astro`):**
  `selena_position(moment: &Moment, convention: &SelenaConvention) -> Result<DerivedPosition, Error>`
  — проверяет диапазон `[1600-01-01, 2401-01-01)` TT, возвращает долготу по
  конвенции, широту `0°`, постоянную скорость и `Motion::Direct`; эфемерида
  не требуется.
- **Карта (`genitura-chart`):** `NatalChart::compute`, builder
  (`selena_convention`), `batch` и serde поддерживают
  `EphemerisPoint::Selena`/`ChartPoint::Selena`: проекция
  Tropical/Sidereal/Draconic, дом, `PositionOrigin::Derived`, аспекты;
  serde-валидация сверяет позицию с моментом и конвенцией.
- **Прогнозный слой (`genitura-predictive`):** транзиты, вторичные
  прогрессии и дирекции принимают `ChartPoint::Selena`; транзит/прогрессии
  считают Селену по конвенции из опций натальной карты, дирекции
  наследуют позицию из натальной карты.
- **Сабианские градусы (`genitura-chart::sabian`):** `SabianDegree`
  (приватные поля, геттеры `sign`, `degree_in_sign` 0..=29,
  `degree_number` 1..=30, `index` 1..=360, `longitude`),
  `sabian_degree(longitude)`, трейт `SabianSymbolSource` и
  `sabian_symbol(longitude, source)`. Соглашение: `[n−1, n)` градусов →
  индекс `n` (`0°00′–0°59′` Овна = Овен 1). Тексты Сабианских символов
  **не вшиваются** из-за авторских прав — только индексация и подключаемый
  пользовательский источник. `SabianDegree` поддерживает serde с проверкой
  согласованности полей.
- **Фасад (`genitura`):** `selena_position`, `SelenaConvention`,
  `SabianDegree`, `SabianSymbolSource`, `sabian_degree`, `sabian_symbol`
  реэкспортированы в корень, `prelude`, `genitura::astro`/`genitura::chart`.
- **Тесты и документация:** unit-тесты `genitura-core` (`SelenaConvention`),
  `genitura-astro` (`selena_position`), `genitura-chart` (`sabian`),
  интеграционные `crates/genitura/tests/selena.rs` (значения конвенции,
  пользовательская конвенция, зодиаки, дома, аспекты, батч, ошибки) и
  `tests/sabian.rs` (границы, 360 градусов, провайдер текстов), расширены
  `tests/serde.rs` (round-trip и подмена JSON для Селены, `SabianDegree`,
  транзитов/дирекций). Обновлены `README.md`, `NOTICE`,
  `docs/calibration/v0.1.md`.

### Исправлено — утечка памяти при десериализации `Provenance`

- **`genitura-core`:** `EphemerisInfo` и `ModelVersions` хранят поля как
  owned-строки (`String`; `revision: Option<String>`) вместо `&'static str`.
  Serde-десериализация больше не использует `leak_static_str`/`Box::leak` и
  не оставляет строки из входного JSON в памяти навсегда (утечка, найденная
  fuzz-целью `serde_types`; репро
  `fuzz/regressions/serde_types_provenance_leak` оставлен регрессионным
  тестом). Валидация непустых строк и лимита 256 байт, а также JSON-формат
  `Provenance` сохранены.
- **Изменения API (`genitura-core`):** конструкторы `EphemerisInfo::new` и
  `ModelVersions::new` принимают строки через `impl Into<String>`
  (`revision` — `Option<&str>`); геттеры `engine()`, `model()`,
  `raw_frame()`, `raw_time_scale()` и геттеры `ModelVersions` возвращают
  `&str`, `revision()` — `Option<&str>` (вместо `&'static str`). Поле
  `engine` ошибок `EphemerisError::{UnsupportedBody, InvalidOutput, Backend}`
  стало `String`, чтобы сохранять произвольный идентификатор движка.

### Добавлено — истинная (оскулирующая) Лилит

- **Модель (`genitura-core`):** `LilithKind` расширен вариантом `True`
  (`Mean` сохранён; enum `#[non_exhaustive]`, `Display`, `serde`). `True` —
  истинная/оскулирующая Лилит (апогей мгновенной оскулирующей орбиты Луны),
  не «натуральная»/интерполированная. В `PointSet` для `True` выделен
  отдельный бит (15-й; набор вмещает 16 точек: 10 тел + 4 узла +
  `Mean`/`True` Лилит). `PointSet::default_chart()` по-прежнему включает
  только `Mean` и не включает Плутон; `PointSet::all_bodies()` не изменился.
  Serde `PointSet` сериализует канонический список до 16 точек с `True`
  после `Mean`. Лимиты `Positions`/`NatalChart` обновлены до 24 позиций
  (до 1380 аспектов).
- **Расчёт (`genitura-astro`):**
  - `true_lilith(ephemeris, moment) -> Result<DerivedPosition, Error>` —
    оскулирующий апогей по геоцентрическому состоянию Луны
    (`moon_geocentric_state`): `h = r × v`,
    `e = (v × h)/μ − r/|r|`, апогей `−e`,
    `μ = G(M_Земля + M_Луна)` DE440 (с использованием только `GM_Земля`
    апогей смещается на ~7°). Вектор переводится из эклиптики J2000 в
    истинную эклиптику даты существующей матрицей прецессии–нутации, как для
    истинного узла; скорость долготы — центральная разность 0.01 сут по
    полному расчёту (у границ диапазона/валидности — односторонняя).
  - `lilith_position(ephemeris, moment, kind)` — явный выбор `Mean`/`True`;
    `mean_lilith(moment)` без изменений сигнатуры и результата.
  - Оскулирующий апогей по определению колеблется вокруг средней Лилит с
    амплитудой порядка ±30° и месячным периодом — это документировано как
    свойство определения, а не ошибка; средняя Лилит остаётся стабильной.
- **Карта и фасад (`genitura-chart`, `genitura`):** `NatalChart::compute`,
  builder и `batch` поддерживают `EphemerisPoint::Lilith(LilithKind::True)`:
  проекция в Tropical/Sidereal/Draconic через существующий
  `zodiac_offset_degrees`, дом, `PositionOrigin::Derived`,
  широта/скорость/motion. Serde-валидация `Position`/`PointSet`/`NatalChart`
  принимает `True` и проверяет согласованность позиции с `PointSet`.
  `true_lilith`/`lilith_position` реэкспортированы в корень `genitura` и
  `prelude` (также доступны через `genitura::astro::*`).
- **Тесты и документация:** unit-тесты `genitura-astro`
  (`tests_m3b::true_lilith_*`), новый `crates/genitura/tests/lilith.rs`
  (экспорт через корень/prelude/astro, mean vs true, карта с `Mean`+`True` и
  только `True`, Tropical/Sidereal/Draconic, batch, serde round-trip и
  негативные проверки, односторонняя скорость на границах 1600/2400),
  расширены `crates/genitura/tests/serde.rs`, `genitura-core` тесты и
  `README.md`. Числа точности и разделение «проверено / ограничение
  ELP2000» — в `docs/calibration/v0.1.md`.
- **Точность (важно):**
  - **Проверено (определение на состояниях Луны Swiss Moshier, 5 дат
    1900–2100):** истинная Лилит совпадает с Swiss `SE_OSCU_APOG` в пределах
    **0.124″ по долготе** и **0.009″ по широте** (скорость центральной
    разностью отличается от analytic derivative Swiss до 0.0194°/сут при
    совпадении знака движения).
  - **Фактические отклонения Octant ELP2000-82B + VSOP87E от Swiss
    (Moshier)** на пяти контрольных датах: долгота/широта — 1900-01-01
    **30.19″/2.47″**, 1990-06-15 **9.65″/0.55″**, 2000-01-01
    **75.17″/4.33″**, 2024-01-01 **21.09″/1.78″**, 2100-01-01
    **106.06″/8.25″**. Допуски теста: **120″/15″** по долготе/широте и
    **0.03°/сут** по скорости (фактический максимум Δскорости 0.0121°/сут).
  - **Ограничение ELP2000-82B:** это не подгонка под Swiss и не полная
    калибровка 1600–2400; оскулирующие элементы усиливают ошибку лунной
    теории, поэтому истинная Лилит расходится сильнее истинного узла.
    Средняя Лилит не изменилась и остаётся в пределах **<2″ по долготе** и
    **<0.1″ по широте**; на контрольных датах средняя и истинная Лилит
    различаются на 3.99–23.42°.

### Добавлено — панчанга, Сударшана-даша и 28-накшатровая схема с Абхиджит

- **Панчанга (`genitura-vedic`, новый модуль `panchanga`):**
  - типы `Paksha { Shukla, Krishna }`, `Tithi` (индекс `1..=30`, имя/пакша,
    `full_name`, `is_purnima`/`is_amavasya`), `Yoga` (27 йог в классическом
    порядке), `Karana` (7 подвижных `Bava…Vishti` + 4 фиксированных
    `Kimstughna, Shakuni, Chatushpada, Naga`; `from_number(1..=60)`),
    `PanchangaOptions` (`vara: Option<Vara>`, по умолчанию `None`) и
    `Panchanga` с приватными полями/геттерами (`tithi`, `paksha`,
    `nakshatra` 27-схемы, `yoga`, `karana`/`karana_number`, `vara`, доли
    титхи/йоги/караны).
  - функции `panchanga_from_longitudes(sun, moon)`,
    `panchanga_from_longitudes_with_vara`, `panchanga_with_options`,
    `panchanga`, `panchanga_with_vara`.
  - формулы: титхи `floor(norm(moon − sun)/12°)+1` (1–15 Шукла, 16–30
    Кришна), йога `floor(norm(sun + moon)/(13°20′))+1`, карана
    `floor(norm(moon − sun)/6°)+1`; карана 1 — `Kimstughna`, 2..57 — семь
    подвижных по кругу, 58 `Shakuni`, 59 `Chatushpada`, 60 `Naga`. Границы
    полуоткрытые, `floor`, нормализация `0..360°`, допуск `1e-12`. На
    точной границе Sun 0°/Moon 12° — титхи 2 `Dwitiya` и карана 3 `Balava`
    (`Bava` занимает `[6°, 12°)`). Отсутствие Солнца/Луны в карте даёт
    `Error::Input` с полем `sun`/`moon`. Вар-день по умолчанию не
    подставляется по гражданской дате (классически он считается от
    восхода, которого `VedicChart` не содержит).
- **Сударшана-даша (`genitura-vedic`, новый модуль `sudarshana_dasha`):**
  `SudarshanaAnchor::{AllThree, StrongestOfThree, Lagna}`,
  `SudarshanaDashaOptions` (`year_length` по умолчанию `FixedDays(365.25)`,
  `levels` 1..=3, `cycles` по умолчанию 1, `anchor` по умолчанию
  `AllThree`), `SudarshanaPeriod` (`house`, `level`, `start < end`,
  `fraction`, `signs() -> [Sign; 3]`/`sign()`/`sign_for_wheel`, `wheel`,
  `children`, `contains`), `SudarshanaDashaChecks`, `SudarshanaDasha`
  (`roots`, `periods`, `active_at`/`active_periods_at`, `checks`,
  `anchor`/`anchor_instant`, `effective_wheel`), функции `sudarshana_dasha`,
  `sudarshana_dasha_with_options`, `sudarshana_dasha_from_signs`.
  Правила: 12 домов-дат по 1 году (цикл 12 лет), антардаши и
  пратьянтардаши — 12 равных частей с отсчётом вперёд от знака/дома даши;
  старт от `chart.moment().utc()`, интервалы `[start, end)`, переменные
  `YearLength` отклоняются как в остальных дашах. `StrongestOfThree`
  реализован упрощённо: выбирается опорный знак с максимумом грах
  (tie-break `Lagna → Moon → Sun`), без полного движка силы; для
  `from_signs` (занятость неизвестна) вырождается в Лагну. Отсутствие
  Луны/Солнца в карте — `Error::Input` с полем `moon`/`sun`.
- **28-накшатровая схема с Абхиджит (`genitura-vedic`, `nakshatra`):**
  добавлены `Nakshatra::Abhijit` (индекс 27, номер 28; `ALL` остаётся из 27,
  `ALL_28` — из 28), `NakshatraScheme::WithAbhijit`, константы
  `ABHIJIT_START_DEGREES = 276°40′`, `ABHIJIT_END_DEGREES = 280°53′20″`,
  `ABHIJIT_SPAN_DEGREES`, `abhijit_span()`, методы
  `start/end_degrees_28`, `start/end_degrees_in_scheme`, `lord_opt`,
  `is_abhijit`. В `WithAbhijit` 28 полуоткрытых интервалов покрывают
  `0..360°` без разрывов/перекрытий: Уттара-Ашадха укорочена до `276°40′`,
  Абхиджит — `[276°40′, 280°53′20″)`, Шравана начинается с `280°53′20″`;
  27-схема по умолчанию не изменилась. У Абхиджит нет управителя
  Вимшоттари (`lord_opt() == None`; `lord()` для совместимости возвращает
  управителя 27-схемы в той же долготе); регулярных пад нет — дуга делится
  на 4 равные части по `1°03′20″`, `pada_sign` — знак D9 фактической
  долготы. Даши (`dasha.rs`) принудительно берут 27-позицию Луны/Лагны даже
  для карты с `WithAbhijit`.
- **Serde:** валидируемые `Serialize`/`Deserialize` для новых типов
  панчанги (`Paksha`, `Tithi`, `Yoga`, `Karana`, `PanchangaOptions`,
  `Panchanga`), Сударшана-даши (`SudarshanaAnchor`,
  `SudarshanaDashaOptions`, `SudarshanaPeriod`, `SudarshanaDashaChecks`,
  `SudarshanaDasha` со `schema_version: 1`) и обновлённая валидация
  `NakshatraPosition`/`NakshatraScheme` с Абхиджит (запрет Абхиджит в
  27-схеме, проверка совместимого управителя и интервала схемы). В
  `genitura-vedic` добавлена dev-зависимость `serde_json` для тестов.
- **Фасад и документация:** новые типы/функции реэкспортированы в корень
  `genitura` и `prelude` (`Panchanga`, `PanchangaOptions`, `Paksha`,
  `Tithi`, `Yoga`, `Karana`, `panchanga*`, `SudarshanaDasha*`,
  `SudarshanaPeriod`, `SudarshanaAnchor`, `SudarshanaDashaChecks`,
  `sudarshana_dasha*`, `ABHIJIT_START_DEGREES`/`ABHIJIT_END_DEGREES`;
  `NakshatraScheme` уже был в корне/prelude) и доступны через
  `genitura::vedic::*`. Обновлены док-комментарии модуля `vedic`/корня,
  `README.md` (возможности, соглашения и ограничения) и этот журнал.
- **Тесты:** новый синтетический интеграционный набор
  `crates/genitura/tests/vedic_extras.rs` (не зависит от
  `GENITURA_TEST_DATA_DIR`): экспорт через корень/prelude/`vedic`,
  контрольные точки панчанги и карта, Сударшана-даша (периоды/цикл/
  границы/`active_at`/опоры/ошибки), границы Абхиджит, `lord_opt`,
  покрытие 28 интервалов `0..360°`, даши на 27-схеме и serde round-trip под
  `#[cfg(feature = "serde")]`. Дополнительно тесты внутри
  `genitura-vedic` (`tests/panchanga.rs`, `tests/sudarshana_dasha.rs`,
  `tests/abhijit_nakshatra.rs`, `tests/serde_extras.rs`).

### Добавлено — драконический зодиак (этап 2: `0° Овна` = Северный лунный узел)

- **Модель (`genitura-core`):** `DraconicNode::{MeanNorth, TrueNorth}`
  (`#[non_exhaustive]`, `Clone/Copy/Debug/PartialEq/Eq/Hash`, `Display`,
  `serde`), новый вариант `Zodiac::Draconic(DraconicNode)` (перечисление
  остаётся `#[non_exhaustive]`). Драконическая долгота —
  `normalize(тропическая видимая долгота даты − долгота Северного узла на
  момент карты)`; единый поворот всех долгот (позиции тел/узлов/Лилит, углы,
  границы и мадхья домов, жребии), широты/расстояния/скорости/движение не
  меняются; аспекты считаются по спроецированным долготам; дома — в
  тропической геометрии с проекцией (Whole Sign начинается от `0°`
  драконического зодиака, то есть от Северного узла).
- **Проекция (`genitura-chart`):** публичный
  `zodiac_offset_degrees(ephemeris, moment, zodiac) -> Result<f64, Error>`
  (`0` для `Tropical`, истинная айанамша для `Sidereal`, долгота Северного
  узла для `Draconic(MeanNorth|TrueNorth)`). Добавлены
  `angles_with_ephemeris` и `houses_with_ephemeris`; существующие
  `angles`/`houses` сохраняют сигнатуры и прежнее поведение для
  тропического/сидерического зодиака, а для драконического возвращают
  `Error::Input` (`field = "zodiac"`) с указанием использовать варианты с
  эфемеридой или `NatalChart`. `NatalChart::compute`/builder поддерживают все
  три зодиака, считают сдвиг один раз и используют его для углов, домов и
  проекции всех точек; `NatalChart::ayanamsha()` остаётся `Some` только для
  `Sidereal`, добавлен `NatalChart::zodiac_offset_degrees() -> Option<f64>`
  (`None` для `Tropical`, `Some(сдвиг)` для `Sidereal`/`Draconic`).
- **Прогнозный слой (`genitura-predictive`):**
  - транзиты проецируются узлом **на транзитный момент** (натальные позиции
    остаются в натальном зодиаке);
  - вторичные прогрессии и `ProgressedAngles::DailyHouses` — узлом **на
    прогрессированный момент**;
  - солнечная дуга для драконического зодиака — разность драконического
    Солнца прогрессированного момента и драконического Солнца натального
    момента (как и для сидерического, с опорой каждого момента);
  - соляры/лунары по-прежнему ищутся по видимой геоцентрической тропической
    долготе, а карта возврата строится в зодиаке натальной карты с узлом на
    момент возврата (Северный узел в такой карте — `0°`);
  - проверки `Zodiac` в `transit_chart`/`secondary_progressions`/
    `solar_arc_directions`/`natal_body_longitude` обновлены на общую
    `zodiac_projection`, ставшие неактуальными ветки `match` заменены.
- **Serde:** `DraconicNode` и `Zodiac::Draconic` round-trip; в `NatalChart`
  добавлено необязательное при чтении поле `zodiac_offset_degrees`
  (`Option<EclipticLongitude>`), проверяемое на согласованность с айанамшой
  для сидерической карты и обязательное для драконической. Для драконической
  карты при десериализации `ayanamsha == None`, проверяются структурные
  инварианты (позиции/дома/углы/аспекты); согласованность с узлом без
  эфемериды не пересчитывается. Десериализация `TransitChart`/
  `ProgressedChart` проверяет `ayanamsha` по зодиаку без эфемериды.
- **Тесты и документация:** новый `crates/genitura/tests/draconic.rs`
  (равномерный поворот всех долгот, узел `0°`/`180°`, неизменность
  широт/расстояний/скоростей/движения, дома/углы/жребии/аспекты,
  `house_of`, средний ≠ истинный узел, `angles_with_ephemeris`/
  `houses_with_ephemeris`, ошибка старых `angles`/`houses`, инварианты
  транзитов/прогрессий/дуги/возвратов, serde-кейсы в `serde.rs`). Обновлены
  `README.md` и этот журнал.

### Тесты и бенчмарки

- **Property-тесты (`crates/genitura/tests/properties.rs`):** новый
  детерминированный набор на `proptest = "=1.11.0"` (MSRV 1.85) с
  фиксированным seed и без записи регрессий на диск. Проверяются:
  нормализация `EclipticLongitude`/`GeographicLongitude`/`AyanamshaValue`
  для произвольных конечных `f64` (включая `±1e300`, `-0.0`, кратные 360°),
  отклонение `NaN`/`Inf`/внедиапазонных широт; аспекты (канонический порядок,
  orb, симметрия, валидация `AspectOptions`); дома всех 10 систем на
  случайных датах/широтах обоих полушарий и fallback-политиках (валидные
  `Houses` с суммой дуг 360° и согласованным `house_of` либо типизированная
  `HouseError`); `normalize_degrees_360` и сферические↔декартовы round-trip;
  ортогональность матриц вращения/прецессии/нутации и паритет пакетных
  астро-функций с одиночными; накшатры/пады и все 16 варг; контрольные суммы
  Аштакаварги (`BAV = [48,49,39,54,56,52,39,49]`, SAV 337/386) и гочара;
  деревья Вимшоттари (120 лет), Йогини (36 лет) и Чара-даши; инварианты
  `NatalChart` и `batch == single`; линейность вторичных прогрессий, дуги,
  транзиты, соляр/лунар на синтетическом `Ephemeris`; `serde` round-trip
  ключевых типов под фичей `serde`. Набор не зависит от
  `GENITURA_TEST_DATA_DIR` и проходит с ним и без него.
- **Бенчмарки (`crates/genitura/benches/{astro,chart,vedic,predictive}.rs`):**
  criterion 0.7.0 (`harness = false`, `autobenches = false`), синтетический
  `Ephemeris` с круговыми орбитами. Группы: пакетные нутация/прецессия–
  нутация/видимые положения (`Kernels::detect`, сравнение с
  `--features force-scalar`), `NatalChart::compute` и `batch(100)`
  (последовательно и с `--features parallel`), `VedicChart::from_natal`/
  даши/Аштакаварга/гочара, транзиты/вторичные прогрессии/солнечные дуги.
  Отчёт с фактическими цифрами и методикой —
  [`docs/calibration/benchmarks.md`](docs/calibration/benchmarks.md).
- **Dev-зависимости и конфигурация:** `proptest = "=1.11.0"` и
  `criterion = "0.7.0"` добавлены только в dev-dependencies фасада
  `genitura`; runtime-зависимости и публичный API не менялись, `unsafe`
  отсутствует; `Cargo.lock` обновлён. Обновлены `README.md` (тестирование,
  дорожная карта, ссылка на бенчмарки); `cargo-fuzz`-корпус в этот этап не
  добавлен и остаётся в дорожной карте.

### Добавлено — опциональная фича `serde` (часть A: core/time/chart/astro)

- **Cargo-фичи и зависимости:** `serde = { version = "1", features = ["derive"],
  optional = true }` в workspace; фича `serde` (с пробросом `dep:serde` и
  зависимостей) в `genitura-core`, `genitura-time`, `genitura-chart`,
  `genitura-astro`; в фасаде `genitura` —
  `serde = ["genitura-core/serde", "genitura-time/serde",
  "genitura-chart/serde", "genitura-astro/serde"]`, не по умолчанию.
  `#![forbid(unsafe_code)]` сохранён; `serde_json` подключён только как
  dev-dependency тестов.
- **`genitura-core`:** `Serialize`/`Deserialize` для простых перечислений
  (`Sign`, `Body`, `Node`, `LilithKind`, `ChartAngle`, `LotKind`,
  `ChartPoint`, `EphemerisPoint`, `Ayanamsha`, `Zodiac`, `PositionFrame`,
  `Motion`, `HouseSystem`, `HouseFallback`, `AspectKind`, `ClassicalPlanet`,
  `TermsScheme`, `PositionOrigin`, `DeltaTSource`, `HouseUndefinedReason`) и
  валидируемая десериализация типов с инвариантами: `EclipticLongitude`,
  `EclipticLatitude`, `GeographicLatitude`, `GeographicLongitude`,
  `AyanamshaValue`, `HouseNumber`, `Houses`, `Aspect`, `AspectOptions`,
  `Decan`, `Term`, `PointSet` (канонический список `EphemerisPoint`),
  `PointPosition`, `Positions` (канонический порядок без дубликатов, лимит),
  `ChartOptions`, `Observer`, `EphemerisInfo`, `ModelVersions`, `Provenance`
  (непустые строки), `Warning` (конечность/неотрицательность ΔT,
  согласованность fallback), `JulianDate<S>` (без `S: Serialize`, finite JD).
  Ошибки не сериализуются.
- **`genitura-time`:** `CivilDateTime` (компоненты + наносекунды, проверка
  календаря/диапазонов), `TzId` (строка через `TzId::new`), `FixedOffset`,
  `TimeZone`, `FoldChoice`, `GapChoice`, `AmbiguityPolicy`, `DeltaT`,
  `ResolutionKind`, `TimeResolution` (проверка kind/zone/offset) и `Moment`
  в формате `{schema_version: 1, utc_jd, resolution}` (+ `ut1_jd` для LMT
  для точного round-trip); десериализация проверяет версию, диапазон,
  согласованность UTC/civil/зоны/смещения и ΔT, заново выводит
  предупреждения (`EstimatedDeltaT`, `Pre1972CivilTimeApproximation`) и
  отклоняет подменённые/согласованные неверно поля.
- **`genitura-chart`:** `Angles` (проверка противоположных пар `+180°`),
  `BirthData` (`{schema_version: 1, moment, observer}`, ручной `Debug`
  остаётся редактированным) и `NatalChart`
  (`{schema_version: 1, options, birth, ayanamsha, angles, positions, houses,
  aspects, warnings, provenance}`) с проверкой версии, зодиака/айанамши,
  fallback домов и предупреждений, набора точек/домов/углов/жребиев и
  пересчётом аспектов при десериализации.
- **`genitura-astro`:** `ApparentPosition`, `DerivedPosition`,
  `SiderealTime`, `HorizontalPosition`, `HorizonOptions`, `HorizonEvent`,
  `HorizonEventKind`, `WithWarnings<T>` (generic bounds), `Epoch` — через
  конструкторы/валидацию конечности, диапазонов и согласованности motion.
- **Тесты:** интеграционный набор `crates/genitura/tests/serde.rs` с
  round-trip основных типов, `NatalChart` на вендорных данных Octant и
  негативными JSON-кейсами (NaN/Inf/огромные значения, границы, битые
  enum/строки/версии, дубликаты/порядок, подменённые поля и аспекты).
  Обновлён `README.md`; `genitura-vedic`/`genitura-predictive` и ошибки в
  эту часть не входят (вед./прогнозный слой — часть B ниже).

### Добавлено — опциональная фича `serde` (часть B: vedic/predictive)

- **Cargo-фичи и зависимости:** опциональная фича
  `serde = ["dep:serde", "genitura-core/serde", "genitura-time/serde",
  "genitura-chart/serde"]` в `genitura-vedic` и `genitura-predictive`;
  фасад `genitura` пробрасывает свою фичу `serde` в оба крейта. Фича не
  включена по умолчанию, без неё сборка и тесты не меняются; `serde_json`
  остаётся только dev-dependency тестов. `#![forbid(unsafe_code)]` сохранён.
- **`genitura-vedic`:** `Serialize`/`Deserialize` для накшатр и пад
  (`Nakshatra`, `NakshatraLord`, `NakshatraScheme`, `NakshatraPosition`),
  варг (`Varga`, `HoraScheme`, `TrimsamsaScheme`, `ShashtiamsaScheme`,
  `VargaLongitudeMode`, `VargaOptions`/`VargaScheme`, `VargaPosition`),
  дришти (`Graha`, `NodeAspectScheme`, `VedicAspectOptions`), арудх
  (`ArudhaMode`, `CoLordPolicy`, `ArudhaOptions`, `ArudhaPadas`), упаграх
  (`Upagraha`, `Vara`, `SunriseDefinition`, `WeekdayBoundary`,
  `PartForGulika`, `VelaMoment`, `MandiScheme`, `PolarFallback`,
  `SolarUpagrahas`, `UpagrahaPosition`, `TemporalUpagrahas`, `DayWindow`,
  `Upagrahas`, `UpagrahaUnavailable`, `UpagrahaOptions`), Сударшаны
  (`SudarshanaWheel`, `SudarshanaPoint`, `SudarshanaChart`), `VedicPoint`,
  `VedicOptions`, `VedicChart` (`schema_version: 1`), даш (`YearLength`,
  `DashaOptions`, `VimshottariOptions`, `YoginiOptions`,
  `CharaDashaOptions`, `DashaLord`, `Yogini`, `DashaPeriod`, `DashaTree`
  с `schema_version: 1`, `DashaChecks` и школьные enum), гочары
  (`GocharaOptions`, `GocharaResult` с `schema_version: 1`, `GocharaEntry`,
  `VedhaCause`, `ViparitaCause`, `GocharaReference`, `NodeGocharaScheme`,
  `VedhaReference`) и Аштакаварги (`AshtakavargaPlanet`,
  `AshtakavargaTradition`, `AshtakavargaTables`, `AshtakavargaOptions`,
  `AshtakavargaChecks`, `Ashtakavarga` с `schema_version: 1`).
  Десериализация проверяет инварианты: пада/знак/управитель/доли
  `NakshatraPosition`, согласованность `VargaPosition` (`degree`,
  `longitude`, `part_index`, `part_fraction`), формулы `SolarUpagrahas`,
  порядок/окно/полярный случай упаграх, колёса и дома `SudarshanaChart`,
  пересчёт накшатр/16 варг/дришти/домов и канонический порядок
  `VedicPoint`/`VedicChart`, `start < end`, уровни, покрытие детей,
  доли/длительности с `ClipAtBirth`, `co_lord` Чара-даши и согласованность
  `DashaChecks`/`DashaTree`; полный пересчёт гочары (дома, ведха,
  випарита-ведха, бинду), 12-битные маски, PAV→BAV→SAV и контрольные суммы
  Аштакаварги (`BAV = [48,49,39,54,56,52,39,49]`, SAV `337`/`386`, вклад
  Лагны `45`), согласованность `options`/`checks`; неизвестные поля/варианты,
  пропущенные обязательные nullable-поля и битые массивы отклоняются.
- **`genitura-predictive`:** `Serialize`/`Deserialize` для `ApplyingState`,
  `TransitOptions`, `TransitAspect`, `PredictivePosition`, `TransitChart`
  (`schema_version: 1`), `ProgressionYearLength`, `ProgressedAngles`,
  `ProgressedAngleValues`, `ProgressionOptions`, `ProgressedChart`
  (`schema_version: 1`), `SolarArcOptions`, `DirectedChart`
  (`schema_version: 1`), `ReturnOptions`, `ReturnKind`, `ReturnChart`
  (`schema_version: 1`; вложенная `NatalChart` использует собственный
  валидирующий serde). Проверяются `separation ∈ [0,180]`, `orb >= 0`,
  точный угол вида, айанамша по зодиаку и моменту, канонический порядок и
  origin/полнота позиций по `frame`, согласованность режима углов/домов,
  противоположные углы `+180°`, дуга и derived-позиции дирекций, сортировка
  и пересчёт разделений аспектов, допуск возврата `(0, 3600]` с и
  отклонение `±180°`; подмена вложенной `NatalChart` отклоняется.
- **Тесты:** новый интеграционный набор
  `crates/genitura/tests/serde_vedic_predictive.rs` (под `#[cfg(feature =
  "serde")]`): round-trip всех ключевых типов, синтетические и реальные
  (вендорные Octant) карты/даши/гочара/Аштакаварга/транзиты/прогрессии/
  дирекции/соляр/лунар и негативные JSON-кейсы (версии схем, размеры
  массивов 12/16, контрольные суммы, битые enum, `NaN`/огромные значения,
  `start >= end`, дубликаты/порядок, подмена знаков/домов, пропущенные поля,
  подмена `DashaTree`/`Ashtakavarga`/вложенной `NatalChart`). Обновлены
  `README.md` и этот журнал.

### Добавлено в v0.2 — статический Джйотиш (`genitura-vedic`)

- **Накшатры и пады:** 27-накшатровая схема (`13°20′`, пада `3°20′`),
  `Nakshatra`, `NakshatraLord`, `NakshatraPosition`, `NakshatraScheme`,
  `nakshatra_position`, `nakshatra_position_with_scheme`; пада совпадает со
  знаком D9; полуоткрытые интервалы и нормализация долгот.
- **Шодашаварга (16 варг):** `Varga` (D1…D60, псевдонимы `D1`/`D9`/…),
  `varga_sign`, `varga_position`, `varga_longitude`, опции `VargaOptions`:
  D2 — `ParasharaTwoSigns` (по умолчанию), `ParivrittiDvaya`, `Kashinatha`;
  D30 — неравные части Парашары; D60 — `OwnSignForward` (по умолчанию),
  `FromAries`, `EvenReverse`; долгота в варге — линейно вперёд внутри части
  (`q · 30°`, для D30 — растяжение сегмента).
- **Дришти:** `Graha` (7 планет + Раху/Кету), граха-дришти по знакам BPHS
  26.4 (`graha_drishti`, `graha_drishti_for_graha`,
  `graha_drishti_signs*`) с `VedicAspectOptions` и `NodeAspectScheme`
  (`None`, `SeventhOnly` по умолчанию, `JupiterLike5_7_9`,
  `JupiterLike5_7_9_12`, `SaturnLike3_7_10`); джаймини-раши-дришти
  (`rashi_drishti`, `rashi_drishti_signs`, по умолчанию не включается в
  `VedicChart`).
- **`VedicChart`:** `VedicOptions`, `VedicPoint`, `VedicChart::from_natal`
  (требуется `Zodiac::Sidereal(_)`; тропическая карта отклоняется с
  `Error::Input`, поле `zodiac`), `from_placements` для синтетических карт,
  целознаковые дома от Лагны, накшатры, все 16 варг, граха-/раши-дришти,
  доступ к точкам/Луне/Лагне и варгам.
- **Арудха-пады:** `ArudhaOptions`, `ArudhaPadas`, `arudha_pada_for_sign`,
  `arudha_padas`, `arudha_padas_from_graha_signs`; знаковый алгоритм D-1,
  исключение «пада в исходном/7-м знаке → 10-й от пады» включено по
  умолчанию; соуправители Скорпиона/Водолея — `CoLordPolicy::PrimaryOnly`
  (Марс/Сатурн) по умолчанию, доступны `KetuRahu` и `Explicit`; `Stronger`
  и `ExactLongitude` возвращают явную `Error::Input`.
- **Упаграхи:** 5 солнечных (`solar_upagrahas`: Dhuma, Vyatipata,
  Parivesha, Indrachapa, Upaketu) и 6 временных (`temporal_upagrahas`,
  `upagrahas`: Kaala, Mrityu, ArthaPraharaka, YamaGhantaka, Gulika, Mandi);
  `UpagrahaOptions` (определение восхода `SunriseDefinition`, граница
  вар-дня `WeekdayBoundary`, момент внутри части `VelaMoment`, часть
  Гулики `PartForGulika`, схема Манди `MandiScheme::{SeparateMiddle,
  SameAsGulika, FixedGhati}`, `PolarFallback`), `DayWindow`, `Vara`,
  `Upagrahas`/`UpagrahaPosition`; полярный случай по умолчанию возвращает
  `UpagrahaUnavailable::NoSunriseOrSunset` и только 5 солнечных упаграх,
  явный `PolarFallback::EqualDayNight` включает неклассическую подстановку
  12-часового дня/ночи.
- **Сударшана-карта:** `SudarshanaChart`, `SudarshanaWheel`,
  `SudarshanaPoint`, `sudarshana_chart` — три целознаковых колеса домов от
  Лагны, Луны и Солнца; `from_signs`, `from_vedic`, `from_natal`.
  Сударшана-даша не реализована.
- **Фасад:** модуль `genitura::vedic` и реэкспорты типов/функций корнем и в
  `prelude`; внутренний крейт `genitura-vedic` (`publish = false`).

### Добавлено в v0.3 — прогнозные методы

#### Ведический прогноз (`genitura-vedic`)

- **Даши (`vimshottari_dasha`, `yogini_dasha`, `chara_dasha`,
  `DashaOptions`, `DashaTree`, `DashaPeriod`, `DashaChecks`):**
  - Вимшоттари: цикл 120 лет, старт по джанма-накшатре Луны
    (`MoonJanma`, альтернативы `Moon4Kshema`, `Moon5Utpanna`,
    `Moon8Adhana`, `Lagna`), уровни 1..=6 (по умолчанию 3), полный первый
    период (`FullPeriod`) или `ClipAtBirth`, `cycles`;
  - Йогини: 8 йогинь, цикл 36 лет, старт `(номер_накшатры + 3) mod 8`,
    Санката = Раху по умолчанию, уровни 1..=3 (раздельная Санката
    `SankataLords::RahuFirstHalfKetuSecond` добавлена выше);
  - Чара-даша: школа K.N. Rao по умолчанию (`CountMinusOne`, собственный
    знак = 12, без коррекции достоинства, `KnRaoNextSignLastOwn`,
    `SecondCycleRule::Repeat`), соуправители Скорпиона/Водолея
    (`CharaCoLordRule::{BphsStrongerSign, KnRao, Explicit}`) с сохранением
    выбранного управителя и `CoLordReason`, антардаша-схема `Bphs51`
    (полный порядок BPHS 51.5–12 добавлен выше), пресет
    `CharaDashaOptions::bphs_classical()`, чистое ядро
    `chara_dasha_from_signs`;
  - `YearLength`: по умолчанию `FixedDays(365.25)` (константы
    `JULIAN_YEAR_DAYS`, `TROPICAL_YEAR_DAYS`, `SAVANA_YEAR_DAYS`);
    переменные варианты `SolarReturn`, `SolarLongitude360`, `Tithi360`
    возвращают явную `Error::Input` (`field = "year_length"`);
  - дерево хранит абсолютные `JulianDate<Utc>`, интервалы `[start, end)`,
    `active_periods_at`, `checks()` (непрерывность, суммы, границы).
- **Гочара (`gochara`, `gochara_with_ashtakavarga`, `GocharaOptions`,
  `GocharaResult`, `GocharaEntry`):** благоприятные дома и ведха-пары
  Phaladeepika 26.2–8 / PVR Table 63; опора натальная Луна по умолчанию
  (`Moon`/`Lagna`/`Both`), узлы `NodeGocharaScheme::SaturnMarsLike` по
  умолчанию (`SunLike`, `None`), прямая ведха и исключения Sun↔Saturn,
  Moon↔Mercury включены, випарита-ведха выключена по умолчанию,
  `VedhaReference::{NatalMoon, TransitingPlanetSign}`, причины ведхи
  (`VedhaCause`, `ViparitaCause`); бинду BAV/SAV подставляются только через
  `gochara_with_ashtakavarga`.
- **Аштакаварга (`ashtakavarga`, `ashtakavarga_with_options`,
  `ashtakavarga_from_signs`, `Ashtakavarga`, `AshtakavargaOptions`,
  `AshtakavargaTables`, `AshtakavargaChecks`):** BAV/PAV/SAV по традиции
  Парашары/BPHS (гл. 66) по умолчанию; 8 вкладчиков (7 планет + Лагна);
  контрольные суммы BAV `[48, 49, 39, 54, 56, 52, 39, 49]`, SAV = 337 без
  BAV Лагны, BAV Лагны = 49 отдельно (явный флаг `with_lagna_bav_in_sav`
  даёт SAV = 386); альтернатива Варахамихиры (4 изменённые строки, те же
  суммы); пользовательские таблицы с проверкой 12-битных масок и
  контрольных сумм.

#### Западный прогноз (`genitura-predictive`)

- **Транзиты (`transit_chart`, `TransitOptions`, `TransitChart`,
  `TransitAspect`, `ApplyingState`, `PredictivePosition`):** видимые
  положения на момент транзита в зодиаке натальной карты (для сидерической
  — проекция айанамшей на транзитный момент); система позиций наследуется
  от натальной; по умолчанию тела Солнце…Нептун (без Плутона, узлов,
  Лилит), мажорные аспекты к натальным позициям с правилами участия
  `NatalChart`; применяемость/расхождение по относительной скорости;
  детерминированная сортировка.
- **Вторичные прогрессии (`secondary_progressions`,
  `secondary_progressions_at`, `ProgressionOptions`, `ProgressedChart`,
  `ProgressedAngles`, `ProgressedAngleValues`,
  `ProgressionYearLength`):** правило «1 день = 1 год», по умолчанию
  тропический год `365.24219` суток, альтернатива — юлианский `365.25`;
  тела по умолчанию Солнце…Нептун, геоцентрические видимые положения;
  углы/дома по умолчанию не считаются, опционально `SolarArc`, `Naibod`
  (`0.9856° × возраст`) и `DailyHouses`; сидерическая проекция и
  топоцентрика по наблюдателю натальной карты.
- **Солнечные дуги (`solar_arc_directions`, `solar_arc_directions_at`,
  `SolarArcOptions`, `DirectedChart`):** дуга = `wrap360` разности
  прогрессированного и натального Солнца в зодиаке карты; все натальные
  позиции смещаются на дугу (широта сохраняется, скорость/расстояние/
  движение обнуляются, `origin = Derived`), аспекты между дирекционными
  точками.
- **Соляры и лунары (`solar_return`, `solar_return_after`, `lunar_return`,
  `ReturnOptions`, `ReturnChart`, `ReturnKind`, синонимы `SolarReturn`,
  `LunarReturn`):** поиск по видимой геоцентрической тропической долготе,
  карта строится в зодиаке натальной карты (айанамша момента возврата),
  место по умолчанию — место рождения, допуск поиска по времени `0.5` с
  (`(0, 3600]`), `deviation_arcsec()`; `solar_return` — по году годовщины
  (UTC, окно ±10 суток), `solar_return_after` — окно 370 суток,
  `lunar_return` — окно 32 суток; ручной `Debug` редактирует моменты.
- **Фасад:** модуль `genitura::predictive`, реэкспорты корнем и в
  `prelude`; интеграционные тесты фасада `crates/genitura/tests/predictive.rs`.

### Ограничения v0.2 / v0.3 (актуальная сводка с учётом расширений)

- `serde` и `parallel` реализованы как опциональные фичи (не по умолчанию);
  внешних runtime-зависимостей у ведического/прогнозного слоёв нет; крейты
  и `genitura-ffi` не публикуются (`publish = false`).
- `YearLength::{SolarReturn, SolarLongitude360, Tithi360}` возвращают
  `Error::Input` (`year_length`); `ArudhaMode::ExactLongitude` — ошибку
  `arudha.mode`; `CoLordPolicy::Stronger` в чистой
  `arudha_padas_from_graha_signs` — ошибку `arudha.co_lord_policy` (в
  `arudha_padas` политика реализована через Шадбалу планеты и явную
  вирупа-оценку узла `NODE_VIRUPAS_PER_POINT`).
- Шодхана (трикона/экадхипати) и шодхья-пинда для 7 планет реализованы;
  Аштакаварга варг, пинда для Лагны и пороговая классификация BAV/SAV
  отсутствуют.
- Полная Шадбала и Дрик-бала реализованы (`shadbala`); `graha_strength` —
  сохранённая упрощённая трёхфакторная оценка (база узловой оценки в
  `Stronger`); нет Ишта/Каштха-пхал, сожжения/авастх и точной Чешты
  Марса–Сатурна без средней долготы/сигхроччи.
- Санката в Йогини-даше поддерживает `SankataLords::RahuFirstHalfKetuSecond`
  (Раху 4 + Кету 4 года, цикл 9 корней); `CharaAntardashaScheme::Bphs51`
  реализует полный порядок BPHS 51.5–12.
- Сударшана-даша реализована (12 домов-дат, уровни до пратьянтардаши);
  `StrongestOfThree` использует упрощённое правило по числу грах, без
  движка силы.
- Накшатры: 27-схема и 28-схема `WithAbhijit`; другие 28-накшатровые схемы
  не реализованы. Варги — стандарт Парашары + опции D2/D60 (без прочих
  школьных вариантов и без `D30DegreeMap`/reverse-even). Дришти — только
  полные знаковые в `VedicChart` (частичные спхута-дришти используются в
  Дрик-бале `shadbala`); йоги и специальные лагны не реализованы.
- Панчанга реализована (титхи/пакша/накшатра/йога/карана/опциональный
  вар-день); Мурти/Тара-бала/Сарватобхадра/аргалы не реализованы.
- Упаграхи: полярные случаи — только явный `PolarFallback::EqualDayNight`;
  `FixedGhati` — вторичная традиция без сверки с первоисточником; опции
  «6:00/18:00 LMT» нет; внешний численный оракул не использовался.
- Прогнозный слой: реализованы транзиты, вторичные прогрессии, солнечные
  дуги, соляры/лунары, годовые/месячные профекции (по UTC-датам, Whole Sign
  от ASC) и прямые первичные дирекции (`PlacidusSemiArc`, Naibod/Ptolemy);
  нет converse/аспектных первичных дирекций и орбисов, других планетарных
  возвратов (кроме соляров/лунаров), синастрии/композитов и интерпретаций;
  поддерживаются только фреймы `ApparentGeocentric`/`ApparentTopocentric`;
  соляры/лунары ищутся по видимой геоцентрической тропической долготе.
  Истинная Лилит (`LilithKind::True`) поддержана в натальной карте, транзитах,
  прогрессиях, солярах/лунарах и солнечных дугах; Селена — фиктивная точка по
  явной конвенции `SelenaConvention` (не астрономический объект); Сабианские
  градусы — только индексация и пользовательский источник текстов (тексты не
  включены из-за авторских прав).
- Хирон не поддерживается (решение пользователя; нет `Body::Chiron`,
  встроенной таблицы/модели и данных); Плутон — только с контейнером и явной
  конфигурацией; данные IMCCE — fetch-only; гарантированный диапазон —
  `[1600, 2401)` по TT; `no_std` не поддерживается. `genitura-ffi` — только
  нативные платформы (C ABI), не для WASM/браузера; WASM-сборка фасада
  поддерживается без Octant (`std`/`std,serde`).

### Безопасность и данные (v0.2–v0.3)

- Новых внешних runtime-зависимостей и данных нет; правила основаны на
  классических источниках из `docs/conventions/vedic.md`; `genitura-ffi` не
  добавляет сторонних зависимостей; `fuzz/` — отдельный dev-only workspace.
- Типизированные ошибки и проверки инвариантов сохранены (непустые/конечные
  входы, валидация таблиц Аштакаварги, дубликаты/пропуски грах, тропическая
  карта для ведического слоя); `#![forbid(unsafe_code)]` сохранён во всех
  новых крейтах, кроме локализованного C ABI-границы `unsafe` в
  `genitura-ffi/src/ffi.rs` (как и в `genitura-kernels/src/x86_64.rs`).
- `Debug` прогнозных карт редактирует моменты/данные рождения; результат
  `VedicChart`/`VedicPoint` и `PredictivePosition` может быть персональными
  данными.
- Swiss Ephemeris по-прежнему используется только как внешний численный
  оракул в тестах (включая соляры/лунары); вопрос хранения эталонных
  значений (ADR Q3) открыт. Калибровочные числа и слепые зоны —
  `docs/calibration/v0.2-v0.3.md`, уточнение по ASC/MC — в
  `docs/calibration/v0.1.md`.

## [0.1.0] - 2026-12-17

Первый релиз западного ядра `genitura`. Публичный API — фасад крейта
`genitura`; внутренние крейты имеют `publish = false`.

### Добавлено

- **Предметное ядро:** типизированные углы и координаты с инвариантами
  (`EclipticLongitude`, `EclipticLatitude`, `GeographicLatitude`,
  `GeographicLongitude`), тела и точки (`Body`, `Node`, `LilithKind`,
  `ChartAngle`, `LotKind`, `ChartPoint`, `PointSet`), ошибки `Error` и
  предупреждения `Warning`, `Provenance` с `EphemerisInfo`/`ModelVersions`,
  `ChartOptions`, `AspectOptions`.
- **Время и часовые пояса:** `CivilDateTime` (пролептический григорианский
  календарь, ISO-8601), `TimeZone::{Utc, FixedOffset, Iana, Lmt}`,
  `TzId` по встроенной IANA tzdb (`jiff 1.1.1`, tzdb `2026f`),
  `AmbiguityPolicy` с независимыми политиками `fold`/`gap`, `Moment` в
  шкалах UTC/TT/TDB/UT1, `JulianDate<S>`, LMT по долготе наблюдателя,
  правило pre-1972 с `Pre1972CivilTimeApproximation`.
- **ΔT:** историческая таблица S15.2020 (Morrison et al. 2021),
  наблюдённые DUT1 по IERS EOP 20 C04 (1972-01-01 — 2026-11-16,
  неопределённость 0.02 с), прогноз SMH 2016 после 2026-11-16 с
  `EstimatedDeltaT` и растущей неопределённостью; `DeltaT` хранит значение,
  неопределённость и источник (`ObservedEop`, `HistoricalTable`,
  `PolynomialModel`).
- **Эфемериды:** трейт `Ephemeris` (геометрия в эклиптике J2000, AU и
  AU/сутки, TDB; батчи с валидацией до записи, окна валидности,
  `BodyInfo`, `Accuracy::Unspecified`), адаптер `OctantEphemeris` для
  Octant 0.1.0 с явным `data_dir`, проверкой SHA-256 payload и без чтения
  переменных окружения; выбор теории `PlanetTheory` через `OctantConfig`
  (VSOP87E для Солнца/Земли, ELP2000-82B для Луны, настраиваемые
  VSOP87/VSOP2010/VSOP2013/TOP2013 для планет; по умолчанию Меркурий–Марс —
  VSOP2013, Юпитер–Плутон — TOP2013).
- **Астрономический слой:** frame bias IAU 2006, прецессия IAU 2006 (P03),
  нутация IAU 2000B, средняя/истинная наклонность IAU 2006, итеративное
  световое время, специально-релятивистская аберрация, топоцентрика WGS84,
  EMB↔Earth с `EMRAT` DE440, звёздное время ERA/GMST/GAST, местное
  звёздное время и ARMC, видимые гео-/топоцентрические положения
  (`apparent_position`, `apparent_positions`), горизонтальные координаты,
  горизонтные события, средние/истинные узлы Луны, средняя Лилит.
- **Зодиак и таблицы:** айанамши `Lahiri`, `FaganBradley`, `Raman`,
  `Krishnamurti`, `Yukteshwar` (средняя и истинная, якоря на J2000.0 TT,
  прецессия P03 + нутация IAU 2000B), халдейские деканы, египетские и
  птолемеевы термины, `decan_at`, `term_at`.
- **Дома, углы и карта:** 10 систем домов (`WholeSign`, `EqualAsc`,
  `EqualMc`, `Porphyry`, `Alcabitius`, `Placidus`, `Koch`,
  `Regiomontanus`, `Campanus`, `Sripati`) с раздельными `boundaries` и
  `madhyas`, явный `HouseFallback` (`Error`, `Porphyry`, `WholeSign`) с
  `Warning::HouseFallback`, полярные случаи, углы `ASC`/`MC`/`DSC`/`IC`/
  `Vertex`/`AntiVertex`, жребии `Fortune`/`Spirit` по секте, пять мажорных
  аспектов с канонической сортировкой, `BirthData`, `NatalChart`
  builder/compute/batch, объединённые предупреждения и `Provenance`,
  редактирование персональных данных в `Debug`.
- **Ядра:** скалярный эталон и runtime-dispatch SIMD x86_64
  (AVX2+FMA/SSE4.1/SSE2), фичи `std`, `octant`, `simd`, `force-scalar`;
  `unsafe` изолирован в `genitura-kernels/src/x86_64.rs`.
- **Примеры и документация:** `crates/genitura/examples/{natal_chart,
  time_zones,sidereal_chart}.rs`, README, NOTICE, отчёт
  `docs/calibration/v0.1.md`, сохранены ADR, астрономические и ведические
  соглашения, security-ревью и `crates/genitura-data/PROVENANCE.md`.

### Ограничения v0.1

- Гарантированный диапазон — моменты TT в
  `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`; вне него — ошибка,
  экстраполяции нет.
- Нутация IAU 2000B (не 2000A); уравнение равноденствий без
  комплементарных членов; гравитационное отклонение света, движение полюсов
  и геоид не моделируются.
- ELP2000-82B построена по DE200/LE200 (не DE440); полная калибровка на
  сетке 1600–2400 против JPL Horizons не выполнена, `Accuracy` в
  `BodyInfo` остаётся `Unspecified`.
- Не поддерживаются: Хирон, истинная Лилит, Плутон без соответствующего
  контейнера/конфигурации, минорные аспекты, гармоники, прогрессии,
  транзиты, накшатры, варги, даши (v0.2/v0.3), интерпретации, UI/CLI,
  юлианский календарь на входе, `no_std`, WASM, FFI.
- Не реализованы запланированные в ADR фичи `serde` и `parallel` (rayon);
  крейты не публикуются в crates.io.

### Безопасность и данные

- Библиотека не читает системное время, `TZ`, `OCTANT_*` и другие
  переменные окружения, не использует сеть и глобальное изменяемое
  состояние; логирования нет.
- Все отказы — типизированные ошибки; предупреждения о точности и fallback
  возвращаются как данные; ошибки не эхоят недоверенные строки.
- Эфемеридные данные не входят в крейты; каталог контейнеров Octant
  передаётся явно, должен быть локальным и неизменяемым (mmap), проверяется
  SHA-256 payload и ограничения путей; `HeaderOnly` не используется.
- Данные VSOP2010/VSOP2013/TOP2013 IMCCE не распространяются (fetch-only);
  VSOP87/ELP2000-82B и сторонние компоненты описаны в `NOTICE`.
- Swiss Ephemeris не входит в поставку и используется только как внешний
  численный оракул в тестах; вопрос юридической оценки эталонных значений
  (ADR Q3) остаётся открытым.

[Unreleased]: #unreleased
[0.1.0]: #010---2026-12-17

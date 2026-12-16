# genitura

Офлайн Rust-библиотека для расчёта астрологических карт с воспроизводимым
происхождением результата: типизированными ошибками и предупреждениями,
явными версиями моделей и источников данных, без обращения к сети, системным
часам, `TZ` и переменным окружения.

Единственный публичный API — фасад крейта `genitura`. Внутренние крейты
(`genitura-core`, `genitura-data`, `genitura-time`, `genitura-ephemeris`,
`genitura-octant`, `genitura-kernels`, `genitura-astro`, `genitura-chart`,
`genitura-testkit`) имеют `publish = false` и не являются частью контракта.

## Статус v0.1

Реализовано **западное ядро v0.1**:

- **Время и зоны:** пролептический григорианский `CivilDateTime`, зоны `Utc`,
  `FixedOffset`, `Iana` (встроенная IANA tzdb через `jiff 1.1.1`, версия
  tzdb `2026f`) и `Lmt`, явная политика `fold`/`gap`, шкалы `UTC/TT/TDB/UT1`,
  ΔT с источником и оценкой неопределённости.
- **Эфемериды:** трейт `Ephemeris` (барицентрические состояния в эклиптике
  J2000, AU и AU/сутки, TDB) и адаптер `OctantEphemeris` с выбором теории для
  каждой планеты.
- **Астрономический слой:** frame bias IAU 2006, прецессия IAU 2006 (P03),
  нутация IAU 2000B, истинная наклонность, световое время, специально-
  релятивистская аберрация, гео-/топоцентрика WGS84, звёздное время
  ERA/GMST/GAST, средние/истинные узлы Луны, средняя Лилит, горизонтальные
  координаты и события горизонта.
- **Зодиак и таблицы:** пять айанамш (`Lahiri`, `FaganBradley`, `Raman`,
  `Krishnamurti`, `Yukteshwar`), средняя/истинная айанамша, халдейские
  деканы, египетские и птолемеевы термины.
- **Карта:** 10 систем домов (включая Шрипати), явный fallback, углы
  (`Asc`, `MC`, `DSC`, `IC`, `Vertex`, `AntiVertex`), жребии Счастья и Духа,
  пять мажорных аспектов, `NatalChart` builder/compute/batch, происхождение
  и предупреждения. Ручной `Debug` редактирует персональные данные.
- **Ядра:** переносимый скалярный эталон и runtime-dispatch SIMD x86_64
  (AVX2+FMA → SSE4.1 → SSE2 → scalar); `unsafe` изолирован в
  `genitura-kernels/src/x86_64.rs`.

Версии **v0.2** (статический Джйотиш: накшатры, варги, панчанга, даши и
т. п.) и **v0.3** (прогнозные методы) — в планах; их API в v0.1 отсутствует.
Границы релизов см. в [ADR-0001](docs/adr/0001-architecture.md) и
[соглашениях по ведическим расчётам](docs/conventions/vedic.md).

## Сборка и проверка

Тулчейн закреплён в `rust-toolchain.toml`: **Rust 1.100.1**, edition 2024;
MSRV — **1.85**. `std` обязателен (`no_std` в v0.1 не поддерживается и
отклоняется на этапе компиляции).

```sh
cargo build -p genitura
cargo build -p genitura --examples
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
GENITURA_TEST_DATA_DIR="$PWD/local-data/octant" cargo test --workspace
```

В v0.1 крейты не публикуются в crates.io (`publish = false`); подключение —
через workspace или path-зависимость:

```toml
[dependencies]
genitura = { path = "crates/genitura" }
```

## Быстрый старт

Данные эфемерид передаются явно каталогом; библиотека не читает пути из
окружения. В примере ниже предполагается каталог `local-data/octant` (в этом
репозитории он исключён из git через `.gitignore`).

```rust
use genitura::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Движок эфемерид: явный путь к каталогу контейнеров Octant.
    let ephemeris = OctantEphemeris::open("local-data/octant")?;

    // 2. Время рождения (локальное, IANA-зона) и наблюдатель.
    let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00")?;
    let zone = TimeZone::Iana(TzId::new("Europe/Moscow")?);
    let observer = Observer::new(
        GeographicLatitude::from_degrees(55.7558)?,
        GeographicLongitude::from_degrees(37.6173)?,
        0.0,
    )?;
    let birth = BirthData::builder()
        .local(civil, zone)
        .observer(observer)
        .build()?;

    // 3. Натальная карта (по умолчанию: тропический зодиак, Placidus,
    //    геоцентрические видимые положения, набор точек без Плутона).
    let chart = NatalChart::builder(&ephemeris, &birth).build()?;

    // 4. Позиции, дома, аспекты, предупреждения и происхождение.
    for position in chart.positions().iter() {
        let lon = position.longitude();
        println!(
            "{:?}: {:.4}° ({:?} {:.4}°), дом {}",
            position.point(),
            lon.degrees(),
            lon.sign(),
            lon.degree_in_sign(),
            position.house().get(),
        );
    }
    let asc = chart.ascendant();
    println!("ASC = {:.4}°, MC = {:.4}°", asc.degrees(), chart.midheaven().degrees());
    for aspect in chart.aspects() {
        println!(
            "{:?} — {:?}: {:?}, орбис {:.3}°",
            aspect.first(),
            aspect.second(),
            aspect.kind(),
            aspect.orb_degrees(),
        );
    }
    for warning in chart.warnings() {
        eprintln!("предупреждение: {warning}");
    }
    println!("ΔT = {:.3} с", chart.moment().delta_t().seconds());
    println!("engine = {}", chart.provenance().engine().engine());
    Ok(())
}
```

Готовые примеры в `crates/genitura/examples/`:

```sh
# Полная карта: позиции, дома (границы и мадхья), аспекты, провенанс.
cargo run -p genitura --example natal_chart -- local-data/octant

# Время, зоны, fold/gap, LMT, прогнозная ΔT и предупреждения (данные не нужны).
cargo run -p genitura --example time_zones

# Сидерическая карта (Лахири, WholeSign).
cargo run -p genitura --example sidereal_chart -- local-data/octant
```

Примеры читают путь первым аргументом или из `GENITURA_DATA_DIR`; это
соглашение примера, а не библиотеки.

## Данные и требования к каталогу

Эфемеридные данные не входят в крейты и релизный архив `genitura`.
`OctantEphemeris::open(data_dir)` (и `open_with_config`) читает
`.octant`-контейнеры из **одного** явно переданного локального каталога:

| Файл | Когда обязателен | Что содержит |
|---|---|---|
| `vsop87e.octant` | всегда | Солнце, Земля и планеты при `PlanetTheory::Vsop87` |
| `elp82b.octant` | всегда | геоцентрическая Луна (ELP2000-82B) |
| `vsop2013.octant` | при теориях `Vsop2013` (в конфигурации по умолчанию — Меркурий, Венера, Марс) | гелиоцентрические планеты VSOP2013 |
| `top2013.octant` | при теориях `Top2013` (в конфигурации по умолчанию — Юпитер–Плутон) | гелиоцентрические Юпитер–Плутон TOP2013 |
| `vsop2010.octant` | только если планете явно назначена `PlanetTheory::Vsop2010` | гелиоцентрические планеты VSOP2010 |

Требования к каталогу:

- путь должен быть локальным и **неизменяемым на время работы**: файлы
  открываются через `mmap`, проверяется SHA-256 payload и `stat`/TOCTOU;
  усечение файла во время работы может привести к `SIGBUS` (это
  ответственность вызывающего кода);
- символические ссылки и выход за пределы `data_dir` отклоняются
  (`DataError::Io`/`DataError::InvalidData`), `HeaderOnly` не используется;
- библиотека **не читает** `OCTANT_DATA_DIR`, `OCTANT_*_FILE`, `TZ` и другие
  переменные окружения, не ищет данные в системе и не скачивает их;
- данные **VSOP2010/VSOP2013/TOP2013** распространяются IMCCE на особых
  условиях: они **не коммитятся** в репозиторий, не входят в `.crate` и
  релизный архив. Пользователь получает их самостоятельно и отвечает за
  соблюдение условий IMCCE; см. [NOTICE](NOTICE).

В `vendor/octant` лежит неизменяемый снимок Octant 0.1.0 (коммит `6b6d58b`)
с данными VSOP87/ELP2000-82B для тестов и исследования; он не входит в
публичный API и используется только адаптером `genitura-octant`.

## Выбор теорий планет

Типы `OctantConfig` и `PlanetTheory` доступны под фичей `octant` (по
умолчанию). Правила:

| Тело | По умолчанию | Допустимые теории | Файл контейнера |
|---|---|---|---|
| Солнце, Земля | VSOP87E | не конфигурируются | `vsop87e.octant` |
| Луна | ELP2000-82B | не конфигурируется | `elp82b.octant` |
| Меркурий, Венера, Марс | VSOP2013 | `Vsop87`, `Vsop2010`, `Vsop2013` (не `Top2013`) | по теории |
| Юпитер, Сатурн, Уран, Нептун | TOP2013 | `Vsop87`, `Vsop2010`, `Vsop2013`, `Top2013` | по теории |
| Плутон | TOP2013 | `Vsop2010`, `Vsop2013`, `Top2013` (не `Vsop87`) | `vsop2013.octant` / `vsop2010.octant` / `top2013.octant` |

Загружаются только контейнеры, нужные выбранной конфигурации; если планета
исключена через `OctantConfig::without_body`, её контейнер не требуется и
тело не поддерживается движком. Чтобы работать только с `vsop87e.octant` и
`elp82b.octant` (без IMCCE-контейнеров), назначьте планетам `Vsop87` и
исключите Плутон:

```rust
use genitura::prelude::*;

let config = OctantConfig::default()
    .with_theory(Body::Mercury, PlanetTheory::Vsop87)?
    .with_theory(Body::Venus, PlanetTheory::Vsop87)?
    .with_theory(Body::Mars, PlanetTheory::Vsop87)?
    .with_theory(Body::Jupiter, PlanetTheory::Vsop87)?
    .with_theory(Body::Saturn, PlanetTheory::Vsop87)?
    .with_theory(Body::Uranus, PlanetTheory::Vsop87)?
    .with_theory(Body::Neptune, PlanetTheory::Vsop87)?
    .without_body(Body::Pluto)?;
let ephemeris = OctantEphemeris::open_with_config("local-data/octant", &config)?;
```

Набор точек по умолчанию (`PointSet::default_chart()`) не включает Плутон;
для Плутона нужны `PointSet::all_bodies()` (или явное добавление точки) и
конфигурация, содержащая поддерживаемую теорию Плутона, иначе сборка карты
вернёт `EphemerisError::UnsupportedBody`.

## Cargo-фичи

| Фича | По умолчанию | Действие |
|---|---|---|
| `std` | да | Обязательна в v0.1; без неё — `compile_error!`. |
| `octant` | да | Подключает `genitura-octant` и типы `OctantEphemeris`, `OctantConfig`, `PlanetTheory`. Без неё можно работать с собственным `Ephemeris`. |
| `simd` | да | Компилирует x86_64 SIMD-ядра и runtime-dispatch (AVX2+FMA → SSE4.1 → SSE2 → scalar). |
| `force-scalar` | нет | Заставляет наши ядра выбирать scalar; SIMD-код остаётся скомпилированным. Внутренний SIMD Octant при этом не отключается. |

`serde` и `parallel` (rayon), упомянутые в плане ADR для будущих версий,
**в v0.1 не реализованы**: соответствующих Cargo-фич и реализаций
`Serialize`/`Deserialize`/параллельных батчей нет.

## Точность, диапазон и ограничения

- **Гарантированный диапазон:** моменты TT в
  `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`. Вне диапазона —
  типизированная ошибка (`RangeError::OutsideGuaranteedRange` /
  `TimeError::DeltaTUnavailable`), экстраполяции нет.
- **ΔT:** историческая таблица S15.2020 (Morrison et al. 2021) для
  1600–2019; наблюдённые IERS EOP 20 C04 (DUT1 = UT1 − UTC) с 1972-01-01 по
  **2026-11-16** (неопределённость 0.02 с); после последней точки —
  прогноз SMH 2016 (кубическая модель) с предупреждением `EstimatedDeltaT`
  и растущей оценкой неопределённости (2 с в 2030, 10 с в 2100, 50 с в
  2400). Прогноз — сценарная величина, а не наблюдение; ошибка ΔT в 1 с
  сдвигает звёздное время и углы/дома примерно на 15″.
- **Теории и точность положений:** целевой класс — единицы угловых секунд.
  Для Солнца и планет по умолчанию используются VSOP87E (Солнце/Земля),
  VSOP2013 (Меркурий–Марс) и TOP2013 (Юпитер–Плутон); Луна — ELP2000-82B.
  ELP2000-82B построена по DE200/LE200 и **не** сверялась с DE440 на полной
  сетке 1600–2400; на контрольной эпохе 2000-01-01 расхождение с Swiss
  Ephemeris для геоцентрической Луны составляет около 0.2″. Истинный узел
  Луны (оскулирующий, по состоянию Луны) на той же эпохе расходится с Swiss
  примерно на 4″; средний узел — около 0.03″; средняя Лилит — около 0.7″.
  Подробности и фактические числа — в [отчёте о калибровке](docs/calibration/v0.1.md).
- **Модели:** нутация — IAU 2000B (77 членов, а не 2000A); уравнение
  равноденствий — приближение `Δψ · cos ε_true` без комплементарных членов
  (остаток порядка 0.002–0.003″ относительно SOFA/ERFA); гравитационное
  отклонение света не моделируется; движение полюсов не моделируется;
  высота наблюдателя трактуется как эллипсоидальная WGS84 (геоид не
  моделируется); топоцентрика использует вращение на GAST и WGS84.
- **Точность в `BodyInfo.accuracy`:** в v0.1 адаптер возвращает
  `Accuracy::Unspecified`; калибровочный реестр допусков ещё не утверждён.
- **Не поддерживается в v0.1:** Хирон (нет источника данных), истинная
  Лилит, минорные аспекты и гармоники, прогрессии, транзиты, накшатры,
  варги, даши, интерпретации, UI/CLI/сервер, юлианский календарь на входе
  (входные даты — только пролептический григорианский), `no_std`, WASM,
  FFI. Плутон — только при наличии соответствующего контейнера и явной
  конфигурации/наборе точек.
- **Численная стабильность:** SIMD и scalar не гарантируют бит-в-бит
  совпадение на всех платформах; паритет контролируется тестами с явными
  допусками, скалярный путь — эталон.

## Тестирование

```sh
# Все тесты workspace, включая интеграционные с фактическими данными.
GENITURA_TEST_DATA_DIR="$PWD/local-data/octant" cargo test --workspace

# Тесты адаптера с планетарными контейнерами (если они есть локально).
GENITURA_OCTANT_TEST_PLANETARY_DIR="$PWD/local-data/octant" \
  cargo test -p genitura-octant --test adapter
```

Без `GENITURA_TEST_DATA_DIR` интеграционные тесты с реальными данными
печатают `skipping: ...` и не падают; без
`GENITURA_OCTANT_TEST_PLANETARY_DIR` пропускаются планетарные тесты
адаптера. Остальные тесты используют встроенные числовые фикстуры и/или
копируют контейнеры из `vendor/octant`. Форматирование и линтер:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Безопасность и происхождение данных

- Библиотека офлайн: нет сети, системного времени, чтения `TZ`/переменных
  окружения, логирования и изменяемого глобального состояния.
- Все отказы — типизированные ошибки; предупреждения о снижении точности
  возвращаются как данные (`Warning`) и попадают в `NatalChart::warnings()`.
- `Debug` для `BirthData`, `NatalChart`, `Moment`, `TimeResolution` не
  печатает персональные данные (используется `<redacted>`); сообщения
  ошибок не эхоят сырые недоверенные строки.
- `#![forbid(unsafe_code)]` во всех крейтах, кроме изолированного
  `genitura-kernels/src/x86_64.rs` (SIMD-интринсики с runtime-проверкой CPU).
- Контейнеры Octant проверяются по SHA-256 payload и allowlist путей;
  каталог данных должен быть локальным и неизменяемым (см. выше).
- Сторонние компоненты, данные и лицензии описаны в [NOTICE](NOTICE) и
  [PROVENANCE](crates/genitura-data/PROVENANCE.md); security-ревью —
  [docs/security/review-0001.md](docs/security/review-0001.md).

## Документация

- [ADR-0001: Архитектура библиотеки](docs/adr/0001-architecture.md)
- [Астрономические соглашения и формулы](docs/conventions/astronomy.md)
- [Ведические соглашения (v0.2+)](docs/conventions/vedic.md)
- [Калибровка и точность v0.1](docs/calibration/v0.1.md)
- [Журнал изменений](CHANGELOG.md)
- [NOTICE: сторонние компоненты и данные](NOTICE)
- [Происхождение данных `genitura-data`](crates/genitura-data/PROVENANCE.md)
- [Security-ревью](docs/security/review-0001.md)

## Лицензия

Код проекта распространяется под лицензией **MIT OR Apache-2.0**; тексты —
в [LICENSE-MIT](LICENSE-MIT) и [LICENSE-APACHE](LICENSE-APACHE). Лицензии
кода не перелицензируют сторонние данные (VSOP87, ELP2000-82B, IANA tzdb,
IERS, данные IMCCE и т. д.); см. [NOTICE](NOTICE).

# genitura

Офлайн Rust-библиотека для расчёта астрологических карт с воспроизводимым
происхождением результата: типизированными ошибками и предупреждениями,
явными версиями моделей и источников данных, без обращения к сети, системным
часам, `TZ` и переменным окружения.

Основной публичный API — фасад крейта `genitura`; C ABI-обёртка —
`genitura-ffi` (отдельный крейт, см. раздел «FFI и WASM»). Внутренние крейты
(`genitura-core`, `genitura-data`, `genitura-time`, `genitura-ephemeris`,
`genitura-octant`, `genitura-jpl`, `genitura-kernels`, `genitura-astro`,
`genitura-chart`, `genitura-vedic`, `genitura-predictive`,
`genitura-testkit`, `genitura-ffi`) имеют `publish = false` и не являются
частью контракта фасада.

## Статус

Реализованы и подключены к фасаду три слоя:

- **v0.1 — западное ядро:** время и зоны, ΔT, эфемериды и адаптер Octant,
  астрономический слой (включая геометрические гелиоцентрические
  положения), зодиак (тропический, сидерический, драконический) и
  айанамши/таблицы, дома, углы, семь герметических жребиев, 20 видов
  аспектов (5 мажорных, 6 минорных, гармонические септиль/новиль и
  7 расширенных гармоник), `NatalChart`.
- **v0.2 — статический Джйотиш (`genitura::vedic`):** накшатры и пады
  (27-схема и 28-накшатровая схема с Абхиджит), 16 варг (шодашаварга),
  граха- и раши-дришти, `VedicChart` над сидерической картой, арудха-пады
  (знаковые и точнодолготные `ArudhaLongitudePadas`, включая
  `CoLordPolicy::Stronger`: полная Шадбала планеты против явной
  вирупа-оценки узла), 11 упаграх (солнечные и временные, включая полярные
  случаи и `SunriseDefinition::FixedSixEighteenLmt`), панчанга
  (титхи/пакша/накшатра/йога/карана/вара), Сударшана-карта,
  деептади-авастхи (`avasthas`), варга-дипадья / Вимшопака-бала
  (`varga_dipadya`) и йоги (`yogas`, 23 вида).
- **v0.3 — прогнозные методы:**
  - ведический прогноз в `genitura::vedic`: даши Вимшоттари, Йогини (включая
    раздельную Санкату Раху/Кету) и Чара (включая полную антардаша-схему
    BPHS 51) с переменной длиной года (`YearArithmetic`,
    `VariableYearCalendar`, функции `*_with_calendar`), Сударшана-даша;
    гочара (транзиты по таблице Phaladeepika/BPHS), Аштакаварга D-1
    (BAV/PAV/SAV) и варга-Аштакаварга (`ashtakavarga_for_varga`), шодхана
    (трикона/экадхипати) и шодхья-пинда, полная Шадбала (шесть сил, включая
    Ишта/Каштха-пхалу, сожжение, Балади-авастху и точную Чешту через
    `with_mean_longitude_and_sighrochcha`) и Дрик-бала (`shadbala()`);
    `CoLordPolicy::Stronger` использует Шадбалу для Марса/Сатурна и
    документированную вирупа-оценку для Кету/Раху;
  - западный прогноз в `genitura::predictive`: транзиты, вторичные
    прогрессии, солнечные дуги, соляры, лунары и планетарные возвраты
    (`planetary_return`/`planetary_return_after` для Sun…Pluto), профекции
    всех уровней (`Annual`/`Monthly`/`Daily`/`Hourly`, опора
    `ProfectionAnchor`: Асцендент, Луна, Солнце или жребий), первичные
    дирекции (прямые/converse/оба `DirectionMode`, аспектные лучи
    `DirectionAspect`, орбис `max_orb_degrees`), синастрия (`synastry`) и
    композитные карты (`composite_chart`); в прогнозных точках поддержаны
    средняя и истинная Лилит и фиктивная Селена.

Версии всех пакетов workspace в `Cargo.toml` пока остаются **0.1.0**:
v0.2/v0.3 — этапы разработки; API доступен под модулями `genitura::vedic` и
`genitura::predictive` и реэкспортируется в корне/`prelude`. Границы этапов
см. в [ADR-0001](docs/adr/0001-architecture.md), ведические соглашения — в
[`docs/conventions/vedic.md`](docs/conventions/vedic.md).

### Детали v0.1 (западное ядро)

- **Время и зоны:** пролептический григорианский `CivilDateTime`, зоны `Utc`,
  `FixedOffset`, `Iana` (встроенная IANA tzdb через `jiff 1.1.1`, версия
  tzdb `2026f`) и `Lmt`, явная политика `fold`/`gap`, шкалы `UTC/TT/TDB/UT1`,
  ΔT с источником и оценкой неопределённости.
- **Эфемериды:** трейт `Ephemeris` (барицентрические состояния в эклиптике
  J2000, AU и AU/сутки, TDB) и адаптер `OctantEphemeris` (Octant v5) с
  единым per-body выбором теорий (`BodyTheory`) для Солнца, Луны и каждой
  планеты, включая численные источники; опциональный отдельный численный
  backend `JplEphemeris` (JPL DE440/DE440s/DE441/DE442, INPOP21a,
  EPM2021/EPM2021H) под фичей `jpl`.
- **Астрономический слой:** frame bias IAU 2006, прецессия IAU 2006 (P03),
  нутация IAU 2000B, истинная наклонность, световое время, специально-
  релятивистская аберрация, гео-/топоцентрика WGS84, звёздное время
  ERA/GMST/GAST, средние/истинные узлы Луны, средняя и истинная
  (оскулирующая) Лилит (`LilithKind::{Mean, True}`), фиктивная Селена
  (Белая Луна) по явной конвенции (`SelenaConvention`, `selena_position`),
  горизонтальные координаты и события горизонта, геометрические
  гелиоцентрические положения тел (`heliocentric_position(s)`,
  `HeliocentricFrame`, `HeliocentricPosition`).
- **Зодиак и таблицы:** тропический (`Zodiac::Tropical`), сидерический
  (`Zodiac::Sidereal`, пять айанамш `Lahiri`, `FaganBradley`, `Raman`,
  `Krishnamurti`, `Yukteshwar`) и драконический
  (`Zodiac::Draconic(DraconicNode::MeanNorth | TrueNorth)`, `0° Овна` =
  Северный лунный узел). Единый поворот всех долгот (позиции, узлы, Лилит,
  Селена, углы, границы/мадхья домов, жребии; широты не меняются) выполняет
  `zodiac_offset_degrees(ephemeris, moment, zodiac)`: `0` для тропического,
  истинная айанамша для сидерического, долгота Северного узла (среднего по
  средним элементам или истинного по Луне из эфемериды) для драконического.
  Дома считаются в тропической геометрии и проецируются; `NatalChart`
  поддерживает все три зодиака, `ayanamsha()` равен `Some` только для
  сидерического, `zodiac_offset_degrees()` — `None` для тропического и
  `Some(сдвиг)` для сидерического/драконического. Углы и дома без эфемериды
  (`angles`/`houses`) поддержаны для тропического и сидерического зодиака;
  для драконического используйте `angles_with_ephemeris`/`houses_with_ephemeris`
  или `NatalChart` (старые функции возвращают `Error::Input`, поле `zodiac`).
  Средняя/истинная айанамша, халдейские деканы, египетские и птолемеевы
  термины, Сабианские градусы (индексация, подключаемый источник текстов и
  загрузчик лицензируемых пользователем JSON-таблиц `SabianSymbolTable`;
  сами тексты не поставляются).
- **Карта:** 10 систем домов (включая Шрипати), явный fallback, углы
  (`Asc`, `MC`, `DSC`, `IC`, `Vertex`, `AntiVertex`), семь герметических
  жребиев, 20 видов аспектов (5 мажорных, 6 минорных, септиль/новиль и
  7 расширенных гармоник; по умолчанию включены только мажорные),
  `NatalChart` builder/compute/batch,
  происхождение и предупреждения. Ручной `Debug` редактирует персональные
  данные.
  Опциональная фича `serde` добавляет валидирующую сериализацию/десериализацию
  типов ядра, времени, карты, астрономического, ведического и прогнозного
  слоёв (см. «Cargo-фичи»).
- **Ядра:** переносимый скалярный эталон и runtime-dispatch SIMD x86_64
  (AVX2+FMA → SSE4.1 → SSE2 → scalar); `unsafe` изолирован в
  `genitura-kernels/src/x86_64.rs`.

## Сборка и проверка

Тулчейн закреплён в `rust-toolchain.toml`: **Rust 1.100.1**, edition 2024;
MSRV — **1.85**. `std` обязателен (`no_std` не поддерживается и отклоняется
на этапе компиляции).

```sh
cargo build -p genitura
cargo build -p genitura --examples
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p genitura --features serde,parallel,jpl --all-targets -- -D warnings
cargo test -p genitura --features jpl --test extensions_v7
cargo test -p genitura --test extensions_v8
cargo test -p genitura --features serde,jpl --test extensions_v9
cargo test -p genitura-jpl
GENITURA_TEST_DATA_DIR="$PWD/local-data/octant" cargo test --workspace
cargo test --doc -p genitura
```

Крейты не публикуются в crates.io (`publish = false`); подключение — через
workspace или path-зависимость:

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

## Расширения западного ядра: аспекты, жребии и гелиоцентрика

Все перечисленные ниже имена доступны в корне `genitura`, в
`genitura::prelude::*`, а также через профильные модули `genitura::core`,
`genitura::chart`, `genitura::astro`.

### Виды аспектов: 20 (5 мажорных + 6 минорных + септиль/новиль + 7 гармоник)

`AspectKind` содержит **20** видов аспектов; орбисы задаются `AspectOptions`
по виду аспекта. Константы орбисов по умолчанию (`DEFAULT_ORB_*_DEG`)
доступны в корне `genitura`, `prelude` и `genitura::core`.

| Вид | Угол | Орбис по умолчанию | Константа |
|---|---:|---:|---|
| `Conjunction` (мажорный) | 0° | 8° | `DEFAULT_ORB_CONJUNCTION_DEG` |
| `Sextile` (мажорный) | 60° | 5° | `DEFAULT_ORB_SEXTILE_DEG` |
| `Square` (мажорный) | 90° | 7° | `DEFAULT_ORB_SQUARE_DEG` |
| `Trine` (мажорный) | 120° | 7° | `DEFAULT_ORB_TRINE_DEG` |
| `Opposition` (мажорный) | 180° | 8° | `DEFAULT_ORB_OPPOSITION_DEG` |
| `Semisextile` | 30° | 2° | `DEFAULT_ORB_SEMISEXTILE_DEG` |
| `Semisquare` | 45° | 2° | `DEFAULT_ORB_SEMISQUARE_DEG` |
| `Quintile` | 72° | 1.5° | `DEFAULT_ORB_QUINTILE_DEG` |
| `Sesquiquadrate` | 135° | 2° | `DEFAULT_ORB_SESQUIQUADRATE_DEG` |
| `Biquintile` | 144° | 1.5° | `DEFAULT_ORB_BIQUINTILE_DEG` |
| `Quincunx` | 150° | 3° | `DEFAULT_ORB_QUINCUNX_DEG` |
| `Septile` (гармоника 7) | `360/7° ≈ 51.4286°` | 1.5° | `DEFAULT_ORB_SEPTILE_DEG` |
| `Novile` (гармоника 9) | 40° | 1.5° | `DEFAULT_ORB_NOVILE_DEG` |
| `Semiseptile` (гармоника 14) | `360/14° ≈ 25.7143°` | 1.0° | `DEFAULT_ORB_SEMISEPTILE_DEG` |
| `Decile` (гармоника 10) | 36° | 1.5° | `DEFAULT_ORB_DECILE_DEG` |
| `Tredecile` (гармоника 10) | 108° | 1.5° | `DEFAULT_ORB_TREDECILE_DEG` |
| `Quindecile` (гармоника 15) | 24° | 1.5° | `DEFAULT_ORB_QUINDECILE_DEG` |
| `Vigintile` (гармоника 20) | 18° | 1.0° | `DEFAULT_ORB_VIGINTILE_DEG` |
| `Binovile` (гармоника 9) | 80° | 1.5° | `DEFAULT_ORB_BINOVILE_DEG` |
| `Triseptile` (гармоника 7) | `3 × 360/7° ≈ 154.2857°` | 1.0° | `DEFAULT_ORB_TRISEPTILE_DEG` |

Профили `AspectOptions`:

- `AspectOptions::default()` и `AspectOptions::major()` — только 5 мажорных
  (поведение по умолчанию не изменилось: `ChartOptions::default()` и
  `NatalChart` по-прежнему считают только мажорные аспекты);
- `AspectOptions::minor()` — только 6 минорных с орбисами по умолчанию;
- `AspectOptions::all()` — 11 классических видов (5 мажорных + 6 минорных),
  без септиля/новиля и расширенных гармоник;
- `AspectOptions::harmonics()` — только септиль и новиль (по 1.5°);
- `AspectOptions::complete()` — 13 видов: мажорные, минорные, септиль и
  новиль (расширенные гармоники не входят);
- `AspectOptions::extended_harmonics()` (синоним `extended()`) — 7 новых
  гармоник: `Semiseptile`, `Decile`, `Tredecile`, `Quindecile`, `Vigintile`,
  `Binovile`, `Triseptile`;
- `AspectOptions::full()` (синоним `all_with_harmonics()`) — все **20**
  видов с орбисами по умолчанию;
- `AspectOptions::none()` — ни одного; `with_aspect(kind, orb)` включает
  произвольный вид с явным орбисом. Флаги `include_angles`, `include_nodes`,
  `include_lots` по умолчанию `false` во всех профилях.

Лимит орбисов — **20** (`AspectOptions` хранит `[Option<f64>; 20]`). Serde
`AspectOptions` хранит массив из 20 орбисов (`orbs: [Option<f64>; 20]`, формат
JSON расширился относительно 13 видов). Более экзотические гармоники сверх
этих семи (бисептиль, сентагон и т. п.) не добавлены.

### Семь герметических жребиев

`LotKind` содержит семь жребиев Павла Александринского в каноническом
порядке `Fortune`, `Spirit`, `Eros`, `Victory`, `Necessity`, `Courage`,
`Nemesis` (`docs/conventions/astronomy.md` §6.5). Секта определяется по
геометрической высоте центра Солнца (`altitude_deg > 0` — день, иначе ночь):

| Жребий | День | Ночь |
|---|---|---|
| `Fortune` | `ASC + Moon − Sun` | `ASC + Sun − Moon` |
| `Spirit` | `ASC + Sun − Moon` | `ASC + Moon − Sun` |
| `Eros` | `ASC + Venus − Spirit` | `ASC + Spirit − Venus` |
| `Victory` | `ASC + Jupiter − Spirit` | `ASC + Spirit − Jupiter` |
| `Necessity` | `ASC + Fortune − Mercury` | `ASC + Mercury − Fortune` |
| `Courage` | `ASC + Fortune − Mars` | `ASC + Mars − Fortune` |
| `Nemesis` | `ASC + Fortune − Saturn` | `ASC + Saturn − Fortune` |

- Все семь жребиев **всегда** добавляются в `Positions` `NatalChart`
  (широта `0°`, `PositionOrigin::Derived`, без расстояния/скорости/`Motion`,
  дом по куспидам карты), даже если нужные тела исключены из `PointSet`:
  недостающие долготы вычисляются отдельно в том же фрейме и зодиаке.
- Инвариант: `Fortune + Spirit ≡ 2 · ASC (mod 360°)`.
- Долготы в выбранном зодиаке; для сидерического/драконического зодиака
  жребии равны тропическим минус сдвиг зодиака.
- Жребии участвуют в аспектах только при `AspectOptions::include_lots(true)`
  (по умолчанию `false`).
- Кроме этих семи жребиев, произвольные арабские жребии (реестр из других
  авторов/школ) не реализованы.

### Гелиоцентрические положения

`heliocentric_position(ephemeris, moment, body, frame) ->
Result<HeliocentricPosition, Error>` и пакетная
`heliocentric_positions(ephemeris, moments, bodies, frame) ->
Result<Vec<HeliocentricPosition>, Error>` (дата-мажорно: индекс
`moment * bodies.len() + body`, пустые списки дают пустой результат).

- **Геометрия:** `r_helio = r_bary(body) − r_bary(Sun)` и
  `v_helio = v_bary(body) − v_bary(Sun)` по `Ephemeris::state` на момент TDB;
  `Ephemeris::earth_state` не требуется. Это чисто **геометрическое**
  направление из центра Солнца: световое время, аберрация и топоцентрика
  **не применяются**.
- **Фреймы:** `HeliocentricFrame::EclipticJ2000` — сырая барицентрическая
  эклиптика J2000 контракта `Ephemeris`; `HeliocentricFrame::TrueEclipticOfDate`
  — та же разность векторов, повёрнутая матрицей конвейера (frame bias
  IAU 2006, прецессия P03, нутация IAU 2000B, истинная наклонность даты;
  без светового времени и аберрации).
- **Скорость и `Motion`:** `longitude_speed_deg_per_day()` — аналитическая
  мгновенная производная долготы по времени из скоростей состояний
  (для `TrueEclipticOfDate` — с производной матрицы фрейма; у границ
  диапазона/валидности используется односторонняя разность), поэтому
  скорость определена и на границах `[1600-01-01, 2401-01-01)` TT.
  `motion()` — просто знак этой производной (`< 0` → `Retrograde`,
  иначе `Direct`); это **не** геоцентрическая ретроградность планет.
- **Тела:** Луна допустима (её барицентрическое состояние минус Солнце даёт
  гелиоцентрическую Луну на расстоянии около 1 а.е.); для Солнца
  возвращается `EphemerisError::UnsupportedBody { body: Body::Sun, .. }`;
  неподдерживаемое движком тело или момент вне окна валидности дают
  соответствующие ошибки `Ephemeris`.
- `HeliocentricPosition` имеет геттеры `longitude()`, `latitude()`,
  `distance_au()`, `longitude_speed_deg_per_day()`, `motion()`, `frame()`;
  конструктор `new` и serde проверяют конечность, `distance_au > 0` и
  согласованность `motion` со знаком скорости.

### Дефолты и лимиты западного ядра (сводно)

| Параметр | Значение по умолчанию / лимит |
|---|---|
| Расчётные точки `PointSet::default_chart()` | 14: 9 тел (Sun…Neptune, без Pluto) + 4 узла + `Mean` Лилит (без `True` Лилит и Селены) |
| Позиции `NatalChart` по умолчанию | **27**: 14 расчётных точек + 6 углов + 7 герметических жребиев |
| `PointSet::all_bodies()` в карте | **23**: 10 тел (включая Pluto) + 6 углов + 7 жребиев |
| Карта с `True` Лилит и Селеной | **29**: 14 + `True` Лилит + Селена + 6 углов + 7 жребиев |
| Максимум позиций `Positions` / serde / `VedicChart` | **30** (10 тел + 4 узла + 2 Лилит + Селена + 6 углов + 7 жребиев); `PointSet` — до 17 бит |
| Виды аспектов | **20**: 5 мажорных + 6 минорных + `Septile`/`Novile` + 7 расширенных гармоник; по умолчанию `major()` (только 5 мажорных), `minor()` — 6 минорных, `all()` — 11 классических, `harmonics()` — септиль/новиль, `complete()` — 13, `extended_harmonics()`/`extended()` — 7 новых, `full()`/`all_with_harmonics()` — все 20 |
| Массив орбисов `AspectOptions` / serde | **20** (`[Option<f64>; 20]`) |
| Жребии | 7 всегда в `Positions`; аспекты к ним — только `include_lots(true)` (по умолчанию `false`) |

## Ведический слой `genitura::vedic` (v0.2–v0.3)

Ведические функции не дублируют астрономию: они принимают уже готовые
сидерические долготы `EclipticLongitude` или сидерическую `NatalChart`
(`Zodiac::Sidereal(_)`). Тропическая карта отклоняется с `Error::Input` и
полем `zodiac`. Дома — целознаковые (Whole Sign) от сидерической Лагны; все
интервалы полуоткрытые `[start, end)`; аспекты считаются по сидерическим
**знакам**, а не по орбисам в градусах.

### Накшатры, варги, дришти и `VedicChart`

```rust
use genitura::prelude::*;

// Натальная карта в сидерическом зодиаке (Лахири, WholeSign).
let sidereal_chart = NatalChart::builder(&ephemeris, &birth)
    .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
    .house_system(HouseSystem::WholeSign)
    .build()?;

let vedic = VedicChart::from_natal(&sidereal_chart, VedicOptions::new())?;
let moon = vedic.moon().expect("в карте есть Луна");
println!(
    "Луна: {:?}, пада {}, знак пады {:?}, D9 {:?}",
    moon.nakshatra().nakshatra(),
    moon.nakshatra().pada(),
    moon.nakshatra().pada_sign(),
    moon.varga_sign(Varga::D9Navamsa),
);
for varga in Varga::ALL {
    println!("{varga:?}: {:?}", moon.varga_sign(varga));
}
assert_eq!(vedic.lagna_nakshatra(), nakshatra_position(vedic.lagna_longitude()));
```

Чистые функции для долгот (удобны для тестов и синтетических карт):

```rust
use genitura::prelude::*;

let lon = EclipticLongitude::from_degrees(0.0)?;
let pos = nakshatra_position(lon);
assert_eq!(pos.nakshatra(), Nakshatra::Ashvini);
assert_eq!(pos.pada(), 1);
assert_eq!(pos.pada_sign(), Sign::Aries);
assert_eq!(pos.lord(), NakshatraLord::Ketu);

let navamsa = EclipticLongitude::from_degrees(3.0 + 20.0 / 60.0)?;
assert_eq!(varga_sign(Varga::D9Navamsa, navamsa), Sign::Taurus);
assert_eq!(Varga::D9, Varga::D9Navamsa);

// Полные граха-дришти по BPHS 26.4 и джаймини-раши-дришти.
assert!(graha_drishti(
    Body::Mars,
    Sign::Aries,
    Sign::Cancer,
    VedicAspectOptions::default(),
));
assert!(rashi_drishti(Sign::Aries, Sign::Leo));
```

`VedicOptions` собирает настройки накшатр, варг и дришти; `VedicChart` хранит
точки в каноническом порядке `ChartPoint`, их дома, накшатры, все 16 варг,
граха- и (опционально) раши-дришти. Синтетическую карту можно собрать без
астрономии: `VedicChart::from_placements(moment, lagna_longitude, &placements,
options)`.

### Арудха-пады, упаграхи и Сударшана

```rust
use genitura::prelude::*;
use genitura::vedic::{ArudhaOptions, CoLordPolicy, SudarshanaChart, UpagrahaOptions};

// Арудхи по D-1 знакам (по умолчанию — Sign, PrimaryOnly, исключение 1/7 включено).
let arudhas = arudha_padas(&vedic, &ArudhaOptions::new())?;
println!("AL = {:?}", arudhas.get(HouseNumber::new(1)?));

// 11 упаграх: 5 солнечных + 6 временных (по восходу/закату в месте рождения).
let upagrahas = upagrahas(&sidereal_chart, &ephemeris, &UpagrahaOptions::new())?;
if let Some(reason) = upagrahas.temporal_unavailable() {
    // Полярный день/ночь: временные упаграхи недоступны (классическое поведение).
    println!("временные упаграхи недоступны: {}", reason.message());
} else {
    println!("Гулика: {:?}", upagrahas.get(Upagraha::Gulika).map(|p| p.longitude()));
}
// Явный неклассический вариант для полярных широт:
let polar_options = UpagrahaOptions::new()
    .with_polar_fallback(genitura::vedic::PolarFallback::EqualDayNight);

// Сударшана-карта: три колеса домов от Лагны, Луны и Солнца.
let sudarshana = SudarshanaChart::from_vedic(&vedic)?;
println!("дома 1: {:?}", sudarshana.house_signs(HouseNumber::new(1)?));
```

Солнечные упаграхи считаются и без эфемерид:
`solar_upagrahas(sun_sidereal_longitude)` возвращает `Dhuma`, `Vyatipata`,
`Parivesha`, `Indrachapa`, `Upaketu`. Временные (`Kaala`, `Mrityu`,
`ArthaPraharaka`, `YamaGhantaka`, `Gulika`, `Mandi`) привязаны к окну
восход→закат или закат→следующий восход, разбитому на 8 частей; долгота —
сидерическая Лагна на выбранный момент внутри части (по умолчанию начало
части; для Манди — середина).

- **Точнодолготные арудхи (`ArudhaMode::ExactLongitude`):**
  `arudha_longitude_padas(&chart, &options)` и чистая
  `arudha_longitude_padas_from_graha_longitudes(lagna, &[(Graha,
  EclipticLongitude)], options)` возвращают `ArudhaLongitudePadas`
  (`longitudes()`, `get(house)`, `sign(house)`, `signs()`, `lord_used`,
  `co_lord_used`). Дом `h` имеет опорную долготу `A_h = Лагна +
  30°·(h − 1)`, пада считается по правилу `P = (2·L − A_h) mod 360°`, где
  `L` — долгота управителя (Марс/Сатурн по умолчанию для Скорпиона/Водолея,
  политика `CoLordPolicy` та же). Исключение проверяется по **знаку** `P`:
  если пада попала в знак дома или 7-й от него, долгота сдвигается на 10-й
  знак (`P := (P + 270°) mod 360°`). `arudha_padas` в режиме
  `ExactLongitude` возвращает **знаки** точных пад (`ArudhaPadas`), а
  `arudha_padas_from_graha_signs` отклоняет режим ошибкой `arudha.mode`
  (долготы грах неизвестны). При долготах в начале знаков результат
  совпадает со знаковым алгоритмом; `apply_exception(false)` оставляет
  исследовательский режим без исключения.
- **Восход/закат для упаграх:** `SunriseDefinition` явно выбирает порог
  высоты центра/края диска (`VisibleUpperLimb` по умолчанию — видимый верхний
  край, `UpperLimbWithoutRefraction`, `CenterWithoutRefraction`,
  `ApparentCenter`) или неклассическую опцию
  `SunriseDefinition::FixedSixEighteenLmt` (JHora): день/ночь всегда
  разграничены `06:00`/`18:00` местного среднего времени по долготе
  наблюдателя, восход/закат у эфемерид не запрашиваются. Опция включается
  только явно `UpagrahaOptions::with_sunrise_definition`.

### Даши, гочара и Аштакаварга (v0.3)

```rust
use genitura::prelude::*;
use genitura::vedic::{
    CharaDashaOptions, GocharaOptions, VimshottariOptions, YoginiOptions,
    ashtakavarga, chara_dasha, gochara_with_ashtakavarga, vimshottari_dasha,
    yogini_dasha,
};

// Даши строятся по сидерической карте; интервалы — [start, end), UTC.
let vim = vimshottari_dasha(&vedic, &VimshottariOptions::new().with_levels(2))?;
assert!(vim.checks().valid());
println!("первая махадаша: {:?}..{:?}", vim.roots()[0].start(), vim.roots()[0].end());
println!("активные периоды на рождение: {}", vim.active_periods_at(vedic.moment().utc()).len());

let yogini = yogini_dasha(&vedic, &YoginiOptions::new().with_levels(1))?;
let chara = chara_dasha(&vedic, &CharaDashaOptions::new().with_levels(1))?;
assert!(yogini.checks().valid() && chara.checks().valid());

// Аштакаварга: BAV/PAV/SAV по таблицам Парашары (BPHS, гл. 66).
let av = ashtakavarga(&vedic)?;
assert!(av.checks().valid());
assert_eq!(av.checks().sav_total(), 337);
println!("SAV в Овне: {}", av.sav_bindus(Sign::Aries));
println!("BAV Солнца в Овне: {}", av.bindus(AshtakavargaPlanet::Sun, Sign::Aries));

// Гочара: транзитная карта на другую дату + натальная карта.
// transit_vedic — VedicChart, построенная тем же способом на транзитный момент.
let gochara = gochara_with_ashtakavarga(
    &transit_vedic,
    &vedic,
    &GocharaOptions::new(),
    &av,
)?;
for entry in gochara.transits() {
    println!(
        "{:?}: дом от Луны {}, благоприятно {}, ведха {}",
        entry.graha(),
        entry.house_from_moon().get(),
        entry.favourable(),
        entry.is_vedha(),
    );
}
```

`DashaOptions` объединяет общие и школьные настройки; отдельные функции
`vimshottari_dasha`, `yogini_dasha`, `chara_dasha` принимают свои опции.
`gochara` без Аштакаварги оставляет `bindus()`/`sav_bindus()` равными `None`;
`gochara_with_ashtakavarga` подставляет бинду BAV (для 7 планет) и SAV (для
всех грах).

**Варга-Аштакаварга:** `ashtakavarga_for_varga(&chart, varga)` и
`ashtakavarga_for_varga_with_options(&chart, varga, &options)` строят
BAV/PAV/SAV по знакам семи грах и Лагны в выбранной варге (например,
`Varga::D9Navamsa`), подставляя их в те же таблицы Парашары вместо D-1. Это
соглашение «варга-Аштакаварга»: отдельные классические таблицы для варг не
используются, поэтому контрольные суммы те же (BAV 48…56, SAV 337).

### Переменная длина года в дашах

Модель длины года задаётся `YearLength`: по умолчанию
`YearLength::FixedDays(365.25)` (юлианский год). Переменные варианты —
`YearLength::SolarReturn { frame: SolarYearFrame, mean_or_true:
SolarYearMode }`, `YearLength::SolarLongitude360` и `YearLength::Tithi360` —
требуют календаря `YearArithmetic`; старые функции без календаря
(`vimshottari_dasha`, `yogini_dasha`, `chara_dasha`, `sudarshana_dasha`,
`chara_dasha_from_signs`, `sudarshana_dasha_from_signs`) по-прежнему
возвращают явную ошибку `Error::Input` с полем `year_length` (без тихой
подмены 365.25).

```rust
use genitura::prelude::*;

// Провайдер долгот реализует YearLongitudeProvider::tropical_longitude;
// штатный путь — VariableYearCalendar::from_ephemeris(&vedic_chart, &ephemeris, model).
let calendar = VariableYearCalendar::from_provider(&vedic, &provider, YearLength::SolarLongitude360)?;
let options = VimshottariOptions::new()
    .with_levels(2)
    .with_year_length(YearLength::SolarLongitude360);
let tree = vimshottari_dasha_with_calendar(&vedic, &options, &calendar)?;
let avg_year_days = tree.year_days(); // средняя длина года за пролёт дерева
```

- `VariableYearCalendar::from_ephemeris(chart, &ephemeris, year_length)` или
  `from_provider(chart, &provider, year_length)` строит календарь, привязанный
  к моменту рождения; для `FixedDays` он не нужен и возвращает ошибку
  `year_length`. Календарь реализует `YearArithmetic`: `year_length()`,
  `year_start(anchor, year_index)` (юлианская дата UTC начала года с
  индексом; `0` — рождение, отрицательные индексы — назад), `instant_at(anchor,
  years)` (дробное смещение), `anchor_jd()`. Границы ищутся численно
  (бисекция по развёрнутой разности долгот, допуск `1e-9` суток ≈ 0.086 мс) и
  кэшируются.
- `*_with_calendar`: `vimshottari_dasha_with_calendar`,
  `yogini_dasha_with_calendar`, `chara_dasha_with_calendar`,
  `chara_dasha_from_signs_with_calendar`, `sudarshana_dasha_with_calendar`,
  `sudarshana_dasha_from_signs_with_calendar`; те же методы есть у
  `DashaOptions`. Модель `calendar.year_length()` обязана совпадать с
  эффективной длиной года опций, иначе ошибка `dasha.year_calendar`.
- **Соглашение о подпериодах:** граница `k` — момент следующего прохождения
  годового цикла (назад симметрично); внутри года смещение интерполируется
  **линейно** между соседними границами
  (`instant(k + f) = boundary(k) + f · (boundary(k+1) − boundary(k))`).
  Подпериоды делят фактический интервал родителя пропорционально долям лет;
  `DashaTree::year_days()` для переменной модели — средняя длина года за
  номинальный пролёт дерева (`nominal_root_days / суммарные годы`), а точные
  границы периодов — в `start()`/`end()`.
- **Солнечные модели:** `SolarReturn`/`SolarLongitude360` — время, за которое
  Солнце продвигается на 360° от позиции на границе года по видимой
  геоцентрической тропической долготе; для `SolarYearMode::Mean` —
  аналитическая средняя тропическая долгота Солнца (Meeus 25.2), `365.2422`
  суток используется только как стартовая догадка поиска. `SolarYearFrame::
  {Sidereal, Tropical}` при текущей модели постоянной айанамши дают
  одинаковые границы (постоянный сдвиг сокращается в дуге 360°); различие
  потребовало бы айанамши как функции времени — это ограничение, а не
  подмена. **`Tithi360`:** год — время роста элонгации `Луна − Солнце` на
  `360 · 12° = 4320°` (360 полных титхи; средняя длина ≈354.367 суток —
  только стартовая догадка, фактическая переменна).

### Панчанга, Сударшана-даша и 28-накшатровая схема с Абхиджит

```rust
use genitura::prelude::*;
use genitura::vedic::nakshatra_position_with_scheme;

// Панчанга по сидерической D-1 карте: титхи, пакша, накшатра (27-схема),
// йога, карана и опциональный вар-день.
let p = panchanga(&vedic)?;
println!(
    "{} / {:?} / {} / {} / {:?}",
    p.tithi().full_name(),
    p.paksha(),
    p.yoga().name(),
    p.karana().name(),
    p.nakshatra().nakshatra(),
);
// Классический вар-день считается от восхода, поэтому по умолчанию
// Panchanga::vara() == None; передать его можно явно:
let with_vara = panchanga_with_options(
    &vedic,
    &PanchangaOptions::new().with_vara(Some(Vara::Wednesday)),
)?;

// Чистые функции по долготам (без астрономии).
let p = panchanga_from_longitudes(
    EclipticLongitude::from_degrees(0.0)?,
    EclipticLongitude::from_degrees(0.0)?,
);
assert_eq!((p.tithi().index(), p.karana().name()), (1, "Kimstughna"));

// Сударшана-даша: 12 домов-дат по 1 году (цикл 12 лет), уровни MD/AD/PD.
let sd = sudarshana_dasha(&vedic)?;
assert!(sd.checks().valid());
let active = sd.active_at(vedic.moment().utc());
println!("активный дом: {}", active[0].house().get());
let sd = sudarshana_dasha_with_options(
    &vedic,
    &SudarshanaDashaOptions::new()
        .with_levels(2)
        .with_anchor(SudarshanaAnchor::Lagna),
)?;

// 28-накшатровая схема с Абхиджит: дуга [276°40′, 280°53′20″).
let in_abhijit = nakshatra_position_with_scheme(
    EclipticLongitude::from_degrees(278.0)?,
    NakshatraScheme::WithAbhijit,
);
assert_eq!(in_abhijit.nakshatra(), Nakshatra::Abhijit);
assert_eq!(in_abhijit.lord_opt(), None);
assert_eq!(
    nakshatra_position(EclipticLongitude::from_degrees(278.0)?).nakshatra(),
    Nakshatra::UttaraAshadha,
);
```

`Nakshatra::Abhijit` — интеркалярная 28-я накшатра (индекс 27, номер 28):
`NakshatraScheme::Nakshatra27` остаётся схемой по умолчанию и не меняется;
`NakshatraScheme::WithAbhijit` вырезает дугу `[276°40′, 280°53′20″)`
(`ABHIJIT_START_DEGREES`/`ABHIJIT_END_DEGREES`) из конца Уттара-Ашадхи и
начала Шраваны, так что 28 полуоткрытых интервалов непрерывно покрывают
`0..360°`. Управителя Вимшоттари у Абхиджит нет (`lord_opt() == None`);
`lord()` сохранён для совместимости и возвращает управителя 27-схемы в той же
долготе. Регулярных пад у Абхиджит нет: его дуга делится на 4 равные части
по `1°03′20″`, а `pada_sign` берётся по D9-знаку фактической долготы. Даши
(Вимшоттари, Йогини, Чара) всегда используют 27-схему, даже если карта
построена с `WithAbhijit`.

### Шодхана, шодхья-пинда и сила соуправителей (`CoLordPolicy::Stronger`)

Слой шодханы опционален и не меняет базовую `Ashtakavarga`: он принимает
готовую BAV или строит её по карте:

```rust
use genitura::prelude::*;
use genitura::vedic::{AshtakavargaOptions, AshtakavargaPlanet, ShodhanaOptions};

// Трикона- и экадхипати-шодхана включены по умолчанию; пинда — по запросу.
let options = ShodhanaOptions::new().with_pinda(true);
let shodhana = ashtakavarga_with_shodhana(
    &vedic,
    &AshtakavargaOptions::default(),
    &options,
)?;
assert!(shodhana.checks().valid());
assert_eq!(shodhana.pindas().map(|pindas| pindas.len()), Some(7));

let pinda = shodhya_pinda(&shodhana, AshtakavargaPlanet::Sun)?;
println!(
    "раши-пинда {}, граха-пинда {}, итог {}",
    pinda.rasi_pinda(),
    pinda.graha_pinda(),
    pinda.total()
);
// Все 7 планетных пинд: `shodhya_pindas(&shodhana)?`; для Лагны пинда не
// определяется (явная ошибка `Error::Input`).
```

- **Трикона-шодхана** применяется к каждой BAV по тройкам
  `(Ar, Le, Sg)`, `(Ta, Vi, Cp)`, `(Ge, Li, Aq)`, `(Cn, Sc, Pi)`: при
  наличии нуля тройка сохраняется (`TrikonaZeroRule::PreserveIfAnyZero`,
  по умолчанию), при равных значениях обнуляется, иначе вычитается минимум
  тройки; вариант `ZeroThirdIfTwoZeros` обнуляет третий знак при двух нулях.
- **Экадхипати-шодхана** применяется после триконы к парам знаков одного
  управителя `(Ar, Sc)`, `(Ta, Li)`, `(Ge, Vi)`, `(Sg, Pi)`, `(Cp, Aq)` с
  учётом занятости знаков грахами. `shodhana_from_chart` и
  `ashtakavarga_with_shodhana` заполняют занятость и знаки 7 планет по
  карте (по умолчанию узлы тоже занимают знаки; флаг
  `with_nodes_occupy_signs(false)` исключает их). Чистая `shodhana`
  использует занятость и знаки из `ShodhanaOptions` как есть.
- **Шодхья-пинда** = раши-пинда (`Σ SoAV[sign] × [7,10,8,4,10,6,7,8,9,5,11,12]`)
  + граха-пинда (`Σ SoAV[sign_of_planet] × [5,5,8,5,10,7,5]` для
  Sun…Saturn, PVR Table 28/29); считается по итоговой строке после
  экадхипати и только для 7 планет (для Лагны — ошибка
  `ashtakavarga_shodhana.pinda`). `ShodhanaOptions` также доступен под
  псевдонимом `AshtakavargaReductionOptions`; `ShodhanaAshtakavarga` хранит
  строки после триконы (`soav`/`rav`), итоговые строки (`ekadhipati`),
  пинды и контрольные суммы `checks()`.

**Сила соуправителей** (`co_lord_strength`, `co_lord_strength_with_options`)
сравнивает соуправителей Скорпиона (Марс и Кету) и Водолея (Сатурн и Раху)
в вирупах:

- планетный управитель (Марс/Сатурн) — по **полной Шадбале**
  (`shadbala(...).planet(...).total_virupas()`);
- узел (Кету/Раху) — по явно документированной знаковой оценке
  `graha_strength(...).total() × NODE_VIRUPAS_PER_POINT`
  (`NODE_VIRUPAS_PER_POINT = 60.0 = VIRUPAS_PER_RUPA`: один балл трёхфакторной
  оценки = одна рупа = 60 вируп). Это соглашение реализации, а не
  классическая Шадбала узлов (в BPHS Шадбала для Раху/Кету не определена).

При равенстве (допуск `1e-9` вирупы) детерминированно выбирается основной
управитель (`tie_broken() == true`). `CoLordStrength` хранит результат
`selected()`, эффективные силы `primary_virupas()`/`co_lord_virupas()`,
полную Шадбалу планеты `primary_shadbala()`, а также сохранённые для
обратной совместимости разложения `primary_strength()`/`co_lord_strength()`.

**Упрощённая знаковая оценка** (`graha_strength`) сохранена и используется
как база узловой оценки: три фактора — достоинство в знаке (`GrahaDignity`:
экзальтация `+6`, мулатрикона `+5`, свой знак `+4`, друг `+2`, нейтрал `0`,
враг `−2`, дебитация `−6`), целознаковый дом от Лагны (`1-й +5`; `5/9 +4`;
`4/7/10 +3`; `3/11 +1`; `2-й 0`; `6/8/12 −3`) и полученные граха-дришти
(`+1` за каждую естественно благотворную граху, `−1` за вредительную). Она
**не является Шадбалой** и не учитывает стхана-балу по градусам/варгам,
диг-балу, кала-балу, чешта-балу, найсиргья-балу, дриг-балу по орбисам,
сожжение и варга-дипадью.

```rust
use genitura::prelude::*;

let shadbala_options = ShadbalaOptions::new();
let strength = co_lord_strength_with_options(&vedic, Sign::Scorpio, &shadbala_options)?;
println!(
    "Скорпион: выбран {:?} (Шадбала Марса {}, Кету {} = {:?} × 60), tie-break: {}",
    strength.selected(),
    strength.primary_virupas(),
    strength.co_lord_virupas(),
    strength.co_lord_strength().total(),
    strength.tie_broken()
);
let arudhas = arudha_padas(
    &vedic,
    &ArudhaOptions::new()
        .with_co_lord_policy(CoLordPolicy::Stronger)
        .with_shadbala_options(shadbala_options),
)?;
```

Для Скорпиона сравниваются Марс (основной) и Кету, для Водолея — Сатурн
(основной) и Раху. `CoLordPolicy::Stronger` работает в
`arudha_padas(&vedic, ...)`, где есть `VedicChart` (дома и аспекты) и опции
Шадбалы из `ArudhaOptions::with_shadbala_options`
(`effective_shadbala_options()` возвращает `ShadbalaOptions::default()` по
умолчанию); чистая `arudha_padas_from_graha_signs` возвращает `Error::Input` с
полем `arudha.co_lord_policy`. Функции `graha_strength` и `co_lord_strength`
сохранены (`co_lord_strength` — синоним `co_lord_strength_with_options` с
опциями Шадбалы по умолчанию).

### Шадбала и Дрик-бала

Функция `shadbala(chart, &options) -> Result<Shadbala, Error>` считает
классическую **Шадбалу (шесть сил)** и **Дрик-балу** для семи грах
(`SHADBALA_GRAHAS`: Солнце, Луна, Марс, Меркурий, Юпитер, Венера, Сатурн);
Раху и Кету в Шадбалу не входят (`Shadbala::planet` для них возвращает
`None`). Все величины хранятся в **вирупах** (шаштиамшах), `1 рупа = 60
вируп` (`VIRUPAS_PER_RUPA = 60.0`); у компонентов есть геттеры
`total_virupas()`/`total_rupas()` (или `*_virupas()`/`*_rupas()`), и только
преобразование в рупы делит на 60.

```rust
use genitura::prelude::*;
use genitura::vedic::{
    DrikBalaScheme, MissingCheshtaPolicy, SaptavargajaScheme,
};

let options = ShadbalaOptions::new()
    .with_day_window(6.0, 18.0)
    .with_varsha_lord(Some(Graha::Jupiter))
    .with_masa_lord(Some(Graha::Venus))
    .with_saptavargaja_scheme(SaptavargajaScheme::Sripati)
    .with_cheshta_kendra(Graha::Mars, 100.0)
    .with_missing_cheshta(MissingCheshtaPolicy::Zero)
    .with_drik_scheme(DrikBalaScheme::Bphs27_19);
let result = shadbala(&vedic, &options)?;
for planet in result.iter() {
    println!(
        "{:?}: {} вируп ({} руп), минимум {}, ratio {:.2}, силён {}",
        planet.graha(),
        planet.total_virupas(),
        planet.total_rupas(),
        planet.required_minimum_virupas(),
        planet.ratio(),
        planet.is_strong(),
    );
}
```

Компоненты (`PlanetShadbala`):

| Сила | Тип | Состав |
|---|---|---|
| Стхана | `SthanaBala` | учча-бала (BPHS 27.1), саптаваргаджа (D1, D2, D3, D7, D9, D12, D30; `SaptavargajaPart`), оджа-югма-рашьянша, кендради, дреккана |
| Диг | `f64` (`dig_bala_virupas`) | целознаковые дома: Солнце/Марс — юг (10-й), Юпитер/Меркурий — восток (1-й), Луна/Венера — север (4-й), Сатурн — запад (7-й) |
| Кала | `KalaBala` | натхоннатха, пакша, трибхага, варша-маса-дина-хора (`VarshaMasaDinaHoraBala`), аяна, юддха (`YuddhaEvent`) |
| Чешта | `CheshtaBala` | Солнце = аяна-бала; Луна = пакша-бала; Марс–Сатурн — кендра из опции или шкала движения по скорости/направлению (`CheshtaSource`, `CheshtaMotion`) |
| Найсаргика | `f64` | фиксированные BPHS 27.14 (60, 60·6/7, …, 60/7 вируп) |
| Дрик | `DrikBala` | спхута-дришти каждого аспектора (`DrikAspect`), четверти благотворных/вредительных + «super add» полного аспекта Меркурия/Юпитера в схеме по умолчанию |

`total_virupas()` равен сумме шести компонент (включая юддху внутри кала-балы
и отрицательную дрик-балу), `ratio = total / required`, `is_strong()` —
`total >= required` с допуском `1e-9`. Минимальные требования BPHS 27.32–33
(`SHADBALA_REQUIRED_MINIMUM_VIRUPAS`, `required_minimum_virupas(graha)`):

| Граха | Солнце | Луна | Марс | Меркурий | Юпитер | Венера | Сатурн |
|---|---:|---:|---:|---:|---:|---:|---:|
| Вирупы | 390 | 360 | 300 | 420 | 390 | 330 | 300 |
| Рупы | 6.5 | 6.0 | 5.0 | 7.0 | 6.5 | 5.5 | 5.0 |

Дополнительные результаты `PlanetShadbala` (не входят в сумму шести сил):

- **`IshtaKashtaPhala`** (`ishta_kashta()`): `Ishta = sqrt(Uchcha × Cheshta)`,
  `Kashta = sqrt((60 − Uchcha) × (60 − Cheshta))` в вирупах (учча и чешта
  ограничены `[0, 60]`; формула распространённой традиции — помеченное
  расширение). Геттеры `ishta_virupas/rupas`, `kashta_virupas/rupas`,
  `difference_virupas`.
- **`CombustionInfo`** (`combustion()`; для Солнца — `None`): сожжение по
  угловому расстоянию от Солнца и стандартным орбисам Луна 12°, Марс 17°,
  Меркурий 14° (12° ретро), Юпитер 11°, Венера 10° (8° ретро), Сатурн 15°;
  геттеры `is_combust()`, `separation_deg()`, `orb_deg()`. Отключается
  `CombustionPolicy::Disabled`.
- **Балади-авастха** (`baladi_avastha()`): по градусу в знаке `[0,6)` Bala,
  `[6,12)` Kumara, `[12,18)` Yuva, `[18,24)` Vriddha, `[24,30)` Mrita; по
  умолчанию прямой отсчёт (`BaladiAvasthaRule::Direct`), вариант
  `OddForwardEvenReverse` в чётных знаках отсчитывает `30° − градус`.

Соглашения и допущения по умолчанию:

- **Время:** часы от полуночи и гражданская дата берутся из локального
  гражданского времени момента карты (`Moment::resolution().civil()`), окно
  дня — **06:00–18:00** по умолчанию; это не местное видимое солнечное
  время. Переопределяется `with_hours_from_midnight`, `with_day_window`,
  `with_vara` (вар-день до восхода — предыдущий).
- **Варша/маса:** управители года и месяца требуют санкранти/ахарганы и
  **задаются явно** (`with_varsha_lord`, `with_masa_lord`); по умолчанию не
  заданы и дают 0 вируп. Дина/хора выводятся из вар-дня и окна суток.
- **Аянамша:** `with_ayanamsa_deg` имеет приоритет; иначе берётся
  `VedicChart::zodiac_offset_degrees()`; для синтетической карты без сдвига
  используется 0 (сидерическая долгота трактуется как тропическая) — явное
  допущение.
- **Чешта:** для Марса–Сатурна точная формула BPHS 27.24–25 включается
  явно через `with_cheshta_kendra(graha, kendra_deg)` или
  `with_mean_longitude_and_sighrochcha(graha, average_longitude_deg,
  sighrochcha_deg)` (кендра = `(средняя − сигхрочча) mod 360°`, чешта =
  `кендра / 3`). Без явной кендры при наличии скорости/направления
  применяется **упрощённая** шкала движения `CheshtaMotion`
  (`Vakra`/`Vikala`/`Mandatara`/`Manda`/`Sama`/`Chara`; пороги — соглашение
  реализации), иначе `MissingCheshtaPolicy::Zero` (по умолчанию) или
  `MissingCheshtaPolicy::Error` (ошибка `shadbala.cheshta`).
- **Дрик-бала:** по умолчанию `DrikBalaScheme::Bphs27_19` (четверть аспекта
  плюс полный аспект Меркурия/Юпитера); альтернатива `QuarterOnly` — только
  четверти. Благотворность Меркурия задаётся `with_mercury_benefic`
  (по умолчанию `true`); Луна благотворна в Шукла-пакше и вредительна в
  Кришна-пакше; дрик-бала может быть отрицательной.
- **Спорные варианты в опциях:** саптаваргаджа —
  `SaptavargajaScheme::BphsSanthanam` (по умолчанию, `45/30/20/15/10/4/2`)
  или `Sripati` (`45/30/22.5/15/7.5/3.75/1.875`); мулатрикона —
  `MoolatrikonaScope::D1Only` (по умолчанию) или `AllVargas`; юддха —
  `YuddhaRule::NorthernLatitudeWithVenus` (по умолчанию),
  `LowerLongitude` или `Disabled`. Сожжение — `CombustionPolicy::Standard`
  (по умолчанию) или `Disabled`; Балади-авастха — `BaladiAvasthaRule::Direct`
  (по умолчанию) или `OddForwardEvenReverse`.
- **Метаданные `VedicChart`:** карта хранит `PointEphemeris` каждой точки
  (широта, расстояние, скорость долготы, `Motion`) и сдвиг зодиака
  (`zodiac_offset_degrees()`). `VedicChart::from_natal` заполняет их из
  `NatalChart`; синтетическую карту можно дополнить через
  `with_point_ephemeris` и `with_zodiac_offset_degrees`. Геттеры
  `VedicPoint::{latitude, distance_au, speed_deg_per_day, motion, ephemeris}`
  доступны через `genitura::vedic::*`.

Ограничения Шадбалы:

- Без явной средней долготы/сигхроччи (или кендры) Чешта Марса–Сатурна
  считается по упрощённой шкале скорости, а не по полной формуле BPHS
  27.24–25; `Anuvakra`/`Atichara` без предыдущей позиции не определяются.
- Другие школы авастх, кроме Балади-авастхи и Деептади-авастх (`avastha`),
  не реализованы; для сожжения доступны только стандартные орбисы
  (`CombustionPolicy::{Standard, Disabled}`), без выбора школ орбисов.
  Варга-дипадья реализована в `varga_dipadya` как Вимшопака-бала (BPHS
  7.17–27); йоги — в `yogas` (23 вида).
- `CoLordPolicy::Stronger` интегрирован с Шадбалой: Марс/Сатурн сравниваются
  по полной Шадбале, Кету/Раху — по явной знаковой оценке
  `graha_strength × NODE_VIRUPAS_PER_POINT` (соглашение реализации, не
  классическая Шадбала узлов). Упрощённые `graha_strength`/`co_lord_strength`
  сохранены; `arudha_padas_from_graha_signs` для `Stronger` по-прежнему
  возвращает ошибку.
- Спорные школьные варианты (порядок дреккан, окно 06:00–18:00 как замена
  местному восходу/закату, явные варша/маса-управители, трактовка
  благотворности Меркурия/Луны, схема Дрик-балы, орбисы сожжения, правило
  Балади-авастхи) зафиксированы опциями; внешний численный оракул (JHora и
  т. п.) не использовался — контрольные значения сверены с формулами BPHS и
  ручными расчётами.

### Деептади-авастхи, варга-дипадья (Вимшопака-бала) и йоги

```rust
use genitura::prelude::*;

// Деептади-авастхи семи грах: 11 состояний, приоритеты и дружба настраиваются.
let avastha_options = AvasthaOptions::new()
    .with_priority(AvasthaPriority::AfflictionFirst)
    .with_friendship(AvasthaFriendship::Compound);
let avasthas_report = avasthas(&vedic, &avastha_options)?;
for planet in avasthas_report.iter() {
    println!(
        "{:?}: {} ({:?}), ретро {}, сожжён {}",
        planet.graha(),
        planet.avastha().name(),
        planet.dignity(),
        planet.retrograde(),
        planet.combust()
    );
}
let sun_avastha = deeptadi_avastha(&vedic, Graha::Sun, &avastha_options)?;

// Варга-дипадья: фактически Вимшопака-бала (BPHS 7.17–27), сумма весов 20.
let varga_options = VargaDipadyaOptions::new()
    .with_scheme(VargaDipadyaScheme::Shodasavarga)
    .with_dignity_mode(VargaDipadyaDignityMode::FullDignity);
let varga = varga_dipadya(&vedic, &varga_options)?;
for planet in varga.ranked() {
    println!("{:?}: {:.2} баллов, ранг {}", planet.graha(), planet.total(), planet.rank());
}

// Йоги D-1: 23 вида; спорная KalaSarpa выключена по умолчанию.
let yoga_report = yogas(&vedic, &YogaOptions::new())?;
println!("найдено йог: {}", yoga_report.len());
for occurrence in yoga_report.iter() {
    println!("{}: {:?}", occurrence.kind().name(), occurrence.grahas());
}
```

**Деептади-авастхи (`avasthas`, `deeptadi_avastha`, `Avasthas`, `PlanetAvastha`, `AvasthaOptions`):**

- `DeeptadiAvastha` — 11 состояний: `Deepta` (экзальтация), `Swastha`
  (собственный знак или мулатрикона), `Pramudita` (великий друг), `Santa`
  (друг), `Deena` (нейтрал), `Khala` (враг), `Atikhala` (великий враг),
  `Duhkhita` (дебитация), `Vikala` (соединение с естественным вредителем
  Солнце/Марс/Сатурн), `Kopa` (сожжение), `Vakra` (ретроградность).
  `Atikhala` и `Vakra` — расширения модели; имена и соответствия ступеням
  даны по традиции BPHS/Phaladeepika и являются соглашением реализации,
  а не сверенным внешним оракулом.
- `AvasthaDignity` — 9 ступеней знаковой лестницы: `Exalted`,
  `Moolatrikona`, `OwnSign`, `GreatFriend`, `Friend`, `Neutral`, `Enemy`,
  `GreatEnemy`, `Debilitated`.
- `AvasthaPriority::{AfflictionFirst (по умолчанию), DignityFirst}`:
  `AfflictionFirst` выбирает одно состояние в порядке сожжение → соединение
  с вредителем → ретроградность → знак; `DignityFirst` сначала берёт
  ступень знака, а аффликции остаются флагами `PlanetAvastha`
  (`combust()`, `combustion()`, `retrograde()`, `retrograde_known()`,
  `malefic_company()`).
- Дружба `AvasthaFriendship::{Compound (по умолчанию), Natural}`:
  `Compound` — панчадха-майтри (естественная + временная дружба по D-1),
  `Natural` — только естественная (без временной).
- Опции `AvasthaOptions`: `with_combustion_policy` (`CombustionPolicy::
  {Standard (по умолчанию), Disabled}`), `with_moolatrikona_as_swastha`
  (по умолчанию `true`), `with_malefic_company` (по умолчанию `true`),
  `with_retrograde_state` (по умолчанию `true`), `with_missing_retrograde`
  (`RetrogradeMissingPolicy::{Ignore (по умолчанию), Error}`),
  `with_priority`, `with_friendship`.
- `Avasthas` хранит отчёт по семи грахам в порядке `SHADBALA_GRAHAS`;
  узлы и отсутствующие грахи дают `Error::Input` (`field = "avastha.graha"`).
  Serde: `Avasthas`/`PlanetAvastha`/`AvasthaOptions` сериализуются и
  десериализуются.

**Варга-дипадья (`varga_dipadya`, `VargaDipadyaReport`, `VargaDipadyaOptions`, `VargaDipadyaScheme`):**

- Термин «варга-дипадья» — запрошенное имя; канонического санскритского
  фактора с таким названием в BPHS/Phaladeepika нет. Реализована
  **Вимшопака-бала** (BPHS 7.17–27) — двадцатибалльная оценка силы планеты
  по набору варг (сумма весов = 20); «варгадхипати» (управитель знака
  варги) доступен как `VargaDipadyaPart::sign_lord()`. Это не Шадбала и не
  замена `saptavargaja-bala`.
- Схемы `VargaDipadyaScheme` (константы `SHADVARGA_WEIGHTS`,
  `SAPTAVARGA_WEIGHTS`, `DASAVARGA_WEIGHTS`, `SHODASAVARGA_WEIGHTS`):
  `Shadvarga` (D1 6, D2 2, D3 4, D9 5, D12 2, D30 1), `Saptavarga`
  (D1 5, D2 2, D3 3, D7 2.5, D9 4.5, D12 2, D30 1), `Dasavarga`
  (D1 3, D60 5, остальные восемь по 1.5), `Shodasavarga` (по умолчанию,
  все 16 варг: D1 3.5, D2 1, D3 1, D4 0.5, D7 0.5, D9 3, D10 0.5, D12 0.5,
  D16 2, D20 0.5, D24 0.5, D27 0.5, D30 1, D40 0.5, D45 0.5, D60 4).
- Достоинство `VargaDipadyaDignityMode`:
  `FullDignity` (по умолчанию) — экзальтация/мулатрикона/собственный знак
  = 20, великий друг 18, друг 15, нейтрал 10, враг 7, великий враг 5,
  дебитация 0; вклад варги `вес × баллы / 20`, итог `0…20`;
  `RelationOnly` — буквальная шкала BPHS 7.24–25 только по отношению к
  управителю знака (20/18/15/10/7/5, экзальтация и дебитация отдельно не
  премируются).
- Дружба — `AvasthaFriendship::{Compound (по умолчанию), Natural}`;
  временная половина читается по D-1. Узлы в Вимшопаку не входят: отчёт
  строится для семи грах, для Раху/Кету `planet()` возвращает `None`.
- Полосы `VargaDipadyaBand` по BPHS 7.27: `< 5` `Negligible`, `[5, 10)`
  `Small`, `[10, 15)` `Moderate`, `>= 15` `Full`. `is_strong()` — итог не
  ниже `strong_threshold` (по умолчанию `15.0`, допуск `1e-9`); `rank()` —
  1 у сильнейшей, равные итоги делят место (1, 2, 2, 4, …). Serde
  round-trip отчёта и опций.

**Йоги (`yogas`, `YogaReport`, `YogaOptions`, `YogaKind`, `YogaOccurrence`):**

Реализовано **23 вида** (`YogaKind::ALL`): `Ruchaka`, `Bhadra`, `Hamsa`,
`Malavya`, `Sasa` (Панча-Махапуруша), `Gajakesari`, `Budhaditya`,
`ChandraMangala`, `Sunapha`, `Anapha`, `Durudhura`, `Kemadruma`, `Vesi`,
`Vasi`, `Ubhayachari`, `RajaYoga`, `DhanaYoga`, `ViparitaRajaYoga`, `Amala`,
`Saraswati`, `Lakshmi`, `Chatussagara`, `KalaSarpa`.

- **Панча-Махапуруша:** граха в кендре от Лагны (`1/4/7/10`) в собственном,
  экзальтированном или мулатриконном знаке; учёт экзальтации и мулатриконы
  — опции `with_mahapurusha_include_exaltation` /
  `with_mahapurusha_include_moolatrikona` (по умолчанию включены), точные
  градусы не проверяются.
- **Gajakesari:** Юпитер в кендре от Луны. **Budhaditya:** Солнце и Меркурий
  в одном знаке; по умолчанию требуется несожжённый Меркурий (стандартные
  орбисы Шадбалы; отключается
  `with_budhaditya_require_uncombust_mercury`). **ChandraMangala:** Луна и
  Марс в одном знаке.
- **Sunapha / Anapha / Durudhura / Kemadruma:** планеты (без Солнца и Луны;
  узлы — при `include_nodes`, по умолчанию выключены) во 2-м / 12-м от Луны
  / в обоих (Durudhura вместо пары Sunapha+Anapha). `Kemadruma` — нет планет
  во 2-м/12-м и с Луной (кроме Солнца); отмены (`kemadruma_cancellation`,
  по умолчанию включена): Луна в кендре от Лагны, любая граха в кендре от
  Луны, Луна в своём/экзальтационном/мулатриконном знаке, Юпитер соединён с
  Луной или аспектирует её знак.
- **Vesi / Vasi / Ubhayachari:** планеты (без Солнца и Луны) во 2-м / 12-м
  / обоих от Солнца.
- **RajaYoga / DhanaYoga:** связь управителей кендры (`1/4/7/10`) и триконы
  (`1/5/9`), а для Dhana — домов богатства `2/5/9/11`; типы связи
  (`YogaConnectionOptions`: соединение, взаимный полный аспект, обмен
  знаками; по умолчанию все включены, `include_aspects(false)` оставляет
  соединение и обмен). Пары с одним управителем (йогакарака) и
  скрещённое положение без связи не выдаются; соуправители Скорпиона/
  Водолея не используются.
- **ViparitaRajaYoga:** по Phaladeepika 6.57 — `Harsha` (управитель 6-го в
  дустхане `6/8/12`), `Sarala` (8-го), `Vimala` (12-го, включая свой дом);
  вариант указывается в описании/`notes`. Дополнительно ассоциации разных
  управителей дустхан (`viparita_include_associations`, по умолчанию
  включена). Условие изоляции из Uttarakalamrita не проверяется и явно
  помечено в `notes`.
- **Amala:** в 10-м от Лагны или Луны только естественно благотворные
  (Луна, Меркурий, Юпитер, Венера) и хотя бы одна из них; вредители и узлы
  (при `include_nodes`) отсутствуют.
- **Saraswati:** Венера, Юпитер и Меркурий в кендре/триконе/2-м доме
  (`1/2/4/5/7/9/10`); по умолчанию требуется достоинство Юпитера
  (собственный/экзальтация/мулатрикона/дружественный знак; отключается
  `with_saraswati_require_jupiter_dignity`).
- **Lakshmi:** `LakshmiScheme::Phaladeepika` (по умолчанию) — управитель
  9-го и Венера в собственном/экзальтационном/мулатриконном знаке и оба в
  кендре или триконе; `LakshmiScheme::Bphs36` — управитель 9-го в кендре и
  в сильном знаке (упрощение: сила Лагнеши не оценивается, помечено в
  `notes`).
- **Chatussagara:** заняты все четыре кендры; опция
  `chatussagara_require_all_planets_in_kendras` требует все учтённые грахи в
  кендрах.
- **KalaSarpa:** все семь грах строго по одну сторону оси Раху–Кету. Йога
  спорная/современная (в BPHS и Phaladeepika не найдена), поэтому
  **выключена по умолчанию** (`include_kala_sarpa = false`); при включении
  в `notes` ставится предупреждение, планеты на оси не допускаются.
- **Не реализовано:** 32 Набхаса-йоги, все 66/30 иных йог обмена
  (Phaladeepika 6.32), Neecha-Bhanga, Гаджа-Кесари с дополнительными
  условиями силы, Панча-Махапуруша с дробными варгами, арудха-лагна/
  каракамша-йоги, йоги с точными градусами/орбисами (кроме сожжения
  Меркурия), йоги от Луны в варгах.
- Отчёт детерминирован (`occurrences` отсортированы, `grahas`/`houses`/
  `signs` канонически упорядочены и дедуплицированы); serde-схема
  `YOGA_REPORT_SCHEMA_VERSION = 1` проверяет версию, сортировку и дубли при
  десериализации.

### Ключевые соглашения и дефолты ведического слоя

| Область | Значение по умолчанию / соглашение |
|---|---|
| Вход `VedicChart` | Только `Zodiac::Sidereal(_)`; тропическая карта — `Error::Input`, поле `zodiac`. Дома — Whole Sign от сидерической Лагны. `from_natal` копирует метаданные эфемерид точек (широта, расстояние, скорость, `Motion`) и сдвиг зодиака (`zodiac_offset_degrees()`); синтетические карты дополняются `with_point_ephemeris`/`with_zodiac_offset_degrees`. |
| Накшатры | 27-накшатровая схема (`NakshatraScheme::Nakshatra27`, по умолчанию), накшатра `13°20′`, пада `3°20′`; пада = знак D9. Явная 28-схема `NakshatraScheme::WithAbhijit` добавляет `Nakshatra::Abhijit` на `[276°40′, 280°53′20″)`; у Абхиджит нет управителя Вимшоттари (`lord_opt() == None`), пады — 4 равные четверти дуги с D9-знаком фактической долготы, а даши всегда используют 27-схему. |
| Варги | Стандарт Парашары (BPHS, таблица 5.2): D2 — два знака (`ParasharaTwoSigns`: нечётный 0–15° → Leo, 15–30° → Cancer, чётный наоборот), D30 — неравные части `5/5/8/7/5°`, D60 — `OwnSignForward` (`(s + k) mod 12`); доступны `ParivrittiDvaya`/`Kashinatha` (D2) и `FromAries`/`EvenReverse` (D60). |
| Долгота в варге | `q * 30°` внутри части (линейно вперёд); для D30 сегмент растягивается на 30°. |
| Дришти | Полные граха-аспекты BPHS 26.4 по знакам: 7-й всем; Марс 4/7/8; Юпитер 5/7/9; Сатурн 3/7/10. Узлы — `NodeAspectScheme::SeventhOnly`; раши-дришти по умолчанию выключены. |
| Арудхи | Знаковый алгоритм `ArudhaMode::Sign` (по умолчанию) или точнодолготный `ExactLongitude` (`P = (2·L − A_h) mod 360°` в `ArudhaLongitudePadas`, `arudha_longitude_padas`; `arudha_padas` даёт знаки точных пад); исключение «пада в знаке дома или 7-м от него → 10-й знак» (`+270°`) включено; соуправители Скорпиона/Водолея — `CoLordPolicy::PrimaryOnly` (Марс/Сатурн). Доступны `KetuRahu`, `Explicit` и `Stronger` (в `arudha_padas`: полная Шадбала планеты против вирупа-оценки узла `graha_strength × NODE_VIRUPAS_PER_POINT`; опции — `ArudhaOptions::with_shadbala_options`; в `arudha_padas_from_graha_signs` — ошибка `arudha.co_lord_policy`, для `ExactLongitude` — `arudha.mode`). |
| Упаграхи | 5 солнечных + 6 временных. Восход — видимый верхний край (`VisibleUpperLimb`, порог `−0.8333°`); явные варианты — `UpperLimbWithoutRefraction`, `CenterWithoutRefraction`, `ApparentCenter` и неклассический `FixedSixEighteenLmt` (06:00/18:00 LMT по долготе наблюдателя, без запроса горизонта). Вар-день начинается с восхода, Гулика — начало части Сатурна, Манди — середина части (`SeparateMiddle`), остальные кала-велы — начало части; 8-я (нирша) часть по умолчанию не используется. Полярный случай — `PolarFallback::Unavailable` (только солнечные упаграхи + причина `NoSunriseOrSunset`). |
| Панчанга | Формулы: титхи `floor(norm(moon − sun)/12°)+1` (1..30; 1–15 Шукла, 16–30 Кришна), йога `floor(norm(sun + moon)/(13°20′))+1` (1..27), карана `floor(norm(moon − sun)/6°)+1` (1..60: 1 `Kimstughna`, 2..57 — семь подвижных `Bava…Vishti` по кругу, 58 `Shakuni`, 59 `Chatushpada`, 60 `Naga`); накшатра Луны — 27-схема. Границы `[start, end)`, `floor`, нормализация `0..360°`, допуск `1e-12`. `PanchangaOptions::vara` по умолчанию `None` (классический вар-день от восхода, а `VedicChart` его не содержит; задаётся явно). Например, при Sun 0°, Moon 12° — титхи 2 `Dwitiya` и карана 3 `Balava` (граница `[12°, 18°)`); `Bava` — на `[6°, 12°)`. |
| Сударшана | Карта: три целознаковых колеса `[Лагна, Луна, Солнце]`; дома 1..12 каждой опоры. Даша (`SudarshanaDasha`): 12 домов-дат по 1 году, цикл 12 лет (`cycles`, по умолчанию 1); антардаши/пратьянтардаши — 12 равных частей, отсчёт вперёд от знака/дома даши; `levels` 1..=3 (по умолчанию 3), `YearLength` по умолчанию `FixedDays(365.25)`, старт — `chart.moment().utc()`. `anchor`: `AllThree` (по умолчанию, все три колеса), `Lagna` или `StrongestOfThree` (упрощённое детерминированное правило: максимум грах в опорном знаке, tie-break Лагна → Луна → Солнце; движок силы грах здесь не используется). |
| Длина года в дашах | `YearLength::FixedDays(365.25)` (юлианский год) по умолчанию. Константы: `JULIAN_YEAR_DAYS = 365.25`, `TROPICAL_YEAR_DAYS = 365.2425`, `SAVANA_YEAR_DAYS = 360.0`. Переменные модели `SolarReturn { frame, mean_or_true }`, `SolarLongitude360`, `Tithi360` требуют `YearArithmetic`/`VariableYearCalendar` и функций `*_with_calendar`; без календаря — ошибка `year_length`. Границы лет — численный поиск (допуск `1e-9` суток), внутри года линейная интерполяция; подпериоды делят фактический интервал пропорционально долям лет; `year_days()` для переменной модели — средняя длина года за номинальный пролёт дерева. |
| Вимшоттари | Цикл 120 лет (Ketu 7, Venus 20, Sun 6, Moon 10, Mars 7, Rahu 18, Jupiter 16, Saturn 19, Mercury 17); старт — джанма-накшатра Луны (`MoonJanma`); уровни 1..=6, по умолчанию 3; первый период полный, включая часть до рождения (`FullPeriod`); 1 цикл. |
| Йогини | 8 йогинь, цикл 36 лет (1..8 лет); старт `(номер_накшатры + 3) mod 8`, `0 → 8`; Санката = Раху (по умолчанию) или `SankataLords::RahuFirstHalfKetuSecond` (8-летняя Санката = два последовательных 4-летних корневых периода Раху и Кету, у каждого свои антардаши по циклу йогинь от слота Санкаты; цикл — 9 корней); уровни 1..=3 (по умолчанию 3); 1 цикл; первый период полный. |
| Чара-даша | Школа K.N. Rao по умолчанию: `CountMinusOne` (собственный знак = 12), без коррекции достоинства, антардаши `KnRaoNextSignLastOwn` (12 равных частей со следующего знака, знак MD последний), повтор длительностей во втором цикле (`Repeat`), соуправители — детерминированное `BphsStrongerSign` (занятость → число планет → тип знака → больший счёт → экзальтация); уровни 1..=3; требуются знаки всех 9 грах. `CharaAntardashaScheme::Bphs51` — классический BPHS 51.5–12: 12 равных частей; старт — сильнейший из MD-раши и 7-й от неё (по занятости, при равенстве — MD-раша); направление вперёд для нечётного знака, назад для чётного; подвижный знак — все 12 подряд, фиксированный — каждый 6-й (шаг ±5), двойственный — сам знак, кендры от него, кендры 5-го и 9-го от него. |
| Гочара | Опора — натальная Луна (D-1); узлы `NodeGocharaScheme::SaturnMarsLike` (`3,6,11`; ведха `12,9,5`); прямая ведха и исключения Sun↔Saturn, Moon↔Mercury включены; випарита-ведха выключена; отсчёт ведхи от натальной Луны (`VedhaReference::NatalMoon`); доступны `GocharaReference::{Lagna, Both}`, `SunLike`, `None`. |
| Аштакаварга | Традиция Парашары/BPHS (гл. 66); 8 вкладчиков (7 планет + Лагна), Раху/Кету не участвуют. BAV считаются для 7 планет и Лагны; контрольные суммы BAV: `[48, 49, 39, 54, 56, 52, 39, 49]`. SAV — сумма BAV **семи планет** (Σ 337), BAV Лагны (Σ 49) в SAV по умолчанию не входит; явный флаг `with_lagna_bav_in_sav(true)` даёт Σ 386. Доступна традиция Варахамихиры (4 изменённые строки, те же суммы) и пользовательские таблицы с проверкой 12-битных масок и контрольных сумм. Варга-Аштакаварга (`ashtakavarga_for_varga`) подставляет знаки грах/Лагны в выбранной варге в те же таблицы (соглашение; контрольные суммы те же). |
| Шодхана и пинда | Трикона и экадхипати-шодхана включены по умолчанию (`ShodhanaOptions`, псевдоним `AshtakavargaReductionOptions`), правило нулей триконы — `TrikonaZeroRule::PreserveIfAnyZero`; шодхья-пинда (`ShodhyaPinda`) считается только по запросу `with_pinda(true)` и только для 7 планет (раши-пинда + граха-пинда, множители PVR Table 28/29). По карте занятость знаков и знаки 7 планет заполняют `shodhana_from_chart`/`ashtakavarga_with_shodhana`; узлы по умолчанию занимают знаки (`with_nodes_occupy_signs(false)` отключает). |
| Шадбала и Дрик-бала | `shadbala(&chart, &options)`: 7 грах (`SHADBALA_GRAHAS`), единицы — вирупы (`1 рупа = 60 вируп`, `VIRUPAS_PER_RUPA`), минимумы BPHS `[390, 360, 300, 420, 390, 330, 300]`. По умолчанию: окно дня 06:00–18:00 по локальному гражданскому времени момента, варша/маса-управители не заданы (0), аянамша из `chart.zodiac_offset_degrees()` или 0, саптаваргаджа `BphsSanthanam`, мулатрикона `D1Only`, Чешта по скорости/направлению (`MissingCheshtaPolicy::Zero`), точная Чешта — явно через `with_cheshta_kendra`/`with_mean_longitude_and_sighrochcha`, Дрик `Bphs27_19`, Меркурий благотворный, юддха `NorthernLatitudeWithVenus`, сожжение `CombustionPolicy::Standard`, Балади-авастха `BaladiAvasthaRule::Direct`. Все спорные переключатели — в `ShadbalaOptions`. |
| Сила грах (соуправители) | `co_lord_strength`/`co_lord_strength_with_options`: Марс/Сатурн — полная Шадбала (`total_virupas`), Кету/Раху — явная знаковая оценка `graha_strength × NODE_VIRUPAS_PER_POINT` (`60` вируп за балл; соглашение, не Шадбала узлов); сравнение в вирупах, при равенстве выбирается основной управитель (`tie_broken() == true`). `graha_strength` остаётся упрощённой оценкой из трёх факторов (достоинство в знаке, целознаковый дом, полученные граха-дришти). Полная Шадбала доступна через `shadbala`; `ArudhaOptions::with_shadbala_options` задаёт её опции для `Stronger`. |
| Деептади-авастхи | `avasthas`/`deeptadi_avastha`: 11 состояний (`Deepta…Vakra`), приоритет `AfflictionFirst` (по умолчанию: сожжение → вредитель → ретро → знак) или `DignityFirst`; дружба `Compound` (панчадха-майтри, по умолчанию) или `Natural`; мулатрикона как `Swastha` и учёт вредителя/ретро включены по умолчанию; сожжение `CombustionPolicy::{Standard, Disabled}`; отсутствие данных о ретроградности — `RetrogradeMissingPolicy::{Ignore, Error}`. `Atikhala`/`Vakra` — расширения модели. |
| Варга-дипадья (Вимшопака-бала) | `varga_dipadya`: BPHS 7.17–27, сумма весов 20; схема по умолчанию `Shodasavarga`, также `Shadvarga`/`Saptavarga`/`Dasavarga`; `FullDignity` (по умолчанию) или `RelationOnly`; дружба `Compound`/`Natural`; полосы `<5 Negligible`, `[5,10) Small`, `[10,15) Moderate`, `>=15 Full`; `is_strong` — порог 15.0 (допуск `1e-9`); ранги с делением мест; только 7 грах. «Варга-дипадья» — запрошенное имя, канонический фактор — Вимшопака-бала. |
| Йоги | `yogas`: 23 вида; KalaSarpa по умолчанию **выключена** (`include_kala_sarpa(false)`); узлы в занятости знаков по умолчанию не учитываются (`include_nodes(false)`), отмены Kemadruma включены, Budhaditya требует несожжённый Меркурий, Saraswati — достоинство Юпитера, Lakshmi — `Phaladeepika` (альтернатива `Bphs36`); связи Raja/Dhana/Viparita допускают соединение/взаимный аспект/обмен (`YogaConnectionOptions`). |
| Даша/гочара/АВ — границы | Все интервалы `[start, end)`; момент на границе принадлежит следующему периоду. Даты даш — `JulianDate<Utc>`. |

## Западный прогнозный слой `genitura::predictive` (v0.3)

Прогнозные функции работают поверх готовой `NatalChart` и `&dyn Ephemeris`
и не дублируют астрономию/дома/айанамши. Публичный API доступен в
`genitura::predictive` и реэкспортируется корнем и `prelude`.

```rust
use genitura::prelude::*;

// Транзиты на заданный момент в зодиаке натальной карты.
let transit_moment = Moment::from_local(
    CivilDateTime::parse_iso("2025-01-01T00:00:00")?,
    TimeZone::Utc,
    None,
    AmbiguityPolicy::default(),
)?;
let transit = transit_chart(&ephemeris, &chart, &transit_moment, None, &TransitOptions::new())?;
for aspect in transit.aspects() {
    println!(
        "{:?} → {:?}: {:?}, орбис {:.3}° ({:?})",
        aspect.transit_point(),
        aspect.natal_point(),
        aspect.kind(),
        aspect.orb_degrees(),
        aspect.applying(),
    );
}

// Вторичные прогрессии и солнечные дуги на возраст 30 лет.
let target = JulianDate::<Utc>::from_jd(
    chart.moment().utc().to_jd() + 30.0 * ProgressionYearLength::Tropical.days(),
)?;
let progressed = secondary_progressions(&chart, &ephemeris, target, &ProgressionOptions::new())?;
println!("возраст: {:.4} лет", progressed.age_years());
let directed = solar_arc_directions(&chart, &ephemeris, target, &SolarArcOptions::new())?;
println!("солнечная дуга: {:.3}°", directed.arc_degrees());

// Соляр, лунар и планетарный возврат.
// solar_return(…, 2025) ищет возврат около годовщины 2025 года.
let solar = solar_return(&chart, &ephemeris, 2025, &ReturnOptions::new())?;
println!("соляр: {:?}, отклонение по долготе {:.4}″", solar.kind(), solar.deviation_arcsec());
let lunar = lunar_return(&chart, &ephemeris, target, &ReturnOptions::new())?;
println!("лунар: {:?}, отклонение по долготе {:.4}″", lunar.kind(), lunar.deviation_arcsec());
// Первый возврат Марса не раньше target (первое пересечение натальной
// тропической долготы, в т. ч. ретроградное).
let mars = planetary_return(&chart, &ephemeris, Body::Mars, target, &ReturnOptions::new())?;
println!("возврат Марса: {:?}, отклонение {:.4}″", mars.kind(), mars.deviation_arcsec());
```

### Профекции, первичные дирекции и истинная Лилит

```rust
use genitura::prelude::*;

// Профекции: возраст и дома считаются по UTC-дате, знаки — Whole Sign от
// опорной точки (по умолчанию ASC; также Moon, Sun или жребий Lot).
let target = JulianDate::<Utc>::from_jd(
    chart.moment().utc().to_jd() + 30.0 * 365.24219,
)?;
let annual = annual_profection(&chart, target, &ProfectionOptions::new())?;
println!(
    "возраст {}, дом {}, знак {:?}, управитель {:?}",
    annual.age_years(),
    annual.house().get(),
    annual.sign(),
    annual.lord()
);
let monthly = monthly_profection(&chart, target, &ProfectionOptions::new())?;
println!("месяц {:?}, дом {}", monthly.month_index(), monthly.house().get());

// Дневная и часовая профекции (UTC-сутки/UTC-час, индекс от начала периода).
let daily = daily_profection(&chart, target, &ProfectionOptions::new())?;
println!("день {:?}, дом {}", daily.day_index(), daily.house().get());
let hourly = hourly_profection(&chart, target, &ProfectionOptions::new())?;
println!("час {:?}, дом {}", hourly.hour_index(), hourly.house().get());

// Опора на Луну, Солнце или жребий Фортуны.
let from_moon = ProfectionOptions::new().anchor(ProfectionAnchor::Moon);
let lunar_profection = annual_profection(&chart, target, &from_moon)?;
let from_fortune = ProfectionOptions::new().anchor(ProfectionAnchor::Lot(LotKind::Fortune));
let _ = (lunar_profection, from_fortune);

// Первичные дирекции: прямые к ASC/MC, converse и аспектные лучи.
let direction_options = PrimaryDirectionOptions::default()
    .direction_mode(DirectionMode::Both)
    .aspects(vec![DirectionAspect::Conjunction, DirectionAspect::Square])?
    .max_orb_degrees(Some(1.0))?;
let directions = primary_directions(&chart, &direction_options)?;
for direction in directions.iter().take(3) {
    println!(
        "{:?} → {:?}: {:?} {:?} луч {:.1}°, дуга {:.3}°, {:.2} лет, ключ {:?}",
        direction.promissor(),
        direction.significator(),
        direction.direction_mode(),
        direction.aspect(),
        direction.ray_degrees(),
        direction.arc_degrees(),
        direction.years(),
        direction.key()
    );
}

// Истинная Лилит в прогнозном слое: явно добавляется в PointSet.
let points = PointSet::default_chart().with(EphemerisPoint::Lilith(LilithKind::True));
let transit_options = TransitOptions::new().points(points);
let progressed_options = ProgressionOptions::new().points(points);
let return_options = ReturnOptions::new().chart_options(ChartOptions::new().points(points));
let _ = (transit_options, progressed_options, return_options);
```

- **Профекции (`profection`, `annual_profection`, `monthly_profection`,
  `daily_profection`, `hourly_profection`, `ProfectionOptions`,
  `ProfectionAnchor`, `Profection`, `ProfectionPeriod`, `ProfectionLevel`,
  `sign_lord`):** опорный знак по умолчанию — знак Асцендента натальной
  карты; `ProfectionAnchor::{Ascendant (по умолчанию), Moon, Sun,
  Lot(LotKind)}` позволяет выбрать Луну, Солнце или жребий (если точки нет в
  `Positions` — `Error::Input`, поле `profections.anchor`). Профекционные дома
  целознаковые (Whole Sign) от опоры в зодиаке карты (`опора + (house − 1) ×
  30°`), система домов карты на знак не влияет. **Годовая (`Annual`):**
  `house = (полных_лет mod 12) + 1`; возраст — по UTC-дате натального момента
  и целевой UTC-дате, полный год наступает в день годовщины в `00:00 UTC`,
  время суток игнорируется, `29.02` в невисокосный год → `28.02`.
  **Месячная (`Monthly`):** годовой дом + `month_index` (`0..=11`) от
  последней годовщины. **Дневная (`Daily`):** месячный дом + `day_index`
  (`0..=30`, число полных UTC-дней от `00:00 UTC` начала текущего месячного
  периода); период — `[00:00 UTC дня, 00:00 UTC следующего дня)`.
  **Часовая (`Hourly`):** дневной дом + `hour_index` (`0..=23`, номер полного
  UTC-часа от `00:00 UTC` дня); период — `[начало часа, начало следующего
  часа)`. Из-за разрешения `f64` юлианской даты (~40 мкс) границы UTC
  сдвигаются на **1 мс** внутрь следующего интервала, чтобы момент на границе
  не попадал ложно в предыдущий день/час. `ProfectionPeriod` — полуоткрытый
  интервал `[start_utc, end_utc)` в UTC; `lord` — основной традиционный
  управитель знака (Скорпион — Марс, Водолей — Сатурн), без соуправителей.
  Упрощение: дата рождения берётся в UTC, а не в местной гражданской зоне.
  **Serde:** старый JSON без `anchor`/`day_index`/`hour_index` читается как
  `ProfectionAnchor::Ascendant` и соответствующий уровень; `ProfectionOptions`
  по умолчанию сериализуется как `{}`, опора — как `{"anchor": "Moon"}` или
  `{"anchor": {"Lot": "Fortune"}}`; индексы, дом и период валидируются при
  десериализации.
- **Первичные дирекции (`primary_directions`, `PrimaryDirectionOptions`,
  `PrimaryDirection`, `PrimaryDirectionMethod`, `DirectionKey`,
  `DirectionMode`, `DirectionAspect`, `PTOLEMY_DEGREES_PER_YEAR`):**
  реализованы телесные и аспектные дирекции по методу пропорциональных
  полудуг Плацида (`PlacidusSemiArc`). `DirectionMode::{Direct, Converse,
  Both}` задаёт прямые (по умолчанию), converse (`дуга = (360° − прямая) mod
  360°`) или обе дирекции для каждой пары/луча. `DirectionAspect` —
  `Conjunction` (0°, по умолчанию), `Sextile` (60°), `Square` (90°), `Trine`
  (120°), `Opposition` (180°); для несимметричных аспектов используются оба
  луча `±A` по долготе сигнификатора, у оппозиции один луч `180°`. По
  умолчанию сигнификаторы — `ASC` и `MC`, промиссоры — 7 классических планет,
  максимальный возраст `100` лет, ключ `DirectionKey::Naibod` (`0.9856°/год`,
  та же константа, что в прогрессиях); альтернатива —
  `DirectionKey::Ptolemy` (`1°/год`). `max_orb_degrees(Some(max))` включает
  только дирекции с остаточной разностью по эклиптической долготе луча не
  более `max` градусов (по умолчанию `None` — без фильтра); **дата и дуга
  дирекции при этом остаются точными** (момент точного попадания в место
  луча), орбис — только фильтр. Дата события: `birth_utc + years × 365.24219`
  суток. Результат сортирован по дате UTC, затем промиссору и сигнификатору;
  поля `direction_mode()`, `aspect()`, `ray_degrees()` доступны у
  `PrimaryDirection`. `Error::Input` — для пустого списка аспектов/дубликатов,
  `max_orb` вне `[0, 180]`, циркумполярной или отсутствующей в карте точки.
- **Истинная Лилит в прогнозе:** `PointSet` с
  `EphemerisPoint::Lilith(LilithKind::True)` поддержан в `TransitOptions`,
  `ProgressionOptions` и `ChartOptions` карты возврата
  (`ReturnOptions::chart_options`); солнечные дуги сдвигают натальную
  истинную Лилит вместе со всеми позициями. Точка считается через
  `lilith_position` (оскулирующий апогей) и участвует в аспектах как
  обычная точка Лилит. По умолчанию наборы прогнозных точек Лилит не
  включают; средняя и истинная Лилит различаются.

### Синастрия и композитные карты

```rust
use genitura::prelude::*;

// Синастрия: только межкартные аспекты и оверлеи домов.
let synastry_options = SynastryOptions::new()
    .aspects(AspectOptions::all())
    .include_angles(true)
    .include_nodes(true);
let syn = synastry(&chart_a, &chart_b, &synastry_options)?;
println!(
    "межкартных аспектов {}, A в домах B {}, B в домах A {}",
    syn.aspects().len(),
    syn.a_in_b_houses().len(),
    syn.b_in_a_houses().len()
);

// Композит: середины по кратчайшей дуге для позиций и домов.
let composite = composite_chart(&chart_a, &chart_b, &CompositeOptions::new())?;
println!(
    "позиций {}, аспектов {}, домов {}",
    composite.positions().len(),
    composite.aspects().len(),
    composite.houses().boundaries().len()
);
```

- **Синастрия (`synastry`, `Synastry`, `SynastryOptions`, `SynastryAspect`,
  `HouseOverlay`):** аспекты считаются только **межкартные** (каждая точка
  `A` против каждой точки `B`; внутрикартные не включаются). Тела участвуют
  всегда; углы, узлы, Лилит, жребии и Селена — по флагам `SynastryOptions`
  (`include_angles = true` по умолчанию, остальные `false`). Флаги участия
  `AspectOptions` здесь не используются — `AspectOptions` задаёт только виды
  и орбисы (по умолчанию `major()`); включение при
  `|separation − exact| <= orb + 1e-12`, `separation ∈ [0, 180]`. Оверлеи
  домов: точки `A` в домах карты `B` (`a_in_b_houses()`) и наоборот
  (`b_in_a_houses()`). Обе карты обязаны иметь **одинаковый зодиак**, иначе
  `Error::Input` (`field = "synastry.zodiac"`). Аспекты и оверлеи
  детерминированно отсортированы; `SynastryAspect` симметричен при
  перестановке карт. Serde (`schema_version = 1`) валидирует сортировку,
  орбисы, `exact_degrees` и оверлеи.
- **Композит (`composite_chart`, `CompositeChart`, `CompositeOptions`,
  `MidpointPolicy`):** обе карты должны иметь одинаковые `Zodiac` и
  `HouseSystem`, иначе `Error::Input` (`composite.zodiac` /
  `composite.house_system`). Позиции композита — пересечение точек обеих
  карт; долгота — середина по кратчайшей дуге (`MidpointPolicy::ShortestArc`,
  единственная поддержанная политика: знаковая разность
  `d ∈ (-180, 180]`, при ровно `180°` детерминированно `a + 90°`), широта —
  среднее арифметическое. Позиции производные (`PositionOrigin::Derived`),
  без расстояния/скорости/`Motion`, дом — по композитным домам. Дома
  композита: середины по кратчайшей дуге соответствующих границ и мадхья
  обеих карт. Аспекты считаются между композитными позициями по
  `CompositeOptions::aspects()` (по умолчанию `AspectOptions::major()`) с
  правилами участия как в `NatalChart` (тела/Лилит/Селена всегда, узлы/жребии/
  углы — по флагам); отсортированы детерминированно. `CompositeChart` не
  хранит данные рождения/момент. Serde (`schema_version = 1`) проверяет
  версию, политику, порядок позиций/аспектов, производность позиций и
  соответствие домов/аспектов.

### Ключевые соглашения и дефолты прогнозного слоя

| Область | Значение по умолчанию / соглашение |
|---|---|
| Транзиты (`TransitOptions`) | Зодиак транзитной карты совпадает с зодиаком натальной; для сидерической карты тропические долготы проецируются вычитанием истинной айанамши **на транзитный момент**, для драконической — вычитанием долготы Северного лунного узла **на транзитный момент** (натальные позиции остаются в натальном зодиаке). Система позиций наследуется от натальной (`get_frame() == None`); топоцентрика без явного наблюдателя использует наблюдателя натальной карты. Набор точек — тела Солнце…Нептун (без Плутона, узлов и Лилит), мажорные аспекты с орбисами по умолчанию, граница орбиса включительна. Направление `Applying`/`Separating`/`Unknown` — по относительной скорости; для углов/жребиев без скорости и точного аспекта — `Unknown`. |
| Вторичные прогрессии (`ProgressionOptions`) | Правило «1 день = 1 год»: `jd_prog = jd_birth + (jd_target − jd_birth) / year_length_days`. Длина года по умолчанию — средний тропический год `365.24219` (`ProgressionYearLength::Tropical`), альтернатива — юлианский `365.25` (`Julian`). Позиции по умолчанию геоцентрические; точки — Солнце…Нептун (без Плутона); углы по умолчанию не считаются (`ProgressedAngles::None`). Прогрессированные долготы для сидерической/драконической карты проецируются на айанамшу/долготу Северного узла **на прогрессированный момент**. Доступны `SolarArc` (натальные ASC/MC + разность прогрессированного и натального Солнца), `Naibod` (`0.9856° × возраст`) и `DailyHouses` (углы/дома на прогрессированный момент в месте рождения; для драконического зодиака — с узлом на прогрессированный момент). |
| Солнечные дуги (`SolarArcOptions`) | Дуга — `wrap360(прогрессированное Солнце − натальное Солнце)` в зодиаке натальной карты; для драконического зодиака каждое Солнце берётся в драконическом зодиаке своего момента (у прогрессированного — узел на прогрессированный момент, у натального — на натальный). Все натальные позиции смещаются на дугу; широта сохраняется, скорость/расстояние/движение обнуляются, `origin = Derived`; аспекты считаются между дирекционными точками. |
| Соляры/лунары/планетарные возвраты (`ReturnOptions`) | Возврат ищется по видимой **геоцентрической тропической** долготе (`apparent_position` с `None`); карта возврата строится в зодиаке натальной карты и проецируется айанамшей или долготой Северного узла **момента возврата** (для драконического зодиака Северный узел в карте возврата — `0°`). Место по умолчанию — место рождения; опции карты по умолчанию — опции натальной карты с зодиаком натальной. Допуск поиска корня по времени — `0.5` с (диапазон `(0, 3600]`). `solar_return` интерпретирует `year` как григорианский год годовщины по UTC (29 февраля → 28 февраля), ищет в окне ±10 суток; `solar_return_after` — первый возврат не раньше `target` в окне 370 суток; `lunar_return` — первый возврат не раньше `target` в окне 32 суток. **`planetary_return` / `planetary_return_after`** — первый момент `t >= target`, когда видимая геоцентрическая тропическая долгота тела равна натальной (для ретроградных планет — первое пересечение в любом направлении); окна поиска: Mercury 240 сут (шаг 3), Venus 1200 (5), Mars 1700 (8), Jupiter 4400 (20), Saturn 11000 (35), Uranus 31000 (60), Neptune 61000 (90), Pluto 92000 (120). `Body::Sun` делегирует `solar_return_after`, `Body::Moon` — `lunar_return` (вид `Solar`/`Lunar`); остальные дают `ReturnKind::Planetary(body)`. Pluto требует соответствующей теории/контейнера в эфемериде. Реальными данными проверены возвраты Mars, Jupiter, Saturn; остальные тела реализованы, но не все проверены реальными данными. `deviation_arcsec()` — отклонение фактической долготы тела от натальной цели в момент возврата. |
| Профекции (`ProfectionOptions`) | `ProfectionLevel::{Annual, Monthly, Daily, Hourly}`; опора `ProfectionAnchor::{Ascendant (по умолчанию), Moon, Sun, Lot(LotKind)}`; знаки — Whole Sign от опоры в зодиаке карты; годовая `(полных лет mod 12) + 1`, месячная — годовой дом + `month_index` (`0..=11`), дневная — месячный дом + `day_index` (`0..=30` от `00:00 UTC` начала месячного периода), часовая — дневной дом + `hour_index` (`0..=23`). Возраст и периоды — по UTC-дате, границы — `00:00 UTC` (часовая — начало часа), `29.02 → 28.02` в невисокосный год; защитный сдвиг границ на 1 мс внутрь интервала; `lord = sign_lord(sign)` (основные управители). Serde old/new: отсутствующие `anchor`/`day_index`/`hour_index` читаются как ASC/`None`, `ProfectionOptions::default()` пишется как `{}`. |
| Синастрия (`SynastryOptions`) | Только межкартные аспекты; тела всегда, углы по умолчанию включены, узлы/Лилит/жребии/Селена выключены; `AspectOptions::major()` по умолчанию; оверлеи домов в обе стороны; требуется одинаковый зодиак карт; serde `schema_version = 1`. |
| Композит (`CompositeOptions`) | `MidpointPolicy::ShortestArc` (единственная политика): середины по кратчайшей дуге, при 180° — `a + 90°`; позиции — пересечение точек карт, `Derived` без движения; дома — середины границ/мадхья; аспекты `AspectOptions::major()` по умолчанию с флагами участия как в `NatalChart`; требуются одинаковые `Zodiac` и `HouseSystem`; serde `schema_version = 1`. |
| Первичные дирекции (`PrimaryDirectionOptions`) | Метод `PlacidusSemiArc`; `direction_mode` — `Direct` (по умолчанию), `Converse` или `Both`; аспектные лучи `DirectionAspect::{Conjunction, Sextile, Square, Trine, Opposition}` (по умолчанию только `Conjunction`), для несимметричных аспектов оба луча `±A` (оппозиция — `180°`); `max_orb_degrees` по умолчанию `None` (фильтр по остаточной долготе, дата/дуга всегда точные). По умолчанию ключ `Naibod` (`0.9856°/год`), сигнификаторы `ASC`/`MC`, промиссоры — 7 планет, максимальный возраст `100` лет (включительно); `Ptolemy` — `1°/год`, `PTOLEMY_DEGREES_PER_YEAR = 1.0`. Дата UTC — `birth + years × 365.24219` суток; сортировка по дате, промиссору и сигнификатору. `PrimaryDirection` хранит `direction_mode()`, `aspect()`, `ray_degrees()`. Циркумполярные/отсутствующие точки — `Error::Input`. |
| Истинная Лилит (`LilithKind::True`) | Поддержана в транзитах и прогрессиях через `points(PointSet)`, в карте соляра/лунара через `ReturnOptions::chart_options(ChartOptions::new().points(...))`, в солнечных дугах наследуется из натальной карты. Наборы по умолчанию Лилит не содержат; `Mean` и `True` — отдельные точки и различаются. |
| Приватность | Ручной `Debug` `TransitChart`, `ProgressedChart`, `DirectedChart`, `ReturnChart`, `Profection` и `PrimaryDirection` редактирует моменты/даты; `PredictivePosition` в `Debug` показывает точку и долготу/широту (результат карты может быть персональными данными). `VedicChart`/`VedicPoint` также содержат результат карты. |

## Данные и требования к каталогу

Эфемеридные данные не входят в крейты и релизный архив `genitura`.
`OctantEphemeris::open(data_dir)` (и `open_with_config`) читает
**v5**-контейнеры `.octant` (`format_version = 5`, чанковый SHA-256;
устаревшие v1..v4 отклоняются) из **одного** явно переданного локального
каталога. Для дефолтной конфигурации обязательны `vsop87e.octant`,
`elpmpp02-llr.octant`, `vsop2013.octant` и `top2013.octant`:

| Файл | Когда обязателен | Что содержит |
|---|---|---|
| `vsop87e.octant` | всегда | Солнце, Земля и планеты при `BodyTheory::Vsop87` |
| `elpmpp02-llr.octant` | по умолчанию для Луны (`BodyTheory::ElpMpp02Llr` / `MoonTheory::ElpMpp02Llr`) | геоцентрическая Луна ELP/MPP02 с калибровкой LLR |
| `vsop2013.octant` | если хотя бы одна планета выбрала `Vsop2013` (в конфигурации по умолчанию — Меркурий, Венера, Марс) | гелиоцентрические планеты VSOP2013 |
| `top2013.octant` | если хотя бы одна планета выбрала `Top2013` (в конфигурации по умолчанию — Юпитер–Плутон) | гелиоцентрические Юпитер–Плутон TOP2013 |
| `elpmpp02-de405.octant` | только при аналитической Луне `ElpMpp02De405` | геоцентрическая Луна ELP/MPP02 (DE405) |
| `elp82b.octant` | только при аналитической Луне `Elp2000` | геоцентрическая Луна ELP2000-82B |
| `vsop2010.octant` | только если хотя бы одна планета выбрала `Vsop2010` | гелиоцентрические планеты VSOP2010 |
| `top2010.octant` | только если хотя бы одна планета (Юпитер–Плутон) выбрала `Top2010` | гелиоцентрические Юпитер–Плутон TOP2010 |
| `jpl_de.octant`, `de440s.octant`, `de440.octant`, `de441.octant`, `de442s.octant`, `de442.octant` | для `JplEphemeris` (фича `jpl`) или численного `BodyTheory::Numerical` | JPL DE (SPK в контейнере `OCTNUM4`) |
| `inpop21a.octant`, `epm2021.octant`, `epm2021h.octant` | для `JplEphemeris` (фича `jpl`) или численного `BodyTheory::Numerical` | INPOP21a / EPM2021 / EPM2021H |

Требования к каталогу:

- путь должен быть локальным и **неизменяемым на время работы**: файлы
  открываются через `mmap`, проверяется SHA-256 payload (v5 — чанковый) и
  `stat`/TOCTOU; усечение файла во время работы может привести к `SIGBUS`
  (это ответственность вызывающего кода);
- символические ссылки и выход за пределы `data_dir` отклоняются
  (`DataError::Io`/`DataError::InvalidData`), `HeaderOnly` не используется;
- библиотека **не читает** `OCTANT_DATA_DIR`, `OCTANT_*_FILE`, `TZ` и другие
  переменные окружения, не ищет данные в системе и не скачивает их;
- **fetch-only данные не распространяются:** планетарные
  `vsop2010/vsop2013/top2010/top2013.octant` (IMCCE), лунные
  `elpmpp02-llr/-de405.octant` (IMCCE/SYRTE), ядра JPL DE/SPK (NAIF/JPL),
  `inpop21a.octant` (IMCCE) и `epm2021/epm2021h.octant` (ИПА РАН) **не
  коммитятся**, не входят в `.crate` и релизный архив; пользователь получает
  их самостоятельно и отвечает за соблюдение условий источников — см.
  [NOTICE](NOTICE).

В `vendor/octant` лежит неизменяемый снимок Octant v5 (коммит `d8b44ba`) с
вендорными v5-данными VSOP87/ELP2000-82B для тестов и исследования; он не
входит в публичный API и используется только адаптером `genitura-octant`.

### Получение и конвертация данных (вне репозитория)

Конвертеры отказываются писать результат внутрь git-репозитория; команды
`cargo xtask ...` выполняются из каталога `vendor/octant` (его `xtask` —
отдельный workspace):

```sh
# ELP/MPP02 (LLR и DE405): загрузка и конвертация в кэш пользователя.
vendor/octant/scripts/fetch-elpmpp02.sh --dest "$HOME/.cache/elpmpp02"
(cd vendor/octant && cargo xtask elpmpp02 convert \
    --raw "$HOME/.cache/elpmpp02" \
    --out "$HOME/.cache/elpmpp02-converted" --variant all)

# Планетарные теории VSOP2013/VSOP2010/TOP2013/TOP2010.
vendor/octant/scripts/fetch-planetary-data.sh /tmp/octant-planetary-data
(cd vendor/octant && cargo xtask planetary convert \
    --raw /tmp/octant-planetary-data --out /tmp/octant-planetary-out)

# JPL DE (SPK): точечная загрузка или объединённый helper загрузки+конвертации.
vendor/octant/scripts/fetch-jpl-ephemeris.sh --dest /tmp/jpl-kernels --de440s
(cd vendor/octant && cargo xtask spk convert \
    --raw /tmp/jpl-kernels/de440s.bsp --out /tmp/jpl-out/de440s.octant)
vendor/octant/scripts/convert-jpl-ephemeris.sh --de440s --de440 --de441

# INPOP21a и EPM2021/EPM2021H: загрузка и конвертация (локальные кэши).
vendor/octant/scripts/fetch-numerical-sources.sh --inpop21a --span 100
vendor/octant/scripts/convert-numerical-sources.sh --inpop21a --span 100
vendor/octant/scripts/fetch-numerical-sources.sh --epm2021
vendor/octant/scripts/convert-numerical-sources.sh --epm2021
```

Условия и лицензии: ELP/MPP02 — IMCCE/SYRTE, явной открытой лицензии нет,
только загрузка; планетарные IMCCE — «use subjected to conditions»,
требуется разрешение на распространение; JPL DE/SPK — условия
NASA/JPL-Caltech/NAIF; INPOP21a — Legal Notice IMCCE; EPM2021/EPM2021H —
Terms of Use ИПА РАН (научное использование с атрибуцией). Ни данные, ни
производные контейнеры не перелицензируются под `MIT OR Apache-2.0`; полные
тезисы — в [NOTICE](NOTICE) и `vendor/octant/docs/licenses.md`.

## Выбор теорий

Под фичей `octant` (по умолчанию) типы `OctantConfig`, `BodyTheory`,
`MoonTheory` и `PlanetTheory` доступны в корне, `prelude` и модуле
`genitura::octant`. `BodyTheory` — единый выбор теории для любого из десяти
тел (Солнце, Луна, планеты), включая аналитические теории Octant и численные
источники `BodyTheory::Numerical(NumericalSource)`:

| Тело | По умолчанию | Допустимые `BodyTheory` | Контейнеры |
|---|---|---|---|
| Солнце | `Vsop87` (VSOP87E) | `Vsop87`, `Numerical(_)` | `vsop87e.octant` |
| Луна | `ElpMpp02Llr` | `ElpMpp02Llr`, `ElpMpp02De405`, `Elp2000`, `Numerical(_)` | `elpmpp02-llr.octant` / `elpmpp02-de405.octant` / `elp82b.octant` |
| Меркурий, Венера, Марс | `Vsop2013` | `Vsop87`, `Vsop2010`, `Vsop2013`, `Numerical(_)` | по выбранной теории |
| Юпитер, Сатурн, Уран, Нептун | `Top2013` | `Vsop87`, `Vsop2010`, `Vsop2013`, `Top2010`, `Top2013`, `Numerical(_)` | по выбранной теории |
| Плутон | `Top2013` | `Vsop2010`, `Vsop2013`, `Top2010`, `Top2013`, `Numerical(_)` (не `Vsop87`) | по выбранной теории |

Недопустимая пара «тело — теория» (например, Луна + `Vsop2013`, Марс +
`Top2013`, Солнце + `ElpMpp02Llr`, Плутон + `Vsop87`) отклоняется
`OctantConfig::with_body_theory`/`set_body_theory` с `Error::Input`
(`field = "octant.theory"`). Методы конфигурации:
`with_body_theory`, `set_body_theory`, `body_theory`, `with_moon_theory`,
`set_moon_theory`, `moon_theory` (возвращает `Option<MoonTheory>`: `None`
для численной или отключённой Луны), `with_theory`, `set_theory`, `theory`
(аналитическая планетарная теория или `None`), `without_body`. Установка
теории для ранее исключённой планеты снова включает её.

Пример смешанного аналитического выбора:

```rust
use genitura::prelude::*;

let config = OctantConfig::default()
    .with_body_theory(Body::Moon, BodyTheory::ElpMpp02De405)?
    .with_body_theory(Body::Mercury, BodyTheory::Vsop2010)?
    .with_body_theory(Body::Mars, BodyTheory::Vsop87)?
    .with_body_theory(Body::Jupiter, BodyTheory::Top2010)?
    .with_body_theory(Body::Pluto, BodyTheory::Top2010)?;
assert_eq!(config.body_theory(Body::Moon), Some(BodyTheory::ElpMpp02De405));
assert_eq!(config.moon_theory(), Some(MoonTheory::ElpMpp02De405));
let ephemeris = OctantEphemeris::open_with_config("local-data/octant", &config)?;
```

Пример per-body численного источника (требует фичи `jpl` для реэкспорта
`NumericalSource` через `genitura::prelude`; сам вариант
`BodyTheory::Numerical` присутствует в `genitura-octant` всегда):

```rust
use genitura::prelude::*;

let config = OctantConfig::default()
    .with_body_theory(Body::Sun, BodyTheory::Numerical(NumericalSource::De440s))?
    .with_body_theory(Body::Moon, BodyTheory::Numerical(NumericalSource::De440s))?
    .with_body_theory(Body::Mars, BodyTheory::Numerical(NumericalSource::De440s))?
    .with_body_theory(Body::Mercury, BodyTheory::Vsop2013)?
    .with_body_theory(Body::Jupiter, BodyTheory::Top2013)?;
let ephemeris = OctantEphemeris::open_with_config("local-data/octant", &config)?;
```

Загружаются только контейнеры, нужные итоговой конфигурации: всегда
`vsop87e.octant`; лунный контейнер — только при аналитической Луне;
`vsop2010`/`vsop2013`/`top2010`/`top2013` — только если хотя бы одно тело
выбрало соответствующую теорию; численные источники — по одному
`JplEphemeris` на уникальное имя файла (поэтому одинаковый `De440s` для
Солнца, Луны и Марса открывается один раз). Исключённая через
`without_body` планета контейнеров не требует и движком не поддерживается.
Чтобы работать только с `vsop87e.octant` и `elp82b.octant` (без
IMCCE-контейнеров), выберите старую лунную теорию, назначьте планетам
`Vsop87` и исключите Плутон:

```rust
use genitura::prelude::*;

let config = OctantConfig::default()
    .with_moon_theory(MoonTheory::Elp2000)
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

При численной Луне (`BodyTheory::Numerical(_)` для `Body::Moon`)
`OctantEphemeris::earth_state` и `moon_geocentric_state` делегируются
выбранному численному источнику (`JplEphemeris::earth_state` /
`moon_geocentric_state`), включая его окно валидности. При аналитической
Луне `earth_state` берётся из VSOP87E, а `moon_geocentric_state` — из
выбранной лунной теории (`ElpMpp02Llr`/`ElpMpp02De405`/`Elp2000`).

Строки модели в `chart.provenance().engine().model()`:

- дефолтная конфигурация: `VSOP87E+ELP/MPP02(LLR) + VSOP2013 (Mercury..Mars) + TOP2013 (Jupiter..Pluto)`;
- любая настроенная/смешанная конфигурация (включая per-body численные
  источники): `VSOP87E+configured per-body theories`.

Лунные `MoonTheory` и планетарные `PlanetTheory` сохранены как удобные
legacy-обёртки (`From<MoonTheory>`/`From<PlanetTheory>` для `BodyTheory`);
`PlanetTheory::Top2010` допустим для Юпитера–Плутона и требует
`top2010.octant`, `PlanetTheory::Vsop2010` требует `vsop2010.octant`.

### Численный backend JPL DE / INPOP21a / EPM2021(H) (фича `jpl`)

Фича `jpl` (не по умолчанию) подключает крейт `genitura-jpl` и реэкспортирует
`JplEphemeris` (псевдоним `NumericalEphemeris`), `NumericalSource` и константы
имён файлов в корень, `prelude` и модуль `genitura::jpl`. `JplEphemeris`
реализует `Ephemeris` поверх `octant-jpl`/`octant-spk`: состояния — геометрия
ICRF/J2000, повёрнутая матрицей `R1(+ε0)·B` в среднюю эклиптику J2000, AU и
AU/сутки, TDB; световое время, аберрация, прецессия/нутация и топоцентрика
применяются дальше слоем `genitura-astro`.

```rust
use genitura::prelude::*;

// Канонический <data_dir>/jpl_de.octant.
let jpl = JplEphemeris::open("local-data/octant")?;
// Или явные источники/имена файлов:
let de440s = JplEphemeris::open_de440s("local-data/octant")?;
let inpop = JplEphemeris::open_source("local-data/octant", &NumericalSource::Inpop21a)?;
let epm = JplEphemeris::open_epm2021("local-data/octant")?;
let named = JplEphemeris::open_named("local-data/octant", "de442s.octant")?;

let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00")?;
let moment = Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default())?;
let sun = apparent_position(&de440s, &moment, None, Body::Sun)?;
let _ = (jpl, inpop, epm, named, sun);
```

Доступные конструкторы: `open` (`jpl_de.octant` через allowlist),
`open_named` (одиночное имя `.octant` без `/`, `\`, `..` и NUL),
`open_source`, `open_de440`, `open_de440s`, `open_de441`, `open_de442`,
`open_de442s`, `open_inpop21a`, `open_epm2021`, `open_epm2021h`. Константы
имён: `DEFAULT_FILE_NAME`, `DE440S_FILE_NAME`, `DE440_FILE_NAME`,
`DE441_FILE_NAME`, `DE442S_FILE_NAME`, `DE442_FILE_NAME`,
`INPOP21A_FILE_NAME`, `EPM2021_FILE_NAME`, `EPM2021H_FILE_NAME`.
`NumericalSource::{JplDe, De440, De440s, De441, De442, De442s, Inpop21a,
Epm2021, Epm2021h, Named(String)}` и `NumericalSource::file_name()`. Данные
не входят в поставку (см. раздел о данных).

Набор точек по умолчанию (`PointSet::default_chart()`) не включает Плутон,
истинную Лилит и Селену: в нём есть только средняя Лилит
(`LilithKind::Mean`). Для Плутона нужны `PointSet::all_bodies()` (или явное
добавление точки) и конфигурация, содержащая поддерживаемую теорию Плутона,
иначе сборка карты вернёт `EphemerisError::UnsupportedBody`. Селена
включается только явно через `EphemerisPoint::Selena` (её нет и в
`PointSet::all_bodies()`, так как это не тело).

### Лилит: средняя и истинная (оскулирующая)

`LilithKind::Mean` — средняя Лилит (средний апогей лунной орбиты по средним
элементам), эфемерида для неё не нужна. `LilithKind::True` — истинная Лилит,
то есть **оскулирующий апогей** мгновенной орбиты Луны по её геоцентрическому
положению и скорости (`true_lilith`, Swiss `SE_OSCU_APOG`); это не
«натуральная»/интерполированная Лилит. Доступны `genitura::true_lilith`,
`genitura::lilith_position`, `genitura::astro::*` и `prelude`.

Чтобы включить истинную Лилит в карте, добавьте её в `PointSet` явно:

```rust
let points = PointSet::default_chart()
    .with(EphemerisPoint::Lilith(LilithKind::True));
let chart = NatalChart::builder(&ephemeris, &birth)
    .points(points)
    .build()?;
assert!(chart.position(ChartPoint::Lilith(LilithKind::Mean)).is_some());
assert!(chart.position(ChartPoint::Lilith(LilithKind::True)).is_some());
```

`PointSet` хранит до 17 точек (10 тел + 4 узла + `Mean`/`True` Лилит +
Селена; маска `u32`); удалить среднюю Лилит можно через
`.without(EphemerisPoint::Lilith(LilithKind::Mean))`.

**Важно о точности:** из-за солнечных возмущений оскулирующий апогей
колеблется вокруг средней Лилит с амплитудой порядка ±30° и месячным
периодом — это свойство определения, а не ошибка. Средняя Лилит стабильнее
(совпадает с Swiss в пределах <2″ по долготе и <0.1″ по широте); истинная
чувствительна к точности лунной теории: на контрольных датах Octant
ELP2000-82B + VSOP87E (старый дефолт) против Swiss (Moshier) отклонения
достигают ~106″ по долготе и ~8.3″ по широте (публичный тест фиксирует
допуски 120″ / 15″ и 0.03°/сут по скорости). Текущий дефолт Луны — ELP/MPP02
(LLR); сверка истинной Лилит против Swiss на нём не пересчитывалась
(DE440-калибровка в [accuracy-de440.md](docs/calibration/accuracy-de440.md)
§0 относится к самой Луне).
Фактическая таблица и разделение «проверено / ограничение ELP2000» — в
[docs/calibration/v0.1.md](docs/calibration/v0.1.md).

### Селена (Белая Луна): фиктивная точка по явной конвенции

Селена (Белая Луна) — **не астрономический объект**: это символическая точка
российской астрологической традиции, у которой нет общепринятой эфемериды и
единой фазы (Swiss Ephemeris, §2.7.6, называет её «hypothetical» с
«obscure provenance» и периодом 7 лет; школы используют разные периоды и
опорные долготы). Библиотека не выдаёт её за наблюдение: долгота задаётся
явной конвенцией `SelenaConvention` — равномерным движением в тропическом
зодиаке даты:

```text
longitude(jd_tt) = longitude_at_epoch + 360° · (jd_tt − epoch_jd_tt) / period_days
```

Прецессия, нутация, световое время, аберрация и топоцентрика к Селене не
применяются; широта равна `0°`, скорость постоянна (`360 / period_days`),
движение всегда `Direct`.

- `SelenaConvention::default()` — **условная** конвенция: период 7
  юлианских лет (`2556.75` сут, ~0.140803°/сут), долгота `242.22°` на
  `2000-01-01T00:00:00 TT` (`JD 2451544.5`). Это распространённая в
  русскоязычной практике модель «Селена/Белая Луна» (П. Глоба; описание
  `seorbel.txt` Swiss Ephemeris в сторонних источниках), но не
  авторитетный стандарт — параметры можно задать самому:
  `SelenaConvention::mean_seven_year(epoch_jd_tt, longitude_deg)` или
  `SelenaConvention::uniform(epoch_jd_tt, longitude_deg, period_days)`.
  Невалидные параметры (`NaN`/бесконечности, период `<= 0`) отклоняются
  `Error::Input`.
- `genitura::selena_position(&moment, &convention) -> Result<DerivedPosition, Error>`
  (также `genitura::astro::selena_position`) — считает долготу, широту `0°`,
  скорость и `Motion::Direct`; эфемерида не нужна. Момент проверяется на
  диапазон `[1600-01-01, 2401-01-01)` TT.
- В `NatalChart` Селена включается явно: `PointSet::default_chart().with(EphemerisPoint::Selena)`.
  Конвенция задаётся в `ChartOptions::selena_convention` (по умолчанию
  `SelenaConvention::default()`) или builder-методом
  `.selena_convention(...)`. Позиция получает `ChartPoint::Selena`,
  `PositionOrigin::Derived`, проекцию Tropical/Sidereal/Draconic, дом и
  участвует в аспектах (как Лилит). Serde `ChartOptions` обратно совместим:
  отсутствующее поле `selena_convention` читается как default; при
  десериализации `NatalChart` позиция Селены сверяется с моментом и
  конвенцией.

### Сабианские градусы: индексация и загрузчик лицензируемых таблиц

Тексты Сабианских символов (оригинальный сборник М. Э. Джонса, переводы и
переиздания) защищены авторским правом и **не входят** в библиотеку, `.crate`
и релизный архив: библиотека не вшивает и не поставляет тексты ни на одном
языке. Ответственность за наличие лицензии/разрешения правообладателя на
используемые тексты и за их соответствие градусам несёт пользователь.
Реализованы только индексация, провайдер пользовательских текстов и
загрузчик/экспортёр лицензированных пользователем JSON-таблиц:

- `sabian_degree(longitude: EclipticLongitude) -> SabianDegree` —
  сквозная нумерация 360 градусов по полуоткрытым интервалам
  `[n − 1, n)`: `0°00′–0°59′` Овна = Овен 1 / индекс `1`,
  `29°00′–29°59′` Овна = Овен 30 / индекс `30`, `359°00′–359°59′` Рыб =
  Рыбы 30 / индекс `360`. Дробная часть не округляет градус вверх.
- `SabianDegree` (приватные поля, геттеры): `sign()`,
  `degree_in_sign()` (`0..=29`), `degree_number()` (`1..=30`),
  `index()` (`1..=360`), `longitude()`. Доступен в корне `genitura`,
  `prelude`, `genitura::chart` и `genitura::chart::sabian`.
- `SabianSymbolSource` — трейт `fn symbol(&self, degree: &SabianDegree) -> Option<&str>`;
  `sabian_symbol(longitude, source)` возвращает текст из вашего источника
  (таблица, файл, БД). Для сидерического/драконического зодиака передавайте
  долготу в выбранном зодиаке.
- `SabianSymbolTable`, `SabianSymbolMetadata`, `SabianError` (экспортированы в
  корень и `prelude`) — контейнер 360 текстов с метаданными происхождения и
  лицензии, JSON-загрузчик `from_json_str`/`from_json_file` и экспорт
  `to_json_string`; таблица реализует `SabianSymbolSource`.
- Константы лимитов (корень/prelude/`genitura::chart`):
  `SABIAN_SYMBOL_COUNT = 360`, `MAX_SABIAN_SYMBOL_CHARS = 2000`,
  `MAX_SABIAN_METADATA_CHARS = 4096`, `MAX_SABIAN_TABLE_BYTES = 4 * 1024 * 1024`
  (4 МиБ).

Формат JSON (`schema_version = 1`) — объект со строгим набором полей
(неизвестные поля запрещены). `symbols` — объект с ключами `"1"`…`"360"`
без ведущих нулей/знаков (все 360 индексов обязательны, пропуски и дубли
отклоняются) либо массив ровно из 360 строк (позиция `n − 1` = индекс `n`):

```json
{
  "schema_version": 1,
  "name": "Synthetic example",
  "source": "Unit-test fixture (not a real symbol collection)",
  "license": "CC0-1.0 (synthetic placeholders only)",
  "retrieved": "2026-12-22",
  "language": "en",
  "notes": "Synthetic placeholder strings only",
  "symbols": {
    "1": "Synthetic symbol 1",
    "2": "Synthetic symbol 2",
    "360": "Synthetic symbol 360"
  }
}
```

В примере показаны только три ключа из 360, чтобы не приводить 360 строк; в
рабочей таблице должны присутствовать все `"1"`…`"360"` (а сами строки
должны быть вашими лицензированными текстами, а не заглушками из примера).
`name`, `source`, `license` обязательны и непусты; `retrieved`, `language`,
`notes` опциональны, но если присутствуют — непусты; длина каждого поля
метаданных ≤ `MAX_SABIAN_METADATA_CHARS`. Текст символа не пуст и не состоит
только из пробельных символов, не содержит `\0` и имеет длину ≤
`MAX_SABIAN_SYMBOL_CHARS` символов Unicode; размер JSON/файла ≤
`MAX_SABIAN_TABLE_BYTES` байт. `to_json_string()` всегда экспортирует
канонический объект с ключами `"1"`…`"360"`. Ошибки (некорректный JSON,
неизвестная версия схемы, пропуск/дубль/неверный ключ индекса, пустой или
слишком длинный текст, превышение размера, ошибка ввода-вывода) возвращаются
типизированным `SabianError`.

```rust
use genitura::prelude::*;

// Таблица заполняется пользователем собственными лицензированными текстами.
let table = SabianSymbolTable::from_json_file("licensed-sabian-symbols.json")
    .expect("valid licensed table");
let longitude = EclipticLongitude::from_degrees(10.5).expect("longitude");
let text = sabian_symbol(longitude, &table);
println!("{}: {:?}", sabian_degree(longitude).index(), text);
let exported = table.to_json_string().expect("canonical JSON");
assert!(exported.contains("\"schema_version\":1"));
```

### Хирон не поддерживается

Хирон (`Body::Chiron`) сознательно **не поддерживается** (решение
пользователя): в API нет соответствующего варианта `Body`/`EphemerisPoint`,
в поставке нет встроенной модели/таблицы движения Хирона и нет данных
контейнеров Octant для него. Попытка добавить Хирон через `PointSet` или
`Body` невозможна на уровне типов.

## Cargo-фичи

| Фича | По умолчанию | Действие |
|---|---|---|
| `std` | да | Обязательна; без неё — `compile_error!` в каждом крейте. |
| `octant` | да | Подключает `genitura-octant` (Octant v5) и типы `OctantEphemeris`, `OctantConfig`, `BodyTheory`, `MoonTheory`, `PlanetTheory` (включая `Top2010` и `BodyTheory::Numerical`). Без неё можно работать с собственным `Ephemeris`. |
| `jpl` | нет | Подключает `genitura-jpl`: `JplEphemeris`/`NumericalEphemeris`, `NumericalSource` и константы имён контейнеров (JPL DE440/DE440s/DE441/DE442, INPOP21a, EPM2021/EPM2021H) в корне, `prelude` и `genitura::jpl`. Новых сторонних runtime-зависимостей, кроме вендорного Octant, нет; данные не входят. |
| `simd` | да | Компилирует x86_64 SIMD-ядра и runtime-dispatch (AVX2+FMA → SSE4.1 → SSE2 → scalar). |
| `force-scalar` | нет | Заставляет наши ядра выбирать scalar; SIMD-код остаётся скомпилированным. Внутренний SIMD Octant при этом не отключается. |
| `parallel` | нет | Опциональный `rayon` для `NatalChart::batch`: батчи из 64 и более рождений считаются параллельно (`par_iter`), с сохранением порядка результатов и детерминизма; ошибка любого элемента возвращает `Err` без частичного результата. Батчи меньшего размера и сборка без фичи — последовательный путь. Глобальный пул `rayon` не настраивается; `parallel` в Octant не включается. |
| `serde` | нет | Опциональная `serde` (derive) с валидирующей десериализацией для типов `genitura-core`, `genitura-time`, `genitura-chart`, `genitura-astro`, `genitura-vedic` и `genitura-predictive`; пробрасывается из фасада во все эти крейты. Ошибки и `Ephemeris`/`OctantEphemeris`/`JplEphemeris` не сериализуются (см. ниже). |

`jpl` — опциональная фича, **не включённая по умолчанию**; включается
явно (`--features jpl`). Типы `BodyTheory`, `MoonTheory`, `PlanetTheory`,
`JplEphemeris`, `NumericalEphemeris` и `NumericalSource` не реализуют serde.
(Вариант `BodyTheory::Numerical` доступен уже под фичей `octant`, но
реэкспорт имени `NumericalSource` в фасаде — под фичей `jpl`.) Дефолтная
конфигурация Octant требует v5-контейнеры `vsop87e.octant`,
`elpmpp02-llr.octant`, `vsop2013.octant`, `top2013.octant`; для `jpl`
нужен хотя бы один численный контейнер (`jpl_de.octant`, `de440s.octant`,
`inpop21a.octant`, `epm2021.octant`, …), передаваемый явным `data_dir`.

`serde` — опциональная фича, **не включённая по умолчанию**. Она добавляет
`Serialize`/`Deserialize` для:

- **core:** `Sign`, `Body`, `Node`, `LilithKind::{Mean, True}`, `ChartAngle`,
  `LotKind`, `SelenaConvention`,
  `ChartPoint` (включая `Selena`), `EphemerisPoint` (включая `Selena`),
  `Ayanamsha`, `DraconicNode`, `Zodiac`,
  `PositionFrame`,
  `Motion`, `HouseSystem`, `HouseFallback`, `HouseOptions`, `HouseNumber`,
  `AspectKind`, `Aspect`, `AspectOptions`, `ClassicalPlanet`, `TermsScheme`,
  `Decan`, `Term`, `PointSet` (канонический список до 17 точек, включая
  `LilithKind::True` и `Selena`),
  `PointPosition`, `Positions` (канонический порядок, без дубликатов),
  `ChartOptions`, `Observer`, `EclipticLongitude`, `EclipticLatitude`,
  `GeographicLatitude`, `GeographicLongitude`, `AyanamshaValue`, `Houses`,
  `Warning`, `HouseUndefinedReason`, `DeltaTSource`, `EphemerisInfo`,
  `ModelVersions`, `Provenance`, `JulianDate<S>`, `ResolutionKind`;
- **time:** `CivilDateTime` (компоненты + наносекунды), `TzId`,
  `FixedOffset`, `TimeZone`, `FoldChoice`, `GapChoice`, `AmbiguityPolicy`,
  `DeltaT`, `TimeResolution` и `Moment`;
- **chart:** `Angles`, `BirthData`, `NatalChart`, `SabianDegree`;
- **astro:** `ApparentPosition`, `DerivedPosition`, `HeliocentricFrame`,
  `HeliocentricPosition`, `SiderealTime`, `HorizontalPosition`,
  `HorizonOptions`, `HorizonEvent`, `HorizonEventKind`, `WithWarnings<T>`,
  `Epoch`;
- **vedic:** `Nakshatra`, `NakshatraLord`, `NakshatraScheme`,
  `NakshatraPosition`, `Varga`, `HoraScheme`, `TrimsamsaScheme`,
  `ShashtiamsaScheme`, `VargaOptions` (`VargaScheme`), `VargaLongitudeMode`,
  `VargaPosition`, `Graha`, `NodeAspectScheme`, `VedicAspectOptions`,
  `ArudhaMode`, `CoLordPolicy`, `ArudhaOptions`, `ArudhaPadas`, `Upagraha`,
  `Vara`, `SunriseDefinition`, `WeekdayBoundary`, `PartForGulika`,
  `VelaMoment`, `MandiScheme`, `PolarFallback`, `SolarUpagrahas`,
  `UpagrahaPosition`, `TemporalUpagrahas`, `DayWindow`, `Upagrahas`,
  `UpagrahaUnavailable`, `UpagrahaOptions`, `SudarshanaWheel`,
  `SudarshanaPoint`, `SudarshanaChart`, `Paksha`, `Tithi`, `Yoga`, `Karana`,
  `PanchangaOptions`, `Panchanga`, `SudarshanaAnchor`,
  `SudarshanaDashaOptions`, `SudarshanaPeriod`, `SudarshanaDashaChecks`,
  `SudarshanaDasha` (`schema_version: 1`), `VedicPoint`, `VedicOptions`,
  `VedicChart` (`schema_version: 1`), `YearLength`, `DashaOptions`,
  `VimshottariOptions`, `YoginiOptions`, `CharaDashaOptions`, `DashaLord`,
  `Yogini`, `DashaPeriod`, `DashaTree` (`schema_version: 1`), `DashaChecks`,
  `GocharaOptions`, `GocharaResult` (`schema_version: 1`), `GocharaEntry`,
  `VedhaCause`, `ViparitaCause`, `Ashtakavarga`, `AshtakavargaPlanet`,
  `AshtakavargaTables`, `AshtakavargaTradition`, `AshtakavargaOptions`,
  `AshtakavargaChecks` (`Ashtakavarga` с `schema_version: 1`),
  `ShodhanaOptions` (`AshtakavargaReductionOptions`), `TrikonaZeroRule`,
  `ShodhanaAshtakavarga`, `ShodhanaChecks`, `ShodhyaPinda`,
  `GrahaStrength`, `GrahaDignity`, `StrengthFactor`, `StrengthFactorKind`,
  `StrengthReason`, `CoLordStrength` и школьные перечисления/опции даш и
  гочары;
- **predictive:** `ApplyingState`, `TransitOptions`, `TransitAspect`,
  `PredictivePosition`, `TransitChart` (`schema_version: 1`),
  `ProgressionYearLength`, `ProgressedAngles`, `ProgressedAngleValues`,
  `ProgressionOptions`, `ProgressedChart` (`schema_version: 1`),
  `SolarArcOptions`, `DirectedChart` (`schema_version: 1`), `ReturnOptions`,
  `ReturnKind`, `ReturnChart` (`schema_version: 1`, вложенная `NatalChart`
  проверяется её собственной десериализацией), `ProfectionOptions`,
  `ProfectionLevel`, `ProfectionPeriod`, `Profection`,
  `PrimaryDirectionOptions`, `PrimaryDirectionMethod`, `DirectionKey`,
  `DirectionMode`, `DirectionAspect`,
  `PrimaryDirection` (`Profection`/`PrimaryDirection` с проверкой инвариантов
  и `schema_version: 1`).

Десериализация всегда идёт через валидирующие конструкторы/инварианты:
конечность и диапазоны углов/координат/ΔT, нормализация `-0.0` и долгот,
`HouseNumber` в `1..=12`, строгие границы/мадхья `Houses`, `orb >= 0` и
`separation ∈ [0, 180]` у `Aspect`, канонический порядок и отсутствие
дубликатов в `Positions`/`PointSet` (до 30 позиций, до 17 точек набора;
`LilithKind::True` и `Selena` — отдельные биты и элементы списка
`PointSet`; `Positions` вмещает все 30 возможных `ChartPoint`: 10 тел +
4 узла + 2 Лилит + Селена + 6 углов + 7 жребиев),
непустые строки `Provenance`, запрет неизвестных вариантов enum, лишних и
недостающих полей. `AspectOptions` хранит 13 орбисов (5 мажорных + 6
минорных + септиль/новиль), `VedicChart` в serde допускает до 30 точек;
`ArudhaLongitudePadas`, `IshtaKashtaPhala`, `CombustionInfo`, `BaladiAvastha`,
`ReturnKind::Planetary` и поля `DirectionMode`/`DirectionAspect`/`PrimaryDirection`
(`direction_mode`, `aspect`, `ray_degrees`) валидируются и проходят
round-trip. `HeliocentricPosition`
проверяет конечность, `distance_au > 0` и `Motion` по знаку скорости. `NatalChart` с `LilithKind::True` и/или `Selena`
сериализуется и десериализуется только при согласованном наборе точек и
наличии/отсутствии соответствующей позиции; позиция Селены дополнительно
сверяется с моментом и `selena_convention` (поле `selena_convention` в
`ChartOptions` необязательно при чтении старых JSON без него). Формат помечен
`schema_version: 1` у `Moment`, `BirthData` и `NatalChart`; `Moment`
сериализуется как `{schema_version, utc_jd, resolution}` (для LMT
дополнительно сохраняется `ut1_jd` для точного round-trip), а `NatalChart`
как `{schema_version, options, birth, ayanamsha, zodiac_offset_degrees,
angles, positions, houses, aspects, warnings, provenance}` (поле
`zodiac_offset_degrees` необязательно при чтении старых JSON без него).
При десериализации `NatalChart` проверяются согласованность зодиака и
айанамши (включая пересчёт значения), согласованность
`zodiac_offset_degrees` с айанамшой для сидерического зодиака, системы
домов/fallback и предупреждений, набор и дома позиций, аспекты
пересчитываются из позиций и опций; подменённый JSON отклоняется. Для
драконической карты `ayanamsha` должен быть `null`, `zodiac_offset_degrees`
обязателен и нормализован; без эфемериды согласованность долгот с узлом не
пересчитывается — проверяются структурные инварианты (позиции/дома/углы/
аспекты); согласованность с узлом обеспечивается при расчёте карты и
проверяется тестами.
В ведическом и прогнозном слоях десериализация также идёт через проверку
инвариантов: `NakshatraPosition` (пада `1..=4`, знак пады, управитель, доли
и смещение; для Абхиджит — только схема `WithAbhijit`, совместимый
управитель 27-схемы и интервал схемы), `Paksha`/`Tithi` (индекс `1..=30`),
`Panchanga` (пакша по титхи, карана по номеру `1..=60`, доли `[0, 1)` и
27-схема накшатры), `SudarshanaDashaOptions`/`SudarshanaPeriod`/
`SudarshanaDasha` (уровни `1..=3`, `cycles >= 1`, непрерывность покрытия,
порядок домов/знаков, согласованность опоры и `checks`),
`VargaPosition` (согласованность знака/долготы/части и схемы),
`SolarUpagrahas` (классические формулы по модулю 360°), `UpagrahaPosition` /
`TemporalUpagrahas` / `Upagrahas` (порядок упаграх, окно `DayWindow`,
полярный случай без временных упаграх), `SudarshanaChart` (колёса от опор,
дома точек, отсутствие дублей), `VedicPoint`/`VedicChart` (пересчёт накшатр,
всех 16 варг, дришти и целознаковых домов по `options` и Лагне, канонический
порядок точек), `DashaPeriod`/`DashaTree` (`start < end`, уровни, непрерывность
и покрытие детей, доли/длительности с учётом `ClipAtBirth`, `co_lord` для
Скорпиона/Водолея, согласованность `checks` и опций), `GocharaResult` (полный
пересчёт домов/ведхи/випарита-ведхи по знакам и опциям, лимиты бинду),
`Ashtakavarga` (12-битные маски, PAV→BAV→SAV, контрольные суммы `337`/`386`,
`45`, `BAV = [48,49,39,54,56,52,39,49]`, согласованность `options`/`checks`),
а в прогнозном слое — `TransitAspect` (`separation ∈ [0,180]`, `orb >= 0`,
точный угол вида), `TransitChart`/`ProgressedChart` (айанамша по зодиаку и
моменту, канонический порядок позиций, origin/полнота позиций по `frame`,
режим углов/домов), `ProgressedAngleValues` (противоположные углы `+180°`),
`DirectedChart` (дуга `[0,360)`, derived-позиции, пересчёт разделений и
сортировка аспектов), `ReturnOptions` (допуск `(0, 3600]` с) и `ReturnChart`
(отклонение `±180°` и валидированная вложенная `NatalChart`). Неизвестные
поля и варианты enum, отсутствующие обязательные поля (включая nullable —
через `RequiredOption`), `NaN`/`Infinity`, неверные размеры массивов
(12/16/8) и подменённые контрольные суммы отклоняются без паники.

`NatalChart`/`BirthData`/`Moment`/`Observer`, а также `VedicChart` и
прогнозные карты в JSON — открытые персональные данные, не логируйте их;
ручной `Debug` по-прежнему редактирует данные.

`parallel` реализован как опциональная фича, **не включённая по умолчанию**;
при первой инициализации глобального пула `rayon` может читать переменные
окружения `RAYON_NUM_THREADS`/`RAYON_RS_NUM_CPUS` (см. security S-05 в
[docs/security/review-0001.md](docs/security/review-0001.md)), но на
численный результат и порядок слотов это не влияет, а без фичи `parallel`
эти переменные не читаются.

## FFI и WASM

### C ABI (`genitura-ffi`)

Крейт `genitura-ffi` (`publish = false`, входит в workspace) даёт C ABI/JSON
обёртку для расчёта натальной карты; собирается как `cdylib`, `staticlib` и
`rlib`. Заголовок — [`crates/genitura-ffi/include/genitura.h`](crates/genitura-ffi/include/genitura.h),
подробная схема запроса/ответа и пример на C —
[`crates/genitura-ffi/README.md`](crates/genitura-ffi/README.md).

- Экспорт: `genitura_version()`, `genitura_natal_chart_json(const char *)`,
  `genitura_string_free(char *)`. Запрос и ответ — JSON со
  `schema_version = 1` (`birth` — `BirthData` serde-схема `genitura`,
  `data_dir`, необязательные `options`, `use_vsop87_for_all_planets`,
  `exclude_bodies`, `planet_theories`, `moon_theory`, `theories`,
  `numerical`); неизвестные поля отклоняются (`deny_unknown_fields`).
- **Per-body выбор (`theories`):** необязательный объект
  `Body → теория` (`"Sun"`, `"Moon"`, `"Mercury"`, …, `"Pluto"`). Значения:
  аналитические `"vsop87"`, `"vsop2010"`, `"vsop2013"`, `"top2010"`,
  `"top2013"`; лунные `"elpmpp02_llr"`, `"elpmpp02_de405"`, `"elp2000"`;
  численные `"jpl_de"`, `"de440s"`, `"de440"`, `"de441"`, `"de442s"`,
  `"de442"`, `"inpop21a"`, `"epm2021"`, `"epm2021h"` и
  `"named:<file.octant>"` (одиночное `.octant`-имя без `/`, `\`, NUL, `..`,
  окончательная проверка в `JplEphemeris::open_named`). Неизвестное
  тело/значение, неверный тип, лишние поля, несовместимая пара (например,
  Moon + `vsop2013`, Mars + `top2013`, Sun + `elpmpp02_llr`, Pluto +
  `vsop87`) и недопустимое `named:`-имя (`named:../evil`) →
  `invalid_request` со стабильным сообщением без эха введённых значений;
  валидное, но отсутствующее `named:`-имя → `data_error` (без эха путей).
  `"theories": {}` допустим. Порядок применения: `OctantConfig::default()`
  → `use_vsop87_for_all_planets` → `planet_theories` → `moon_theory` →
  `exclude_bodies` → `theories` (последний слой; тело, исключённое
  `exclude_bodies`, снова включается, если указано в `theories`). С
  top-level `numerical` непустой `theories` запрещён (`invalid_request`).
  Численные значения в `theories` (включая `named:`) работают при фиче
  `octant` даже без FFI-фичи `jpl` (адаптер `OctantEphemeris` включает
  численную поддержку), а top-level `numerical` по-прежнему требует фичу
  `jpl` (`jpl_unavailable`). Валидный непустой `theories` без фичи `octant`
  → `octant_unavailable` (после валидации JSON).
- **Octant-режим** (запрос без `numerical`): `moon_theory`
  (`"elpmpp02_llr"` по умолчанию, `"elpmpp02_de405"` или `"elp2000"`;
  неизвестное значение — `invalid_request`), `planet_theories`
  (`"vsop87"`, `"vsop2010"`, `"vsop2013"`, `"top2013"`, `"top2010"`),
  `exclude_bodies`, `use_vsop87_for_all_planets`, `theories`. Дефолтный
  запрос требует v5-файлы `vsop87e.octant`, `elpmpp02-llr.octant`,
  `vsop2013.octant`, `top2013.octant`; для vendor-данных без `local-data`
  используйте `"moon_theory": "elp2000"` (или per-body `theories`).
- **Численный режим (`numerical`):**
  `"numerical": {"source": "<source>", "file": "<name>"?}` выбирает
  `JplEphemeris` (численный `.octant`-контейнер) вместо Octant. Допустимые
  `source`: `"jpl_de"`, `"de440s"`, `"de440"`, `"de441"`, `"de442s"`,
  `"de442"`, `"inpop21a"`, `"epm2021"`, `"epm2021h"`, `"named"`.
  `file` **обязателен только** для `source: "named"` (одиночное имя
  `.octant` в `data_dir`, без путей/симлинков) и **запрещён** для остальных
  `source`; пустое/недопустимое имя, неизвестный `source` и лишнее поле —
  `invalid_request`. Поля Octant-конфигурации
  (`use_vsop87_for_all_planets`, `exclude_bodies`, `planet_theories`,
  `moon_theory`, непустой `theories`) при наличии `numerical` должны
  отсутствовать или быть пустыми/`false`/`{}`; конфликт → `invalid_request`.
  Если фича `jpl` выключена, запрос с `numerical` возвращает
  `jpl_unavailable`; если выключена `octant`, запрос без `numerical`
  возвращает `octant_unavailable`. Контейнеры проверяются по SHA-256;
  отсутствие/повреждение → `data_error` (сообщение без путей).

Примеры запросов:

```json
{
  "schema_version": 1,
  "birth": { "...": "BirthData JSON" },
  "data_dir": "/path/to/local-data/octant",
  "theories": {
    "Sun": "vsop87",
    "Moon": "elpmpp02_de405",
    "Mercury": "vsop2010",
    "Mars": "vsop87",
    "Jupiter": "top2010",
    "Saturn": "top2013",
    "Uranus": "vsop2013",
    "Neptune": "top2013",
    "Pluto": "top2010"
  }
}
```

```json
{
  "schema_version": 1,
  "birth": { "...": "BirthData JSON" },
  "data_dir": "/path/to/local-data/octant",
  "theories": {
    "Sun": "de440s",
    "Moon": "de440s",
    "Mars": "named:de440s.octant",
    "Mercury": "vsop2013",
    "Jupiter": "top2013"
  }
}
```

```json
{
  "schema_version": 1,
  "birth": { "...": "BirthData JSON" },
  "data_dir": "/path/to/local-data/octant",
  "numerical": { "source": "de440s" }
}
```

```json
{
  "schema_version": 1,
  "birth": { "...": "BirthData JSON" },
  "data_dir": "/path/to/inpop-data",
  "numerical": { "source": "inpop21a" }
}
```

```json
{
  "schema_version": 1,
  "birth": { "...": "BirthData JSON" },
  "data_dir": "/path/to/data",
  "numerical": { "source": "named", "file": "de440s.octant" }
}
```

- **Ошибки (`error.kind`):** `null_pointer`, `invalid_utf8`, `invalid_json`,
  `invalid_request`, `unsupported_schema_version`, `missing_data_dir`,
  `octant_unavailable`, `jpl_unavailable`, `data_error`, `calculation_error`,
  `serialization_error`, `panic`, `internal_error`. Успешный ответ:
  `{"schema_version": 1, "ok": true, "chart": {...}, "warnings": [...]}`;
  ошибка: `{"schema_version": 1, "ok": false, "error": {"kind": "...",
  "message": "..."}}`.
- Владение и безопасность: обе функции возвращают NUL-терминированную
  UTF-8-строку, владелец — вызывающий; освобождать ровно один раз через
  `genitura_string_free` (`NULL` — безопасный no-op). `request_json == NULL`
  даёт JSON-ошибку `null_pointer`, невалидный UTF-8 — `invalid_utf8`,
  невалидный JSON/запрос — типизированные `error.kind`; паника ловится
  `catch_unwind` и превращается в JSON-ошибку `panic` (при `panic=abort`
  процесс завершится). Глобального изменяемого состояния нет, вызовы
  независимы и потокобезопасны. `unsafe` локализован в
  `crates/genitura-ffi/src/ffi.rs` с `// SAFETY:`-комментариями; в остальных
  крейтах действует `#![forbid(unsafe_code)]`. `data_dir` должен быть
  доверенным и неизменяемым; путь не эхоится в ошибках; сеть и переменные
  окружения не читаются. Для `numerical` подходят только одиночные
  `.octant`-файлы внутри `data_dir`; большие контейнеры (DE440/DE441/
  EPM2021H) открываются заметно дольше `de440s.octant`.
- Сборка и фичи:

```sh
cargo build -p genitura-ffi
cargo test -p genitura-ffi
cargo test -p genitura-ffi --no-default-features
cargo test -p genitura-ffi --no-default-features --features jpl
cargo test -p genitura-ffi --no-default-features --features octant
```

  `default = ["octant", "jpl"]`: фича `octant` включает адаптер
  `OctantEphemeris` (и численную поддержку per-body через `theories`), фича
  `jpl` — отдельный численный backend `JplEphemeris` (top-level
  `numerical`). Запрос без `numerical` считается по контейнерам Octant, с
  `numerical` — по численному контейнеру. С `--no-default-features` (оба
  адаптера выключены) `genitura_version()` и валидация JSON работают, запрос
  с `numerical` без конфликтов возвращает `jpl_unavailable`, без
  `numerical` — `octant_unavailable` после проверки `data_dir`; конфликт
  `numerical` с Octant-полями (включая непустой `theories`) — всегда
  `invalid_request`. Тесты с реальными контейнерами аккуратно пропускаются,
  если нужных файлов нет (CI без `local-data` проходит).

### WASM (`wasm32-unknown-unknown`)

Фасад `genitura` собирается под `wasm32-unknown-unknown` **без встроенного
адаптера Octant**: `octant` ориентирован на файловую систему/mmap и в
браузерном WASM не поддерживается. В WASM используйте собственную реализацию
трейта `Ephemeris` и передавайте её в функции `genitura`:

```sh
cargo check -p genitura --target wasm32-unknown-unknown \
  --no-default-features --features std
cargo check -p genitura --target wasm32-unknown-unknown \
  --no-default-features --features std,serde
```

`std` обязателен (`no_std` не поддерживается); `serde` опционален.
C FFI-обёртка `genitura-ffi` предназначена только для нативных платформ, не
для WASM/браузера, и не публикуется в crates.io.

### CI и матрица фич

`.github/workflows/ci.yml` содержит jobs: `fmt`, `clippy` (workspace и
`genitura --features serde,parallel,jpl`), `test` (матрица `default`, `serde`,
`parallel`, `no-default`, `force-scalar`, `jpl` — проверка
`genitura --features jpl` и `--no-default-features --features std,jpl`, тесты
`genitura-jpl`, `extensions_v7`, `extensions_v8`, `extensions_v9` и
`properties` с `jpl` / `serde,jpl`), `ffi` (тесты default,
`--no-default-features`, `--no-default-features --features octant` и
`--no-default-features --features jpl`, сборка библиотек), `wasm` (две проверки
`wasm32-unknown-unknown`: `std` и `std,serde`), `msrv` (`1.85.0`) и `docs`
(`RUSTDOCFLAGS="-D warnings"`). Локальный аналог —
`scripts/check-feature-matrix.sh` (включает FFI, `jpl` и WASM-проверки; если
target `wasm32-unknown-unknown` или тулчейн `1.85.0` не установлены,
соответствующий шаг пропускается с сообщением).

## Фаззинг (`cargo-fuzz`)

В каталоге `fuzz/` находится отдельный Cargo-workspace (`fuzz/Cargo.toml`,
не входит в корневой workspace) с **восемью** fuzz-целями `cargo-fuzz`:
`civil_datetime`, `tzid`, `serde_birth_data`, `serde_types`,
`serde_natal_chart`, `serde_vedic`, `serde_advanced`, `ffi_json`. Seed-корпус
`fuzz/corpus/` содержит **126** файлов (по целям: 6 + 12 + 2 + 17 + 3 + 10 +
22 + 54); `fuzz/README.md` описывает цели, инварианты и ограничения
длины/глубины входа.

- `ffi_json` — новая цель для C ABI/JSON-контракта `genitura-ffi`
  (`genitura_natal_chart_json` не паникует и не возвращает `NULL`; ответ —
  валидный JSON с `schema_version: 1` и `ok`; каждый указатель освобождается
  через `genitura_string_free`, LeakSanitizer не должен находить утечек).
  Покрываются валидация запроса и поля `moon_theory`, `planet_theories`,
  `numerical` (`source`/`file`, конфликты с Octant-настройками). Seed-корпус
  `fuzz/corpus/ffi_json/` — 54 JSON-запроса (валидные схемы с
  несуществующим `data_dir`, все `source`, конфликты, невалидные имена,
  null/пустые/огромные поля, вложенность, невалидный UTF-8/JSON).
- `fuzz`-крейт подключает `genitura` с `default-features = false`,
  фичами `std,serde`; для цели `ffi_json` также `genitura-ffi` с фичами по
  умолчанию (`octant`, `jpl`). Зависимости фаззинга (`libfuzzer-sys` и др.) —
  dev-only вне поставки библиотеки.
- `scripts/fuzz-smoke.sh` собирает цели и прогоняет каждую на копии корпуса
  (`RUNS=1000` по умолчанию) с включённым **LeakSanitizer**
  (`ASAN_OPTIONS=detect_leaks=1` и `-detect_leaks=1`); исходный
  `fuzz/corpus/` не изменяется.
- Найденная утечка памяти при десериализации `Provenance` исправлена в
  `3464d1a`: `EphemerisInfo`/`ModelVersions` хранят owned-строки (`String`),
  `Box::leak`/`leak_static_str` удалён; минимальный репро
  `fuzz/regressions/serde_types_provenance_leak` оставлен регрессионным
  входом и проходит под LeakSanitizer.

## Точность, диапазон и ограничения

- **Гарантированный диапазон:** моменты TT в
  `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)`. Вне диапазона —
  типизированная ошибка (`RangeError::OutsideGuaranteedRange` /
  `TimeError::DeltaTUnavailable`), экстраполяции нет. Это ограничение
  распространяется и на даши/гочару/прогнозные методы.
- **ΔT:** историческая таблица S15.2020 (Morrison et al. 2021) для
  1600–2019; наблюдённые IERS EOP 20 C04 (DUT1 = UT1 − UTC) с 1972-01-01 по
  **2026-11-16** (неопределённость 0.02 с); после последней точки —
  прогноз SMH 2016 (кубическая модель) с предупреждением `EstimatedDeltaT`
  и растущей оценкой неопределённости (2 с в 2030, 10 с в 2100, 50 с в
  2400). Прогноз — сценарная величина, а не наблюдение; ошибка ΔT в 1 с
  сдвигает звёздное время и углы/дома примерно на 15″.
- **Теории и точность положений:** целевой класс — единицы угловых секунд.
  Для Солнца и планет по умолчанию используются VSOP87E (Солнце/Земля),
  VSOP2013 (Меркурий–Марс) и TOP2013 (Юпитер–Плутон); Луна по умолчанию —
  **ELP/MPP02 (LLR)** (`elpmpp02-llr.octant`, `MoonTheory::ElpMpp02Llr` /
  `BodyTheory::ElpMpp02Llr`); ELP2000-82B доступна опционально
  (`MoonTheory::Elp2000`). Через `BodyTheory` любое из 10 тел можно
  переключить на другую допустимую аналитическую теорию или численный
  источник (DE/INPOP/EPM/`named`), включая смешанный per-body выбор; см.
  раздел «Выбор теорий». Актуальная
  калибровка нового дефолта против `JplEphemeris`/DE440
  ([accuracy-de440.md](docs/calibration/accuracy-de440.md) §0, 20 дат
  1600–2400, D7 без гравитационного отклонения): по Луне ELP/MPP02 (LLR)
  даёт max **0.181″** по Δλ на всей сетке (1900–2026 — **0.019″**,
  1950–2026 — **0.010″**), max |Δβ| 0.021″; топоцентрическая Луна — max
  **0.182″** (1900–2026 — **0.020″**). Прежние численные сверки по Луне
  (в `v0.1.md`, `accuracy-v2.md` и историческом §3 `accuracy-de440.md`)
  сняты на **ELP2000-82B** и сохранены как исторические: её max 14.924″
  на 1600–2400 (0.746″ в 1900–2026) — ограничение старой теории, а не
  текущего дефолта. Исторически (ELP2000-82B): истинный узел Луны
  (оскулирующий) на контрольной эпохе 2000-01-01 расходится с Swiss
  примерно на 4″; средний узел — около 0.03″; средняя Лилит — около 0.7″.
  Истинная (оскулирующая) Лилит чувствительнее к лунной теории: на
  контрольных датах 1900–2100 Octant ELP2000-82B + VSOP87E расходится с
  Swiss (Moshier) до ~106″ по долготе и ~8.3″ по широте (допуски теста
  120″/15″/0.03°/сут); при подстановке состояний Луны Swiss определение
  совпадает в пределах 0.124″/0.009″ (проверено в
  `genitura-astro::tests_m3b`). Это **ограничение ELP2000-82B**, а не
  подгонка под Swiss; средняя Лилит остаётся более стабильной (<2″/<0.1″).
  Подробности и фактические числа — в
  [отчёте о калибровке v0.1](docs/calibration/v0.1.md),
  [отчёте DE440](docs/calibration/accuracy-de440.md) и
  [отчёте v0.2–v0.3](docs/calibration/v0.2-v0.3.md); примечание о смене
  дефолта Луны — в `docs/calibration/v0.2-v0.3.md` §12.
- **Калибровка против JPL DE440 (обновлено 2026-12-22 после Octant v5):**
  основной отчёт — [docs/calibration/accuracy-de440.md](docs/calibration/accuracy-de440.md):
  §0 — новый дефолт ELP/MPP02 (LLR) + VSOP87E/VSOP2013/TOP2013 против
  `JplEphemeris::open_de440` (контейнер v5 `de440.octant`), 20 дат
  1600–2400 (все `YYYY-01-01 12:00 UTC`), тот же конвейер
  `apparent_position` (D7 без гравитационного отклонения), поэтому
  фрейм/время/нутация у обоих движков общие. Фактические максимумы `|Δλ|`
  на всей сетке: Солнце **0.254″**, Луна **0.181″**, Меркурий **0.203″**,
  Венера **0.643″**, Марс **0.229″**, Юпитер **0.063″**, Сатурн **0.053″**,
  Уран **2.800″** (дрейф TOP2013), Нептун **0.499″**, Плутон **42.368″**
  (TOP2013); современный срез 1900–2026: Луна **0.019″**, Уран **0.449″**,
  Плутон **3.552″**, остальные ≤0.144″; 1950–2026: Луна **0.010″**, Плутон
  **0.784″**. Топоцентрическая Луна: **0.182″** на всей сетке, **0.020″**
  в 1900–2026. Прежний исторический прогон 2026-12-19 (Skyfield 1.55 +
  `de440.bsp`) сохранён в §1–§7 отчёта: в нём Луна **14.924″** на
  1600–2400 (1900–2026 — **0.746″**, 1950–2026 — **0.304″**), топо-Луна
  **14.972″** (**0.750″**) — это **ELP2000-82B**, не текущий дефолт;
  планетарные числа изменились лишь на сотые доли из-за другой сетки/
  реализации оракула (Юпитер 0.057″ → 0.063″, Плутон 46.952″ → 42.368″
  из-за отсутствия даты 1734-03-21 в новой сетке). Вспомогательно для
  исторического прогона: `|ΔGAST|` **0.00837″**, `|Δε_true|` **0.00392″**,
  `|ΔASC|` **0.0184″**, `|ΔMC|` **0.0086″** (модели фрейма не менялись;
  дома с DE440 напрямую не сравниваются). **Оговорки:** DE440 без
  гравитационного отклонения — у Юпитера в 1700 эффект до **~0.54″**; в
  DE440 нет сегментов центров Марса…Плутона (использованы барицентры
  систем, остаток спутников ~0.01–0.05″); сетка — 20 дат; формальная
  таблица допусков **не утверждена**, пороги тестов на полной сетке не
  обновлялись; между реализациями оракула (`JplEphemeris` vs Skyfield) на
  отдельных датах возможны различия до ~0.2″ (например, Юпитер на
  2000-01-01), поэтому числа из разных оракулов нельзя смешивать без
  запаса. Подробности, разбивка по эпохам, топоцентрика и рекомендации —
  [docs/calibration/accuracy-de440.md](docs/calibration/accuracy-de440.md).
- **Исторический отчёт v2 (Swiss 2.10.03 Moshier `FLG_MOSEPH`, не DE440):**
  сравнение на 19 датах 1600–2400 дало максимумы по долготе: Солнце 0.24″,
  Меркурий 0.21″, Венера 0.63″, Марс 0.32″, Юпитер 1.20″, Сатурн 0.42″,
  Уран 0.71″, Нептун 5.52″, Плутон 54.31″, Луна 14.74″ (в 1900–2026 —
  0.78″); топо-Луна 15.58″; средний узел 0.65″, истинный узел 22.82″,
  средняя Лилит 3.02″, истинная Лилит 111.44″; айанамши ≤0.0181″; GAST
  против ERFA ≤0.0083″; формулы домов при одинаковых ARMC/ε ≤0.0005″ по
  куспидам; возвраты до 1.70 с. Расхождение Swiss `sidtime` с ERFA до
  8.63″ — ограничение оракула. Moshier — приближённая теория, поэтому
  большие остатки Плутона/Луны/истинной Лилит там считались ограничением
  оракула/модели; **основным отчётом о точности с 2026-12-19 является
  DE440** ([accuracy-de440.md](docs/calibration/accuracy-de440.md)), а v2
  сохранён как исторический
  ([docs/calibration/accuracy-v2.md](docs/calibration/accuracy-v2.md)).
- **Модели:** нутация — IAU 2000B (77 членов, а не 2000A); уравнение
  равноденствий — приближение `Δψ · cos ε_true` без комплементарных членов
  (остаток порядка 0.002–0.003″ относительно SOFA/ERFA); гравитационное
  отклонение света не моделируется; движение полюсов не моделируется;
  высота наблюдателя трактуется как эллипсоидальная WGS84 (геоид не
  моделируется); топоцентрика использует вращение на GAST и WGS84.
- **Точность в `BodyInfo.accuracy`:** адаптер возвращает
  `Accuracy::Unspecified`; калибровочный реестр допусков ещё не утверждён.
- **Численная стабильность:** SIMD и scalar не гарантируют бит-в-бит
  совпадение на всех платформах; паритет контролируется тестами с явными
  допусками, скалярный путь — эталон.

### Ограничения ведического слоя (v0.2–v0.3)

- **Явные ошибки `Error::Input` (не «не реализовано», а требуется контекст):**
  - переменные `YearLength::SolarReturn { .. }`,
    `YearLength::SolarLongitude360`, `YearLength::Tithi360` в старых
    функциях даш без календаря — поле `year_length` (нужен
    `YearArithmetic`/`VariableYearCalendar` и функции `*_with_calendar`;
    несовпадение модели/якоря календаря — `dasha.year_calendar`);
  - `CoLordPolicy::Stronger` и `ArudhaMode::ExactLongitude` в чистой
    `arudha_padas_from_graha_signs` — поля `arudha.co_lord_policy` /
    `arudha.mode` (нужны `VedicChart`/`arudha_padas`/`arudha_longitude_padas`).
- **Арудхи:** знаковый алгоритм D-1 (`ArudhaMode::Sign`) и точнодолготный
  (`ArudhaMode::ExactLongitude`, `ArudhaLongitudePadas`) реализованы;
  граха-арудхи и арудхи варг не реализованы; `apply_exception(false)` —
  исследовательский режим.
  `CoLordPolicy::Stronger` в `arudha_padas` сравнивает Марс/Сатурн по
  полной Шадбале (`total_virupas`), а Кету/Раху — по явной знаковой оценке
  `graha_strength × NODE_VIRUPAS_PER_POINT` (`60` вируп за балл; соглашение
  реализации); при равенстве вируп выбирается основной управитель. Опции
  Шадбалы задаются `ArudhaOptions::with_shadbala_options` (по умолчанию
  `ShadbalaOptions::default()`); `arudha_padas_from_graha_signs` для
  `Stronger` по-прежнему возвращает ошибку `arudha.co_lord_policy`.
- **Накшатры:** 27-схема и явная 28-схема `NakshatraScheme::WithAbhijit`
  реализованы; Абхиджит не имеет управителя Вимшоттари и регулярных пад
  (дуга делится на 4 равные части, `pada_sign` — D9-знак фактической
  долготы), даши всегда используют 27-схему. Другие 28-накшатровые схемы
  (Ашттоттари, Шаштихаяни и т. п.) не реализованы.
- **Варги:** реализован стандарт Парашары + перечисленные опции D2/D60;
  альтернативные школьные схемы D3/D9/D10/D30 и др. не реализованы;
  `VargaLongitudeMode` имеет только `ProportionalForward` (линейно вперёд
  внутри части; `D30DegreeMap`/reverse-even для D30 не реализованы).
- **Дришти, сила, Шадбала и Дрик-бала:** в обычных картах — только полные
  знаковые граха-/раши-аспекты BPHS 26.4; частичные (градусные) аспекты
  BPHS 26.3 используются в отдельной Дрик-бале (`shadbala`), а не в
  `VedicChart`. Полная Шадбала (шесть сил) и Дрик-бала реализованы
  (`shadbala`, `Shadbala`, `ShadbalaOptions`), включая стхану по градусам/
  семи варгам, диг/кала/чешта/найсаргику/дрик-балу, юддху, Ишта-/Каштха-пхалу
  (`IshtaKashtaPhala`), сожжение (`CombustionInfo`, стандартные орбисы),
  Балади-авастху (`BaladiAvastha`) и точную Чешту через
  `with_mean_longitude_and_sighrochcha`/`with_cheshta_kendra`. Остающиеся
  ограничения Шадбалы: другие школы авастх, кроме Балади-авастхи и
  Деептади-авастх (`avasthas`/`deeptadi_avastha`), не реализованы; нет выбора
  школ орбисов сожжения (только `CombustionPolicy::{Standard, Disabled}`); без явной
  средней долготы/сигхроччи (или кендры) Чешта для Марса–Сатурна заменена
  явно упрощённой шкалой движения; Раху/Кету в Шадбалу не входят.
  Варга-Аштакаварга реализована (`ashtakavarga_for_varga`, D9/любая варга
  по тем же таблицам — соглашение), отдельных классических таблиц для варг
  нет. Варга-дипадья (`varga_dipadya`) реализована как Вимшопака-бала
  (BPHS 7.17–27), а не отдельная классическая «варга-дипадья»; узлы в неё
  не входят. Йоги (`yogas`) реализованы для 23 видов: не реализованы
  32 Набхаса-йоги, все 66/30 иных йог обмена, Neecha-Bhanga, йоги с
  дробными варгами/точными орбисами и др. (см. раздел выше); спорная
  KalaSarpa выключена по умолчанию. Специальные лагны (Хора, Гатака,
  Бхава и т. п.) не реализованы.
  `CoLordPolicy::Stronger` использует
  полную Шадбалу для Марса/Сатурна и явную вирупа-оценку узла
  (`NODE_VIRUPAS_PER_POINT`; соглашение, не классическая Шадбала). Упрощённый
  движок силы грах (`graha_strength`, `co_lord_strength` с сохранёнными
  разложениями `GrahaStrength`/`CoLordStrength`) остаётся публичным для
  обратной совместимости; в нём нет сожжения.
  Раху/Кету в обычных аспектах — схема по умолчанию `SeventhOnly`
  (соглашение, не буква BPHS 26).
- **Панчанга:** реализованы базовые титхи/пакша/накшатра/йога/карана и
  опциональный вар-день; `PanchangaOptions::vara` по умолчанию `None`
  (гражданская дата не подменяет классический вар-день от восхода). Карана
  следует классическому порядку: 1 `Kimstughna`, 2..57 — семь подвижных,
  58 `Shakuni`, 59 `Chatushpada`, 60 `Naga` (на точной границе 12° —
  `Balava`, а не `Bava`). Мурти, Тара-бала, Сарватобхадра, аргалы не
  реализованы.
- **Упаграхи:** временные упаграхи не определены в полярных широтах
  (возвращается `NoSunriseOrSunset`, только солнечные); неклассический
  `PolarFallback::EqualDayNight` включается только явно. `MandiScheme::FixedGhati`
  — вторичная традиция, не сверенная с первоисточником; `SunriseDefinition::FixedSixEighteenLmt`
  — неклассическая опция JHora (`06:00`/`18:00` LMT), включается только явно.
  Численные эталоны упаграх сверяются с формулами/таблицами соглашений,
  внешний оракул (JHora и т. п.) не использовался.
- **Сударшана:** реализованы карта трёх колёс и Сударшана-даша (12 домов-дат
  по 1 году, цикл 12 лет, уровни до пратьянтардаши, опоры `AllThree` /
  `Lagna` / `StrongestOfThree`). `StrongestOfThree` упрощён — выбор по числу
  грах в опорном знаке с tie-break `Lagna → Moon → Sun` (движок силы грах для
  co-lord здесь не используется); переменные `YearLength` поддержаны через
  `sudarshana_dasha_with_calendar`/`sudarshana_dasha_from_signs_with_calendar`
  (без календаря — ошибка `year_length`). Интерпретации (Тяджака-год/месяц и
  т. п.) не входят в расчёт дерева дат.
- **Даши:** контрольные точки сверены с ручными расчётами/таблицами
  `docs/conventions/vedic.md`, а не с внешним оракулом. Санката в Йогини-даше
  поддерживает раздельный вариант `SankataLords::RahuFirstHalfKetuSecond`
  (8 лет = Раху 4 + Кету 4, у каждой половины свои антардаши; цикл из
  9 корней). `CharaAntardashaScheme::Bphs51` реализует полный порядок
  BPHS 51.5–12 (12 равных частей; старт — сильнейший из MD/7-й по занятости,
  направление по чётности; подвижные — все 12 подряд, фиксированные — шаг
  ±5, двойственные — кендры по правилу). Для Чара-даши требуются все 9 грах;
  `CoLordReason` сохраняет причину выбора соуправителя. Переменная длина года
  поддержана функциями `*_with_calendar`; в `SolarReturn` модели
  `SolarYearFrame::{Sidereal, Tropical}` при постоянной айанамше дают
  одинаковые границы (ограничение текущей модели карты), а `Tithi360` и
  солнечные модели используют численный поиск границ с кэшированием.
- **Аштакаварга:** реализованы BAV/PAV/SAV (и BAV Лагны), варга-Аштакаварга
  (`ashtakavarga_for_varga` по тем же таблицам), а также
  шодхана (трикона/экадхипати) и шодхья-пинда для 7 планет (раши-пинда +
  граха-пинда); пинда для Лагны не определяется. Отдельных классических
  таблиц для варга-Аштакаварги и классификации порогов BAV/SAV нет
  (возвращаются сырые и редуцированные бинду). Традиция Варахамихиры
  отличается 4 строками при тех же суммах; пользовательские таблицы
  валидируются по 12 битам и контрольным суммам. Спорный вопрос учёта узлов в
  занятости знаков регулируется `ShodhanaOptions::with_nodes_occupy_signs`
  (по умолчанию учитываются).
- **Гочара:** только знаковая модель (без орбисов); бинду подставляются
  только через `gochara_with_ashtakavarga`; модификаторы силы/достоинства/
  ретроградности не применяются.

### Ограничения западного прогнозного слоя (v0.3)

- Реализованы транзиты, вторичные прогрессии, солнечные дуги, соляры,
  лунары и планетарные возвраты Sun…Pluto, профекции всех четырёх уровней
  (`Annual`/`Monthly`/`Daily`/`Hourly`) с опорой `ProfectionAnchor`,
  прямые/converse/обе первичные дирекции (`DirectionMode`), аспектные лучи
  (`DirectionAspect`) и орбис-фильтр `max_orb_degrees`, синастрия и
  композитные карты. Нет интерпретаций (библиотека возвращает факторы, а не
  предсказания) и более экзотических гармоник сверх 20 реализованных видов
  аспектов.
  Планетарные возвраты реальными данными проверены для Mars, Jupiter,
  Saturn; остальные тела (Mercury, Venus, Uranus, Neptune, Pluto)
  реализованы, но не все проверены реальными данными; Pluto требует
  соответствующей теории/контейнера в эфемериде. Возврат — первое
  пересечение натальной долготы не раньше `target` в любом направлении, в
  петле возможны несколько последовательных пересечений; окна поиска
  ограничены (см. таблицу выше).
- Прогнозные карты поддерживают только `PositionFrame::ApparentGeocentric` и
  `PositionFrame::ApparentTopocentric`; иные фреймы дают явную ошибку.
  Транзитные/прогрессированные точки по умолчанию — тела Солнце…Нептун;
  Плутон, узлы, средняя и истинная Лилит (`LilithKind::{Mean, True}`) и
  Селена включаются явным `PointSet`; Селена в прогнозных картах использует
  конвенцию `selena_convention` натальной карты. В карте соляра/лунара
  истинная Лилит включается через `ReturnOptions::chart_options` с
  `PointSet`, содержащим `EphemerisPoint::Lilith(LilithKind::True)`.
- Профекции считаются строго по UTC-датам (не по локальной гражданской дате
  рождения) и по целознаковым домам от выбранной опоры (`ProfectionAnchor`;
  по умолчанию ASC); `lord` — основной традиционный управитель знака (без
  соуправителей). Опоры — только Асцендент, Луна, Солнце или один из семи
  герметических жребиев; произвольные точки/домовые опоры не поддерживаются.
  Дневная/часовая профекции используют защитный сдвиг границ на 1 мс из-за
  `f64`-разрешения юлианской даты. Синастрия и композит работают только с
  одинаковым зодиаком (композит — ещё и с одинаковой системой домов);
  произвольные политики середины кроме `ShortestArc` не реализованы.
- Вторичные прогрессии — только классическое «1 день = 1 год» с тропическим
  (по умолчанию) или юлианским годом; произвольные `YearLength` из даш не
  используются. Для `DailyHouses` требуются дома натальной карты.
- Соляр/лунар ищется по видимой геоцентрической тропической долготе;
  сидерическая или драконическая долгота в карте возврата отличается от
  натальной на прецессию/смену узла за прошедшее время — это ожидаемо.
  `solar_return` использует
  `year` как год годовщины по UTC (для рождения около полуночи 1 января
  возврат может попасть в соседний григорианский год); для поиска по
  точному моменту используйте `solar_return_after`.
- `ApplyingState::Unknown` возвращается для точек без скорости (углы,
  жребии), при точном аспекте или нулевой относительной скорости.

### Общие ограничения

- **Не поддерживаются:** Хирон (решение пользователя; нет `Body::Chiron`,
  модели/таблицы и данных; SPK-ядра с Хироном/астероидами пока не обёрнуты в
  `Body`); Плутон — только при наличии соответствующего
  контейнера и явной конфигурации/наборе точек; более экзотические гармоники
  сверх 20 реализованных видов аспектов; произвольные арабские жребии сверх
  семи герметических; интерпретации, UI/CLI/сервер; юлианский календарь на
  входе (входные даты — только пролептический григорианский); `no_std`;
  другие школы авастх, кроме Балади и Деептади; отдельные классические
  таблицы для варга-Аштакаварги; школы орбисов сожжения; полный набор йог
  сверх 23 реализованных (32 Набхаса, все 66 обменов, Neecha-Bhanga и др.);
  произвольные опоры профекций кроме ASC/Луны/Солнца/жребия; встроенные
  тексты Сабианских символов (есть только загрузчик `SabianSymbolTable` для
  ваших лицензированных текстов); `genitura-ffi` на WASM/в браузере и
  публикация крейтов в crates.io (все крейты имеют `publish = false`).
- **Гелиоцентрические положения ограничены геометрией:** это разность
  барицентрических состояний тела и Солнца (`Ephemeris::state`) без
  светового времени, аберрации и топоцентрики; для `TrueEclipticOfDate`
  применяется та же матрица прецессии–нутации, что и в геоцентрическом
  конвейере, но без релятивистских поправок направления. `Motion` —
  знак производной гелиоцентрической долготы, а не геоцентрическая
  ретроградность; для Солнца положение не определено
  (`EphemerisError::UnsupportedBody`); диапазон дат — общий
  `[1600-01-01, 2401-01-01)` TT.
- **Селена — не астрономический объект:** её долгота условна и зависит от
  выбранной конвенции (`SelenaConvention`); default — 7 юлианских лет и
  `242.22°` на `2000-01-01T00:00:00 TT` — не является наблюдением и не
  претендует на «единственно верную» фазу. Численная сверка с внешним
  оракулом не имеет смысла; проверяются формула, инварианты, проекция и
  serde.
- **Сабианские символы:** библиотека **не поставляет и не вшивает тексты**
  (авторское право); доступны индексация `sabian_degree`, трейт
  `SabianSymbolSource`, а также загрузчик/экспортёр `SabianSymbolTable` для
  пользовательских лицензированных JSON-таблиц (`from_json_str`,
  `from_json_file`, `to_json_string`; лимиты 360 записей, 2000 символов на
  текст, 4 МиБ на файл). Ответственность за лицензию, происхождение и
  соответствие текстов градусам — на пользователе; библиотека не проверяет
  правомерность текстов.
- **Ограничение истинной Лилит:** оскулирующий апогей Луны по определению
  колеблется вокруг средней (амплитуда ±30°); приведённая численная оценка
  на Octant ELP2000-82B (расхождение с Swiss до ~106″ по долготе и ~8.3″ по
  широте на пяти контрольных датах 1900–2100) относится к старому дефолту
  ELP2000-82B и для нового дефолта ELP/MPP02 (LLR) не пересчитывалась;
  средняя Лилит стабильнее (<2″/<0.1″). См.
  [docs/calibration/v0.1.md](docs/calibration/v0.1.md) и
  [docs/calibration/v0.2-v0.3.md](docs/calibration/v0.2-v0.3.md) §12.
- **Данные fetch-only не входят в поставку:** VSOP2010/VSOP2013/TOP2010/TOP2013
  (IMCCE), ELP/MPP02 (IMCCE/SYRTE), ядра JPL DE/NAIF SPK, INPOP21a и
  EPM2021/EPM2021H не входят в репозиторий/крейты/архив; их загрузка,
  конвертация и соблюдение условий — ответственность пользователя. Дефолтный
  `OctantEphemeris::open` требует v5-контейнеры `vsop87e.octant`,
  `elpmpp02-llr.octant`, `vsop2013.octant`, `top2013.octant`; для фичи `jpl`
  нужен явный каталог с численным контейнером.
- **Численный backend `jpl`:** обёрнуты Sun..Pluto (и геоцентрическая Луна);
  Хирон, астероиды и прочие цели SPK в `Body` не добавлены; контейнеры DE
  покрывают свои окна валидности (JPLEphemeris возвращает
  `EphemerisError::OutOfValidity` вне окна, экстраполяции нет), а состояния
  `JplEphemeris` — геометрические (ICRF/J2000 → средняя эклиптика J2000, TDB);
  калибровка новых источников (INPOP21a/EPM) против DE440 в тестах фасада не
  дублируется.
- **`serde`:** опционален и не включён по умолчанию; реализован для
  `genitura-core`, `genitura-time`, `genitura-chart`, `genitura-astro`,
  `genitura-vedic` и `genitura-predictive`; ошибки и `Ephemeris` не
  сериализуются; JSON может содержать персональные данные (см. «Cargo-фичи»);
  **`parallel`** и **`jpl`:** опциональны и не включены по умолчанию (см.
  «Cargo-фичи»); крейты не публикуются в crates.io.
- **Внешний оракул:** Swiss Ephemeris используется только в тестах как
  внешний численный оракул; код и таблицы Swiss в поставку не входят.
  Юридическая оценка хранения эталонных значений (ADR Q3) остаётся
  открытым вопросом.

## Дорожная карта

- **Property/fuzz-тесты, бенчмарки и CI:** детерминированные property-тесты
  (`crates/genitura/tests/properties.rs`, `proptest 1.11.0` с фиксированным
  seed; **43** теста, **48** с `--features jpl`), criterion-бенчмарки
  (`crates/genitura/benches/`, отчёты
  [`docs/calibration/benchmarks.md`](docs/calibration/benchmarks.md),
  [`docs/calibration/benchmarks-v2.md`](docs/calibration/benchmarks-v2.md) и
  [`docs/calibration/benchmarks-v3.md`](docs/calibration/benchmarks-v3.md),
  включая `moon_backends` для ELP/MPP02 LLR/DE405, ELP2000 и JPL DE440s),
  `cargo-fuzz`-корпус (`fuzz/`, **8** целей, **126** seed, включая
  `ffi_json` с 54 seed, `scripts/fuzz-smoke.sh`) и CI-матрица фич
  (`.github/workflows/ci.yml`, `scripts/check-feature-matrix.sh`) добавлены;
  fuzz/property/bench для JPL/ELP/MPP02 покрыты. Остаются бенчмарки
  Шадбалы/Дрик-балы, сравнение бенчмарков с baseline на выделенном стабильном
  раннере (цифры `benchmarks-v3` сняты на загруженной машине), регулярный
  fuzz-прогон с большим временем и targeted fuzzing новых serde-типов
  (авастхи/йоги/варга-дипадья/синастрия/композит).
- **Расширение школьных вариантов и прогнозных методов:**
  - применение движка силы в `StrongestOfThree` Сударшана-даши;
  - Шадбала/Дрик-бала: другие школы авастх сверх Балади и Деептади, школы
    орбисов сожжения, отдельные классические таблицы для варга-Аштакаварги,
    пороговая классификация BAV/SAV, дополнительные варианты варг; в йогах —
    32 Набхаса-йоги, все 66/30 обменов, Neecha-Bhanga и др.;
  - более экзотические гармоники сверх 7 добавленных (бисептиль, сентагон и
    т. п.) и произвольный реестр арабских жребиев сверх семи герметических;
  - дополнительные опоры/школы профекций, новые прогнозные методы и
    политики композита сверх `MidpointPolicy::ShortestArc` по мере
    утверждения;
  - дополнительные школьные опции упаграх и проверка спорных правил.
- **Юридическая проверка:** эталонные значения Swiss (Q3), условия IMCCE
  (VSOP2010/VSOP2013/TOP2010/TOP2013, INPOP21a, ELP/MPP02), условия
  NASA/JPL-Caltech/NAIF (JPL DE/SPK) и Terms of Use ИПА РАН
  (EPM2021/EPM2021H), атрибуция VSOP87/ELP2000-82B, строка copyright в
  `LICENSE-MIT`; Сабианские тексты не входят в поставку (пользователь
  подключает собственный лицензированный источник через `SabianSymbolSource`
  или JSON-таблицу `SabianSymbolTable`).
- **Калибровка:** калибровка ядра 1600–2400 против JPL DE440 выполнена
  ([accuracy-de440.md](docs/calibration/accuracy-de440.md)); после Octant v5
  новый дефолт Луны ELP/MPP02 (LLR) пересчитан против `JplEphemeris`/DE440
  в §0 отчёта (max 0.181″ по Δλ на 1600–2400, 0.019″ в 1900–2026,
  топо-Луна 0.182″/0.020″; старые 14.924″/0.746″ относились к ELP2000-82B).
  Остаётся расширение на новые слои
  (гелиоцентрика, Лилит/узлы, айанамши, дома/углы, возвраты) и сверка
  спорных школьных правил с печатными критическими изданиями
  BPHS/Phaladeepika/Brihat Jataka (см. `docs/conventions/vedic.md` §12);
  утвердить формальную таблицу допусков (остаётся открытой).
- **Численные эфемериды:** добавить калибровку/сравнение JPL DE440/DE440s,
  INPOP21a и EPM2021/EPM2021H против внешнего оракула на общей сетке и
  обёртку Хирона/малых тел/астероидов из SPK в `Body` (сейчас доступны
  Sun..Pluto; данные fetch-only не поставляются).

## Тестирование

```sh
# Все тесты workspace, включая интеграционные с фактическими данными.
GENITURA_TEST_DATA_DIR="$PWD/local-data/octant" cargo test --workspace

# Doctests и примеры фасада.
cargo test --doc -p genitura

# Тесты фасада с опциональной фичей parallel (rayon).
cargo test -p genitura --features parallel

# Тесты фасада с опциональной фичей serde (JSON round-trip и негативные кейсы).
cargo test -p genitura --features serde

# Интеграционные тесты расширений: шодхана/пинда, движок силы, профекции,
# первичные дирекции, истинная Лилит в прогнозах (без GENITURA_TEST_DATA_DIR).
cargo test -p genitura --test vedic_advanced --test predictive_advanced
cargo test -p genitura --features serde --test vedic_advanced --test predictive_advanced

# Расширения западного ядра: минорные аспекты, семь жребиев, гелиоцентрика,
# экспорт фасада (vendor/синтетика, без GENITURA_TEST_DATA_DIR).
cargo test -p genitura --test minor_aspects --test lots --test heliocentric --test extensions_v4

# Расширения v0.5: Stronger через Шадбалу, Bphs51 и раздельная Санката.
cargo test -p genitura --test extensions_v5
cargo test -p genitura --features serde --test extensions_v5

# Расширения v0.6: Vedic-Remaining, Western-Remaining (септиль/новиль,
# планетарные возвраты, converse/аспектные дирекции) — 9 тестов без serde,
# 10 с serde; синтетика + vendor Octant во временном каталоге.
cargo test -p genitura --test extensions_v6
cargo test -p genitura --features serde --test extensions_v6

# Шадбала и Дрик-бала через фасад (синтетика + vendor Octant; без local-data).
cargo test -p genitura --test shadbala
cargo test -p genitura --features serde --test shadbala

# Octant v5 (BodyTheory/MoonTheory/Top2010) и численный backend jpl
# (DE440s — если есть local-data/octant/de440s.octant; иначе сценарий
# пропускается). Эталонные запросы FFI с `"theories"` — в crates/genitura-ffi/README.md.
cargo test -p genitura --test extensions_v7
cargo test -p genitura --features jpl --test extensions_v7
cargo test -p genitura-jpl

# Расширения v0.8: 20 видов аспектов, профекции Daily/Hourly и ProfectionAnchor,
# синастрия/композит, ведические авастхи/варга-дипадья/йоги, SabianSymbolTable
# (синтетика + vendor Octant; без local-data).
cargo test -p genitura --test extensions_v8
cargo test -p genitura --features serde --test extensions_v8
cargo test -p genitura --features jpl --test extensions_v8
cargo test -p genitura --features serde,jpl --test extensions_v8

# Per-body выбор теорий (BodyTheory) и численные per-body источники
# (open/body_info с local-data/octant; без данных сценарий пропускается).
cargo test -p genitura --test extensions_v9
cargo test -p genitura --features serde --test extensions_v9
cargo test -p genitura --features jpl --test extensions_v9
cargo test -p genitura --features serde,jpl --test extensions_v9

# FFI и WASM-проверки.
cargo test -p genitura-ffi
cargo test -p genitura-ffi --no-default-features
cargo test -p genitura-ffi --no-default-features --features jpl
cargo test -p genitura-ffi --no-default-features --features octant
cargo check -p genitura --target wasm32-unknown-unknown \
  --no-default-features --features std,serde

# Fuzz smoke (нужны cargo-fuzz и nightly; корпус копируется во временный каталог,
# LeakSanitizer включён).
RUNS=1000 scripts/fuzz-smoke.sh

# Property-тесты (proptest, фиксированный seed): не требуют GENITURA_TEST_DATA_DIR.
cargo test -p genitura --test properties
cargo test -p genitura --test properties --features serde
cargo test -p genitura --test properties --features parallel
cargo test -p genitura --test properties --features force-scalar
cargo test -p genitura --test properties --features jpl

# Сборка и быстрый прогон критерион-бенчмарков (подробности и цифры —
# в docs/calibration/benchmarks.md, benchmarks-v2.md и benchmarks-v3.md).
cargo bench -p genitura --no-run
cargo bench -p genitura --features jpl --bench moon_backends -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura -- --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura --features force-scalar --bench astro -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura --features parallel --bench chart -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1

# Тесты адаптера с планетарными контейнерами (если они есть локально).
GENITURA_OCTANT_TEST_PLANETARY_DIR="$PWD/local-data/octant" \
  cargo test -p genitura-octant --test adapter
```

Без `GENITURA_TEST_DATA_DIR` интеграционные тесты с реальными данными
печатают `skipping: ...` и не падают; без
`GENITURA_OCTANT_TEST_PLANETARY_DIR` пропускаются планетарные тесты
адаптера. Тесты `genitura-vedic`/`genitura-predictive` и интеграционные
тесты фасада `vedic_*`, `predictive*`, `selena`, `sabian`, `lilith`,
`lots`, `minor_aspects`, `heliocentric`, `shadbala`, `extensions_v4`,
`extensions_v5`, `extensions_v6`, `extensions_v7`, `extensions_v8`,
`extensions_v9` используют встроенные числовые фикстуры, синтетический
`Ephemeris` и/или копируют контейнеры из `vendor/octant` во временный
каталог; от `local-data` они не зависят (в `extensions_v7`,
`extensions_v9` и `genitura-jpl` реальные сценарии с per-body численными
источниками аккуратно пропускаются при отсутствии локальных контейнеров).
FFI-тесты копируют vendor-данные (`vsop87e.octant` + `elp82b.octant`) во
временный каталог и явно выбирают `"moon_theory": "elp2000"`; тесты
дефолтного ELP/MPP02, смешанных `"theories"`, `named:` и численных
backend'ов (`de440s`, `de440`, `jpl_de`, `inpop21a`) работают только при
наличии нужных контейнеров (`GENITURA_TEST_DATA_DIR`/`local-data`,
`GENITURA_TEST_INPOP21A_DIR`, `/tmp/opencode`) и иначе пропускаются, поэтому
CI job FFI проходит без `local-data`.

Property-тесты фасада (`crates/genitura/tests/properties.rs`) запускают
`proptest` со случайными входами, фиксированным seed (`RngSeed::Fixed`) и без
записи регрессий на диск: любое падение воспроизводимо. Всего **43**
property-теста (включая serde-свойства); с `--features jpl` — **48**
(добавляются 5 свойств JPL/DE440s, в том числе FFI JSON-фрагменты и
проверки открытия численных контейнеров).
Астрономические свойства и property-тесты карты/прогнозов используют
синтетический `Ephemeris` с круговыми орбитами в самом тесте и потому
проходят как без `GENITURA_TEST_DATA_DIR`, так и с ним. Проверяются
углы/единицы и `-0.0`, аспекты (включая профили minor/all/complete/full и
все 20 видов), дома всех 10 систем (включая южное полушарие), пакетные астро-функции против
одиночных, ортогональность матриц вращения/прецессии/нутации, накшатры/пады/
16 варг, Аштакаварга, гочара, даши Вимшоттари/Йогини/Чара,
`NatalChart::batch == single`, линейность вторичных прогрессий, солнечные
дуги, транзиты, соляр/лунар, гелиоцентрику (батч/фреймы/инварианты),
Селену и Сабианские индексы, профекции и первичные дирекции,
шодхану/пинду и движок силы, `serde` round-trip (под фичей `serde`).
Бенчмарки (`crates/genitura/benches/{astro,chart,vedic,predictive,moon_backends}.rs`,
`harness = false`) используют criterion и тот же синтетический движок;
`--features force-scalar` отключает runtime SIMD-ядра для сравнения, а
`--features parallel` включает rayon для `NatalChart::batch`. Отчёт по новым
группам и замерам — [`docs/calibration/benchmarks-v2.md`](docs/calibration/benchmarks-v2.md);
после оптимизации кэширования матрицы фрейма на эпоху быстрый прогон
`astro/heliocentric` (2026-12-19, тот же CPU/режим 10 сэмплов) дал для
8 эпох × 8 тел: `EclipticJ2000` **10.758 µs** [9.6698; 11.828],
`TrueEclipticOfDate` **441.91 µs** [393.92; 477.17] (было 6.8945 ms),
`single_mars_of_date_x8` **378.64 µs** [362.35; 400.28].
Новый бенчмарк `moon_backends` и отчёт
[`docs/calibration/benchmarks-v3.md`](docs/calibration/benchmarks-v3.md)
(2026-12-22 UTC, быстрый прогон на загруженной машине — цифры шумные, не
SLA) сравнивают лунные backend'ы: `state_moon` — ELP/MPP02 LLR (дефолт)
**~473 µs**, ELP/MPP02 DE405 **~491 µs**, ELP2000-82B **~1.05 ms**,
JPL DE440s **~3.28 ms**; `apparent_position` для Луны — LLR **~4.9 ms**,
JPL DE440s **~40 ms**; `NatalChart::compute` — дефолт **~859 ms** против
ELP2000 **~993 ms** (разница в пределах шума и джиттера загруженной машины).
Criterion
подключён как dev-dependency (`criterion 0.7.0`), property-тесты —
`proptest = "=1.11.0"` (MSRV 1.85); runtime-зависимости не меняются.
Форматирование и линтер:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Безопасность и происхождение данных

- Библиотека офлайн: нет сети, системного времени, чтения
  `TZ`/`OCTANT_*`/переменных окружения, логирования и изменяемого
  глобального состояния. Исключение — опциональная фича `parallel`: `rayon`
  при инициализации глобального пула может читать
  `RAYON_NUM_THREADS`/`RAYON_RS_NUM_CPUS`; библиотека пул не конфигурирует,
  на численный результат это не влияет, без фичи переменные не читаются
  (security S-05).
- Все отказы — типизированные ошибки; предупреждения о снижении точности
  возвращаются как данные (`Warning`) и попадают в `NatalChart::warnings()`.
- `Debug` для `BirthData`, `NatalChart`, `Moment`, `TimeResolution`, а также
  прогнозных карт и результатов (`TransitChart`, `ProgressedChart`,
  `DirectedChart`, `ReturnChart`, `Profection`, `PrimaryDirection`) не
  печатает персональные данные/моменты (используется `<redacted>` или
  редактированные даты); `PredictivePosition`, `VedicChart`/`VedicPoint`
  содержат результат карты и должны рассматриваться как персональные данные
  при логировании. Сообщения ошибок не эхоят сырые недоверенные строки.
- `#![forbid(unsafe_code)]` во всех крейтах, кроме изолированных
  `genitura-kernels/src/x86_64.rs` (SIMD-интринсики с runtime-проверкой CPU)
  и `genitura-ffi/src/ffi.rs` (C ABI-граница; локализованный `unsafe` с
  `// SAFETY:`-комментариями).
- Контейнеры Octant проверяются по SHA-256 payload и allowlist путей;
  каталог данных должен быть локальным и неизменяемым (см. выше).
- Сторонние компоненты, данные и лицензии описаны в [NOTICE](NOTICE) и
  [PROVENANCE](crates/genitura-data/PROVENANCE.md); security-ревью —
  [docs/security/review-0001.md](docs/security/review-0001.md). Слои
  v0.2–v0.3 не добавляют сторонних runtime-зависимостей и данных; их правила
  основаны на классических источниках из `docs/conventions/vedic.md`.
  `genitura-ffi` не добавляет новых сторонних зависимостей (только
  workspace-`serde`/`serde_json`); `fuzz/` — отдельный workspace с dev-only
  зависимостями `cargo-fuzz`/`libfuzzer-sys` (в поставку не входят). Для
  тестов и бенчмарков фасада добавлены только dev-зависимости `proptest` и
  `criterion` (в поставку библиотеки не входят). Селена не использует
  сторонние эфемериды (только явная конвенция `SelenaConvention`), тексты
  Сабианских символов не поставляются.

## Документация

- [ADR-0001: Архитектура библиотеки](docs/adr/0001-architecture.md)
- [Астрономические соглашения и формулы](docs/conventions/astronomy.md)
- [Ведические соглашения (v0.2–v0.3)](docs/conventions/vedic.md)
- [Калибровка и точность v0.1](docs/calibration/v0.1.md)
- [Калибровка и проверки v0.2–v0.3](docs/calibration/v0.2-v0.3.md)
- [Расширенная калибровка 1600–2400 (DE440, основной отчёт)](docs/calibration/accuracy-de440.md)
- [Исторический отчёт калибровки 1600–2400 (v2, Moshier)](docs/calibration/accuracy-v2.md)
- [Бенчмарки: методика и замеры](docs/calibration/benchmarks.md)
- [Бенчмарки v2: новые слои и оптимизация гелиоцентрики](docs/calibration/benchmarks-v2.md)
- [Бенчмарки v3: лунные backend'ы (ELP/MPP02, ELP2000, JPL DE440s)](docs/calibration/benchmarks-v3.md)
- [Журнал изменений](CHANGELOG.md)
- [NOTICE: сторонние компоненты и данные](NOTICE)
- [Происхождение данных `genitura-data`](crates/genitura-data/PROVENANCE.md)
- [Security-ревью](docs/security/review-0001.md)

## Лицензия

Код проекта распространяется под лицензией **MIT OR Apache-2.0**; тексты —
в [LICENSE-MIT](LICENSE-MIT) и [LICENSE-APACHE](LICENSE-APACHE). Лицензии
кода не перелицензируют сторонние данные (VSOP87, ELP2000-82B, ELP/MPP02,
JPL DE/NAIF SPK, INPOP21a, EPM2021/EPM2021H, IANA tzdb, IERS и т. д.); см.
[NOTICE](NOTICE).

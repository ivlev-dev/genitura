# ADR-0001: Архитектура библиотеки `genitura`

- Статус: предложено; после утверждения Архитектором и Оркестратором — обязательный контракт для v0.1.
- Дата: 2026-12-16.
- Область: workspace `genitura`, релизы v0.1 / v0.2 / v0.3. Детально проектируется v0.1.
- Связанные документы: `docs/conventions/astronomy.md` (формулы и численные схемы; ADR их не дублирует), `docs/conventions/*` (соглашения по умолчаниям), `vendor/octant` (snapshot Octant, коммит `6b6d58b`, без изменений).
- Нормативные слова «должен / MUST», «следует / SHOULD», «может / MAY» используются в смысле RFC 2119.

## 1. Цели, не-цели и границы релизов

### 1.1. Цели

`genitura` — офлайн Rust-библиотека для расчёта астрологических карт с воспроизводимым происхождением результата.

1. **Точность.** Целевой класс точности — единицы угловых секунд для видимых положений, углов и домов в гарантированном диапазоне. Конкретные допуски фиксируются после калибровки (раздел 10), а не назначаются «на глаз» в этом ADR.
2. **Явность.** Все входы (время, зона, наблюдатель, зодиак, система домов, эфемерида) задаются вызывающим кодом. Библиотека не читает системное время, `TZ`, локаль, переменные окружения `OCTANT_*` и не имеет изменяемого глобального состояния.
3. **Диагностируемость.** У каждого результата есть происхождение (engine, модель, источник данных, разрешение времени) и предупреждения о снижении точности/валидности. Любой отказ — типизированная ошибка, а не молчаливый fallback.
4. **Расширяемость.** Движок эфемерид подключается через собственный трейт `Ephemeris`. `vendor/octant` изолирован в одном адаптере и может быть заменён без изменения предметного API.
5. **Производительность.** `f64`, батчевые API с первого дня, runtime-dispatch SIMD (AVX2+FMA → SSE2/SSE4.1 → scalar) только в изолированном модуле ядер; scalar — эталон корректности; `rayon` опционален.
6. **Гарантированный диапазон.** Диапазон дат `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)` включительно по началу и исключительно по концу. Внутри него все обязательные компоненты определены; вне — ошибка `Error::Range(RangeError::OutsideGuaranteedRange { .. })` (экстраполяция в v0.1 не выполняется).
7. **Единственный публичный фасад.** Пользователь видит только API крейта `genitura`; внутренние крейты не являются частью контракта.

### 1.2. Не-цели

- Интерпретация карт, тексты, рекомендации, UI, CLI, сервер, хранение персональных данных.
- Астрологические школы за пределами явно перечисленных в разделе 1.3.
- Прикладная астрономия вне карт: эфемериды спутников, комет, астероидов, звёзд, затмения, солнечные/лунные затмения, SAR, гелиакические восходы.
- `no_std`, WASM, FFI/C ABI, встраиваемые ОС в v0.1. `std` обязателен (см. раздел 9).
- Публикация в crates.io в v0.1 (по умолчанию не планируется; см. открытый вопрос Q6) и поставка эфемеридных данных внутри `.crate`.
- Перелицензирование данных Octant, VSOP87, ELP2000-82B, VSOP2013/TOP2013.
- Собственная численная теория планет/Луны вместо Octant в v0.1.
- Хирон и малые тела: в v0.1 нет источника данных (см. Q2).

### 1.3. Границы v0.1 / v0.2 / v0.3

| Релиз | Входит | Не входит |
|---|---|---|
| **v0.1** (этапы 1–4 плана) | Календарь, IANA/UTC/fixed/LMT, неоднозначности, ΔT, шкалы UTC/TT/TDB/UT1; `Ephemeris` + адаптер Octant; видимые гео-/топоцентрические положения Солнца, Луны, Меркурия–Нептуна, опционально Плутона; средние/истинные узлы Луны, средняя Лилит; сидерическое время, дома (включая Шрипати), углы, жребии Счастья и Духа; тропический/сидерический зодиак и айанамши; мажорные аспекты; деканы и термины; батчевые API; `serde`; происхождение и предупреждения. | Плутон по умолчанию (данные fetch-only), Хирон, истинная Лилит, минорные аспекты, гармоники, прогрессии, транзиты, даши, варги, накшатры, интерпретации. |
| **v0.2** (статический Джйотиш) | Накшатры и пады, раси, варги (явно перечисленные в плане v0.2), граха-дришти, достоинства/сила планет, панчанга (титхи, карана, йога, вара), базовая Вимшоттари-балансировка на рождение, йоги (список фиксируется в ADR v0.2). | Временные ряды, периоды даш, транзиты, прогрессии, возвраты. |
| **v0.3** (прогнозные методы) | Транзиты и гочара, периоды Вимшоттари (антар/пратьянтар), другие даши, солярные возвраты/варшапхала, вторичные прогрессии, профекции, солнечные дуги, синастрия/композиты (если будут утверждены). | Интерпретации, electional/muhurta (отдельное решение). |

Граница «статический/прогнозный»: v0.2 отвечает на вопросы о карте рождения в один момент (и её производных представлениях); v0.3 — о зависимости от времени и событиях. Любая функция, принимающая интервал/дату события, относится к v0.3, кроме восходов/закатов и горизонтных событий v0.1 (они — астрономический примитив).

### 1.4. Гарантированный диапазон и политика валидности

- Гарантия задаётся **моментом TT**: `jd_tt >= JD(1600-01-01T00:00:00 TT)` и `jd_tt < JD(2401-01-01T00:00:00 TT)`. Локальная дата сама по себе границу не определяет: `1600-01-01 00:00` в UTC+14 может дать TT внутри диапазона, а `2400-12-31 23:00` в UTC−12 — вне.
- Внутри диапазона действуют дополнительные условия валидности: окно данных эфемериды и наличие модели ΔT для момента. Их нарушение — ошибка (`EphemerisError::OutOfValidity`, `TimeError::DeltaTUnavailable`), а не предупреждение.
- Внутри диапазона допускаются предупреждения о снижении точности: `EstimatedDeltaT` (прогнозная/модельная ΔT), `Pre1972CivilTimeApproximation` (гражданское время до 1972 в `Utc`/`FixedOffset`/`Iana`), `HouseFallback` (только при явно разрешённом fallback).
- Вне диапазона в v0.1 — всегда `Error::Range(RangeError::OutsideGuaranteedRange { requested_tt })`. Экстраполяция Octant, opt-in `extrapolate()` и пользовательские «предупреждения вместо ошибки» в v0.1 не выставляются наружу.

## 2. Workspace-крейты, DAG и подключение Octant

### 2.1. Состав workspace

| Крейт | Публичный API | Назначение | Зависимости (внутри workspace) |
|---|---|---|---|
| `genitura` | **да, единственный** | Фасад: реэкспорт стабильных типов/функций, `prelude`, doctests, интеграционные примеры. Бизнес-логики нет. | `genitura-core`, `genitura-time`, `genitura-astro`, `genitura-ephemeris`, `genitura-chart`, опционально `genitura-octant` |
| `genitura-core` | нет | Предметные типы-значения, единицы, инварианты, ошибки, предупреждения, перечисления тел/точек/домов/аспектов, `Error`/`Warning`/`Provenance`, конфигурационные типы. | — (только `serde` опционально) |
| `genitura-data` | нет | Статические таблицы и константы с происхождением: ΔT, нутация/прецессия (если табличные), якоря айанамш, деканы, термины. Генерируется `xtask`. | `genitura-core` |
| `genitura-time` | нет | Календарь, разрешение локального времени через `jiff`, неоднозначности, шкалы времени, ΔT, LMT, `Moment`. | `genitura-core`, `genitura-data`, `jiff` |
| `genitura-ephemeris` | нет | Публичный трейт `Ephemeris`, `EphemerisInfo`, `BodyInfo`, `BarycentricState`, `ValidityWindow`, контракт батчей. Без привязки к Octant. | `genitura-core` |
| `genitura-octant` | нет | Единственный адаптер к `vendor/octant`; реализует `Ephemeris` для `OctantEphemeris`. | `genitura-core`, `genitura-ephemeris`, `octant` (path в `vendor/octant/crates/octant`) |
| `genitura-kernels` | нет | Runtime-dispatch SIMD-ядра для наших преобразований; единственный файл с `unsafe` в нашем коде. | — |
| `genitura-astro` | нет | Астрономические преобразования и модели: прецессия, нутация, аберрация, световое время, топоцентрика, звёздное время, узлы/Лилит, горизонт, дома, айанамши. | `genitura-core`, `genitura-data`, `genitura-time`, `genitura-kernels`, `genitura-ephemeris` |
| `genitura-chart` | нет | `BirthData`, `ChartOptions`, `NatalChart`, builder, батч, `Positions`/`Houses`/`Aspects`/`Lots`, деканы/термины, сборка `Warning`, `serde`. | `genitura-core`, `genitura-time`, `genitura-astro`, `genitura-ephemeris` |
| `genitura-testkit` (dev) | нет | Синтетический `Ephemeris`, фикстуры, оракулы, генерация тестовых данных; `publish = false`. | `genitura-core`, `genitura-ephemeris`, `genitura-chart` |
| `xtask` (dev) | нет | Генерация таблиц, сборка тестового data-dir, сверка калибровки; `publish = false`. | — |

Все внутренние крейты имеют `publish = false`. Фасад `genitura` в v0.1 по умолчанию не публикуется (Q6). Версия всех крейтов — lockstep `0.1.0`.

### 2.2. DAG зависимостей

Запись `A → B, C` означает «A зависит от B и C».

```text
genitura            → genitura-core, genitura-time, genitura-astro, genitura-ephemeris,
                      genitura-chart, genitura-octant (feature "octant")
genitura-chart      → genitura-core, genitura-time, genitura-astro, genitura-ephemeris
genitura-astro      → genitura-core, genitura-data, genitura-time, genitura-kernels, genitura-ephemeris
genitura-time       → genitura-core, genitura-data, jiff
genitura-octant     → genitura-core, genitura-ephemeris, octant (vendor/octant)
genitura-ephemeris  → genitura-core
genitura-data       → genitura-core
genitura-kernels    → (нет)
genitura-core       → (нет)
```

Запрещены обратные зависимости `astro → chart`, `time → astro`, `core → внешние крейты`. `genitura-astro` не зависит от `genitura-octant`: он работает только с `&dyn Ephemeris`.

### 2.3. Что публично, что внутреннее

- Публичный контракт — **только** элементы, реэкспортированные из `genitura`. Внутренние крейты могут менять API без semver-обязательств.
- Внутренние типы Octant (`octant::*`, `JulianDate<octant::Tdb>`, `EvalError`, `Cartesian`, `File`, `DataRoot`, `LunarState`) не появляются в сигнатурах, полях, ошибках, `Debug`/`Display`, `serde`-схемах и `Provenance` публичного API. В `Provenance` допустимы только строковые идентификаторы вроде `"octant"`, `"VSOP87E"`, `"ELP2000-82B"`.
- Публичные типы живут в `genitura-core` (или в профильном внутреннем крейте) и реэкспортируются фасадом; чтобы не расходились пути, фасад является единственным местом, где формируется карта реэкспортов. Тесты фасада проверяют, что нужные имена доступны как `genitura::*`.
- Черта `Ephemeris` и типы её сигнатур — часть публичного контракта (пользовательские движки), поэтому они реэкспортируются, хотя определены внутри.

### 2.4. Подключение `vendor/octant`

- `vendor/octant` — неизменяемый снимок Octant 0.1.0 (коммит `6b6d58b`). Правки в `vendor/octant/**` запрещены; при необходимости обхода поведения Octant он делается в `genitura-octant`.
- Зависимость подключается только в `genitura-octant/Cargo.toml` как path-зависимость на фасад `../../vendor/octant/crates/octant`:
  ```toml
  octant = { path = "../../vendor/octant/crates/octant", default-features = false,
             features = ["std", "mmap", "simd", "vsop87e", "elp2000", "planetary"] }
  ```
  `default-features = false` обязателен: не подключаются `parallel`, `system`, `vsop87a`–`d`, `libm`, `copy-fallback`, `bench-kernels`. `planetary` включается ради опционального Плутона через `open_with_pluto`; данные при этом не входят в сборку.
- Octant — внешний workspace; его крейты не добавляются в `members` нашего workspace и не пересобираются нашим `rustfmt`/`clippy`. Cargo.lock корня фиксирует версии его транзитивных зависимостей.
- `simd` в Octant оставляем включённым: Octant сам делает runtime-dispatch внутри своих серий. Наш `force-scalar` не обязан отключать SIMD внутри Octant; для сквозного скалярного эталона используется `force-scalar` плюс тестовый движок/режим адаптера (см. раздел 9).

### 2.5. Замена Octant и внешние крейты

Замена выполняется без изменения `genitura-core`, `genitura-time`, `genitura-astro`, `genitura-chart` и публичных сигнатур:

1. Новый источник реализует `Ephemeris` в отдельном крейте-адаптере (например, `genitura-jpl`), либо Octant заменяется внешним крейтом через новый адаптер.
2. Удаляется зависимость `genitura-octant` из `Cargo.toml` фасада; feature `octant` и тип `OctantEphemeris` удаляются или остаются deprecated-обёрткой на один минорный релиз.
3. Контракт сырого слоя неизменен: барицентрические геометрические состояния в `BarycentricEclipticJ2000`, AU и AU/сутки, эпоха TDB; topocentric/aberration/light-time остаются в `genitura-astro`.
4. Калибровочные тесты и `BodyInfo`/`Accuracy` привязываются к новому движку; пользовательские настройки и `ChartOptions` не меняются.
5. CI-проверка `cargo tree -p genitura` убеждается, что `octant` достижим только через `genitura-octant` и не попал в публичные зависимости иначе.

## 3. Ключевые предметные типы и инварианты

### 3.1. Единицы, углы, нормализация

- **Граница публичного API — градусы** для всех углов: долгот, широт, орбисов, айанамши, азимутов/высот. Поля и методы публичных типов явно называют единицу (`_deg`, `degrees()`, `EclipticLongitude`).
- **Внутри** астрономические вычисления идут в радианах (`f64`, `core::f64::consts::PI`); преобразование в градусы происходит на границе `genitura-chart`/фасада. Внутренние радианные типы не реэкспортируются.
- `EclipticLongitude` — угол в градусах, всегда конечный и нормализованный в `[0, 360)`. `-0.0` приводится к `0.0`; значение `360.0` → `0.0`. `NaN`/бесконечность отклоняются.
- `EclipticLatitude` — градусы в `[-90, 90]`, конечная; не нормализуется.
- `GeographicLatitude` — геодезическая широта WGS84 в `(-90, 90)`; точные полюса `±90` отклоняются (`ObserverError`), так как Asc/MC и локальная вертикаль вырождены. `GeographicLongitude` — градусы, восток положительный, нормализуется в `[-180, 180)`.
- Угловые разности для орбисов/домов считаются по кратчайшей дуге; `Aspect.separation_degrees ∈ [0, 180]`.
- Нормализация применяется при создании `EclipticLongitude` и при проекции зодиака; внутренние промежуточные радианы могут быть любой конечной величиной и нормализуются перед публикацией.

### 3.2. Время и шкалы

- `CivilDateTime` — локальная гражданская дата-время **пролептического григорианского** календаря (ISO 8601, год положительный в гарантированном диапазоне), без зоны. Секунда `0..=59`; високосная секунда `60` не представляется (Jiff также не представляет её в civil-времени) — это `TimeError::InvalidCivilDateTime`. Дробные секунды поддерживаются наносекундным полем/конструктором; на входе точность не хуже секунды, внутренне — JD `f64` (дискретность ~40 мкс, что даёт <0.001″ по вращению Земли).
- `TimeZone`: `Utc`, `FixedOffset` (секунды восточнее UTC/UT1, строго между −86400 и +86400), `Iana(TzId)` (проверенное имя из встроенной IANA tzdb), `Lmt` (местное среднее время по долготе наблюдателя, без tzdb и DST).
- `AmbiguityPolicy` по умолчанию — `Reject` для fold (неоднозначное повторяющееся время) и `Reject` для gap (несуществующее время). Явный выбор: fold → `Earlier`/`Later`; gap → `ShiftForward` (сдвиг на длину разрыва). Выбор пользователя фиксируется в `TimeResolution`; при выборе по умолчанию ошибка `TimeError::AmbiguousLocalTime` / `NonExistentLocalTime`.
- `Moment` — разрешённый момент в четырёх шкалах: `utc`, `tt`, `tdb`, `ut1`, плюс `DeltaT` и `TimeResolution`. Все шкалы — `JulianDate<S>` с типизированным маркером (`Utc`, `Tt`, `Tdb`, `Ut1`); `JulianDate<S>` гарантирует конечность `f64` JD. `Utc` — непрерывная гражданская шкала (POSIX-подобные сутки по 86400 с, без «размазывания» високосных секунд); переход к TAI/TT учитывает таблицу високосных секунд.
- `Tt` — земное время; `Tdb` — динамическое барицентрическое время (вход эфемерид); `Ut1` — всемирное время, используемое для звёздного времени и LMT. Связи: `UTC→TT` по високосным секундам после 1972-01-01, `TT↔TDB` периодическими членами, `UT1 = TT − ΔT`.
- ΔT (`TT − UT1`) — таблично-модельная величина с полями `seconds`, `uncertainty_seconds`, `source: DeltaTSource`. Источники: `ObservedEop` (данные IERS), `HistoricalTable` (историческая таблица/кусочные модели), `PolynomialModel` (прогноз/вне таблицы). Для `PolynomialModel` и для дат до 1972 в IANA-зоне добавляются предупреждения.
- Даты до 1972-01-01: гражданское время любой зоны (`Utc`, `FixedOffset`, `Iana`) после вычитания смещения зоны трактуется как UT1; затем `TT = UT1 + ΔT`. Это даёт `Warning::Pre1972CivilTimeApproximation` (в том числе для `Utc`: до 1972 шкала UTC ещё не была секундной шкалой с високосными секундами). После 1972-01-01: local → UTC через `jiff` → TT по високосным секундам → UT1 = TT − ΔT. Для `Lmt` правило другое и не зависит от даты: `UT1 = local − lon/15h`, `TT = UT1 + ΔT`, без предупреждения. Правило зафиксировано в `genitura-time` и покрывается тестами на границе 1971/1972.
- ΔT для будущих дат (после последнего наблюдённого EOP) — модель с предупреждением `EstimatedDeltaT`; это не ошибка, но точность Asc/домов в далёком будущем ограничена неопределённостью ΔT (риск R3).

### 3.3. Наблюдатель

`Observer` описывает геодезические координаты на эллипсоиде WGS84 (a = 6378137.0 м, f = 1/298.257223563):
- `latitude: GeographicLatitude` — геодезическая, `(-90, 90)`;
- `longitude: GeographicLongitude` — восток положительный, `[-180, 180)`;
- `elevation_m: f64` — высота над эллипсоидом, конечная, разумно ограниченная (|h| ≤ 1 000 000 м); влияет на топоцентрическую позицию/параллакс/восходы, но не на геоцентрические положения.

Геоцентрический режим (по умолчанию) использует центр Земли, но `Observer` всё равно обязателен для домов и углов. Топоцентрический режим включается опцией `PositionFrame::ApparentTopocentric`; для него нужны UT1 (вращение Земли) и WGS84. Движение полюсов (polar motion) в v0.1 не моделируется (пренебрежимо на целевом допуске, документируется как residual).

### 3.4. Зодиак и айанамша

- `Zodiac::Tropical` — тропический зодиак (начало отсчёта — точка весеннего равноденствия даты).
- `Zodiac::Sidereal(Ayanamsha)` — сидерический зодиак; сидерическая долгота = `normalize(тропическая_долгота − значение_айанамши)`.
- Геометрия положений, углов и домов вычисляется в тропической эклиптике даты; выбранный зодиак — **единый поворот всех публикуемых долгот** на `−ayanamsha`. Это относится и к домам: целознаковые границы в сидерическом зодиаке — `0°` сидерических знаков (после поворота), а не 0° тропической эклиптики.
- `Ayanamsha` v0.1: `Lahiri`, `Raman`, `Krishnamurti`, `FaganBradley`, `Yukteshwar` (enum `#[non_exhaustive]`). `AyanamshaValue { model, degrees }` фиксирует значение на момент карты (градусы в `[0,360)`), модель прецессии и якорную эпоху. Якорные значения и способ накопления прецессии — в `docs/conventions/astronomy.md` и `genitura-data`; они не «зашиваются» в бизнес-логику.
- Все долготы в `NatalChart` (позиции, углы, жребии, границы/мадхья домов) уже находятся в выбранном зодиаке. Смена зодиака — новые `ChartOptions` и новый расчёт, а не мутация готовой карты.

### 3.5. Дома: границы и мадхья — разные сущности

`Houses` хранит два массива по 12 элементов, строго индексированных номером дома `1..=12`:

- `boundaries[i]` — **начало** дома `i` (граница между домом `i−1` и `i`), долгота в выбранном зодиаке. Дом `i` — дуга от `boundaries[i]` включительно до `boundaries[i+1]` (по модулю 360°); точка на точной границе относится к начинающемуся дому.
- `madhyas[i]` — **мадхья** (центр) дома `i`, долгота в выбранном зодиаке, строго внутри дуги дома `i`.

Инварианты (проверяются конструктором и `serde`-десериализацией):
1. Все 12 элементов конечны и нормализованы.
2. Последовательность `boundaries[0..12]` образует строго возрастающую по направлению знаков последовательность на окружности: `0 < ((b[i+1] − b[i]) mod 360) < 360`; сумма дуг = 360°.
3. Для каждого `i`: `((m[i] − b[i]) mod 360)` строго больше 0 и строго меньше `((b[i+1] − b[i]) mod 360)`.
4. `HouseNumber` — только `1..=12`; `house_of(longitude)` возвращает дом по half-open правилу.

Семантика систем:
- Для систем, первично задающих **границы** (Placidus, Koch, Regiomontanus, Campanus, Alcabitius, Porphyry, EqualAsc, EqualMc), `boundaries` — результат формулы, а `madhyas` — производная середина дуги по эклиптике.
- Для **Шрипати** первичны `madhyas`: это деление квадрантов между Asc/MC/Desc/IC на три равные дуги (как в Porphyry), а `boundaries[i]` — середина дуги между `madhyas[i−1]` и `madhyas[i]`. `madhyas` Шрипати не равны серединам домов, полученным из границ Porphyry; это разные системы, и смешивать их нельзя.
- Для WholeSign `boundaries` — начало каждого знака выбранного зодиака (в сидерическом — `−ayanamsha + k·30°`), `madhyas` — середины знаков (`+15°`).
- Для EqualAsc/EqualMc начало отсчёта — Asc/MC в выбранном зодиаке, далее по 30°.

### 3.6. Тела, точки, позиции, ретроградность

- `Body` — сырые тела, для которых движок даёт состояние: `Sun`, `Moon`, `Mercury`, `Venus`, `Mars`, `Jupiter`, `Saturn`, `Uranus`, `Neptune`, `Pluto` (enum `#[non_exhaustive]`). Хирон в v0.1 отсутствует. Поддержка каждого тела проверяется через `Ephemeris::body_info`; запрос неподдерживаемого тела — ошибка `EphemerisError::UnsupportedBody`, а не `None`.
- `Node` — `MeanNorth`, `MeanSouth`, `TrueNorth`, `TrueSouth`; `LilithKind::Mean`; в v0.1 истинная Лилит не поддерживается. Узлы и Лилит — вычисляемые точки (`Derived`), не сырые тела `Ephemeris`.
- `ChartAngle` — `Ascendant`, `Midheaven`, `Descendant`, `ImumCoeli`, `Vertex`, `AntiVertex`. Углы всегда вычисляются (при наличии домов) и лежат на эклиптике (широта 0).
- `LotKind` — `Fortune`, `Spirit`. Формула жребия зависит от секты (день/ночь), которая определяется по знаку геометрической высоты центра Солнца относительно истинного горизонта в выбранной системе позиций; точное правило и граничный случай `h = 0` фиксируются в `docs/conventions/astronomy.md`. Оба жребия всегда вычисляются.
- `ChartPoint` — `Body(Body)`, `Node(Node)`, `Lilith(LilithKind)`, `Angle(ChartAngle)`, `Lot(LotKind)`. Используется для доступа к `PointPosition` и для аспектов.
- `EphemerisPoint` — подмножество `Body | Node | Lilith`; только эти точки можно исключать из расчёта набора `PointSet`. Углы и жребии всегда присутствуют в результате.
- `PointPosition`: долгота/широта в выбранном зодиаке, расстояние (если есть), скорость долготы (для тел/точек), `Motion`, номер дома, `PositionOrigin` (`ApparentGeocentric`, `ApparentTopocentric`, `Derived`).
- **Ретроградность** определяется только знаком скорости видимой геоцентрической долготы (отрицательная — `Retrograde`), даже если позиция топоцентрическая. Отдельного порога/состояния `Stationary` в v0.1 нет; скорость около нуля классифицируется по знаку, а точность вблизи стационара контролируется калибровкой. Для углов/жребиев `motion = None`, `longitude_speed = None`.
- `PointPosition.house` всегда есть (дома строятся всегда). Для точки на границе используется half-open правило.

### 3.7. Аспекты, деканы, термины

- `AspectKind` v0.1: `Conjunction` (0°), `Sextile` (60°), `Square` (90°), `Trine` (120°), `Opposition` (180°). Только эти пять мажорных; enum `#[non_exhaustive]`.
- `Aspect` содержит `first`, `second`, `kind`, `exact_degrees`, `separation_degrees ∈ [0,180]`, `orb_degrees = |separation − exact|`. Аспект включается при `orb_degrees <= orb_limit(kind)` (включительно), только по эклиптической долготе (без широты), без applying/separating. Пары упорядочиваются канонически (`first` раньше `second` в порядке перечисления `ChartPoint`, затем по `kind`), дубликатов нет.
- `AspectOptions` задаёт набор видов и орбисов, а также участие углов/узлов/жребиев. Точные значения орбисов по умолчанию — из `docs/conventions/` (единый источник для кода и тестов); `AspectOptions::major()` фиксирует набор пяти видов.
- Деканы (`decan_at`) — халдейские, по 10° внутри знака; `Decan { sign, index 1..=3, ruler: ClassicalPlanet }`. Термины (`term_at`) — египетская и птолемеева схемы (`TermsScheme::{Egyptian, Ptolemaic}`); `Term { sign, start_degree, end_degree, ruler }`, степени внутри знака `[0,30]`. На точной границе действует следующая терма/декан. Таблицы — данные (`genitura-data`), не алгоритмическая импровизация.

### 3.8. Иерархия `NatalChart` и производных представлений

```text
BirthData = { Moment (UTC/TT/TDB/UT1 + ΔT + TimeResolution), Observer }
ChartOptions = { Zodiac, HouseSystem, HouseFallback, PointSet, PositionFrame, AspectOptions }

NatalChart = {
  options, birth, moment, zodiac, ayanamsha: Option<AyanamshaValue>,
  positions: Positions,          // все запрошенные Body/Node/Lilith + всегда Angle/Lot
  houses: Houses,                // фактические boundaries/madhyas + фактическая система
  aspects: Vec<Aspect>,
  warnings: Vec<Warning>,
  provenance: Provenance,        // engine, models, time/data origins
}
```

- `NatalChart` — неизменяемый владеющий результат одного расчёта; не содержит ссылок на эфемериду или `BirthData` и реализует `Send + Sync`.
- Производные представления v0.1 (`Houses`, `Positions`, `Aspect`, `Decan`, `Term`) — значения/срезы внутри `NatalChart` или чистые функции над `EclipticLongitude`; они не мутируют карту.
- Производные представления v0.2/v0.3 (варги, накшатры, транзитные карты, периоды даш) — отдельные типы/функции, которые **не** меняют `NatalChart`. Транзитная карта в v0.3 хранит собственную позиции/дома на момент транзита и может ссылаться на натальную карту только как на вход для сравнения/аспектов; API будет спроектирован в ADR v0.3.
- Смена зодиака/домов/точек — новый вызов builder с другими `ChartOptions`; скрытого пересчёта и кэшей по глобальному состоянию нет.

### 3.9. Точность и происхождение

- `PointPosition.origin` различает видимую геоцентрическую, видимую топоцентрическую и производную точку.
- `Provenance` содержит `EphemerisInfo` (engine/model/revision, сырой фрейм и шкала времени), `ModelVersions` (строки версий моделей: прецессия, нутация, вращение Земли, аберрация, frame bias, tzdb, ΔT-набор) и разрешение времени (`Moment::resolution`, `Moment::delta_t`).
- `Ephemeris::body_info` даёт источник и окно валидности каждого тела; `Accuracy` (`Calibrated { longitude_arcsec, latitude_arcsec }` или `Unspecified`) заполняется из утверждённого калибровочного реестра после калибровки. До калибровки используется `Unspecified`, а не выдуманные числа.
- Точность никогда не заявляется как «бит-в-бит между платформами/ядрами»: SIMD и `fma` допускают различия в пределах тестового паритета (раздел 9), а оракульная точность проверяется отдельно (раздел 10).

## 4. Публичное API: эскиз сигнатур

Ниже — нормативный эскиз. Все перечисления, которые могут расширяться, помечены `#[non_exhaustive]`; все публичные типы ошибок реализуют `std::error::Error + Send + Sync + 'static`, `NatalChart` и движки — `Send + Sync`. `Error` — единый умбрелла-тип фасада; частные ошибки (`TimeError`, `HouseError`, …) публичны и вложены в него.

```rust
// ===== genitura::core: единицы, тела, точки, зодиак =====
pub struct EclipticLongitude(/* private f64, [0,360) deg */);
impl EclipticLongitude {
    pub fn from_degrees(deg: f64) -> Result<Self, Error>;
    pub fn degrees(self) -> f64;
    pub fn sign(self) -> Sign;
    pub fn degree_in_sign(self) -> f64; // [0, 30)
}
pub struct EclipticLatitude(/* private f64, [-90,90] deg */);
impl EclipticLatitude {
    pub fn from_degrees(deg: f64) -> Result<Self, Error>;
    pub fn degrees(self) -> f64;
}
pub struct GeographicLatitude(/* private f64, (-90,90) deg */);
impl GeographicLatitude {
    pub fn from_degrees(deg: f64) -> Result<Self, Error>;
    pub fn degrees(self) -> f64;
}
pub struct GeographicLongitude(/* private f64, [-180,180) deg, east + */);
impl GeographicLongitude {
    pub fn from_degrees(deg: f64) -> Result<Self, Error>;
    pub fn degrees(self) -> f64;
}

#[non_exhaustive] pub enum Sign { Aries, Taurus, Gemini, Cancer, Leo, Virgo,
                                   Libra, Scorpio, Sagittarius, Capricorn, Aquarius, Pisces }
#[non_exhaustive] pub enum Body { Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn,
                                 Uranus, Neptune, Pluto }
#[non_exhaustive] pub enum Node { MeanNorth, MeanSouth, TrueNorth, TrueSouth }
#[non_exhaustive] pub enum LilithKind { Mean }
#[non_exhaustive] pub enum ChartAngle { Ascendant, Midheaven, Descendant, ImumCoeli, Vertex, AntiVertex }
#[non_exhaustive] pub enum LotKind { Fortune, Spirit }
#[non_exhaustive] pub enum ChartPoint {
    Body(Body), Node(Node), Lilith(LilithKind), Angle(ChartAngle), Lot(LotKind),
}
#[non_exhaustive] pub enum EphemerisPoint { Body(Body), Node(Node), Lilith(LilithKind) }
impl From<EphemerisPoint> for ChartPoint { /* ... */ }

#[non_exhaustive] pub enum Ayanamsha { Lahiri, Raman, Krishnamurti, FaganBradley, Yukteshwar }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AyanamshaValue { pub model: Ayanamsha, pub degrees: f64 } // [0,360)
#[non_exhaustive] pub enum Zodiac { Tropical, Sidereal(Ayanamsha) }
#[non_exhaustive] pub enum PositionFrame { ApparentGeocentric, ApparentTopocentric }
#[non_exhaustive] pub enum Motion { Direct, Retrograde }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointSet(/* private bitset of EphemerisPoint */);
impl PointSet {
    /// Sun, Moon, Mercury..Neptune, все четыре узла, Mean Lilith. Без Pluto.
    pub fn default_chart() -> Self;
    /// Sun..Pluto (включая Pluto). Запрос неподдерживаемого тела — ошибка при build.
    pub fn all_bodies() -> Self;
    pub fn with(self, point: EphemerisPoint) -> Self;
    pub fn without(self, point: EphemerisPoint) -> Self;
    pub fn contains(&self, point: EphemerisPoint) -> bool;
}

// ===== genitura::time =====
pub struct CivilDateTime(/* private */);
impl CivilDateTime {
    pub fn new(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8)
        -> Result<Self, Error>;
    pub fn with_nanosecond(self, nanosecond: u32) -> Result<Self, Error>;
    pub fn parse_iso(s: &str) -> Result<Self, Error>; // "YYYY-MM-DDTHH:MM:SS[.fraction]"
}
pub struct TzId(/* private validated IANA name */);
impl TzId {
    pub fn new(name: &str) -> Result<Self, Error>;
    pub fn as_str(&self) -> &str;
}
pub struct FixedOffset(/* private i32 seconds east of UTC/UT1, (-86400, 86400) */);
impl FixedOffset {
    pub fn from_seconds(seconds: i32) -> Result<Self, Error>;
    pub fn seconds(self) -> i32;
}
#[non_exhaustive]
pub enum TimeZone { Utc, FixedOffset(FixedOffset), Iana(TzId), Lmt }

#[non_exhaustive] pub enum FoldChoice { Reject, Earlier, Later }
#[non_exhaustive] pub enum GapChoice { Reject, ShiftForward }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmbiguityPolicy { /* private; default = Reject/Reject */ }
impl Default for AmbiguityPolicy { fn default() -> Self { /* Reject, Reject */ } }
impl AmbiguityPolicy {
    pub fn on_fold(self, choice: FoldChoice) -> Self;
    pub fn on_gap(self, choice: GapChoice) -> Self;
}

pub trait TimeScale: sealed::Sealed + Copy + 'static {}
pub struct Utc; pub struct Tt; pub struct Tdb; pub struct Ut1;
// impl TimeScale for Utc/Tt/Tdb/Ut1
pub struct JulianDate<S: TimeScale> { /* private f64 JD, finite */ }
impl<S: TimeScale> JulianDate<S> {
    pub fn from_jd(jd: f64) -> Result<Self, Error>;
    pub fn to_jd(self) -> f64;
}
#[non_exhaustive]
pub enum DeltaTSource { ObservedEop, HistoricalTable, PolynomialModel }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeltaT(/* private: seconds, uncertainty_seconds, source */);
impl DeltaT {
    pub fn seconds(self) -> f64;
    pub fn uncertainty_seconds(self) -> f64;
    pub fn source(self) -> DeltaTSource;
}
#[non_exhaustive]
pub enum ResolutionKind { Unambiguous, FoldEarlier, FoldLater, GapShiftedForward, Utc, FixedOffset, Lmt }
pub struct TimeResolution(/* private: civil, zone, kind, utc_offset_seconds */);
impl TimeResolution {
    pub fn kind(&self) -> ResolutionKind;
    pub fn utc_offset_seconds(&self) -> Option<i32>;
}
pub struct Moment(/* private */);
impl Moment {
    pub fn from_utc(utc: JulianDate<Utc>) -> Result<Self, Error>;
    pub fn utc(&self) -> JulianDate<Utc>;
    pub fn tt(&self) -> JulianDate<Tt>;
    pub fn tdb(&self) -> JulianDate<Tdb>;
    pub fn ut1(&self) -> JulianDate<Ut1>;
    pub fn delta_t(&self) -> DeltaT;
    pub fn resolution(&self) -> &TimeResolution;
    /// Временные предупреждения (EstimatedDeltaT, Pre1972CivilTimeApproximation).
    pub fn warnings(&self) -> &[Warning];
}

pub struct Observer(/* private */);
impl Observer {
    pub fn new(latitude: GeographicLatitude, longitude: GeographicLongitude,
               elevation_m: f64) -> Result<Self, Error>;
    pub fn latitude(&self) -> GeographicLatitude;
    pub fn longitude(&self) -> GeographicLongitude;
    pub fn elevation_m(&self) -> f64;
}

// ===== genitura::birth =====
pub struct BirthData(/* private: Moment + Observer */);
impl BirthData {
    pub fn builder() -> BirthDataBuilder;
    pub fn moment(&self) -> &Moment;
    pub fn observer(&self) -> &Observer;
}
pub struct BirthDataBuilder(/* private */);
impl BirthDataBuilder {
    pub fn local(self, civil: CivilDateTime, zone: TimeZone) -> Self;
    pub fn utc(self, utc: JulianDate<Utc>) -> Self;
    pub fn ambiguity(self, policy: AmbiguityPolicy) -> Self; // действует только для local
    pub fn observer(self, observer: Observer) -> Self;
    pub fn build(self) -> Result<BirthData, Error>;
}

// ===== genitura::houses =====
#[non_exhaustive]
pub enum HouseSystem {
    WholeSign, EqualAsc, EqualMc, Porphyry, Alcabitius,
    Placidus, Koch, Regiomontanus, Campanus, Sripati,
}
#[non_exhaustive] pub enum HouseFallback { Error, Porphyry, WholeSign }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HouseOptions { pub system: HouseSystem, pub fallback: HouseFallback }
impl HouseOptions {
    pub fn new(system: HouseSystem) -> Self; // fallback: Error
}
impl Default for HouseOptions { /* Placidus + Error */ }

pub struct HouseNumber(/* private u8 1..=12 */);
impl HouseNumber {
    pub fn new(n: u8) -> Result<Self, Error>;
    pub fn get(self) -> u8;
}
pub struct Houses(/* private: system, [EclipticLongitude;12], [EclipticLongitude;12] */);
impl Houses {
    pub fn system(&self) -> HouseSystem; // фактическая (после fallback)
    pub fn boundaries(&self) -> &[EclipticLongitude; 12];
    pub fn madhyas(&self) -> &[EclipticLongitude; 12];
    pub fn boundary(&self, house: HouseNumber) -> EclipticLongitude;
    pub fn madhya(&self, house: HouseNumber) -> EclipticLongitude;
    pub fn span_degrees(&self, house: HouseNumber) -> f64;
    pub fn house_of(&self, longitude: EclipticLongitude) -> HouseNumber;
}

// ===== genitura::aspects / tables =====
#[non_exhaustive]
pub enum AspectKind { Conjunction, Sextile, Square, Trine, Opposition }
#[derive(Clone, Debug, PartialEq)]
pub struct Aspect {
    pub first: ChartPoint,
    pub second: ChartPoint,
    pub kind: AspectKind,
    pub exact_degrees: f64,
    pub separation_degrees: f64,
    pub orb_degrees: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct AspectOptions(/* private */);
impl AspectOptions {
    pub fn major() -> Self; // пять мажорных, орбисы по docs/conventions
    pub fn none() -> Self;
    pub fn with_aspect(self, kind: AspectKind, orb_degrees: f64) -> Result<Self, Error>;
    pub fn include_angles(self, include: bool) -> Self;
    pub fn include_nodes(self, include: bool) -> Self;
    pub fn include_lots(self, include: bool) -> Self;
}
impl Default for AspectOptions { /* major */ }

#[non_exhaustive]
pub enum ClassicalPlanet { Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn }
pub struct Decan { pub sign: Sign, pub index: u8, pub ruler: ClassicalPlanet }
#[non_exhaustive] pub enum TermsScheme { Egyptian, Ptolemaic }
pub struct Term { pub sign: Sign, pub start_degree: f64, pub end_degree: f64,
                  pub ruler: ClassicalPlanet }
pub fn decan_at(longitude: EclipticLongitude) -> Decan;
pub fn term_at(longitude: EclipticLongitude, scheme: TermsScheme) -> Term;

// ===== genitura::chart =====
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionOrigin { ApparentGeocentric, ApparentTopocentric, Derived }
#[derive(Clone, Debug, PartialEq)]
pub struct PointPosition {
    pub point: ChartPoint,
    pub longitude: EclipticLongitude, // выбранный зодиак
    pub latitude: EclipticLatitude,
    pub distance_au: Option<f64>,
    pub longitude_speed_deg_per_day: Option<f64>,
    pub motion: Option<Motion>,
    pub house: HouseNumber,
    pub origin: PositionOrigin,
}
pub struct Positions(/* private Vec<PointPosition>, канонический порядок */);
impl Positions {
    pub fn get(&self, point: ChartPoint) -> Option<&PointPosition>;
    pub fn iter(&self) -> impl Iterator<Item = &PointPosition>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartOptions(/* private */);
impl ChartOptions {
    pub fn new() -> Self; // == Default
    pub fn zodiac(self, zodiac: Zodiac) -> Self;
    pub fn house_system(self, system: HouseSystem) -> Self;
    pub fn house_fallback(self, fallback: HouseFallback) -> Self;
    pub fn points(self, points: PointSet) -> Self;
    pub fn frame(self, frame: PositionFrame) -> Self;
    pub fn aspects(self, aspects: AspectOptions) -> Self;
}
impl Default for ChartOptions {
    fn default() -> Self { /* Tropical, Placidus, HouseFallback::Error, PointSet::default_chart(), ApparentGeocentric, AspectOptions::major() */ }
}

pub struct NatalChart(/* private */);
impl NatalChart {
    pub fn builder<'a>(ephemeris: &'a dyn Ephemeris, birth: &'a BirthData)
        -> NatalChartBuilder<'a>;
    pub fn compute(ephemeris: &dyn Ephemeris, birth: &BirthData,
                   options: &ChartOptions) -> Result<Self, Error>;
    pub fn batch(ephemeris: &dyn Ephemeris, births: &[BirthData],
                 options: &ChartOptions) -> Result<Vec<Self>, Error>;

    pub fn options(&self) -> &ChartOptions;
    pub fn birth(&self) -> &BirthData;
    pub fn moment(&self) -> &Moment;
    pub fn zodiac(&self) -> Zodiac;
    pub fn ayanamsha(&self) -> Option<AyanamshaValue>;
    pub fn positions(&self) -> &Positions;
    pub fn position(&self, point: ChartPoint) -> Option<&PointPosition>;
    pub fn houses(&self) -> &Houses;
    pub fn aspects(&self) -> &[Aspect];
    pub fn ascendant(&self) -> EclipticLongitude; // convenience, всегда есть
    pub fn midheaven(&self) -> EclipticLongitude;
    pub fn lot(&self, lot: LotKind) -> EclipticLongitude;
    pub fn warnings(&self) -> &[Warning];
    pub fn provenance(&self) -> &Provenance;
}
pub struct NatalChartBuilder<'a>(/* private: &'a dyn Ephemeris, &'a BirthData, ChartOptions */);
impl<'a> NatalChartBuilder<'a> {
    pub fn options(self, options: ChartOptions) -> Self;
    pub fn zodiac(self, zodiac: Zodiac) -> Self;
    pub fn house_system(self, system: HouseSystem) -> Self;
    pub fn house_fallback(self, fallback: HouseFallback) -> Self;
    pub fn points(self, points: PointSet) -> Self;
    pub fn frame(self, frame: PositionFrame) -> Self;
    pub fn aspects(self, aspects: AspectOptions) -> Self;
    pub fn build(self) -> Result<NatalChart, Error>;
}
```

### 4.1. Низкоуровневые функции

Низкоуровневый слой возвращает **тропические** долготы/широты в эклиптике даты; проекция зодиака выполняется отдельно (`Zodiac` + `ayanamsha_value`) либо внутри `NatalChart`.

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApparentPosition {
    pub longitude: EclipticLongitude, // tropical ecliptic of date, deg
    pub latitude: EclipticLatitude,
    pub distance_au: f64,
    pub longitude_speed_deg_per_day: f64,
    pub motion: Motion,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DerivedPosition {
    pub longitude: EclipticLongitude, // tropical ecliptic of date, deg
    pub latitude: EclipticLatitude,
    pub longitude_speed_deg_per_day: Option<f64>,
    pub motion: Option<Motion>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiderealTime { pub gast_deg: f64 } // [0,360)

/// При observer=None — видимое геоцентрическое; Some — видимое топоцентрическое.
pub fn apparent_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    observer: Option<&Observer>,
    body: Body,
) -> Result<ApparentPosition, Error>;

pub fn node_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    node: Node,
) -> Result<DerivedPosition, Error>;

pub fn mean_lilith(moment: &Moment) -> Result<DerivedPosition, Error>;

pub fn sidereal_time(moment: &Moment) -> Result<SiderealTime, Error>;

pub fn ayanamsha_value(
    model: Ayanamsha,
    tt: JulianDate<Tt>,
) -> Result<AyanamshaValue, Error>;

pub fn houses(
    moment: &Moment,
    observer: &Observer,
    zodiac: Zodiac,
    options: &HouseOptions,
) -> Result<WithWarnings<Houses>, Error>;

#[derive(Clone, Debug, PartialEq)]
pub struct WithWarnings<T> { pub value: T, pub warnings: Vec<Warning> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalPosition { pub azimuth_deg: f64, pub altitude_deg: f64 }
pub fn horizontal_position(
    ephemeris: &dyn Ephemeris,
    moment: &Moment,
    observer: &Observer,
    body: Body,
) -> Result<HorizontalPosition, Error>;

#[non_exhaustive]
pub enum HorizonEventKind { Rise, Set, UpperTransit, LowerTransit }
pub struct HorizonEvent { pub kind: HorizonEventKind, pub utc: JulianDate<Utc> }
pub struct HorizonOptions(/* private; None -> стандартный порог для Sun/Moon */);
impl HorizonOptions {
    pub fn new() -> Self;
    pub fn horizon_altitude_degrees(self, deg: f64) -> Result<Self, Error>;
}
impl Default for HorizonOptions { /* new() */ }
pub fn horizon_events(
    ephemeris: &dyn Ephemeris,
    observer: &Observer,
    body: Body,
    start_utc: JulianDate<Utc>,
    end_utc: JulianDate<Utc>, // требуем 0 < end-start <= 366 суток
    options: &HorizonOptions,
) -> Result<WithWarnings<Vec<HorizonEvent>>, Error>;
```

### 4.2. Ошибки, предупреждения, отказ от глобалов

- Основной тип ошибки — `Error`:
  ```rust
  #[non_exhaustive]
  pub enum Error {
      Time(TimeError),
      Input(InputError),
      Observer(ObserverError),
      Range(RangeError),       // OutsideGuaranteedRange
      House(HouseError),
      Ephemeris(EphemerisError),
      Data(DataError),
  }
  ```
  Все вложенные перечисления `#[non_exhaustive]`; `Error` реализует `Display`, `std::error::Error::source`, `Send + Sync`. Конкретные варианты ошибок перечислены по месту: `TimeError::{InvalidCivilDateTime, UnknownTimeZone, AmbiguousLocalTime { civil, zone, earlier_offset_seconds, later_offset_seconds }, NonExistentLocalTime { civil, zone }, DeltaTUnavailable, NonFinite}`, `ObserverError::{LatitudeOutOfRange, ElevationOutOfRange}`, `RangeError::OutsideGuaranteedRange { requested_tt }`, `HouseUndefinedReason::{NoSolution, Circumpolar, NonMonotonicBoundaries, NonFinite}`, `HouseError::{UndefinedAtLatitude { system, latitude_deg, reason }, DegenerateGeometry { system, reason }}`, `EphemerisError::{UnsupportedBody { body, engine }, OutOfValidity { body, requested_tdb, valid_start_tdb, valid_end_tdb }, LengthMismatch { expected, found }, InvalidOutput { body, engine }, Backend { engine, message }}`, `DataError::{NotFound { file }, InvalidData { file, message }, Checksum { file }, Io { message }}`.
- Предупреждения — данные, а не побочный эффект:
  ```rust
  #[non_exhaustive]
  pub enum Warning {
      EstimatedDeltaT { seconds: f64, uncertainty_seconds: f64, source: DeltaTSource },
      Pre1972CivilTimeApproximation { year: i32 },
      HouseFallback { requested: HouseSystem, used: HouseSystem,
                      reason: HouseUndefinedReason },
  }
  ```
  Временные предупреждения (`EstimatedDeltaT`, `Pre1972CivilTimeApproximation`) являются свойством разрешённого `Moment` и доступны через `Moment::warnings()`. Функции, порождающие собственные предупреждения (дома, горизонтные события), возвращают `WithWarnings<T>`. `NatalChart` объединяет `moment.warnings()` и предупреждения шагов расчёта в `chart.warnings()`. Порядок предупреждений детерминирован: время → дома → остальные. Логирования/`log`/`tracing` внутри библиотеки нет; диагностика — только через возвращаемые значения.
- Никаких `static mut`, системного времени, чтения `TZ`/`LANG`/`OCTANT_*`, неявного текущего каталога, глобального кэша карт или глобального конфига. `OctantEphemeris::open(path)` получает путь явно; `jiff` использует встроенную tzdb, а не системную. Единственный внешний глобальный ресурс — глобальный пул `rayon` при включённой опции `parallel`; библиотека его не конфигурирует.
- `Ephemeris: Send + Sync`; `NatalChart`, `Moment`, `Observer`, `Houses`, `Positions` — `Send + Sync` (проверяется compile-time тестами). Builder `NatalChartBuilder<'a>` заимствует `&'a dyn Ephemeris` и `&'a BirthData`; результат `NatalChart` — владеющий, без лайфтаймов.
- Расширяемость: публичные enum — `#[non_exhaustive]`; конфигурационные структуры (`ChartOptions`, `AspectOptions`, `PointSet`) имеют приватные поля и builder-методы расширения; `TimeScale` запечатан, чтобы нельзя было добавить несогласованную шкалу; `Ephemeris` — открытый трейт для пользовательских движков. Новые поля в `PointPosition` добавляются только через `#[non_exhaustive]`/аксессоры (на v0.1 структура фиксируется; для будущего расширения предпочтительны геттеры; в коде выше публичные поля — часть v0.1-контракта).
- `serde` (feature `serde`, выключена по умолчанию): `Serialize`/`Deserialize` для `BirthData`, `Moment`, `CivilDateTime`, `TimeZone`, `Observer`, `Zodiac`, `Ayanamsha`, `HouseSystem`, `ChartOptions`, `PointPosition`, `Positions`, `Houses`, `Aspect`, `Decan`/`Term` и т. п. Сериализация — в градусах, с явными именами полей; десериализация валидирует все инварианты (нормализацию, конечность, порядок границ/мадхья, `1..=12`, `orb >= 0`) через `try_from`/конструкторы и отклоняет некорректное. `Ephemeris`/`OctantEphemeris` и ошибки не сериализуются. Формат помечается `schema_version: 1`; обратная совместимость формата до 1.0 не гарантируется, но версия обязательна.
- Производительность API: `NatalChart::batch` — основной батчевый вход; низкоуровневый `Ephemeris` — батчи без аллокаций в `out`; одиночные вызовы — удобные обёртки. Пустой батч возвращает пустой результат без обращения к движку.

## 5. Трейт `Ephemeris` и адаптер Octant

### 5.1. Контракт `Ephemeris`

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValidityWindow { pub start_tdb: JulianDate<Tdb>, pub end_tdb: JulianDate<Tdb> } // включительно

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarycentricState(/* private [f64;3] position AU, [f64;3] velocity AU/day */);
impl BarycentricState {
    pub fn new(position_au: [f64; 3], velocity_au_per_day: [f64; 3]) -> Result<Self, Error>;
    pub fn position_au(self) -> [f64; 3];
    pub fn velocity_au_per_day(self) -> [f64; 3];
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Accuracy {
    Calibrated { longitude_arcsec: f64, latitude_arcsec: f64 },
    Unspecified,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BodyInfo {
    pub body: Body,
    pub source: &'static str,          // "VSOP87E", "ELP2000-82B", "VSOP2013"
    pub validity: ValidityWindow,
    pub accuracy: Accuracy,
}
#[derive(Clone, Debug, PartialEq)]
pub struct EphemerisInfo {
    pub engine: &'static str,          // "octant"
    pub model: &'static str,           // "VSOP87E+ELP2000-82B (+VSOP2013 for Pluto)"
    pub revision: Option<&'static str>,
    pub raw_frame: &'static str,       // "BarycentricEclipticJ2000"
    pub raw_time_scale: &'static str,  // "TDB"
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelVersions {
    pub precession: &'static str,      // "IAU 2006"
    pub nutation: &'static str,        // "IAU 2000B"
    pub earth_rotation: &'static str,  // "IAU 2006 GMST/GAST"
    pub aberration: &'static str,      // "special-relativistic"
    pub frame_bias: &'static str,      // "IAU 2006"
    pub delta_t: &'static str,         // id набора/модели; детали момента — в Moment::delta_t()
    pub tzdb: &'static str,            // версия встроенной tzdb
}
#[derive(Clone, Debug, PartialEq)]
pub struct Provenance {
    pub engine: EphemerisInfo,
    pub models: ModelVersions,
}

pub trait Ephemeris: Send + Sync {
    fn info(&self) -> &EphemerisInfo;
    fn body_info(&self, body: Body) -> Option<&BodyInfo>;
    fn supports(&self, body: Body) -> bool { self.body_info(body).is_some() }
    fn validity(&self, body: Body) -> Option<ValidityWindow> {
        self.body_info(body).map(|b| b.validity)
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>)
        -> Result<BarycentricState, EphemerisError>;

    /// out.len() == times.len(); out[i] = state(body, times[i]).
    fn states_into(&self, body: Body, times: &[JulianDate<Tdb>],
                   out: &mut [BarycentricState]) -> Result<(), EphemerisError>;

    /// Дата-мажорная матрица: out.len() == times.len() * bodies.len(),
    /// out[t * bodies.len() + b] = state(bodies[b], times[t]).
    fn states_for_bodies_into(&self, bodies: &[Body], times: &[JulianDate<Tdb>],
                              out: &mut [BarycentricState]) -> Result<(), EphemerisError>;
}
```

Обязательные свойства контракта:
1. **Сырые данные — только геометрия.** `BarycentricState` — барицентрическое геометрическое состояние в эклиптике J2000 (согласованной с ICRS через frame bias, который применяет `genitura-astro`), AU и AU/сутки, эпоха TDB. Скорость нужна для ретроградности/производных и топоцентрического аберрационного члена. Световое время, аберрация, прецессия/нутация, топоцентрика и звёздное время в контракт движка **не входят**; их всегда применяет `genitura-astro`. Это гарантирует одинаковую семантику для всех движков, включая будущие, и исключает скрытую топоцентрику.
2. **Валидность.** Для каждого тела `body_info` задаёт включительное окно TDB. Запрос вне окна — `EphemerisError::OutOfValidity`; clamp и неявная экстраполяция запрещены. `None` в `body_info` — тело не поддерживается (`UnsupportedBody`). Суммарные часы/диапазон карты дополнительно проверяются на 1600–2400.
3. **Батчи и атомарность.** Длины, поддержка тел и все даты проверяются до первой записи в `out`. Ошибки валидации (`LengthMismatch`, `UnsupportedBody`, `OutOfValidity`) не изменяют `out` — это обязательное свойство любой реализации. Ошибка бэкенда, возникшая уже в ходе вычисления (`Backend`, `InvalidOutput`), может оставить `out` частично записанным; вызывающий обязан отбросить результат при `Err`. Адаптер Octant придерживается того же правила: ошибки диапазона/длин/тел валидируются заранее, а `Degenerate`/`InvalidOutput` в середине батча могут оставить частичный вывод (ради отсутствия аллокаций в горячем пути). Дата-мажорная раскладка фиксирована; эталонный порядок — `state` в цикле.
4. **Точность.** `Accuracy` — заявление движка/калибровки, а не обещание; `Unspecified` допустим. Реальные допуски проверяются оракульными тестами (раздел 10).
5. **Топоцентрика.** Не является возможностью движка: `Ephemeris` всегда возвращает геоцентрические/барицентрические состояния; топоцентрика вычисляется в `genitura-astro` по `Observer` и `Moment.ut1`. Поэтому `BodyInfo`/`EphemerisInfo` не имеют поля «topocentric capable».
6. **Источник данных.** `EphemerisInfo` попадает в `Provenance`; `BodyInfo.source` и `validity` доступны через `Ephemeris::body_info` и используются при сборке происхождения и калибровочных проверках. Строки стабильны и не содержат типов/ошибок Octant.
7. **Потокобезопасность.** `&self` — единственный режим вычислений; `Send + Sync`; никаких `&mut self`-кэшей в публичном трейте. Внутренние кэши движка допустимы только потокобезопасные и не видны в результате.

### 5.2. Сверка с реальным API Octant 0.1.0 (vendor `6b6d58b`)

Проверено по исходникам `vendor/octant`:

| Что проверено | Факт Octant | Следствие для дизайна |
|---|---|---|
| Время | `octant::JulianDate<octant::Tdb>` (свой тип, `from_jd` проверяет конечность); только TDB. | Наш `JulianDate<Tdb>` — отдельный тип; адаптер конвертирует `from_jd(time.to_jd())`. В публичный API Octant-типы не попадают. |
| VSOP87E | `octant::vsop87::e::{File, Dataset, Body}`; тела: `Sun`, `Mercury`..`Neptune`, включая `Earth`; нет `Pluto` и `Emb`; фрейм `BarycentricEclipticJ2000`; `state(body, time) -> Result<State<Cartesian>, EvalError>`; `states_into(body, times, out)`; `states_for_bodies_into` только для одного момента. | `Sun`, `Earth` и планеты до Нептуна берутся из одного `vsop87e.octant`; `states_into` идеально ложится на наш `states_into`. `states_for_bodies_into` наш адаптер реализует циклом по телам с батчем по датам. |
| Валидность | `Dataset::validity() -> Option<(f64,f64)>` — только если общее окно у всех тел; индивидуальные окна — `container().body_validity(body_id) -> Option<(f64,f64)>`. | Адаптер при `open` один раз читает окна по `body_id` и кладёт в `BodyInfo`; нельзя полагаться только на `Dataset::validity()`. |
| Луна | `octant::elp2000::{File, Elp82b}`; `state(time) -> Result<LunarState>` (углы в arcsec, расстояние км, скорости/сутки, долгота нормализована в `[0,1_296_000)`); `state_cartesian(time) -> Result<LunarCartesianState>` (`x_km..vz_km_per_day`); `state_batch(times, out)` есть только для сферического `LunarState`, отдельного Cartesian-батча в 0.1.0 нет. | Адаптер: одиночная Луна — `state_cartesian`; батч — либо `state_batch` сферических состояний с последующим переводом в Cartesian (проверка совпадения с `state_cartesian` по калибровочному тесту), либо цикл `state_cartesian`. В v0.1 выбираем `state_cartesian` в цикле (гарантированно те же значения) и оставляем оптимизацию `state_batch` как проверяемый fast-path. |
| Плутон | `octant::planetary::{File, Planetary, Theory, Body}`: `Theory::Vsop2013`, `Body::Pluto`; `state`/`state_batch` возвращают `State<Cartesian>` в **гелиоцентрической** эклиптике J2000, AU/AU в сутки; данные `vsop2013.octant` fetch-only (IMCCE). | Опциональный режим `open_with_pluto`: `r_bary(Pluto) = r_helio(Pluto, VSOP2013) + r_bary(Sun, VSOP87E)`; скорости складываются. Без данных Плутон не поддерживается; см. Q1. |
| Загрузка | `octant::DataRoot::new(root)`; `vsop87e::File::open(&root)`, `elp2000::File::open(&root)`, `planetary::File::open(&root, Theory::Vsop2013)`; `File::dataset(&self) -> Result<Dataset<'_>, DataError>` заимствует `File` и заново разбирает контейнер на каждый вызов (payload SHA-256 кэшируется в `File`). | Нельзя безопасно хранить `Dataset` и владеющий `File` в одной структуре без self-reference/`unsafe`. Адаптер владеет `File` и вызывает `dataset()` один раз на верхнеуровневый вызов (`state`/`states_into`/`states_for_bodies_into`), не на каждый элемент батча. Публичный API не зависит от времени жизни `Dataset`. |
| Ошибки | `octant::EvalError::{OutOfRange{..}, LengthMismatch{expected,found}}`; у планетарного есть `UnsupportedBody`, `Degenerate`; загрузка — `DataError`/`LoadError`. | Маппинг: `OutOfRange` → `EphemerisError::OutOfValidity`; `LengthMismatch` → `LengthMismatch`; `UnsupportedBody` → `UnsupportedBody`; `Degenerate`/`Backend` → `Backend`; `DataError`/`LoadError` → `DataError`; не-конечный результат → `InvalidOutput`. Ошибки загрузки/диапазона/длин/тел оставляют `out` нетронутым; `Degenerate` в середине планетарного батча может оставить частичный `out` (контракт 5.1, п. 3). Никакие Octant-ошибки не пробрасываются наружу. |
| Потокобезопасность | Документация Octant: неизменяемые `Dataset`/`File` можно разделять между потоками; `File::dataset` использует `OnceLock` для проверки payload. | Адаптер хранит `File` и вызывает `&self`-методы; compile-time тест `fn assert_send_sync<T: Send + Sync>()` для `OctantEphemeris`. |
| Фичи | `octant` default включает много лишнего; нужные фичи: `std`, `mmap`, `simd`, `vsop87e`, `elp2000`, `planetary`. `parallel`/`system` не включаем. | Минимальный набор фич; `rayon` остаётся нашей опцией. |
| Данные в vendor | В `vendor/octant/data` `vsop87e.octant` и `elp82b.octant` лежат в разных каталогах, а `DataRoot` требует общий корень с разрешёнными именами. | Тестовый фикстурный data-dir собирается копированием двух файлов во временный каталог (или распаковкой архива данных Octant); это делает `xtask`/тестовая фикстура, не библиотека. |

### 5.3. Публичная оболочка адаптера

```rust
#[cfg(feature = "octant")]
pub struct OctantEphemeris(/* private: File vsop87e, File elp82b, Option<File planetary> */);

#[cfg(feature = "octant")]
impl OctantEphemeris {
    /// Открывает `vsop87e.octant` и `elp82b.octant` из `data_dir`.
    /// Поддерживает Sun, Moon, Mercury..Neptune; Плутон не поддерживается.
    pub fn open(data_dir: impl AsRef<std::path::Path>) -> Result<Self, Error>;

    /// Дополнительно открывает `vsop2013.octant` (fetch-only данные IMCCE)
    /// и включает Pluto через VSOP2013 + барицентрическое Солнце VSOP87E.
    pub fn open_with_pluto(data_dir: impl AsRef<std::path::Path>) -> Result<Self, Error>;
}

#[cfg(feature = "octant")]
impl Ephemeris for OctantEphemeris { /* ... */ }
```

- `OctantEphemeris` не читает `OCTANT_DATA_DIR`/`OCTANT_*_FILE`; путь передаётся явно. `DataRoot::new` и `File::open` выполняют штатные проверки пути/симлинков Octant; ошибки маппятся в `DataError`.
- Адаптер всегда использует штатный режим проверки payload (`Verify::Payload`); `HeaderOnly` в v0.1 не выставляется. Обязательные файлы — `vsop87e.octant` и `elp82b.octant` в одном `data_dir`; отсутствие любого — `DataError::NotFound`.
- `open` не открывает `vsop2013.octant` (нет скрытого автоподхвата). `open_with_pluto` требует его наличия; без файла — ошибка, а не частично работающий движок.
- Для Луны в `state` используется `state_cartesian`; в `states_into`/`states_for_bodies_into` — цикл `state_cartesian` по датам (значения совпадают с одиночным вызовом). Fast-path через `state_batch` (сферические → Cartesian) допускается только после теста паритета и не меняет публичный контракт.
- `OctantEphemeris` реализует `Send + Sync`; внутри нет `unsafe`. Все временные `Dataset`/`Planetary` живут внутри вызова и не покидают его.

## 6. Время: календарь, зоны, неоднозначности, ΔT, LMT

### 6.1. Выбор библиотеки календаря и часовых поясов

Проверено на crates.io API 2026-12-16 и в документации Context7:

| Кандидат | Версия на 2026-12-16 | Лицензия | MSRV | Вывод |
|---|---|---|---|---|
| **`jiff`** | **1.1.1** | **Unlicense OR MIT** | **1.85** | **Выбран.** Совпадает с MSRV-ориентиром 1.85; есть явный API неоднозначности (`to_ambiguous_zoned_datetime().unambiguous()/earlier()/later()/compatible()`), встроенная tzdb (`tzdb-bundle-always`), гражданские даты с проверкой. |
| `chrono` + `chrono-tz` | 0.4.46 / 0.10.4 | MIT OR Apache-2.0 | 1.62 / 1.65 | Рабочая альтернатива, но неоднозначность разруливается вручную через `LocalResult`, а tzdb — отдельный генератор; оставляем как fallback, если Jiff заблокирует обновление. |
| `time` + `time-tz` | 0.3.55 / 4.1.1 | MIT OR Apache-2.0 / BSD-3-Clause | **1.88** / не указан | Отвергнут: `time` 0.3.55 требует Rust 1.88, что поднимает MSRV выше ориентира 1.85 (и выше MSRV Octant). |
| `tzdb` | 0.7.4 | Apache-2.0 | 1.81 | Низкоуровневая tzdb для `tz-rs`, не даёт civil-API; не нужен. |

Решение: `jiff = "=1.1.1"` в `genitura-time`, `default-features = false`, включаем `std` и `tzdb-bundle-always`, чтобы поведение не зависело от системного `/usr/share/zoneinfo` и `TZ`. Версия фиксируется точно, обновление — отдельной задачей с прогоном календарных тестов и записи версии tzdb в `ModelVersions.tzdb`. Jiff хранит диапазон лет `-9999..=9999`, что покрывает 1600–2400; Jiff использует пролептический григорианский календарь (ISO 8601), поэтому наша политика календаря совпадает с ним.

Политика календаря:
- Входные `CivilDateTime` — **только пролептический григорианский календарь**. Автоматического переключения на юлианский календарь по дате/региону нет (в v0.1 нет и отдельной утилиты юлианского календаря).
- Год `0` и отрицательные годы вне гарантированного диапазона; `CivilDateTime::new` допускает диапазон Jiff, но `NatalChart::build` отклоняет всё, чей TT вне `[1600, 2401)`.
- Секунда 60 не принимается; дробные секунды — только через явный наносекундный компонент.

### 6.2. Локальное время и неоднозначности

1. `TimeZone::Iana(TzId)` валидируется при создании через встроенную tzdb. `TZ` и системная tzdb игнорируются.
2. Разрешение `(CivilDateTime, TimeZone)` в `Moment`:
   - `Utc` — гражданское время трактуется как UTC (непрерывная шкала); до 1972-01-01 — как UT1 с предупреждением (см. 3.2);
   - `FixedOffset` — смещение в секундах восточнее UTC/UT1 (после 1972 — от UTC, до 1972 — от UT1, см. 3.2);
   - `Iana` — через `jiff` и встроенную tzdb; до 1972 смещение применяется к UT1 с предупреждением;
   - `Lmt` — локальное среднее время: `UT1 = local − longitude_east/15 часов`; `Observer` обязателен, долгота берётся из него; tzdb не используется, предупреждение pre-1972 не добавляется.
3. Неоднозначность:
   - fold: по умолчанию `Reject` → `TimeError::AmbiguousLocalTime { civil, zone, earlier_offset_seconds, later_offset_seconds }`; `FoldChoice::Earlier/Later` выбирает соответствующее повторение и пишет `ResolutionKind::FoldEarlier/FoldLater`;
   - gap: по умолчанию `Reject` → `TimeError::NonExistentLocalTime { civil, zone }`; `GapChoice::ShiftForward` сдвигает вперёд на длину разрыва (семантика Temporal compatible для gap) и пишет `GapShiftedForward`;
   - политики fold и gap независимы; нельзя «согласиться на всё» одним флагом без явного указания обеих осей.
4. Результат `TimeResolution` сохраняет `civil`, `zone`, `kind`, `utc_offset_seconds` (для IANA/fixed/UTC; для LMT — `None` или производное смещение, но семантика помечена `Lmt`).
5. Восходы/закаты и горизонтные события возвращают `JulianDate<Utc>`; локальная дата для пользователя — его ответственность (в v0.1 нет неявной конвертации события в зону).

### 6.3. Шкалы и ΔT

- `UTC → TT`: после 1972-01-01 — `TT = UTC + (TAI−UTC) + 32.184 с` по таблице високосных секунд; до 1972-01-01 — `TT = UT1 + ΔT`, где UT1 получен из локального времени вычитанием смещения зоны (см. 3.2; для `Lmt` это выполняется всегда). Граница 1972-01-01 проверяется тестом.
- `TT → TDB`: периодические члены (амплитуда ~1.7 мс); модель и коэффициенты — в `docs/conventions/astronomy.md`, реализация в `genitura-time`/`genitura-data`. Погрешность модели должна быть мала по сравнению с дискретностью JD (~40 мкс).
- `TT → UT1`: `UT1 = TT − ΔT`; `ΔT` из `genitura-data` (покрытие 1600–2400; источник и неопределённость на каждый сегмент). Для дат после последнего наблюдённого EOP используется модель; результат помечается `DeltaTSource::PolynomialModel` и `Warning::EstimatedDeltaT`.
- ΔT для 1600–2400 определена всегда (иначе `TimeError::DeltaTUnavailable`), но «определена» не значит «известна с секундной точностью»: для далёкого будущего неопределённость ΔT — главный ограничитель точности домов/Asc; это документируется и отражается в `DeltaT::uncertainty_seconds` и предупреждении.
- `Moment::tdb()` передаётся в `Ephemeris`; `Moment::ut1()` — в звёздное время/дома/LMT; `Moment::tt()` — в прецессию/нутацию/узлы. `Moment::utc()` — только для отображения/событий в UTC.

## 7. Астрономический слой: перечень преобразований и моделей

Все формулы, коэффициенты, порядок матриц и численные схемы — в `docs/conventions/astronomy.md`; здесь фиксируется состав, модель и ответственность.

### 7.1. Конвейер видимого положения тела

Вход: `Ephemeris` (барицентрические геометрические состояния, TDB), `Moment` (TT/TDB/UT1), `Observer` (опционально), тело.

1. **Сборка барицентрических состояний.** Для Солнца, Земли, планет — из сырых состояний движка. Луна: `r_bary(Moon) = r_bary(Earth) + r_geo(Moon)`; для движков, отдающих только EMB, используется `r_bary(Earth) = r_bary(EMB) − μ·r_geo(Moon)`, `μ = m_Moon/(m_Earth+m_Moon)`; `v_Earth = v_EMB − μ·v_geo(Moon)`. В v0.1 с Octant VSOP87E Земля уже есть, но преобразование EMB↔Earth реализовано в `genitura-astro` как единая функция и тестируется на согласованности Earth из VSOP87E против EMB (из VSOP87A) − μ·Moon с приведением к общему барицентру через Sun из VSOP87E (для будущих движков вроде VSOP2013).
2. **Световое время.** Для тела-цели решается `t_emit` (итеративно, до сходимости) относительно наблюдателя в `t_obs`: для планет/Солнца — по барицентрическим состояниям, для Луны — по геоцентрическому ELP; учитывается, что наблюдатель движется. Световое время Луны (~1.3 с) и планет обязательно; ошибка игнорирования — доли угловой секунды и больше. Для топоцентрического наблюдателя используется положение наблюдателя в момент приёма.
3. **Геоцентрическое/топоцентрическое направление.** `r = r_target(t_emit) − r_observer(t_obs)`; для топоцентрики `r_observer = r_Earth + r_site(WGS84, GAST/ERA, UT1)` с учётом высоты; параллакс возникает естественно. Для геоцентрического режима `r_observer = r_Earth`.
4. **Аберрация.** Специально-релятивистская формула по барицентрической скорости наблюдателя; для геоцентрики — годовая (скорость Земли), для топоцентрики — годовая + суточная (скорость вращения площадки). Скорость наблюдателя берётся из состояния Земли и, для топоцентрики, из вращения Земли (UT1).
5. **Frame bias и ориентация.** Переход от эклиптики J2000 (динамической) к ICRS/J2000-экватору: frame bias IAU 2006; далее прецессия IAU 2006 (P03) и нутация IAU 2000B (77 членов; запас по точности ~1 mas в 1995–2050, вне — контролируется калибровкой; если калибровка на 1600–2400 не уложится в допуск, допускается замена на IAU 2000A по отдельному решению, API не меняется). Средняя/истинная эклиптика даты: истинное наклонение эклиптики = среднее наклонение (IAU 2006) + нутация в наклонении; нутация в долготе даёт видимую точку равноденствия даты.
6. **Выход.** Видимая эклиптическая долгота/широта даты (тропическая), расстояние, скорость долготы. Для топоцентрики — то же после шага 3–5. `Motion` — по знаку скорости видимой геоцентрической долготы (раздел 3.6).
7. **Звёздное время.** GAST = GMST(UT1, IAU 2006) + уравнение равноденствий (нутация в долготе × cos истинного наклона эклиптики + комплементарные члены в пределах точности); местное звёздное время = GAST + восточная долгота наблюдателя. Используется для домов, Asc/MC, Vertex, топоцентрического вращения и горизонтных событий.

### 7.2. Явно выбранные модели и границы

| Компонент | Модель v0.1 | Примечание |
|---|---|---|
| Шкала времени эфемериды | TDB | TT→TDB периодические члены; UTC→TT по високосным секундам/ΔT |
| ΔT | `genitura-data`: наблюдённые EOP + историческая таблица + модель | Неопределённость и источник в `DeltaT`; предупреждение для модели |
| Frame bias | IAU 2006 | Один раз на границе J2000-экватор/ICRS |
| Прецессия | IAU 2006 (P03) | Не Lieske/IAU 1976 |
| Нутация | IAU 2000B (базовая) | Замена на 2000A — только по итогам калибровки, без изменения API |
| Наклон эклиптики | IAU 2006 mean + nutation in obliquity | Согласована с прецессией/нутацией |
| Аберрация | Специально-релятивистская | Годовая + суточная (topocentric) |
| Световое время | Итеративное решение | Планеты, Солнце, Луна; без «приближения одним шагом» по умолчанию |
| Гравитационное отклонение света | Не моделируется в v0.1 | Вклад максимален вблизи соединения с Солнцем; оценивается в калибровке и явно указывается как residual. Если вклад превышает утверждённый допуск, включается до релиза v0.1 без изменения API |
| Топоцентрика | WGS84 + GAST/ERA(UT1) | Polar motion не моделируется; высота над эллипсоидом учитывается |
| Звёздное время | IAU 2006 GMST/GAST | Аргумент — UT1; нутация — TT |
| Узлы | Mean: средние элементы; True: оскулирующий узел по состоянию Луны ELP | Mean — средняя эклиптика/равноденствие даты; True — с преобразованием в видимую эклиптику даты; точная политика нутации/аберрации для узлов фиксируется в `astronomy.md` и калибруется |
| Лилит | Средний апогей лунной орбиты (Mean Lilith) | По средним элементам; истинная Лилит — v0.2+ |
| Горизонт | Видимое топоцентрическое положение, стандартные пороги Sun/Moon по умолчанию; поиск событий в интервале | Восход/закат — пересечение высоты; circumpolar даёт пустой набор rise/set без ошибки |

### 7.3. Горизонтные события

- `horizontal_position` возвращает азимут (от севера, по часовой стрелке, `[0,360)`) и высоту (градусы) видимого топоцентрического центра тела; рефракция для этой функции не добавляется (геометрическая высота) — явно документируется; для восходов/закатов используется порог по умолчанию, включающий стандартную рефракцию и полудиаметр (для Солнца около −0.8333°, для Луны около +0.125° с учётом параллакса; точные значения — в `astronomy.md`).
- `horizon_events` ищет пересечения порога и верхние/нижние кульминации на интервале `(start, end]`, длина ≤ 366 суток; возвращает события в хронологическом порядке. Для полярного дня/ночи события rise/set отсутствуют (не ошибка); кульминации возвращаются, если определены. Поиск ограничен по числу итераций; отсутствие сходимости — `Error::Ephemeris/Backend` или `InputError`, но не бесконечный цикл.
- Для тел, отличных от Sun/Moon, порог по умолчанию — геометрический центр на горизонте (0°), если `HorizonOptions` не задаёт иное. Явно заданный порог применяется без рефракции.

## 8. Дома и полярные случаи

### 8.1. Контракт

- Вход: `Moment` (TT/UT1), `Observer`, `Zodiac`, `HouseOptions { system, fallback }`. Геометрия считается в тропической эклиптике даты; затем все долготы (boundaries и madhyas) поворачиваются на `−ayanamsha` для сидерического зодиака. Для WholeSign границы в выбранном зодиаке — `0°, 30°, …` выбранного зодиака (эквивалентно тропическим `0° + ayanamsha + k·30°`).
- `Houses::system()` возвращает **фактическую** систему (после fallback); запрошенная система доступна в `ChartOptions`/предупреждении.
- Дом точки определяется по `boundaries` half-open; `madhyas` на размещение не влияют (они нужны для отображения/Шрипати/производных).
- Точные формулы каждой системы, включая соглашения о нумерации (Asc = начало 1-го дома, MC = начало 10-го дома) и о том, какие системы определены при каких широтах, — в `docs/conventions/astronomy.md`. Контракт API от этого не зависит.

### 8.2. Системы и полярные случаи

| Система | Первичная величина | Определённость/поведение |
|---|---|---|
| `WholeSign` | Границы — начала знаков выбранного зодиака | Определена для всех `abs(lat) < 90°` |
| `EqualAsc` | Границы — от Asc через 30° | Определена для всех `abs(lat) < 90°` |
| `EqualMc` | Границы — от MC через 30° | Определена для всех `abs(lat) < 90°` |
| `Porphyry` | Границы — трисекция квадрантов Asc/MC | Определена для всех `abs(lat) < 90°` |
| `Alcabitius` | Границы — по дугам прямого восхождения | Определена для всех `abs(lat) < 90°` (вырождение у полюсов исключено проверкой широты) |
| `Placidus` | Границы — по суточным дугам | Может быть не определена/вырождена в высоких широтах и при circumpolar-случаях; при неудаче — `HouseError::{UndefinedAtLatitude, DegenerateGeometry}` |
| `Koch` | Границы — по системе Плацидуса (обратная задача) | Не определена в высоких широтах аналогично Placidus |
| `Regiomontanus` | Границы — деление небесного экватора | Определена для `abs(lat) < 90°`; вырожденные случаи — `DegenerateGeometry` |
| `Campanus` | Границы — деление первого вертикала | Определена для `abs(lat) < 90°`; вырожденные случаи — `DegenerateGeometry` |
| `Sripati` | **Мадхья** — трисекция квадрантов (как в Porphyry); границы — середины между соседними мадхья | Определена для всех `abs(lat) < 90°` |

Политика fallback:
- По умолчанию `HouseFallback::Error`: любая неопределённость/вырождение → `Error::House(HouseError::UndefinedAtLatitude { .. })` или `DegenerateGeometry { .. }`. Никакого автоматического перехода на другую систему и никакого «NaN в результате».
- Пользователь может явно выбрать `HouseFallback::Porphyry` или `HouseFallback::WholeSign`. Если requested-система не определена, она заменяется только на явно выбранную fallback-систему, `Houses::system()` возвращает фактическую, добавляется `Warning::HouseFallback { requested, used, reason }`. Если определена сама requested-система, fallback не применяется.
- Если после вычисления инварианты `Houses` нарушены (нестрогий порядок границ, мадхья вне дома, не-конечные значения), система считается не давшей корректный дом: при `HouseFallback::Error` возвращается `HouseError::DegenerateGeometry`, при явном fallback выполняется переход на выбранную систему с предупреждением. Частично невалидный `Houses` не возвращается никогда.
- Широты `±90°` отклоняются ещё в `Observer::new`; для широт, близких к полюсу, дома определены только если конкретная формула даёт валидные инварианты.
- Шрипати: `madhyas[i]` — результат трисекции квадрантов (первичен); `boundaries[i] = midpoint_on_ecliptic(madhyas[i−1], madhyas[i])`. При тестах проверяется, что `boundaries` Шрипати не совпадают с `boundaries` Porphyry (это разные системы), и что `madhyas` лежат внутри своих домов.

## 9. Производительность, батчи и SIMD

### 9.1. Горячие пути и батчи

- **Сырой слой.** Основной батч — `Ephemeris::states_for_bodies_into(bodies, times, out)` (дата-мажорно); для одного тела — `states_into`. Обе функции не аллоцируют и пишут в слайс вызывающего. Адаптер Octant использует его батчевые методы (`vsop87e::Dataset::states_into`, `planetary::Planetary::state_batch`); для Луны — `state_cartesian` в цикле (ограничение API Octant, см. 5.3) с возможным проверенным fast-path.
- **Астрономический слой.** `genitura-astro` обрабатывает батч дат/карт: прецессия, нутация, аберрация, топоцентрические преобразования, звёздное время, дома, айанамши. Входные и выходные буферы — срезы; внутренние промежуточные векторы минимизируются; для батча выделяется один рабочий буфер на вызов, не на элемент.
- **Высокий уровень.** `NatalChart::batch(ephemeris, births, options)`: один проход по сырым состояниям для всех рождений и нужных тел, затем батчевые/векторизованные преобразования, затем сборка `NatalChart` для каждого рождения. Порядок результатов совпадает с порядком `births`; ошибка батча — без частичного возврата (все проверки валидности до создания результатов). Одиночный `NatalChart::builder` использует те же функции на батче из одного элемента.
- Аллокации: в горячем цикле `Ephemeris` — ноль; `NatalChart` неизбежно владеет `Vec` позиций/аспектов; `Positions`/аспекты резервируются заранее. `rayon` (feature `parallel`) распараллеливает батч по рождениям/диапазонам дат при `len >= 64`; результат детерминирован (порядок сохраняется, каждый слот считается тем же ядром, что и последовательно); глобальный пул `rayon` не конфигурируется. Вложенный параллелизм с Octant `parallel` не возникает, так как Octant `parallel` выключен.
- Численные допущения: `f64`; накопление сумм в фиксированном порядке; SIMD-ядро может использовать FMA и иной порядок суммирования только в пределах тестового паритета.

### 9.2. Runtime-dispatch SIMD (`genitura-kernels`)

- Ядра применяются к нашим батчевым преобразованиям (sin/cos для аргументов домов/углов, 3×3 вращения, векторная алгебра аберрации/топоцентрики, арифметика долгот/аспектов), а **не** к сериям Octant: серии Octant уже векторизованы внутри `octant-series` (AVX2+FMA / SSE4.1 / scalar), и дублировать их нельзя.
- Три уровня:
  1. `Avx2Fma` — 4×`f64` (256 бит), доступен при `avx2 && fma`;
  2. `Sse2`/`Sse41` — 2×`f64` (128 бит), SSE2 как базовый x86_64-уровень, SSE4.1 при наличии;
  3. `Scalar` — переносимый Rust-код без интринсиков; эталон для тестов паритета.
  На не-x86_64 в v0.1 — только `Scalar` (NEON и др. — вне v0.1).
- Выбор ядра: чистая функция `select_tier(CpuCaps { avx2, fma, sse41, sse2 }, force_scalar) -> Tier`; определяется один раз на верхнеуровневый вызов/`KernelSet` и передаётся явно, без глобального изменяемого состояния. `force-scalar` (Cargo feature) заставляет выбирать `Scalar`, но SIMD-код остаётся скомпилированным и проверяемым линтером (как в Octant). Детект возможностей — `std::is_x86_feature_detected!`; вызов `#[target_feature]`-функций возможен только после проверки.
- **Изоляция `unsafe`.** Workspace: `unsafe_code = "deny"`. Единственный файл с `#[allow(unsafe_code)]` в нашем коде — `genitura-kernels/src/x86_64.rs` (интринсики и `#[target_feature]`-обёртки); все остальные крейты — `#![forbid(unsafe_code)]`. Публичные/крейтовые обёртки ядер безопасны; сырые указатели и `unsafe` не выходят за файл. `vendor/octant` имеет собственный allowlist Octant и не изменяется.
- Границы применимости: AVX2-путь проверяется на AVX2-хосте (CI-раннер с AVX2), SSE2/SSE4.1 — на x86_64-раннерах, scalar — везде через `force-scalar`; логика выбора покрывается юнит-тестами с синтетическими `CpuCaps` (включая отсутствие AVX2/FMA/SSE4.1). Нельзя запускать AVX2-инструкции на неподдерживаемом CPU; тесты ядер, требующие AVX2, помечаются и пропускаются при отсутствии поддержки.
- Паритет ядер: результаты SIMD и scalar сравниваются не бит-в-бит, а с жёсткими тестовыми допусками (например, ≤1e-9° по долготе и ≤1e-10 относительно по расстоянию для одного и того же входа); конкретные числа фиксируются в тестах `genitura-kernels` и не заменяют калибровочные допуски. Эталон для отладки — scalar-путь.

### 9.3. Cargo-фичи

| Фича | По умолчанию | Действие |
|---|---|---|
| `std` | да | Обязательна в v0.1; при выключенной — `compile_error!` с понятным текстом (no_std не поддерживается). |
| `octant` | да | Подключает `genitura-octant` и `genitura::OctantEphemeris`. Без неё библиотека работает с пользовательским `Ephemeris`. |
| `simd` | да | Компилирует x86_64 SIMD-ядра и runtime-dispatch в `genitura-kernels`. Без неё — только scalar. |
| `force-scalar` | нет | Не выбирать SIMD во время выполнения (SIMD-код остаётся скомпилированным для проверки). |
| `parallel` | нет | `rayon` для батчей (`len >= 64`); не включает `parallel` в Octant. |
| `serde` | нет | `Serialize`/`Deserialize` публичных типов данных с валидацией. |

`default = ["std", "octant", "simd"]`. Комбинации фич для CI: `default`; `--no-default-features --features std` (без Octant и SIMD, синтетический движок); `std,octant,simd,force-scalar`; `std,octant,simd,parallel`; `std,octant,simd,serde`; `std,serde`. `octant` без `simd`/с `simd` должен собираться; `simd` не требует `parallel`.

## 10. Тестирование, калибровка и приёмка

### 10.1. Уровни

1. **Юнит-тесты инвариантов** (в каждом крейте): нормализация `[0,360)`/`[-180,180)`, `-0.0`, границы знаков/деканов/терм, `HouseNumber`, half-open дома, порядок границ/мадхья, `PointSet`, `Aspect`-сортировка, `serde` round-trip и отклонение некорректного JSON.
2. **Свойства/фаззинг-лайк** (детерминированные property-тесты в CI): для любых конечных долгот/дат/батчей нет паник, результат конечен или типизированная ошибка; `house_of` согласован с границами; `batch == single`; SIMD == scalar в допуске. Отдельный `cargo-fuzz`-таргет (nightly, вне стабильного CI) для парсеров/входов (`CivilDateTime`, `TzId`, `FixedOffset`, `serde`, batch lengths/overflow).
3. **Контрактные тесты адаптера**: сравнение сырых `OctantEphemeris` с прямыми вызовами Octant (те же данные) для всех поддерживаемых тел и эпох; проверка `BarycentricState` (единицы AU, скорость AU/сутки, конечность), `OutOfValidity`/`UnsupportedBody`/`LengthMismatch`, атомарность `out` при ошибках, `batch == single`, `Send + Sync`, отсутствие Octant-типов в публичном API (compile/doctest).
4. **Оракульные тесты** (эталоны):
   - время: IERS leap seconds/EOP, SOFA/ERFA-эталоны для UTC/TT/TDB/UT1, GAST/GMST; DST-переходы (`America/New_York` 2024-03-10 gap и 2024-11-03 fold, `Europe/Moscow` исторические смены), LMT, граница 1972;
   - дома/углы/звёздное время: опубликованные примеры и Swiss Ephemeris/Astro.com как вторичный оракул (`swe_houses_ex` и т. п.), SOFA/ERFA для промежуточных величин;
   - видимые положения: JPL Horizons (DE440/DE441) для гео-/топоцентрических видимых эклиптических координат даты на сетке 1600–2400; для Солнца/Луны/планет; отдельные точки у границ, високосные дни, ретроградности, высокие широты;
   - айанамши/узлы/Лилит: Swiss Ephemeris и/или Индийский астрономический эфемеридный ежегодник (IAE) — как внешний оракул; 
   - таблицы деканов/терм: фикстуры с границами 0/10/20/30 и всеми термами.
   Внешние оракулы используются **только для получения эталонных значений** (скриптами вне runtime); их код/AGPL-данные не линкуются и не поставляются. Зафиксированные эталонные наборы (даты/значения/версия оракула/hash) лежат в тестовых фикстурах с provenance.
5. **Сквозные тесты фасада**: `BirthData → NatalChart` для контрольных дат/мест (включая полярные и околополярные, отрицательные долготы, сидерические карты, Шрипати, fallback), проверка `warnings()`/`provenance()`/`ayanamsha()`/эквивалентности `batch == single`.

### 10.2. Калибровка и допуски

- Калибровочный прогон: сетка эпох (например, каждые 10–20 лет 1600–2400 + границы, равноденствия/солнцестояния, високосные дни, даты ретроградности, несколько широт/долгот) × тела × режимы (гео/топо, тропик/сидерик) против утверждённых оракулов. Результат — отчёт `docs/calibration/v0.1.md` (или машинночитаемая таблица рядом с тестами) с max/RMS по каждой категории и явными слепыми зонами.
- **Допуски не назначаются этим ADR.** До калибровки тесты используют временные (заведомо широкие) пороги, чтобы обнаруживать грубые ошибки; release-гейт v0.1 использует утверждённую таблицу допусков (по категориям: видимая долгота/широта планет и Луны, топоцентрика, углы/дома, звёздное время, айанамша, ΔT, события горизонта). Ориентир — единицы угловых секунд; итоговые значения и способ проверки (max или p99 + max) утверждает Архитектор/Оркестратор по отчёту.
- Калибровка также решает, достаточно ли IAU 2000B или нужна IAU 2000A, и уточняет политику узлов/Лилит (mean/true frame). Изменение модели после калибровки требует повторного прогона и записи в ADR/CHANGELOG.
- Критерий приёмки: все категории в утверждённых пределах на всей сетке; отсутствие «слепых зон», где ошибка не измерена; расхождения на границах 1600/2400 и высоких широтах описаны явно.

### 10.3. CI-гейты

- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` (для внутренних крейтов; `vendor/octant` исключён из workspace).
- Матрица сборки/тестов: default; минимальная `std`; `force-scalar`; `parallel`; `serde`; комбинации из 9.3. `cargo test --workspace --all-features` и без фич, doctests фасада, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`.
- MSRV: `cargo +1.85 check -p genitura` (или `cargo check` на toolchain 1.85); основной toolchain — stable 1.100.1 (pin в `rust-toolchain.toml`), edition 2024.
- Проверка запрета `unsafe`: `#![forbid(unsafe_code)]` во всех крейтах, кроме `genitura-kernels`, и CI-скрипт, проверяющий, что `unsafe`/`allow(unsafe_code)` встречается только в `genitura-kernels/src/x86_64.rs` (и в vendor Octant, который не сканируется как наш код).
- `cargo-deny` (лицензии/уязвимости/источники) и запрет данных в пакетах (аналог `check-crate-contents.sh`); `Cargo.lock` закоммичен.
- Калибровочные тесты с утверждёнными допусками — обязательный гейт релиза; до калибровки — smoke-тесты с маркировкой.
- Бенчмарки (criterion) — отдельная job на выделенном/стабильном раннере: single chart, batch, scalar vs AVX2/SSE, адаптер Octant; регрессия >10% относительно baseline требует разбора, но не блокирует PR на шумном общем CI (порог и частота фиксируются в `docs/conventions/`/CI-политике).
- `cargo-fuzz` — отдельная nightly job по расписанию/вручную; в стабильном CI — детерминированные property-тесты и smoke-корпус (без данных IMCCE).

## 11. Безопасность, лицензии и данные

### 11.1. Threat model (кратко)

| Актив | Угроза | Мера | Остаточный риск |
|---|---|---|---|
| Публичное API/память | Некорректный вход (NaN, переполнение длин, экстремальные даты) → паника/UB | Типизированные конструкторы, `Result`, проверки длин/диапазонов до записи, fuzz/property-тесты; `unsafe` только в аудируемом SIMD-файле | Ошибка в ручной проверке; покрытие не исчерпывающее |
| SIMD | Запуск неподдерживаемой инструкции / UB в интринсиках | Runtime CPUID-проверка, изоляция `unsafe` в одном файле, scalar-эталон, тесты веток | Ошибка компилятора/микроархитектуры; вне модели |
| Данные эфемерид | Повреждённый/подменённый контейнер, path traversal, symlink, TOCTOU | Штатный загрузчик Octant: `DataRoot`, allowlist имён, `mmap` read-only, SHA-256 payload по умолчанию, проверки `fstat`; мы не включаем `HeaderOnly` | Локальный атакующий с правом записи в data-dir до открытия; `SIGBUS` при усечении mmap (требуется immutable data-dir); Octant-парсер — внешняя граница доверия, покрыт fuzz Octant |
| Часовые пояса/календарь | Некорректные/враждебные строки, гигантские диапазоны | Валидация имён через встроенную tzdb, `jiff`, лимит интервала горизонта 366 суток, ограничение итераций | Историческая/будущая неточность tzdb (не безопасность, а корректность) |
| Данные/licensing | Случайная поставка IMCCE VSOP2013/TOP2013 или перелицензирование | Данные Octant только в data-dir пользователя; `vsop2013.octant` не входит в репозиторий/крейт; CI-проверка содержимого; NOTICE/PROVENANCE | Правовая неопределённость upstream VSOP87/ELP (risk acceptance Octant) |
| Supply chain | Вредоносная/уязвимая зависимость | Минимум зависимостей (`jiff`, опционально `rayon`, `serde`; Octant), точные версии в workspace/Cargo.lock, `cargo-deny`, без сети в runtime | Компрометация crates.io/тулчейна вне модели |

Вне модели: атакующий с теми же правами, что и процесс; сетевые атаки (сети нет); побочные каналы; астрономическая точность как vuln (баги точности — обычные issue).

### 11.2. Работа с данными и внешними каталогами

- `genitura` не содержит и не скачивает эфемеридные данные. Пользователь передаёт `data_dir` с `vsop87e.octant` и `elp82b.octant` (и опционально `vsop2013.octant` для Плутона). В v0.1 адаптер не читает `OCTANT_DATA_DIR`/`OCTANT_*_FILE`; путь только явный.
- Data-dir должен быть локальным и неизменяемым на время работы (требование mmap/TOCTOU Octant); это документируется в README и `DataError`-подсказках. `HeaderOnly` не используется.
- Тестовый data-dir собирается из `vendor/octant/data/vsop87/octant/vsop87e.octant` и `vendor/octant/data/elp82b/octant/elp82b.octant` во временный каталог (оба файла в одном корне); тесты не зависят от переменных окружения.
- `vsop2013.octant` и любые VSOP2013/VSOP2010/TOP2013/TOP2010 данные не коммитятся, не попадают в `.crate` и релизный архив; `open_with_pluto` лишь открывает локально предоставленный пользователем файл под ответственность пользователя (условия IMCCE).

### 11.3. Что можно вшивать в репозиторий/крейты

| Данные | Решение | Условия |
|---|---|---|
| Код и таблицы `genitura` | Вшиваются | MIT OR Apache-2.0; заголовки лицензий |
| Сгенерированные численные таблицы (ΔT, нутация/прецессия, якоря айанамш, деканы/термины) | Вшиваются после генерации `xtask` | Только из опубликованных математических/астрономических источников; файл `PROVENANCE` (источник, метод, дата, версия, SHA-256); не копировать таблицы из AGPL/закрытых программ (Swiss Ephemeris и т. п.) без лицензии; генератор и проверка воспроизводимости в репозитории |
| `tzdb` | Через зависимость `jiff` (`jiff-tzdb`) | Не перелицензируется; лицензия зависимости проверяется `cargo-deny`; версия фиксируется |
| Данные VSOP87/ELP2000-82B | Только в `vendor/octant` (тесты/исследование), не в `.crate` | Сохранять `NOTICE`, `PROVENANCE`, `SHA256SUMS`; не перелицензировать; риск-принятие Octant (public-domain treatment без явной лицензии) наследуется, не скрывается |
| Данные VSOP2013/TOP2013 | Не вшиваются | Только локальный data-dir пользователя; без письменного разрешения IMCCE — не распространять |
| Внешние оракульные данные (JPL Horizons, Swiss Ephemeris, IAE) | Только компактные эталонные фикстуры с provenance | Проверить условия использования; для Swiss Ephemeris — не включать код/таблицы, только независимо полученные эталонные значения, если это допустимо; окончательно — Q3 |

## 12. Дорожная карта v0.1, зависимости и владение файлами

### 12.1. Подэтапы

| Этап | Содержание | Зависит от | Критерии выхода |
|---|---|---|---|
| **M0. Каркас и контракты** | Workspace, `Cargo.toml`/lints/`rust-toolchain.toml`; `genitura-core`: единицы, типы тел/точек/домов/аспектов, `Error`/`Warning`/`Provenance`, `ChartOptions`; скелеты `genitura-ephemeris`, `genitura-astro`, `genitura-kernels`, `genitura-chart`, `genitura`; CI-скелет; тестовая фикстура data-dir; `xtask`-заглушки. | — | `cargo check --workspace`; clippy/fmt; compile-time тесты инвариантов; API-эскиз раздела 4 зафиксирован в коде (без алгоритмов). |
| **M1. Время (этап 1)** | `genitura-time`: `CivilDateTime`, `TzId`/`TimeZone`, `AmbiguityPolicy`, `jiff`-адаптер, ΔT-таблица, UTC/TT/TDB/UT1, `Moment`, LMT, политика 1600–2400; `genitura-data` ΔT + tzdb-версия; тесты DST/gap/fold/1972/ΔT. | M0 | Все календарные тесты и оракульные тесты времени зелёные; предупреждения/ошибки по контракту; `Moment` покрыт property-тестами. |
| **M2. Сырой слой (этап 2a)** | `genitura-ephemeris`: трейт/типы/ошибки; `genitura-octant`: `OctantEphemeris::{open, open_with_pluto}`, маппинг тел/единиц/фреймов, батчи, маппинг ошибок, `BodyInfo`; тесты адаптера и паритета; тест отсутствия Octant-типов в фасаде. | M0 | Контрактные тесты адаптера зелёные; `batch == single`; ошибки/атомарность; `Send + Sync`; без изменений в vendor. |
| **M3. Астрономия (этап 2b)** | `genitura-astro`: frame bias, прецессия/нутация/наклон эклиптики, световое время, аберрация, гео-/топоцентрика, звёздное время, EMB↔Earth, узлы, средняя Лилит, горизонт; `genitura-kernels` (scalar + SIMD-ветки, dispatch); оракульные тесты положений/углов/событий. | M0, M1 (для `Moment`), M2 (для `&dyn Ephemeris`; можно параллельно с M2 на синтетическом движке) | Оракульные тесты в утверждённых/временных допусках; scalar/SIMD паритет; тесты полярных/топоцентрических случаев; `horizontal_position`/`horizon_events`. |
| **M4. Зодиак, айанамши, таблицы (этап 3)** | `genitura-data`: якоря айанамш, деканы, термины, таблицы прецессии/нутации; `genitura-astro`: `ayanamsha_value`, проекция зодиака; `genitura-chart`: lookup `decan_at`/`term_at`; тесты границ/оракулов. | M0; для интеграции — M3 | Значения айанамш в утверждённых допусках на сетке; граничные тесты деканов/терм; проекция зодиака едина для позиций/домов. |
| **M5. Дома и точки (этап 4a)** | `genitura-astro::houses`: все системы, границы/мадхья, Шрипати, полярные случаи/fallback; `genitura-chart`: углы, жребии, `Positions`, `Aspects`, `NatalChart` builder/accessors/batch. | M1, M3, M4 | Оракульные тесты домов (включая Шрипати/полярные/fallback); инварианты `Houses`; golden-карты; batch; предупреждения. |
| **M6. Стабилизация и релиз** | `serde`, полный `Error`/`Warning` аудит, fuzz-корпус, бенчмарки, README/примеры, NOTICE/PROVENANCE, калибровочный отчёт и утверждённая таблица допусков, релизный чек-лист. | M5 | DoD: fmt/clippy/docs/тесты/фичи/MSRV/deny/unsafe-скан; калибровка утверждена; версия 0.1.0; тег/коммит(ы). |

Параллельность: после M0 M1 (время), M2 (адаптер) и M3 на синтетическом движке могут идти одновременно; M4 можно начинать после M0 (таблицы/чистые функции) и интегрировать после M3. M5 стартует после M3/M4; `genitura-chart` подключает готовые части по мере их появления, но финальный builder — после M5-компонентов.

### 12.2. Владение файлами и параллельная работа

| Область/файлы | Владелец на время этапа | Правило |
|---|---|---|
| `Cargo.toml` корня, `rust-toolchain.toml`, `Cargo.lock`, `genitura/Cargo.toml`, `genitura/src/lib.rs` (реэкспорты), CI-конфиги | Интегратор (Оркестратор/назначенный разработчик) | Только через интеграционные PR; остальные не редактируют напрямую. |
| `genitura-core/**` (типы/ошибки/предупреждения) | Владелец контрактов (M0) | После M0 — изменения только через ревью Архитектора; аддитивные варианты ошибок/предупреждений согласуются. |
| `genitura-time/**`, `genitura-data/src/delta_t*` | Разработчик времени (M1) | Не трогает `genitura-astro/**`. |
| `genitura-ephemeris/**`, `genitura-octant/**` | Разработчик адаптера (M2) | `vendor/octant/**` — read-only для всех. |
| `genitura-astro/{precession,nutation,aberration,light_time,topocentric,sidereal,nodes,horizon}.rs`, `genitura-kernels/**` | Разработчик астрономии/ядер (M3) | Ядра — только в `genitura-kernels/src/x86_64.rs`; `genitura-astro` без `unsafe`. |
| `genitura-data/**` (генераты), `xtask/**` | Владелец данных/калибровки | Генераты не редактируются вручную; изменения — через `xtask` и обновление provenance. |
| `genitura-astro/houses/**`, `genitura-chart/**` | Разработчик домов/карт (M5) | Дома и `NatalChart` пишутся после фиксации контрактов; общие `genitura-chart/src/lib.rs` — один владелец. |
| `genitura-testkit/**`, тестовые фикстуры/эталоны | Владелец тестов/калибровки | Оракульные фикстуры с provenance; не смешивать с runtime-кодом. |
| `docs/adr/**` | Архитектор | ADR-правки — только через новый ADR/обновление статуса; `docs/conventions/**` не трогаем. |

Правила: один владелец на файл в одно время; `genitura-core` и корневые `Cargo.toml` меняются последовательно; новые варианты ошибок/предупреждений добавляются через отдельный интеграционный шаг, чтобы не конфликтовать в параллельных ветках; `vendor/octant` не изменяется никогда.

## 13. Принятые решения, открытые вопросы и риски

### 13.1. Принятые решения (обязательны для v0.1)

- **D1.** Workspace из крейтов раздела 2; единственный публичный API — фасад `genitura`; внутренние крейты `publish = false`; вопрос публикации фасада в v0.1 — Q6 (по умолчанию не публикуется).
- **D2.** `vendor/octant` (6b6d58b) не изменяется; доступ только через `genitura-octant`; фичи Octant — `std, mmap, simd, vsop87e, elp2000, planetary`, без `parallel/system`.
- **D3.** Сырой контракт `Ephemeris`: барицентрическая геометрия в эклиптике J2000, AU/AU·сут⁻¹, TDB; световое время, аберрация, прецессия/нутация, топоцентрика и звёздное время — в `genitura-astro`; трейт `Send + Sync`, батчи дата-мажорные, валидация до записи.
- **D4.** Встроенный движок v0.1: VSOP87E + ELP2000-82B; Солнце, Луна, Меркурий–Нептун; Плутон — только `OctantEphemeris::open_with_pluto` и локальный fetch-only `vsop2013.octant`; Хирон и истинная Лилит в v0.1 не поддерживаются. Набор точек по умолчанию — без Плутона.
- **D5.** Календарь — пролептический григорианский; tz — `jiff 1.1.1` (Unlicense OR MIT, MSRV 1.85) с `tzdb-bundle-always`; `TZ`/системная tzdb не читаются. `TimeZone::{Utc, FixedOffset, Iana, Lmt}`; неоднозначность по умолчанию — ошибка; fold/gap выбираются независимо; LMT — по долготе наблюдателя.
- **D6.** Шкалы: `Moment` в UTC/TT/TDB/UT1; ΔT — таблично-модельная с источником/неопределённостью; до 1972 гражданское время `Utc`/`FixedOffset`/`Iana` трактуется через UT1+ΔT с предупреждением; `Lmt` всегда через UT1+ΔT; после 1972 — UTC→TT по високосным секундам. Гарантированный диапазон — `[1600-01-01T00 TT, 2401-01-01T00 TT)`; вне — ошибка.
- **D7.** Модели: frame bias IAU 2006, прецессия IAU 2006 (P03), нутация IAU 2000B (замена на 2000A только по калибровке), аберрация специально-релятивистская (годовая + суточная), световое время итеративное, топоцентрика WGS84 + GAST/ERA(UT1), без polar motion; гравитационное отклонение света не моделируется. Формулы — в `docs/conventions/astronomy.md`.
- **D8.** Единицы: публично градусы, внутри радианы; сильные типы долгот/широт; нормализация `[0,360)`/`[-180,180)`; `-0.0` устраняется. Ретроградность — по знаку скорости видимой геоцентрической долготы, без `Stationary`.
- **D9.** Зодиак — единый поворот `−ayanamsha` для всех долгот (позиции, углы, жребии, дома); дома считаются в тропической геометрии и проецируются; WholeSign — от начал знаков выбранного зодиака. Готовая карта привязана к выбранному зодиаку; смена зодиака — новый расчёт.
- **D10.** Дома: `Houses` разделяет `boundaries` (начала) и `madhyas` (центры); half-open принадлежность; Шрипати первично задаёт мадхья, границы — середины между мадхья; fallback только явный (`Error` по умолчанию, `Porphyry`/`WholeSign` опционально) с предупреждением; полюса `±90°` отклоняются.
- **D11.** v0.1 поддерживает системы: WholeSign, EqualAsc, EqualMc, Porphyry, Alcabitius, Placidus, Koch, Regiomontanus, Campanus, Sripati; аспекты — пять мажорных; жребии — Fortune и Spirit; деканы — халдейские; термины — египетские и птолемеевы. `ChartOptions::default()` — тропический зодиак, Placidus, `HouseFallback::Error`, `PositionFrame::ApparentGeocentric`, `PointSet::default_chart()`, `AspectOptions::major()`.
- **D12.** API: `Error`/`Warning` без глобалов и логов; `#[non_exhaustive]` для расширяемых enum; `ChartOptions`/builder с приватными полями; `serde` опционален и валидирует инварианты при десериализации; вывод без лайфтаймов.
- **D13.** Производительность: `f64`; батчи с первого дня; runtime SIMD AVX2+FMA → SSE2/SSE4.1 → scalar; scalar — эталон; `unsafe` только в `genitura-kernels/src/x86_64.rs`; `default = ["std","octant","simd"]`, `force-scalar`/`parallel`/`serde` — опции; `parallel` — rayon с порогом 64 и без настройки глобального пула.
- **D14.** Тестирование: оракулы внешние (JPL Horizons, SOFA/ERFA, Swiss Ephemeris/IAE как вторичные), допуски утверждаются после калибровки; до этого — временные широкие пороги; CI-гейты и fuzz/бенчи по разделу 10.
- **D15.** Данные: эфемеридные данные не вшиваются в `genitura`; VSOP2013/TOP2013 — только локально; вшиваются лишь собственные сгенерированные таблицы с provenance; Octant `NOTICE`/`PROVENANCE` сохраняются при распространении vendor-данных.

### 13.2. Открытые вопросы (требуют решения до соответствующего этапа)

| # | Вопрос | Почему важен | Рекомендация | Срок |
|---|---|---|---|---|
| **Q1** | Подтвердить D4 или изменить: должен ли Плутон входить в набор по умолчанию для v0.1? Его нет в VSOP87E; VSOP2013 — fetch-only и с ограничениями IMCCE. | Влияет на UX и на то, будет ли типичная карта v0.1 без Плутона или потребует внешних данных. | Оставить `PointSet::default_chart()` без Плутона; `open_with_pluto` — явный opt-in с документацией по данным. Подтвердить до фиксации `PointSet` (M0). | До M0 (влияние на M5) |
| **Q2** | Подтвердить исключение Хирона и истинной Лилит из v0.1; нужны ли они в v0.2 и из какого источника? | Octant не даёт Хирона; истинная Лилит требует оскулирующей модели и калибровки. | Исключить из v0.1; Хирон — только с отдельным движком/данными в будущем; истинную Лилит вернуть к обсуждению в v0.2. | До M0 |
| **Q3** | Утвердить оракулы, их версии и итоговую таблицу допусков; можно ли хранить в тестах эталонные значения Swiss Ephemeris (AGPL) как данные? | Без этого нельзя закрыть приёмку точности; лицензионный риск фикстур. | JPL Horizons (DE440/DE441) — основной для положений; SOFA/ERFA — для времени/прецессии/нутации; Swiss Ephemeris/IAE — вторичные для астрологических продуктов; фикстуры — только числовые эталоны с provenance и юридической проверкой. | До M3-калибровки |
| **Q4** | Подтвердить якорные значения и модель айанамш (Lahiri и др.) и эталон (IAE vs Swiss Ephemeris). | Разные программы дают расхождения в секунды дуги из-за прецессии/якорей. | Зафиксировать в `genitura-data` + `docs/conventions/astronomy.md`; Лахири — модель по умолчанию для сидерических примеров; калибровка по утверждённому эталону. | До M4 |
| **Q5** | Подтвердить список домов v0.1, определение Шрипати (мадхья = трисекция квадрантов, границы — середины) и дефолтную систему/политику fallback. | Это предметный контракт, влияющий на API и тесты. | Принять D10–D11; Placidus по умолчанию, `HouseFallback::Error`; Шрипати — как в 8.2. | До M5 |
| **Q6** | Стратегия публикации: внутренние крейты `publish = false`, а для crates.io нужны опубликованные зависимости. Публиковать v0.1 в crates.io? | Влияет на упаковку и semver-обязательства. | В v0.1 не публиковать (workspace/репозиторий); перед первой публикацией либо опубликовать внутренние крейты как «internal, no semver contract», либо собрать единый крейт. | До релиза v0.1 |
| **Q7** | Модель ΔT для 2026–2400 и политика предупреждений для далёкого будущего; достаточно ли «определено + EstimatedDeltaT» для «гарантированного диапазона»? | Неопределённость ΔT в будущем ограничивает точность Asc/домов; пользователь может ожидать arcsec-точность до 2400. | Принять документированную модель с неопределённостью и предупреждением; в документации явно разделить «диапазон определённости» и «диапазон точности»; конкретную модель/порог — утвердить в калибровке. | До M1 (таблица) и калибровки |
| **Q8** | Согласовать с владельцами `docs/conventions/**` формулы/константы (прецессия/нутация, дома, орбисы по умолчанию, пороги восходов, таблицы терм) и заморозить их до начала соответствующих этапов. | ADR намеренно не дублирует формулы; расхождение конвенций и кода — риск. | Назначить владельца `docs/conventions/astronomy.md`; для каждого этапа M1/M3/M4/M5 — ревью конвенций до кодирования; ADR ссылается на них как на источник формул. | До M1 и далее по этапам |

### 13.3. Риски

- **R1. Нестабильность Octant (pre-1.0).** API/формат данных могут измениться; vendor-снимок фиксирован, обновление требует адаптации `genitura-octant` и прогона контрактных/калибровочных тестов. Публичный API от этого не зависит (D2/D3).
- **R2. Плутон/Хирон и лицензии данных.** Без VSOP2013 Плутона нет; VSOP2013/TOP2013 нельзя распространять без разрешения IMCCE; Хирон недоступен. Продуктовые ожидания могут не совпасть с доступным набором (Q1/Q2).
- **R3. ΔT в далёком будущем.** Прогноз ΔT на 2100–2400 неопределён на десятки–сотни секунд, что даёт минуты дуги для Asc/домов; предупреждение `EstimatedDeltaT` и `uncertainty_seconds` обязательны, но не устраняют физическую неопределённость (Q7).
- **R4. Исторические и будущие часовые пояса.** IANA tzdb до 1970 и после последних правил содержит приближения; политика «ошибка на fold/gap» и предупреждение для pre-1972 снижают риск, но не заменяют явный ввод UTC/LMT/offset для спорных дат. Версия tzdb фиксируется в provenance.
- **R5. Расхождения айанамш и домов между школами/программами.** Разные якоря/прецессия/определения Шрипати дают секунды дуги и более; контракт D9/D10 и калибровка (Q3–Q5) обязательны.
- **R6. Лицензионная неопределённость VSOP87/ELP82B.** Octant принял риск «public domain без явной лицензии»; мы не перелицензируем данные и не вшиваем их в `.crate`, но при распространении data-dir/архивов необходимо сохранять NOTICE/PROVENANCE и проводить собственную юридическую оценку.
- **R7. Производительность адаптера Луны.** В Octant 0.1.0 нет Cartesian-батча для ELP; цикл `state_cartesian` может быть медленнее `state_batch`. Это не влияет на корректность; оптимизация — через проверенный fast-path или будущий API Octant.
- **R8. Упаковка/публикация.** `publish = false` внутренних крейтов и отсутствие данных в `.crate` означают, что v0.1 — workspace-дистрибутив; до crates.io нужна отдельная упаковочная стратегия (Q6).
- **R9. Численные различия SIMD/платформ и компиляторов.** FMA/порядок суммирования дают отличия в последних битах; тесты паритета и scalar-эталон обязательны, «бит-в-бит» не гарантируется.

---

*Конец ADR-0001. Изменения контракта после утверждения — только новым ADR со ссылкой на этот документ.*

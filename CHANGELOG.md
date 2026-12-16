# Changelog

Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/),
версии следуют [Semantic Versioning](https://semver.org/lang/ru/).

## [Unreleased]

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

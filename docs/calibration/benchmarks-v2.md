# Бенчмарки `genitura` v2: новые слои (минорные аспекты, жребии, гелиоцентрика, шодхана/пинда, сила, профекции, дирекции, возвраты)

- Статус: быстрый (quick) прогон **2026-12-19 UTC**; цифры ориентировочные,
  не являются SLA и не заменяют baseline на выделенном стабильном раннере
  (ADR-0001 §10.3). Старый отчёт `docs/calibration/benchmarks.md` не
  переписывался: его цифры относятся к прежнему набору групп и другому
  прогону, напрямую сравнивать абсолютные значения между отчётами нельзя.
- Область: только **новые** группы бенчмарков, добавленные к существующим
  файлам `crates/genitura/benches/{astro,chart,vedic,predictive}.rs`:
  гелиоцентрические положения, профили аспектов (`major`/`minor`/`all` и
  жребии), шодхана/пинда и движок силы, профекции, первичные дирекции,
  солнечный/лунный возвраты.
- Общий синтетический движок — `crates/genitura/benches/common/mod.rs`
  (круговые орбиты, без чтения файлов Octant).

## 1. Условия прогона

| Параметр | Значение |
|---|---|
| Дата | 2026-12-19 (UTC) |
| CPU | AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx, 4 ядра / 8 потоков (SMT), 1.4–3.7 GHz, boost включён, x86_64 |
| ОС / платформа | Linux x86_64 (видно 8 логических CPU) |
| Toolchain | `rustc 1.100.1 (20ddd0173 2026-11-25)`, `cargo 1.100.1 (3acc79c0 2026-11-05)` |
| Профиль | `bench` (release), criterion 0.7.0 |
| Режим | `--sample-size 10 --measurement-time 0.2 --warm-up-time 0.1` |
| Эфемерида | синтетический `Ephemeris` с круговыми орбитами (Sun…Neptune, без Pluto и без чтения файлов Octant) |
| Фичи | по умолчанию (`simd`, `octant`, `std`) |

Команды запускались **последовательно**, без параллельных bench-процессов
(кроме первого чернового прогона `astro`/`chart`, который был отброшен и
перемерен последовательно):

```sh
cargo bench -p genitura --no-run
cargo bench -p genitura --bench astro -- "astro/heliocentric" -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura --bench chart -- "chart/aspect_profiles" -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura --bench vedic -- "vedic/advanced" -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura --bench predictive -- "predictive/profections_directions" -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
cargo bench -p genitura --bench predictive -- "predictive/returns" -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
```

Быстрый режим (10 сэмплов) шумный: criterion отмечал 10–30% выбросов,
интервалы оценок широкие, у `of-date`-гелиоцентрики и `primary_directions`
разброс достигает десятков процентов. Ниже — точечные оценки и, в квадратных
скобках, интервалы `lower … upper` из вывода criterion. Для регрессионного
гейта нужен полноценный прогон на стабильном раннере; criterion сохраняет
baseline в `target/criterion` (не коммитится).

## 2. Гелиоцентрические положения (`benches/astro.rs`, группа `astro/heliocentric`)

8 моментов UTC с шагом 123.4 суток от J2000 × 8 тел (Луна, Меркурий…Нептун,
без Солнца). `single_mars_of_date_x8` — 8 одиночных вызовов
`heliocentric_position` для Марса в `TrueEclipticOfDate`; throughput для него
считан по 8 элементам.

| Бенчмарк | Время (оценка [интервал]) | Примечание |
|---|---:|---|
| `astro/heliocentric/batch_8_epochs_x_8_bodies_j2000` | **14.521 µs** [13.875; 15.248], 4.4075 M эл./с | 64 положения в `EclipticJ2000` |
| `astro/heliocentric/batch_8_epochs_x_8_bodies_of_date` | **6.8945 ms** [6.7961; 6.9934], 9.2828 K эл./с | 64 положения в `TrueEclipticOfDate`; criterion предупреждал, что 10 сэмплов не уложились в 200 мс (оценка 382.5 мс) |
| `astro/heliocentric/single_mars_of_date_x8` | **694.57 µs** [518.64; 793.33], 11.518 K эл./с | 8 одиночных вызовов; широкий интервал (шум/частоты CPU) |

Наблюдение: пакетный `TrueEclipticOfDate` в ~475× медленнее `EclipticJ2000`
(6.9 мс против 14.5 µs на 64 положения). Причина — производная матрицы
«J2000 → истинная эклиптика даты» (`frame_matrix_derivative`, центральная
разность по матрице прецессии–нутации) вычисляется в текущей реализации на
каждое тело×эпоху; для J2000 она не нужна. Это не регрессионный гейт, а
наблюдение для возможной оптимизации (кэш производной на эпоху).

## 3. Натальная карта: профили аспектов и жребии (`benches/chart.rs`, группа `chart/aspect_profiles`)

Одна и та же синтетическая карта: момент J2000 + 1234.5 суток, 51.5° с. ш.,
0° в. д., тропический зодиак, Placidus, набор точек по умолчанию; меняются
только `AspectOptions`. Жребии (`LotKind`, 7 точек) всегда присутствуют в
`Positions`; `*_with_lots` дополнительно включают их в расчёт аспектов
(`include_lots(true)`).

| Бенчмарк | Время (оценка [интервал]) | Примечание |
|---|---:|---|
| `chart/aspect_profiles/major` | **835.90 µs** [815.87; 873.93] | 5 мажорных аспектов, без углов/узлов/жребиев |
| `chart/aspect_profiles/minor` | **884.99 µs** [791.35; 1.0372 ms] | 6 минорных аспектов |
| `chart/aspect_profiles/all` | **942.56 µs** [901.61; 988.90] | все 11 аспектов |
| `chart/aspect_profiles/major_with_lots` | **975.77 µs** [874.42; 1.0881 ms] | мажорные + 7 жребиев в аспектах |
| `chart/aspect_profiles/all_with_lots` | **890.53 µs** [848.79; 943.60] | все 11 + 7 жребиев в аспектах |

Ограничения: 20–30% выбросов на части функций; разница между профилями в
этом быстром прогоне сравнима с шумом (например, `all_with_lots` точечно
ниже `all`). Для вывода о стоимости минорных аспектов/жребиев нужен
полноценный прогон с большим числом сэмплов. Абсолютные значения нельзя
сравнивать с `chart/compute_single` из `benchmarks.md` напрямую: другой
момент рождения и другой прогон/условия CPU.

## 4. Ведический слой: шодхана, пинда, движок силы (`benches/vedic.rs`, группа `vedic/advanced`)

Та же синтетическая сидерическая карта (Лахири, WholeSign, J2000 + 1234.5
суток, 51.5° с. ш., 0° в. д.), что и в `vedic.rs`. `shodhana_result` для
`shodhya_pinda*` подготовлен заранее с `ShodhanaOptions::new().with_pinda(true)`.

| Бенчмарк | Время (оценка [интервал]) |
|---|---:|
| `vedic/advanced/ashtakavarga_with_shodhana` | **3.8109 µs** [3.4601; 4.3492] |
| `vedic/advanced/ashtakavarga_with_shodhana_pinda` | **2.8590 µs** [2.6803; 3.0583] |
| `vedic/advanced/shodhya_pinda_sun` | **20.005 ns** [19.045; 21.096] |
| `vedic/advanced/shodhya_pindas` | **154.92 ns** [148.06; 161.30] |
| `vedic/advanced/graha_strength` | **125.54 ns** [121.96; 130.56] |
| `vedic/advanced/co_lord_strength` | **273.63 ns** [265.61; 293.68] |

Примечание: точечная оценка варианта с пиндой ниже варианта без пинды
(2.86 µs против 3.81 µs) — в пределах шума быстрого режима/прогрева;
`shodhya_pinda` для одной планеты — десятки наносекунд, для всех 7 — ~155 нс.

## 5. Западный прогнозный слой: профекции, дирекции, возвраты (`benches/predictive.rs`)

Натальная карта на синтетическом движке (J2000, 51.5° с. ш., 0° в. д.).
Профекции — на момент +30 тропических лет от рождения; первичные дирекции —
`PrimaryDirectionOptions::default()` (Найбод, предел 100 лет) и явный
Птолемей с пределом 361° (все 2×7 = 14 пар). Возвраты: `solar_return_after`
от цели «рождение + 350 суток» и `lunar_return` от цели «рождение + 20
суток», `ReturnOptions::new()` (допуск поиска корня 0.5 с).

| Бенчмарк | Время (оценка [интервал]) |
|---|---:|
| `predictive/profections_directions/annual_profection_30y` | **341.78 ns** [307.53; 368.19] |
| `predictive/profections_directions/monthly_profection_30y` | **470.20 ns** [436.58; 527.20] |
| `predictive/profections_directions/primary_directions_default` | **79.899 µs** [48.317; 107.12] |
| `predictive/profections_directions/primary_directions_ptolemy_all` | **48.261 µs** [44.866; 57.101] |
| `predictive/returns/solar_return_1y` | **2.4532 ms** [2.0981; 2.7475] |
| `predictive/returns/lunar_return_1m` | **1.3756 ms** [1.2822; 1.4952] |

Примечания:
- `primary_directions_default` и `primary_directions_ptolemy_all` имеют
  широкие интервалы/выбросы (20% high severe); разница между ними в быстром
  режиме недостоверна (у Птолемея с пределом 361° считается больше пар, но
  точечная оценка ниже из-за шума).
- Возвраты включают поиск корня (гибридные секущие/бисекция с допуском
  0.5 с) и построение полной `NatalChart` возврата, поэтому это миллисекунды,
  а не микросекунды; для сравнения — прежние `predictive/transit_chart` и
  прогрессии из `benchmarks.md` были ~25–39 µs.

## 6. Что не измерялось и ограничения

- **Не измерялось:** стоимость на реальных эфемеридах Octant (VSOP87E/
  ELP2000-82B/VSOP2013/TOP2013), загрузка контейнеров, а также бенчмарки
  `--features force-scalar`/`--features parallel` для новых групп (они
  проверяются сборкой/тестами, но не перемерялись в этом прогоне).
- **Шум:** быстрый режим с 10 сэмплами и 200 мс измерения годится для
  грубой ориентации и проверки, что новые бенчмарки собираются и работают;
  абсолютные значения зависят от CPU, частот (в прогоне масштабирование
  частот было ~73%), фоновой нагрузки и версии тулчейна. Не выдавать эти
  цифры за SLA.
- **CI:** по ADR §10.3 бенчмарки — отдельная job на выделенном/стабильном
  раннере; регрессия >10% относительно baseline требует разбора, но не
  блокирует PR на шумном общем CI.
- **Совместимость с прежними бенчмарками:** существующие группы
  `astro/nutations_iau2000b`, `astro/precession_nutation`,
  `astro/apparent_positions`, `chart/compute_single`, `chart/batch_100`,
  `vedic/*` (базовые), `predictive/transit_chart`,
  `predictive/secondary_progressions_30y`,
  `predictive/solar_arc_directions_30y` не изменялись и по-прежнему
  собираются (`cargo bench -p genitura --no-run`).

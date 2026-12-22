# Бенчмарки `genitura` v3: лунные backend'ы на реальных данных Octant v5/JPL

- Статус: быстрый (quick) прогон **2026-12-22 UTC**; цифры ориентировочные,
  не являются SLA и не заменяют baseline на выделенном стабильном раннере
  (ADR-0001 §10.3). Отчёты `docs/calibration/benchmarks.md` и
  `docs/calibration/benchmarks-v2.md` не переписывались: другие условия и
  другой набор групп, абсолютные значения между отчётами напрямую не
  сравниваются.
- Область: только новая группа из `crates/genitura/benches/moon_backends.rs`:
  сравнение лунных backend'ов `OctantEphemeris` (`ELP/MPP02 LLR` — дефолт,
  `ELP/MPP02 DE405`, `ELP2000-82B`) и численного `JplEphemeris` (DE440s).
- Данные: локальные контейнеры `local-data/octant/` (не входят в
  поставку): `vsop87e.octant`, `elpmpp02-llr.octant`,
  `elpmpp02-de405.octant`, `elp82b.octant`, `vsop2013.octant`,
  `top2013.octant`, `de440s.octant`. Если каталога или нужного контейнера
  нет, бенчмарк печатает `skipping ...` в stderr и завершается без падения;
  отсутствующие backend'ы просто исключаются из групп.

## 1. Условия прогона

| Параметр | Значение |
|---|---|
| Дата | 2026-12-22 UTC |
| CPU | AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx, 4 ядра / 8 потоков (SMT), 1.4–3.7 GHz, x86_64 |
| ОС / платформа | Linux x86_64 (CachyOS, ядро 7.3.9-1-cachyos-bore-lto) |
| Toolchain | `rustc 1.100.1 (20ddd0173 2026-11-25)`, `cargo 1.100.1 (3acc79c0 2026-11-05)` |
| Профиль | `bench` (release), criterion 0.7.0 |
| Фичи | default (`std`, `simd`, `octant`) + `jpl` |
| Режим | `--sample-size 10 --measurement-time 0.2 --warm-up-time 0.1` |
| Нагрузка на машине | общая машина: load average ~10–11, CPU scaling ~65–68%, параллельно работали другие сборки/индексатор; цифры шумные |
| Точка расчёта состояния | TDB JD `2451545.0 + 1234.5`; батчи: `+ i * 0.37` суток (`i = 0..N`) |
| Точка `apparent_position` | UTC JD `2451545.0 + 1234.5`, геоцентрически (`observer = None`), `Body::Moon` |
| Натальная карта | UTC JD `2451545.0 + 1234.5`, широта `51.5°`, долгота `0°`, `ChartOptions::default()` |

Команды:

```sh
cargo bench -p genitura --no-run
cargo bench -p genitura --features jpl --no-run
cargo bench -p genitura --features jpl --bench moon_backends --no-run
cargo bench -p genitura --features jpl --bench moon_backends -- \
  --sample-size 10 --measurement-time 0.2 --warm-up-time 0.1
```

Группа `JplEphemeris`/DE440s включается только при фиче `jpl`; без неё
бенчмарк собирается и измеряет только Octant-backend'ы.

Критерий предупреждал `Unable to complete 10 samples in 200.0ms` для
медленных функций (батчи 256, `apparent_position`, `NatalChart::compute`);
фактически число итераций/сэмплов там меньше 10, интервалы широкие.
В квадратных скобках ниже — интервалы `lower … upper` из вывода criterion.

## 2. Состояния Луны и батчи (`moon_backends/state`)

Одиночные `state(Body::Moon, t)` и `moon_geocentric_state(t)`, батчи
`states_into(Body::Moon, &times, &mut out)` для 64 и 256 моментов.
Throughput для одиночных — 1 элемент, для батчей — 64/256 элементов.

| Backend | Операция | Время (оценка [интервал]) | Throughput |
|---|---|---|---:|
| `octant_elp_mpp02_llr` (дефолт) | `state_moon` | **473.00 µs** [451.56; 493.15] | 2.1142 Kelem/s |
| `octant_elp_mpp02_llr` | `moon_geocentric_state` | **501.10 µs** [467.59; 535.60] | 1.9956 Kelem/s |
| `octant_elp_mpp02_llr` | `states_into_64` | **12.176 ms** [11.870; 12.515] | 5.2562 Kelem/s |
| `octant_elp_mpp02_llr` | `states_into_256` | **46.329 ms** [44.295; 49.543] | 5.5257 Kelem/s |
| `octant_elp_mpp02_de405` | `state_moon` | **490.69 µs** [461.81; 530.74] | 2.0380 Kelem/s |
| `octant_elp_mpp02_de405` | `moon_geocentric_state` | **481.84 µs** [453.62; 509.95] | 2.0754 Kelem/s |
| `octant_elp_mpp02_de405` | `states_into_64` | **12.552 ms** [12.029; 13.149] | 5.0988 Kelem/s |
| `octant_elp_mpp02_de405` | `states_into_256` | **47.352 ms** [46.336; 48.422] | 5.4064 Kelem/s |
| `octant_elp2000` | `state_moon` | **1.0503 ms** [883.50 µs; 1.2367 ms] | 952.09 elem/s |
| `octant_elp2000` | `moon_geocentric_state` | **687.19 µs** [666.90; 725.69] | 1.4552 Kelem/s |
| `octant_elp2000` | `states_into_64` | **11.462 ms** [10.616; 12.460] | 5.5837 Kelem/s |
| `octant_elp2000` | `states_into_256` | **42.188 ms** [40.088; 45.487] | 6.0681 Kelem/s |
| `jpl_de440s` | `state_moon` | **3.2837 ms** [3.2005; 3.4024] | 304.54 elem/s |
| `jpl_de440s` | `moon_geocentric_state` | **3.6973 ms** [3.4205; 3.9963] | 270.47 elem/s |
| `jpl_de440s` | `states_into_64` | **3.5761 ms** [3.3819; 3.8257] | 17.896 Kelem/s |
| `jpl_de440s` | `states_into_256` | **3.4777 ms** [3.3694; 3.6670] | 73.612 Kelem/s |

Наблюдения:
- `ELP/MPP02 LLR` (дефолт) и `ELP/MPP02 DE405` в одиночных вызовах и
  батчах практически неотличимы по стоимости (разница в пределах шума
  быстрого режима).
- `ELP2000-82B` в этой выборке имеет более широкий интервал у одиночного
  `state_moon` и немного быстрее в батчах 64/256; разница с ELP/MPP02
  сопоставима с шумом загрузки машины.
- У `OctantEphemeris` батч 64/256 даёт ~5.1–6.1 Kelem/s против ~2.0–2.1
  Kelem/s у одиночного вызова (батч окупает подготовку датасета).
- У `JplEphemeris` DE440s одиночные `state_moon`/`moon_geocentric_state`
  стоят ~3.3–3.7 ms, а батчи 64 и 256 — почти столько же (~3.5 ms):
  доминирует фиксированная стоимость вызова/загрузки SPK, а не число дат.
  На 256 датах throughput достигает ~73.6 Kelem/s (~13.6 µs/дата
  инкрементально).

## 3. Видимое положение Луны (`moon_backends/apparent_position`)

`apparent_position(&ephemeris, &moment, None, Body::Moon)` — включает
световое время, аберрацию, прецессию/нутацию и т. д. (астрономический
пайплайн `genitura-astro`).

| Backend | Время (оценка [интервал]) |
|---|---:|
| `octant_elp_mpp02_llr/moon` | **4.9050 ms** [4.6940; 5.0644] |
| `jpl_de440s/moon` | **40.453 ms** [39.348; 41.650] |

Наблюдение: на этой точке геоцентрическое видимое положение Луны через
дефолтный Octant (ELP/MPP02 LLR) примерно в 8× быстрее, чем через
`JplEphemeris` DE440s; для JPL сказывается стоимость каждого одиночного
`state`/`ephemeris()` вызова (~3.3 ms), который пайплайн светового времени
вызывает несколько раз.

## 4. Натальная карта (`moon_backends/natal_chart`)

`NatalChart::compute` с одинаковыми `BirthData` и `ChartOptions::default()`
на `OctantEphemeris` с дефолтной Луной ELP/MPP02 LLR и с
`MoonTheory::Elp2000` («новый дефолт vs старый»).

| Вариант Луны | Время (оценка [интервал]) |
|---|---:|
| `elp_mpp02_llr_default` | **858.93 ms** [837.36; 879.00] |
| `elp2000` | **992.69 ms** [896.13; 1.1311 s] |

Наблюдение: в этом быстром прогоне на загруженной машине интервалы
широкие (у `elp2000` верхняя граница 1.13 s), и разница между вариантами
не выходит за пределы шума/джиттера; для вывода о влиянии лунной теории на
полную карту нужен отдельный стабильный прогон. Абсолютное время карты
(~0.9–1.0 s) на реальных данных заметно выше синтетических бенчмарков
`chart/compute_single`: `NatalChart::compute` многократно вызывает
`apparent_position`/состояния реального эфемеридного движка, а одиночный
вызов `apparent_position` для Луны на Octant — ~4.9 ms.

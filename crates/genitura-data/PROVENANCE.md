# Происхождение данных `genitura-data` (M1)

## ΔT: историческая таблица S15.2020 (1500–2019)

- Источник: L. V. Morrison, F. R. Stephenson, C. Y. Hohenkerk, M. Zawilski,
  «Addendum 2020 to "Measurement of the Earth's rotation: 720 BC to AD 2015"»,
  *Proc. R. Soc. A* 477 (2021), 20200776, <https://doi.org/10.1098/rspa.2020.0776>.
- Файл коэффициентов: `Table-S15.2020.txt` (версия 2020, −720…2019),
  <https://raw.githubusercontent.com/skyfielders/python-skyfield/master/Table-S15.2020.txt>.
- Снято: 2026-12-16.
- SHA-256: `cfcb7dfcac62484f7175b3ca3831ca0345a79b806e8a3ef218093ffd19e5e723`.
- Метод: для `Y = year + fraction`, `t = (Y − K_i)/(K_{i+1} − K_i)`,
  `ΔT = a0 + a1 t + a2 t² + a3 t³` секунд. Включены строки 7–58
  (интервалы с 1500 по 2019).
- Код: `crates/genitura-data/src/delta_t.rs`, `S15_ROWS`, `evaluate_s15`.

## ΔT/UT1: наблюдаемая DUT1 = UT1 − UTC (1972–2026)

- Источник: IERS EOP Product Center (Paris Observatory), официальный ряд
  «EOP (IERS) 20 C04», файл `eopc04_IAU2000.62-now` (0h UTC, UT1−UTC,
  ITRF2020), <https://hpiers.obspm.fr/iers/eop/eopc04/eopc04_IAU2000.62-now>
  (описание: <https://hpiers.obspm.fr/iers/eop/eopc04/readme>).
- Сырой файл скачан во временный каталог и не коммитится.
- Дата снятия: 2026-12-16T21:30:35Z (UTC).
- SHA-256 исходного файла:
  `d6618bce0e1b54e77c16e6aacc2c3dda12354b129f47e27ba9efefee68bef96e`.
- Диапазон таблицы: 1972-01-01 (MJD 41317) — 2026-11-16 (MJD 61360),
  0h UTC; 1466 узлов.
- Сетка: каждые 15 суток от 1972-01-01, плюс 1 января и 1 июля каждого
  года, даты вступления високосных секунд и предшествующие сутки, плюс
  последняя точка. Значения C04 сохранены с 7 знаками (0.1 мкс).
- Формула в наблюдаемом сегменте:
  `UT1 = UTC + DUT1(t)`,
  `ΔT = 32.184 + (TAI−UTC) − DUT1(t)`, источник `ObservedEop`.
- Интерполяция: линейная по непрерывной величине
  `DUT1 − (TAI−UTC) = UT1 − TAI` с последующим прибавлением `TAI−UTC`
  запрошенного момента; скачок DUT1 на високосной секунде сохраняется.
  Максимальная ошибка относительно суточного ряда C04 на 1972–2026 —
  0.0041 с (RMS 0.0010 с).
- Неопределённость: `DUT1_UNCERTAINTY_SECONDS = 0.02` с — консервативно
  покрывает формальные ошибки C04 (≤ ~2 мс в начале 1970-х, < 1 мс
  позднее), интерполяцию и округление.
- Код: `crates/genitura-data/src/eop_dut1.rs`, `DUT1_TABLE`,
  `dut1_at_utc_jd`; в `genitura-time` — `scales::resolve_utc_after_1972`,
  `scales::resolve_lmt_after_1972`.

## ΔT: прогнозная кубическая экстраполяция (после 2026-11-16)

- Источник: F. R. Stephenson, L. V. Morrison, C. Y. Hohenkerk,
  «Measurement of the Earth's rotation: 720 BC to AD 2015»,
  *Proc. R. Soc. A* 472 (2016), 20160404,
  <https://doi.org/10.1098/rspa.2016.0404>.
- Опубликованная HMNAO кубическая формула (используется для прогноза):
  `B = Y − 2000`,
  `ΔT = 64 + (521/3000) B + B²/1250 + (121/30000000) B³` секунд.
- Область: в `genitura-time` применяется после последней точки таблицы
  EOP (2026-11-16 00:00 UTC) с предупреждением `EstimatedDeltaT` до конца
  гарантированного диапазона 2401-01-01 TT; UT1−UTC вне таблицы не
  используется.
- Код: `evaluate_smh2016_extrapolation`.

## Високосные секунды

- Источник: IANA `leap-seconds.list`,
  <https://data.iana.org/time-zones/data/leap-seconds.list>.
- Снято: 2026-12-16; SHA-256:
  `db5a895f16853b03bfc865e8d68f9fc8710ef1740e3400c701cd46a5bbbc3433`.
- Последняя запись: `TAI − UTC = 37 с` с 2017-01-01; новых секунд
  координации на 2026-12-16 не объявлено (IERS Bulletin C).
- Срок действия файла по комментарию: 2027-06-28 (`LEAP_SECONDS_EXPIRES`).
- Публичный домен (см. комментарий «COPYRIGHT STATUS OF THIS FILE» в файле).
- Код: `LEAP_SECONDS`, `tai_minus_utc_for_utc_jd`.

## Оценки неопределённости ΔT

- Округлённые оценки из таблицы погрешностей HMNAO/SMH
  (<http://astro.ukho.gov.uk/nao/lvm/>), транскрипция
  <https://github.com/ytliu0/DeltaT> (`DeltaT.py`, массив `eps_tab`).
- Для наблюдаемого сегмента 1972–2026 (IERS EOP C04) используется
  отдельная консервативная оценка 0.02 с (`DUT1_UNCERTAINTY_SECONDS`).
- Код: `UNCERTAINTY_TABLE`, `uncertainty_seconds`.

## Встроенная tzdb

- `jiff = 1.1.1` (Unlicense OR MIT) с `jiff-tzdb 1.0.0`,
  IANA tzdb версии `2026f`.
- Системная tzdb и переменная `TZ` не используются: `jiff` подключён с
  `default-features = false`, features `std` и `tzdb-bundle-always`.
- Код: `TZDB_VERSION`.

## Айанамши: якоря на J2000.0 TT (M4)

- Источник значений: `docs/conventions/astronomy.md` §4.2, таблица
  «J2000 TT mean» (Swiss Ephemeris 2.10.04, `swetest`, снято 2026-12-16;
  сверено с `pyswisseph` 2.10.03 на 2026-12-17). Значения воспроизведены
  по опубликованным определениям (IAE 1985/ICRC 1955–1956 для Лахири;
  B. V. Raman; K. S. Krishnamurti; Synetic Vernal Point для
  Фагана–Брэдли; Swami Sri Yukteswar, «The Holy Science»).
- Эпоха якоря: J2000.0 TT, JD 2451545.0 TT.
- Значения (средние, без нутации), градусы:
  - `Lahiri` (Swiss ID 1): 23°51′25.5324″ = 23.857092333333334;
  - `FaganBradley` (Swiss ID 0): 24°44′25.0799″ = 24.740299972222225;
  - `Raman` (Swiss ID 3): 22°24′38.8476″ = 22.410791;
  - `Krishnamurti` (Swiss ID 5): 23°45′36.8640″ = 23.76024;
  - `Yukteshwar` (Swiss ID 7): 22°28′43.6908″ = 22.478803.
- Код: `crates/genitura-data/src/ayanamsha.rs`, `AYANAMSHA_ANCHORS`,
  `ayanamsha_anchor`.
- Метод накопления (в `genitura-chart::ayanamsha`): средняя айанамша =
  якорь + прецессия в долготе от J2000 к дате по IAU 2006 (P03,
  традиционный метод: точка равноденствия даты прецессируется назад к
  J2000 и проецируется на среднюю эклиптику J2000); истинная айанамша =
  средняя + Δψ IAU 2000B. Таблицы/код Swiss не копируются; Swiss
  используется только как внешний численный оракул в тестах.

## Деканы и термины (M4)

- Халдейские деканы и египетские термины: `docs/conventions/astronomy.md`
  §6.6–6.7 (Ptolemy, *Tetrabiblos* I; Moira Lexicon; аль-Бируни
  §§449–451; сверка сумм: Сатурн 57°, Юпитер 79°, Марс 66°, Венера 82°,
  Меркурий 76°).
- Птолемеевы термины: редакция Гефестиона по D. Houlding, «The
  Transmission of Ptolemy's Terms», *Culture and Cosmos* (2007), Fig. 7,
  приведена в `docs/conventions/astronomy.md` §6.7.
- Снято: 2026-12-17. Границы целые, отрезки полуоткрытые `[start, end)`.
- Код: `crates/genitura-data/src/tables.rs`, `DECAN_RULERS`,
  `EGYPTIAN_TERMS`, `PTOLEMAIC_TERMS`.

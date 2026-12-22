# genitura-ffi

C ABI-обёртка библиотеки `genitura`: расчёт натальной карты по JSON-запросу.
Крейт собирается как `cdylib` (`libgenitura_ffi.so`/`.dylib`), `staticlib`
(`libgenitura_ffi.a`) и `rlib` (для Rust-тестов и встраивания).

## Сборка и фичи

```sh
cargo build -p genitura-ffi
cargo test -p genitura-ffi
cargo test -p genitura-ffi --no-default-features
cargo test -p genitura-ffi --no-default-features --features jpl
cargo test -p genitura-ffi --no-default-features --features octant
```

* `default = ["octant", "jpl"]` — включает адаптер `OctantEphemeris`
  (`octant`) и численный backend `JplEphemeris` (`jpl`). Запрос без
  `"numerical"` считается по контейнерам Octant, запрос с `"numerical"` — по
  численному контейнеру `.octant` (JPL DE / INPOP21a / EPM2021).
* `--no-default-features --features jpl` — только численный backend; запросы
  без `"numerical"` возвращают `octant_unavailable`.
* `--no-default-features --features octant` — только Octant; запросы с
  `"numerical"` возвращают `jpl_unavailable`.
* `--no-default-features` — сборка без обоих адаптеров. `genitura_version()`
  и валидация JSON работают; запрос с `"numerical"` возвращает
  `jpl_unavailable`, без `"numerical"` — `octant_unavailable` (после проверки
  наличия `data_dir`). Этот режим полезен для проверки ABI без эфемеридного
  движка.

Заголовок: [`include/genitura.h`](include/genitura.h).

## C ABI

```c
char *genitura_version(void);
char *genitura_natal_chart_json(const char *request_json);
void genitura_string_free(char *ptr);
```

* `genitura_version()` возвращает версию `genitura-ffi` строкой (владелец —
  вызывающий).
* `genitura_natal_chart_json()` принимает NUL-терминированную UTF-8 строку с
  JSON-запросом и возвращает NUL-терминированную UTF-8 строку с JSON-ответом
  (владелец — вызывающий). Для обычного вызова (включая `NULL`, ошибки и
  пойманную панику) возвращается ненулевой указатель на JSON; `NULL` возможен
  только при невозможности выделить строку.
* `genitura_string_free()` освобождает строку, полученную из любой из двух
  функций выше. `genitura_string_free(NULL)` — безопасный no-op.

### Владение и безопасность

* Каждую возвращённую строку нужно освободить ровно один раз через
  `genitura_string_free`. Повторное освобождение или освобождение чужого
  указателя — неопределённое поведение.
* `request_json == NULL` безопасен и даёт JSON-ошибку `null_pointer`.
* Невалидные байты UTF-8 в запросе дают JSON-ошибку `invalid_utf8`.
* Вся логика обёрнута в `catch_unwind`: паника в расчёте превращается в
  JSON-ошибку `panic`. При сборке с `panic=abort` паника завершит процесс.
* Нет глобального изменяемого состояния (`static mut`) и кэшей: вызовы
  независимы и потокобезопасны. Каждый поток-владелец освобождает свои
  указатели.
* `unsafe`-код локализован в этом крейте (см. `src/ffi.rs`), снабжён
  `// SAFETY:`-комментариями и разрешён только для этого крейта; в остальном
  workspace действует `unsafe_code = "deny"`.

## JSON-схема запроса (`schema_version = 1`)

```json
{
  "schema_version": 1,
  "birth": { "...": "BirthData JSON, schema_version = 1" },
  "data_dir": "/path/to/octant/data",
  "options": { "...": "ChartOptions JSON (необязательно)" },
  "use_vsop87_for_all_planets": false,
  "exclude_bodies": ["Pluto"],
  "planet_theories": {
    "Mercury": "vsop87",
    "Jupiter": "top2013"
  },
  "moon_theory": "elpmpp02_llr",
  "numerical": {
    "source": "de440s",
    "file": "de440s.octant"
  }
}
```

Поля:

| Поле | Обязательно | Описание |
|---|---|---|
| `schema_version` | да | Должно быть равно `1`. Иное значение → `unsupported_schema_version`. |
| `birth` | да | `BirthData` в serde-схеме `genitura` (`schema_version = 1`: `moment` + `observer`). |
| `data_dir` | да для расчёта | Каталог с контейнерами Octant. Отсутствие/пустая строка → `missing_data_dir`. |
| `options` | нет | `ChartOptions` в serde-схеме `genitura`; по умолчанию `ChartOptions::default()`. |
| `use_vsop87_for_all_planets` | нет | `true` — выбрать теорию `vsop87` для Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune. По умолчанию `false`. |
| `exclude_bodies` | нет | Массив имён `Body` (`"Sun"`, `"Moon"`, `"Mercury"`, …, `"Pluto"`), исключаемых из конфигурации Octant. |
| `planet_theories` | нет | Объект `Body → теория`: `"vsop87"`, `"vsop2010"`, `"vsop2013"`, `"top2013"`. |
| `moon_theory` | нет | Лунная теория: `"elpmpp02_llr"` (по умолчанию), `"elpmpp02_de405"`, `"elp2000"`; применяется через `OctantConfig::with_moon_theory`. Неизвестное значение → `invalid_request`. |
| `numerical` | нет | Объект `{"source": "<source>", "file": "<name>"?}` — выбрать численный backend вместо Octant. Поля: `source` (обязательно, строка из списка ниже) и `file` (только для `source: "named"`). Неизвестные поля внутри объекта запрещены. |

Неизвестные поля верхнего уровня запрещены (`deny_unknown_fields`).

### Выбор backend'а

**Без `numerical`** используется Octant (`OctantEphemeris::open_with_config`);
порядок применения конфигурации:

1. `OctantConfig::default()` (Moon — `elpmpp02_llr`, Mercury..Mars — VSOP2013,
   Jupiter..Pluto — TOP2013);
2. `use_vsop87_for_all_planets` (VSOP87 для Mercury..Neptune; Pluto не
   затрагивается, так как VSOP87 его не содержит);
3. `planet_theories` (явные переопределения; могут повторно включить планету);
4. `moon_theory` (выбор лунной теории; по умолчанию `elpmpp02_llr`);
5. `exclude_bodies` (исключение планет; имеет приоритет над предыдущими шагами).

**С `numerical`** открывается `JplEphemeris::open_source(data_dir, &source)`
(или `open_named(data_dir, file)` для `"named"`), а `OctantConfig` не
создаётся. Допустимые значения `numerical.source`:

| `source` | Файл в `data_dir` |
|---|---|
| `"jpl_de"` | `jpl_de.octant` (allowlist-загрузчик `JplEphemeris::open`) |
| `"de440s"` | `de440s.octant` |
| `"de440"` | `de440.octant` |
| `"de441"` | `de441.octant` |
| `"de442s"` | `de442s.octant` |
| `"de442"` | `de442.octant` |
| `"inpop21a"` | `inpop21a.octant` |
| `"epm2021"` | `epm2021.octant` |
| `"epm2021h"` | `epm2021h.octant` |
| `"named"` | файл из `numerical.file` (одиночное имя `.octant` в `data_dir`) |

Правила `numerical`:

* `file` обязателен для `source: "named"`; пустая строка, отсутствующее поле,
  пути (`../evil`, `/abs/path.octant`), не-`.octant` расширения и любые
  недопустимые имена отклоняются как `invalid_request` (валидация
  `JplEphemeris::open_named`, ошибки не эхоят введённое имя).
* Для остальных `source` поле `file` запрещено (`invalid_request`), даже если
  оно совпадает с каноническим именем файла.
* Неизвестный `source` → `invalid_request`.
* При наличии `numerical` поля Octant-конфигурации
  (`use_vsop87_for_all_planets`, `exclude_bodies`, `planet_theories`,
  `moon_theory`) должны отсутствовать или быть пустыми/`false`; иначе
  `invalid_request`, чтобы не создавать ложного впечатления, что они
  применяются. `birth`, `data_dir`, `options` работают как обычно.
* Отсутствующий/битый/несовпадающий по SHA-256 контейнер → `data_error`
  (сообщение санитизировано адаптером `genitura-jpl`, без путей).
* Если фича `jpl` выключена, запрос с `numerical` возвращает
  `jpl_unavailable`.

Примеры численных запросов (DE440s и INPOP21a):

```json
{
  "schema_version": 1,
  "birth": { "...": "..." },
  "data_dir": "/path/to/local-data/octant",
  "numerical": { "source": "de440s" }
}
```

```json
{
  "schema_version": 1,
  "birth": { "...": "..." },
  "data_dir": "/path/to/inpop-data",
  "numerical": { "source": "inpop21a" }
}
```

```json
{
  "schema_version": 1,
  "birth": { "...": "..." },
  "data_dir": "/path/to/data",
  "numerical": { "source": "named", "file": "de440s.octant" }
}
```

Для vendor-данных (`vsop87e.octant` + `elp82b.octant`) с явной старой лунной
теорией типичный запрос:

```json
{
  "schema_version": 1,
  "birth": { "...": "..." },
  "data_dir": "/path/to/data",
  "use_vsop87_for_all_planets": true,
  "exclude_bodies": ["Pluto"],
  "moon_theory": "elp2000"
}
```

Какие файлы нужны в `data_dir`:

* всегда `vsop87e.octant` и один лунный контейнер: по умолчанию
  `elpmpp02-llr.octant` (`moon_theory: "elpmpp02_llr"`),
  `elpmpp02-de405.octant` для `"elpmpp02_de405"` или `elp82b.octant` для
  `"elp2000"`;
* для конфигурации по умолчанию — также `vsop2013.octant` и `top2013.octant`;
* `vsop2010.octant` — только если выбрана теория `vsop2010`;
* `top2010.octant` — только если выбрана теория `top2010` (Jupiter..Pluto).

Для запросов с `numerical` в `data_dir` нужен только один контейнер,
соответствующий `source` (см. таблицу выше). Локальные данные репозитория
лежат в `local-data/octant/` (`de440s.octant`, `de440.octant`,
`jpl_de.octant`); `inpop21a.octant` и `epm2021.octant` могут отсутствовать.
Тесты с численными backend'ами пропускаются, если нужного файла нет;
INPOP21a можно указать через `GENITURA_TEST_INPOP21A_DIR` (каталог с
`inpop21a.octant`). Тяжёлый `epm2021h.octant` (~11 ГБ) не используется в
обычных тестах.

## JSON-схема ответа (`schema_version = 1`)

Успех:

```json
{
  "schema_version": 1,
  "ok": true,
  "chart": { "...": "NatalChart JSON, schema_version = 1" },
  "warnings": []
}
```

`warnings` — массив предупреждений `Warning` из `chart.warnings()` (тот же
набор, что и `chart.warnings`).

Ошибка:

```json
{
  "schema_version": 1,
  "ok": false,
  "error": {
    "kind": "invalid_request",
    "message": "invalid request: ..."
  }
}
```

Виды ошибок (`error.kind`):

| `kind` | Когда |
|---|---|
| `null_pointer` | `request_json == NULL`. |
| `invalid_utf8` | Байты запроса не являются валидным UTF-8. |
| `invalid_json` | Синтаксически невалидный JSON. |
| `invalid_request` | Неверная структура/поля запроса, неверные `birth`/`options`, конфигурация Octant или параметры `numerical` (неизвестный `source`, недопустимый/лишний `file`, конфликт с Octant-полями). |
| `unsupported_schema_version` | `schema_version` присутствует, но не равен `1`. |
| `missing_data_dir` | `data_dir` отсутствует или пуст. |
| `octant_unavailable` | Крейт собран без фичи `octant` (и запрос без `numerical`). |
| `jpl_unavailable` | Крейт собран без фичи `jpl`, а запрос содержит `numerical`. |
| `data_error` | Ошибка открытия/проверки контейнеров Octant или численного `.octant`-контейнера. |
| `calculation_error` | Ошибка расчёта карты (`genitura::Error`). |
| `serialization_error` | Не удалось сериализовать ответ (на практике недостижимо). |
| `panic` | Поймана паника при обработке запроса. |
| `internal_error` | Аварийный fallback при невозможности сформировать JSON. |

Сообщения не содержат путь `data_dir`; ошибки загрузки данных санитизированы
адаптерами Octant и `genitura-jpl` (имя файла из allowlist/краткая причина).

## Пример на C

```c
#include <stdio.h>
#include <stdlib.h>
#include "genitura.h"

int main(void) {
    char *version = genitura_version();
    printf("genitura-ffi %s\n", version);
    genitura_string_free(version);

    const char *request =
        "{"
        "\"schema_version\":1,"
        "\"data_dir\":\"/path/to/octant/data\","
        "\"birth\":{ ... },"
        "\"use_vsop87_for_all_planets\":true,"
        "\"exclude_bodies\":[\"Pluto\"]"
        "}";
    char *response = genitura_natal_chart_json(request);
    if (response == NULL) {
        fprintf(stderr, "out of memory\n");
        return 1;
    }
    puts(response);
    genitura_string_free(response);
    return 0;
}
```

Сборка с `cdylib`:

```sh
cc -std=c11 -Icrates/genitura-ffi/include app.c \
   -Ltarget/debug -lgenitura_ffi -Wl,-rpath,"$PWD/target/debug"
```

## Ограничения и гарантии

* Сеть не используется; переменные окружения (включая `OCTANT_DATA_DIR`) не
  читаются. Эфемериды берутся только из явно переданного `data_dir`.
* `data_dir` должен быть доверенным и неизменяемым: файлы отображаются/читаются
  как контейнеры данных; подмена или изменение файлов во время работы не
  поддерживается. Для `numerical` подходят только одиночные `.octant`-файлы
  внутри `data_dir` (без симлинков и путей); проверка SHA-256 выполняется при
  открытии, поэтому большие файлы (DE440/DE441/EPM2021H) открываются заметно
  дольше `de440s.octant`.
* Версия JSON-схемы — `1`; несовместимые изменения потребуют новой версии.
* `birth` и `options` используют serde-схемы `genitura`; для их формирования
  удобно сериализовать типы `BirthData`/`ChartOptions` из Rust или следовать
  документации `genitura` по serde.
* Ответ всегда JSON (кроме `NULL` только при невозможности выделить память);
  ошибки не бросаются через границу FFI.

## WASM

`genitura` (фасад) собирается под `wasm32-unknown-unknown` без встроенного
адаптера Octant:

```sh
cargo check -p genitura --target wasm32-unknown-unknown \
  --no-default-features --features std --locked
cargo check -p genitura --target wasm32-unknown-unknown \
  --no-default-features --features std,serde --locked
```

Проверено в CI для `--no-default-features --features std` и
`--no-default-features --features std,serde`. В WASM-сборке используйте
собственную реализацию трейта `Ephemeris` и передавайте её в функции
`genitura`; адаптер Octant (`octant`) ориентирован на файловую систему/mmap и
в браузерном WASM-окружении не поддерживается. C FFI-обёртка (`genitura-ffi`)
предназначена для нативных платформ.

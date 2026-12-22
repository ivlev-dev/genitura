# genitura-ffi

C ABI-обёртка библиотеки `genitura`: расчёт натальной карты по JSON-запросу.
Крейт собирается как `cdylib` (`libgenitura_ffi.so`/`.dylib`), `staticlib`
(`libgenitura_ffi.a`) и `rlib` (для Rust-тестов и встраивания).

## Сборка и фичи

```sh
cargo build -p genitura-ffi
cargo test -p genitura-ffi
cargo test -p genitura-ffi --no-default-features
```

* `default = ["octant"]` — включает адаптер `OctantEphemeris` и позволяет
  считать карту по `data_dir` с контейнерами Octant.
* `--no-default-features` — сборка без адаптера Octant. `genitura_version()`
  работает, запросы на расчёт карты возвращают JSON-ошибку
  `octant_unavailable` (после проверки наличия `data_dir`). Этот режим полезен
  для проверки ABI и валидации JSON без эфемеридного движка.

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
  "moon_theory": "elpmpp02_llr"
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

Неизвестные поля верхнего уровня запрещены (`deny_unknown_fields`).
Порядок применения конфигурации Octant:

1. `OctantConfig::default()` (Moon — `elpmpp02_llr`, Mercury..Mars — VSOP2013,
   Jupiter..Pluto — TOP2013);
2. `use_vsop87_for_all_planets` (VSOP87 для Mercury..Neptune; Pluto не
   затрагивается, так как VSOP87 его не содержит);
3. `planet_theories` (явные переопределения; могут повторно включить планету);
4. `moon_theory` (выбор лунной теории; по умолчанию `elpmpp02_llr`);
5. `exclude_bodies` (исключение планет; имеет приоритет над предыдущими шагами).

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
| `invalid_request` | Неверная структура/поля запроса, неверные `birth`/`options` или конфигурация Octant. |
| `unsupported_schema_version` | `schema_version` присутствует, но не равен `1`. |
| `missing_data_dir` | `data_dir` отсутствует или пуст. |
| `octant_unavailable` | Крейт собран без фичи `octant`. |
| `data_error` | Ошибка открытия/проверки контейнеров Octant. |
| `calculation_error` | Ошибка расчёта карты (`genitura::Error`). |
| `serialization_error` | Не удалось сериализовать ответ (на практике недостижимо). |
| `panic` | Поймана паника при обработке запроса. |
| `internal_error` | Аварийный fallback при невозможности сформировать JSON. |

Сообщения не содержат путь `data_dir`; ошибки загрузки данных санитизированы
адаптером Octant (имя файла/краткая причина).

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
  поддерживается.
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

#!/usr/bin/env bash
# Быстрый smoke-прогон всех fuzz-целей genitura (cargo-fuzz).
# Запускать из любого места; скрипт сам переходит в корень репозитория.
# Корпус копируется во временный каталог, исходный fuzz/corpus не меняется.
# LeakSanitizer включён: утечка Provenance (Box::leak) исправлена в 3464d1a,
# регрессия проверяется входом fuzz/regressions/serde_types_provenance_leak;
# подробности — в fuzz/README.md.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

RUNS="${RUNS:-1000}"
TARGETS=(
    civil_datetime
    tzid
    serde_birth_data
    serde_types
    serde_natal_chart
    serde_vedic
    serde_advanced
    ffi_json
)

if ! cargo +nightly fuzz --version >/dev/null 2>&1; then
    echo "cargo-fuzz не установлен: cargo install cargo-fuzz --locked" >&2
    exit 1
fi

cargo +nightly fuzz build

HOST="$(rustc +nightly -vV | sed -n 's/^host: //p')"
BIN_DIR="fuzz/target/${HOST}/release"
if [ ! -d "$BIN_DIR" ]; then
    echo "не найден каталог сборки ${BIN_DIR}" >&2
    exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
cp -r fuzz/corpus "$TMP_DIR/corpus"
mkdir -p "$TMP_DIR/artifacts"

for target in "${TARGETS[@]}"; do
    echo "==> ${target} (-runs=${RUNS})"
    ASAN_OPTIONS=detect_leaks=1 \
        "${BIN_DIR}/${target}" \
        -detect_leaks=1 \
        -runs="${RUNS}" \
        -artifact_prefix="${TMP_DIR}/artifacts/${target}-" \
        "${TMP_DIR}/corpus/${target}"
done

echo "fuzz smoke OK"

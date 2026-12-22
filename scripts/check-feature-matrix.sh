#!/usr/bin/env bash
# Проверка форматирования, clippy, документации и матрицы Cargo-фич genitura.
# Запускать из корня репозитория (скрипт сам переходит в корень).
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

run() {
    echo
    echo "==> $*"
    "$@"
}

run cargo fmt --all -- --check

run cargo clippy --workspace --all-targets --locked -- -D warnings
run cargo clippy -p genitura --features serde,parallel,jpl --all-targets --locked -- -D warnings

run cargo check --workspace --locked

echo
echo "==> test: default (без GENITURA_TEST_DATA_DIR; real-data тесты пропускаются)"
run cargo test --workspace --locked

run cargo test -p genitura --features serde --locked
run cargo test -p genitura --features serde --test extensions_v8 --locked
run cargo test -p genitura-vedic --features serde --locked
run cargo test -p genitura-predictive --features serde --locked

run cargo test -p genitura --features parallel --test parallel_batch --locked
run cargo test -p genitura --features parallel --locked

run cargo check -p genitura --no-default-features --features std --locked
run cargo test -p genitura --no-default-features --features std --tests --locked
run cargo test -p genitura --no-default-features --features std,serde --test serde --locked
run cargo test -p genitura --no-default-features --features std,serde --test serde_vedic_predictive --locked

run cargo test -p genitura-kernels --features force-scalar --locked
run cargo test -p genitura-astro --features force-scalar --locked
run cargo test -p genitura --features force-scalar --locked

run cargo check -p genitura --features jpl --all-targets --locked
run cargo check -p genitura --no-default-features --features std,jpl --locked
run cargo test -p genitura-jpl --locked
run cargo test -p genitura --features jpl --test extensions_v7 --locked
run cargo test -p genitura --features serde,jpl --test extensions_v7 --locked
run cargo test -p genitura --features jpl --test extensions_v8 --locked
run cargo test -p genitura --features serde,jpl --test extensions_v8 --locked
run cargo test -p genitura --test extensions_v9 --locked
run cargo test -p genitura --features jpl --test extensions_v9 --locked
run cargo test -p genitura --features serde,jpl --test extensions_v9 --locked
run cargo test -p genitura --test properties --features serde,jpl --locked

run cargo test -p genitura-ffi --locked
run cargo test -p genitura-ffi --no-default-features --locked
run cargo test -p genitura-ffi --no-default-features --features octant --locked
run cargo test -p genitura-ffi --no-default-features --features jpl --locked
run cargo build -p genitura-ffi --locked

if command -v rustup >/dev/null 2>&1 \
    && rustup target list --installed 2>/dev/null | grep -qx 'wasm32-unknown-unknown'; then
    run cargo check -p genitura --target wasm32-unknown-unknown --no-default-features --features std --locked
    run cargo check -p genitura --target wasm32-unknown-unknown --no-default-features --features std,serde --locked
else
    echo
    echo "==> skip WASM check: rustup target wasm32-unknown-unknown не установлен"
fi

echo
echo "==> RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps --locked"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

if command -v rustup >/dev/null 2>&1 && rustup toolchain list 2>/dev/null | grep -qE '^1\.85\.0(-|$)'; then
    run cargo +1.85.0 check --workspace --locked
else
    echo
    echo "==> skip MSRV check: rustup toolchain 1.85.0 не установлен"
fi

echo
echo "Feature matrix OK"

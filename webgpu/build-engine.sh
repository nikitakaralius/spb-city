#!/bin/sh
# build-engine.sh <куда>: собирает движок игры, его берёт игра по ссылке ?gpu.
set -e
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-target}
cargo build --release --locked -p engine --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" "$target/wasm32-unknown-unknown/release/engine.wasm"

#!/bin/sh
# build.sh <куда>: собирает движок и страницу замера, кладёт рядом город и шейдеры.
set -e
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-target}
cargo build --release --locked -p renderer --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" "$target/wasm32-unknown-unknown/release/renderer.wasm"
../client/node_modules/.bin/esbuild ../client/webgpu/main.ts --bundle --format=esm --minify --outdir="$out" --log-level=warning
cp ../client/webgpu/index.html ../client/webgpu/page.css data/city.bin.gz data/materials.json "$out"

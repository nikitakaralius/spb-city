#!/bin/bash
# web.sh [--dev] [--serve]: собирает игру для браузера в game/dist-web
#   --dev    быстро, для работы: без сквозной оптимизации и сжатия, с именами функций; игра тяжелее и медленнее
#   --serve  ещё и раздаёт её на своём порту (PORT, обычно 5199)
set -euo pipefail
profile=web serve=
for word in "$@"; do
  case "$word" in
    --dev) profile=web-dev ;;
    --serve) serve=1 ;;
    *) echo "web.sh не знает $word"; exit 1 ;;
  esac
done
cd "$(dirname "$0")/.."
source tools/env.sh
export PATH="$PATH:$HOME/Developer/spb-city-rust-agents/targets/tools/bin"
dist="$PWD/dist-web"
# то, что Rust уже кладёт в wasm; остального часть браузеров ещё не знает
features="--enable-bulk-memory --enable-bulk-memory-opt --enable-call-indirect-overlong --enable-multivalue --enable-mutable-globals --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext"
wasm="$CARGO_TARGET_DIR/wasm32-unknown-unknown/$profile/app.wasm"

cargo rustc --profile "$profile" -p app --lib --crate-type cdylib --target wasm32-unknown-unknown
rm -rf "$dist"
mkdir -p "$dist/data/roads"
[ $profile = web ] || NAMES=1
wasm-bindgen "$wasm" --target web --no-typescript --out-name spb ${NAMES:+--keep-debug} --out-dir "$dist"
if [ $profile = web-dev ]; then
  :
elif command -v wasm-opt >/dev/null; then
  wasm-opt -O3 $features ${NAMES:+-g} "$dist/spb_bg.wasm" -o "$dist/spb.small" && mv "$dist/spb.small" "$dist/spb_bg.wasm"
else
  echo "wasm-opt не найден, игра будет чуть тяжелее: cargo install wasm-opt"
fi

cp web/worker.js web/start.js "$dist"
cp ../client/data/city.bin "$dist/data/"
cp ../client/data/roads/routes.json "$dist/data/roads/"
cp -R ../client/models ../client/sounds "$dist"
cp ../client/page/hero-22073f62.webp "$dist/hero-wide.webp"
cp ../client/page/hero-p-43266833.webp "$dist/hero-tall.webp"
node tools/web-pack.ts "$dist" $profile
[ -z "$serve" ] || exec node tools/web-serve.ts

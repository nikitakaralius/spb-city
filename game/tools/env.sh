# source game/tools/env.sh: пути к инструментам и своя папка сборки для каждой рабочей копии
root="$(git rev-parse --show-toplevel)"
export PATH="$HOME/Developer/spb-city-webgpu-target/tools/bin:/opt/homebrew/opt/rustup/bin:$PATH"
export CARGO_TARGET_DIR="$HOME/Developer/spb-city-rust-agents/targets/$(basename "$root")"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"

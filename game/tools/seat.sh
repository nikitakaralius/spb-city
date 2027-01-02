#!/bin/bash
# seat.sh имя: своя рабочая копия и ветка rust-<имя> поверх rust, печатает путь
set -euo pipefail
home="$HOME/Developer/spb-city-rust"
seat="$HOME/Developer/spb-city-rust-agents/$1"
if [ ! -d "$seat" ]; then
  mkdir -p "$(dirname "$seat")"
  git -C "$home" worktree add -q -B "rust-$1" "$seat" rust
  ln -s "$HOME/Developer/spb-city-jet/client/node_modules" "$seat/client/node_modules"
fi
echo "$seat"

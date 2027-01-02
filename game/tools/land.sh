#!/bin/bash
# land.sh "сообщение": закоммитить своё, встать поверх rust, проверить сборку и отдать в rust
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
source game/tools/env.sh
git add game
git diff --cached --quiet || git commit -q -m "$1" -m "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
lock="$(git rev-parse --git-common-dir)/rust-land.lock"
tries=0
until mkdir "$lock" 2>/dev/null; do
  tries=$((tries + 1)); [ $tries -lt 180 ] || { echo "Очередь занята: $lock"; exit 1; }
  sleep 2
done
trap 'rmdir "$lock"' EXIT
git rebase -q rust || { git rebase --abort; echo "Конфликт с rust: git rebase rust, разобрать и повторить"; exit 1; }
(cd game && cargo check -q --workspace --all-targets)
git push -q . HEAD:rust
git push -q origin rust
echo "отдано: $(git log -1 --format='%h %s')"

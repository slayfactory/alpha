#!/usr/bin/env bash
# TK-742: сборка приложения «Сделки» (React + shadcn/ui + Tailwind + lightweight-charts) на Софии (node 18; ПК владельца и srv без node — AGENTS.md «Машины»).
#   bash tools/p42/trades-app/build.sh
# Исходники → свой каталог сборки /root/tk742-build/run-<время>-<pid> на Софии (TK-776 M1: две сборки разом не затирают друг другу src) → tsc --noEmit → vite build → dist/ рядом со скриптом:
#   trades.js, trades.css, funnel.*, ctor.*, LICENSE-lightweight-charts.txt (Apache-2.0, NOTICE). Каталог dist не в git; publish.sh кладёт его на srv в <страница>/trades-app/.
# node_modules — общий в /root/tk742-build (ссылка из каталога сборки): `npm ci` там под замком (flock -x), только если package-lock.json другой; сборки держат замок общим (flock -s).
# Нет package-lock.json — `npm install`, файл возвращается сюда.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
H=root@13.140.29.171
D=/root/tk742-build
R=$D/run-$(date +%s)-$$
ssh "${KEY[@]}" "$H" "mkdir -p $R && find $D -maxdepth 1 -name 'run-*' -mmin +180 -exec rm -rf {} +"
# TK-764: BUILD_SHA=<SHA> — исходники ровно из git (publish.sh), без — рабочее дерево; в dist/BUILD_TREE — хэш дерева trades-app (publish.sh не пересобирает тот же)
if [ -n "${BUILD_SHA:-}" ]; then git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$BUILD_SHA:tools/p42/trades-app" | ssh "${KEY[@]}" "$H" "cd $R && tar -x"
else tar -c --exclude=node_modules --exclude=dist . | ssh "${KEY[@]}" "$H" "cd $R && tar -x"; fi
if [ -f package-lock.json ]; then INST="npm ci --no-audit --no-fund"; else INST="npm install --no-audit --no-fund"; fi
ssh "${KEY[@]}" "$H" "cat > $R/.build.sh" <<EOF
set -e
cd $R
exec 9>$D/.lock
flock -x 9
if [ ! -d $D/node_modules ] || [ ! -f package-lock.json ] || ! cmp -s package-lock.json $D/package-lock.json; then
  cp package.json $D/ && { [ -f package-lock.json ] && cp package-lock.json $D/ || rm -f $D/package-lock.json; }
  (cd $D && $INST)
  [ -f package-lock.json ] || cp $D/package-lock.json .
fi
flock -s 9
rm -rf node_modules && ln -s $D/node_modules node_modules
npm run typecheck && npm run build && npm run build:funnel && npm run build:ctor
cp node_modules/lightweight-charts/LICENSE dist/LICENSE-lightweight-charts.txt
EOF
ssh "${KEY[@]}" "$H" "set -o pipefail; systemd-run --quiet --wait --pipe --nice=19 -p MemoryMax=3G -p WorkingDirectory=$R -E PATH=/usr/local/bin:/usr/bin:/bin -E HOME=/root bash $R/.build.sh 2>&1 | tail -25"
rm -rf dist && mkdir dist
ssh "${KEY[@]}" "$H" "cd $R/dist && tar -c ." | tar -x -C dist
[ -z "${BUILD_SHA:-}" ] || git rev-parse "$BUILD_SHA:tools/p42/trades-app" > dist/BUILD_TREE
[ -f package-lock.json ] || ssh "${KEY[@]}" "$H" "cat $R/package-lock.json" > package-lock.json
ssh "${KEY[@]}" "$H" "rm -rf $R"
ls -l dist

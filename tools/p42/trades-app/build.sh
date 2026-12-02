#!/usr/bin/env bash
# TK-742: build of the «Trades» app (React + shadcn/ui + Tailwind + lightweight-charts) on Sofia (node 18; the owner's PC and srv have no node — AGENTS.md «Machines»).
#   bash tools/p42/trades-app/build.sh
# Sources → their own build directory /root/tk742-build/run-<time>-<pid> on Sofia (TK-776 M1: two builds at once do not overwrite each other's src) → tsc --noEmit → vite build → dist/ next to the script:
#   trades.js, trades.css, funnel.*, ctor.*, LICENSE-lightweight-charts.txt (Apache-2.0, NOTICE). The dist directory is not in git; publish.sh puts it on srv in <page>/trades-app/.
# node_modules — shared in /root/tk742-build (a link from the build directory): `npm ci` there is under a lock (flock -x), only if package-lock.json differs; builds hold the lock shared (flock -s).
# No package-lock.json — `npm install`, the file is returned here.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
H=root@13.140.29.171
D=/root/tk742-build
R=$D/run-$(date +%s)-$$
ssh "${KEY[@]}" "$H" "mkdir -p $R && find $D -maxdepth 1 -name 'run-*' -mmin +180 -exec rm -rf {} +"
# TK-764: BUILD_SHA=<SHA> — sources exactly from git (publish.sh), without it — the working tree; in dist/BUILD_TREE — the hash of the trades-app tree (publish.sh does not rebuild the same one)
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

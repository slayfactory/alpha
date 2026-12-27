#!/usr/bin/env bash
# TK-764 (audit B1, B2): the only upload of the П-42 page code on :8090 — from one git SHA, everything at once: the trades-app app (funnel.*, trades.*), the page sources
# (template, tk593_page.py, the tk741_trades.js bridge, the schema), the server ml_page_server.py; rebuilds old.html (the data/ is not recomputed; the root index.html is the stick page, never written: publish_guard.py), restarts the unit,
# writes /data/pages/ml/VERSION (SHA, time, the page's engine, md5 of every uploaded file; the page footer shows the SHA and time) and checks the md5 served by :8090 against git / the build.
#   bash tools/p42/publish.sh [--sha <SHA>] [--rebuild] [--rollback] [--no-restart]
# --no-restart (TK-1125): everything is uploaded the same way but the page unit is NOT restarted (static files are served by mtime, the server code is unchanged: the check below compares the served md5 with git).
# Conditions: the tools/p42 tree is clean (what is in the commit gets uploaded), the SHA contains master (a rollback to an old SHA — only with an explicit --rollback; the previous app lies in /data/pages/_prev/trades-app until the next upload). The app is built on Sofia from `git archive <SHA>` (trades-app/build.sh, BUILD_SHA);
# a ready dist of the same trades-app tree (dist/BUILD_TREE) is not rebuilt (--rebuild — rebuild).
# The page's engine (B3): /data/p42-live/bin/alpha — a link to the binary that computed the «30 days» set of «Trades»; review_loop.sh computes with it by default; the md5 is in VERSION.
# The data go separately, do not touch the code and call this upload at the end: «Trades» — review_loop.sh (data/trades, data/book), «Funnel» — tk749_publish.sh / tk754_publish.sh,
# «Equity» / «Features» / fan — ml_page_update.sh, the «Equity» blocks — eq_block.py. There are no other paths that write code to /data/pages/ml and /data/pages/_src.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
SHA=HEAD; REBUILD=0; ROLLBACK=0; NORESTART=0
while [ $# -gt 0 ]; do case $1 in --sha) SHA=$2; shift 2;; --rebuild) REBUILD=1; shift;; --rollback) ROLLBACK=1; shift;; --no-restart) NORESTART=1; shift;; *) echo "неизвестный ключ $1"; sed -n 2,10p "$0"; exit 2;; esac; done
SHA=$(git rev-parse --verify "$SHA^{commit}")
[ -z "$(git status --porcelain -- .)" ] || { echo "tools/p42 не чистое — сначала коммит (выкладывается только коммит)"; git status --short -- . | head; exit 2; }
[ "$ROLLBACK" = 1 ] || git merge-base --is-ancestor master "$SHA" || { echo "$SHA не содержит master — сначала git merge master (откат — --rollback)"; exit 2; }
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; SRCD=/data/pages/_src; PORT=8090; UNIT=ml-page-8090; PREV=/data/pages/_prev      # PREV — outside the served directory: a draft of the new build and the previous app (rollback), :8090 does not serve them
LIVE=/data/p42-live/bin/alpha; LIVE_TARGET=/data/p42-tk747/bin/alpha-tk747      # first installation of the link: the binary of the «30 days» set (TK-760, md5 7587c7bd)
SRC=(ml_features.schema.json position.py tk593_page.py tk593_template.html tk741_trades.js ml_page_server.py ctor_api.py ctor_run.sh eq_runs.py funnel_keys.py engine_keys.py engine_keys.json)      # TK-776b: the «Constructor» handlers and run; TK-804: the keys of «Recalculate with the engine» (funnel_keys → engine_keys.json)
# TK-1125: before any upload — the builder writes old.html, not the root, and the live layout is the one it expects
GUARD=$(mktemp -d)
git cat-file blob "$SHA:tools/p42/tk593_page.py" > "$GUARD/builder"
curl -sf "http://5.231.25.224:$PORT/index.html" -o "$GUARD/root" || { echo "PUBLISH REFUSED, nothing uploaded: the live root page is not readable"; exit 2; }
: > "$GUARD/old"; OLDCODE=$(curl -s -o "$GUARD/old" -w '%{http_code}' "http://5.231.25.224:$PORT/old.html") || true
python publish_guard.py "$GUARD/builder" "$GUARD/root" "$GUARD/old" "$OLDCODE" || exit 2
rm -rf "$GUARD"
TREE=$(git rev-parse "$SHA:tools/p42/trades-app")
if [ "$REBUILD" = 1 ] || [ "$(cat trades-app/dist/BUILD_TREE 2>/dev/null)" != "$TREE" ]; then
  BUILD_SHA=$SHA bash trades-app/build.sh > /tmp/publish-app-build.log 2>&1 || { tail -25 /tmp/publish-app-build.log; exit 3; }
fi
[ "$(cat trades-app/dist/BUILD_TREE)" = "$TREE" ] || { echo "dist не той сборки"; exit 3; }
APP=$(cd trades-app/dist && ls | grep -v '^BUILD_TREE$')
for f in funnel.js funnel.css trades.js trades.css ctor.js ctor.css; do echo "$APP" | grep -qx "$f" || { echo "в dist нет $f"; exit 3; }; done
# expected md5: sources — git blobs, the app — the dist of this build
EXP=$( { for f in "${SRC[@]}"; do echo "$(git cat-file blob "$SHA:tools/p42/$f" | md5sum | cut -d' ' -f1)  _src/$f"; done
         for f in $APP; do echo "$(md5sum < trades-app/dist/$f | cut -d' ' -f1)  trades-app/$f"; done; } )
git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$SHA:tools/p42" "${SRC[@]}" | ssh "${KEY[@]}" "$HOST" "mkdir -p $SRCD && tar -x -C $SRCD"
tar -c -C trades-app/dist $APP | ssh "${KEY[@]}" "$HOST" "rm -rf $PREV/trades-app.new && mkdir -p $PREV/trades-app.new && tar -x -C $PREV/trades-app.new"
# TK-776 M2: the «Constructor» run code (ctor_run.sh → review_srv.sh, P42_CODE) — /data/p42-ctor/code from the same SHA: /data/p42-review/code is overwritten by the review_loop.sh laps of other branches
CTOR_CODE=/data/p42-ctor/code
CF=$(git -C "$(git rev-parse --show-toplevel)" ls-tree --name-only "$SHA:tools/p42" | grep -E '\.(py|sh|json|js)$')
{ git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$SHA:tools/p42" $CF; } | ssh "${KEY[@]}" "$HOST" "rm -rf $CTOR_CODE.new && mkdir -p $CTOR_CODE.new && tar -x -C $CTOR_CODE.new"
git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$SHA:.claude/skills/alpha-research/scripts" selection_bias.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CTOR_CODE.new && rm -rf $CTOR_CODE.old && { [ ! -d $CTOR_CODE ] || mv $CTOR_CODE $CTOR_CODE.old; } && mv $CTOR_CODE.new $CTOR_CODE && rm -rf $CTOR_CODE.old && echo \"код «Конструктора»: \$(ls $CTOR_CODE | wc -l) файлов → $CTOR_CODE\""
TIME=$(date -u +%Y-%m-%dT%H:%MZ)
ssh "${KEY[@]}" "$HOST" "ROOT=$ROOT SRCD=$SRCD PORT=$PORT UNIT=$UNIT LIVE=$LIVE LIVE_TARGET=$LIVE_TARGET SHA=$SHA TIME=$TIME PREV=$PREV NORESTART=$NORESTART bash -s" <<REMOTE
set -e
cd \$ROOT
# приложение: подмена каталога целиком (лишних файлов прежних выкладок не остаётся); прежнее — в $PREV/trades-app (откат руками: mv), старшее удаляется
rm -rf \$PREV/trades-app \$ROOT/trades-app.old; [ ! -d trades-app ] || mv trades-app \$PREV/trades-app; mv \$PREV/trades-app.new trades-app
[ -e \$LIVE ] || { mkdir -p \$(dirname \$LIVE) && ln -s \$LIVE_TARGET \$LIVE; }
/opt/venv/bin/python \$SRCD/tk593_page.py \$SRCD/tk593_template.html \$ROOT
md5sum \$SRCD/ml_page_server.py | cut -d' ' -f1 > \$SRCD/.server.md5
{ echo "sha=\$SHA"; echo "time=\$TIME"; echo "engine=\$(readlink -f \$LIVE)"; echo "engine_md5=\$(md5sum < \$LIVE | cut -d' ' -f1)"
  cat <<'EXP'
$EXP
EXP
  echo "\$(md5sum < old.html | cut -d' ' -f1)  old.html"; } > VERSION.new && mv -f VERSION.new VERSION
[ "\$NORESTART" = 1 ] || systemctl restart \$UNIT
for i in 1 2 3 4 5 6 7 8 9 10; do curl -sf -o /dev/null http://127.0.0.1:\$PORT/VERSION && break; sleep 0.5; done
REMOTE
# check: md5 of what :8090 serves against git / the build (VERSION)
V=$(curl -sf "http://5.231.25.224:$PORT/VERSION")
SRCMD5=$(ssh "${KEY[@]}" "$HOST" "cd $SRCD && md5sum ${SRC[*]} | sed 's|  |  $SRCD/|'")      # the page server and sources — from the srv disk (:8090 does not serve them)
bad=0
while read -r m f; do
  case $f in _src/*) got=$(echo "$SRCMD5" | awk -v f="/data/pages/$f" '$2 == f {print $1}');; *) got=$(curl -sf "http://5.231.25.224:$PORT/$f" | md5sum | cut -d' ' -f1);; esac
  [ "$got" = "$m" ] || { echo "РАСХОЖДЕНИЕ $f: отдано $got, ждали $m"; bad=1; }
done <<< "$(echo "$V" | grep -E '^[0-9a-f]{32}  ')"
echo "$V" | head -4
[ "$bad" = 0 ] && echo "md5: все $(echo "$V" | grep -cE '^[0-9a-f]{32}  ') файлов = $SHA" || exit 4
echo "старая страница: http://5.231.25.224:$PORT/old.html"

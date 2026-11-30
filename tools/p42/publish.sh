#!/usr/bin/env bash
# TK-764 (аудит B1, B2): единственная выкладка кода страницы П-42 :8090 — из одного SHA git, всё сразу: приложение trades-app (funnel.*, trades.*), исходники страницы
# (шаблон, tk593_page.py, мост tk741_trades.js, схема), сервер ml_page_server.py; пересобирает index.html (данные data/ не пересчитываются), перезапускает юнит,
# пишет /data/pages/ml/VERSION (SHA, время, движок страницы, md5 каждого выложенного файла; подвал страницы показывает SHA и время) и сверяет md5 отданного :8090 с git / сборкой.
#   bash tools/p42/publish.sh [--sha <SHA>] [--rebuild] [--rollback]
# Условия: дерево tools/p42 чистое (выкладывается то, что в коммите), SHA содержит master (откат на старый SHA — только с явным --rollback; прежнее приложение лежит в /data/pages/_prev/trades-app до следующей выкладки). Приложение собирается на Софии из `git archive <SHA>` (trades-app/build.sh, BUILD_SHA);
# готовый dist того же дерева trades-app (dist/BUILD_TREE) не пересобирается (--rebuild — пересобрать).
# Движок страницы (B3): /data/p42-live/bin/alpha — ссылка на бинарь, которым посчитан набор «30 дней» «Сделок»; review_loop.sh по умолчанию считает им же; md5 — в VERSION.
# Данные — отдельно, код не трогают и в конце зовут эту выкладку: «Сделки» — review_loop.sh (data/trades, data/book), «Воронка» — tk749_publish.sh / tk754_publish.sh,
# «Эквити» / «Признаки» / веер — ml_page_update.sh, блоки «Эквити» — eq_block.py. Других путей записи кода в /data/pages/ml и /data/pages/_src нет.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
SHA=HEAD; REBUILD=0; ROLLBACK=0
while [ $# -gt 0 ]; do case $1 in --sha) SHA=$2; shift 2;; --rebuild) REBUILD=1; shift;; --rollback) ROLLBACK=1; shift;; *) echo "неизвестный ключ $1"; sed -n 2,10p "$0"; exit 2;; esac; done
SHA=$(git rev-parse --verify "$SHA^{commit}")
[ -z "$(git status --porcelain -- .)" ] || { echo "tools/p42 не чистое — сначала коммит (выкладывается только коммит)"; git status --short -- . | head; exit 2; }
[ "$ROLLBACK" = 1 ] || git merge-base --is-ancestor master "$SHA" || { echo "$SHA не содержит master — сначала git merge master (откат — --rollback)"; exit 2; }
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; SRCD=/data/pages/_src; PORT=8090; UNIT=ml-page-8090; PREV=/data/pages/_prev      # PREV — вне раздаваемого каталога: заготовка новой сборки и прежнее приложение (откат), :8090 их не отдаёт
LIVE=/data/p42-live/bin/alpha; LIVE_TARGET=/data/p42-tk747/bin/alpha-tk747      # первая установка ссылки: бинарь набора «30 дней» (TK-760, md5 7587c7bd)
SRC=(ml_features.schema.json position.py tk593_page.py tk593_template.html tk741_trades.js ml_page_server.py ctor_api.py ctor_run.sh eq_runs.py funnel_keys.py engine_keys.py engine_keys.json)      # TK-776b: ручки и прогон «Конструктора»; TK-804: ключи «Пересчитать движком» (funnel_keys → engine_keys.json)
TREE=$(git rev-parse "$SHA:tools/p42/trades-app")
if [ "$REBUILD" = 1 ] || [ "$(cat trades-app/dist/BUILD_TREE 2>/dev/null)" != "$TREE" ]; then
  BUILD_SHA=$SHA bash trades-app/build.sh > /tmp/publish-app-build.log 2>&1 || { tail -25 /tmp/publish-app-build.log; exit 3; }
fi
[ "$(cat trades-app/dist/BUILD_TREE)" = "$TREE" ] || { echo "dist не той сборки"; exit 3; }
APP=$(cd trades-app/dist && ls | grep -v '^BUILD_TREE$')
for f in funnel.js funnel.css trades.js trades.css ctor.js ctor.css; do echo "$APP" | grep -qx "$f" || { echo "в dist нет $f"; exit 3; }; done
# ожидаемые md5: исходники — блобы git, приложение — dist этой сборки
EXP=$( { for f in "${SRC[@]}"; do echo "$(git cat-file blob "$SHA:tools/p42/$f" | md5sum | cut -d' ' -f1)  _src/$f"; done
         for f in $APP; do echo "$(md5sum < trades-app/dist/$f | cut -d' ' -f1)  trades-app/$f"; done; } )
git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$SHA:tools/p42" "${SRC[@]}" | ssh "${KEY[@]}" "$HOST" "mkdir -p $SRCD && tar -x -C $SRCD"
tar -c -C trades-app/dist $APP | ssh "${KEY[@]}" "$HOST" "rm -rf $PREV/trades-app.new && mkdir -p $PREV/trades-app.new && tar -x -C $PREV/trades-app.new"
# TK-776 M2: код счёта «Конструктора» (ctor_run.sh → review_srv.sh, P42_CODE) — /data/p42-ctor/code из того же SHA: /data/p42-review/code перезаписывают круги review_loop.sh других веток
CTOR_CODE=/data/p42-ctor/code
CF=$(git -C "$(git rev-parse --show-toplevel)" ls-tree --name-only "$SHA:tools/p42" | grep -E '\.(py|sh|json|js)$')
{ git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$SHA:tools/p42" $CF; } | ssh "${KEY[@]}" "$HOST" "rm -rf $CTOR_CODE.new && mkdir -p $CTOR_CODE.new && tar -x -C $CTOR_CODE.new"
git -C "$(git rev-parse --show-toplevel)" -c core.autocrlf=false archive --format=tar "$SHA:.claude/skills/alpha-research/scripts" selection_bias.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CTOR_CODE.new && rm -rf $CTOR_CODE.old && { [ ! -d $CTOR_CODE ] || mv $CTOR_CODE $CTOR_CODE.old; } && mv $CTOR_CODE.new $CTOR_CODE && rm -rf $CTOR_CODE.old && echo \"код «Конструктора»: \$(ls $CTOR_CODE | wc -l) файлов → $CTOR_CODE\""
TIME=$(date -u +%Y-%m-%dT%H:%MZ)
ssh "${KEY[@]}" "$HOST" "ROOT=$ROOT SRCD=$SRCD PORT=$PORT UNIT=$UNIT LIVE=$LIVE LIVE_TARGET=$LIVE_TARGET SHA=$SHA TIME=$TIME PREV=$PREV bash -s" <<REMOTE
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
  echo "\$(md5sum < index.html | cut -d' ' -f1)  index.html"; } > VERSION.new && mv -f VERSION.new VERSION
systemctl restart \$UNIT
for i in 1 2 3 4 5 6 7 8 9 10; do curl -sf -o /dev/null http://127.0.0.1:\$PORT/VERSION && break; sleep 0.5; done
REMOTE
# сверка: md5 того, что отдаёт :8090, против git / сборки (VERSION)
V=$(curl -sf "http://5.231.25.224:$PORT/VERSION")
SRCMD5=$(ssh "${KEY[@]}" "$HOST" "cd $SRCD && md5sum ${SRC[*]} | sed 's|  |  $SRCD/|'")      # сервер страницы и исходники — с диска srv (их не отдаёт :8090)
bad=0
while read -r m f; do
  case $f in _src/*) got=$(echo "$SRCMD5" | awk -v f="/data/pages/$f" '$2 == f {print $1}');; *) got=$(curl -sf "http://5.231.25.224:$PORT/$f" | md5sum | cut -d' ' -f1);; esac
  [ "$got" = "$m" ] || { echo "РАСХОЖДЕНИЕ $f: отдано $got, ждали $m"; bad=1; }
done <<< "$(echo "$V" | grep -E '^[0-9a-f]{32}  ')"
echo "$V" | head -4
[ "$bad" = 0 ] && echo "md5: все $(echo "$V" | grep -cE '^[0-9a-f]{32}  ') файлов = $SHA" || exit 4
echo "страница: http://5.231.25.224:$PORT/"

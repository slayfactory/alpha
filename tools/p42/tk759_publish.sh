#!/usr/bin/env bash
# TK-759: выкладка «Воронки» v2 на живую :8090 (п. 37: без стенда) — только funnel.js / funnel.css (trades.* не трогаем: TK-758), исходники страницы (вкладка «Воронка» на всю ширину),
# сервер ml_page_server.py (POST /api/recalc {peek: [...]} — готовые результаты движка без запуска); пересобирает index.html и перезапускает сервер страницы.
# --data <каталог упаковки на srv> — ещё и data/universe[-prior].json (+ .json.gz), как tk754_publish.sh.
#   bash tools/p42/trades-app/build.sh && bash tools/p42/tk759_publish.sh [--data /data/p42-tk759/out]
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
OUT=""
while [ $# -gt 0 ]; do case $1 in --data) OUT=$2; shift 2;; *) echo "неизвестный ключ $1"; exit 2;; esac; done
for f in funnel.js funnel.css; do [ -s trades-app/dist/$f ] || { echo "нет trades-app/dist/$f: bash tools/p42/trades-app/build.sh"; exit 2; }; done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; SRCD=/data/pages/_src; UNIT=ml-page-8090
tar -c -C trades-app/dist funnel.js funnel.css | ssh "${KEY[@]}" "$HOST" "tar -x -C $ROOT/trades-app"
tar -c ml_features.schema.json tk593_page.py tk593_template.html tk684_fan.js tk741_trades.js ml_page_server.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $SRCD"
ssh "${KEY[@]}" "$HOST" "set -e
if [ -n '$OUT' ]; then for n in universe universe-prior; do
  [ -s $OUT/\$n.json ] || continue
  cp -f $OUT/\$n.json $ROOT/data/\$n.json.new && gzip -9 -c $OUT/\$n.json > $ROOT/data/\$n.json.gz.new
  mv -f $ROOT/data/\$n.json.new $ROOT/data/\$n.json && mv -f $ROOT/data/\$n.json.gz.new $ROOT/data/\$n.json.gz
done; fi
/opt/venv/bin/python $SRCD/tk593_page.py $SRCD/tk593_template.html $ROOT
systemctl restart $UNIT
sleep 2"
for u in "" trades-app/funnel.js data/universe.json; do
  curl -s -o /dev/null -H 'Accept-Encoding: gzip' -w "$u %{http_code} %{size_download} байт\n" "http://5.231.25.224:8090/$u"
done
curl -s -X POST -H 'Content-Type: application/json' -d '{"peek":[{"q":[8,4,3,4,0,0,0,0,0,0],"zone":2}]}' http://5.231.25.224:8090/api/recalc | head -c 160; echo
echo "страница: http://5.231.25.224:8090/#funnel"

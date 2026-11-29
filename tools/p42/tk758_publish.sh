#!/usr/bin/env bash
# TK-758: выкладка ускорения вкладки «Сделки» на живую :8090 (п. 37: без стенда) — только trades.js / trades.css (funnel.* не трогаем: их выкладывает TK-754 / TK-759),
# исходники страницы (мост tk741_trades.js: опись сделок качается вместе с приложением) и сервер ml_page_server.py (HTTP/1.1 keep-alive, очередь 128, gzip на лету, ETag);
# пересобирает index.html (tk593_page.py, данные не пересчитываются) и перезапускает сервер страницы.
#   bash tools/p42/trades-app/build.sh   # из дерева со свежим master
#   bash tools/p42/tk758_publish.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
for f in trades.js trades.css; do [ -s trades-app/dist/$f ] || { echo "нет trades-app/dist/$f: bash tools/p42/trades-app/build.sh"; exit 2; }; done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; SRCD=/data/pages/_src; PORT=8090; UNIT=ml-page-8090
tar -c -C trades-app/dist trades.js trades.css LICENSE-lightweight-charts.txt | ssh "${KEY[@]}" "$HOST" "tar -x -C $ROOT/trades-app"
tar -c ml_features.schema.json tk593_page.py tk593_template.html tk684_fan.js tk741_trades.js ml_page_server.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $SRCD"
ssh "${KEY[@]}" "$HOST" "set -e; /opt/venv/bin/python $SRCD/tk593_page.py $SRCD/tk593_template.html $ROOT; systemctl restart $UNIT; sleep 2"
for u in "" trades-app/trades.js data/trades/index.json data/trades/0.json; do
  curl -s -o /dev/null -H 'Accept-Encoding: gzip' -w "$u %{http_code} %{size_download} байт\n" "http://5.231.25.224:$PORT/$u"
done
echo "страница: http://5.231.25.224:$PORT/#trades"

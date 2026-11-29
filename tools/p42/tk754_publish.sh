#!/usr/bin/env bash
# TK-754: выкладка интерактивной «Воронки» на живую :8090 (приказ владельца п. 37: без тестовых стендов). Кладёт файлы приложения (dist: только funnel.js/css; trades.* не трогаем — их выкладывают TK-751…753), данные data/universe[-prior].json (+ .json.gz, сервер отдаёт сжатыми),
# исходники страницы и сервер (ml_page_server.py: /api/recalc, сжатые данные), пересобирает index.html и перезапускает сервер страницы.
#   bash tools/p42/trades-app/build.sh   # из дерева, в которое влит свежий master (иначе потеряются TK-751…753)
#   bash tools/p42/tk754_publish.sh [--out <каталог упаковки на srv>]
# Код расчёта «пересчитать движком» (tk754_recalc*.sh/py, review_cells и др.) кладёт tk754_batch.sh в /data/p42-tk754/code — запустить хоть раз до выкладки.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
OUT=/data/p42-tk754/out
while [ $# -gt 0 ]; do case $1 in --out) OUT=$2; shift 2;; *) echo "неизвестный ключ $1"; exit 2;; esac; done
for f in funnel.js funnel.css; do [ -s trades-app/dist/$f ] || { echo "нет trades-app/dist/$f: bash tools/p42/trades-app/build.sh"; exit 2; }; done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; SRCD=/data/pages/_src; PORT=8090; UNIT=ml-page-8090
ssh "${KEY[@]}" "$HOST" "mkdir -p $ROOT/trades-app $ROOT/data $SRCD"
# приложение: только свои файлы (trades.js на живой странице — сборка master с TK-751…753, совпадает с этой; версия страницы — mtime trades.js, tk593_page.py)
tar -c -C trades-app/dist funnel.js funnel.css | ssh "${KEY[@]}" "$HOST" "tar -x -C $ROOT/trades-app"
tar -c ml_features.schema.json tk593_page.py tk593_template.html tk684_fan.js tk741_trades.js ml_page_server.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $SRCD"
ssh "${KEY[@]}" "$HOST" "set -e
for n in universe universe-prior; do
  [ -s $OUT/\$n.json ] || { [ \$n = universe ] && { echo 'нет $OUT/universe.json'; exit 3; } || continue; }
  cp -f $OUT/\$n.json $ROOT/data/\$n.json.new && gzip -9 -c $OUT/\$n.json > $ROOT/data/\$n.json.gz.new
  mv -f $ROOT/data/\$n.json.new $ROOT/data/\$n.json && mv -f $ROOT/data/\$n.json.gz.new $ROOT/data/\$n.json.gz
done
/opt/venv/bin/python $SRCD/tk593_page.py $SRCD/tk593_template.html $ROOT
systemctl restart $UNIT
sleep 2"
for u in "" trades-app/funnel.js trades-app/trades.js data/universe.json data/universe-prior.json; do
  curl -s -o /dev/null -H 'Accept-Encoding: gzip' -w "$u %{http_code} %{size_download} байт\n" "http://5.231.25.224:$PORT/$u"
done
echo "страница: http://5.231.25.224:$PORT/#funnel"

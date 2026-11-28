#!/usr/bin/env bash
# TK-749: выкладка вкладки «Воронка» на страницу П-42. Кладёт только свои файлы: trades-app/funnel.{js,css}, data/funnel.json и пересобранный index.html (tk593_page.py);
# trades.js / trades.css, data/trades, веер, «Эквити» — не трогает (TK-748 правит приложение «Сделки»).
#   bash tools/p42/tk749_publish.sh [--stage] [--out <каталог tk749_report.py на srv>]
# --stage — пробная копия: /data/p42-tk749/stage (features, variants, trades-app, funnel.json — копии; остальное из data/ живой страницы — ссылки, только чтение: сделки, веер, эквити), страница на :8097 (юнит tk749-stage); без — живая :8090.
# Перед запуском: bash tools/p42/trades-app/build.sh (dist с funnel.js и funnel.css) и tk749_report.py на srv (funnel.json, funnel-setups.json, funnel/<№>.json — в $OUT).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
STAGE=0; OUT=/data/p42-tk749/out
while [ $# -gt 0 ]; do case $1 in --stage) STAGE=1; shift;; --out) OUT=$2; shift 2;; *) echo "неизвестный ключ $1"; exit 2;; esac; done
[ -s trades-app/dist/funnel.js ] && [ -s trades-app/dist/funnel.css ] || { echo "нет trades-app/dist/funnel.*: bash tools/p42/trades-app/build.sh"; exit 2; }
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
if [ "$STAGE" = 1 ]; then ROOT=/data/p42-tk749/stage/site; SRCD=/data/p42-tk749/stage/src; PORT=8097; UNIT=tk749-stage
else ROOT=/data/pages/ml; SRCD=/data/pages/_src; PORT=8090; UNIT=ml-page-8090; fi
ssh "${KEY[@]}" "$HOST" "mkdir -p $ROOT/trades-app $ROOT/data $SRCD"
if [ "$STAGE" = 1 ]; then   # пробная копия: всё нужное generator'у берём с живой страницы (копии, не ссылки)
  ssh "${KEY[@]}" "$HOST" "cp -f /data/pages/ml/data/features.json /data/pages/ml/data/variants.json $ROOT/data/ && cp -f /data/pages/ml/trades-app/trades.js /data/pages/ml/trades-app/trades.css $ROOT/trades-app/ && cp -f /data/pages/_src/ml_page_server.py $SRCD/ && for f in /data/pages/ml/data/*; do b=\$(basename \$f); case \$b in funnel.json|features.json|variants.json) ;; *) ln -sfn \$f $ROOT/data/\$b;; esac; done"
fi
tar -c -C trades-app/dist funnel.js funnel.css | ssh "${KEY[@]}" "$HOST" "tar -x -C $ROOT/trades-app"
tar -c ml_features.schema.json tk593_page.py tk593_template.html tk684_fan.js tk741_trades.js | ssh "${KEY[@]}" "$HOST" "tar -x -C $SRCD"
ssh "${KEY[@]}" "$HOST" "cp -f $OUT/funnel.json $OUT/funnel-setups.json $ROOT/data/ && rm -rf $ROOT/data/funnel.new && cp -al $OUT/funnel $ROOT/data/funnel.new && rm -rf $ROOT/data/funnel.old && { [ ! -e $ROOT/data/funnel ] || mv $ROOT/data/funnel $ROOT/data/funnel.old; } && mv $ROOT/data/funnel.new $ROOT/data/funnel && rm -rf $ROOT/data/funnel.old && ROOT=$ROOT SRCD=$SRCD PORT=$PORT UNIT=$UNIT STAGE=$STAGE bash -s" <<'REMOTE'
set -e
/opt/venv/bin/python $SRCD/tk593_page.py $SRCD/tk593_template.html $ROOT
if [ "$STAGE" = 1 ]; then
  systemctl stop $UNIT 2>/dev/null || true; systemctl reset-failed $UNIT 2>/dev/null || true
  systemd-run --quiet --unit=$UNIT -p Restart=always /usr/bin/python3 $SRCD/ml_page_server.py $PORT $ROOT
fi
sleep 1
curl -s -o /dev/null -w "HTTP %{http_code} (порт $PORT)\n" http://127.0.0.1:$PORT/
for u in data/funnel.json data/funnel-setups.json data/funnel/0.json data/trades/index.json; do curl -s -o /dev/null -w "$u %{http_code} %{size_download} байт\n" http://127.0.0.1:$PORT/$u; done
REMOTE
echo "страница: http://5.231.25.224:$PORT/#funnel"

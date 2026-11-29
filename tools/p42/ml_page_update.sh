#!/usr/bin/env bash
# Обновить ДАННЫЕ страницы П-42 (srv:8090; вкладки «Эквити», «Признаки», «Сделки», веер) и затем код — единой выкладкой publish.sh (TK-764: приложение, шаблон, сервер, index.html, VERSION — только оттуда):
#   bash tools/p42/ml_page_update.sh
# Заливает опись признаков, генераторы данных в каталоги кода на srv, пересчитывает data/ (variants, веер, trades) и в конце вызывает publish.sh (пересборка index.html; JSON проверяется по схемам до записи страницы).
# «Признаки» (TK-606) — tools/p42/ml_features.json (схема ml_features.schema.json).
# «Эквити» (TK-684) — tools/p42/tk684_variants.json (вариант = одна запись + каталоги его сделок на srv); tk684_equity.py читает готовые сделки,
#   сверяет каждую линию с летописью (/data/chron/chron.sqlite) и принятыми числами — расхождение останавливает выкладку.
# «Сделки» (TK-741, В-192; TK-742) — вкладка по сделкам базы шорта без выхода по времени и кластерам сетапа: интерфейс — приложение trades-app (React, shadcn/ui, Tailwind, lightweight-charts; build.sh на Софии → <страница>/trades-app/trades.js, trades.css); данные data/trades/ строит tk741_pagedata.py из /data/p42-tk741 (БД, res/*.json, кэш минуток окон; на сделку — файл <№>.json: минутки от 3 суток до входа до 1 суток после выхода); вариант «база, без выхода по времени» в «Эквити» — каталоги /data/p42-tk741/page/{wa,wb,wc} (tk741_pagedata.py equity).
# Вид «Веер» — data/fan/ (tk684_fan.py: все клетки перебора c539 из летописи; TK-696 25.11: с четвёрками шорта ≈ 1,4 млн клеток — десятки минут, юнит Nice 19, память ≤ 16 ГБ); строится, если каталога ещё нет,
#   пересчитать после новых клеток: REBUILD_FAN=1 bash tools/p42/ml_page_update.sh; готовый каталог (после пробной сборки) выложить без пересчёта: FAN_FROM=/data/p42-tk696/stage/site/data/fan bash tools/p42/ml_page_update.sh
#   TK-696 (25.11): веер с 01.01.2026 — готовый каталог v2 (136 суток) + массовый прогон TK-700: <venv>/bin/python $CODE/tk684_fan_ext.py <каталог v2> /data/p42-tk700/mass/mass.sqlite <каталог выхода> (systemd-run, Nice 19, ≤ 16 ГБ, ≈ 30 мин), затем FAN_FROM=<каталог выхода>.
# «Эквити», вариант V1 (TK-744, В-195) — каталоги /data/p42-tk744/page/{wa,wb,wc} (tk744_pagedata.py equity); вкладку «Сделки» не трогает.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; CODE=/data/p42-tk624/code      # TK-764: стенд STAGE снят (п. 37: без тестовых стендов)
python -c "import json,sys; json.load(open('ml_features.json', encoding='utf-8'))" || { echo "ml_features.json — не JSON"; exit 2; }
ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE"
tar -c tk684_equity.py tk684_metrics.py tk684_variants.json tk684_fan.py tk684_fan_ext.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE"
tar -c tk741_pagedata.py tk745_orders.py tk741_cluster.py tk741_lib.py tk741_trades.js tk736_an.py tk736_lib.py tk726_seam.py tk727_lib.py | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk741/code && tar -x -C /data/p42-tk741/code'
tar -c tk744_pagedata.py tk744_lib.py tk741_lib.py tk736_an.py tk736_lib.py tk726_seam.py | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk744/code && tar -x -C /data/p42-tk744/code'
# TK-684 / TK-680: не затирать опись признаков, выложенную из другой ветки и более новую (22.11: выкладка из ветки без TK-681 откатила вкладку «Признаки»;
# охрана по наибольшему № не ловила ветку с пропуском № 252–307) — заливаем, только если все имена живого файла есть в локальном
FT_NAMES='import json,sys; print(" ".join(x["name"] for s in json.load(open(sys.argv[1], encoding="utf-8"))["sets"] for g in s["groups"] for x in g["features"]))'
LIVE_NAMES=$(ssh "${KEY[@]}" "$HOST" "/opt/venv/bin/python -c '$FT_NAMES' $ROOT/data/features.json" 2>/dev/null || echo "")
LOCAL_NAMES=$(python -c "$FT_NAMES" ml_features.json)
MISSING=$(python -c "import sys; print(' '.join(sorted(set(sys.argv[1].split()) - set(sys.argv[2].split()))))" "$LIVE_NAMES" "$LOCAL_NAMES")
if [ -n "$MISSING" ]; then echo "ml_features.json: на srv есть признаки, которых нет здесь ($(echo $MISSING | wc -w): $(echo $MISSING | cut -c1-80)…) — не заливаю, вкладка «Признаки» остаётся как есть"
else scp "${KEY[@]}" -q ml_features.json "$HOST:$ROOT/data/features.json"; fi
ssh "${KEY[@]}" "$HOST" "ROOT=$ROOT CODE=$CODE REBUILD_FAN=${REBUILD_FAN:-0} FAN_FROM=${FAN_FROM:-} REVIEW_TAG=${REVIEW_TAG:-d30} bash -s" <<'REMOTE'
set -e
# TK-696: код чтения сделок — снимок кода TK-674 (вселенная c539 есть только там), берётся один раз; файлы TK-674 не трогаются (без .pyc)
[ -s /data/p42-tk696/engine/tk625_run.py ] || { mkdir -p /data/p42-tk696/engine /data/p42-tk696/cells && cp /data/p42-tk674c/code/*.py /data/p42-tk696/engine/; }
# TK-741: каталоги сделок варианта «база, без выхода по времени» (из прогона TK-741, движок не запускается)
systemd-run --quiet --wait --pipe -p Nice=19 -p MemoryMax=8G -p CPUQuota=200% -E PYTHONDONTWRITEBYTECODE=1 /opt/venv/bin/python /data/p42-tk741/code/tk741_pagedata.py equity
# TK-744: каталоги сделок варианта V1 «база, свежесть по наторговке» (из прогона TK-744, движок не запускается)
systemd-run --quiet --wait --pipe -p Nice=19 -p MemoryMax=8G -p CPUQuota=200% -E PYTHONDONTWRITEBYTECODE=1 /opt/venv/bin/python /data/p42-tk744/code/tk744_pagedata.py equity
systemd-run --quiet --wait --pipe -p Nice=19 -p MemoryMax=6G -p CPUQuota=200% -E PYTHONDONTWRITEBYTECODE=1 /opt/venv/bin/python $CODE/tk684_equity.py /data/p42-tk696/engine $CODE/tk684_variants.json /data/chron/chron.sqlite $ROOT/data/variants.json $ROOT/data/variants_check.json   # TK-684: варианты для выбора (только чтение, сверка с летописью)
if [ -n "$FAN_FROM" ]; then
  test -s $FAN_FROM/index.json && rm -rf $ROOT/data/fan.new && cp -a $FAN_FROM $ROOT/data/fan.new
elif [ "$REBUILD_FAN" = 1 ] || [ ! -s $ROOT/data/fan/index.json ]; then
  rm -rf $ROOT/data/fan.new && systemd-run --quiet --wait --pipe -p Nice=19 -p MemoryMax=16G -p CPUQuota=200% /opt/venv/bin/python $CODE/tk684_fan.py /data/chron/chron.sqlite $ROOT/data/fan.new | tail -3
fi
if [ -s $ROOT/data/fan.new/index.json ]; then
  rm -rf $ROOT/data/fan.old && { [ ! -d $ROOT/data/fan ] || mv $ROOT/data/fan $ROOT/data/fan.old; } && mv $ROOT/data/fan.new $ROOT/data/fan && rm -rf $ROOT/data/fan.old
fi
# TK-741: вкладка «Сделки» — data/trades/ (сделки, кластеры, минутки ±2 ч; из БД и прогона TK-741)
# TK-745: набор «30 дней» — последний прогон review_loop.sh (/data/p42-review/<метка>), если он есть; заявки и уровни сетапа — из журнала движка (TK-743)
RV=/data/p42-review/${REVIEW_TAG:-d30}; [ -s $RV/meta.json ] && RVENV="-E TK745_REVIEW=$RV" || RVENV=""
systemd-run --quiet --wait --pipe -p Nice=19 -p MemoryMax=8G -p CPUQuota=200% -E PYTHONDONTWRITEBYTECODE=1 $RVENV /opt/venv/bin/python /data/p42-tk741/code/tk741_pagedata.py trades $ROOT
REMOTE
# TK-764: код страницы (приложение, шаблон, сервер, index.html, VERSION) — только publish.sh из коммита
bash publish.sh

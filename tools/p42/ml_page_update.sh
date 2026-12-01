#!/usr/bin/env bash
# Обновить ДАННЫЕ страницы П-42 (srv:8090; вкладки «Эквити», «Признаки», «Сделки», веер) и затем код — единой выкладкой publish.sh (TK-764: приложение, шаблон, сервер, index.html, VERSION — только оттуда):
#   bash tools/p42/ml_page_update.sh
# Заливает опись признаков, генераторы данных в каталоги кода на srv, пересчитывает data/ (trades) и в конце вызывает publish.sh (пересборка index.html; JSON проверяется по схемам до записи страницы).
# «Признаки» (TK-606) — tools/p42/ml_features.json (схема ml_features.schema.json).
# «Эквити» (TK-770) — только прогоны review_loop: tools/p42/eq_runs.py (data/equity/runs.json); варианты (tk684_variants.json, tk684_equity.py), веер (tk684_fan.py) и каталоги их сделок со страницы убраны, код — в git, данные на srv лежат как были.
# «Сделки» (TK-741, В-192; TK-742) — вкладка по сделкам базы шорта без выхода по времени и кластерам сетапа: интерфейс — приложение trades-app (React, shadcn/ui, Tailwind, lightweight-charts; build.sh на Софии → <страница>/trades-app/trades.js, trades.css); данные data/trades/ строит tk741_pagedata.py из /data/p42-tk741 (БД, res/*.json, кэш минуток окон; на сделку — файл <№>.json: минутки от 3 суток до входа до 1 суток после выхода); вариант «база, без выхода по времени» в «Эквити» — каталоги /data/p42-tk741/page/{wa,wb,wc} (tk741_pagedata.py equity).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; CODE=/data/p42-tk624/code      # TK-764: стенд STAGE снят (п. 37: без тестовых стендов)
python -c "import json,sys; json.load(open('ml_features.json', encoding='utf-8'))" || { echo "ml_features.json — не JSON"; exit 2; }
ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE"
tar -c position.py tk684_equity.py tk684_metrics.py tk684_variants.json tk684_fan.py tk684_fan_ext.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE"
tar -c position.py tk741_pagedata.py tk745_orders.py tk741_cluster.py tk741_lib.py tk741_trades.js tk736_an.py tk736_lib.py tk726_seam.py tk727_lib.py | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk741/code && tar -x -C /data/p42-tk741/code'
tar -c position.py tk744_pagedata.py tk744_lib.py tk741_lib.py tk736_an.py tk736_lib.py tk726_seam.py | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk744/code && tar -x -C /data/p42-tk744/code'
# TK-684 / TK-680: не затирать опись признаков, выложенную из другой ветки и более новую (22.11: выкладка из ветки без TK-681 откатила вкладку «Признаки»;
# охрана по наибольшему № не ловила ветку с пропуском № 252–307) — заливаем, только если все имена живого файла есть в локальном
FT_NAMES='import json,sys; print(" ".join(x["name"] for s in json.load(open(sys.argv[1], encoding="utf-8"))["sets"] for g in s["groups"] for x in g["features"]))'
LIVE_NAMES=$(ssh "${KEY[@]}" "$HOST" "/opt/venv/bin/python -c '$FT_NAMES' $ROOT/data/features.json" 2>/dev/null || echo "")
LOCAL_NAMES=$(python -c "$FT_NAMES" ml_features.json)
MISSING=$(python -c "import sys; print(' '.join(sorted(set(sys.argv[1].split()) - set(sys.argv[2].split()))))" "$LIVE_NAMES" "$LOCAL_NAMES")
if [ -n "$MISSING" ]; then echo "ml_features.json: на srv есть признаки, которых нет здесь ($(echo $MISSING | wc -w): $(echo $MISSING | cut -c1-80)…) — не заливаю, вкладка «Признаки» остаётся как есть"
else scp "${KEY[@]}" -q ml_features.json "$HOST:$ROOT/data/features.json"; fi
ssh "${KEY[@]}" "$HOST" "ROOT=$ROOT CODE=$CODE REVIEW_TAG=${REVIEW_TAG:-d60} bash -s" <<'REMOTE'
set -e
# TK-696: код чтения сделок — снимок кода TK-674 (вселенная c539 есть только там), берётся один раз; файлы TK-674 не трогаются (без .pyc)
[ -s /data/p42-tk696/engine/tk625_run.py ] || { mkdir -p /data/p42-tk696/engine /data/p42-tk696/cells && cp /data/p42-tk674c/code/*.py /data/p42-tk696/engine/; }
# TK-741: вкладка «Сделки» — data/trades/ (сделки, кластеры, минутки ±2 ч; из БД и прогона TK-741)
# TK-745/767: единственный набор — прогон review_loop.sh (/data/p42-review/<метка>, по умолчанию d60 — два месяца); без него упаковка отказывает
RV=/data/p42-review/${REVIEW_TAG:-d60}; RVENV="-E TK745_REVIEW=$RV"
systemd-run --quiet --wait --pipe -p Nice=19 -p MemoryMax=8G -p CPUQuota=200% -E PYTHONDONTWRITEBYTECODE=1 $RVENV /opt/venv/bin/python /data/p42-tk741/code/tk741_pagedata.py trades $ROOT
REMOTE
# TK-764: код страницы (приложение, шаблон, сервер, index.html, VERSION) — только publish.sh из коммита
bash publish.sh

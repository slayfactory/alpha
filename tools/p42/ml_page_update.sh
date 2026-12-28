#!/usr/bin/env bash
# Update the DATA of the П-42 page (srv:8090; the tabs «Equity», «Features», «Trades», the fan) and then the code — in a single upload via publish.sh (TK-764: the app, template, server, index.html, VERSION — only from there):
#   bash tools/p42/ml_page_update.sh
# Uploads the feature inventory and the data generators to the code directories on srv, recomputes data/ (trades) and at the end calls publish.sh (a rebuild of old.html, the root index.html is never written; the JSON is checked against the schemas before the page is written).
# «Features» (TK-606) — tools/p42/ml_features.json (the schema ml_features.schema.json).
# «Equity» (TK-770) — only the review_loop runs: tools/p42/eq_runs.py (data/equity/runs.json); the variants (tk684_variants.json, tk684_equity.py), the fan (tk684_fan.py) and the directories of their trades have been removed from the page, the code is in git, the data on srv lie as they were.
# «Trades» (TK-741, В-192; TK-742) — a tab over the trades of the short base without a time exit and over setup clusters: the interface — the trades-app app (React, shadcn/ui, Tailwind, lightweight-charts; build.sh on Sofia → <page>/trades-app/trades.js, trades.css); data/trades/ is built by tk741_pagedata.py from /data/p42-tk741 (DB, res/*.json, the windows' minute-bar cache; per trade a file <№>.json: minute bars from 3 days before the entry to 1 day after the exit); the variant «base, without a time exit» in «Equity» — the directories /data/p42-tk741/page/{wa,wb,wc} (tk741_pagedata.py equity).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; CODE=/data/p42-tk624/code      # TK-764: the STAGE stand is removed (п. 37: no test stands)
python -c "import json,sys; json.load(open('ml_features.json', encoding='utf-8'))" || { echo "ml_features.json — не JSON"; exit 2; }
ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE"
tar -c position.py tk684_equity.py tk684_metrics.py tk684_variants.json tk684_fan.py tk684_fan_ext.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE"
tar -c position.py tk741_pagedata.py tk745_orders.py tk741_cluster.py tk741_lib.py tk741_trades.js tk736_an.py tk736_lib.py tk726_seam.py tk727_lib.py | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk741/code && tar -x -C /data/p42-tk741/code'
tar -c position.py tk744_pagedata.py tk744_lib.py tk741_lib.py tk736_an.py tk736_lib.py tk726_seam.py | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk744/code && tar -x -C /data/p42-tk744/code'
# TK-684 / TK-680: do not overwrite the feature inventory uploaded from another branch and newer (22.11: an upload from a branch without TK-681 rolled back the «Features» tab;
# the guard by the highest number did not catch a branch with the number gap 252–307) — upload only if all the names of the live file are in the local one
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
# TK-764: the page code (app, template, server, index.html, VERSION) — only publish.sh from the commit
bash publish.sh

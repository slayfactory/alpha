#!/usr/bin/env bash
# TK-1125: (re)build the data of the wick page (:8090/wick/) and upload the page. The existing :8090 pages are not touched and the unit is NOT restarted (static files; index.html only gets the link).
#   bash tools/p42/tk1125/wick_page_update.sh                          # the base layer: both months, then the page
#   bash tools/p42/tk1125/wick_page_update.sh --page-only              # only the page files (index.html, style.css, app.js, vendor/) + the link in the live index.html
#   bash tools/p42/tk1125/wick_page_update.sh --layer trail --fills-local <csv> --title "Trailing stop"
#                                                                      # ANOTHER EXIT SET as a second layer: a csv with the columns of kb/task/TK-1125/data/levers/casebook-fills.csv (same entries, other
#                                                                      # t_out_ms / price_out / exit_kind / usd), uploaded to /data/tk1125/wick-layers/<layer>.csv; the page shows a layer switch when there are two
#   bash tools/p42/tk1125/wick_page_update.sh --run all               # the layers of the wick-only RUNS (wick_page_layers.json: v1, v2a, v2c2, v3rung, v3exit, v3trig), each with ITS OWN entries / episodes / windows from the run's
#                                                                      # fills.csv.gz + windows.csv.gz (kb/task/TK-1125/data/wick-only/<dir>/; the trigger run is read with `git show $TRIGGER_REF:` while it is not on master);
#                                                                      # the page first (the old files are kept as *.bak-<time>), then one export per layer; an export whose per-coin $ do not equal the run's csv writes nothing and stops the script
#   bash tools/p42/tk1125/wick_page_update.sh --run v3rung,v3trig     # some of them
# Options: --layer <id> (default base), --fills <path on srv>, --fills-local <csv here>, --title <text>, --months 2026-10,2026-09, --procs 8, --data-only, --page-only, --rewrite-series, --run <ids|all>.
# The export runs as a transient unit (tk1125-wick-export, Nice=19, MemoryMax=30G) under /data/tk1125/code-wick; wall of the export printed at the end.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
CODE=/data/tk1125/code-wick; PAGE=/data/pages/ml/wick
LAYER=base; FILLS=""; LOCAL=""; TITLE="База: top-20, вооружено 24 ч, выдержка 600 с"; MONTHS="2026-10,2026-09"; PROCS=8; DO_DATA=1; DO_PAGE=1; EXTRA=""; RUNS=""
ROOT=$(cd ../../.. && pwd); KBD=$ROOT/kb/task/TK-1125/data/wick-only; TRIGGER_REF=${TRIGGER_REF:-dd67c9bac}; SRC=/data/tk1125/wick-layers/src
while [ $# -gt 0 ]; do case $1 in
  --layer) LAYER=$2; shift 2;; --fills) FILLS=$2; shift 2;; --fills-local) LOCAL=$2; shift 2;; --title) TITLE=$2; shift 2;; --months) MONTHS=$2; shift 2;; --procs) PROCS=$2; shift 2;;
  --run) RUNS=$2; DO_DATA=0; shift 2;; --data-only) DO_PAGE=0; shift;; --page-only) DO_DATA=0; shift;; --rewrite-series) EXTRA="--rewrite-series"; shift;;
  *) echo "неизвестный ключ $1"; sed -n 2,12p "$0"; exit 2;; esac; done
if [ -n "$RUNS" ] && [ "$DO_PAGE" = 1 ]; then      # the page first: the new app.js draws the base as before and the run layers as they come
  ssh "${KEY[@]}" "$HOST" "cd $PAGE 2>/dev/null && for f in index.html style.css app.js; do cp -p \$f \$f.bak-\$(date +%H%M) 2>/dev/null; done; true"
  tar -c -C wick_page index.html style.css app.js vendor | ssh "${KEY[@]}" "$HOST" "mkdir -p $PAGE && tar -x -C $PAGE"
  tar -c wick_link_patch.py | ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE && tar -x -C $CODE && python3 $CODE/wick_link_patch.py /data/pages/ml/index.html"
  DO_PAGE=0
fi
if [ -n "$RUNS" ]; then
  SPEC=wick_page_layers.json; PYL=$(command -v python3 || command -v python)
  [ "$RUNS" = all ] && RUNS=$($PYL -c "import json;print(','.join(json.load(open('$SPEC',encoding='utf-8'))))")
  tar -c coin_fit.py setups.py wick_page_export.py wick_page_runs.py wick_page_layers.json wick_link_patch.py | ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE && tar -x -C $CODE && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/"
  # the run files (fills, windows, per-coin csv) of every dir the layers read, from the kb dir, else from the trigger branch
  for d in $($PYL -c "import json;s=json.load(open('$SPEC',encoding='utf-8'));print(' '.join(sorted({v['dir'] for k,v in s.items() if k in '$RUNS'.split(',')}|{v['arm_ref']['dir'] for k,v in s.items() if k in '$RUNS'.split(',')})))"); do
    ssh "${KEY[@]}" "$HOST" "mkdir -p $SRC/$d"
    for f in fills.csv.gz windows.csv.gz per-coin-last-2-months.csv; do
      if [ -f "$KBD/$d/$f" ]; then scp "${KEY[@]}" -q "$KBD/$d/$f" "$HOST:$SRC/$d/$f"
      else git -C "$ROOT" show "$TRIGGER_REF:kb/task/TK-1125/data/wick-only/$d/$f" | ssh "${KEY[@]}" "$HOST" "cat > $SRC/$d/$f"; fi
    done
  done
  for L in ${RUNS//,/ }; do
    echo "== layer $L"
    ssh "${KEY[@]}" "$HOST" "cd $CODE && mkdir -p $PAGE/data && systemctl reset-failed tk1125-wick-export 2>/dev/null; o=\$(systemd-run --quiet --wait --pipe --unit=tk1125-wick-export --property=Nice=19 --property=MemoryMax=30G -E PYTHONPATH=$CODE -E PYTHONDONTWRITEBYTECODE=1 \
      /data/tk592/venv/bin/python $CODE/wick_page_export.py --out $PAGE/data --run '$L' --run-root $SRC --procs $PROCS $EXTRA 2>&1); rc=\$?; echo \"\$o\" | tail -9; exit \$rc" || { echo "layer $L failed"; exit 3; }
  done
fi
if [ "$DO_DATA" = 1 ]; then
  tar -c coin_fit.py setups.py wick_page_export.py wick_link_patch.py | ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE && tar -x -C $CODE && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/"
  if [ -n "$LOCAL" ]; then
    FILLS=/data/tk1125/wick-layers/$LAYER.csv
    ssh "${KEY[@]}" "$HOST" "mkdir -p /data/tk1125/wick-layers" && scp "${KEY[@]}" -q "$LOCAL" "$HOST:$FILLS"
  fi
  FARG=""; [ -z "$FILLS" ] || FARG="--fills $FILLS"
  ssh "${KEY[@]}" "$HOST" "cd $CODE && mkdir -p $PAGE/data && systemd-run --quiet --wait --pipe --unit=tk1125-wick-export --property=Nice=19 --property=MemoryMax=30G -E PYTHONPATH=$CODE -E PYTHONDONTWRITEBYTECODE=1 \
    /data/tk592/venv/bin/python $CODE/wick_page_export.py --out $PAGE/data --layer '$LAYER' --title '$TITLE' --months $MONTHS --procs $PROCS $FARG $EXTRA | tail -4"
fi
if [ "$DO_PAGE" = 1 ]; then
  tar -c -C wick_page index.html style.css app.js vendor | ssh "${KEY[@]}" "$HOST" "mkdir -p $PAGE && tar -x -C $PAGE"
  tar -c wick_link_patch.py | ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE && tar -x -C $CODE && python3 $CODE/wick_link_patch.py /data/pages/ml/index.html"
fi
for u in wick/ wick/app.js wick/data/layers.json; do printf '%s ' "$u"; curl -s -o /dev/null -w "%{http_code}\n" "http://5.231.25.224:8090/$u"; done

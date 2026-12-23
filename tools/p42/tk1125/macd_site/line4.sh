#!/usr/bin/env bash
# TK-1125 site :8090: the fourth book, the robot that waits for the end of the bounce's ms (README.md). Run from the PC; all work is on srv.
# The trades are the stored wait run's cell 504 (br=w, post-only, no cancel at a new extreme, taken back at the end of the wave, bl=w), grid 0; no engine run.
#   bash tools/p42/tk1125/macd_site/line4.sh lots    # the reader over the stored runs and their walk: the kept lots of the cell and the grid-0 row
#   bash tools/p42/tk1125/macd_site/line4.sh export  # -> data/runs/wk-line4 (+ volumes.json) and the tick files data/book/ the page does not have yet
#   bash tools/p42/tk1125/macd_site/line4.sh check   # the index against the reader's grid-0 row
# Needs $BIN (`alpha-wickentry` with `book flight --lots`).
# A second argument `step` = the fifth book «Мелкий шаг»: the stored all-contracts run's cell 1504, the deposit over the price steps under 0.01 % only, exit at our own side's price (`--lots-own`, `--lots-step-under`).
#   bash tools/p42/tk1125/macd_site/line4.sh lots|export|check step
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
PAGE=/data/pages/ml; W=/data/tk1125/line-wait
case ${2:-} in
  "") R=/data/tk1125/site-whole; BIN=/data/tk1125/site-line/bin/alpha-wickentry; CELL=504; LAYER=w4; BOOK=wk-line4; PRICE=real;;
  step) R=/data/tk1125/site-step; BIN=$R/bin/alpha-wickentry; CELL=1504; LAYER=w5; BOOK=wk-step; PRICE=cut_own;;
  *) exit 2;;
esac
CODE=$R/code
ROOT=$(cd ../../../.. && pwd)
# the fifth book reads the runs as the stored all-contracts tables did (the same cells beside, so the same charge of an exit without a book)
lots_step() {
  A=/data/tk1125/all-coins; C=/data/tk1125/blow-elsewhere/ctx
  ssh "${KEY[@]}" "$HOST" "set -e; cd $A; mkdir -p $R/read; ln -sfn $A/run/p0 $R/dump
    $BIN book flight --run run/p0 run/p500 run/p250 run/p750 --walk walk.tsv --base-run $W/run/p0 $W/run/p500 $W/run/p250 $W/run/p750 --base-walk $W/walk.tsv --names names.tsv --out $R/read --store /data/tk1125/book-store --threads 3 --lots-cell $CELL --lots $R --lots-own --lots-step-under 0.0001 --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv | tail -3
    cat $R/grids.tsv | cut -f1-4,7,8,13-18; cut -f1-4,7,8,13-18 $R/grid0.tsv"
}
lots() {
  if [ $LAYER = w5 ]; then lots_step; return; fi
  ssh "${KEY[@]}" "$HOST" "set -e; cd $W; mkdir -p $R/read; ln -sfn $W/run/p0 $R/dump
    $BIN book flight --run $W/run/p0 $W/run/p250 $W/run/p500 $W/run/p750 --names names.tsv --walk walk.tsv --out $R/read --store /data/tk1125/book-store --threads 4 --lots-cell $CELL --lots $R
    awk -F'\t' 'NR==1 || (\$1==$CELL && \$3==\"real\")' $R/read/table.tsv | cut -f4,6,7,10,11,16"
}
put_code() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE/tk1125"
  tar -c --exclude=__pycache__ -C "$ROOT/tools/p42/tk1125" . -C "$ROOT/tools/p42" tk727_lib.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE/tk1125 && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/tk1125/"
}
export_() {
  put_code
  ssh "${KEY[@]}" "$HOST" "set -e; [ \$(df --output=avail -BG /data | tail -1 | tr -dc 0-9) -ge 17 ] || { echo 'refused: disk'; exit 4; }
    systemctl reset-failed tk1125-site-$LAYER-export 2>/dev/null || true
    systemd-run --quiet --unit=tk1125-site-$LAYER-export --collect --wait --pipe --property=Nice=19 --property=MemoryMax=30G --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 -E OMP_NUM_THREADS=1 \
      bash -c 'set -e -o pipefail; py=/data/tk592/venv/bin/python
        \$py wick_trades_export.py --page $PAGE --layers $LAYER --retune-root $R --stage $R/stage --procs 6 > $R/export.log 2>&1 || { tail -15 $R/export.log; exit 1; }
        grep -E \"^$LAYER:|^book:|^WALL|FAIL| macd \" $R/export.log | cut -c1-300
        \$py macd_site/volumes.py $PAGE/data/runs/$BOOK/trades/index.json $PAGE/data/runs/$BOOK/volumes.json 6'
    df -BG /data | tail -1"
}
check() {
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python - $PAGE/data/runs/$BOOK/trades/index.json $R/grid0.tsv $R/lots.tsv $PRICE" <<'PY'
import sys, json
import pandas as pd
j = json.load(open(sys.argv[1]))
E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
G = pd.read_csv(sys.argv[2], sep="\t")
bad = 0
for side, keep in (("all", lambda e: True), ("long", lambda e: e["lg"] == 1), ("short", lambda e: e["lg"] == 0)):
    g = G[(G["price"] == sys.argv[4]) & (G["side"] == side)].iloc[0]
    T = sorted((e for e in E if keep(e)), key=lambda e: e["close_ms"])
    cum = top = dd = 0.0
    for e in T:
        cum += e["pnl"]
        top = max(top, cum)
        dd = max(dd, top - cum)
    a = (len(T), cum, sum(e["pnl"] > 0 for e in T), dd, min(e["pnl"] for e in T))
    b = (round(g["trades"]), g["usd"], round(g["wins"]), g["dd_mean"], g["worst_usd"])
    ok = a[0] == b[0] and a[2] == b[2] and all(abs(a[i] - b[i]) < 1e-4 for i in (1, 3, 4))
    bad += not ok
    print(f"{side}: trades {a[0]} / {b[0]}, net $ {a[1]:.4f} / {b[1]:.4f}, wins {a[2]} / {b[2]}, drawdown $ {a[3]:.4f} / {b[3]:.4f}, worst $ {a[4]:.4f} / {b[4]:.4f}: {'equal' if ok else 'DIFFERS'}")
sys.exit(3 if bad else 0)
PY
}
case ${1:?lots|export|check} in lots) lots;; export) export_;; check) check;; *) exit 2;; esac

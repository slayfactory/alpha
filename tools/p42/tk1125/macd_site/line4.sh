#!/usr/bin/env bash
# TK-1125 site :8090: the fourth book, the robot that waits for the end of the bounce's ms (README.md). Run from the PC; all work is on srv.
# The trades are the stored wait run's cell 504 (br=w, post-only, no cancel at a new extreme, taken back at the end of the wave, bl=w), grid 0; no engine run.
#   bash tools/p42/tk1125/macd_site/line4.sh lots    # the reader over the stored runs and their walk: the kept lots of the cell and the grid-0 row
#   bash tools/p42/tk1125/macd_site/line4.sh export  # -> data/runs/wk-line4 (+ volumes.json) and the tick files data/book/ the page does not have yet
#   bash tools/p42/tk1125/macd_site/line4.sh check   # the index against the reader's grid-0 row
# Needs $BIN (`alpha-wickentry` with `book flight --lots`).
# A second argument `step` = the fifth book «Мелкий шаг»: cell 3404 (1504 with the stop not sent before the news of the fill, 4 ms: H-536) on every contract, the deposit over the price steps under 0.01 % only, exit at
# our own side's price, four countings (fixed / the size follows the deposit x leverage 1 / 2). Its passes and readings are `../one-clock/run.sh`
# (engine) and `../lev2/read.sh` (walk, reader, `P=` / `CELL=3404`; kept under /data/tk1125/one-clock; `PAGE` = a staging page dir); here `lots` joins the four into the exporter's input, `export` adds `index["pairs"]`
# (`../lev2/pairs.py`; `STAGE` = the exporter's stage, on the file system of `PAGE`; `FLOOR` = GB free on /data `export` asks for, 15) and `check` holds each counting against its reader's grid-0 row.
#   bash tools/p42/tk1125/macd_site/line4.sh lots|export|check step
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
PAGE=${PAGE:-/data/pages/ml}; W=${W:-/data/tk1125/line-wait}
case ${2:-} in
  "") R=${R4:-/data/tk1125/site-whole}; BIN=/data/tk1125/site-line/bin/alpha-wickentry; CELL=504; LAYER=w4; BOOK=wk-line4; PRICE=real;;
  step) LEV=${LEV:-/data/tk1125/one-clock}; R=$LEV/site; BIN=${BIN:-/data/tk1125/lev2/bin/alpha-wickentry-site}; OUT=${OUT:-out}; CELL=3404; LAYER=w5; BOOK=wk-step; PRICE=cut_own;;
  # the sixth book «Меньше риска» (H-601): cell 3405 and the three levers, the lots of `alpha-look risk-set --stage site` (../risk-set/); PAGE = a staging page dir, ../risk-set/site.sh moves the run into the page
  risk) LEV=/data/tk1125/risk-set/week; R=/data/tk1125/risk-set/site; PAGE=$R/page; OUT=out; CELL=3405; LAYER=w6; BOOK=wk-risk; DUMP=y2;;
  # the same without the take (the page's setting): `../risk-set/site.sh ... ls`; the engine's dump is the first one's
  riskls) LEV=/data/tk1125/risk-set-ls; R=$LEV/site; PAGE=$R/page; OUT=out; CELL=3405; LAYER=w7; BOOK=wk-risk-ls; DUMPDIR=/data/tk1125/risk-set/week/y2/p0;;
  # the same three books on 1 February - 31 July, fixed 500 $ at leverage 1 alone (`febjul.sh`; no 2x run and no fills-cap in the stored passes), beside the October - December ones as `<book>-fj`
  step-fj|risk-fj|riskls-fj) F=/data/tk1125/site-fj; OUT=out; LEV=$F/${2%-fj}; R=$LEV/site; PAGE=$F/page; SUF=-fj; export PAIRS=f1; WICK_START=2026-02-01; WICK_END=2026-07-31; DUMPDIR=$LEV/dump
    case $2 in step-fj) CELL=3404; LAYER=w5; BOOK=wk-step-fj;; risk-fj) CELL=3405; LAYER=w6; BOOK=wk-risk-fj;; *) CELL=3405; LAYER=w7; BOOK=wk-risk-ls-fj; DUMPDIR=$F/risk/dump; LEV=$F/risk-ls; R=$LEV/site;; esac;;
  *) exit 2;;
esac
CODE=$R/code
ROOT=$(cd ../../../.. && pwd)
lots_step() {
  put_code
  ssh "${KEY[@]}" "$HOST" "set -e; mkdir -p $R; ln -sfn ${DUMPDIR:-$LEV/${DUMP:-x2}/p0} $R/dump; PAIRS=${PAIRS:-f1,f2,r1,r2} /data/tk592/venv/bin/python $CODE/tk1125/lev2/pairs.py union $LEV/$OUT $R"
}
lots() {
  if [ $LAYER != w4 ]; then lots_step; return; fi
  ssh "${KEY[@]}" "$HOST" "set -e; cd $W; mkdir -p $R/read; ln -sfn $W/run/p0 $R/dump
    $BIN book flight --run $W/run/p0 $W/run/p250 $W/run/p500 $W/run/p750 --names names.tsv --walk walk.tsv --out $R/read --store ${STORE:-/data/tk1125/book-store} --threads 4 --lots-cell $CELL --lots $R
    awk -F'\t' 'NR==1 || (\$1==$CELL && \$3==\"real\")' $R/read/table.tsv | cut -f4,6,7,10,11,16"
}
put_code() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE/tk1125"
  tar -c --exclude=__pycache__ -C "$ROOT/tools/p42/tk1125" . -C "$ROOT/tools/p42" tk727_lib.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE/tk1125 && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/tk1125/"
}
export_() {
  put_code
  ssh "${KEY[@]}" "$HOST" "set -e; [ \$(df --output=avail -BG /data | tail -1 | tr -dc 0-9) -ge ${FLOOR:-15} ] || { echo 'refused: disk under ${FLOOR:-15} GB'; exit 4; }
    systemctl reset-failed tk1125-site-$LAYER-export 2>/dev/null || true
    systemd-run --quiet --unit=tk1125-site-$LAYER-export --collect --wait --pipe --property=Nice=19 --property=MemoryMax=30G --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 -E OMP_NUM_THREADS=1 -E WICK_END=${WICK_END:-2026-12-18} -E WICK_START=${WICK_START:-2026-10-01} -E WICK_SUFFIX=${SUF:-} -E WICK_GZ=${WICK_GZ:-0} -E PAIRS=${PAIRS:-f1,f2,r1,r2} \
      bash -c 'set -e -o pipefail; py=/data/tk592/venv/bin/python
        \$py wick_trades_export.py --page $PAGE --layers $LAYER --retune-root $R --stage ${STAGE:-$R/stage} --procs ${PROCS:-6} > $R/export.log 2>&1 || { tail -15 $R/export.log; exit 1; }
        grep -E \"^$LAYER:|^book:|^WALL|FAIL| macd \" $R/export.log | cut -c1-300
        if [ $CELL = 3404 ]; then \$py macd_site/late.py $PAGE/data/runs/$BOOK/trades/index.json $R/dump/blow-orders.tsv; fi
        if [ $LAYER != w4 ]; then \$py lev2/pairs.py index $PAGE/data/runs/$BOOK/trades/index.json ${LEV:-}/${OUT:-}; fi
        \$py macd_site/volumes.py $PAGE/data/runs/$BOOK/trades/index.json $PAGE/data/runs/$BOOK/volumes.json ${PROCS:-6}'
    df -BG /data | tail -1"
}
check() {
  if [ $LAYER != w4 ]; then ssh "${KEY[@]}" "$HOST" "PAIRS=${PAIRS:-f1,f2,r1,r2} /data/tk592/venv/bin/python $CODE/tk1125/lev2/pairs.py check $PAGE/data/runs/$BOOK/trades/index.json $LEV/$OUT"; return; fi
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

#!/usr/bin/env bash
# TK-1125 site :8090: the fourth book, the line at 4 ms (README.md). Run from the PC; all work is on srv.
#   bash tools/p42/tk1125/macd_site/line4.sh dump    # reader: the kept lots of cell 403 (walk and table made anew, the real / model rows of the cell shown beside the note's) and one engine pass of the cell, grid 0 (gate: every lot = run/p0)
#   bash tools/p42/tk1125/macd_site/line4.sh lots    # the reader's part of dump alone (walk + kept lots + grid-0 row), no engine run
#   bash tools/p42/tk1125/macd_site/line4.sh export  # -> data/runs/wk-line4 (+ volumes.json) and the tick files data/book/ the page does not have yet
#   bash tools/p42/tk1125/macd_site/line4.sh check   # the index against the reader's grid-0 row
# Needs $R/bin/alpha-wickentry (built from this branch).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
R=/data/tk1125/site-line; F=/data/tk1125/line-flight; CTX=/data/tk1125/retune-v3/ctx/one; PAGE=/data/pages/ml; CODE=$R/code
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ROOT=$(cd ../../../.. && pwd)
lots() {
  ssh "${KEY[@]}" "$HOST" "set -e; cd $F; mkdir -p $R/dump $R/read
    runs=; lat=; lat2=
    for p in 0 500 250 750; do runs=\"\$runs $F/run/p\$p\"; lat=\"\$lat /data/tk1125/line-lat/run/p\$p\"; lat2=\"\$lat2 /data/tk1125/line-lat2/run/p\$p\"; done
    walk() { out=\$1; shift; fills=\$(for d in \"\$@\"; do echo \$d/fills.tsv; done); $R/bin/alpha-wickentry book walk --fills \$fills --store /data/tk1125/book-store --stored-only --threads 8 --out \$out > \$out.summary 2> \$out.err; }
    walk $R/walk-cap.tsv \$runs; walk $R/walk-base-cap.tsv \$lat \$lat2
    $R/bin/alpha-wickentry book flight --run \$runs --base-run \$lat \$lat2 --names names.tsv --out $R/read --store /data/tk1125/book-store --threads 8 --walk $R/walk-cap.tsv --base-walk $R/walk-base-cap.tsv --lots-cell 403 --lots $R
    # the headline rows of the cell against the table the note was told from (the columns book walk has added since change no price)
    for t in $R/read/table.tsv out-cap/table.tsv; do awk -F'\t' '\$1==403 && (\$3==\"real\" || \$3==\"model\")' \$t | md5sum; done | uniq -c"
}
dump() {
  lots
  ssh "${KEY[@]}" "$HOST" "set -e; cd $F
    awk -F'\t' 'NR==1 || \$1==403' cells-p0.tsv > $R/cells.tsv
    ONLY=\$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/\$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
    systemctl reset-failed tk1125-site-line-dump 2>/dev/null || true
    flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-site-line-dump --collect --wait --pipe -p MemoryMax=40G \
      $R/bin/alpha-wickentry retune run --stage dump-site --cells $R/cells.tsv --ctx-root $CTX --blocks $BLOCKS --only \"\$ONLY\" --phases 0 --threads 8 --d0 10000 --marks --dump-fills --dump-bars --no-overlays --timeout-s 600 --out $R/dump > $R/dump.stdout.json 2> $R/dump.stderr.log
    tail -2 $R/dump.stderr.log; wc -l $R/dump/fills.tsv $R/dump/blow-orders.tsv $R/dump/bars.tsv"
  gate
}
gate() {
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python - $R/dump/fills.tsv $F/run/p0/fills.tsv" <<'PY'
import sys
import pandas as pd
def load(p):
    f = pd.read_csv(p, sep="\t", float_precision="round_trip")
    return f[(f["cell"] == 403) & (f["phase"] == 0)].sort_values(["coin", "sd", "t_in_ms", "rung", "t_out_ms"]).reset_index(drop=True)
x, y = load(sys.argv[1]), load(sys.argv[2])
d = len(x) != len(y) or sum(int((x[k] != y[k]).sum()) for k in x.columns if k != "ep")
print(f"gate lots: {len(x)} / stored {len(y)}, net $ {x['net_usd'].sum():.6f} / {y['net_usd'].sum():.6f}, differing values {int(d)}")
sys.exit(3 if d else 0)
PY
}
put_code() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE/tk1125"
  tar -c --exclude=__pycache__ -C "$ROOT/tools/p42/tk1125" . -C "$ROOT/tools/p42" tk727_lib.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE/tk1125 && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/tk1125/"
}
export_() {
  put_code
  ssh "${KEY[@]}" "$HOST" "set -e; [ \$(df --output=avail -BG /data | tail -1 | tr -dc 0-9) -ge 19 ] || { echo 'refused: disk'; exit 4; }
    systemctl reset-failed tk1125-site-line-export 2>/dev/null || true
    systemd-run --quiet --unit=tk1125-site-line-export --collect --wait --pipe --property=Nice=19 --property=MemoryMax=30G --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 -E OMP_NUM_THREADS=1 \
      bash -c 'set -e -o pipefail; py=/data/tk592/venv/bin/python
        \$py wick_trades_export.py --page $PAGE --layers w4 --retune-root $R --stage $R/stage --procs 6 > $R/export.log 2>&1 || { tail -15 $R/export.log; exit 1; }
        grep -E \"^w4:|^book:|^WALL|FAIL| macd \" $R/export.log | cut -c1-300
        \$py macd_site/volumes.py $PAGE/data/runs/wk-line4/trades/index.json $PAGE/data/runs/wk-line4/volumes.json 6'
    df -BG /data | tail -1"
}
check() {
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python - $PAGE/data/runs/wk-line4/trades/index.json $R/grid0.tsv $R/lots.tsv" <<'PY'
import sys, json
import pandas as pd
j = json.load(open(sys.argv[1]))
E = [dict(zip(j["episodes"]["cols"], r)) for r in j["episodes"]["rows"]]
G = pd.read_csv(sys.argv[2], sep="\t")
bad = 0
for side, keep in (("all", lambda e: True), ("long", lambda e: e["lg"] == 1), ("short", lambda e: e["lg"] == 0)):
    g = G[(G["price"] == "real") & (G["side"] == side)].iloc[0]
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
case ${1:?dump|lots|gate|export|check} in dump) dump;; lots) lots;; gate) gate;; export) export_;; check) check;; *) exit 2;; esac

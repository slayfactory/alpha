#!/usr/bin/env bash
# TK-1125 site :8090: the two books of the new exit beside the served one (README.md). One engine pass for both cells, one export.
#   bash tools/p42/tk1125/macd_site/books.sh dump     # cells 4220 / 4224 of the state-exit run, phase 0, no LYNUSDT -> $R/dump; gate: every lot = fills.tsv of the stored pass
#   bash tools/p42/tk1125/macd_site/books.sh export   # -> data/runs/wk-macd-n, wk-macd-s (+ volumes.json, breaks.json) and the tick files data/book/ the page does not have yet
#   bash tools/p42/tk1125/macd_site/books.sh check    # the two indexes against the stored cells: count, net, win rate; the 6/52/21 break of the page against the engine's
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
R=/data/tk1125/retune-site-books; S=/data/tk1125/state-exit; CODE=$R/code; PAGE=/data/pages/ml; CTX=/data/tk1125/retune-v3/ctx/one
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ROOT=$(cd ../../../.. && pwd)
dump() {
  ssh "${KEY[@]}" "$HOST" "set -e; mkdir -p $R/dump $R/ref
    awk -F'\t' 'NR==1 || \$1==4220 || \$1==4224' $S/cells-p0.tsv > $R/cells.tsv
    awk -F'\t' '/^#/ || \$1==\"cell\" || \$1==4220 || \$1==4224' $S/p0/book.tsv > $R/ref/book.tsv
    ONLY=\$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/\$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
    systemctl reset-failed tk1125-site-books-dump 2>/dev/null || true
    flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-site-books-dump --collect --wait --pipe -p MemoryMax=40G \
      $S/bin/new retune run --stage dump-site --cells $R/cells.tsv --ctx-root $CTX --blocks $BLOCKS --only \"\$ONLY\" --phases 0 --threads 4 --d0 10000 --marks --dump-fills --dump-bars --timeout-s 600 --out $R/dump > $R/dump.stdout.json 2> $R/dump.stderr.log
    tail -2 $R/dump.stderr.log; wc -l $R/dump/fills.tsv $R/dump/positions-all.tsv $R/dump/bars.tsv"
  gate
}
gate() {
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python - $R/dump/fills.tsv $S/p0/fills.tsv" <<'PY'
import sys
import pandas as pd
def load(p):
    f = pd.read_csv(p, sep="\t", float_precision="round_trip")
    return f[f["cell"].isin([4220, 4224]) & (f["phase"] == 0)].sort_values(["cell", "coin", "sd", "t_in_ms", "rung", "t_out_ms"]).reset_index(drop=True)
a, b = load(sys.argv[1]), load(sys.argv[2])
bad = 0
for c in (4220, 4224):
    x, y = a[a["cell"] == c].reset_index(drop=True), b[b["cell"] == c].reset_index(drop=True)
    d = len(x) != len(y)
    if not d:
        d = sum(int((x[k] != y[k]).sum()) for k in ("coin", "sd", "t_in_ms", "t_out_ms", "p_in", "p_out", "how", "net_usd"))
    bad += int(d)
    print(f"gate cell {c}: lots {len(x)} / stored {len(y)}, net {x['net_usd'].sum():.6f} / {y['net_usd'].sum():.6f}, differing values {int(d)}")
sys.exit(3 if bad else 0)
PY
}
put_code() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $CODE/tk1125 $CODE/trades-app"
  tar -c --exclude=__pycache__ -C "$ROOT/tools/p42/tk1125" . -C "$ROOT/tools/p42" tk727_lib.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE/tk1125 && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/tk1125/"
}
export_() {
  put_code
  ssh "${KEY[@]}" "$HOST" "set -e; [ \$(df --output=avail -BG /data | tail -1 | tr -dc 0-9) -ge 10 ] || { echo 'refused: less than 10 GB free on /data'; exit 4; }
    systemctl reset-failed tk1125-site-books-export 2>/dev/null || true
    systemd-run --quiet --unit=tk1125-site-books-export --collect --wait --pipe --property=Nice=19 --property=MemoryMax=30G --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 -E OMP_NUM_THREADS=1 \
      bash -c 'set -e -o pipefail; py=/data/tk592/venv/bin/python
        \$py wick_trades_export.py --page $PAGE --layers mn,mh --retune-root $R --stage $R/stage --procs 4 > $R/export.log 2>&1 || { tail -15 $R/export.log; exit 1; }
        grep -E \"^m[nh]:|^book:|^WALL|FAIL\" $R/export.log | cut -c1-200
        for b in n s; do \$py macd_site/volumes.py $PAGE/data/runs/wk-macd-\$b/trades/index.json $PAGE/data/runs/wk-macd-\$b/volumes.json 4; done'
    df -BG /data | tail -1"
  breaks
}
# wk-macd-s only: {ep: ms} of the 6/52/21 break, the engine's own (bar end of its first read, mx_hs_t_ms of macd-shape.tsv); the chart marks it, the position may leave much later
breaks() {
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python - $R/dump/macd-shape.tsv $PAGE/data/runs/wk-macd-s" <<'PY'
import sys, json
import pandas as pd
s = pd.read_csv(sys.argv[1], sep="\t")
s = s[(s["cell"] == 4224) & (s["phase"] == 0) & s["mx_hs_t_ms"].notna()]
g = s.groupby("ep").agg(t=("mx_hs_t_ms", "min"), hand=("mx_hs_hand_ms", "count"))
j = json.load(open(sys.argv[2] + "/trades/index.json"))
ep = [r[j["episodes"]["cols"].index("ep")] for r in j["episodes"]["rows"]]
out = {int(e): int(g.at[e, "t"]) for e in ep if e in g.index}
json.dump(out, open(sys.argv[2] + "/breaks.json", "w"), separators=(",", ":"))
print(f"breaks.json: {len(out)} of {len(ep)} positions have a break, led on in plus {sum(g.at[e, 'hand'] > 0 for e in out)}")
PY
}
check() {
  put_code
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python $CODE/tk1125/macd_site/books_check.py $PAGE/data/runs $S/p0"
}
case ${1:?dump|gate|export|breaks|check} in dump) dump;; gate) gate;; export) export_;; breaks) breaks;; check) check;; *) exit 2;; esac

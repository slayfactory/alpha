#!/usr/bin/env bash
# TK-1125 (site, MACD combo trades): the four H-J books of the combos grid (kb/task/TK-1125/macd-exit.md § 8) as layers of the «Сделки» tab (`#trades/wk-macd-off|stop|c2|c4/0`): ONE engine pass for four cells and one phase with `--dump-fills --dump-bars`
# (the lots as the engine walked them, every position with its margin label, the 0.25-s MACD series around every position), then `wick_trades_export.py --layers ${LAYERS:-mo,ms,mc2,mc4}` (own units, nothing killed by name), then the app registration via publish.sh.
#   bash tools/p42/tk1125/wick_trades_macd.sh dump      # engine pass: cells 0 (OFF), 1001 (OFF + stop ihs=0.1;sg=10, grid 2 id 1), 26 (C2 best), 52 (C4 best), phase 0, the tune blocks 2026-10 / 2026-11 / 2026-12 (1-18) -> /data/tk1125/retune-site-macd-nolyn/dump (without LYNUSDT, В-356); then the gate: the dump's book.tsv equals the stored no-LYN book (REFBOOK) of the same cells
#   bash tools/p42/tk1125/wick_trades_macd.sh export    # the stored book rows + the repo's tk1125 modules to srv, the exporter -> /data/pages/ml/data/runs/wk-macd-* + data/book (static files, no restart)
#   bash tools/p42/tk1125/wick_trades_macd.sh test      # test_wick_trades.py + test_wick_page.py on srv (unit tk1125-site-macd-test)
#   bash tools/p42/tk1125/wick_trades_macd.sh all       # dump + export
# Env: BIN = the alpha-wickentry binary on srv (built by `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh <BIN_OUT> build`); PROCS (default 8).
# OVERLAYS= (empty) also dumps the centre, the signals and the resting limits (the served layer wk-macd-p needs them); the default keeps --no-overlays.
# Units: tk1125-site-macd-dump (under flock /data/p42-engine.lock, MemoryMax 40G), tk1125-site-macd-export (Nice 19, MemoryMax 30G). The cell rows are the stored grid's own (cells.tsv of /data/tk1125/retune-macd/combos-grid and combos-grid2, pass H-J-p0).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
R=${R:-/data/tk1125/retune-site-macd-nolyn}; CODE=/data/tk1125/code-site-macd; PAGE=/data/pages/ml; M=/data/tk1125/retune-macd
BIN=${BIN:-/data/tk1125/retune-site-macd/bin/alpha-wickentry}
EXCL=${EXCL:-LYNUSDT}   # В-356 «лин не может быть в выборке. это неторгуемо»: out of the coin list (`--only`, as fill_cap.sh); the with-LYN dump of 21.12 stays in /data/tk1125/retune-site-macd
REFBOOK=/data/tk1125/fill-cap/dump-nolyn/book.tsv   # the stored no-LYN pass of another binary; its rows without a cap = cells 0 / 1001 / 26 / 52
CTX=/data/tk1125/retune-v3/ctx/one
ONLY="--only \$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/\$b/windows.tsv | cut -f2; done | sort -u | grep -vx '$EXCL' | paste -sd,)"
PROCS=${PROCS:-8}
ROOT=$(cd ../../.. && pwd)
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
step=${1:-all}
dump() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $R/dump $R/ref && {
    head -1 $M/combos-grid/H-J-p0/cells.tsv; awk -F'\t' 'NR>1 && (\$1==0 || \$1==26 || \$1==52)' $M/combos-grid/H-J-p0/cells.tsv
    awk -F'\t' 'BEGIN{OFS=\"\t\"} NR>1 && \$1==1 {\$1=1001; print}' $M/combos-grid2/H-J-p0/cells.tsv; } > $R/cells-macd.tsv
    awk -F'\t' '/^#/ || \$1==\"cell\" || \$1==0 || \$1==1001 || \$1==26 || \$1==52' $REFBOOK > $R/ref/book.tsv
    wc -l $R/cells-macd.tsv $R/ref/book.tsv | head -2"
  ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-site-macd-dump 2>/dev/null; flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-site-macd-dump --collect --wait --pipe -p MemoryMax=40G \
    $BIN retune run --stage dump-site --cells $R/cells-macd.tsv --ctx-root /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS $ONLY --phases 0 --threads 8 --d0 10000 --marks --dump-fills --dump-bars ${OVERLAYS---no-overlays} --timeout-s 600 --out $R/dump > $R/dump.stdout.json 2> $R/dump.stderr.log; echo rc=\$?; tail -2 $R/dump.stderr.log; wc -l $R/dump/fills.tsv $R/dump/positions-all.tsv $R/dump/positions.tsv $R/dump/bars.tsv; ls -la $R/dump/bars.tsv | cut -c1-80"
  bookcheck
}
# the gate: the dump's own book.tsv (cells 0 / 26 / 52 / 1001, phase 0) equals the stored no-LYN book (REFBOOK) of the same cells in every column (numbers to 1e-9 relative; the text columns exactly)
bookcheck() {
  ssh "${KEY[@]}" "$HOST" "/data/tk592/venv/bin/python - $R/dump/book.tsv $R/ref/book.tsv" <<'EOF'
import sys
import pandas as pd
a = pd.read_csv(sys.argv[1], sep="\t", comment="#", float_precision="round_trip")
b = pd.read_csv(sys.argv[2], sep="\t", comment="#", float_precision="round_trip")
a = a[a["cell"].isin(b["cell"].unique())].sort_values(["cell", "part", "block"]).reset_index(drop=True)
b = b.sort_values(["cell", "part", "block"]).reset_index(drop=True)
assert list(a.columns) == list(b.columns), "columns differ"
assert len(a) == len(b), f"rows {len(a)} vs {len(b)}"
bad = 0
for c in a.columns:
    for x, y in zip(a[c], b[c]):
        same = (x == y) or (isinstance(x, float) and isinstance(y, float) and (abs(x - y) <= 1e-9 * max(1.0, abs(y)) or (x != x and y != y)))
        bad += 0 if same else 1
print(f"book gate: {len(a)} rows x {len(a.columns)} columns, differing cells {bad}")
sys.exit(0 if bad == 0 else 3)
EOF
}
put_code() {
  ssh "${KEY[@]}" "$HOST" "rm -rf $CODE/tk1125.new && mkdir -p $CODE/tk1125.new $CODE/trades-app"
  tar -c --exclude=__pycache__ -C "$ROOT/tools/p42/tk1125" . -C "$ROOT/tools/p42" tk727_lib.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE/tk1125.new && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/tk1125.new/ && rm -rf $CODE/tk1125 && mv $CODE/tk1125.new $CODE/tk1125"
  tar -c --exclude=node_modules --exclude=dist -C "$ROOT/tools/p42/trades-app" src | ssh "${KEY[@]}" "$HOST" "rm -rf $CODE/trades-app/src && tar -x -C $CODE/trades-app"
}
export_() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $R/ref $CODE; df -BG /data | tail -1; [ \$(df --output=avail -BG /data | tail -1 | tr -dc 0-9) -ge 10 ] || { echo 'refused: less than 10 GB free on /data'; exit 4; }"
  put_code
  ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-site-macd-export 2>/dev/null; systemd-run --quiet --unit=tk1125-site-macd-export --collect --wait --pipe --property=Nice=19 --property=MemoryMax=30G --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 \
    /data/tk592/venv/bin/python $CODE/tk1125/wick_trades_export.py --page $PAGE --layers ${LAYERS:-mo,ms,mc2,mc4} --retune-root $R --procs $PROCS 2>&1 | tail -24; df -BG /data | tail -1"
}
tests() {
  put_code
  ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-site-macd-test 2>/dev/null; systemd-run --quiet --unit=tk1125-site-macd-test --collect --wait --pipe --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 \
    /data/tk592/venv/bin/python -m pytest -q test_wick_trades.py test_wick_page.py 2>&1 | tail -25"
}
case $step in dump) dump;; bookcheck) bookcheck;; export) export_;; test) tests;; all) dump; export_;; *) echo "usage: $0 dump|bookcheck|export|test|all"; exit 2;; esac

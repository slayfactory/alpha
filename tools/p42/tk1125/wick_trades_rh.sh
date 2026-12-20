#!/usr/bin/env bash
# TK-1125 (site, run H best): the retune book `edge:32` (run J row 32 = run H's best, E6 0.5) as a layer of the «Сделки» tab (`#trades/wk-rh/0`): ONE engine pass for one cell and one phase with `--dump-fills`
# (the lots as the engine walked them + every position with its margin label), then `wick_trades_export.py --layers rh` (own units, nothing killed by name), then the app registration via publish.sh.
#   bash tools/p42/tk1125/wick_trades_rh.sh dump      # engine pass: cell 32, phase 0, the tune blocks 2026-10 / 2026-11 / 2026-12 (1-18), `--marks --dump-fills` -> /data/tk1125/retune-site-rh/dump
#   bash tools/p42/tk1125/wick_trades_rh.sh export    # the stored run-J reference files + the repo's tk1125 modules to srv, the exporter -> /data/pages/ml/data/runs/wk-rh + data/book (static files, no restart)
#   bash tools/p42/tk1125/wick_trades_rh.sh test      # test_wick_trades.py + test_wick_page.py on srv (unit tk1125-site-runh-test)
#   bash tools/p42/tk1125/wick_trades_rh.sh all       # dump + export
# Env: BIN = the alpha-wickentry binary on srv (built by `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh <BIN_OUT> build`); PROCS (default 8).
# Units: tk1125-site-runh-dump (under flock /data/p42-engine.lock, MemoryMax 40G), tk1125-site-runh-export (Nice 19, MemoryMax 30G). Feb - Jul are never read: the blocks are fixed here.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
R=/data/tk1125/retune-site-rh; CODE=/data/tk1125/code-site-runh; PAGE=/data/pages/ml
BIN=${BIN:-/data/tk1125/retune-site-rh/bin/alpha-wickentry}
PROCS=${PROCS:-8}
ROOT=$(cd ../../.. && pwd); RJ=$ROOT/kb/task/TK-1125/retune/result/run-j
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
step=${1:-all}
dump() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $R/dump $R/ref"
  # the cell file: the header and row 32 of run J's cells-j.tsv (the book run J scored; its sha256 is in the card)
  awk -F'\t' 'NR==1 || $1==32' "$RJ/cells-j.tsv" | ssh "${KEY[@]}" "$HOST" "cat > $R/cells-32.tsv"
  ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-site-runh-dump 2>/dev/null; flock /data/p42-engine.lock systemd-run --quiet --unit=tk1125-site-runh-dump --collect --wait --pipe -p MemoryMax=40G \
    $BIN retune run --stage dump-site --cells $R/cells-32.tsv --ctx-root /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS --phases 0 --threads 8 --d0 10000 --marks --dump-fills --timeout-s 600 --out $R/dump > $R/dump.stdout.json 2> $R/dump.stderr.log; echo rc=\$?; tail -2 $R/dump.stderr.log; wc -l $R/dump/fills.tsv $R/dump/positions-all.tsv $R/dump/positions.tsv"
}
put_code() {
  ssh "${KEY[@]}" "$HOST" "rm -rf $CODE/tk1125.new && mkdir -p $CODE/tk1125.new $CODE/trades-app"
  tar -c --exclude=__pycache__ -C "$ROOT/tools/p42/tk1125" . -C "$ROOT/tools/p42" tk727_lib.py | ssh "${KEY[@]}" "$HOST" "tar -x -C $CODE/tk1125.new && cp -n /data/tk1125/code-lev2/ev_tape.py /data/tk1125/code-lev2/bars42.py $CODE/tk1125.new/ && rm -rf $CODE/tk1125 && mv $CODE/tk1125.new $CODE/tk1125"
  tar -c --exclude=node_modules --exclude=dist -C "$ROOT/tools/p42/trades-app" src | ssh "${KEY[@]}" "$HOST" "rm -rf $CODE/trades-app/src && tar -x -C $CODE/trades-app"
}
export_() {
  ssh "${KEY[@]}" "$HOST" "mkdir -p $R/ref $CODE"
  for f in book.tsv ddm/ddm-months.tsv ddm/ddm-j.md; do scp "${KEY[@]}" -q "$RJ/$f" "$HOST:$R/ref/$(basename "$f")"; done
  # the layout of the tests (ROOT = $CODE: tk1125/ and trades-app/src/ side by side), the exporter reads its modules from $CODE/tk1125
  put_code
  ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-site-runh-export 2>/dev/null; systemd-run --quiet --unit=tk1125-site-runh-export --collect --wait --pipe --property=Nice=19 --property=MemoryMax=30G --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 \
    /data/tk592/venv/bin/python $CODE/tk1125/wick_trades_export.py --page $PAGE --layers rh --retune-root $R --procs $PROCS 2>&1 | tail -14"
}
tests() {
  put_code
  ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk1125-site-runh-test 2>/dev/null; systemd-run --quiet --unit=tk1125-site-runh-test --collect --wait --pipe --working-directory=$CODE/tk1125 -E PYTHONPATH=$CODE/tk1125 -E PYTHONDONTWRITEBYTECODE=1 \
    /data/tk592/venv/bin/python -m pytest -q test_wick_trades.py test_wick_page.py 2>&1 | tail -25"
}
case $step in dump) dump;; export) export_;; test) tests;; all) dump; export_;; *) echo "usage: $0 dump|export|test|all"; exit 2;; esac

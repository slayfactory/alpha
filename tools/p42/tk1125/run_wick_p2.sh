#!/bin/bash
# TK-1125 P2 (fill model of the R2 base) on srv: run (the 1 472 fills of the R2 best run against the tape, N niced processes), agg (the per-coin tables).
# usage: STAGE=run|agg|all NPROC=4 systemd-run --unit=tk1125-p2 --property=Nice=19 --property=MemoryMax=30G bash run_wick_p2.sh
set -e
CODE=${CODE:-/data/tk1125/code-p2}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
IN=${IN:-/data/tk1125/p2-fill-model/in}      # fills.csv.gz (r2-depth-window-gate/layer-run), best-cell-per-coin.csv (r2-depth-window-gate), base-per-coin.csv (e1-exit-grid)
OUT=${OUT:-/data/tk1125/p2-fill-model/out}
cd $CODE
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_p2_fill_model.py run $IN/fills.csv.gz $OUT ${NPROC:-4}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_p2_fill_model.py agg $OUT $IN/best-cell-per-coin.csv $IN/base-per-coin.csv; echo "WALL agg $(( $(date +%s) - s )) s"; fi

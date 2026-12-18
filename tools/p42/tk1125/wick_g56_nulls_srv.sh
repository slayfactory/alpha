#!/bin/bash
# TK-1125 gap rows 5 / 6: the Rust nulls on the stop cells' walker output (alpha-wicknull --walks), on srv. Glue only (the computation is Rust, В-339).
#   systemd-run --unit=tk1125-g56nulls --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash $W/code/wick_g56_nulls_srv.sh <step> [<step> ...]
# P42_MODE=shared: a correctness run (the equality against P5b), no wall is claimed as a timing proof; the stderr json line of `null` carries the wall AND `time` the cpu seconds.
# steps:  jobs      walks.tsv (the manifest of the 8 walker outputs) + jobs.tsv (P5b's two jobs per cell)
#         null      alpha-wicknull null --walks ... --extra <P5b nullin: the four ungated references ph<P>|ref> (THR threads, default 3)
#         metrics   alpha-wicknull metrics (summary.tsv, for the equality against P5b's stored table)
#         table     nulls.csv + nulls-k.csv
#         compare   the shared cells (ctrl-live, stk-stopcap2, stk-stoppx2, stk-stoppx4, stk-rgk0.25, stk-rgk0.5) against P5b's stored csv (4 decimals) and its Python pass (1e-9): values and verdicts
W=${W:-/data/tk1125/g56nulls}
R=/data/tk1125
THR=${THR:-3}
PY=/data/tk592/venv/bin/python
BIN=$W/bin/alpha-wicknull
. $W/code/engine-lock.sh
p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
cd $W/code || exit 1
t() { local TIMEFORMAT="STEP-WALL wall=%R s user=%U s sys=%S s"; echo "STEP $(printf '%s ' "$@" | cut -c1-120)"; time "$@"; }
echo "cores $(nproc) load $(cut -d' ' -f1-3 /proc/loadavg) threads $THR"
REFS='ph0|ref,ph250|ref,ph500|ref,ph750|ref'
IN=(--walks $W/walks.tsv --extra $R/wicknull/p5b/nullin --extra-cells "$REFS")
for s in "$@"; do
  case $s in
    jobs) t $PY wick_g56_nulls.py jobs $R/wickwalk/g56/runs.tsv $W ;;
    null) mkdir -p $W/rust; t $BIN null "${IN[@]}" --jobs $W/jobs.tsv --out $W/rust --threads $THR 2>&1 | tee -a $W/null.log | tail -3 ;;
    metrics) mkdir -p $W/rust; t $BIN metrics "${IN[@]}" --out $W/rust 2>&1 | tee -a $W/null.log | tail -3 ;;
    table) t $PY wick_g56_nulls.py table $W/rust $W/tables ;;
    compare) $PY wick_null_compare.py p5b $W/rust $R/p5b-agg/summary-phase-base-cell.csv $R/wicknull/p5b/pyref-p5b.csv 2>&1 | tee $W/compare.log | tail -60 ;;
    *) echo "unknown step $s"; exit 2 ;;
  esac
done
echo "DONE $(date -u +%FT%TZ)"

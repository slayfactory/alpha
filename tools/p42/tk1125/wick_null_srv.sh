#!/bin/bash
# TK-1125: the timed run of the Rust wick nulls (alpha-wicknull) beside the Python base, on srv, under the EXCLUSIVE engine lock (a wall is claimed: nothing else runs an engine meanwhile). Glue only.
#   systemd-run --unit=tk1125-wicknull --collect -p MemoryMax=40G bash $W/code/wick_null_srv.sh <step> [<step> ...]
# steps:  export                    p5b / p7b / p9 inputs (nullin/, jobs.tsv) from the stored runs
#         pyref:<nproc>             the Python money-matched pass of P5b, the whole (8 base-phases on nproc processes): the Python base
#         pyref1                    the same on ONE process for one base-phase (ph0, W10s10): the per-core base
#         rust:<p5b|p7b|p9>:<thr>   alpha-wicknull null (threads thr) + the per-coin metrics, stderr json lines into $W/<name>/rust.log
#         rnull:<name>:<thr>:<bin>  only the null pass of binary $W/bin/<bin> (default alpha-wicknull) into $W/<name>/rust-<bin>-t<thr>/, stderr json line printed: the timing repeats
#         compare                   the equality tables against the stored csv and the pyref
# W = /data/tk1125/wicknull (code/ = a copy of tools/p42/tk1125 + tools/p42/tk1054/engine-lock.sh + engine_lock.py, bin/alpha-wicknull)
W=${W:-/data/tk1125/wicknull}
R=/data/tk1125
ROOT=$R/p7b-root   # p1-phases-r2/ + e1-exit-grid/ (the same files in p4-root / p7b-root / p8-root, md5 equal)
PY=/data/tk592/venv/bin/python
BIN=$W/bin/alpha-wicknull
export PYTHONPATH=$W/code
. $W/code/engine-lock.sh
PRIORITY=speed P42_MODE=exclusive p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
cd $W/code || exit 1
t() { local TIMEFORMAT="STEP-WALL wall=%R s user=%U s sys=%S s"; echo "STEP $(printf '%s ' "$@" | cut -c1-110)"; time "$@"; }   # wall AND cpu seconds: the cpu seconds hold under a neighbour's build, the wall does not
nproc_n=$(nproc); echo "cores $nproc_n load $(cut -d' ' -f1-3 /proc/loadavg) rustc/clippy running: $(pgrep -c -f 'rustc|clippy-driver')"
while [ $# -gt 0 ]; do
  IFS=: read -r s a1 a2 a3 <<< "$1"; shift
  case $s in
    export)
      mkdir -p $W/p5b $W/p7b $W/p9
      t $PY wick_null_export.py p5b $R/wick-p5b $ROOT $R/p5b-in/capitals.csv $W/p5b
      t $PY wick_null_export.py p7b $R/wick-p7b $R/wick-p1a $ROOT $W/p7b $R/wick-p7b/agg
      t $PY wick_null_export.py p9 $R/wick-p9 $R/wick-p7b $R/wick-r6 $ROOT $W/p9 $R/wick-p9-agg ;;
    pyref)
      n=${a1:-8}
      t $PY wick_null_pyref.py $R/wick-p5b $ROOT $R/p5b-in/capitals.csv $W/p5b/pyref-p5b.csv $n 2>&1 | tee $W/p5b/pyref.log | tail -12 ;;
    pyref1)
      t $PY wick_null_pyref.py $R/wick-p5b $ROOT $R/p5b-in/capitals.csv $W/p5b/pyref-p5b-ph0-r2.csv 1 0:W10s10 2>&1 | tee $W/p5b/pyref1.log | tail -6 ;;
    rust)
      name=$a1; thr=${a2:-8}
      mkdir -p $W/$name/rust
      t $BIN null --in $W/$name/nullin --jobs $W/$name/jobs.tsv --out $W/$name/rust --threads $thr 2>&1 | tee -a $W/$name/rust.log | tail -3
      t $BIN metrics --in $W/$name/nullin --out $W/$name/rust 2>&1 | tee -a $W/$name/rust.log | tail -3 ;;
    rnull)
      name=$a1; thr=${a2:-8}; b=${a3:-alpha-wicknull}
      mkdir -p $W/$name/rust-$b-t$thr
      t $W/bin/$b null --in $W/$name/nullin --jobs $W/$name/jobs.tsv --out $W/$name/rust-$b-t$thr --threads $thr 2>&1 | tail -3 ;;
    compare)
      $PY wick_null_compare.py p5b $W/p5b/rust $R/p5b-agg/summary-phase-base-cell.csv $W/p5b/pyref-p5b.csv 2>&1 | tee $W/p5b/compare.log | tail -40
      $PY wick_null_compare.py p7b $W/p7b/rust $R/wick-p7b/agg 2>&1 | tee $W/p7b/compare.log | tail -40
      $PY wick_null_compare.py p9 $W/p9/rust $R/wick-p9-agg 2>&1 | tee $W/p9/compare.log | tail -40 ;;
    *) echo "unknown step $s"; exit 2 ;;
  esac
done
echo "DONE $(date -u +%FT%TZ)"

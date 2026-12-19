#!/usr/bin/env bash
# TK-1125 exit T1: the worst-mark split and the month tables of README 6.9 (`alpha-wick exitworst`, src/wickwalk/exitworst.rs). Glue only.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-exit-worst --collect --wait -p MemoryMax=8G -p Nice=19 -E BIN=<alpha-wick> bash run_exitworst.sh
#   inputs in $IN: exittape-rows.tsv, exitt1.csv, exitt1-coins.tsv, exitmae.tsv, f4c/exitr1p-{z,parts,carried}.tsv; outputs in $OUT/worst and $OUT/f4c
set -u
R=${R:-/data/tk1125/exit-t1/f4c}; BIN=${BIN:?BIN: the alpha-wick binary with exitworst}
IN=${IN:-$R/in2}; OUT=${OUT:-$R/out2}
mkdir -p $OUT/worst $OUT/f4c
s=$(date +%s.%N)
$BIN exitworst --rows $IN/exittape-rows.tsv --t1-csv $IN/exitt1.csv --coins $IN/exitt1-coins.tsv --f4c $IN/f4c --mae $IN/exitmae.tsv --out $OUT/worst --f4c-out $OUT/f4c; rc=$?
echo "WALL exitworst rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/wall-worst.txt
exit $rc

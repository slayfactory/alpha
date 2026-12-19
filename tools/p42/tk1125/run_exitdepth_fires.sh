#!/usr/bin/env bash
# TK-1125 exit depth stop, after the critic's AMEND: the DESCRIPTIVE fire count of a depth stop on T1's carried legs (`alpha-wick exittape --depths`, src/wickwalk/exitfire.rs). No money verdict.
# Glue only: the computation is `alpha-wick exittape --depths`; the rows file it writes (`exittape-rows.tsv`) must equal the stored one (the check below).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-exit-depth-fires --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wick> bash run_exitdepth_fires.sh
#   the wall goes to $R/logs/wall-depth-fires.txt; outputs in $OUT (exitdepth-fires-*.{tsv,md,txt} + exittape-rows.tsv)
set -u
R=${R:-/data/tk1125/exit-t1}; BIN=${BIN:?BIN: the alpha-wick binary with exittape --depths}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
ROOT=${ROOT:-/data/p42-tk599/tick-store}; OUT=${OUT:-$R/depth-fires}; THREADS=${THREADS:-8}
DEPTHS=${DEPTHS:-2,4,8,16,32,64,100}
LABELS=${LABELS:-"r0-ph0 W10s10-ph0 r0-ph250 W10s10-ph250 r0-ph500 W10s10-ph500 r0-ph750 W10s10-ph750"}
tag() { case "$1" in r0-*) echo r3;; *) echo r2;; esac; }
ph() { echo "${1##*-ph}"; }
cache() { if [ "$1" = A ]; then echo $WA/cache/$(tag $2)-ph$(ph $2).bin; else echo $WB/cache/$(tag $2)-ph$(ph $2).bin; fi; }
fills() { if [ "$1" = A ]; then echo $WA/in/fills-$(tag $2)-ph$(ph $2).tsv; else echo $WB/entries/fills-$(tag $2)-ph$(ph $2).tsv; fi; }
mkdir -p $R/logs $OUT
args=(); for L in $LABELS; do for M in A B; do args+=(--part "$M-$L=$(fills $M $L):$(cache $M $L):$R/equity/$M-$L"); done; done
s=$(date +%s.%N)
$BIN exittape "${args[@]}" --cell ctrl-live-onepos --m 0,5,10 --root $ROOT --threads $THREADS --depths $DEPTHS --out $OUT > $R/logs/exitdepth-fires.json 2> $R/logs/exitdepth-fires.err; rc=$?
echo "WALL exittape --depths rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall-depth-fires.txt
# the rows of this pass must equal the stored rows of the registered tape read (the depth sweep changes nothing in them)
if [ -f $R/tape/exittape-rows.tsv ]; then cmp -s $R/tape/exittape-rows.tsv $OUT/exittape-rows.tsv && echo "rows equal to $R/tape/exittape-rows.tsv" | tee -a $R/logs/wall-depth-fires.txt || echo "ROWS DIFFER from $R/tape/exittape-rows.tsv" | tee -a $R/logs/wall-depth-fires.txt; fi
exit $rc

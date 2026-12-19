#!/usr/bin/env bash
# TK-1125 exit T1, F4 (c) and the drawdown profile: (1) `alpha-wick exitmae` on the listed positions (worst mark in time), (2) `alpha-wick exitr1p`: the R1' control with its carried legs walked on the raw tick store.
# Glue only: the computation is `alpha-wick exitr1p|exitmae` (src/wickwalk/exitr1p.rs, exitmae.rs); the tables are read by hand in README 6.9.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-exit-f4c --collect --wait -p MemoryMax=40G -p Nice=19 bash run_exitr1p.sh
#   inputs copied from the repo to $IN: exitt1.csv, exittape-sums.tsv, worst-positions.tsv; the wall goes to $R/logs/wall-f4c.txt
set -u
R=${R:-/data/tk1125/exit-t1}; BIN=${BIN:?BIN: the alpha-wick binary with exitr1p and exitmae}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
ROOT=${ROOT:-/data/p42-tk599/tick-store}; IN=${IN:-$R/f4c/in}; OUT=${OUT:-$R/f4c/out}; THREADS=${THREADS:-8}
LABELS=${LABELS:-"r0-ph0 W10s10-ph0 r0-ph250 W10s10-ph250 r0-ph500 W10s10-ph500 r0-ph750 W10s10-ph750"}
tag() { case "$1" in r0-*) echo r3;; *) echo r2;; esac; }
ph() { echo "${1##*-ph}"; }
cache() { if [ "$1" = A ]; then echo $WA/cache/$(tag $2)-ph$(ph $2).bin; else echo $WB/cache/$(tag $2)-ph$(ph $2).bin; fi; }
fills() { if [ "$1" = A ]; then echo $WA/in/fills-$(tag $2)-ph$(ph $2).tsv; else echo $WB/entries/fills-$(tag $2)-ph$(ph $2).tsv; fi; }
mkdir -p $R/logs $OUT
s=$(date +%s.%N)
$BIN exitmae --list $IN/worst-positions.tsv --root $ROOT --out $OUT > $R/logs/exitmae.json 2> $R/logs/exitmae.err; rc=$?
echo "WALL exitmae rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall-f4c.txt
args=(); for L in $LABELS; do for M in A B; do args+=(--part "$M-$L=$(fills $M $L):$(cache $M $L):$R/equity/$M-$L"); done; done
s=$(date +%s.%N)
$BIN exitr1p "${args[@]}" --cell ctrl-live-onepos --m 0,5,10 --root $ROOT --threads $THREADS --t1-csv $IN/exitt1.csv --tape-sums $IN/exittape-sums.tsv --out $OUT > $R/logs/exitr1p.json 2> $R/logs/exitr1p.err; rc2=$?
echo "WALL exitr1p rc=$rc2 $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall-f4c.txt
exit $((rc + rc2))

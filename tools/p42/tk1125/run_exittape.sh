#!/usr/bin/env bash
# TK-1125 T1 raw-tape read (В-345, critic F4): the carried positions that are open, lifted by a later centre or crossed in a gap, read again on the tick store.
# Glue only: the computation is `alpha-wick exittape` (src/wickwalk/exittape.rs); the tables are `exittape_tables.py`.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-exit-tape --collect --wait -p MemoryMax=40G -p Nice=19 bash run_exittape.sh
#   THREADS is not used (one pass, one coin at a time); the wall goes to $R/logs/wall-tape.txt
set -u
R=${R:-/data/tk1125/exit-t1}; BIN=${BIN:?BIN: the alpha-wick binary with the exittape command}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
ROOT=${ROOT:-/data/p42-tk599/tick-store}; OUT=${OUT:-$R/tape}
LABELS=${LABELS:-"r0-ph0 W10s10-ph0 r0-ph250 W10s10-ph250 r0-ph500 W10s10-ph500 r0-ph750 W10s10-ph750"}
tag() { case "$1" in r0-*) echo r3;; *) echo r2;; esac; }
ph() { echo "${1##*-ph}"; }
cache() { if [ "$1" = A ]; then echo $WA/cache/$(tag $2)-ph$(ph $2).bin; else echo $WB/cache/$(tag $2)-ph$(ph $2).bin; fi; }
fills() { if [ "$1" = A ]; then echo $WA/in/fills-$(tag $2)-ph$(ph $2).tsv; else echo $WB/entries/fills-$(tag $2)-ph$(ph $2).tsv; fi; }
mkdir -p $R/logs $OUT
args=(); for L in $LABELS; do for M in A B; do args+=(--part "$M-$L=$(fills $M $L):$(cache $M $L):$R/equity/$M-$L"); done; done
s=$(date +%s.%N)
$BIN exittape "${args[@]}" --cell ctrl-live-onepos --m 0,5,10 --root $ROOT --out $OUT > $R/logs/exittape.json 2> $R/logs/exittape.err; rc=$?
echo "WALL exittape rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall-tape.txt
exit $rc

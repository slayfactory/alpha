#!/usr/bin/env bash
# TK-1125 T1 (exit floor, В-345, kb/task/TK-1125/exit-and-coin/PREREG-T1.md): the 8 choices x 2 months, the base cell and the three T1 cells. Glue only: every computation is a Rust command
# (`alpha-wick walk`, `alpha-wick equity`, `alpha-wick exitt1`). Run ONLY after the prereg is registered.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-exit-t1 --collect --wait -p MemoryMax=40G -p Nice=19 bash run_exitt1.sh all
#   stages: cells | walk | equity | t1 | all; THREADS=8; LABELS="r0-ph0 ..." to run fewer choices; the walls go to $R/logs/wall.txt
set -u
R=${R:-/data/tk1125/exit-t1}; BIN=${BIN:-$R/bin/alpha-wick}; TH=${THREADS:-8}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}; OP=${OP:-/data/tk1125/one-position}; EQ=${EQ:-/data/tk1125/equity}
LABELS=${LABELS:-"r0-ph0 W10s10-ph0 r0-ph250 W10s10-ph250 r0-ph500 W10s10-ph500 r0-ph750 W10s10-ph750"}
CELLS="ctrl-live-onepos,ctrl-live-onepos-t1m0,ctrl-live-onepos-t1m5,ctrl-live-onepos-t1m10"
mkdir -p $R/logs $R/walk $R/runs $R/equity $R/out
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
tag() { case "$1" in r0-*) echo r3;; *) echo r2;; esac; }                          # label -> base (r0 = r3, W10s10 = r2)
ph() { echo "${1##*-ph}"; }
cache() { if [ "$1" = A ]; then echo $WA/cache/$(tag $2)-ph$(ph $2).bin; else echo $WB/cache/$(tag $2)-ph$(ph $2).bin; fi; }
fills() { if [ "$1" = A ]; then echo $WA/in/fills-$(tag $2)-ph$(ph $2).tsv; else echo $WB/entries/fills-$(tag $2)-ph$(ph $2).tsv; fi; }
case "${1:-}" in
cells)                                                                                 # the base row and the three T1 rows from the ctrl-live row
  awk -F'\t' '$1=="ctrl-live"' $OP/cells.one > $R/cells.row; [ "$(wc -l < $R/cells.row)" = 1 ] || { echo "cells: no single ctrl-live row"; exit 1; }
  { echo "# TK-1125 T1: the onepos base and its floor twins"; sed 's/^ctrl-live\t/ctrl-live-onepos\t/; s/$/\tonepos/' $R/cells.row
    for m in 0 5 10; do sed "s/^ctrl-live\t/ctrl-live-onepos-t1m$m\t/; s/\$/\tonepos-t1m$m/" $R/cells.row; done; } > $R/cells.t1
  md5sum $R/cells.t1 | tee -a $R/logs/wall.txt ;;
walk)
  for M in A B; do for L in $LABELS; do
    s=$(date +%s.%N); $BIN walk --fills $(fills $M $L) --cache $(cache $M $L) --cells $R/cells.t1 --out $R/walk/$M-$L --threads $TH > $R/logs/walk-$M-$L.json 2> $R/logs/walk-$M-$L.err; rc=$?; wall walk-$M-$L $rc $s; [ $rc = 0 ] || { echo "FAIL walk $M $L"; exit 1; }
  done; done ;;
equity)                                                                                # one runs line per (month, choice): the line of the stored onepos runs file with the walk dir swapped
  for M in A B; do for L in $LABELS; do
    awk -F'\t' -v l=$L -v d=$R/walk/$M-$L 'BEGIN{OFS="\t"} $1==l {$5=d; print}' $EQ/runs-onepos-$M.tsv > $R/runs/$M-$L.tsv
    [ -s $R/runs/$M-$L.tsv ] || { echo "equity: no runs line for $M $L"; exit 1; }
    s=$(date +%s.%N); $BIN equity --runs $R/runs/$M-$L.tsv --cells $CELLS --out $R/equity/$M-$L --cells-file $R/cells.t1 --fills-part $L > $R/logs/equity-$M-$L.json 2> $R/logs/equity-$M-$L.err; rc=$?; wall equity-$M-$L $rc $s; [ $rc = 0 ] || { echo "FAIL equity $M $L"; exit 1; }
  done; done ;;
t1)
  args=(); for L in $LABELS; do for M in A B; do args+=(--part "$M-$L=$(fills $M $L):$(cache $M $L):$R/equity/$M-$L"); done; done
  s=$(date +%s.%N); $BIN exitt1 "${args[@]}" --cell ctrl-live-onepos --m 0,5,10 --out $R/out > $R/logs/exitt1.json 2> $R/logs/exitt1.err; rc=$?; wall exitt1 $rc $s; [ $rc = 0 ] || exit 1 ;;
all) for st in cells walk equity t1; do bash $0 $st || { echo "STOP at $st"; exit 1; }; done ;;
*) echo "usage: $0 cells|walk|equity|t1|all"; exit 2 ;;
esac

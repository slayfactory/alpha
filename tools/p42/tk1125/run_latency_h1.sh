#!/bin/bash
# TK-1125 gap row 12 (H1): the count statement of the order latency 6 / 4 / 3 / 2 ms on ctrl-live (prereg PS-1422, `kb/task/TK-1125/latency-msgs-prereg.md` § 7, § 10 B).
# Glue only: every computation is a Rust command (`alpha-wickentry run --lat`, `alpha-wick cache / walk / latency`).
# usage (srv): THREADS=8 bash run_latency_h1.sh entriesA|entriesB|gate|walkA|walkB|latencyA|latencyB   — one stage per call, each under the engine lock; the walls go to $R/logs/wall.txt
# Order: entriesA, entriesB -> gate (nothing is read before it passes) -> walkA, walkB -> latencyA, latencyB.
set -u
R=${R:-/data/tk1125/latency-msgs}; BIN=${BIN:-$R/bin}; TH=${THREADS:-8}
LOCK=${LOCK:-/data/p42-engine.lock}
W=/data/tk1125/wickwalk
CTX_A=/data/tk1125/wick-entries/ctx;  CTX_B=/data/tk1125/r7-month-b/ctx
MON_A=2026-10-14:2026-11-13;           MON_B=2026-09-14:2026-10-13
STORED_FILLS_A=/data/tk1125/wick-entries/out7;  STORED_FILLS_B=/data/tk1125/r7-month-b/run/entries
STORED_WALK_A=$W/g56/out;  STORED_WALK_B=/data/tk1125/r7-month-b/run/walk     # A: g56-<tag>, B: <tag>
CAPS_A=/data/tk1125/r7-capital/a-walker/capitals.csv;  CAPS_B=/data/tk1125/r7-month-b/run/capital/capitals.csv
LATS=${LATS:-6,4,3,2}
mkdir -p $R/logs $R/h1
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
tags() { for t in r3 r2; do for ph in 0 250 500 750; do echo $t-ph$ph; done; done; }
walkdir_stored() { if [ $1 = A ]; then echo $STORED_WALK_A/g56-$2; else echo $STORED_WALK_B/$2; fi; }
case "${1:-}" in
cells)                                                                               # the ctrl-live row of the stored G56 cells file
  awk -F'\t' 'NR==1 || $1=="ctrl-live"' $W/g56/cells-g56.tsv > $R/h1/cells1.tsv
  [ "$(grep -vc '^#' $R/h1/cells1.tsv)" = 1 ] || { echo "cells1: not 1 row"; exit 1; }
  md5sum $R/h1/cells1.tsv | tee -a $R/logs/wall.txt ;;
entriesA|entriesB)                                                                   # one entry pass per month, the latencies as a list, all coins and parts in one process
  M=${1#entries}; eval CTX=\$CTX_$M MON=\$MON_$M; X=""; [ $M = B ] && X="--cut-end"
  mkdir -p $R/h1/$M/entries
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wickentry run --ctx $CTX --out $R/h1/$M/entries --threads $TH --month $MON $X --lat $LATS > $R/logs/h1-entries$M.json 2> $R/logs/h1-entries$M.err; rc=$?; wall h1-entries$M $rc $s ;;
gate)                                                                                # lat 4 entries equal the stored fills (16 of 16, the `cap` column ignored); one part re-walked: rows.f64 equal the stored ones
  : > $R/logs/h1-gate.txt
  for M in A B; do
    eval S=\$STORED_FILLS_$M
    for t in r3 r2; do for ph in 0 250 500 750; do
      n=fills-$t-ph$ph.tsv
      if cmp -s <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' $R/h1/$M/entries/$n) <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' $S/$n); then echo "EQ $M $n" >> $R/logs/h1-gate.txt; else echo "DIFF $M $n" >> $R/logs/h1-gate.txt; fi
    done; done
    mkdir -p $R/h1/$M/gate; tag=r3-ph0
    flock $LOCK $BIN/alpha-wick cache --fills $R/h1/$M/entries/fills-$tag.tsv --out $R/h1/$M/gate/$tag.bin --threads $TH > $R/logs/h1-gate-cache$M.json 2> $R/logs/h1-gate-cache$M.err
    flock $LOCK $BIN/alpha-wick walk --fills $R/h1/$M/entries/fills-$tag.tsv --cache $R/h1/$M/gate/$tag.bin --cells $R/h1/cells1.tsv --out $R/h1/$M/gate/walk-$tag --threads $TH > $R/logs/h1-gate-walk$M.json 2> $R/logs/h1-gate-walk$M.err
    # the stored walk holds more cells (ctrl-live is cell 0, its rows come first in the file): the new file must equal the same-length prefix
    NW=$R/h1/$M/gate/walk-$tag/rows.f64; SW=$(walkdir_stored $M $tag)/rows.f64
    if head -c $(stat -c %s $NW) $SW | cmp -s - $NW; then echo "WALKEQ $M $tag $(stat -c %s $NW) bytes" >> $R/logs/h1-gate.txt; else echo "WALKDIFF $M $tag" >> $R/logs/h1-gate.txt; fi
  done
  echo "EQ: $(grep -c '^EQ' $R/logs/h1-gate.txt) of 16, DIFF: $(grep -c '^DIFF' $R/logs/h1-gate.txt)"; grep '^WALK' $R/logs/h1-gate.txt ;;
walkA|walkB)                                                                         # per part and latency other than 4: the tape cache from the fills, the ctrl-live cell
  M=${1#walk}; mkdir -p $R/h1/$M/cache $R/h1/$M/walk
  for l in $(echo $LATS | tr ',' ' '); do [ $l = 4 ] && continue
    for tag in $(tags); do
      t=${tag%-ph*}; ph=${tag#*-ph}; F=$R/h1/$M/entries/fills-$t-L$l-ph$ph.tsv; N=$t-L$l-ph$ph
      s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick cache --fills $F --out $R/h1/$M/cache/$N.bin --threads $TH > $R/logs/h1-cache-$M-$N.json 2> $R/logs/h1-cache-$M-$N.err; rc=$?; wall h1-cache-$M-$N $rc $s
      s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick walk --fills $F --cache $R/h1/$M/cache/$N.bin --cells $R/h1/cells1.tsv --out $R/h1/$M/walk/$N --threads $TH > $R/logs/h1-walk-$M-$N.json 2> $R/logs/h1-walk-$M-$N.err; rc=$?; wall h1-walk-$M-$N $rc $s
      rm -f $R/h1/$M/cache/$N.bin
    done
  done ;;
latencyA|latencyB)                                                                   # the spec of the month and the count tables
  M=${1#latency}; eval CAPS=\$CAPS_$M; SP=$R/h1/$M/spec.tsv; : > $SP
  for l in $(echo $LATS | tr ',' ' '); do for tag in $(tags); do
    t=${tag%-ph*}; ph=${tag#*-ph}
    if [ $l = 4 ]; then F=$R/h1/$M/entries/fills-$tag.tsv; D=$(walkdir_stored $M $tag); C=$R/h1/$M/entries/cross-$tag.tsv
    else N=$t-L$l-ph$ph; F=$R/h1/$M/entries/fills-$N.tsv; D=$R/h1/$M/walk/$N; C=$R/h1/$M/entries/cross-$N.tsv; fi
    printf '%s\t%s\t%s\t%s\t%s\n' $l $tag $F $D $C >> $SP
  done; done
  mkdir -p $R/h1/$M/tables
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick latency --spec $SP --caps $CAPS --out $R/h1/$M/tables --label $M > $R/logs/h1-latency$M.json 2> $R/logs/h1-latency$M.err; rc=$?; wall h1-latency$M $rc $s ;;
*) echo "usage: $0 cells|entriesA|entriesB|gate|walkA|walkB|latencyA|latencyB"; exit 2 ;;
esac

#!/bin/bash
# TK-1125 gap rows 5 / 6 on the Rust walker, on srv (one run engine at a time: the caller wraps it in `flock /data/p42-engine.lock`).
# usage: run_wick_g56.sh <binary alpha-wick> <threads, <= 3>   — writes /data/tk1125/wickwalk/g56/{out,logs,tables}
# 1. the walker's own equality on ONE base-phase (r3-ph0): the 102 cells + the 5 P5d cells with the new binary, bit for bit against the old binary's files and against the stored Python runs;
# 2. the 47 stop cells on the 8 base-phases (the caches of the earlier walker run are reused: the tape is not decoded again);
# 3. the tables (`alpha-wick tables`).
set -u
B=${1:?binary}; TH=${2:-3}
W=/data/tk1125/wickwalk; G=$W/g56; R=/data/tk1125; P=/data/tk592/venv/bin/python
mkdir -p $G/out $G/logs $G/tables
: > $G/logs/wall.txt; : > $G/logs/equality.jsonl
wall() { local s=$(date +%s.%N); "$@"; local rc=$?; local e=$(date +%s.%N); echo "WALL $* rc=$rc $(awk -v a=$s -v b=$e 'BEGIN{printf "%.1f", b-a}') s" | tee -a $G/logs/wall.txt; return $rc; }
# 1. equality on r3-ph0
wall $B walk --fills $W/in/fills-r3-ph0.tsv --cache $W/cache/r3-ph0.bin --cells $W/in/cells102.tsv --out $G/out/eq102-r3-ph0 --threads $TH > $G/logs/eq102.out 2>&1
wall $B walk --fills $W/in/fills-r3-ph0.tsv --cache $W/cache/r3-ph0.bin --cells $W/in/cells-p5d.tsv --out $G/out/eqp5d-r3-ph0 --threads $TH > $G/logs/eqp5d.out 2>&1
for f in rows.f64 m.f64 cells.txt; do
  cmp $G/out/eq102-r3-ph0/$f $W/out/cells102-r3-ph0-t3/$f && echo "CMP eq102 $f identical to the old binary's file" | tee -a $G/logs/equality.txt
  cmp $G/out/eqp5d-r3-ph0/$f $W/out/cells-p5d-r3-ph0-t3/$f && echo "CMP eqp5d $f identical to the old binary's file" | tee -a $G/logs/equality.txt
done
$P $W/py/wick_walk_compare.py $G/out/eq102-r3-ph0 r3-ph0 $R/wick-p5b/run-r3-ph0.npz $R/wick-p5c/run-r3-ph0.npz:@p5c >> $G/logs/equality.jsonl
$P $W/py/wick_walk_compare.py $G/out/eqp5d-r3-ph0 p5d-r3-ph0 $R/wick-p5d/run-r3-ph0.npz >> $G/logs/equality.jsonl
# 2. the stop cells
: > $G/runs.tsv
for tag in r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750; do
  wall $B walk --fills $W/in/fills-$tag.tsv --cache $W/cache/$tag.bin --cells $G/cells-g56.tsv --out $G/out/g56-$tag --threads $TH > $G/logs/walk-g56-$tag.out 2> $G/logs/walk-g56-$tag.err
  base=${tag%%-*}; ph=${tag##*ph}; [ $base = r3 ] && bn="R0 gate cell" || bn="W10s10"
  printf '%s\t%s\t%s\t%s\t%s\n' $tag "$bn" $ph $W/in/fills-$tag.tsv $G/out/g56-$tag >> $G/runs.tsv
done
# equality of the six control cells against the stored runs (found by name; the new cells are `not_found`)
for tag in r3-ph0 r2-ph500; do
  $P $W/py/wick_walk_compare.py $G/out/g56-$tag g56-$tag $R/wick-p5b/run-$tag.npz $R/wick-p5d/run-$tag.npz >> $G/logs/equality.jsonl
done
# 3. the tables
wall $B tables --runs $G/runs.tsv --out $G/tables > $G/logs/tables.out 2>&1
echo ALLDONE >> $G/logs/wall.txt

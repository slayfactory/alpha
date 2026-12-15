#!/bin/bash
# TK-1112 part D: the null built into the sweep on the real TK-1110 sweep r1 (the ladder sweep, 104 626 080 variants, 745 200 boxes, K0N, spec r1_lad.txt) on srv.
#   systemd-run --unit=tk1112-null --collect -p MemoryMax=50G -p Nice=10 bash null_check.sh <new bin> <old bin> <src dir> <out dir> [steps: sweeps pair equal]
# Steps (the engine lock is held for all of them, one run engine at a time):
#   sweeps  the sweep r1 with the new binary, the null off (--null-draws 0) and on (400 draws), and with the OLD binary (the tree before part D); walls and engine idle shares to walls.tsv
#   pair    top.csv and the sorted dump records of the three runs and of the stored TK-1110 run (md5 / sha256), the null of the on-run against `xsweepnull` on its own dump
#   equal   `xsweepnull --reference` on the STORED TK-1110 panel (r1 + the base cell r0a:0) at 1000 draws, seed 1111 (the seed of the stored xnull run): the fast null against `select::flip_null`
set -uo pipefail
NEW=${1:?new binary}; OLD=${2:?old binary}; SRC=${3:?source dir}; OUT=${4:?out dir}; shift 4
STEPS=${*:-sweeps pair equal}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
R=${R:-/data/tk1110/runs}; TB=${TB:-/data/tk1108/run5/tables}; GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; ENT=${ENT:-/data/tk1108/x_entry.txt}
SPEC=$SRC/kb/task/TK-1110/specs/r1_lad.txt; THREADS=${THREADS:-8}
mkdir -p $OUT; . $HERE/../tk1054/engine-lock.sh; PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
e0=$(sed -n 1p $ENT)
tabs() { local w d=""; for w in $(ls $TB); do d="$d --table $TB/$w/x_e25_cn"; done; echo "$d"; }
sweep() {  # <name> <bin> [extra flags]
  local name=$1 bin=$2; shift 2; rm -rf $OUT/$name
  local s=$(date +%s%3N) c0; c0=$(awk '{print $1}' /proc/uptime)
  $bin breakout xgrid $(tabs) --graph $GRAPH --entry "$e0" --spec $SPEC --out $OUT/$name --threads $THREADS --fc --dump --verify-boxes 2 --topk 1000 "$@" > $OUT/$name.log 2>&1; local rc=$?
  local w=$(( $(date +%s%3N) - s ))
  echo -e "$name\trc=$rc\twall_ms=$w\t$(python3 -c "import json;j=json.load(open('$OUT/$name/run.json'));print('variants=%d walks=%d distinct=%s eval_wall_s=%.2f cpu_s=%.1f null_wall_s=%s'%(j['variants'],j['walks'],j.get('distinct_result_vectors'),j['wall_s'],j['cpu_s'],(j.get('null') or {}).get('wall_s')))" 2>&1)" | tee -a $OUT/walls.tsv
}
for st in $STEPS; do
  case $st in
    sweeps) sweep off $NEW --null-draws 0; sweep on $NEW --null-draws 400; sweep old $OLD; sweep off2 $NEW --null-draws 0; sweep on2 $NEW --null-draws 400;;
    pair)
      python3 $HERE/null_compare.py digests $R/r1 $OUT/off $OUT/on $OUT/old $OUT/on2 > $OUT/pair.txt 2>&1; echo "pair digests rc=$?"; cat $OUT/pair.txt
      $NEW breakout xsweepnull --runs $OUT/on --base $R/r0a:0 --draws 400 --seed 1112 --min-train 5 --threads $THREADS --out $OUT/stored-of-on > $OUT/stored-of-on.log 2>&1; echo "xsweepnull of the on-run rc=$?"
      python3 $HERE/null_compare.py builtin $OUT/on/run.json $OUT/stored-of-on/sweepnull.json | tee -a $OUT/pair.txt;;
    equal)
      s=$(date +%s%3N)
      $NEW breakout xsweepnull --runs $R/r1 --base $R/r0a:0 --draws 1000 --seed 1111 --min-train 5 --threads $THREADS --reference --out $OUT/equal > $OUT/equal.log 2>&1; echo "xsweepnull --reference rc=$? wall_ms=$(( $(date +%s%3N) - s ))" | tee -a $OUT/walls.tsv
      tail -n 12 $OUT/equal.log;;
    *) echo "unknown step $st"; exit 2;;
  esac
done

#!/usr/bin/env bash
# TK-1125 retune run I, step 4: the best books of run I + the run-H best (the same book as row 0 of run I) + both live controls on the OPEN tune windows, one run per window class of run G
# (i kept by the stored rules, ii dropped by D7 only, iii dropped by D4, iv floor unknown, open = all), book v3. Tune months only, no stage 3, Feb - Jul unread. Glue only: every computation is `alpha-wickentry retune run`.
# The context cuts (open windows, class split) are run G's, read-only: `$G/ctx-cls/<class>` (the cut is a function of the windows and tape, not of the cells).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-i-open --collect --wait -p MemoryMax=40G -E BE=<alpha-wickentry> bash run_i_open.sh <cells-open.tsv> [classes]
set -u
CELLS=${1:?cells-open.tsv}; CLASSES=${2:-"i ii iii iv open"}
BE=${BE:?BE: the alpha-wickentry binary}
I=${I:-/data/tk1125/retune-i}; G=${G:-/data/tk1125/run-g}; TH=${THREADS:-8}; O=$I/open
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
mkdir -p "$O"; : > "$O/wall.txt"; ln -sfn "$G/ctx-cls" "$O/ctx-cls"
cp "$CELLS" "$O/cells-open.tsv"
t() { date +%s.%N; }
wall() { echo "WALL $1 rc=$3 $(awk -v a=$2 -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$O/wall.txt"; }
for c in $CLASSES; do
  o=$O/g-$c; mkdir -p "$o"; s=$(t)
  "$BE" retune run --stage "g-$c" --cells "$CELLS" --ctx-root "$G/ctx-cls/$c" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --out "$o" > "$o/stdout.json" 2> "$o/stderr.log"; rc=$?
  wall "retune run $c" "$s" $rc
  [ $rc -eq 0 ] || { echo "class $c failed, see $o/stderr.log"; tail -3 "$o/stderr.log"; }
done

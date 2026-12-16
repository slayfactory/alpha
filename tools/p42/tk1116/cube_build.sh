#!/bin/bash
# TK-1116 part K: write the per-signal cube of a stored table set with the producer's own pass, gate the producer's output, prove the cube (srv).
#   bash cube_build.sh <alpha binary> <tables root> <cube dir> <work dir> [windows…]      env: THREADS (8), LAYOUT ({w}/batch/super), PLAIN=1 also run the default pass (no --cube) and compare it
# The source tables are linked, never changed: <work>/tables/<w>/xtable.* -> the source; the native columns and the cube are rebuilt beside the links, in one process per tick-root family (the roots are
# tried in order per coin-day, so windows of different families keep their own order) — `breakout xcols --table … --cube <cube dir>`, the BTC minute closes of the set end in one file.
#  1 md5 gate: <work>/tables/<w>/xcols.bin byte-equal to the stored xcols.bin of the source (the producer's default output does not move with --cube); PLAIN=1: the default pass too
#  2 Rust check: `xcols --cube … --check-cube` — the fills of the cube equal the producer's on the 14 checked fire columns, every row
#  3 numpy proof + the feature walls: cube_proof.py
set -uo pipefail
BIN=${1:?binary}; SRC=${2:?tables root}; CUBE=${3:?cube dir}; WORK=${4:?work dir}; shift 4
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
THREADS=${THREADS:-8}; LAYOUT=${LAYOUT:-"{w}/batch/super"}
T25=/data/tk1055/r/tk904w/ticks; T47=/data/tk1055/r/tk947w/ticks; T26=/data/p42-tk599/tick-store
roots() { case $1 in y*) echo "--ticks $T25 --ticks $T26" ;; m0*) echo "--ticks $T47 --ticks $T26 --ticks $T25" ;; *) echo "--ticks $T26 --ticks $T25" ;; esac; }
fam_of() { case $1 in y*) echo y ;; m0*) echo m ;; *) echo o ;; esac; }
srcdir() { echo "$SRC/${LAYOUT//\{w\}/$1}"; }
rc=0
mkdir -p "$WORK/tables" "$CUBE"
for w in $WINS; do
  mkdir -p "$WORK/tables/$w"
  for f in xtable.json xtable.bin; do ln -sfn "$(srcdir $w)/$f" "$WORK/tables/$w/$f"; done
  rm -f "$WORK/tables/$w"/xcols.*
done
# one pass over all windows: <label> <tables dir> [extra xcols args]; prints the wall and the sum of the per-window walls the producer reports
run_pass() {
  local label=$1 base=$2; shift 2
  local s0 out; s0=$(date +%s.%N); out=$(mktemp)
  for fam in y m o; do
    local tabs="" r=""
    for w in $WINS; do [ "$(fam_of $w)" = "$fam" ] && { tabs="$tabs --table $base/$w"; r=$(roots $w); }; done
    [ -z "$tabs" ] && continue
    "$BIN" breakout xcols $tabs $r --threads "$THREADS" "$@" 2>&1 | tee -a "$out" | cut -c1-230
  done
  echo "pass $label: wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s, sum of the per-window producer walls $(grep '^xcols ' "$out" | grep -oE 'wall [0-9.]+s' | awk '{gsub(/[^0-9.]/,"",$2); t+=$2} END{printf "%.1f", t}') s"
  rm -f "$out"
}
if [ "${PLAIN:-0}" = 1 ]; then
  # the default pass first (it also warms the page cache of the tick files), then the cube pass, then the default pass again: the walls are compared in the card
  for w in $WINS; do mkdir -p "$WORK/plain/$w"; for f in xtable.json xtable.bin; do ln -sfn "$(srcdir $w)/$f" "$WORK/plain/$w/$f"; done; rm -f "$WORK/plain/$w"/xcols.*; done
  run_pass "default 1" "$WORK/plain"
fi
run_pass "with --cube" "$WORK/tables" --cube "$CUBE"
if [ "${PLAIN:-0}" = 1 ]; then
  run_pass "default 2" "$WORK/plain"
  echo "== 1b the default pass: xcols.bin equal to the stored one =="
  for w in $WINS; do
    if cmp -s "$WORK/plain/$w/xcols.bin" "$(srcdir $w)/xcols.bin"; then echo "$w default xcols.bin equal"; else echo "$w default xcols.bin DIFFERENT"; rc=1; fi
  done
fi
echo "== 1 md5 gate: xcols.bin of the cube pass vs the stored one =="
for w in $WINS; do
  if cmp -s "$WORK/tables/$w/xcols.bin" "$(srcdir $w)/xcols.bin"; then echo "$w xcols.bin equal ($(md5sum < "$WORK/tables/$w/xcols.bin" | cut -c1-12))"; else echo "$w xcols.bin DIFFERENT"; rc=1; fi
done
echo "== 2 Rust check: the cube's fills vs the producer's on the 14 checked fire columns =="
tabs=""; for w in $WINS; do tabs="$tabs --table $WORK/tables/$w"; done
"$BIN" breakout xcols $tabs --cube "$CUBE" --check-cube 2>&1 | cut -c1-230 || rc=1
echo "== 3 numpy proof and walls =="
python3 "$HERE/cube_proof.py" --cold --tables "$WORK/tables" --layout "{w}" --cube "$CUBE" $WINS || rc=1
exit $rc

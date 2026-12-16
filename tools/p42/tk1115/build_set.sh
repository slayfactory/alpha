#!/bin/bash
# TK-1115 part L: build a table SET for the idea lane — a batch directory per window of ONE unfiltered entry config (`breakout tick` with P42_XBATCH, the engine lock, the signal cache) and the native
# columns beside each superset table (`breakout xcols`, one process per tick-root family). Setup, once per set: the idea loop (idea.sh) never repeats it.
#   systemd-run --unit=tk1115-set --collect -p MemoryMax=40G -p Nice=10 bash build_set.sh <bin> <set name> <base line file> [windows…]
# result: /data/tk1115/sets/<set>/<w>/batch  (+ a sets/<set>.sh to be written by hand: SET_BATCH='/data/tk1115/sets/<set>/{w}/batch')
set -uo pipefail
BIN=${1:?binary}; NAME=${2:?set name}; LINE=${3:?base line file (first line = the unfiltered config a …)}; shift 3
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
OUT=${SETS_ROOT:-/data/tk1115/sets}/$NAME; mkdir -p "$OUT"
T25=/data/tk1055/r/tk904w/ticks; T47=/data/tk1055/r/tk947w/ticks; T26=/data/p42-tk599/tick-store
roots() { case $1 in y*) echo "--ticks $T25 --ticks $T26" ;; m0*) echo "--ticks $T47 --ticks $T26 --ticks $T25" ;; *) echo "--ticks $T26 --ticks $T25" ;; esac; }
grep -vE '^\s*(#|$)' "$LINE" | head -1 > "$OUT/variants.txt"
s0=$(date +%s.%N)
for w in $WINS; do
  [ -f "$OUT/$w/batch/xbatch.json" ] && { echo "$w batch exists"; continue; }
  SIGC=${SIGC:-/data/tk1108b/sigcache} THREADS=${THREADS:-8} bash "$HERE/../tk1108/batch_bench.sh" "$BIN" "$OUT/variants.txt" "$w" batch "$OUT/$w" 2>&1 | grep -E "BENCH|FAIL|xgrid batch" | cut -c1-260
done
echo "batches wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
# the native columns, one process per tick-root family (the roots are tried in order per coin-day, so windows of different families keep their own order)
s1=$(date +%s.%N)
for fam in y m o; do
  tabs=""; r=""
  for w in $WINS; do
    case $w in y*) f=y ;; m0*) f=m ;; *) f=o ;; esac
    [ "$f" = "$fam" ] && [ ! -f "$OUT/$w/batch/super/xcols.json" ] && { tabs="$tabs --table $OUT/$w/batch/super"; r=$(roots $w); }
  done
  [ -n "$tabs" ] && "$BIN" breakout xcols $tabs $r --threads "${THREADS:-8}" 2>&1 | cut -c1-200
done
echo "native columns wall $(awk -v a="$s1" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
for w in $WINS; do "$BIN" breakout xcols --table "$OUT/$w/batch/super" --check 2>&1 | tail -1 | cut -c1-200; done

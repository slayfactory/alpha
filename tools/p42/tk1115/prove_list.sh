#!/bin/bash
# TK-1115 part LL — the proof of the list lane. A list that IS phase 1's stream must build phase 1's tables, byte for byte.
#   systemd-run --unit=tk1115ll-prove --collect -p MemoryMax=40G -p Nice=10 bash prove_list.sh <bin> <lists dir> <reference set dir> <new set name> [windows…]
#   <lists dir>          `dump_lists.sh`'s `<out>/lists` (one epoch-ms file per window: the whole phase-1 stream of that window)
#   <reference set dir>  the phase-1 set the list stream must reproduce, e.g. /data/tk1115/sets/u16 (same base line)
# A  the set from the lists (`SIGLIST=<lists dir> build_set.sh`, wall printed) → per window the md5 of batch/xbatch.json, xmask.bin, super/xtable.bin, super/xtable.json, super/xcols.bin, super/xcols.json against the
#    reference; a window that differs gets the field comparator (`cmp_tables.py`: which section, which field, first row).
# B  (env FILTER_LINES=<variants file with fa/fo/fv lines>, FILTER_WINS="y10 m03") the engine's feature filter with a list: per window the batch of those lines by phase 1 (`batch-full`) and by the list (`batch-ext`),
#    md5 of the batch directory files. The filter line is the part-X probe's reason for the refusal lifted in `compute.rs`.
# env: THREADS (8), SETS_ROOT (/data/tk1115/sets), PROOF_OUT (<SETS_ROOT>/<new>/proof)
set -uo pipefail
BIN=${1:?binary}; LISTS=${2:?lists dir}; REF=${3:?reference set dir}; NAME=${4:?new set name}; shift 4
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
SETS_ROOT=${SETS_ROOT:-/data/tk1115/sets}; NEW=$SETS_ROOT/$NAME; PROOF=${PROOF_OUT:-$NEW/proof}; mkdir -p "$PROOF"
FILES="batch/xbatch.json batch/xmask.bin batch/super/xtable.bin batch/super/xtable.json batch/super/xcols.bin batch/super/xcols.json"
md() { [ -f "$1" ] && md5sum "$1" | cut -c1-12 || echo absent; }

# ── A: the set from the lists against the phase-1 set ──
s0=$(date +%s.%N)
SIGLIST=$LISTS SETS_ROOT=$SETS_ROOT THREADS=${THREADS:-8} bash "$HERE/build_set.sh" "$BIN" "$NAME" "$REF/variants.txt" $WINS > "$PROOF/build.log" 2>&1; rc=$?
wall=$(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}')
echo "A: build_set list mode rc=$rc wall $wall s (log $PROOF/build.log)"; grep -E "list rows|WARN|FAIL|wall" "$PROOF/build.log" | cut -c1-200
printf 'window\tlist_rows\tsignals\tequal_files\tdifferent_files\n' > "$PROOF/A.tsv"
ndiff=0
for w in $WINS; do
  eq=0; df=""
  for f in $FILES; do
    a=$(md "$REF/$w/$f"); b=$(md "$NEW/$w/$f")
    if [ "$a" = "$b" ] && [ "$a" != absent ]; then eq=$((eq+1)); else df="$df ${f#batch/}($a/$b)"; fi
  done
  st=$(awk -F'\t' -v w="$w" '$1==w{print $2"\t"$3}' "$NEW/list-stats.tsv" 2>/dev/null); [ -n "$st" ] || st="?	?"
  printf '%s\t%s\t%s\t%s\n' "$w" "$st" "$eq/6" "${df:-none}" >> "$PROOF/A.tsv"
  if [ -n "$df" ]; then
    ndiff=$((ndiff+1))
    echo "A: $w DIFFERENT:$df"
    python3 "$HERE/cmp_tables.py" "$REF/$w/batch/super" "$NEW/$w/batch/super" 2>&1 | grep -vE "EQUAL$" | head -14 | sed "s/^/    [$w] /"
  fi
done
echo "A: windows $(echo $WINS | wc -w), windows with every file equal $(( $(echo $WINS | wc -w) - ndiff ))"; cat "$PROOF/A.tsv"

# ── B: the filter with a list ──
if [ -n "${FILTER_LINES:-}" ]; then
  for w in ${FILTER_WINS:-y10 m03}; do
    for m in batch-full batch-ext; do
      d=$PROOF/B/$w/$m; rm -rf "$d"; mkdir -p "$d"
      EXT_LIST=$LISTS SIGC=${SIGC:-/data/tk1108b/sigcache} THREADS=${THREADS:-8} bash "$HERE/../tk1108/batch_bench.sh" "$BIN" "$FILTER_LINES" "$w" $m "$d" 2>&1 | grep -E "BENCH|FAIL|ext-entries" | cut -c1-220
    done
    eq=0; df=""
    for f in batch/xbatch.json batch/xmask.bin batch/super/xtable.bin batch/super/xtable.json; do
      a=$(md "$PROOF/B/$w/batch-full/$f"); b=$(md "$PROOF/B/$w/batch-ext/$f")
      if [ "$a" = "$b" ] && [ "$a" != absent ]; then eq=$((eq+1)); else df="$df $f($a/$b)"; fi
    done
    echo "B: $w filter lines $(grep -cvE '^\s*(#|$)' "$FILTER_LINES"): $eq/4 files equal, phase 1 vs list${df:+, DIFFERENT:$df}"
  done
fi

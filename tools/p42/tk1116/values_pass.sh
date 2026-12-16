#!/bin/bash
# TK-1116 batched values: build the table set of N level / entry VALUES (one engine variant line each) either one value after another or in ONE pass per window, and compare them.
#   systemd-run --unit=tk1116-bv --collect -p MemoryMax=20G -p Nice=10 [-E P42_MODE=shared] bash values_pass.sh <mode> <bin> <values file> <out dir> <windows…>
# mode sep    one `breakout tick` per value and window (the master path: `batch_bench.sh … batch` of ONE line, as `build_set.sh` runs it), then `breakout xcols` on its super table
#      bat    ONE `breakout tick` per window over all the value lines (`P42_XBATCH`: phase 1 per distinct signal key in one pass, ONE union table), then ONE `breakout xcols` on the union
#      eq-sep the master reference for the md5 gate: the engine's own single-table hook per value (`P42_XTABLE`, `batch_bench.sh … single`), no native columns
#      eq-bat `bat` + `P42_XBATCH_SPLIT=<out>/split/<w>`: the table set of every value written as its own directory (binary of TK-1116 `batch.rs write_split`)
#      eq     compares <out>/split/<w>/<id>/{xtable.json,xtable.bin,xtable.xm} with <out>/single/<id>/<w>/tables/<id>/… (eq-sep) by md5 (the map `xtable.xm` except its mtime field) and prints `EQ <window> <id> <n equal>/<n files>`
# values file: one engine variant line per value, `<id> key=value …` (as for `breakout tick --variants`); ids unique.
# env: THREADS (8), SIGC (signal cache dir; EMPTY by default here = no cache, the phase 1 of every pass is computed: a fresh value), XCOLS_THREADS (3), LOCK_HELD (1: the caller holds the engine lock),
#      ENGINE_LOCK_SH, P42_MODE (shared | exclusive, read by the lock), TIMES=1 (print the wall of every step, `TIME <mode> <window> <step> <s>`)
# Wall times of the steps go to stdout as `TIME` lines; a failed step prints `FAIL …` and the script exits 1.
set -uo pipefail
MODE=${1:?mode}; BIN=${2:?binary}; VAL=${3:?values file}; OUT=${4:?out dir}; shift 4
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BB=$HERE/../tk1108/batch_bench.sh
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-$HERE/../tk1054/engine-lock.sh}
export SIGC=${SIGC-}   # the batch_bench default is the shared cache; here empty unless given (every pass computes phase 1)
export THREADS=${THREADS:-8}
T25=/data/tk1055/r/tk904w/ticks; T47=/data/tk1055/r/tk947w/ticks; T26=/data/p42-tk599/tick-store
roots() { case $1 in y*) echo "--ticks $T25 --ticks $T26" ;; m0*) echo "--ticks $T47 --ticks $T26 --ticks $T25" ;; *) echo "--ticks $T26 --ticks $T25" ;; esac; }
XTJ=${XCOLS_THREADS:-3}
now() { date +%s.%N; }
el() { awk -v a="$1" -v b="$2" 'BEGIN{printf "%.2f", b-a}'; }
tm() { [ "${TIMES:-1}" = 1 ] && echo "TIME $MODE $1 $2 $3"; }
fail() { echo "FAIL $*"; exit 1; }
LOCKED=0
if [ "${LOCK_HELD:-0}" != 1 ]; then   # one lock hold for the whole script, every child runs with LOCK_HELD=1
  . "$ENGINE_LOCK_SH"; PRIORITY=speed p42_lock_acquire || fail "lock"
  LOCKED=1
fi
export LOCK_HELD=1
xcols_on() { # <window> <super dir>
  local s0 s1; s0=$(now)
  "$BIN" breakout xcols --table "$2" $(roots "$1") --threads "$XTJ" > "$2/../xcols.log" 2>&1 || fail "xcols $1 $2"
  s1=$(now); tm "$1" xcols "$(el "$s0" "$s1")"
}
lines() { grep -vE '^\s*(#|$)' "$VAL"; }
ids() { lines | cut -d' ' -f1; }
case $MODE in
  sep)
    for w in $WINS; do
      while read -r id; do
        d=$OUT/sep/$id/$w; mkdir -p "$d"; lines | awk -v i="$id" '$1==i' > "$d/variants.txt"
        s0=$(now); bash "$BB" "$BIN" "$d/variants.txt" "$w" batch "$d" 2>&1 | grep -E "BENCH|FAIL" | cut -c1-200; s1=$(now); tm "$w" "tick:$id" "$(el "$s0" "$s1")"
        [ -f "$d/batch/xbatch.json" ] || fail "batch $w $id"
        xcols_on "$w" "$d/batch/super"
      done < <(ids)
    done ;;
  bat|eq-bat)
    for w in $WINS; do
      d=$OUT/bat/$w; mkdir -p "$d"
      [ "$MODE" = eq-bat ] && export P42_XBATCH_SPLIT=$OUT/split/$w
      s0=$(now); bash "$BB" "$BIN" "$VAL" "$w" batch "$d" 2>&1 | grep -E "BENCH|FAIL" | cut -c1-200; s1=$(now); tm "$w" tick "$(el "$s0" "$s1")"
      unset P42_XBATCH_SPLIT
      [ -f "$d/batch/xbatch.json" ] || fail "batch $w"
      xcols_on "$w" "$d/batch/super"
    done ;;
  eq-sep)
    while read -r id; do
      for w in $WINS; do
        d=$OUT/single/$id/$w; mkdir -p "$d"; lines | awk -v i="$id" '$1==i' > "$d/variants.txt"
        s0=$(now); bash "$BB" "$BIN" "$d/variants.txt" "$w" single "$d" 2>&1 | grep -E "BENCH|FAIL" | cut -c1-200; s1=$(now); tm "$w" "single:$id" "$(el "$s0" "$s1")"
        [ -f "$d/tables/$id/xtable.bin" ] || fail "single $w $id"
      done
    done < <(ids) ;;
  eq)
    bad=0
    for w in $WINS; do
      while read -r id; do
        n=0; e=0
        for f in xtable.json xtable.bin xtable.xm; do
          a=$OUT/split/$w/$id/$f; b=$OUT/single/$id/$w/tables/$id/$f
          [ -f "$a" ] && [ -f "$b" ] || { echo "MISSING $w $id $f"; bad=1; continue; }
          n=$((n+1))
          if [ "$f" = xtable.xm ]; then   # the map header carries the mtime of xtable.bin (bytes 40..47, `table_map.rs`): everything else of the map must be equal
            cmp -s -n 40 "$a" "$b" && cmp -s -i 48 "$a" "$b" && e=$((e+1))
          else [ "$(md5sum < "$a")" = "$(md5sum < "$b")" ] && e=$((e+1)); fi
        done
        echo "EQ $w $id $e/$n"; [ "$e" = "$n" ] && [ "$n" -gt 0 ] || bad=1
      done < <(ids)
    done
    [ $bad = 0 ] && echo "EQ-ALL equal" || { echo "EQ-ALL DIFFERENT"; exit 1; } ;;
  *) echo "mode?"; exit 2 ;;
esac
[ $LOCKED = 1 ] && p42_lock_release
echo "DONE $MODE"

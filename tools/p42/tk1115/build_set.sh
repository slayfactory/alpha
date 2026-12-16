#!/bin/bash
# TK-1115 part L: build a table SET for the idea lane — a batch directory per window of ONE unfiltered entry config (`breakout tick` with P42_XBATCH, the engine lock, the signal cache) and the native
# columns beside each superset table (`breakout xcols`, one process per tick-root family). Setup, once per set: the idea loop (idea.sh) never repeats it.
#   systemd-run --unit=tk1115-set --collect -p MemoryMax=40G -p Nice=10 bash build_set.sh <bin> <set name> <base line file> [windows…]
# result: /data/tk1115/sets/<set>/<w>/batch  (+ a sets/<set>.sh to be written by hand: SET_BATCH='/data/tk1115/sets/<set>/{w}/batch')
# LIST MODE (part LL): `SIGLIST=<file | dir> … build_set.sh …` — the signals come from a LIST instead of phase 1 (`breakout tick --ext-entries`; no phase 1, no signal cache; a new level definition or trigger from new code needs no
#   engine rebuild). SIGLIST = ONE file `id,sym,sig_ms,side,lp_e8` in EPOCH ms for all windows (each window takes its rows from its grid start to the end of its last owned day) or a DIRECTORY of `<window>.csv` (one window's own
#   stream: `dump_lists.sh` writes the phase-1 streams so). The file and the window rows are converted to the engine's grid ms by `siglist.py`; the engine counts the rows it could not stand on a trade (`list-stats.tsv`).
#   The binary must be the one with the list parser of TK-1115 (repeated level ids, phase 1's tie order, filters with a list).
#   After the tables the list mode prints `list why:` (rows that enter the table, the engine trades of the base line, the portfolio refusals, the entry rule refusals stale / beyond / zone) and a WARN when under half the rows enter (TK-1116; `list-why.tsv`).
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
MODE=batch
if [ -n "${SIGLIST:-}" ]; then   # list mode: the list's identity is kept beside the set, a set is never reused for another list
  [ -e "$SIGLIST" ] || { echo "build_set: no list $SIGLIST" >&2; exit 2; }
  MODE=batch-ext; export EXT_LIST=$SIGLIST
  if [ -d "$SIGLIST" ]; then LSHA=$(cd "$SIGLIST" && for w in $WINS; do sha256sum "$w.csv" 2>/dev/null || echo "$w missing"; done | sha256sum | cut -c1-16); else LSHA=$(sha256sum "$SIGLIST" | cut -c1-16); fi
  if [ -f "$OUT/list.sha" ] && [ "$(cat "$OUT/list.sha")" != "$LSHA" ]; then echo "build_set: the set $NAME was built from another list ($(cat "$OUT/list.sha")), this one is $LSHA — another set name" >&2; exit 2; fi
  echo "$LSHA" > "$OUT/list.sha"; echo "$SIGLIST" > "$OUT/list.path"
fi
for w in $WINS; do
  [ -f "$OUT/$w/batch/xbatch.json" ] && { echo "$w batch exists"; continue; }
  SIGC=${SIGC:-/data/tk1108b/sigcache} THREADS=${THREADS:-8} bash "$HERE/../tk1108/batch_bench.sh" "$BIN" "$OUT/variants.txt" "$w" $MODE "$OUT/$w" 2>&1 | grep -E "BENCH|FAIL|xgrid batch|ext-entries|siglist" | cut -c1-260
done
echo "batches wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
if [ "$MODE" = batch-ext ]; then   # what the engine did with the rows of each window (a row it cannot stand on a trade is counted, not an error: the list must say why)
  : > "$OUT/list-stats.tsv"; bad=0
  for w in $WINS; do
    l=$(grep -h '^ext-entries short' "$OUT/$w/log" 2>/dev/null | tail -1)
    set -- $(echo "$l" | sed -nE 's/.*строк ([0-9]+), сигналов ([0-9]+), без суток ([0-9]+), без сделки ≤ sig_ms ([0-9]+).*/\1 \2 \3 \4/p')
    if [ $# -ne 4 ]; then echo "build_set: window $w has no list line in its log (the batch failed? $OUT/$w/log)" >&2; bad=1; continue; fi
    printf '%s\t%s\t%s\t%s\t%s\n' "$w" "$1" "$2" "$3" "$4" >> "$OUT/list-stats.tsv"
    [ "$3" = 0 ] && [ "$4" = 0 ] || echo "build_set: WARN window $w: list rows $1, signals $2, rows without a day file $3, rows without a trade <= sig_ms $4 (the list's sig_ms is off the tape for those)"
  done
  awk -F'\t' '{r+=$2; u+=$3; d+=$4; t+=$5} END{printf "list rows %d, signals %d, without day %d, without trade %d (per window: list-stats.tsv)\n", r, u, d, t}' "$OUT/list-stats.tsv"
  # what the helper did not hand to the engine, summed over the windows (a file row not taken by a window: outside its span, the other side, a coin of another window's universe)
  cat "$OUT"/*/siglist.txt 2>/dev/null | sed -nE "s/.*file rows ([0-9]+), kept ([0-9]+) .*before the first signal day ([0-9]+), after the last owned day ([0-9]+), long ([0-9]+) \(dropped\), not in the window's universe ([0-9]+) .*/\1 \2 \3 \4 \5 \6/p" \
    | awk '{f+=$1; k+=$2; a+=$3; b+=$4; c+=$5; d+=$6} END{printf "helper: window slices of %d file-row visits, kept %d; not taken: before the first signal day (T0 + 14 d) %d, after the last owned day %d, long side %d, coin not in the window universe %d\n", f, k, a, b, c, d}'
  # TK-1116: why the rows did or did not trade — the entry rule's refusals by reason (stale / beyond / zone), the portfolio's, the rows that entered the table; a WARN when under half enter (`list-why.tsv`)
  python3 "$HERE/list_why.py" "$OUT" "$(cut -d' ' -f1 "$OUT/variants.txt")" $WINS
  # the engine's filter counters of the batches (`filter_[cands,dropped,no_key,no_value]`, only when the entry line carries `fa fo fv`): a row whose key is not in the ftab PASSES the filter, so a list whose sig_ms do not meet the ftab runs
  # unfiltered and only this count shows it — WARN above 1 % (the rule is `key_gap` in idea_lib.py), exit 3 when every candidate is without a key. Read from the meta.json of the batches, so a cached set warns again
  python3 "$HERE/idea_lib.py" keycheck --set-dir "$OUT" --windows "$WINS" || bad=1
  [ "$bad" = 0 ] || exit 3
fi
# the native columns, one process per tick-root family (the roots are tried in order per coin-day, so windows of different families keep their own order). TK-1115 part LL: the families run AT THE SAME TIME
# (`XCOLS_PAR=1`, default; 0 = one after the other as before): three processes on THREADS/3 threads each; the output of every window is the same bytes either way (proof A compares xcols.bin)
s1=$(date +%s.%N)
XT=${THREADS:-8}; [ "${XCOLS_PAR:-1}" = 1 ] && XT=$(( (XT + 2) / 3 ))
for fam in y m o; do
  tabs=""; r=""
  for w in $WINS; do
    case $w in y*) f=y ;; m0*) f=m ;; *) f=o ;; esac
    [ "$f" = "$fam" ] && [ ! -f "$OUT/$w/batch/super/xcols.json" ] && { tabs="$tabs --table $OUT/$w/batch/super"; r=$(roots $w); }
  done
  if [ -n "$tabs" ]; then
    if [ "${XCOLS_PAR:-1}" = 1 ]; then "$BIN" breakout xcols $tabs $r --threads "$XT" > "$OUT/xcols-$fam.log" 2>&1 &
    else "$BIN" breakout xcols $tabs $r --threads "$XT" 2>&1 | cut -c1-200; fi
  fi
done
wait
for fam in y m o; do [ -f "$OUT/xcols-$fam.log" ] && { cut -c1-200 "$OUT/xcols-$fam.log"; rm -f "$OUT/xcols-$fam.log"; }; done
echo "native columns wall $(awk -v a="$s1" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
for w in $WINS; do "$BIN" breakout xcols --table "$OUT/$w/batch/super" --check 2>&1 | tail -1 | cut -c1-200; done

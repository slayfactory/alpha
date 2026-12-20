#!/usr/bin/env bash
# TK-1125 month C windows: `alpha-wickwin build` (the armed windows, the frozen / skipped sets; src/wickwin/). Glue only: the computation is the Rust binary; the wall goes to $OUT/wall.txt.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-wickwin --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wickwin> [-E IN=.. -E OUT=.. -E RANK=.. -E DAY1=..] bash run_wickwin.sh
#   stored A / B (equality gate):  IN=/data/tk1125/win/in-ab OUT=/data/tk1125/win/out-ab (defaults), then `wickwin_inputs.py npz` / `windows` compare to the stored files
#   month C:                       IN=<dir with syms.txt attrs.tsv events.tsv> RANK=<alpha-wickfit watch dir> DAY1=2026-12-13 OUT=/data/tk1125/win/out-c
set -u
BIN=${BIN:?BIN: the alpha-wickwin binary}
IN=${IN:-/data/tk1125/win/in-ab}; OUT=${OUT:-/data/tk1125/win/out-ab}; THREADS=${THREADS:-8}; DAY1=${DAY1:-2026-11-13}
ROOT=${ROOT:-/data/p42-tk599/tick-store}
args=(build --inputs "$IN" --out "$OUT" --root "$ROOT" --day1 "$DAY1" --threads "$THREADS" --bf)
[ -n "${RANK:-}" ] && args+=(--rank "$RANK")
[ -n "${EXTRA:-}" ] && args+=($EXTRA)   # e.g. EXTRA="--strict-known false" (the default: strict past 13.11.2026, the stored rule of 5 known bursts before)
mkdir -p "$OUT"
s=$(date +%s.%N)
"$BIN" "${args[@]}" > "$OUT/build.out" 2> "$OUT/build.err"; rc=$?
echo "WALL alpha-wickwin build rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s (threads $THREADS, day1 $DAY1)" | tee -a "$OUT/wall.txt"
exit $rc

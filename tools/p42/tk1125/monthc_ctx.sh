#!/usr/bin/env bash
# TK-1125 month C: `alpha-wickwin ctx` (the Rust `wick_entry_export.py ctx`) over the windows of `alpha-wickwin build`. Glue only: the computation is the Rust binary; the wall goes to stdout.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-ctx-c --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wickwin> [-E IN=.. -E RANK=.. -E WINS=.. -E OUT=.. -E DAY1=.. -E MS1=..] bash monthc_ctx.sh
#   month C through 13.12 (defaults): windows 14.11 - 13.12.2026 (R7_MS0=1794614400000, R7_MS1=1797206400000), NATR files of 367 days
#   through 19.12: IN=/data/tk1125/win/in-c19 RANK=/data/tk1125/win/watch-c19 WINS=/data/tk1125/win/out-c19 OUT=/data/tk1125/win/ctx-c19 DAY1=2026-12-19 MS1=1797724800000
set -u
BIN=${BIN:?BIN: the alpha-wickwin binary}
IN=${IN:-/data/tk1125/win/in-c}; RANK=${RANK:-/data/tk1125/win/watch-c}; WINS=${WINS:-/data/tk1125/win/out-c}; OUT=${OUT:-/data/tk1125/win/ctx-c}
DAY1=${DAY1:-2026-12-13}; MS0=${MS0:-1794614400000}; MS1=${MS1:-1797206400000}; THREADS=${THREADS:-8}
s=$(date +%s.%N)
"$BIN" ctx --inputs "$IN" --rank "$RANK" --wins "$WINS" --out "$OUT" --day1 "$DAY1" --ms0 "$MS0" --ms1 "$MS1" --threads "$THREADS"; rc=$?
echo "WALL alpha-wickwin ctx rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.2f", b-a}') s (day1 $DAY1, ms0 $MS0, ms1 $MS1)"
exit $rc

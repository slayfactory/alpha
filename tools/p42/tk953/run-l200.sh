#!/bin/bash
# TK-953 beside (descriptive, after the batch): c5n at lat 200 ms into the batch windows as <w>/c5nl200 (the base side of the 200 ms numbers; no gate).
#   systemd-run --unit=tk953-l200 --collect -p MemoryMax=40G -p CPUQuota=650% -p Nice=15 --setenv=TK953_BIN=… bash /data/tk953/code/run-l200.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. /data/tk936/code/windows.sh
BIN=${TK953_BIN:?binary}
ROOT=/data/tk953
LOG=$ROOT/run-l200.log
export P42_XE=/data/tk951/x/xe.csv
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || fail "lock busy > 60 min"
eng() {  # <window> <ticks> <symbols file> <batch dir>
  local o=$4.l200; rm -rf "$o"
  P42_T0=${P42_WT0[$1]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$1]} --trades ${P42_TRADES[$1]} --variants "$HERE/cells-l200.txt" --out "$o" --symbols "$(cat "$3")" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > "$o.log" 2>&1 || fail "engine $1"
  rm -rf "$4/c5nl200"; mv "$o/c5nl200" "$4/" && rm -rf "$o" "$o.log"; say "$1 done"
}
for w in y07 y08 y09 y10 y11 y12; do eng $w $P42_TICKS25 ${P42_SYMS[$w]} $ROOT/y25/$w; done
for w in $P42_WINS; do eng $w $P42_TICKS ${P42_SYMS[$w]} $ROOT/y26/$w; done
eng fwd $P42_TICKS "$(p42_fwd_syms)" $ROOT/y26/fwd
say "done"

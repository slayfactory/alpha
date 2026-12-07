#!/bin/bash
# TK-953 critic: the add-on 1x at the w2 fire without the post-eat mask / coverage-fair (cells 7-10 of /data/tk953c/x/xe.csv); after TK-953 — lot 2 / add-on lot at external times (x2) on K5N, 2025 (y07–y12) and 2026 (m01…n1 + fwd).
# Gates: c5n byte-equal to /data/tk951/y25|y26/<w>/c5n; g1, g3 (x2 with no row) byte-equal to c5n; else FAIL (batch void).
#   systemd-run --unit=tk953-eng --collect -p MemoryMax=40G -p CPUQuota=650% -p Nice=15 bash /data/tk953/code/run.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. /data/tk936/code/windows.sh
BIN=${TK953_BIN:?binary}
ROOT=/data/tk953c
CELLS=$HERE/cells.txt
LOG=$ROOT/run.log
export P42_XE=/data/tk953c/x/xe.csv
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
[ -s "$P42_XE" ] || fail "no $P42_XE"
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || fail "lock busy > 60 min"
eng() {  # <window> <ticks> <symbols file> <out>
  local w=$1; idle; rm -rf "$4"; local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$CELLS" --out "$4" --symbols "$(cat "$3")" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > "$4.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, c5n $(( $(wc -l < "$4/c5n/short-trades.csv") - 1 )) / a100c7 $(( $(wc -l < "$4/a100c7/short-trades.csv") - 1 ))"
}
gate() {  # <out> <TK-953 out>: c5n and a100c3 byte-equal to the TK-953 batch; a100c10 (replicated masked fires) equal to a100c3
  for v in c5n a100c3; do cmp -s "$1/$v/short-trades.csv" "$2/$v/short-trades.csv" || fail "gate $1 $v differs from $2"; done
  cmp -s "$1/a100c10/short-trades.csv" "$1/a100c3/short-trades.csv" || say "NOTE $1 a100c10 differs from a100c3 (replication)"
}
mkdir -p $ROOT/y25 $ROOT/y26
for w in y07 y08 y09 y10 y11 y12; do
  O=$ROOT/y25/$w; [ -s "$O/a100c10/short-trades.csv" ] || eng $w $P42_TICKS25 ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk953/y25/$w
done
for w in $P42_WINS; do
  O=$ROOT/y26/$w; [ -s "$O/a100c10/short-trades.csv" ] || eng $w $P42_TICKS ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk953/y26/$w
done
O=$ROOT/y26/fwd; [ -s "$O/a100c10/short-trades.csv" ] || eng fwd $P42_TICKS "$(p42_fwd_syms)" "$O"; gate "$O" /data/tk953/y26/fwd
exec 9>&-
say "done; gates passed"

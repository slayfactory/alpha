#!/bin/bash
# TK-954 (prereg PS-1230): ONE engine batch — skip (xk), cut lot 2 (x2c), exit (xx), eat entry (xe), lot 2 at fire (x2f) on K5N, 2025 (y07–y12) and 2026 (m01…n1 + fwd).
# Gate: c5n byte-equal to /data/tk951/y25|y26/<w>/c5n; else FAIL (batch void).
#   TK954_BIN=/data/tk954/bin/alpha systemd-run --unit=tk954-eng --collect -p MemoryMax=24G -p CPUQuota=600% -p Nice=15 -E TK954_BIN bash /data/tk954/code/run.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. /data/tk936/code/windows.sh
BIN=${TK954_BIN:?binary}
ROOT=/data/tk954
CELLS=$ROOT/x/cells.txt
LOG=$ROOT/run.log
export P42_XE=$ROOT/x/xe.csv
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
    --threads 6 --cap-gb 17 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > "$4.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, c5n $(( $(wc -l < "$4/c5n/short-trades.csv") - 1 )) / x350 $(( $(wc -l < "$4/x350/short-trades.csv") - 1 ))"
}
gate() { cmp -s "$1/c5n/short-trades.csv" "$2/c5n/short-trades.csv" || fail "gate $1 c5n differs from $2"; }
mkdir -p $ROOT/y25 $ROOT/y26
for w in y07 y08 y09 y10 y11 y12; do
  O=$ROOT/y25/$w; [ -s "$O/x480/short-trades.csv" ] || eng $w $P42_TICKS25 ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk951/y25/$w
done
for w in $P42_WINS; do
  O=$ROOT/y26/$w; [ -s "$O/x480/short-trades.csv" ] || eng $w $P42_TICKS ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk951/y26/$w
done
O=$ROOT/y26/fwd; [ -s "$O/x480/short-trades.csv" ] || eng fwd $P42_TICKS "$(p42_fwd_syms)" "$O"; gate "$O" /data/tk951/y26/fwd
exec 9>&-
say "done; gates passed"

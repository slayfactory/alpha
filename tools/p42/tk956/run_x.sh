#!/bin/bash
# TK-956 (prereg PS-1240): ONE engine batch on K5N — step 2 xe / x2 at the eat fires, step 3 xk skips; 2025 y08–y12 (В-266: no data before 28.06.2025 → y03–y07 out, y07's warm-up starts 11.06), 2026 m01…n1.
# Gate: c5n byte-equal to /data/tk951/y25|y26/<w>/c5n; else FAIL (batch void).
#   systemd-run --unit=tk956-x --collect -p MemoryMax=24G -p CPUQuota=250% -p Nice=15 bash /data/tk956/code/tk956/run_x.sh [root]
# Amendment 09.12 (critic S2): step 3 runs first as its own batch (root /data/tk956/x3, cells from `build_x.py - xk.csv`), step 2 later
# (root /data/tk956/x, `build_x.py fires.csv - …`); the same binary, windows and gate.
set -uo pipefail
. /data/tk936/code/windows.sh
BIN=/data/tk954/bin/alpha
ROOT=${1:-/data/tk956/x}
CELLS=$ROOT/cells.txt
LOG=$ROOT/run.log
export P42_XE=$ROOT/xe.csv
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ "$(md5sum < $BIN | cut -c1-8)" = 8a9ce172 ] || fail "binary md5"
[ -s "$P42_XE" ] && [ -s "$CELLS" ] || fail "no cells / xe"
exec 9>>/data/p42-engine.lock
flock -w 36000 9 || fail "lock busy"
eng() {  # <window> <ticks> <symbols file> <out>
  local w=$1; idle; rm -rf "$4"; mkdir -p "$(dirname "$4")"; local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$CELLS" --out "$4" --symbols "$(cat "$3")" \
    --threads 4 --cap-gb 17 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > "$4.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, c5n $(( $(wc -l < "$4/c5n/short-trades.csv") - 1 ))"
}
gate() { cmp -s "$1/c5n/short-trades.csv" "$2/c5n/short-trades.csv" || fail "gate $1 c5n differs from $2"; }
LAST=$(tail -1 $CELLS | cut -d" " -f1)
for w in y08 y09 y10 y11 y12; do
  O=$ROOT/y25/$w; [ -s "$O/$LAST/short-trades.csv" ] || eng $w $P42_TICKS25 ${P42_SYMS[$w]} "$O"
  gate "$O" /data/tk951/y25/$w
done
for w in $P42_WINS; do
  O=$ROOT/y26/$w; [ -s "$O/$LAST/short-trades.csv" ] || eng $w $P42_TICKS ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk951/y26/$w
done
exec 9>&-
say "done; gates passed"

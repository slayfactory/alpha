#!/bin/bash
# TK-928 (PS-1199): ONE engine batch — e 0,25 on K0 / K0N / K5N, 2025 (y01–y12) and 2026 (m01…n1 + fwd), --keep-orders.
# Gate: bases c0 / cn / c5n byte-equal to /data/tk921/y25|y26/<w>; 2025 cne25 / c5ne25 byte-equal to /data/tk925/run/<w>/a; else FAIL (batch void).
#   systemd-run --unit=tk928-eng --collect -p MemoryMax=40G -p CPUQuota=650% -p Nice=15 bash /data/tk928/code/run.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/windows.sh"
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
ROOT=/data/tk928
CELLS=$HERE/cells.txt
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || fail "lock busy > 60 min"
eng() {  # <window> <ticks> <symbols file> <out>
  local w=$1; idle; rm -rf "$4"; local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$CELLS" --out "$4" --symbols "$(cat "$3")" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > "$4.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, cn $(( $(wc -l < "$4/cn/short-trades.csv") - 1 )) / cne25 $(( $(wc -l < "$4/cne25/short-trades.csv") - 1 ))"
}
gate() {  # <out> <ref dir> <cells…>
  local o=$1 r=$2; shift 2
  for c in "$@"; do cmp -s "$o/$c/short-trades.csv" "$r/$c/short-trades.csv" || fail "gate $o $c differs from $r"; done
}
mkdir -p $ROOT/y25 $ROOT/y26
for w in $P42_WINS25; do
  O=$ROOT/y25/$w; [ -s "$O/c5ne25/short-trades.csv" ] || eng $w $P42_TICKS25 ${P42_SYMS[$w]} "$O"
  gate "$O" /data/tk921/y25/$w c0 cn c5n; gate "$O" /data/tk925/run/$w/a cne25 c5ne25
done
for w in $P42_WINS; do
  O=$ROOT/y26/$w; [ -s "$O/c5ne25/short-trades.csv" ] || eng $w $P42_TICKS ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk921/y26/$w c0 cn c5n
done
O=$ROOT/y26/fwd; [ -s "$O/c5ne25/short-trades.csv" ] || eng fwd $P42_TICKS "$(p42_fwd_syms)" "$O"; gate "$O" /data/tk921/y26/fwd c0 cn c5n
exec 9>&-
say "done; gates passed"

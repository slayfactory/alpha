#!/bin/bash
# TK-921 item 3: nc24 = 190 000 on 2025 and 2026 — the bases c0 / cn / c5n (gate: byte-equal to the TK-904 / TK-903 trade files)
# beside the same three cells without the key (c0x / cnx / c5nx). One engine process under /data/p42-engine.lock, the bot excluded, 6 threads.
#   systemd-run --unit=tk921-nc24 --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk921/code/run_nc24.sh
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/windows.sh"
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
ROOT=/data/tk921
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
  rm -f "$4"/*/short-orders.csv "$4"/*/short-lots.csv
  say "$w: $(( $(date +%s) - s )) s, cn $(( $(wc -l < "$4/cn/short-trades.csv") - 1 )) / cnx $(( $(wc -l < "$4/cnx/short-trades.csv") - 1 )) trades"
}
gate() {  # <out> <reference dir of the window>
  for c in c0 cn c5n; do cmp -s "$1/$c/short-trades.csv" "$2/$c/short-trades.csv" && say "gate $1 $c byte-equal" || { say "DIFF $1 $c vs $2"; echo "$1 $c" >> "$ROOT/diff.txt"; }; done
}
mkdir -p $ROOT/y25 $ROOT/y26
for w in $P42_WINS25; do
  O=$ROOT/y25/$w; [ -s "$O/c5nx/short-trades.csv" ] || eng $w $P42_TICKS25 ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk904/run/hist/$w
done
for w in $P42_WINS; do
  O=$ROOT/y26/$w; [ -s "$O/c5nx/short-trades.csv" ] || eng $w $P42_TICKS ${P42_SYMS[$w]} "$O"; gate "$O" /data/tk903/gate/hist/$w
done
O=$ROOT/y26/fwd; [ -s "$O/c5nx/short-trades.csv" ] || eng fwd $P42_TICKS "$(p42_fwd_syms)" "$O"; gate "$O" /data/tk903/gate/fwd
exec 9>&-
say "done"

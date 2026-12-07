#!/bin/bash
# TK-934 item 3 (PS-1205): far take H10 with the far part exiting on a market-wide short-liquidation spike — TK-929 binary, key fzy=1, synthetic P42_ALT (mkt.py).
#   run.sh <series name: flat | W5Xp90 | W5Xp97 | W60Xp90 | W60Xp97>
# cells: c0 / cn / c5n + fp=50 fz=10000 fza=-1 fzf=-1 fzt=1440 fzy=1 (= H10 + fzy). Windows y06…y12 (2025 H2 entries start 30.06), 2026 m01…n1, fwd.
# Gate (flat): every cell byte-equal to the TK-918 H10 <base>f50s25t24 (history), forward — prefix (the window grows).
# ONE engine process at a time under /data/p42-engine.lock; 6 threads.
#   systemd-run --unit=tk934-eng --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=/data/tk929/bin/alpha-tk929 bash /data/tk934/repo/tools/p42/tk934/run.sh flat
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:?binary}
S=${1:?series}
ROOT=/data/tk934
export P42_ALT=$ROOT/series/alt-$S.bin
REF=/data/tk918/run
LOG=$ROOT/run.log
CELLS=$ROOT/cells-$S.txt
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
grep -E '^(c0|cn|c5n)h10 ' /data/tk929/repo/tools/p42/tk929/cells.txt | sed 's/^\(c[0-9n]*\)h10 \(.*\)$/\1z \2 fzy=1/' > "$CELLS"
[ "$(wc -l < "$CELLS")" = 3 ] || fail "cells"
eng() {  # <window> <ticks> <out>
  local w=$1 syms s
  syms=${P42_SYMS[$w]:-$(p42_fwd_syms)}
  idle; rm -rf "$3"; mkdir -p "$(dirname "$3")"; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$CELLS" --out "$3" --symbols "$(cat $syms)" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > "$3.log" 2>&1 || fail "engine $w"
  say "$S $w: $(( $(date +%s) - s )) s"
}
same() {
  if [ "$3" = fwd ]; then local n; n=$(( $(wc -l < "$2") - 1 )); cmp -s <(head -n "$n" "$1") <(head -n "$n" "$2"); else cmp -s "$1" "$2"; fi
}
[ -x "$BIN" ] && [ -s "$P42_ALT" ] || fail "binary / series"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
say "start $S $(md5sum < "$BIN" | cut -c1-8) alt $(md5sum < "$P42_ALT" | cut -c1-8)"
for w in y06 y07 y08 y09 y10 y11 y12 $P42_WINS fwd; do
  case $w in y*) T=$P42_TICKS25 ;; *) T=$P42_TICKS ;; esac
  O=$ROOT/run/$S/$w
  [ -s "$O/c5nz/short-trades.csv" ] || eng $w $T "$O"
  if [ "$S" = flat ]; then
    R=$REF/hist/$w; [ "$w" = fwd ] && R=$REF/fwd
    for c in c0 cn c5n; do same "$O/${c}z/short-trades.csv" "$R/${c}f50s25t24/short-trades.csv" "$w" || fail "gate $w: ${c}z != $R/${c}f50s25t24"; done
    say "gate $w: flat = H10"
  fi
done
say "done $S"

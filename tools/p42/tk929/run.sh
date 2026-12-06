#!/bin/bash
# TK-929 (PS-1200): far take H10 — new drawdown remedies (fpl lot 2 only, fzb/fzbl breakeven after X NATR, fzy alt-bounce exit, fzm pre-entry alt fall),
# 10 cells × bases K0 (c0) / K0N (cn) / K5N (c5n) + the base and H10 per base (cells.txt, 36); 12 windows of 2025, 10 of 2026 and the forward window.
#   run.sh eng   gates: c0 / cn / c5n and <base>h10 byte-equal to the TK-918 run (c0 / cn / c5n, <base>f50s25t24) in the 22 history windows;
#                forward window — the TK-918 rows except its last one are a prefix (the window grows by the bot's new days)
# ONE engine process at a time under /data/p42-engine.lock, the bot excluded; 6 engine threads. The alt series: P42_ALT (tools/p42/tk929/altidx.py).
#   systemd-run --unit=tk929-eng --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=<binary> P42_ALT=/data/tk929/alt.bin bash /data/tk929/repo/tools/p42/tk929/run.sh eng
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:?binary}
: "${P42_ALT:?alt series file}"
export P42_ALT
ROOT=/data/tk929
REF=/data/tk918/run
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LASTC=$(tail -1 "$HERE/cells.txt" | cut -d' ' -f1)
eng() {  # <window> <ticks> <out>
  local w=$1 syms s
  syms=${P42_SYMS[$w]:-$(p42_fwd_syms)}
  idle; rm -rf "$3"; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$HERE/cells.txt" --out "$3" --symbols "$(cat $syms)" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > "$3.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, c0 $(( $(wc -l < "$3/c0/short-trades.csv") - 1 )), c5n $(( $(wc -l < "$3/c5n/short-trades.csv") - 1 )) trades"
}
same() {  # <new file> <reference file> <fwd?>: byte-equal; forward: the reference without its last row is a prefix of the new file
  if [ "$3" = fwd ]; then local n; n=$(( $(wc -l < "$2") - 1 )); cmp -s <(head -n "$n" "$1") <(head -n "$n" "$2"); else cmp -s "$1" "$2"; fi
}
gate() {  # <out> <tk918 dir of the window> <w>
  for c in c0 cn c5n; do
    same "$1/$c/short-trades.csv" "$2/$c/short-trades.csv" "$3" || fail "gate $3: $c differs from $2"
    same "$1/${c}h10/short-trades.csv" "$2/${c}f50s25t24/short-trades.csv" "$3" || fail "gate $3: ${c}h10 differs from $2/${c}f50s25t24"
  done
  say "gate $3: c0 / cn / c5n and H10 = tk918 $([ "$3" = fwd ] && echo '(prefix)')"
}
case "${1:-}" in
eng)
  mkdir -p "$ROOT/run/hist"
  [ -x "$BIN" ] || fail "no binary $BIN"
  [ -s "$P42_ALT" ] || fail "no alt series $P42_ALT"
  p42_check_trees $P42_WINS fwd >> "$LOG" || fail "dead aggTrades links"
  exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
  say "eng start $BIN $(md5sum < "$BIN" | cut -c1-8) alt $(md5sum < "$P42_ALT" | cut -c1-8)"
  for w in $P42_WINS25; do
    O=$ROOT/run/hist/$w; [ -s "$O/$LASTC/short-trades.csv" ] || eng $w $P42_TICKS25 "$O"; gate "$O" $REF/hist/$w $w
  done
  for w in $P42_WINS; do
    O=$ROOT/run/hist/$w; [ -s "$O/$LASTC/short-trades.csv" ] || eng $w $P42_TICKS "$O"; gate "$O" $REF/hist/$w $w
  done
  O=$ROOT/run/fwd; [ -s "$O/$LASTC/short-trades.csv" ] || eng fwd $P42_TICKS "$O"; gate "$O" $REF/fwd fwd
  exec 9>&-
  say "eng done"
  ;;
*) echo "usage: $0 eng"; exit 2 ;;
esac

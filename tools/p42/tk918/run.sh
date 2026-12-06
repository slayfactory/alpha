#!/bin/bash
# TK-918 stage 1 (В-261): far take «hold» with a drawdown fix — fp {30, 50} × far stop fzs {1,5, 2,0, 2,5 (= lot)} × hold fzt {6 h, 24 h}
# on the bases K0 (c0), K0N (cn), K5N (c5n); 12 windows of 2025, 10 of 2026 and the forward window (cells.txt, 39 cells).
#   run.sh eng   gates: c0 / cn / c5n byte-equal to the TK-912 roots; cnf50s25t24 / c5nf50s25t24 byte-equal to TK-914 cnh10 / c5nh10 (H10);
#                forward window — prefix-equal (the window grows by the bot's new days)
# ONE engine process at a time under /data/p42-engine.lock, the bot excluded; 6 engine threads (TK-916 downloads in parallel).
#   systemd-run --unit=tk918-eng --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=<binary> bash /data/tk918/repo/tools/p42/tk918/run.sh eng
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:?binary}
ROOT=/data/tk918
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
same() {  # <new file> <reference file> <fwd?>: byte-equal, or for the forward window the reference is a prefix of the new file
  if [ "$3" = fwd ]; then cmp -s <(head -n "$(wc -l < "$2")" "$1") "$2"; else cmp -s "$1" "$2"; fi
}
gate() {  # <out> <tk912 dir of the window> <tk914 dir of the window> <w>
  for c in c0 cn c5n; do same "$1/$c/short-trades.csv" "$2/$c/short-trades.csv" "$4" || fail "gate $4: $c differs from $2"; done
  for c in cn c5n; do same "$1/${c}f50s25t24/short-trades.csv" "$3/${c}h10/short-trades.csv" "$4" || fail "gate $4: ${c}f50s25t24 differs from $3/${c}h10"; done
  say "gate $4: c0 / cn / c5n = tk912, H10 = tk914 $([ "$4" = fwd ] && echo '(prefix)')"
}
case "${1:-}" in
eng)
  mkdir -p "$ROOT/run/hist"
  [ -x "$BIN" ] || fail "no binary $BIN"
  p42_check_trees $P42_WINS fwd >> "$LOG" || fail "dead aggTrades links"
  exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
  say "eng start $BIN $(md5sum < "$BIN" | cut -c1-8)"
  for w in $P42_WINS25; do
    O=$ROOT/run/hist/$w; [ -s "$O/$LASTC/short-trades.csv" ] || eng $w $P42_TICKS25 "$O"; gate "$O" /data/tk912/g25/hist/$w /data/tk914/run/hist/$w $w
  done
  for w in $P42_WINS; do
    O=$ROOT/run/hist/$w; [ -s "$O/$LASTC/short-trades.csv" ] || eng $w $P42_TICKS "$O"; gate "$O" /data/tk912/g26/hist/$w /data/tk914/run/hist/$w $w
  done
  O=$ROOT/run/fwd; [ -s "$O/$LASTC/short-trades.csv" ] || eng fwd $P42_TICKS "$O"; gate "$O" /data/tk912/g26/fwd /data/tk914/run/fwd fwd
  exec 9>&-
  say "eng done"
  ;;
*) echo "usage: $0 eng"; exit 2 ;;
esac

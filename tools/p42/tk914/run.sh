#!/bin/bash
# TK-914 (microscope of three dead exit ideas on K0N / K5N, 2025 + 2026): engine cells no-touch timer tu 5 / 10 / 20 min (TK-882) and
# far take «hold» X 10 / 20 NATR (TK-865 H family, L-710) on the 12 windows of 2025, the 10 of 2026 and the forward window.
#   run.sh eng     cells.txt; gate: cn / c5n byte-equal to the TK-912 roots (/data/tk912/g25, /data/tk912/g26); cnu10 2026 vs /data/tk886/batch t10 (info)
#   run.sh splice  /data/tk914/g25, /data/tk914/g26 = symlinks: TK-912 base cells + the new cells
# ONE engine process at a time under /data/p42-engine.lock, the bot excluded; 6 engine threads.
#   systemd-run --unit=tk914-eng --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk914/repo/tools/p42/tk914/run.sh eng
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:-/data/tk903/bin/alpha-tk903.ecd4e417}
ROOT=/data/tk914
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
NEW="cnu05 cnu10 cnu20 cnh10 cnh20 c5nu05 c5nu10 c5nu20 c5nh10 c5nh20"
eng() {  # <window> <ticks> <out>
  local w=$1 syms s
  syms=${P42_SYMS[$w]:-$(p42_fwd_syms)}
  idle; rm -rf "$3"; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$HERE/cells.txt" --out "$3" --symbols "$(cat $syms)" \
    --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > "$3.log" 2>&1 || fail "engine $w"
  say "$w: $(( $(date +%s) - s )) s, cn $(( $(wc -l < "$3/cn/short-trades.csv") - 1 )), c5n $(( $(wc -l < "$3/c5n/short-trades.csv") - 1 )) trades"
}
gate() {  # <out> <reference dir of the window> <w>
  for c in cn c5n; do
    cmp -s "$1/$c/short-trades.csv" "$2/$c/short-trades.csv" || fail "gate $3: $c differs from $2"
  done
  say "gate $3: cn / c5n = $2"
}
case "${1:-}" in
eng)
  mkdir -p "$ROOT/run/hist"
  [ -x "$BIN" ] || fail "no binary $BIN"
  p42_check_trees $P42_WINS fwd >> "$LOG" || fail "dead aggTrades links"
  exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
  for w in $P42_WINS25; do
    O=$ROOT/run/hist/$w; [ -s "$O/c5nh20/short-trades.csv" ] || eng $w $P42_TICKS25 "$O"; gate "$O" /data/tk912/g25/hist/$w $w
  done
  for w in $P42_WINS; do
    O=$ROOT/run/hist/$w; [ -s "$O/c5nh20/short-trades.csv" ] || eng $w $P42_TICKS "$O"; gate "$O" /data/tk912/g26/hist/$w $w
    if cmp -s "$O/cnu10/short-trades.csv" /data/tk886/batch/hist/$w/t10/short-trades.csv; then say "info $w: cnu10 = tk886 t10"; else say "info $w: cnu10 differs from tk886 t10"; fi
  done
  O=$ROOT/run/fwd; [ -s "$O/c5nh20/short-trades.csv" ] || eng fwd $P42_TICKS "$O"; gate "$O" /data/tk912/g26/fwd fwd
  exec 9>&-
  say "eng done"
  ;;
splice)
  for y in 25 26; do rm -rf "$ROOT/g$y"; done
  for w in $P42_WINS25; do
    mkdir -p "$ROOT/g25/hist/$w"
    for d in /data/tk912/g25/hist/$w/*; do ln -s "$(readlink -f "$d")" "$ROOT/g25/hist/$w/$(basename "$d")"; done
    for c in $NEW; do ln -s "$ROOT/run/hist/$w/$c" "$ROOT/g25/hist/$w/$c"; done
  done
  for f in /data/tk912/g25/*.csv; do ln -s "$(readlink -f "$f")" "$ROOT/g25/"; done
  for w in $P42_WINS fwd; do
    s=/data/tk912/g26/hist/$w; o=$ROOT/g26/hist/$w; r=$ROOT/run/hist/$w
    [ $w = fwd ] && { s=/data/tk912/g26/fwd; o=$ROOT/g26/fwd; r=$ROOT/run/fwd; }
    mkdir -p "$o"
    for d in $s/*; do ln -s "$(readlink -f "$d")" "$o/$(basename "$d")"; done
    for c in $NEW; do ln -s "$r/$c" "$o/$c"; done
  done
  say "splice: g25 $(find $ROOT/g25 -type l | wc -l), g26 $(find $ROOT/g26 -type l | wc -l) links"
  ;;
*) echo "usage: $0 eng | splice"; exit 2 ;;
esac

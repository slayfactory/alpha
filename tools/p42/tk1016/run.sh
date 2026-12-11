#!/bin/bash
# TK-1016 (В-233): the owner's two portfolio orders (c = 3, common pause s_glob off) against the В-254 base — the 11 variants of cells.txt, two runs, ONE engine process at a time
# under /data/p42-engine.lock (the paper bot's engine excluded). Windows, trees and symbols come from tools/p42/tk903/windows.sh (the one place); nothing is copied from it.
#   run A  the aggTrades trees TK-847 read (/data/p42-tk621/<w>/aggtrades; the minute caches are the .b42 references since TK-899, so the SAME binary as run B — alpha-nc24 cannot read them):
#          10 windows 01.01-24.11.2026; gate G1 after every window:
#          `base` / `base_p1` byte-equal to /data/p42-tk847/batch/<w>/x4_t190_p3 / x4_t190_p1  (= the published 422 trades, +229,15 $) — a gate failure stops the run
#   run B  the CURRENT inputs (windows.sh: y01-y12, m01-n1, forward; fixed trees TK-897, bars42), binary alpha-tk918.15b2d7f0: the headline; gate G2 after every window:
#          `c0` byte-equal to /data/tk912/g25|g26/.../c0 (forward: the reference is a prefix, the window grows)
#   smoke slice first (RULEBOOK §2): the smallest window n1 (A) / y06 (B), then the rest.
#   systemd-run --unit=tk1016-a --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=/data/tk918/bin/alpha-tk918.15b2d7f0 bash /data/tk1016/repo/tools/p42/tk1016/run.sh a
#   systemd-run --unit=tk1016-b --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=/data/tk918/bin/alpha-tk918.15b2d7f0 bash /data/tk1016/repo/tools/p42/tk1016/run.sh b
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=${BIN:?binary}
ROOT=/data/tk1016
LOG=$ROOT/run.log
CELLS="$HERE/cells.txt"
OLD=/data/p42-tk621   # the trees (and window caches) TK-847 read (run A only)
TK847=/data/p42-tk847/batch
mkdir -p "$ROOT"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
same() {  # <new file> <reference file> <fwd?>: byte-equal, or for the forward window the reference is a prefix of the new file
  if [ "${3:-}" = fwd ]; then cmp -s <(head -n "$(wc -l < "$2")" "$1") "$2"; else cmp -s "$1" "$2"; fi
}
case "${1:-}" in
a)
  [ -x "$BIN" ] || fail "no binary $BIN"
  exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
  say "run a start $BIN $(md5sum < "$BIN" | cut -c1-8)"
  for w in n1 m01 m02 m03 m04 m05 m06 wa wb wc; do
    O=$ROOT/a/$w; idle; rm -rf "$O"; mkdir -p "$ROOT/a"; s=$(date +%s)
    P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache "$OLD/$w/cache" --trades "$OLD/$w/aggtrades" --variants "$CELLS" --out "$O" \
      --symbols "$(cat ${P42_SYMS[$w]})" --threads 6 --cap-gb 20 --tick-store "$P42_TICKS" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph "$P42_GRAPH" > "$O.log" 2>&1 || fail "engine a $w"
    say "a $w: $(( $(date +%s) - s )) s, base $(( $(wc -l < "$O/base/short-trades.csv") - 1 )) trades"
    same "$O/base/short-trades.csv" "$TK847/$w/x4_t190_p3/short-trades.csv" || fail "G1 $w: base differs from TK-847 x4_t190_p3"
    same "$O/base_p1/short-trades.csv" "$TK847/$w/x4_t190_p1/short-trades.csv" || fail "G1 $w: base_p1 differs from TK-847 x4_t190_p1"
    say "G1 $w: base and base_p1 byte-equal to TK-847"
  done
  exec 9>&-
  say "run a done"
  ;;
b)
  [ -x "$BIN" ] || fail "no binary $BIN"
  p42_check_trees $P42_WINS fwd >> "$LOG" || fail "dead aggTrades links"
  exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
  say "run b start $BIN $(md5sum < "$BIN" | cut -c1-8)"
  mkdir -p "$ROOT/b/hist"
  eng() {  # <window> <tick store> <out> <reference dir of c0> <fwd?>
    local w=$1 syms s=$(date +%s)
    syms=${P42_SYMS[$w]:-$(p42_fwd_syms)}
    idle; rm -rf "$3"
    P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache "${P42_CACHE[$w]}" --trades "${P42_TRADES[$w]}" --variants "$CELLS" --out "$3" --symbols "$(cat "$syms")" \
      --threads 6 --cap-gb 20 --tick-store "$2" --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph "$P42_GRAPH" --keep-orders --ftab @hot > "$3.log" 2>&1 || fail "engine b $w"
    say "b $w: $(( $(date +%s) - s )) s, base $(( $(wc -l < "$3/base/short-trades.csv") - 1 )) trades"
    same "$3/c0/short-trades.csv" "$4/c0/short-trades.csv" "${5:-}" || fail "G2 $w: c0 differs from $4"
    say "G2 $w: c0 equals TK-912"
  }
  for w in y06 y01 y02 y03 y04 y05 y07 y08 y09 y10 y11 y12; do
    [ -s "$ROOT/b/hist/$w/both/short-trades.csv" ] || eng "$w" "$P42_TICKS25" "$ROOT/b/hist/$w" "/data/tk912/g25/hist/$w"
  done
  for w in $P42_WINS; do
    [ -s "$ROOT/b/hist/$w/both/short-trades.csv" ] || eng "$w" "$P42_TICKS" "$ROOT/b/hist/$w" "/data/tk912/g26/hist/$w"
  done
  [ -s "$ROOT/b/fwd/both/short-trades.csv" ] || eng fwd "$P42_TICKS" "$ROOT/b/fwd" /data/tk912/g26/fwd fwd
  exec 9>&-
  say "run b done"
  ;;
*) echo "usage: $0 a|b"; exit 2 ;;
esac

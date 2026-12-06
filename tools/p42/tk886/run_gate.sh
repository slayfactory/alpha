#!/bin/bash
# RETIRED 06.12 (TK-903 verifier): this runner reads the pre-TK-897 trees (dead aggTrades links in m06 / wa / wb / wc / n1) and pre-TK-899 caches.
# Use tools/p42/tk903/run.sh (roots from tools/p42/tk903/windows.sh). Kept only as the record of how TK-886 / TK-893 numbers were made.
echo "retired runner: use tools/p42/tk903/run.sh (windows.sh roots, TK-903)" >&2; exit 2
# TK-886 step 1 gate (В-256): the live night key `fa=s0004` (+ `fa=h3n` = hot OR night) of `breakout tick --ftab @hot`, no candidate tables at all.
# Cells (cells-gate.txt): c0 base (K0) / cn night skip + fu (K0N) / c5 H3 + fu (live `@hot` column, = TK-878 C5) / c5n hot-or-night + fu (K5 on K0N).
# ONE engine process per window with all cells, under /data/p42-engine.lock; windows as TK-878 (10 hist windows + the bot's forward window).
# Gates (else the run is void): c0 short-trades.csv byte-equal to /data/tk861/b25 (hist); c5 byte-equal to /data/tk878/batch c5 (hist); the derived-set gate is tools/p42/tk886/gate.py.
#   systemd-run --unit=tk886-gate --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk886/code/run_gate.sh /data/tk886/code/cells-gate.txt
set -uo pipefail
VAR=${1:?variants file}
ROOT=${ROOT:-/data/tk886/gate}
BIN=${BIN:-/data/tk886/bin/alpha-tk886}
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
TICKS=/data/p42-tk599/tick-store
LOG=$ROOT/run.log
mkdir -p "$ROOT/hist" "$ROOT/fwd"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LOCK=/data/p42-engine.lock
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
[ -x "$BIN" ] || fail "no binary $BIN"
exec 9>>"$LOCK"
flock -w 3600 9 || fail "lock $LOCK busy > 60 min"
T=/data/p42-tk621
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  O=$ROOT/hist/$w
  [ -s "$O/c0/short-trades.csv" ] && continue
  idle; rm -rf "$O"; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$VAR" --out "$O" --symbols "$(cat ${SY[$w]})" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > "$ROOT/hist-$w.log" 2>&1 || fail "engine $w"
  cmp -s "$O/c0/short-trades.csv" /data/tk861/b25/hist/$w/b25/short-trades.csv || fail "gate $w: c0 trades differ from /data/tk861/b25"
  cmp -s "$O/c5/short-trades.csv" /data/tk878/batch/hist/$w/c5/short-trades.csv || fail "gate $w: c5 (live h3) differs from TK-878 c5"
  say "hist $w: $(( $(date +%s) - s )) s, c0 = b25 and c5 = TK-878 c5 byte-equal ($(( $(wc -l < "$O/c0/short-trades.csv") - 1 )) c0 trades, $(( $(wc -l < "$O/cn/short-trades.csv") - 1 )) cn)"
done
U=$(ls -d /data/p42-tk803/w-* | sort -r | while read w; do [ -s "$w/universe/symbols-crypto.txt" ] && [ -d "$w/n2/tree" ] && echo "$w/universe/symbols-crypto.txt" && break; done)
F=$ROOT/fwd; [ -s "$F/c0/short-trades.csv" ] && { say "fwd exists"; exit 0; }
idle; rm -rf "$F"; s=$(date +%s)
P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache /data/tk855/bot/cache --trades /data/tk855/bot/tree/aggtrades --variants "$VAR" --out "$F" --symbols "$(cat $U)" \
  --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > "$ROOT/fwd.log" 2>&1 || fail "engine forward"
say "fwd (bot data, universe $U): $(( $(date +%s) - s )) s ($(( $(wc -l < "$F/c0/short-trades.csv") - 1 )) c0 trades)"
exec 9>&-
say "done"

#!/bin/bash
# TK-863 (Chronicle L-705): the base (В-254 keys + s=2.5, В-255) with tf=60 instead of tf=30 — ONE engine batch per window with two lines:
#   b30 = the base (gate: short-trades.csv byte-equal to /data/tk861/b25 on the 10 hist windows), t60 = the same keys with tf=60.
# Windows, symbols, binary, graph, flags = tools/p42/tk856/run.sh (TK-861 run). Forward + live 25.11 … now: the paper bot's own cache and tree (T0 05.11), the universe of
# the newest forward tree — the same data the bot's tf=30 line saw; engine part under /data/p42-engine.lock (the bot's cycle skips while it is held).
#   systemd-run --unit=tk863-t60 --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk863/code/run_t60.sh
set -uo pipefail
ROOT=${ROOT:-/data/tk863/t60}
BIN=/data/tk855/bin/alpha-live.417ab984
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
TICKS=/data/p42-tk599/tick-store
K="k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
LOG=$ROOT/run.log
mkdir -p "$ROOT/hist" "$ROOT/fwd"
printf 'b30 tf=30 %s\nt60 tf=60 %s\n' "$K" "$K" > "$ROOT/variants.txt"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LOCK=/data/p42-engine.lock
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
exec 9>>"$LOCK"
flock -w 3600 9 || fail "lock $LOCK busy > 60 min"
T=/data/p42-tk621
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  O=$ROOT/hist/$w
  [ -s "$O/t60/short-trades.csv" ] && continue
  idle; rm -rf "$O"; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$ROOT/variants.txt" --out "$O" --symbols "$(cat ${SY[$w]})" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders > "$ROOT/hist-$w.log" 2>&1 || fail "engine $w"
  cmp -s "$O/b30/short-trades.csv" /data/tk861/b25/hist/$w/b25/short-trades.csv || fail "gate $w: b30 trades differ from /data/tk861/b25"
  say "hist $w: $(( $(date +%s) - s )) s, gate b30 byte-equal ($(( $(wc -l < "$O/t60/short-trades.csv") - 1 )) t60 trades, $(( $(wc -l < "$O/b30/short-trades.csv") - 1 )) b30)"
done
# forward + live: the bot's cache and tree (read under the lock: the bot converts / writes only while holding it)
U=$(ls -d /data/p42-tk803/w-* | sort -r | while read w; do [ -s "$w/universe/symbols-crypto.txt" ] && [ -d "$w/n2/tree" ] && echo "$w/universe/symbols-crypto.txt" && break; done)
F=$ROOT/fwd; [ -s "$F/t60/short-trades.csv" ] && { say "fwd exists"; exit 0; }
idle; rm -rf "$F"; s=$(date +%s)
P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache /data/tk855/bot/cache --trades /data/tk855/bot/tree/aggtrades --variants "$ROOT/variants.txt" --out "$F" --symbols "$(cat $U)" \
  --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders > "$ROOT/fwd.log" 2>&1 || fail "engine forward"
say "fwd (bot data, universe $U): $(( $(date +%s) - s )) s ($(( $(wc -l < "$F/t60/short-trades.csv") - 1 )) t60 trades, $(( $(wc -l < "$F/b30/short-trades.csv") - 1 )) b30)"
exec 9>&-
say "done"

#!/bin/bash
# TK-870 (H4 `fu` + H1 `rm`/`rx`): the TK-867 machinery (tools/p42/tk867/run_cells.sh) with the TK-870 binary and cells of tools/p42/tk870/cells-variants.txt: c0 base, f0 = TK-867 C1 (filter q1, `fu` off),
# f1 = f0 + `fu=1`, m1 / m2 = the maker return exit (`rm` 1 / 2, `rx` 0.06 %). ONE engine process per window with all cells (`--ftab`, `--keep-orders`), under /data/p42-engine.lock.
# The feature tables of the hist windows are TK-867's (copied, В-213: same cache, same candidates); the forward table is dumped inside the locked run (the bot's cache grows).
# Gates (else the run is void): c0 short-trades.csv byte-equal to /data/tk861/b25 (10 hist windows); f0 byte-equal to TK-867 C1 (/data/tk867/cells/hist/<w>/c1) — `fu` off is the earlier flow.
#   systemd-run --unit=tk870-cells --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk870/code/run.sh /data/tk870/code/cells-variants.txt all
set -uo pipefail
VAR=${1:?variants file}; MODE=${2:-all}
ROOT=${ROOT:-/data/tk870/batch}
BIN=${BIN:-/data/tk870/bin/alpha-tk870}
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
TICKS=/data/p42-tk599/tick-store
PY=/data/tk592/venv/bin/python
CODE=/data/tk870/code
T7=/data/tk867/cells
K="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
LOG=$ROOT/run.log
mkdir -p "$ROOT/dump" "$ROOT/hist" "$ROOT/fwd"
echo "c0 $K" > "$ROOT/dump-variants.txt"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LOCK=/data/p42-engine.lock
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
exec 9>>"$LOCK"
flock -w 3600 9 || fail "lock $LOCK busy > 60 min"
T=/data/p42-tk621
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
dump() {  # <name> <t0> <cache> <trades> <symbols file>
  idle; rm -rf "$ROOT/dump/$1"; s=$(date +%s)
  P42_T0=$2 P42_SIDES=short P42_SIGSX=0:79 P42_SIGSX_ONLY=1 $BIN breakout tick --cache $3 --trades $4 --variants "$ROOT/dump-variants.txt" --out "$ROOT/dump/$1" --symbols "$(cat $5)" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH > "$ROOT/dump-$1.log" 2>&1 || fail "dump $1"
  $PY -I $CODE/ftab.py "$ROOT/dump/$1/c0/short-sigsx.csv" "$3" "$ROOT/ftab_$1.csv" 2> "$ROOT/ftab-$1.log" || fail "ftab $1"
  say "dump+ftab $1: $(( $(date +%s) - s )) s, $(( $(wc -l < "$ROOT/ftab_$1.csv") - 1 )) candidates"
}
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  [ -s "$ROOT/ftab_$w.csv" ] || { [ -s "$T7/ftab_$w.csv" ] && cp "$T7/ftab_$w.csv" "$ROOT/ftab_$w.csv"; } || dump $w ${T0[$w]} $T/$w/cache $T/$w/aggtrades ${SY[$w]}
  [ "$MODE" = dump ] && continue
  O=$ROOT/hist/$w
  [ -s "$O/c0/short-trades.csv" ] && continue
  idle; rm -rf "$O"; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$VAR" --out "$O" --symbols "$(cat ${SY[$w]})" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab "$ROOT/ftab_$w.csv" > "$ROOT/hist-$w.log" 2>&1 || fail "engine $w"
  cmp -s "$O/c0/short-trades.csv" /data/tk861/b25/hist/$w/b25/short-trades.csv || fail "gate $w: c0 trades differ from /data/tk861/b25"
  cmp -s "$O/f0/short-trades.csv" "$T7/hist/$w/c1/short-trades.csv" || fail "gate $w: f0 trades differ from TK-867 C1"
  say "hist $w: $(( $(date +%s) - s )) s, gate c0 and f0 byte-equal ($(( $(wc -l < "$O/c0/short-trades.csv") - 1 )) c0 trades)"
done
[ "$MODE" = dump ] && { say "dump done"; exit 0; }
# forward + live: the bot's cache and tree (read under the lock: the bot converts / writes only while holding it)
U=$(ls -d /data/p42-tk803/w-* | sort -r | while read w; do [ -s "$w/universe/symbols-crypto.txt" ] && [ -d "$w/n2/tree" ] && echo "$w/universe/symbols-crypto.txt" && break; done)
F=$ROOT/fwd; [ -s "$F/c0/short-trades.csv" ] && { say "fwd exists"; exit 0; }
rm -f "$ROOT/ftab_fwd.csv"
dump fwd 2026-11-05 /data/tk855/bot/cache /data/tk855/bot/tree/aggtrades "$U"
idle; rm -rf "$F"; s=$(date +%s)
P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache /data/tk855/bot/cache --trades /data/tk855/bot/tree/aggtrades --variants "$VAR" --out "$F" --symbols "$(cat $U)" \
  --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab "$ROOT/ftab_fwd.csv" > "$ROOT/fwd.log" 2>&1 || fail "engine forward"
say "fwd (bot data, universe $U): $(( $(date +%s) - s )) s ($(( $(wc -l < "$F/c0/short-trades.csv") - 1 )) c0 trades)"
exec 9>&-
say "done"

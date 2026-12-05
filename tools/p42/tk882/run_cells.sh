#!/bin/bash
# TK-882 (Chronicle prereg: the no-touch timer `tu` = T min on K0 / K5 (+ p = 1 references), 20 cells, ONE engine process per window under /data/p42-engine.lock): the TK-878 machinery unchanged (same binary, same ftab tables copied from /data/tk878/batch, same gate c0 byte-equal to /data/tk861/b25).
# (`fu` key, the TK-874 build, unchanged) and the feature column h3 (tools/p42/tk878/ftab_h3.py, no NATR30 restriction) joined onto the TK-867 candidate tables. ONE engine process per window with all cells
# (`--ftab`, `--keep-orders`), under /data/p42-engine.lock. Hist tables = TK-867's + the join (same candidates); the forward table is dumped inside the locked run (the bot's cache grows), then ftab.py + the join.
# MODE prep: only the joins of the 10 hist tables (no lock, no engine). MODE all: prep if missing, engine hist + forward.
# Gate (else the run is void): c0 short-trades.csv byte-equal to /data/tk861/b25 (10 hist windows).
#   systemd-run --unit=tk882-cells --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk882/code/run_cells.sh /data/tk882/code/cells-variants.txt all
set -uo pipefail
VAR=${1:?variants file}; MODE=${2:-all}
ROOT=${ROOT:-/data/tk882/batch}
BIN=${BIN:-/data/tk874/bin/alpha-tk870.afd18163}
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
TICKS=/data/p42-tk599/tick-store
PY=/data/tk592/venv/bin/python
CODE=/data/tk878/code
T7=/data/tk867/cells
K="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
LOG=$ROOT/run.log
mkdir -p "$ROOT/dump" "$ROOT/hist" "$ROOT/fwd"
echo "c0 $K" > "$ROOT/dump-variants.txt"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LOCK=/data/p42-engine.lock
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
join() {  # <window> <t0>: ftab0_<w>.csv (TK-867 columns) -> ftab_<w>.csv (+ h1 / h2)
  $PY -I $CODE/ftab_h3.py "$ROOT/ftab0_$1.csv" "$2" "$ROOT/ftab_$1.csv" 2>> "$ROOT/ftab_h3.log" || fail "ftab_h3 $1"
}
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  [ -s "$ROOT/ftab_$w.csv" ] && continue
  [ -s "$T7/ftab_$w.csv" ] || fail "no TK-867 table $T7/ftab_$w.csv"
  cp "$T7/ftab_$w.csv" "$ROOT/ftab0_$w.csv"; join $w ${T0[$w]}
done
[ "$MODE" = prep ] && { say "prep done"; exit 0; }
[ -x "$BIN" ] || fail "no binary $BIN"
exec 9>>"$LOCK"
flock -w 3600 9 || fail "lock $LOCK busy > 60 min"
T=/data/p42-tk621
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
dump() {  # <name> <t0> <cache> <trades> <symbols file>: signals-only dump of the base candidates -> TK-867 table -> + h1 / h2
  idle; rm -rf "$ROOT/dump/$1"; s=$(date +%s)
  P42_T0=$2 P42_SIDES=short P42_SIGSX=0:79 P42_SIGSX_ONLY=1 $BIN breakout tick --cache $3 --trades $4 --variants "$ROOT/dump-variants.txt" --out "$ROOT/dump/$1" --symbols "$(cat $5)" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH > "$ROOT/dump-$1.log" 2>&1 || fail "dump $1"
  $PY -I $CODE/ftab.py "$ROOT/dump/$1/c0/short-sigsx.csv" "$3" "$ROOT/ftab0_$1.csv" 2> "$ROOT/ftab-$1.log" || fail "ftab $1"
  join $1 $2
  say "dump+ftab+join $1: $(( $(date +%s) - s )) s, $(( $(wc -l < "$ROOT/ftab_$1.csv") - 1 )) candidates"
}
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  O=$ROOT/hist/$w
  [ -s "$O/c0/short-trades.csv" ] && continue
  idle; rm -rf "$O"; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$VAR" --out "$O" --symbols "$(cat ${SY[$w]})" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab "$ROOT/ftab_$w.csv" > "$ROOT/hist-$w.log" 2>&1 || fail "engine $w"
  cmp -s "$O/c0/short-trades.csv" /data/tk861/b25/hist/$w/b25/short-trades.csv || fail "gate $w: c0 trades differ from /data/tk861/b25"
  for c in c5 d0 d5; do cmp -s "$O/$c/short-trades.csv" /data/tk878/batch/hist/$w/$c/short-trades.csv || fail "gate $w: $c trades differ from TK-878"; done
  say "hist $w: $(( $(date +%s) - s )) s, gate c0 byte-equal ($(( $(wc -l < "$O/c0/short-trades.csv") - 1 )) c0 trades)"
done
# forward + live: the bot's cache and tree (read under the lock: the bot converts / writes only while holding it)
U=/data/p42-tk803/w-2026-12-03/universe/symbols-crypto.txt  # pinned: the universe TK-878 used (reproducible forward window)
F=$ROOT/fwd; [ -s "$F/c0/short-trades.csv" ] && { say "fwd exists"; exit 0; }
rm -f "$ROOT/ftab_fwd.csv"
dump fwd 2026-11-05 /data/tk855/bot/cache /data/tk855/bot/tree/aggtrades "$U"
idle; rm -rf "$F"; s=$(date +%s)
P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache /data/tk855/bot/cache --trades /data/tk855/bot/tree/aggtrades --variants "$VAR" --out "$F" --symbols "$(cat $U)" \
  --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab "$ROOT/ftab_fwd.csv" > "$ROOT/fwd.log" 2>&1 || fail "engine forward"
say "fwd (bot data, universe $U): $(( $(date +%s) - s )) s ($(( $(wc -l < "$F/c0/short-trades.csv") - 1 )) c0 trades)"
exec 9>&-
say "done"

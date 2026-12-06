#!/usr/bin/env bash
# TK-909 check (b) of prereg PS-1182: engine run of the H17 cells on the 2025 windows where the trade-file derivation can miss candidates.
#   systemd-run --unit=tk909-eng --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk909/repo/tools/p42/tk909/run909.sh <w>…
# Per window: ftab909.py (k5 / g125 / g150 / g200 from the TK-904 ftab) → engine, 4 variants, --ftab <file>; gate: k5 short-trades byte-equal to the TK-904 c5n.
# ONE engine process at a time under /data/p42-engine.lock (the bot excluded), binary and keys of TK-904.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
P42=$(cd "$HERE/.." && pwd)
. "$P42/tk903/windows.sh"
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
PY=/data/tk592/venv/bin/python
ROOT=/data/tk909/eng
LOG=$ROOT/run.log
mkdir -p "$ROOT"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
K="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
{ for c in k5 g125 g150 g200; do echo "$c $K fa=$c fo=hi fv=0.5 fu=1"; done; } > "$ROOT/cells.txt"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
for w in "$@"; do
  O=$ROOT/$w
  $PY -I "$HERE/ftab909.py" /data/tk904/run/ftab_$w.csv ${P42_WT0[$w]} ${P42_CACHE[$w]} "$ROOT/ftab_$w.csv" >> "$LOG" || fail "ftab $w"
  idle; rm -rf "$O"; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants "$ROOT/cells.txt" --out "$O" \
    --symbols "$(cat ${P42_SYMS[$w]})" --threads 6 --cap-gb 20 --tick-store $P42_TICKS25 --tick-store-cap-gb 3 --tick-store-min-free-gb 5 \
    --graph $P42_GRAPH --keep-orders --ftab "$ROOT/ftab_$w.csv" > "$O.log" 2>&1 || fail "engine $w"
  cmp -s "$O/k5/short-trades.csv" /data/tk904/run/hist/$w/c5n/short-trades.csv || fail "gate $w: k5 != TK-904 c5n"
  say "$w: $(( $(date +%s) - s )) s, gate k5 = c5n PASS; trades g125 $(( $(wc -l < "$O/g125/short-trades.csv") - 1 )) g150 $(( $(wc -l < "$O/g150/short-trades.csv") - 1 )) g200 $(( $(wc -l < "$O/g200/short-trades.csv") - 1 ))"
done
say "done"

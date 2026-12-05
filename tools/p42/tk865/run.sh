#!/bin/bash
# TK-865: engine batch of the far part of the exit (keys fp fz fza fzr fzf fzt), 10 cells of tools/p42/tk865/variants.txt (b25 = the base, no far keys)
# over the 10 TK-847 windows (T0 and universes as tools/p42/tk856/run.sh) + the forward window D (observation only), one engine pass per window with all cells.
#   KEEP / VFILE / ROOT env: the second pass with fills — ROOT=/data/tk865/batchk KEEP=--keep-orders VFILE=/data/tk865/code/variants-k.txt
#   systemd-run --unit=tk865-batch --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk865/code/run.sh [D]
# Gate: cell b25 short-trades.csv byte-equal to /data/tk861/b25/hist/<w>/b25/ (10 windows) and /data/tk861/b25/fwd/w-D/b25/ (forward); a mismatch stops the batch.
# One engine at a time: the engine part runs under the shared lock /data/p42-engine.lock (flock); a foreign `breakout tick` (not the paper bot's pass) is waited for.
set -uo pipefail
ROOT=${ROOT:-/data/tk865/batch}; C=${CODE:-/data/tk865/code}
BIN=${BIN:-/data/tk865/bin/alpha-tk865}
REF=/data/tk861/b25
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
TICKS=/data/p42-tk599/tick-store
D=${1:-2026-12-03}
LOG=$ROOT/run.log
mkdir -p "$ROOT"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LOCK=/data/p42-engine.lock
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -x "$BIN" ] || fail "no binary $BIN"
VF=${VFILE:-$C/variants.txt}; KEEP=${KEEP:-}      # KEEP=--keep-orders: fills per leg (far-part exit kinds, hold times), same trades
[ -s "$VF" ] || fail "no $VF"
exec 9>>"$LOCK"
flock -w 3600 9 || fail "lock $LOCK busy > 60 min"
cp "$VF" "$ROOT/variants.txt"
T=/data/p42-tk621
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  O=$ROOT/hist/$w
  if [ ! -s "$O/b25/short-trades.csv" ] || [ "$(cat "$O/variants.md5" 2>/dev/null)" != "$(md5sum < "$ROOT/variants.txt")" ]; then
    idle; rm -rf "$O"; s=$(date +%s)
    P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$ROOT/variants.txt" --out "$O" --symbols "$(cat ${SY[$w]})" \
      --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH $KEEP > "$ROOT/hist-$w.log" 2>&1 || fail "engine $w"
    cmp -s "$O/b25/short-trades.csv" "$REF/hist/$w/b25/short-trades.csv" || fail "gate $w: b25 trades differ from $REF/hist/$w/b25"
    md5sum < "$ROOT/variants.txt" > "$O/variants.md5"
    say "hist $w: $(( $(date +%s) - s )) s, gate byte-equal ($(( $(wc -l < "$O/b25/short-trades.csv") - 1 )) trades)"
  fi
done
W=/data/p42-tk803/w-$D
[ -d "$W/n2" ] || fail "no forward tree $W/n2"
F=$ROOT/fwd/w-$D
if [ ! -s "$F/b25/short-trades.csv" ] || [ "$(cat "$F/variants.md5" 2>/dev/null)" != "$(md5sum < "$ROOT/variants.txt")" ]; then
  idle; rm -rf "$F"; s=$(date +%s)
  P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache $W/n2/cache --trades $W/n2/tree/aggtrades --variants "$ROOT/variants.txt" --out "$F" --symbols "$(cat $W/universe/symbols-crypto.txt)" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH $KEEP > "$ROOT/fwd-$D.log" 2>&1 || fail "engine forward"
  cmp -s "$F/b25/short-trades.csv" "$REF/fwd/w-$D/b25/short-trades.csv" || fail "gate forward $D: b25 trades differ from $REF/fwd/w-$D/b25"
  md5sum < "$ROOT/variants.txt" > "$F/variants.md5"
  say "fwd $D: $(( $(date +%s) - s )) s, gate byte-equal ($(( $(wc -l < "$F/b25/short-trades.csv") - 1 )) trades)"
fi
exec 9>&-
say "done"

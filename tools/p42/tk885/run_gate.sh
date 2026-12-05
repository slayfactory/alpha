#!/bin/bash
# TK-885 gate of the live S1 columns on the TK-886 base (night key s0004 / h3n). ONE engine pass per window (10 hist + the bot's forward window) with the four TK-886 cells
# (c0 K0, cn K0N = fa=s0004, c5 = fa=h3, c5n K5N = fa=h3n; tools/p42/tk886/cells-gate.txt), `--ftab @hot`, under /data/p42-engine.lock.
#   A  every cell's short-trades.csv byte-equal to the TK-886 gate run (/data/tk886/gate, same cells, binary 127348e92): the merge, the m3/s1 columns and the REST rt fix change nothing in the engine
#      (forward: the bot's data grew since the TK-886 run — compared and printed; the verdict of the forward window is the line gate below, entry days <= 04.12)
#   B  <out>/ftab-live.csv  m3 / s1 / zm against the TK-881 table /data/tk881/ctx/ctx_<w>.csv cell by cell (s1_parity.py)
#   C  line_gate.py: engine c5n x zm == the TK-884 derived line (TK-878 K5 minus night, S1 x1.5), trade for trade and Σ
# Run: systemd-run --unit=tk885-gate --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk885/code/tools/p42/tk885/run_gate.sh <BIN> /data/tk885/code/tools/p42/tk886/cells-gate.txt
set -uo pipefail
BIN=${1:?binary}; VAR=${2:?variants file}
ROOT=/data/tk885/gate; REF=/data/tk886/gate; CODE=/data/tk885/code/tools/p42/tk885; CTX=/data/tk881/ctx; PY=/data/tk592/venv/bin/python
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json; TICKS=/data/p42-tk599/tick-store
mkdir -p $ROOT/hist $ROOT/fwd
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $ROOT/gate.log; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
T=/data/p42-tk621
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
[ -x "$BIN" ] || { say "FAIL no binary $BIN"; exit 1; }
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || { say "FAIL lock"; exit 1; }
bytes() { # <out> <ref> <label>
  local bad=0; for c in c0 cn c5 c5n; do cmp -s "$1/$c/short-trades.csv" "$2/$c/short-trades.csv" || bad=$((bad+1)); done
  [ $bad = 0 ] && say "GATE-A $3: c0 cn c5 c5n short-trades.csv byte-equal to TK-886" || say "GATE-A $3: $bad of 4 cells DIFFER from TK-886"
}
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  O=$ROOT/hist/$w; [ -s "$O/c0/short-trades.csv" ] && { say "hist $w exists"; continue; }
  idle; rm -rf "$O"; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants "$VAR" --out "$O" --symbols "$(cat ${SY[$w]})" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > "$ROOT/hist-$w.log" 2>&1 || { say "FAIL engine $w"; continue; }
  say "hist $w: $(( $(date +%s) - s )) s ($(( $(wc -l < $O/c0/short-trades.csv) - 1 )) c0, $(( $(wc -l < $O/c5n/short-trades.csv) - 1 )) c5n trades)"
  bytes $O $REF/hist/$w "hist $w"
  $PY -I $CODE/s1_parity.py $O/ftab-live.csv $CTX/ctx_$w.csv $O/c5n/short-trades.csv | tee -a $ROOT/gate.log
done
U=$(ls -d /data/p42-tk803/w-* | sort -r | while read x; do [ -s "$x/universe/symbols-crypto.txt" ] && [ -d "$x/n2/tree" ] && echo "$x/universe/symbols-crypto.txt" && break; done)
F=$ROOT/fwd
if [ ! -s "$F/c0/short-trades.csv" ]; then
  idle; rm -rf "$F"; s=$(date +%s)
  P42_T0=2026-11-05 P42_SIDES=short $BIN breakout tick --cache /data/tk855/bot/cache --trades /data/tk855/bot/tree/aggtrades --variants "$VAR" --out "$F" --symbols "$(cat $U)" \
    --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > "$ROOT/fwd.log" 2>&1 || { say "FAIL engine forward"; exit 1; }
  say "fwd (bot data, universe $U): $(( $(date +%s) - s )) s ($(( $(wc -l < $F/c0/short-trades.csv) - 1 )) c0 trades)"
fi
bytes $F $REF/fwd "fwd"
$PY -I $CODE/s1_parity.py $F/ftab-live.csv $CTX/ctx_fwd.csv $F/c5n/short-trades.csv | tee -a $ROOT/gate.log
exec 9>&-
$PY -I $CODE/line_gate.py $ROOT 2>&1 | tee -a $ROOT/gate.log
say done

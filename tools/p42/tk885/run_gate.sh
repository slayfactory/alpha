#!/bin/bash
# TK-885: gate of the live S1 columns and of the line sizing. Per hist window (TK-878 trees, universes, T0; the same as tk883/run_parity.sh):
#   one engine pass with `--ftab @hot` over the variants  c0 (base, no fa)  and  c5 (fa=h3 fo=hi fv=0.5 fu=1):
#   A  c0 trades byte-equal to TK-878 /data/tk878/batch/hist/<w>/c0  — the new binary + @hot change nothing for the base
#   B  c5 trades byte-equal to TK-878 c5                                  — live h3 as in TK-883
#   C  <out>/ftab-live.csv m3 / s1 against TK-881 /data/tk881/ctx/ctx_<w>.csv cell by cell (s1_parity.py)
#   D  the sized line: the c5 trades with net x zm (zm from ftab-live.csv) against c5 net x TK-881 s1 (s1_parity.py --trades)
# Engine under /data/p42-engine.lock. Run: systemd-run --unit=tk885-gate --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=15 bash /data/tk885/code/run_gate.sh <BIN> <window ...>
set -uo pipefail
BIN=${1:?binary}; shift
ROOT=/data/tk885/gate; B8=/data/tk878/batch; CTX=/data/tk881/ctx
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json; TICKS=/data/p42-tk599/tick-store; PY=/data/tk592/venv/bin/python
T=/data/p42-tk621
K="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
printf 'c0 %s\nc5 %s fa=h3 fo=hi fv=0.5 fu=1\n' "$K" "$K" > $ROOT.variants
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
mkdir -p $ROOT
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $ROOT/gate.log; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || { say "FAIL lock"; exit 1; }
CODE=/data/tk885/code
for w in "$@"; do
  CACHE=$T/$w/cache; TR=$T/$w/aggtrades; SYMS="$(cat ${SY[$w]})"; O=$ROOT/$w; idle; rm -rf $O; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $CACHE --trades $TR --variants $ROOT.variants --out $O --symbols "$SYMS" --threads 6 --cap-gb 20 --tick-store $TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || { say "FAIL engine $w"; continue; }
  say "$w engine: $(( $(date +%s) - s )) s, c0 $(( $(wc -l < $O/c0/short-trades.csv) - 1 )) trades, c5 $(( $(wc -l < $O/c5/short-trades.csv) - 1 ))"
  cmp -s $O/c0/short-trades.csv $B8/hist/$w/c0/short-trades.csv && say "$w GATE-A base c0 == TK-878 c0: byte-equal" || say "$w GATE-A DIFF"
  cmp -s $O/c5/short-trades.csv $B8/hist/$w/c5/short-trades.csv && say "$w GATE-B c5 (live h3) == TK-878 c5: byte-equal" || say "$w GATE-B DIFF"
  $PY -I $CODE/s1_parity.py $O/ftab-live.csv $CTX/ctx_$w.csv $O/c5/short-trades.csv $B8/hist/$w/c5/short-trades.csv | tee -a $ROOT/gate.log
done
say done

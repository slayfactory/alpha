#!/bin/bash
# TK-849 phase 1, step 1: phase-1 signal dump (sigsx.csv) of the base keys at e=0.3 (b03, color on = the base) and at e=1.0 (z100, color off = every
# valid minute in which the price came within 1.0 % above the level before touching it). Engine untouched: P42_SIGSX_ONLY=1 (no portfolio), same binary / graph / data as
# /data/p42-coinwin/ord/job.sh (base byte-equal to TK-847 x4_t190_p3). Usage: engine.sh [window ...]  (default: all ten). Run it as a systemd unit:
#   systemd-run -p MemoryMax=40G -p CPUQuota=600% --unit tk849-eng bash /data/p42-tk849/code/engine.sh
set -u
OUT=/data/p42-tk849/eng
BIN=/data/p42-tk847/bin/alpha-nc24
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
mkdir -p "$OUT"
B="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000"
printf 'b03 %s e=0.3\nz100 %s e=1.0 color=0\n' "$B" "$B" > "$OUT/var.txt"
declare -A T0=( [m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25 )
declare -A CACHE=( [m01]=/data/p42-tk621/m01 [m02]=/data/p42-tk621/m02 [m03]=/data/p42-tk621/m03 [m04]=/data/p42-tk621/m04 [m05]=/data/p42-tk621/m05 [m06]=/data/p42-tk621/m06 [wa]=/data/p42-tk621/wa [wb]=/data/p42-tk621/wb [wc]=/data/p42-tk621/wc [n1]=/data/p42-tk621/n1 )
declare -A SYMS=( [m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=/data/p42-tk621/wa/symbols-crypto.txt [wb]=/data/p42-tk621/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt )
WINS=${@:-m01 m02 m03 m04 m05 m06 wa wb wc n1}
for w in $WINS; do
  P42_T0=${T0[$w]} P42_SIDES=short P42_SIGSX_ONLY=1 P42_SIGSX=0:400 $BIN breakout tick --cache ${CACHE[$w]}/cache --trades ${CACHE[$w]}/aggtrades \
    --variants "$OUT/var.txt" --out "$OUT/$w" --symbols "$(cat ${SYMS[$w]})" --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store \
    --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH > "$OUT/$w.log" 2>&1
  echo "$w rc=$?" >> "$OUT/run.txt"
done
echo DONE >> "$OUT/run.txt"

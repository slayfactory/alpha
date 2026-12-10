#!/bin/bash
# TK-973: P-42 level detector dumps (L30 keys, both sides) per window for the TK-973 coins → /data/tk973/lv/<w>-<side>.csv.
#   systemd-run --unit=tk973-dump --collect -p Nice=15 -p CPUQuota=300% -p MemoryMax=16G bash dump.sh <syms comma list>
# The binary is TK-908's (levels-dump, no engine change); the engine lock is taken like TK-908; existing dumps are kept.
set -uo pipefail
SYMS=$1
BIN=/data/tk908/alpha-tk908-plain
ROOT=/data/tk973
LV="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 l_days=7 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"
mkdir -p $ROOT/lv $ROOT/fx-cache
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || { echo "lock busy"; exit 1; }
declare -A C=([m01]=/data/p42-tk621/m01/cache [m02]=/data/p42-tk621/m02/cache [m03]=/data/p42-tk621/m03/cache [m04]=/data/p42-tk621/m04/cache
  [m05]=/data/p42-tk621/m05/cache [m06]=/data/p42-tk686/wj/cache [wa]=/data/p42-tk621/wa/cache [wb]=/data/p42-tk621/wb/cache
  [wc]=/data/p42-tk621/wc/cache [n1]=/data/p42-tk621/n1/cache [fx]=$ROOT/fx-cache)
for i in 01 02 03 04 05 06 07 08 09 10 11 12; do C[y$i]=/data/tk904/w/y$i/cache; done
for s in ${SYMS//,/ }; do [ -s $ROOT/fx-cache/$s.b42 ] || cp /data/tk855/bot/cache/$s.b42 $ROOT/fx-cache/ 2>/dev/null; done
echo 2026-11-05 > $ROOT/lv/fx.t0   # the forward bot's grid start (tk855_fwdbot.py T0); its cache is a full B42 file (no t0 inside)
declare -A T0
for w in y01 y02 y03 y04 y05 y06 y07 y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1; do T0[$w]=$(cat /data/tk908/syms/$w.t0); done
T0[fx]=$(cat $ROOT/lv/fx.t0)
for w in y01 y02 y03 y04 y05 y06 y07 y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fx; do
  have=$(for s in ${SYMS//,/ }; do [ -e ${C[$w]}/$s.b42 ] && echo -n "$s,"; done); have=${have%,}
  for side in long short; do
    out=$ROOT/lv/$w-$side.csv; [ -s $out ] && continue
    sets=(); for kv in $LV; do sets+=(--set "$kv"); done
    P42_T0=${T0[$w]} $BIN breakout levels-dump --cache ${C[$w]} --symbols "$have" --side $side "${sets[@]}" --out $out --threads 3 || echo "FAIL $w $side"
  done
  echo "$w t0 ${T0[$w]} syms $(echo $have | tr , ' ' | wc -w) long $(($(wc -l < $ROOT/lv/$w-long.csv)-1)) short $(($(wc -l < $ROOT/lv/$w-short.csv)-1))"
done
flock -u 9
echo DONE

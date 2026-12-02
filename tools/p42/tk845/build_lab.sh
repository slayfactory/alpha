#!/bin/bash
# TK-845 step 4 (PS-1142): labelling of the 10 windows by engine keys (route of the pilot): per window ONE engine process with the variants
#   x2 / x0  = candidate base (color=1, sens.live/turn/window off, free portfolio), xp=2 / xp=0, lat = L, latx = ew = 200
#   c_live / c_turn / c_win / r2free = one sensor on at a time / all R2 sensors on (membership = the engine's own pass flag)
#   k200     = the same as x2 with lat = 200 (only when L != 200): control of gate a against R2's stored trades (lat = 200)
# Usage (srv):  bash build_lab.sh <L> [windows]     -> /data/p42-tk845/build/<w>/<variant>/ , /data/p42-tk845/build/run.txt ; unit tk845-lab, one engine at a time
# SIGSX days: owned days of the window from T0 (lib822 WIN); m01 from day 0 (12.12.2025, part 1: training block 12.12.2025-31.03.2026).
set -u
L=${1:?lat}; WINS=${2:-"m01 m02 m03 m04 m05 m06 wa wb wc n1"}
ENG=/data/p42-live/bin/alpha-master.c4d2860e8
OUT=/data/p42-tk845/build; T=/data/p42-tk621; mkdir -p $OUT
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SGX=([m01]=0:50 [m02]=20:47 [m03]=20:50 [m04]=20:49 [m05]=20:50 [m06]=20:49 [wa]=14:69 [wb]=32:61 [wc]=24:73 [n1]=20:30)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
B="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 latx=200 ew=200 p=100000 c=0 m=1000000 mm=0 s_glob=1000000 w=0 ww=0 busy=0 reentry=2"
OFF="natr_min=0 t1h=0 t24=0 fw=0 fx=0 ft=1 fc=1"
{
  echo "x2 $B lat=$L xp=2 $OFF color=1"
  echo "x0 $B lat=$L xp=0 $OFF color=1"
  echo "c_live $B lat=$L xp=2 natr_min=0.4 t1h=0 t24=0 fw=0 fx=0 ft=1 fc=1 color=1"
  echo "c_turn $B lat=$L xp=2 natr_min=0 t1h=0.6 t24=20 fw=0 fx=0 ft=1 fc=1 color=1"
  echo "c_win $B lat=$L xp=2 natr_min=0 t1h=0 t24=0 fw=30 fx=240 ft=0 fc=0 color=1"
  echo "r2free $B lat=$L xp=2 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 ft=0 fc=0 color=1"
  [ "$L" != 200 ] && echo "k200 $B lat=200 xp=2 $OFF color=1"
} > $OUT/variants.txt
J=$OUT/job.sh
{
  echo "#!/bin/bash"
  for w in $WINS; do
    echo "s=\$(date +%s); P42_T0=${T0[$w]} P42_SIDES=short P42_SIGSX=${SGX[$w]} python3 /data/p42-tk845/code/peak.py $ENG breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants $OUT/variants.txt --out $OUT/$w --symbols \"\$(cat ${SY[$w]})\" --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json > $OUT/$w.log 2> $OUT/$w.err; echo \"$w rc=\$? \$(( \$(date +%s) - s ))s \$(grep -h ^PEAK $OUT/$w.err | tr '\n' ' ')\" >> $OUT/run.txt"
  done
} > $J
chmod +x $J
busy() { systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -v pull | grep -v tk845-lab | grep -q .; }
while busy; do sleep 10; done
: > $OUT/run.txt
systemd-run --unit=tk845-lab -p MemoryMax=40G -p CPUQuota=600% --wait --collect --quiet $J
date -u +%FT%TZ > $OUT/DONE

#!/bin/bash
# TK-846 (PS-1142 step 8): candidate keys (sym, sig_ms) of the WARM days of each test window (T0 .. day before the first owned day), signals only (P42_SIGSX_ONLY, no trades).
# They go into the (a') ftab with pick = 0, so that the engine run of the model's picks trades nothing before the owned days (a key without a row would pass the filter).
# Usage (srv): bash warm_dump.sh   -> /data/p42-tk846/warm/<w>/x2/short-sigsx.csv ; unit tk846-warm
set -u
ENG=/data/p42-live/bin/alpha-master.c4d2860e8
OUT=/data/p42-tk846/warm; T=/data/p42-tk621; mkdir -p $OUT
declare -A T0=([m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SGX=([m04]=0:19 [m05]=0:19 [m06]=0:19 [wa]=0:13 [wb]=0:31 [wc]=0:23 [n1]=0:19)
declare -A SY=([m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
B="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 latx=200 ew=200 p=100000 c=0 m=1000000 mm=0 s_glob=1000000 w=0 ww=0 busy=0 reentry=2"
OFF="natr_min=0 t1h=0 t24=0 fw=0 fx=0 ft=1 fc=1"
echo "x2 $B lat=200 xp=2 $OFF color=1" > $OUT/variants.txt
J=$OUT/job.sh
{
  echo "#!/bin/bash"
  for w in m04 m05 m06 wa wb wc n1; do
    echo "s=\$(date +%s); P42_T0=${T0[$w]} P42_SIDES=short P42_SIGSX=${SGX[$w]} P42_SIGSX_ONLY=1 $ENG breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants $OUT/variants.txt --out $OUT/$w --symbols \"\$(cat ${SY[$w]})\" --threads 1 --cap-gb 8 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json > $OUT/$w.log 2> $OUT/$w.err; echo \"$w rc=\$? \$(( \$(date +%s) - s ))s\" >> $OUT/run.txt"
  done
} > $J
chmod +x $J
: > $OUT/run.txt
systemd-run --unit=tk846-warm -p MemoryMax=20G -p CPUQuota=100% --wait --collect --quiet $J
date -u +%FT%TZ > $OUT/DONE

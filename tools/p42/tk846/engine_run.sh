#!/bin/bash
# TK-846 (PS-1142 step 8): the engine batch — per test window ONE engine process, all variants of <outdir>/variants.txt, the window's ftab, the production binary (md5 checked and written).
# Usage (srv):  bash engine_run.sh <outdir> [threads=6] [windows]   -> <outdir>/<w>/<variant>/, <outdir>/run.txt, <outdir>/DONE ; unit tk846-eng, one engine at a time.
set -u
OUT=${1:?outdir}; TH=${2:-6}; WINS=${3:-"m04 m05 m06 wa wb wc n1"}
ENG=/data/p42-live/bin/alpha-master.c4d2860e8
MD5=$(md5sum $ENG | cut -d' ' -f1)
[ "$MD5" = bfb26054d217f921614103ce44b21eec ] || { echo "ENGINE MD5 MISMATCH $MD5"; exit 3; }
echo "engine md5 $MD5" > $OUT/run.txt
T=/data/p42-tk621
declare -A T0=([m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
J=$OUT/job.sh
{
  echo "#!/bin/bash"
  for w in $WINS; do
    echo "s=\$(date +%s); P42_T0=${T0[$w]} P42_SIDES=short $ENG breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants $OUT/variants.txt --out $OUT/$w --symbols \"\$(cat ${SY[$w]})\" --threads $TH --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json --ftab $OUT/ftab_$w.csv > $OUT/$w.log 2> $OUT/$w.err; echo \"$w rc=\$? \$(( \$(date +%s) - s ))s\" >> $OUT/run.txt"
  done
} > $J
chmod +x $J
systemd-run --unit=tk846-eng -p MemoryMax=40G -p CPUQuota=$((TH*100))% --wait --collect --quiet $J
cat $OUT/run.txt
date -u +%FT%TZ > $OUT/DONE

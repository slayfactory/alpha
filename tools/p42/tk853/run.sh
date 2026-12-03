#!/bin/bash
# TK-853 (PS-1150): one batch of the engine on the 10 TK-800 windows (history only, 01.01-24.11.2026), one systemd unit tk853-<name>, one engine at a time
# (waits for other engine units). Pattern: tools/p42/tk834/run.sh.
#   EXTRA_ENV="P42_DETAIL=1" nohup bash run.sh <name> <variants-file> <binary> > /data/p42-tk853/<name>.out 2>&1 &      (on srv; end marker <out>/DONE)
# Variants file: lines "<id> <keys>" (var.txt: R2 keys of L-567 on graph 0221; regime x4 = engine default 4 ms, x200 = lat=200 latx=200 ew=200 xp=2; nc24 thresholds; p=1 columns).
# Windows, universes and T0 = tools/p42/tk822/run_r2.sh (the same as tk834). Units: MemoryMax 40G, CPUQuota 600 %, Nice 15.
set -u
NAME=$1; VAR=$2; BIN=$3
OUT=/data/p42-tk853/$NAME
T=/data/p42-tk621
WINS="${WINS:-m01 m02 m03 m04 m05 m06 wa wb wc n1}"
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
mkdir -p "$OUT"
busy() { systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -v 'pull' | grep -q .; }  # a data pull (tk8NN-pull*) is not an engine
while :; do
  while busy; do sleep 10; done
  sleep $((RANDOM % 5 + 2))
  busy || break
done
J="$OUT/job.sh"
{
  echo "#!/bin/bash"
  for w in $WINS; do
    echo "s=\$(date +%s); P42_T0=${T0[$w]} P42_SIDES=short ${EXTRA_ENV:-} $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants $VAR --out $OUT/$w --symbols \"\$(cat ${SY[$w]})\" --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json > $OUT/$w.log 2>&1; echo \"$w rc=\$? \$(( \$(date +%s) - s ))s\" >> $OUT/run.txt"
  done
} > "$J"
chmod +x "$J"
systemd-run --unit="tk853-$NAME" -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 --wait --collect --quiet "$J"
cat "$OUT/run.txt"
date -u +%FT%TZ > "$OUT/DONE"

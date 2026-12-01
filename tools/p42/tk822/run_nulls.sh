#!/bin/bash
# TK-822 T6 (PS-1117): engine runs of the nulls N1-N3 through `breakout tick --ext-entries`, one systemd unit, one engine at a time.
#   run_nulls.sh <binary> [name ...]        names default: n1_0..n1_5 n2_0..n2_11 n3
# Entry files: /data/p42-tk822/nulls/<win>/<name>.csv (tools/p42/tk822/nulls_prep.py); output: /data/p42-tk822/nulls-out/<name>/<win>/r2/.
# R2 keys, exits and portfolio unchanged; n3 runs with P42_SIDES=long. The tick store is read-only.
set -u
BIN=$1; shift
NAMES=${*:-n1_0 n1_1 n1_2 n1_3 n1_4 n1_5 n2_0 n2_1 n2_2 n2_3 n2_4 n2_5 n2_6 n2_7 n2_8 n2_9 n2_10 n2_11 n3}
T=/data/p42-tk621; R=/data/p42-tk822; OUT=$R/nulls-out
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
mkdir -p "$OUT"
if systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -q .; then echo "BUSY: another engine unit is running"; exit 3; fi
J="$OUT/job-$$.sh"
{
  echo "#!/bin/bash"
  for n in $NAMES; do
    side=short; [ "$n" = n3 ] && side=long
    for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
      [ -f "$R/nulls/$w/$n.csv" ] || continue
      echo "mkdir -p $OUT/$n; s=\$(date +%s); P42_T0=${T0[$w]} P42_SIDES=$side $BIN breakout tick --cache $T/$w/cache --trades $T/$w/aggtrades --variants $R/var-r2.txt --out $OUT/$n/$w --symbols \"\$(cat ${SY[$w]})\" --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json --ext-entries $R/nulls/$w/$n.csv > $OUT/$n/$w.log 2>&1; echo \"$n $w rc=\$? \$(( \$(date +%s) - s ))s\" >> $OUT/run.txt"
    done
  done
} > "$J"
chmod +x "$J"
systemd-run --unit="tk822-nullrun" -p MemoryMax=40G -p CPUQuota=700% --collect --quiet "$J"
echo "started tk822-nullrun: $(grep -c ext-entries "$J") runs"

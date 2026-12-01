#!/bin/bash
# TK-825: копия tools/p42/tk822/run_r2.sh (ветка TK-822, 615a28b58) с ключом внешних входов: TK825_EXT=<каталог> → `--ext-entries <каталог>/<окно>.csv`; юнит tk825-<суффикс>.
# Оригинал (TK-822 PS-1115 §2): R2 runs of an unchanged engine binary on the TK-800 windows, one systemd unit, one engine at a time.
#   run_r2.sh <unit-suffix> <binary> <out-root> <variants-file> [window ...]
# Env: TK822_CACHE_ROOT / TK822_TRADES_ROOT - roots with <win>/cache and <win>/aggtrades (truncation test); TK822_KEEP=1 - --keep-orders.
# The variants file holds lines "<id> <keys>"; R2 keys = tools/p42/tk800/tk800_run.py:33. Tick store is read-only for whole-day zips.
set -u
SUF=$1; BIN=$2; OUT=$3; VAR=$4; shift 4
WINS=${*:-m01 m02 m03 m04 m05 m06 wa wb wc n1}
T=/data/p42-tk621
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A SY=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
CR=${TK822_CACHE_ROOT:-$T}; TR=${TK822_TRADES_ROOT:-$T}
KEEP=""; [ "${TK822_KEEP:-0}" = 1 ] && KEEP="--keep-orders"
EXT=${TK825_EXT:-}
mkdir -p "$OUT"
if systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -q .; then echo "BUSY: another engine unit is running"; exit 3; fi
J="$OUT/job-$SUF.sh"
{
  echo "#!/bin/bash"
  for w in $WINS; do
    echo "s=\$(date +%s); P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache $CR/$w/cache --trades $TR/$w/aggtrades --variants $VAR --out $OUT/$w --symbols \"\$(cat ${TK822_SYMS:-${SY[$w]}})\" --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json $KEEP ${EXT:+--ext-entries $EXT/$w.csv} > $OUT/$w.log 2>&1; echo \"$w rc=\$? \$(( \$(date +%s) - s ))s\" >> $OUT/run-$SUF.txt"
  done
} > "$J"
chmod +x "$J"
systemd-run --unit="tk825-$SUF" -p MemoryMax=40G -p CPUQuota=700% --wait --collect --quiet "$J"
cat "$OUT/run-$SUF.txt"

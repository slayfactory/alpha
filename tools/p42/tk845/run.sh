#!/bin/bash
# TK-845 (PS-1142 step 2): one engine run on window m02 (history only: test days 01.02-28.02.2026), one systemd unit tk845-<name>, one engine at a time.
# Pattern: tools/p42/tk842/run.sh (R2 graph + keys). Usage (on srv):
#   bash run.sh <name> <variants-file> <binary> [sigsx-days]    -> /data/p42-tk845/<name>/{m02/,m02.log,run.txt,DONE}
# sigsx-days (default 20:47 = 01.02-28.02 as days from T0 2026-01-12): P42_SIGSX dumps every candidate signal of the variants (short-sigsx.csv).
set -u
NAME=$1; VAR=$2; BIN=$3; SGX=${4:-20:47}
OUT=/data/p42-tk845/$NAME; T=/data/p42-tk621; W=m02; T0=2026-01-12
SY=/data/p42-tk700/universe/m02.txt
mkdir -p "$OUT"
busy() { systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -v 'pull' | grep -v "tk845-$NAME" | grep -q .; }
while :; do while busy; do sleep 10; done; sleep $((RANDOM % 5 + 2)); busy || break; done
J="$OUT/job.sh"
cat > "$J" <<J2
#!/bin/bash
s=\$(date +%s)
P42_T0=$T0 P42_SIDES=short P42_SIGSX=$SGX python3 /data/p42-tk845/code/peak.py $BIN breakout tick --cache $T/$W/cache --trades $T/$W/aggtrades --variants $VAR --out $OUT/$W --symbols "\$(cat $SY)" --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph /data/p42-review/fx300rk-jw33-0221/graph.json > $OUT/$W.log 2> $OUT/$W.err
echo "$W rc=\$? \$(( \$(date +%s) - s ))s" >> $OUT/run.txt
J2
chmod +x "$J"
systemd-run --unit="tk845-$NAME" -p MemoryMax=40G -p CPUQuota=600% --wait --collect --quiet "$J"
cat "$OUT/run.txt"; grep -E "^PEAK" "$OUT/$W.err" >> "$OUT/run.txt"
date -u +%FT%TZ > "$OUT/DONE"

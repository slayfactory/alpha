#!/bin/bash
# TK-1000: the four TK-999 cells on the extended forward window `fwd` (T0 05.11.2026, Binance archive, data to 10.12.2026 24:00 UTC) — one engine process (the lock /data/p42-engine.lock), the TK-999 binary and keys.
#   systemd-run --unit=tk1000-run --collect -p MemoryMax=40G -p CPUQuota=300% -p Nice=10 bash /data/tk1000/code/run.sh <bin> <cells file> <out root>      (srv)
# Cells = the four lines of the TK-999 pages (x_e25_cn, x_e25_cn_sk1, cn_s10p0_m1_sk, cn_s10p0_m2_sk) taken verbatim from /data/tk999/cells999.txt. No --store-verify (the tick store is proven).
set -uo pipefail
. /data/tk1000/code/windows1000.sh
BIN=$1; CELLS=$2; R=$3; LOG=$R/run.log
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) cells=$(grep -c . $CELLS)"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
w=fwd; O=$R/$w
idle; rm -rf $O; mkdir -p $R; s=$(date +%s)
P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants $CELLS --out $O --symbols "$(cat ${P42_SYMS[$w]})" \
  --threads 3 --cap-gb 8 --tick-store $P42_TICKS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
say "$w: $(( $(date +%s) - s )) s; $(for c in $(cut -d' ' -f1 $CELLS); do echo -n "$c $(( $(wc -l < $O/$c/short-trades.csv) - 1 )) trades; "; done)"
say "run done"

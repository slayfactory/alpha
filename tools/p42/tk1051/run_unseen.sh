#!/bin/bash
# TK-1051: copy of tools/p42/tk1036/run_unseen.sh with --sig-cache $SIGC (SIGC= empty turns it off; a cell with lq=N turns it off itself).
# TK-1036 (Amendment 2 = PS-1381): the 6 cells (4 read + 2 controls) on the extended forward window `fwd` of TK-1000 (T0 05.11.2026, Binance archive, data to 10.12.2026 24:00 UTC).
#   systemd-run --unit=tk1036-unseen --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=10 env THREADS=7 bash /data/tk1036/code/run_unseen.sh <bin> <cells file> <out root>      (srv)
# Copy of tools/p42/tk1000/run.sh (one engine process under /data/p42-engine.lock, the TK-999 binary) + the byte gate: the new x_e25_cn must equal the stored TK-1000 /data/tk1000/p/run/fwd/x_e25_cn.
set -uo pipefail
. /data/tk1000/code/windows1000.sh
BIN=$1; CELLS=$2; R=$3; LOG=$R/run.log
REF=${REF:-/data/tk1000/p/run/fwd/x_e25_cn/short-trades.csv}
SIGC=${SIGC-/data/p42-sigcache}
grep -qE " lq=[1-9]" $CELLS && SIGC=
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) cells=$(grep -c . $CELLS)"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
w=fwd; O=$R/$w
idle; rm -rf $O; mkdir -p $R; s=$(date +%s)
P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants $CELLS --out $O --symbols "$(cat ${P42_SYMS[$w]})" \
  --threads ${THREADS:-3} --cap-gb 8 --tick-store $P42_TICKS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot ${SIGC:+--sig-cache $SIGC} > $O.log 2>&1 || fail "engine $w"
say "$w: $(( $(date +%s) - s )) s; $(for c in $(cut -d' ' -f1 $CELLS); do echo -n "$c $(( $(wc -l < $O/$c/short-trades.csv) - 1 )) trades; "; done)"
if cmp -s $O/x_e25_cn/short-trades.csv $REF; then say "G-off fwd: x_e25_cn byte-equal to the stored TK-1000 cell: PASS"; else say "G-off fwd: x_e25_cn DIFFERS from $REF: FAIL"; fail "gate"; fi
say "run done"

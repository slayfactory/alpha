#!/bin/bash
# TK-1123 lever 1 (protocol PS-1414): the 23 frozen cells x 16 windows as ONE campaign of the TK-1054 part 2 driver (GROUP=win: one resident `breakout tick --jobs` call per window,
# --sig-cache on, pool 2 x 4 threads = the two lanes side by side). The driver takes the SAME exclusive engine lock itself (P42_MODE=exclusive, the ticket queue of engine-lock.sh), so it is NOT wrapped in
# tools/p42/tk1116/run_locked.sh (a second flock on the lock from a child process would wait for its own parent for ever).
#   systemd-run --unit=tk1123-l1-run --collect -p MemoryMax=30G -p Nice=10 -E PRIORITY=research bash /data/tk1123/code/run_lever1.sh [out dir]
# Driver = tools/p42/tk1054/driver.sh with the m01-m06 path rewritten (TK-1035 move, as run1107.sh of TK-1107) and the free-space floor 15 -> 8 GB (srv /data had 13 GB free; the cells write < 1 GB; engine own floor 5 GB stays).
# Windows file = the TK-1107 1C copy (stub link trees of wa / wb / n1 / fwd; the fwd tree ends at 10.12.2026). Reference of the byte gates = the stored TK-1024 run on the Storage Box.
set -uo pipefail
R=/data/tk1123; CODE=$R/code; OUT=${1:-$R/run}
mkdir -p "$OUT"
sed -e 's#/data/tk947/w#/data/tk1055/r/tk947w#g' -e 's#-lt 15 \]#-lt ${MIN_FREE_GB:-8} ]#' "$CODE/driver_src.sh" > "$CODE/driver.sh"
[ "$(grep -c 'MIN_FREE_GB' "$CODE/driver.sh")" = 1 ] || { echo "FAIL driver rewrite (free-space line count $(grep -c 'MIN_FREE_GB' "$CODE/driver.sh"))"; exit 1; }
echo "l1 $CODE/cells-lever1.txt" > "$OUT/campaign.txt"
export WINDOWS_SH=$CODE/windows1107.sh JOBS=${JOBS:-2} THREADS=${THREADS:-4} REF=${REF:-/box/srv-cold/tk1024/run} OFFS="x_e25_cn cn_s6p0_m2" EMPTY= SIGC=${SIGC-/data/p42-sigcache}
export WINS=${WINS:-"wa wc wb fwd y10 y11 y12 y09 y08 m01 m02 m03 m04 m05 m06 n1"} LOCK_WAIT=${LOCK_WAIT:-21600} P42_MODE=exclusive MIN_FREE_GB=${MIN_FREE_GB:-8}
echo "run header: nproc $(nproc), load $(cut -d' ' -f1-3 /proc/loadavg), free /data $(df -BG --output=avail /data | tail -1 | tr -d ' ') , bin ${BIN:-/data/tk1054/p2b/bin/alpha-p2b-pgo} md5 $(md5sum < ${BIN:-/data/tk1054/p2b/bin/alpha-p2b-pgo} | cut -c1-8), cells md5 $(md5sum < $CODE/cells-lever1.txt | cut -c1-8), driver md5 $(md5sum < $CODE/driver.sh | cut -c1-8)"
exec bash "$CODE/driver.sh" "${BIN:-/data/tk1054/p2b/bin/alpha-p2b-pgo}" "$OUT/campaign.txt" "$OUT"

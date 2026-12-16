#!/bin/bash
# TK-1116: run a command under the srv engine lock (exclusive unless P42_MODE=shared; PRIORITY env, default speed for a timing proof).
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 bash run_locked.sh <command…>
set -uo pipefail
ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
. "$ENGINE_LOCK_SH"
export PRIORITY=${PRIORITY:-speed}
p42_lock_acquire || { echo "FAIL engine lock (mode ${P42_MODE:-exclusive})" >&2; exit 1; }
echo "lock held ($(date -u +%FT%TZ), mode ${P42_MODE:-exclusive}), load: $(cut -d' ' -f1-3 /proc/loadavg)"
"$@"
rc=$?
p42_lock_release
exit $rc

#!/bin/bash
# TK-1116: the grid gate (`grid_gate.py`) for several windows under the engine lock. A CORRECTNESS run (no wall is claimed): shared mode by default.
#   systemd-run --unit=tk1116-gate --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash run_grid_gate.sh <bin> <out root> [windows…]
# P42_MODE=exclusive (the env of the unit) takes the lock exclusively when the shared admission refuses (the disk floor, the memory cap).
set -uo pipefail
BIN=${1:?binary}; OUT=${2:?out root}; shift 2
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
. "$ENGINE_LOCK_SH"
PRIORITY=research p42_lock_acquire || { echo "FAIL engine lock (mode ${P42_MODE:-exclusive})" >&2; exit 1; }
mkdir -p "$OUT"
rc=0
for w in $WINS; do
  s=$(date +%s.%N)
  python3 "$HERE/grid_gate.py" "$BIN" "$w" "$OUT/$w" "${CELLS:-24}" || rc=1
  echo "wall $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
done
p42_lock_release
exit $rc

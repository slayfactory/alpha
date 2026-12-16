#!/bin/bash
# TK-1116: the cell-list gate (`cells_gate.py`) for several windows under the engine lock. A CORRECTNESS run (no wall is claimed): shared mode first, exclusive when the shared admission refuses.
#   systemd-run --unit=tk1116-cells-gate --collect -p MemoryMax=20G -p Nice=10 bash run_cells_gate.sh <bin> <out root> [windows…]
set -uo pipefail
BIN=${1:?binary}; OUT=${2:?out root}; shift 2
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
. "$ENGINE_LOCK_SH"
export PRIORITY=${PRIORITY:-research}
# P42_MODE=exclusive in the unit's environment skips the shared attempt (a shared take queues behind every exclusive ticket and starves while exclusive timing cells keep arriving)
if [ "${P42_MODE:-}" != exclusive ] && P42_MODE=shared p42_lock_acquire; then echo "lock: shared"; else echo "lock: shared refused, exclusive"; P42_MODE=exclusive p42_lock_acquire || { echo "FAIL engine lock" >&2; exit 1; }; fi
mkdir -p "$OUT"
rc=0
for w in $WINS; do
  s=$(date +%s.%N)
  python3 "$HERE/cells_gate.py" "$BIN" "$w" "$OUT/$w" "${CELLS:-24}" || rc=1
  echo "wall $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
done
p42_lock_release
exit $rc

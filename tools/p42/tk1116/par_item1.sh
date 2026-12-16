#!/bin/bash
# TK-1116 item 1 (parallel outcomes in list mode): the cell-list gate on 4 windows, then the paired timing, under ONE exclusive lock hold:
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 bash run_locked.sh bash par_item1.sh <new bin> <old bin> <tools dir> <list dir> <out root>
set -uo pipefail
NEW=${1:?new bin}; OLD=${2:?old bin}; T=${3:?tools dir}; L=${4:?list dir}; OUT=${5:?out root}
mkdir -p "$OUT"
rc=0
for w in y08 n1 wb fwd; do
  s=$(date +%s.%N)
  python3 -I "$T/cells_gate.py" "$NEW" "$w" "$OUT/gate/$w" 24 || rc=1
  echo "wall gate $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
done
bash "$T/par_timing.sh" "$OLD" "$NEW" "$T" "$L" "$OUT/timing" 2 || rc=1
exit $rc

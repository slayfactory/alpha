#!/bin/bash
# TK-1116: the n1 smoke of the full pass, ONE engine-lock hold: the half script on n1 (main + evar + long), the same main list through the DEFAULT axes of the grid (no --inv), the equality of the base cells of the two
# (526 sets), the equality of the same cell through the two e axes, and the coverage table of the 105 keys on n1 only.
#   systemd-run --unit=<own> --collect -p MemoryMax=30G -p Nice=10 -E PRIORITY=speed bash run_locked.sh bash full_pass_smoke.sh <bin> <tools dir> <out root> <build-keys-398.tsv>
set -uo pipefail
BIN=${1:?bin}; T=${2:?tools dir}; OUT=${3:?out root}; KEYS=${4:?build-keys-398.tsv}
rc=0
bash "$T/full_pass_half.sh" "$BIN" "$T" "$OUT" smoke n1 || rc=1
s=$(date +%s.%N)
python3 -I "$T/screen_pass.py" --bin "$BIN" --levels "$OUT/list/main/levels.txt" --items "$OUT/list/main/items.tsv" --out "$OUT/smoke/defaxes2" --windows n1 --cells base --split block --procs 2 --threads 4 --cap-gb 1 --resume > "$OUT/smoke/defaxes2.out" 2>&1 || rc=1
echo "WALL smoke defaxes $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
tail -n 1 "$OUT/smoke/defaxes2.out" | cut -c1-400
python3 -I "$T/screen_same_cells.py" "$OUT/smoke/main" "$OUT/smoke/defaxes2" || rc=1
python3 -I "$T/screen_same_cells.py" "$OUT/smoke/main" "$OUT/smoke/evar" || rc=1
python3 -I "$T/screen_coverage.py" --keys "$KEYS" --run main="$OUT/smoke/main" --run evar="$OUT/smoke/evar" --run long="$OUT/smoke/long" --windows n1 --out "$OUT/smoke/coverage-n1.tsv" || rc=1
exit $rc

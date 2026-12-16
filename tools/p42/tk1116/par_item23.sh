#!/bin/bash
# TK-1116 items 1 (equivalence record), 2 and 3: the old-vs-new byte comparison of the cell lists, then the axes gate (short) with the item-2 binary and the axes gate (long) with the item-3 binary, under ONE exclusive lock hold:
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 bash run_locked.sh bash par_item23.sh <old bin> <item-1 bin> <item-2 bin> <item-3 bin> <tools dir> <registry dir> <item-1 gate root> <out root> [windows for the axes gates, "n1 y08"] [cells per set, 16]
set -uo pipefail
OLD=${1:?old}; B1=${2:?item 1 bin}; B2=${3:?item 2 bin}; B3=${4:?item 3 bin}; T=${5:?tools}; REG=${6:?registry dir}; G1=${7:?item 1 gate root}; OUT=${8:?out root}
WINS=${9:-"n1 y08"}; NC=${10:-16}
mkdir -p "$OUT"
rc=0
echo "== item 1: old vs new binary on the gate lists"
python3 -I "$T/par_equiv.py" "$OLD" "$B1" "$G1" y08 n1 wb fwd > "$OUT/equiv.log" 2>&1 || rc=1
grep -v '^PAIR' "$OUT/equiv.log" | cut -c1-300
PAIRS=$(grep '^PAIR' "$OUT/equiv.log" | sed 's/^PAIR /--pair /' | tr '\n' ' ')
if [ -n "$PAIRS" ]; then
  mkdir -p "$OUT/ledger"
  REG_DIR="$OUT/ledger" python3 -I "$REG/guard.py" equiv --new "$B1" --old "$OLD" --scope grid-cells $PAIRS -- true > "$OUT/equiv-row.json" 2> "$OUT/equiv-guard.err" || rc=1
  python3 -I -c "import json,sys; r=json.load(open('$OUT/equiv-row.json')); print('guard equiv: new', r['new'][:8], 'old', r['old'][:8], len(r['pairs']), 'pairs', r['files'], 'files md5-equal, digest', r['digest'])" || { rc=1; tail -n 3 "$OUT/equiv-guard.err"; }
fi
for side in short long; do
  if [ "$side" = short ]; then BIN=$B2; else BIN=$B3; fi
  echo "== axes gate, side $side, binary $BIN"
  for w in $WINS; do
    s=$(date +%s.%N)
    python3 -I "$T/axes_gate.py" "$BIN" "$w" "$OUT/axes-$side/$w" "$side" "$NC" || rc=1
    echo "wall axes $side $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
  done
done
exit $rc

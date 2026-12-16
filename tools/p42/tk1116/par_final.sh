#!/bin/bash
# TK-1116: the final binary - (1) old vs final byte comparison on the 4 gate lists (guard equiv record), (2) the axes gates on many windows, short and long side, under ONE exclusive lock hold:
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 -E PRIORITY=research bash run_locked.sh bash par_final.sh <old bin> <final bin> <tools dir> <registry dir> <item-1 gate root> <out root> "<windows>" [cells per set, 24]
set -uo pipefail
OLD=${1:?old}; FIN=${2:?final bin}; T=${3:?tools}; REG=${4:?registry dir}; G1=${5:?item 1 gate root}; OUT=${6:?out root}; WINS=${7:?windows}; NC=${8:-24}
mkdir -p "$OUT"
rc=0
echo "== final binary vs the base binary on the gate lists"
python3 -I "$T/par_final.py" "$FIN" "$G1" y08 n1 wb fwd > "$OUT/final-equiv.log" 2>&1 || rc=1
grep -v '^PAIR' "$OUT/final-equiv.log" | cut -c1-300
PAIRS=$(grep '^PAIR' "$OUT/final-equiv.log" | sed 's/^PAIR /--pair /' | tr '\n' ' ')
if [ -n "$PAIRS" ]; then
  mkdir -p "$OUT/ledger"
  REG_DIR="$OUT/ledger" python3 -I "$REG/guard.py" equiv --new "$FIN" --old "$OLD" --scope grid-cells $PAIRS -- true > "$OUT/equiv-row.json" 2> "$OUT/equiv-guard.err" || rc=1
  python3 -I -c "import json; r=json.load(open('$OUT/equiv-row.json')); print('guard equiv: new', r['new'][:8], 'old', r['old'][:8], len(r['pairs']), 'pairs', r['files'], 'files md5-equal, digest', r['digest'])" || { rc=1; tail -n 3 "$OUT/equiv-guard.err"; }
fi
for side in short long; do
  echo "== axes gate, side $side, binary $FIN"
  for w in $WINS; do
    s=$(date +%s.%N)
    python3 -I "$T/axes_gate.py" "$FIN" "$w" "$OUT/axes-$side/$w" "$side" "$NC" > "$OUT/axes-$side-$w.log" 2>&1 || rc=1
    grep -E '^(axes gate|per value|RUN FAILED|TRADES DIFFER|SUMMARY|NO FILE|AXES|records|Traceback|.*Error)' "$OUT/axes-$side-$w.log" | cut -c1-1400
    echo "wall axes $side $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
  done
done
exit $rc

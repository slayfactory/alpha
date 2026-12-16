#!/bin/bash
# TK-1116 batched values: the byte-equality gate of a batched pass against separate builds of the same values, on the windows given.
#   systemd-run --unit=tk1116-bv-eq --collect -p MemoryMax=20G -p Nice=10 [-E P42_MODE=shared] bash values_eq_gate.sh <master bin> <new bin> <values file> <out dir> <regtools dir> <windows…>
# 1. `values_pass.sh eq-sep` with the MASTER binary: one engine single-table hook (`P42_XTABLE`) per value and window (the master path, nothing shared between values);
# 2. `values_pass.sh eq-bat` with the NEW binary: ONE pass per window over all the values (`P42_XBATCH`) with `P42_XBATCH_SPLIT`, the table set of every value written on its own;
# 3. `values_pass.sh eq`: md5 of `xtable.json`, `xtable.bin` and the map `xtable.xm` (except its mtime field) per value and window;
# 4. `guard.py equiv` (scope `batched-values`; a PRIVATE ledger <out dir>/reg, the live ledger is not written): the pairs are directories holding `xtable.json` + `xtable.bin` of the old and the new side.
# The output of every step is printed; `Equiv:` is the last line (files, digest).
set -uo pipefail
MB=${1:?master binary}; NB=${2:?new binary}; VAL=${3:?values file}; OUT=${4:?out dir}; RT=${5:?dir with guard.py and snap.py}; shift 5
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-$HERE/../tk1054/engine-lock.sh}
. "$ENGINE_LOCK_SH"; PRIORITY=speed p42_lock_acquire || { echo "FAIL lock"; exit 1; }
export LOCK_HELD=1 SIGC=
mkdir -p "$OUT"
bash "$HERE/values_pass.sh" eq-sep "$MB" "$VAL" "$OUT" $WINS 2>&1 | grep -E "TIME|FAIL|DONE"
bash "$HERE/values_pass.sh" eq-bat "$NB" "$VAL" "$OUT" $WINS 2>&1 | grep -E "TIME|FAIL|DONE"
bash "$HERE/values_pass.sh" eq "$NB" "$VAL" "$OUT" $WINS 2>&1 | grep -E "EQ|MISSING|FAIL" | tee "$OUT/eq.txt" | tail -n 25
p42_lock_release
ids=$(grep -vE '^\s*(#|$)' "$VAL" | cut -d' ' -f1); PA=(); rm -rf "$OUT/pairs"
for w in $WINS; do for id in $ids; do
  o=$OUT/pairs/old/$w-$id; n=$OUT/pairs/new/$w-$id; mkdir -p "$o" "$n"
  for f in xtable.json xtable.bin; do ln -s "$OUT/single/$id/$w/tables/$id/$f" "$o/$f"; ln -s "$OUT/split/$w/$id/$f" "$n/$f"; done
  PA+=(--pair "$o" "$n")
done; done
mkdir -p "$OUT/reg"
REG_DIR=$OUT/reg python3 -I "$RT/guard.py" equiv --new "$NB" --old "$MB" --scope batched-values "${PA[@]}" > "$OUT/equiv-row.json" 2> "$OUT/equiv.err"; rc=$?
python3 -I - "$OUT/equiv-row.json" "$rc" "$OUT/equiv.err" <<'EOF'
import json, sys
rc = sys.argv[2]
try:
    r = json.load(open(sys.argv[1]))
    print(f"Equiv: guard.py equiv scope {r['scope']}, new {r['new']} old {r['old']}, {len(r['pairs'])} pairs, {r['files']} files md5-equal, digest {r['digest']}")
except Exception:
    print(f"Equiv: FAILED rc={rc}: " + open(sys.argv[3]).read()[-300:])
EOF

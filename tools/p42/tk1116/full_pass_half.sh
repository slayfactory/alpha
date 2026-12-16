#!/bin/bash
# TK-1116: ONE half of the full screen pass (a list of windows) under ONE engine-lock hold: three invocations of screen_pass.py one after another (main short, evar = second e axis, long), `--procs 2 --threads 4 --cap-gb 1`.
#   systemd-run --unit=<own> --collect -p MemoryMax=30G -p Nice=10 -E PRIORITY=speed bash run_locked.sh bash full_pass_half.sh <bin> <tools dir> <out root> <half name> <windows csv>
# The lists come from full_pass_prep.sh (<out root>/list/{main,evar,long}). Prints `WALL <half> <invocation> <s>` per invocation and `WALL <half> total`; `--resume` skips a finished task of an earlier try.
set -uo pipefail
BIN=${1:?bin}; T=${2:?tools dir}; OUT=${3:?out root}; HALF=${4:?half name}; WINS=${5:?windows csv}
PROCS=${PROCS:-2}; THREADS=${THREADS:-4}; CAP=${CAP:-1}
L=$OUT/list; H=$OUT/$HALF; mkdir -p "$H"
rc=0
t_all=$(date +%s.%N)
run() {
  name=$1; shift
  s=$(date +%s.%N)
  python3 -I "$T/screen_pass.py" --bin "$BIN" --levels "$L/$name/levels.txt" --items "$L/$name/items.tsv" --out "$H/$name" --windows "$WINS" --cells base --inv "$name" \
    --split block --procs "$PROCS" --threads "$THREADS" --cap-gb "$CAP" --resume "$@" > "$H/$name.out" 2>&1
  r=$?
  echo "WALL $HALF $name $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s rc=$r"
  tail -n 2 "$H/$name.out" | cut -c1-500
  [ $r -eq 0 ] || rc=1
}
run main --axes-ids B_L-129_both,B_TK-493_S
run evar --axes-ids B_L-129_both,B_TK-493_S
run long --axes-ids B_TK-493_L
echo "WALL $HALF total $(awk -v a="$t_all" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s rc=$rc"
exit $rc

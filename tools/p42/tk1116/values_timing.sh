#!/bin/bash
# TK-1116 batched values: PAIRED timing of N value builds one after another (`values_pass.sh sep`) against ONE batched pass (`values_pass.sh bat`), several rounds, under ONE exclusive engine-lock hold.
#   systemd-run --unit=tk1116-bv-time --collect -p MemoryMax=20G -p Nice=10 bash values_timing.sh <bin> <values file> <out dir> <rounds> <windows…>
# The values file has N lines. A round runs the cells `sep` (N values separately: engine pass + native columns each), `bat` (all N in one pass + ONE native-column run on the union) and, when `N3=<file with the first 3
# lines>` is set, `bat3`; the order of `sep` and `bat` alternates by round (the first of a round meets a colder page cache). The batched cell is repeated for the N=3 file when given.
# Output lines: `CELL <round> <cell> <wall s> load1 <before> rustc <n>`; the `TIME` lines of every step follow the cell they belong to.
# The signal cache is off (SIGC empty): every pass computes phase 1, a fresh value. Outputs go to <out dir> (use tmpfs, /data has no room); each round overwrites the same files.
set -uo pipefail
BIN=${1:?binary}; VAL=${2:?values file}; OUT=${3:?out dir}; ROUNDS=${4:?rounds}; shift 4
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-$HERE/../tk1054/engine-lock.sh}
. "$ENGINE_LOCK_SH"; PRIORITY=speed p42_lock_acquire || { echo "FAIL lock"; exit 1; }
export LOCK_HELD=1 SIGC=
mkdir -p "$OUT"
cell() { # <round> <cell> <mode> <values file>
  local r=$1 c=$2 m=$3 v=$4 l1 rc s0 s1
  read -r l1 _ < /proc/loadavg; rc=$(pgrep -c -x rustc || true)
  echo "pre-cell load1 $l1 rustc ${rc:-0}"
  s0=$(date +%s.%N); bash "$HERE/values_pass.sh" "$m" "$BIN" "$v" "$OUT/$c" $WINS 2>&1 | grep -E "TIME|FAIL|BENCH"; s1=$(date +%s.%N)
  echo "CELL $r $c $(awk -v a="$s0" -v b="$s1" 'BEGIN{printf "%.1f", b-a}') load1 $l1 rustc ${rc:-0}"
}
for r in $(seq 1 "$ROUNDS"); do
  if [ $((r % 2)) = 1 ]; then cell "$r" sep sep "$VAL"; cell "$r" bat bat "$VAL"; else cell "$r" bat bat "$VAL"; cell "$r" sep sep "$VAL"; fi
  [ -n "${N3:-}" ] && cell "$r" bat3 bat "$N3"
done
p42_lock_release
echo "DONE timing"

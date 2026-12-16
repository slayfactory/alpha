#!/bin/bash
# TK-1117 part W: what the family step and the blind sample add to the wall of an answer. N pairs of runs of one feature on the same windows (HOLD=off, so both see all of them), alternating:
#   A  the lane as it was (part L): SIGNULL_SAMPLE=0 (the 8 best rows), no family ledger
#   B  part W: the blind sample of 24 cells, the draws file, the family ledger and the family null on the card
# One line a run: the wall save -> answer, the wall without the wait for the engine lock, the family step. The summary gives the medians and the difference.
#   bash family_wall.sh <feature> [N=8] [log]      env: SET (u16), BIN, WORKROOT, THREADS (as idea.sh)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
F=${1:?feature file}; N=${2:-8}; LOG=${3:-/dev/stdout}
export SET=${SET:-u16} HOLD=off FAMILY=wall-ab
LED=${TMPDIR:-/tmp}/family_wall_$$.jsonl; rm -f "$LED"
one() {  # <A|B> <i>
  local err
  if [ "$1" = A ]; then err=$(SIGNULL_SAMPLE=0 FAMILY_LEDGER= TAG="fwall_A_$2" bash "$HERE/idea.sh" "$F" 2>&1 > /dev/null)
  else err=$(SIGNULL_SAMPLE=24 FAMILY_LEDGER=$LED TAG="fwall_B_$2" bash "$HERE/idea.sh" "$F" 2>&1 > /dev/null); fi
  local w lw fs
  w=$(echo "$err" | sed -n 's/^idea: wall save -> answer \([0-9.]*\) s.*/\1/p'); lw=$(echo "$err" | sed -n 's/.*lock wait \([0-9.]*\) s.*/\1/p'); fs=$(echo "$err" | sed -n 's/^idea: family step \([0-9.]*\) s/\1/p')
  echo "arm $1 run $2 wall ${w:-FAILED} s lock wait ${lw:-0} s family step ${fs:-0} s load $(cut -d' ' -f1 /proc/loadavg)"
}
{
echo "# family wall: feature $(basename "$F") set $SET pairs $N host $(hostname) nproc $(nproc) $(date -u +%FT%TZ)"
for i in $(seq 1 "$N"); do one A "$i"; one B "$i"; done
} > "$LOG" 2>&1
awk '/^arm / { a=$2; w=$6; lw=$10; n[a]++; W[a,n[a]]=w-lw; F[a]+=$14 }
     function med(a,  k, j, v, x) { for (k=1;k<=n[a];k++) x[k]=W[a,k]; for (k=2;k<=n[a];k++) { v=x[k]; j=k-1; while (j>=1 && x[j]>v) { x[j+1]=x[j]; j-- } x[j+1]=v } return x[int((n[a]+1)/2)] }
     END { printf "SUMMARY wall without the lock wait, median: A (part L) %.2f s over %d runs, B (part W) %.2f s over %d runs, B - A = %+.2f s; mean family step %.3f s\n", med("A"), n["A"], med("B"), n["B"], med("B")-med("A"), F["B"]/(n["B"]?n["B"]:1) }' "$LOG" | tee -a "$LOG"

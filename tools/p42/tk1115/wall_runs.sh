#!/bin/bash
# TK-1115 part L: the wall of the lane, measured and logged. N runs of one feature on one table set, the nulls ON (the default of the lane) and the nulls OFF (NO_NULL=1), the engine lock taken as in any run.
#   bash wall_runs.sh <feature> [N=10] [log]      env: SET (u16), THREADS, BIN, WORKROOT (as idea.sh)
#   bash wall_runs.sh --summary <log>    the summary of a log (also appended by a run): per mode, the walls as measured and the walls WITHOUT the wait for the engine lock (another executor's engine run holds it: that wait is the
#                                        queue, not the lane), min / median / max, and the number of runs that waited over 1 s
# One line a run: mode, run number, the wall save -> answer, the stage walls, the engine idle share, the lock wait, the load of the server.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
summary() {  # <log>
  awk '/^nulls (on|off) run [0-9]+ wall [0-9.]+ s/ {
         m=$2; w=$6; lw=0; for (i=1;i<=NF;i++) if ($i=="lock" && $(i+1)=="wait") lw=$(i+2);
         n[m]++; W[m,n[m]]=w; X[m,n[m]]=w-lw; if (lw>1) q[m]++ }
       function stat(m, A,   k, a, j, t, v) { for (k=1;k<=n[m];k++) a[k]=A[m,k];
         for (k=2;k<=n[m];k++) { v=a[k]; j=k-1; while (j>=1 && a[j]>v) { a[j+1]=a[j]; j-- } a[j+1]=v }
         return sprintf("min %.2f, median %.2f, max %.2f", a[1], a[int((n[m]+1)/2)], a[n[m]]) }
       END { for (m in n) printf "SUMMARY nulls %s: %d runs; wall save->answer as measured: %s s; without the lock wait: %s s; runs that waited for the engine lock over 1 s: %d\n", m, n[m], stat(m, W), stat(m, X), q[m]+0 }' "$1" | sort -r
}
[ "${1:-}" = "--summary" ] && { summary "${2:?log}"; exit 0; }
F=${1:?feature file}; N=${2:-10}; LOG=${3:-/dev/stdout}
export SET=${SET:-u16} FAMILY=${FAMILY:-wall-runs}   # the wall runs are not trials of the day's family (TK-1117)
{
echo "# wall runs: feature $(basename "$F") set $SET runs $N threads ${THREADS:-8} host $(hostname) load at start $(cut -d' ' -f1-3 /proc/loadavg) nproc $(nproc) $(date -u +%FT%TZ)"
for mode in on off; do
  for i in $(seq 1 "$N"); do
    if [ "$mode" = off ]; then export NO_NULL=1; else unset NO_NULL; fi
    err=$(TAG="wall_${mode}_$i" bash "$HERE/idea.sh" "$F" 2>&1 > /dev/null)
    w=$(echo "$err" | sed -n 's/^idea: wall save -> answer \([0-9.]*\) s.*/\1/p')
    lw=$(echo "$err" | sed -n 's/.*lock wait \([0-9.]*\) s.*/\1/p')
    st=$(echo "$err" | sed -n 's/^idea: \([a-z]*\) *\([0-9.]*\) s$/\1 \2/p' | tr '\n' ' ')
    idle=$(echo "$err" | sed -n 's/.*idle share of [0-9]* threads \([0-9n/a]* *%*\);.*/\1/p')
    echo "nulls $mode run $i wall ${w:-FAILED} s | $st| idle $idle | lock wait ${lw:-?} s | load $(cut -d' ' -f1 /proc/loadavg)"
    [ -n "$w" ] || echo "$err" | tail -n 5
  done
done
} > "$LOG" 2>&1
[ "$LOG" = /dev/stdout ] || summary "$LOG" >> "$LOG"

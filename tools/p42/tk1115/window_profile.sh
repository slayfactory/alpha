#!/bin/bash
# TK-1115 window profile (item 1): where the wall of one engine window goes. Same commands as plain_proof.sh `time` (batch_bench.sh … batch, one unfiltered entry config of sets/u16.base.txt, no signal cache,
# 8 threads, the master binary), the whole chain under ONE hold of the engine lock, outputs on /dev/shm.
#   window_profile.sh <engine bin> <root> <windows…>          env: REPS (3 timed runs), PERF_REPS (1), PROF_FREQ (999), SKIP_PERF=1
# per window: w = a warm-up run (not timed), t1..tN = timed runs with the poller (log line times, CPU every 100 ms), p1..pM = runs under `perf record -e cpu-clock -k mono`.
set -uo pipefail
MB=${1:?engine bin}; ROOT=${2:?root dir}; shift 2
WINS=${*:-n1 y08 fwd wb}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BB="$HERE/../tk1108/batch_bench.sh"
mkdir -p "$ROOT"
VAR="$ROOT/variants.txt"; grep -vE '^\s*(#|$)' "$HERE/sets/u16.base.txt" | head -1 > "$VAR"
RES="$ROOT/results.tsv"
. "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
PRIORITY=speed p42_lock_acquire || { echo "window_profile: engine lock not got"; exit 1; }
printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
echo "lock held $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
export SIGC="" THREADS=${THREADS:-8} REAL_BIN="$MB" PROF_FREQ=${PROF_FREQ:-999}
[ -s "$RES" ] || printf 'window\trun\twall_s\tload_start\tload_end\tbench_line\n' > "$RES"
run() {   # run <window> <tag> <mode time|perf>
  local w=$1 tag=$2 mode=$3 out="$ROOT/$1/$2"
  rm -rf "$out"; mkdir -p "$out"
  local l0 line
  l0=$(cut -d' ' -f1 /proc/loadavg)
  line=$(PROF_MODE=$mode bash "$BB" "$HERE/prof_wrap.sh" "$VAR" "$w" batch "$out" 2>&1 | grep -E "^BENCH|^FAIL")
  local wall; wall=$(echo "$line" | sed -nE 's/.*wall ([0-9.]+) s.*/\1/p')
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$w" "$tag" "${wall:-FAIL}" "$l0" "$(cut -d' ' -f1 /proc/loadavg)" "$line" | tee -a "$RES"
}
for w in $WINS; do
  run "$w" w time
  for r in $(seq 1 "${REPS:-3}"); do run "$w" "t$r" time; done
  [ "${SKIP_PERF:-0}" = 1 ] || for r in $(seq 1 "${PERF_REPS:-1}"); do run "$w" "p$r" perf; done
done
echo "chain done $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140

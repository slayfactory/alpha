#!/bin/bash
# TK-1115 window profile (item 2): where the wall of ONE new-level list build goes (build_set.sh in list mode: `batch-ext` per window x 16, then `breakout xcols` three families at once, then the checks).
#   list_profile.sh <engine bin> <root> <list file> [windows…]        env: PASSES ("time perf"), THREADS
# One hold of the engine lock for the whole chain (the children get the stub); each pass builds its own set `<root>/sets/prof_<pass>`; every engine call goes through prof_wrap.sh
# (poller: log line times + CPU timeline; the perf pass: `perf record -e cpu-clock`). Stage walls are the ones build_set.sh prints (batches wall, native columns wall) and the wall of the whole command.
set -uo pipefail
MB=${1:?engine bin}; ROOT=${2:?root dir}; LIST=${3:?list file}; shift 3
WINS=${*:-}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
mkdir -p "$ROOT"
. "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
PRIORITY=speed p42_lock_acquire || { echo "list_profile: engine lock not got"; exit 1; }
printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
echo "lock held $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
export REAL_BIN="$MB" PROF_FREQ=${PROF_FREQ:-999} THREADS=${THREADS:-8} SETS_ROOT="$ROOT/sets" SIGC=""
for pass in ${PASSES:-time perf}; do
  s=$(date +%s.%N)
  PROF_MODE=$pass SIGLIST="$LIST" bash "$HERE/build_set.sh" "$HERE/prof_wrap.sh" "prof_$pass" "$HERE/sets/u16.base.txt" $WINS > "$ROOT/build_$pass.log" 2>&1
  rc=$?
  echo "pass $pass rc=$rc whole build_set.sh wall $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s; load $(cut -d' ' -f1-3 /proc/loadavg)" | tee -a "$ROOT/passes.log"
  grep -E "wall|WARN|list rows|helper" "$ROOT/build_$pass.log" | cut -c1-220 | head -12
done
echo "chain done $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140

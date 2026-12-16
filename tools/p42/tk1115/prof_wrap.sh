#!/bin/bash
# TK-1115 window profile: stands in for the engine binary of batch_bench.sh / build_set.sh (they call `$BIN breakout …` with stdout and stderr in a log file).
# Starts prof_poll.py beside the engine (log line times, CPU timeline), then execs the real engine, under `perf record` when PROF_MODE=perf.
#   env: REAL_BIN (the engine), PROF_MODE (time | perf), PROF_FREQ (999), PROF_CG (perf call-graph mode, unset = flat), PROF_DIR (where prof-<log name>.* and perf data go; default the log's directory)
LOG=$(readlink /proc/$$/fd/1 2>/dev/null)
case "$LOG" in /*) ;; *) exec "$REAL_BIN" "$@" ;; esac     # not a file: no profile
D=${PROF_DIR:-$(dirname "$LOG")}; mkdir -p "$D"; P="$D/prof-$(basename "$LOG")"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ "${PROF_MODE:-time}" = perf ]; then
  python3 "$HERE/prof_poll.py" "$LOG" "$P" $$ 0 &
  CG=(); [ -n "${PROF_CG:-}" ] && CG=(--call-graph "$PROF_CG")   # PROF_CG=dwarf,16384: call chains (slow, only for a caller breakdown, never a timing)
  exec perf record -q -e cpu-clock -F "${PROF_FREQ:-999}" "${CG[@]}" -k mono -o "$P.perf" "$REAL_BIN" "$@"
else
  python3 "$HERE/prof_poll.py" "$LOG" "$P" $$ 1 &
  exec "$REAL_BIN" "$@"
fi

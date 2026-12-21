#!/usr/bin/env bash
# TK-1125 engine speed-up: one engine pass over a cells file with a given binary, timed (wall, user, sys), under the engine lock as an own unit (wait for the lock, never kill).
#   bash speed_run.sh <label> <binary> <cells.tsv> [perf]
# Output in $OUT (default /data/tk1125/engine-speed/<label>/): book.tsv, cells.tsv, coin3.tsv, run.json, time.txt (wall user sys, 8 threads), the busy share `(user+sys)/(wall*8)` on stdout; `perf` also records
# `perf.data` (99 Hz, call graph) and writes the top 25 by self time to perf-top.tsv.
set -eu
L=${1:?label}; BIN=${2:?binary}; CELLS=${3:?cells.tsv}; MODE=${4:-}
W=${W:-/data/tk1125/engine-speed}; O=$W/$L; CTX=${CTX:-/data/tk1125/retune-v3/ctx/one}; TH=${THREADS:-8}
BLOCKS=${BLOCKS:-2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18}
mkdir -p "$O"; rm -f "$O"/book.tsv "$O"/time.txt
if [ "$MODE" = perf ]; then WRAP="perf record -F 99 -g -o $O/perf.data --"; else WRAP=; fi
flock /data/p42-engine.lock systemd-run --unit="tk1125-es-$L" --collect --wait -p MemoryMax=40G \
  bash -c "TIMEFORMAT='%R %U %S'; { time $WRAP $BIN retune run --stage es-$L --cells $CELLS --ctx-root $CTX --blocks $BLOCKS --phases 0,250,500,750 --threads $TH --d0 10000 --out $O > $O/stdout.json 2> $O/stderr.log ; } 2> $O/time.txt"
read -r wall user sys < "$O/time.txt"
awk -v w="$wall" -v u="$user" -v s="$sys" -v t="$TH" 'BEGIN{printf "wall %.1f s, cpu %.1f s, busy %.1f %%\n", w, u+s, 100*(u+s)/(w*t)}'
if [ "$MODE" = perf ]; then
  { printf 'self time\tsamples\tsymbol\n'
    perf report -i "$O/perf.data" -n --no-children --sort symbol --stdio -g none 2> /dev/null | grep -E '^ +[0-9.]+%' | head -25 \
      | sed -E 's/^ *([0-9.]+%) +([0-9]+) +\[.\] +(.*[^ ]) *$/\1\t\2\t\3/; s/ +- +- *$//'; } > "$O/perf-top.tsv"
  cat "$O/perf-top.tsv"
fi

#!/usr/bin/env bash
# as speed_run.sh but WITHOUT taking the lock (the caller holds /data/p42-engine.lock); env THREADS, ONLY (comma list of coins), PERF=1
set -eu
L=${1:?label}; BIN=${2:?binary}; CELLS=${3:?cells.tsv}
W=/data/tk1125/engine-speed; O=$W/$L; CTX=/data/tk1125/retune-v3/ctx/one; TH=${THREADS:-8}
case $CELLS in /*) ;; *) CELLS=$W/$CELLS;; esac
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
mkdir -p "$O"; rm -f "$O"/book.tsv "$O"/time.txt
if [ "${PERF:-0}" = 1 ]; then WRAP="perf record -F 99 -g -o $O/perf.data --"; else WRAP=; fi
if [ -n "${ONLY:-}" ]; then OPT="--only $ONLY"; else OPT=; fi
systemd-run --unit="tk1125-es-$L" --collect --wait -p MemoryMax=40G \
  bash -c "TIMEFORMAT=\"%R %U %S\"; { time $WRAP $BIN retune run --stage ${STAGE:-es-$L} --cells $CELLS --ctx-root $CTX --blocks $BLOCKS --phases 0,250,500,750 --threads $TH $OPT --d0 10000 --out $O > $O/stdout.json 2> $O/stderr.log ; } 2> $O/time.txt"
read -r wall user sys < "$O/time.txt"
awk -v l="$L" -v w="$wall" -v u="$user" -v s="$sys" -v t="$TH" "BEGIN{printf \"%s: wall %.1f s, cpu %.1f s, busy %.1f %%\n\", l, w, u+s, 100*(u+s)/(w*t)}"
if [ "${PERF:-0}" = 1 ]; then
  { printf "self time\tsamples\tsymbol\n"
    perf report -i "$O/perf.data" -n --no-children --sort symbol --stdio -g none 2> /dev/null | grep -E "^ +[0-9.]+%" | head -25 \
      | sed -E "s/^ *([0-9.]+%) +([0-9]+) +\[.\] +(.*[^ ]) *$/\1\t\2\t\3/; s/ +- +- *$//"; } > "$O/perf-top.tsv"
fi
rm -f "$O/perf.data"

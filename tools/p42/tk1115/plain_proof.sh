#!/bin/bash
# TK-1115 part P (plain tick cache): the tables of the master binary against the same engine with the plain cache (`P42_PLAIN`), window by window, and the cost of the tick reads.
#   plain_proof.sh eq   <master bin> <plain bin> <root> <windows…>   no engine lock, may run beside other jobs (systemd-run -p MemoryMax=20G): the md5 of every table file
#   plain_proof.sh time <master bin> <plain bin> <root> <windows…>   the engine lock, ONE run at a time, alone on the engine: wall and the engine's own tick-read counters
# Runs per window (`batch_bench.sh … batch`, one unfiltered entry config of `sets/u16.base.txt`, no signal cache, so phase 1 reads ticks too):
#   m   master binary, no P42_PLAIN             a   plain binary, P42_PLAIN unset (the switch is off by default)
#   p1  plain binary, cache COLD (first read of the window's days writes the files; days shared with an earlier window are already warm)
#   p2  plain binary, cache WARM (every day is read from the plain file)
# eq: the md5 list of batch/ (xbatch.json, xmask.bin, super/*; not the mapped copy super/xtable.xm, which carries the mtime of xtable.bin) of m, a, p1, p2 must be the same; `results.tsv` has one line per run, `eq.txt` the verdict.
# time: m and p2 alternate three times; the plain cache of the window is warmed first by one run (tp1, not timed). Outputs: `<root>` (put it on /dev/shm); the cache: PLAIN_DIR.
set -uo pipefail
MODE=${1:?eq|time}; MB=${2:?master bin}; PB=${3:?plain bin}; ROOT=${4:?root dir}; shift 4
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BB="$HERE/../tk1108/batch_bench.sh"
mkdir -p "$ROOT"
VAR="$ROOT/variants.txt"; grep -vE '^\s*(#|$)' "$HERE/sets/u16.base.txt" | head -1 > "$VAR"
PLAIN=${PLAIN_DIR:-$ROOT/plain-cache}
RES="$ROOT/results-$MODE.tsv"
if [ "$MODE" = eq ]; then   # a stub in place of the lock: correctness runs go beside other jobs
  printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
else   # the whole chain under ONE hold of the engine lock (no other lock-respecting job between two of its runs), the children get the stub
  . "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
  PRIORITY=speed p42_lock_acquire || { echo "plain_proof: engine lock not got"; exit 1; }
  printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
  echo "lock held $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"
  ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
fi
export SIGC=""   # no signal cache: phase 1 reads the ticks as well (the cache of the other binary is not a factor either)
export THREADS=${THREADS:-8}
[ -s "$RES" ] || printf 'window\trun\twall_s\tphase1_s\tphase2_s\tmd5_tables\ttick_read_line\n' > "$RES"

run() {   # run <tag> <bin> <plain on 0|1> <window> [rep]
  local tag=$1 bin=$2 on=$3 w=$4 rep=${5:-}
  local out="$ROOT/$w/$tag$rep"
  rm -f "$out/log" 2>/dev/null
  local ev=(); [ "$on" = 1 ] && ev=(P42_PLAIN="$PLAIN" P42_PLAIN_CAP_GB=${PLAIN_CAP_GB:-8} P42_PLAIN_MIN_FREE_GB=${PLAIN_MIN_FREE_GB:-6})
  local line; line=$(env "${ev[@]}" bash "$BB" "$bin" "$VAR" "$w" batch "$out" 2>&1 | grep -E "^BENCH|^FAIL")
  local wall p1 p2 md rd
  wall=$(echo "$line" | sed -nE 's/.*wall ([0-9.]+) s.*/\1/p')
  p1=$(grep -oE 'фаза 1 готова за [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  p2=$(grep -oE 'фаза 2: стена [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  md=$(cd "$out/batch" 2>/dev/null && find . -type f ! -name "*.xm" | sort | xargs md5sum 2>/dev/null | tee "$ROOT/$w/$tag$rep.md5" | md5sum | cut -c1-12)
  grep -ohE 'файлов [0-9]+, строк [0-9]+, не по порядку [0-9]+, вне суток [0-9]+, плохих строк [0-9]+, ошибок [0-9]+' "$out/log" > "$ROOT/$w/$tag$rep.stat"   # the load counters of the phases: the cache must not move them
  rd=$(grep -A1 '^tick-store:' "$out/log" | grep 'tick-store read' | tr '\n' ' ' | cut -c1-600)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$w" "$tag$rep" "${wall:-FAIL}" "${p1:-}" "${p2:-}" "${md:-none}" "$rd" | tee -a "$RES"
}

if [ "$MODE" = eq ]; then
  for w in $WINS; do
    run m "$MB" 0 "$w"; run a "$PB" 0 "$w"; run p1 "$PB" 1 "$w"; run p2 "$PB" 1 "$w"
  done
  : > "$ROOT/eq.txt"
  for w in $WINS; do
    ok=1; for t in a p1 p2; do cmp -s "$ROOT/$w/m.md5" "$ROOT/$w/$t.md5" || ok=0; cmp -s "$ROOT/$w/m.stat" "$ROOT/$w/$t.stat" || ok=0; done
    n=$(wc -l < "$ROOT/$w/m.md5")
    echo "$w files $n (+ load counters $(wc -l < "$ROOT/$w/m.stat") lines) equal m=a=p1=p2: $([ $ok = 1 ] && echo YES || echo NO)" | tee -a "$ROOT/eq.txt"
  done
else
  for w in $WINS; do
    run tp1 "$PB" 1 "$w"
    for r in 1 2 3; do run m "$MB" 0 "$w" "-$r"; run p2 "$PB" 1 "$w" "-$r"; done
  done
fi
if [ "$MODE" = time ]; then
  echo "chain done $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
fi

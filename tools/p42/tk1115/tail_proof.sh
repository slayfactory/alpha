#!/bin/bash
# TK-1115 phase-2 tail: the tables of the master binary against the same engine with the faster phase-2 tail, window by window, and the wall of both.
#   tail_proof.sh eq   <master bin> <branch bin> <root> <windows…>   no engine lock, may run beside other jobs (systemd-run -p MemoryMax=20G): the md5 of every table file
#   tail_proof.sh time <master bin> <branch bin> <root> <windows…>   the engine lock, ONE run at a time, alone on the engine: paired wall (m then b, b then m, m then b …), REPS rounds
#   tail_proof.sh prof <engine bin> <root> <windows…>                lock-less look: one run a window with P42_XTIMES=1 (the stage timers of the table stage) and the poller (busy threads per 100 ms)
# Runs per window (`batch_bench.sh … batch`, one unfiltered entry config of `sets/u16.base.txt`, no signal cache, 8 threads): m = master binary, b = branch binary.
# eq: the md5 list of batch/ — xbatch.json, xmask.bin, super/xtable.json, super/xtable.bin, and super/xtable.xm with the 8 bytes of the mtime of xtable.bin (offset 40) zeroed — of m and b must be the
#     same; `<root>/<w>/{m,b}.md5` are the lists, `<root>/eq.txt` the verdict, `<root>/<w>/{m,b}/pair/` the files (xm masked) that `guard.py equiv --pair` takes.
# time: `<root>/results-time.tsv` one line per run (window, tag, wall); the pairs are alternated so a drift of the box hits both alike. The outputs go to `<root>` (put it on /dev/shm).
set -uo pipefail
MODE=${1:?eq|time|prof}; shift
if [ "$MODE" = prof ]; then MB=${1:?engine bin}; BB2=""; shift; else MB=${1:?master bin}; BB2=${2:?branch bin}; shift 2; fi
ROOT=${1:?root dir}; shift
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BB="$HERE/../tk1108/batch_bench.sh"
mkdir -p "$ROOT"
VAR="$ROOT/variants.txt"; grep -vE '^\s*(#|$)' "$HERE/sets/u16.base.txt" | head -1 > "$VAR"
RES="$ROOT/results-$MODE.tsv"
if [ "$MODE" = time ]; then   # the whole chain under ONE hold of the engine lock (no other lock-respecting job between two of its runs), the children get the stub
  . "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
  PRIORITY=speed p42_lock_acquire || { echo "tail_proof: engine lock not got"; exit 1; }
  printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
  echo "lock held $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"
  ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
else   # a stub in place of the lock: correctness runs and the look go beside other jobs
  printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
fi
export SIGC=""   # no signal cache: phase 1 reads the ticks as well (as the base walls of the window profile)
export THREADS=${THREADS:-8}
[ -s "$RES" ] || printf 'window\trun\twall_s\tphase1_s\tphase2_s\tmd5_tables\tlog_line\n' > "$RES"

run() {   # run <tag> <bin> <window> [extra env…]
  local tag=$1 bin=$2 w=$3; shift 3
  local out="$ROOT/$w/$tag"
  rm -rf "$out"; mkdir -p "$out"
  local line; line=$(env "$@" bash "$BB" "$bin" "$VAR" "$w" batch "$out" 2>&1 | grep -E "^BENCH|^FAIL")
  local wall p1 p2 md xl
  wall=$(echo "$line" | sed -nE 's/.*wall ([0-9.]+) s.*/\1/p')
  p1=$(grep -oE 'фаза 1 готова за [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  p2=$(grep -oE 'фаза 2: стена [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  # the files that must be equal (xm: the mtime of xtable.bin is in its header, bytes 40..47 are zeroed in the copy under pair/)
  mkdir -p "$out/pair"
  for f in xbatch.json xmask.bin super/xtable.json super/xtable.bin; do [ -f "$out/batch/$f" ] && cp "$out/batch/$f" "$out/pair/$(echo "$f" | tr / _)"; done
  [ -f "$out/batch/super/xtable.xm" ] && python3 - "$out/batch/super/xtable.xm" "$out/pair/super_xtable.xm" <<'PY'
import sys
b = bytearray(open(sys.argv[1], 'rb').read()); b[40:48] = b'\0' * 8; open(sys.argv[2], 'wb').write(b)
PY
  md=$(cd "$out/pair" && md5sum * 2>/dev/null | tee "$ROOT/$w/$tag.md5" | md5sum | cut -c1-12)
  xl=$(grep -E '^xgrid batch [a-z0-9]+:' "$out/log" | grep -oE 'built in .*' | cut -c1-120)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$w" "$tag" "${wall:-FAIL}" "${p1:-}" "${p2:-}" "${md:-none}" "$xl" | tee -a "$RES"
}

case "$MODE" in
eq)
  for w in $WINS; do run m "$MB" "$w"; run b "$BB2" "$w"; done
  : > "$ROOT/eq.txt"
  for w in $WINS; do
    ok=1; cmp -s "$ROOT/$w/m.md5" "$ROOT/$w/b.md5" || ok=0
    echo "$w files $(wc -l < "$ROOT/$w/m.md5") equal m=b: $([ $ok = 1 ] && echo YES || echo NO) (md5 of the list $(md5sum < "$ROOT/$w/m.md5" | cut -c1-12))" | tee -a "$ROOT/eq.txt"
  done ;;
time)
  for w in $WINS; do
    run w "$MB" "$w"     # warm-up of the page cache (not timed)
    for r in $(seq 1 "${REPS:-3}"); do
      if [ $((r % 2)) = 1 ]; then run "m-$r" "$MB" "$w"; run "b-$r" "$BB2" "$w"; else run "b-$r" "$BB2" "$w"; run "m-$r" "$MB" "$w"; fi
    done
  done
  echo "chain done $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140 ;;
prof)
  for w in $WINS; do
    run "x1" "$MB" "$w" P42_XTIMES=1
    grep -E '^xtimes|^xgrid batch [a-z0-9]+:' "$ROOT/$w/x1/log" | cut -c1-520
  done ;;
esac

#!/bin/bash
# TK-1115 part M (minute-bar cache): the tables of the master binary against the same engine with the minute-bar cache (`P42_BARS`), window by window, and the wall of the load.
#   bars_proof.sh eq   <master bin> <new bin> <root> <windows…>   no engine lock, may run beside other jobs: the md5 of every table file
#   bars_proof.sh time <master bin> <new bin> <root> <windows…>   the engine lock, ONE hold for the whole chain, alone on the engine: wall, phases, the load line
# Runs per window (`batch_bench.sh … batch`, one unfiltered entry config of `sets/u16.base.txt`, no signal cache, as `plain_proof.sh`):
#   m   master binary, no P42_BARS              a   new binary, P42_BARS unset (the switch is off by default)
#   c   new binary, cache COLD (the directory is empty: every day is unpacked and written)
#   w   new binary, cache WARM (every day is read from its plain file)
# eq: the md5 list of batch/ (everything but the mapped copy super/xtable.xm) of m, a, c, w must be the same; `results-eq.tsv` has one line per run, `eq.txt` the verdict.
# time: per window m, c, w three times in a rotating order, each timed run preceded by an untimed run of the same variant (`<tag>-0`; the cache directory is emptied before each cold run); `results-time.tsv`. Put <root> on /dev/shm; the cache goes to BARS_DIR (default <root>/bars-cache).
# env: THREADS (8), BARS_DIR, BARS_CAP_GB (20), BARS_MIN_FREE_GB (0: the default directory is on tmpfs), REPS (3).
#      PREWARM (a directory of `.m42` stores, e.g. /data/bars/m42): its files are read once (`cat > /dev/null`) before every timed run, so the page cache holds the stores for the master binary (which reads every
#      store whole) and for the new one alike.
#      QUIET_MAX (900 s): before every timed run the script waits until no rustc / cargo runs and the machine is at most QUIET_CPU (15) % busy (a 1 s /proc/stat sample), at most this long; a run that went
#      ahead without a quiet machine has quiet=0 in `results-time.tsv` (with the busy % and the number of compilers seen), and such a row is not a timing of the engine alone.
set -uo pipefail
MODE=${1:?eq|time}; MB=${2:?master bin}; NB=${3:?new bin}; ROOT=${4:?root dir}; shift 4
WINS=${*:-y08 n1 wb fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BB="$HERE/../tk1108/batch_bench.sh"
mkdir -p "$ROOT"
VAR="$ROOT/variants.txt"; grep -vE '^\s*(#|$)' "$HERE/sets/u16.base.txt" | head -1 > "$VAR"
BARS=${BARS_DIR:-$ROOT/bars-cache}
RES="$ROOT/results-$MODE.tsv"
if [ "$MODE" = eq ]; then   # a stub in place of the lock: correctness runs go beside other jobs
  printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
else   # the whole chain under ONE hold of the engine lock, the children get the stub
  . "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
  PRIORITY=speed p42_lock_acquire || { echo "bars_proof: engine lock not got"; exit 1; }
  printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
  echo "lock held $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"
  ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
fi
export SIGC=""   # no signal cache: phase 1 runs as in the base measurement
export THREADS=${THREADS:-8}
[ -s "$RES" ] || printf 'window\trun\twall_s\tload_s\tphase1_s\tphase2_s\tmd5_tables\tquiet\tbusy_pct\tcompilers\tbars_cache_line\n' > "$RES"

cpu_busy() {   # the machine's busy share over 1 s, percent
  local a b u1 n1 s1 i1 w1 q1 sq1 st1 u2 n2 s2 i2 w2 q2 sq2 st2
  read -r _ u1 n1 s1 i1 w1 q1 sq1 st1 _ < /proc/stat; sleep 1; read -r _ u2 n2 s2 i2 w2 q2 sq2 st2 _ < /proc/stat
  a=$(( (u2-u1)+(n2-n1)+(s2-s1)+(q2-q1)+(sq2-sq1)+(st2-st1) )); b=$(( a + (i2-i1)+(w2-w1) ))
  [ "$b" -gt 0 ] && echo $(( 100 * a / b )) || echo 0
}
quiet_wait() {   # sets QUIET (1/0), BUSY, COMP: waits until no compiler runs and the machine is quiet, at most QUIET_MAX s
  local t0; t0=$(date +%s)
  while :; do
    COMP=$(pgrep -c 'rustc|cargo'); BUSY=$(cpu_busy)
    if [ "$COMP" = 0 ] && [ "$BUSY" -le "${QUIET_CPU:-15}" ]; then QUIET=1; return; fi
    [ $(( $(date +%s) - t0 )) -gt "${QUIET_MAX:-900}" ] && { QUIET=0; return; }
    sleep 3
  done
}
run() {   # run <tag> <bin> <cache on 0|1> <window> [rep]
  local tag=$1 bin=$2 on=$3 w=$4 rep=${5:-}
  local out="$ROOT/$w/$tag$rep"
  rm -f "$out/log" 2>/dev/null
  [ -n "${PREWARM:-}" ] && cat "$PREWARM"/*.m42 > /dev/null 2>&1
  [ "$MODE" = time ] && quiet_wait || { QUIET=-; BUSY=-; COMP=-; }
  local ev=(); [ "$on" = 1 ] && ev=(P42_BARS="$BARS" P42_BARS_CAP_GB=${BARS_CAP_GB:-20} P42_BARS_MIN_FREE_GB=${BARS_MIN_FREE_GB:-0})
  local line; line=$(env "${ev[@]}" bash "$BB" "$bin" "$VAR" "$w" batch "$out" 2>&1 | grep -E "^BENCH|^FAIL")
  local wall ld p1 p2 md bl
  wall=$(echo "$line" | sed -nE 's/.*wall ([0-9.]+) s.*/\1/p')
  ld=$(grep -oE 'загружено символов [0-9]+ за [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  p1=$(grep -oE 'фаза 1 готова за [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  p2=$(grep -oE 'фаза 2: стена [0-9.]+' "$out/log" | grep -oE '[0-9.]+$' | head -1)
  md=$(cd "$out/batch" 2>/dev/null && find . -type f ! -name "*.xm" | sort | xargs md5sum 2>/dev/null | tee "$ROOT/$w/$tag$rep.md5" | md5sum | cut -c1-12)
  grep -ohE 'файлов [0-9]+, строк [0-9]+, не по порядку [0-9]+, вне суток [0-9]+, плохих строк [0-9]+, ошибок [0-9]+' "$out/log" > "$ROOT/$w/$tag$rep.stat"
  bl=$(grep -h '^bars-cache' "$out/log" | head -1 | cut -c1-700)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$w" "$tag$rep" "${wall:-FAIL}" "${ld:-}" "${p1:-}" "${p2:-}" "${md:-none}" "$QUIET" "$BUSY" "$COMP" "$bl" | tee -a "$RES"
}

if [ "$MODE" = eq ]; then
  for w in $WINS; do
    rm -rf "$BARS"
    run m "$MB" 0 "$w"; run a "$NB" 0 "$w"; run c "$NB" 1 "$w"; run w "$NB" 1 "$w"
  done
  : > "$ROOT/eq.txt"
  for w in $WINS; do
    ok=1; for t in a c w; do cmp -s "$ROOT/$w/m.md5" "$ROOT/$w/$t.md5" || ok=0; cmp -s "$ROOT/$w/m.stat" "$ROOT/$w/$t.stat" || ok=0; done
    n=$(wc -l < "$ROOT/$w/m.md5")
    echo "$w files $n (+ load counters $(wc -l < "$ROOT/$w/m.stat") lines) equal m=a=c=w: $([ $ok = 1 ] && echo YES || echo NO)" | tee -a "$ROOT/eq.txt"
  done
else
  for w in $WINS; do
    # PAIRED: every timed run is preceded by an untimed run of the SAME variant, so each cell is measured in its own steady state (what an earlier run of another variant left in the
    # page cache and the memory made the master's load 1.7 s after itself and 3.7-5 s after another variant's run); the order of the three variants rotates by rep.
    ORD=("m c w" "c w m" "w m c")
    for r in $(seq 1 ${REPS:-3}); do
      for t in ${ORD[$(( (r-1) % 3 ))]}; do
        case $t in
          m) run m "$MB" 0 "$w" "-0"; run m "$MB" 0 "$w" "-$r" ;;
          c) rm -rf "$BARS"; run c "$NB" 1 "$w" "-0"; rm -rf "$BARS"; run c "$NB" 1 "$w" "-$r" ;;
          w) [ -d "$BARS" ] || run c "$NB" 1 "$w" "-0"; run w "$NB" 1 "$w" "-0"; run w "$NB" 1 "$w" "-$r" ;;
        esac
      done
    done
  done
  echo "chain done $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg); rustc/cargo processes: $(pgrep -c 'rustc|cargo')"; ps -eo pcpu,etime,args --sort=-pcpu | head -5 | cut -c1-140
fi
[ -d "$BARS" ] && { echo "cache size: $(du -sb "$BARS" | cut -f1) bytes, files $(find "$BARS" -name '*.bd' | wc -l)"; }

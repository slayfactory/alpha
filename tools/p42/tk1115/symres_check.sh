#!/bin/bash
# TK-1115 window profile, lever check for the list lane: does `batch-ext` need the minute bars of the WHOLE universe? Same window, same list, the engine once with the window's full symbol list and once with only the
# coins that have rows in the list (+ BTCUSDT, ETHUSDT); the md5 of every table file must be equal. One hold of the engine lock for the chain; outputs on /dev/shm.
#   symres_check.sh <engine bin> <root> <list file> <windows…>        (windows of the `y*` / `*` kind: their symbols come from P42_SYMS[w]; not fwd)
set -uo pipefail
MB=${1:?engine bin}; ROOT=${2:?root}; LIST=${3:?list file}; shift 3
WINS=${*:-y08 n1 wb}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BB="$HERE/../tk1108/batch_bench.sh"; mkdir -p "$ROOT"
. "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
PRIORITY=speed p42_lock_acquire || { echo "symres_check: engine lock not got"; exit 1; }
printf 'p42_lock_acquire() { return 0; }\np42_lock_release() { :; }\n' > "$ROOT/nolock.sh"; export ENGINE_LOCK_SH="$ROOT/nolock.sh"
echo "lock held $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg)"
VAR="$ROOT/variants.txt"; grep -vE '^\s*(#|$)' "$HERE/sets/u16.base.txt" | head -1 > "$VAR"
export SIGC="" THREADS=${THREADS:-8} EXT_LIST="$LIST"
for w in $WINS; do
  i=0
  for kind in full res full res; do   # full, res, full, res: two runs of each, the md5 and the walls are compared
    i=$((i + 1)); out="$ROOT/$w/$kind$i"; rm -rf "$out"; mkdir -p "$out"
    if [ "$kind" = res ]; then   # the coins with rows in the list (the first full run converted the list per window: <out>/list.csv, column 2 = the coin)
      { cut -d, -f2 "$ROOT/$w/full1/list.csv" | tail -n +2; echo BTCUSDT; echo ETHUSDT; } | sort -u | paste -sd, > "$ROOT/syms-$w.txt"
      printf '. /data/tk1107c/code/windows1107.sh\nP42_SYMS[%s]=%s\n' "$w" "$ROOT/syms-$w.txt" > "$ROOT/win-$w.sh"; export WINDOWS_SH="$ROOT/win-$w.sh"
    else unset WINDOWS_SH; fi
    line=$(bash "$BB" "$MB" "$VAR" "$w" batch-ext "$out" 2>&1 | grep -E "^BENCH|^FAIL")
    md=$(cd "$out/batch" && find . -type f ! -name "*.xm" | sort | xargs md5sum | md5sum | cut -c1-12)
    echo "$w $kind$i: symbols $(grep -o 'загружено символов [0-9]*' "$out/log" | grep -o '[0-9]*$'), md5 of the table files $md | $(echo "$line" | cut -c1-170)" | tee -a "$ROOT/results.txt"
  done
done
echo "chain done $(date -u +%T); load $(cut -d' ' -f1-3 /proc/loadavg)"

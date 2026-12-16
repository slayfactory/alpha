#!/bin/bash
# TK-1115 part LL: the signal stream of phase 1 as signal LISTS — one epoch-ms file per window, `<out>/lists/<w>.csv` (`id,sym,sig_ms,side,lp_e8`, every candidate, the entry-rejected rows too). It is the starting point of a new
# level definition («the old list, edited») and the input of the byte-equality proof of the list lane (`SIGLIST=<out>/lists` builds the same tables).
#   systemd-run --unit=tk1115-dump --collect -p MemoryMax=40G -p Nice=10 bash dump_lists.sh <bin> <base line file> <out dir> [windows…]
set -uo pipefail
BIN=${1:?binary}; LINE=${2:?base line file (first line = the config)}; OUT=${3:?out dir}; shift 3
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ENGINE_LOCK_SH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
mkdir -p "$OUT/lists"; grep -vE '^\s*(#|$)' "$LINE" | head -1 > "$OUT/variants.txt"
s0=$(date +%s.%N)
for w in $WINS; do
  [ -f "$OUT/lists/$w.csv" ] && { echo "$w list exists"; continue; }
  SIGC=${SIGC:-/data/tk1108b/sigcache} THREADS=${THREADS:-8} bash "$HERE/../tk1108/batch_bench.sh" "$BIN" "$OUT/variants.txt" "$w" dump "$OUT/$w" 2>&1 | grep -E "BENCH|FAIL" | cut -c1-260
  [ -f "$OUT/$w/list-epoch.csv" ] && cp "$OUT/$w/list-epoch.csv" "$OUT/lists/$w.csv" || echo "FAIL $w: no list"
done
echo "dump wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
wc -l "$OUT"/lists/*.csv | tail -20

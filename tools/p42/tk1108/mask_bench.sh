#!/bin/bash
# TK-1112 part B: ONE run over the entry configs of batch directories (`--entries` + the spec's axis `en = all`) against N separate runs (`--entry`, one per config) on the same directories:
# wall, CPU, idle share of the threads of each, and the equality of every box (tools/p42/tk1108/mask_equal.py on the dumps).
#   systemd-run --unit=tk1112-mask-bench --collect -p MemoryMax=40G -p Nice=10 bash mask_bench.sh <bin> <entries file> <spec file> <out dir> <graph> <batch dir>...
# env: THREADS (8), RUNG (10), ENGINE_LOCK_SH, SKIP_SEP=1 (the masked run only), SEP_ONLY=1
set -uo pipefail
BIN=${1:?binary}; ENT=${2:?entries file}; SPEC=${3:?spec file}; OUT=${4:?out dir}; GRAPH=${5:?graph json}; shift 5
[ $# -ge 1 ] || { echo "batch dirs?"; exit 2; }
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. ${ENGINE_LOCK_SH:-"$HERE/../tk1054/engine-lock.sh"}
TH=${THREADS:-8}; RUNG=${RUNG:-10}
mkdir -p "$OUT"
D=(); for d in "$@"; do D+=(--table "$d"); done
P42_MODE=exclusive PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
{ cat "$SPEC"; echo; echo "en = all"; } > "$OUT/spec-en.txt"
N=$(grep -cvE '^\s*(#|$)' "$ENT")
TIMEFORMAT='%R %U %S'
report() {  # <label> <wall> <user> <sys> <load>
  awk -v l="$1" -v w="$2" -v u="$3" -v s="$4" -v th=$TH -v ld="$5" -v n=$N 'BEGIN{ printf "BENCH %s N=%d wall %.2f s, cpu %.2f s user + %.2f s sys, idle share of %d threads %.0f %%, load before %s\n", l, n, w, u, s, th, 100*(1-(u+s)/(w*th)), ld }'
}
if [ -z "${SEP_ONLY:-}" ]; then
  read -r l1 _ < /proc/loadavg
  t=$( { time $BIN breakout xgrid "${D[@]}" --graph "$GRAPH" --entries "$ENT" --spec "$OUT/spec-en.txt" --out "$OUT/mask" --threads $TH --rung $RUNG --topk 100 --dump > "$OUT/mask.log" 2>&1; } 2>&1 )
  set -- $t; report "mask" "$1" "$2" "$3" "$l1"
  grep -E "^xgrid: .* variants in|tables hold|rc=" "$OUT/mask.log" | cut -c1-300 | head -4
fi
if [ -z "${SKIP_SEP:-}" ]; then
  tw=0; tu=0; ts=0; i=0
  while read -r line; do
    case "$line" in ''|'#'*) continue ;; esac
    id=${line%% *}; i=$((i+1))
    read -r l1 _ < /proc/loadavg
    t=$( { time $BIN breakout xgrid "${D[@]}" --graph "$GRAPH" --entry "$line" --spec "$SPEC" --out "$OUT/sep-$id" --threads $TH --rung $RUNG --topk 100 --dump > "$OUT/sep-$id.log" 2>&1; } 2>&1 )
    set -- $t; tw=$(awk -v a=$tw -v b=$1 'BEGIN{print a+b}'); tu=$(awk -v a=$tu -v b=$2 'BEGIN{print a+b}'); ts=$(awk -v a=$ts -v b=$3 'BEGIN{print a+b}')
    echo "sep $i $id wall $1 s"
  done < "$ENT"
  report "separate (sum of $i runs)" "$tw" "$tu" "$ts" "-"
fi
if [ -z "${SKIP_SEP:-}" ] && [ -z "${SEP_ONLY:-}" ]; then
  python3 "$HERE/mask_equal.py" "$OUT" "$ENT"
fi

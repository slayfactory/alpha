#!/bin/bash
# TK-1125 trend filter (kb/task/TK-1125/trend-filter/SPEC.md v4): glue only, every computation is a Rust command (`alpha-wickfit regime`, `alpha-wick walk`).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-trend --collect --wait -p MemoryMax=40G -p Nice=19 bash run_trend_filter.sh <stage>
#   stages: gate | walk | all | smoke      THREADS=8; the walls go to $R/logs/wall.txt
#   gate : per month, `alpha-wickfit regime` over the parts of the month (fills file per cell, gate-<cell>.csv, blocks-<cell>.f64, E8 / E9 files)
#   walk : per part, `alpha-wick walk` of every fills-*.tsv of the gate output over the base cache (cell `ctrl-live`, no --exit-msgs: В-342 is not counted here)
#   smoke: ONE part (PART, default A-r3-ph0), all 94 cells, gate + walk, the walls and the cell-walks per second only; the outputs are not read (nothing is registered yet)
set -u
R=${R:-/data/tk1125/trend-filter}; BF=${BF:-$R/bin/alpha-wickfit}; BW=${BW:-/data/tk1125/one-position/bin/alpha-wick}; TH=${THREADS:-8}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
MONTH_A=${MONTH_A:-2026-10-14:2026-11-13}; MONTH_B=${MONTH_B:-2026-09-14:2026-10-13}
PART=${PART:-A-r3-ph0}
CELLS_SRC=${CELLS_SRC:-/data/tk1125/one-position/cells2.tsv}
mkdir -p $R/logs
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
# the 16 parts: month, label, fills file, cache file
parts() {
  for t in r3 r2; do for ph in 0 250 500 750; do
    printf 'A\tA-%s-ph%s\t%s/in/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WA $t $ph $WA $t $ph
    printf 'B\tB-%s-ph%s\t%s/entries/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WB $t $ph $WB $t $ph
  done; done
}
# the parts the stage works on: all, or only $PART (smoke)
sel() { if [ "${ONLY:-}" = 1 ]; then parts | awk -F'\t' -v p=$PART '$2==p'; else parts; fi; }
cells() { awk -F'\t' '$1=="ctrl-live"' $CELLS_SRC > $R/cells.one; [ "$(wc -l < $R/cells.one)" = 1 ] || { echo "cells: no single ctrl-live row"; exit 1; }; }
gate() {
  for m in A B; do
    args=(); while IFS=$'\t' read -r mo label F C; do [ -s $F ] || { echo "missing $F"; exit 1; }; args+=(--part "$label=$F"); done < <(sel | awk -F'\t' -v m=$m '$1==m')
    [ ${#args[@]} -gt 0 ] || continue
    mon=$MONTH_A; [ $m = B ] && mon=$MONTH_B
    s=$(date +%s.%N); $BF regime "${args[@]}" --month $mon --out $R/regime-$m --threads $TH --e1 50 > $R/logs/regime-$m.json 2> $R/logs/regime-$m.err; rc=$?; wall gate-$m $rc $s
    [ $rc = 0 ] || exit 1
  done
}
walk() {
  cells
  while IFS=$'\t' read -r m label F C; do
    [ -s $C ] || { echo "missing $C"; exit 1; }
    fl=$(ls $R/regime-$m/$label/fills-*.tsv | paste -sd,); n=$(echo $fl | tr ',' '\n' | wc -l)
    s=$(date +%s.%N); $BW walk --fills $fl --cache $C --cells $R/cells.one --out $R/walk/$label --threads $TH > $R/logs/walk-$label.json 2> $R/logs/walk-$label.err; rc=$?
    wall walk-$label-cellwalks=$n $rc $s
    [ $rc = 0 ] || exit 1
  done < <(sel)
}
case "${1:-}" in
gate) gate ;;
walk) walk ;;
all) gate && walk ;;
smoke) ONLY=1; gate && walk ;;
*) echo "usage: $0 gate|walk|all|smoke"; exit 2 ;;
esac

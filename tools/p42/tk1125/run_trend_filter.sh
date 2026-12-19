#!/bin/bash
# TK-1125 trend filter (kb/task/TK-1125/trend-filter/SPEC.md v4): glue only, every computation is a Rust command (`alpha-wickfit regime`, `alpha-wick walk`).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-trend --collect --wait -p MemoryMax=40G -p Nice=19 bash run_trend_filter.sh <stage>
#   stages: gate | walk | null | labels | all | smoke | smoke-null      THREADS=8; the walls go to $R/logs/wall.txt
#   gate : per month, `alpha-wickfit regime` over the parts of the month (fills file per cell, gate-<cell>.csv, blocks-<cell>.f64, E8 / E9 files)
#   walk : per part, `alpha-wick walk` of every fills-*.tsv of the gate output over the base cache (cell `ctrl-live`, no --exit-msgs: В-342 is not counted here)
#   smoke: ONE part (PART, default A-r3-ph0), all 94 cells, gate + walk, the walls and the cell-walks per second only; the outputs are not read (nothing is registered yet)
#   null : per part `alpha-wick regimenull` (R1 + R2, SEEDS draws, default 500) over the stored rows of the base cell and the filtered walks; NPROC parts at a time (default 4) x NTH threads (default 2) = 8 threads at most
#   r3    : the comparators of § 6 for the picks of `labels/split.csv` (gate --r3 / --r3b, walk of the comparator fills); second = r3 + null + labels again
#   labels: `alpha-wick regimelabels` over the null directory (labels.csv, by-part.csv, chance.csv, split.csv, r3.csv, labels.md)
#   smoke-null: `regimenull` on ONE part (PART), the wall and part-draws per second only
set -u
R=${R:-/data/tk1125/trend-filter}; BF=${BF:-$R/bin/alpha-wickfit}; BW=${BW:-/data/tk1125/one-position/bin/alpha-wick}; TH=${THREADS:-8}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
MONTH_A=${MONTH_A:-2026-10-14:2026-11-13}; MONTH_B=${MONTH_B:-2026-09-14:2026-10-13}
PART=${PART:-A-r3-ph0}
CELLS_SRC=${CELLS_SRC:-/data/tk1125/one-position/cells2.tsv}
# spec v6 (SPEC-v8.md): GRID=v6 K42=/data/bars/k42 R=/data/tk1125/trend-filter-v6 — gate with the 87 cells of the v6 grid and the Kalman store (`alpha-wickfit kstore` first); v5 is the default and unchanged.
# The null / labels stages still read the 94-cell v5 grid in Rust (`wickwalk::regimelabels`, `regimer4`): a v6 run stops after gate + walk until they take the v6 grid.
GRID=${GRID:-v5}; K42=${K42:-/data/bars/k42}
GRIDARGS=(); [ "$GRID" = v6 ] && GRIDARGS=(--grid v6 --k42 $K42 --g42 $K42)  # v7: --g42 = the tick records of the gate instants (spec § 3a; `kstore --from-fills` writes <SYM>.g42 next to <SYM>.k42)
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
    s=$(date +%s.%N); $BF regime "${args[@]}" "${GRIDARGS[@]}" --month $mon --out $R/regime-$m --threads $TH --e1 50 > $R/logs/regime-$m.json 2> $R/logs/regime-$m.err; rc=$?; wall gate-$m $rc $s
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
SEEDS=${SEEDS:-500}; NPROC=${NPROC:-4}; NTH=${NTH:-2}; BN=${BN:-$R/bin/alpha-wick}
nullpart() {   # one part: month label fills cache (tab separated, as in `parts`)
  IFS=$'\t' read -r m label F C <<< "$1"
  mkdir -p $R/null-in; printf '%s\t%s\t%s\n' $label $F $C > $R/null-in/$label.tsv
  s=$(date +%s.%N); $BN regimenull --parts $R/null-in/$label.tsv --cells $R/cells.one --regime $R/regime-$m --walk $R/walk --out $R/null --pattern both --seeds $SEEDS --seed 7 --threads $NTH > $R/logs/null-$label.json 2> $R/logs/null-$label.err; rc=$?
  wall null-$label-seeds=$SEEDS $rc $s; return $rc
}
null() {
  cells; export -f nullpart wall; export R BN SEEDS NTH TH
  s=$(date +%s.%N); sel | xargs -P $NPROC -d '\n' -I{} bash -c 'nullpart "$1"' _ {}; rc=$?
  wall null-all-nproc=$NPROC $rc $s; [ $rc = 0 ] || exit 1
  # every part prints part_draws_per_s: the sum of draws over the whole wall
  cat $R/logs/null-*.json | grep -o '"part_draws":[0-9]*' | awk -F: '{d+=$2} END{print "PART-DRAWS total", d}' | tee -a $R/logs/wall.txt
}
labels() {
  parts | awk -F'\t' '{print $2"\tf\tc"}' > $R/parts-labels.tsv
  s=$(date +%s.%N); $BN regimelabels --parts $R/parts-labels.tsv --null $R/null --out $R/labels > $R/logs/labels.json 2> $R/logs/labels.err; rc=$?
  wall labels $rc $s; [ $rc = 0 ] || exit 1
}
# R3 / R3b (spec § 6): the picks are the month-B best cell of each concept (`split.csv` of the first labels run); the comparator fills are gated in a side directory, copied beside the cells' files, walked, then null + labels run again
picks() { if [ "$1" = y ]; then awk -F, 'NR>1 && $1 ~ /^C[1-4]$/ {print $2}' $R/labels/split.csv | paste -sd,; else awk -F, 'NR>1 {print $2}' $R/labels/split.csv | paste -sd,; fi; }
r3() {
  cells; PA=$(picks all); PY=$(picks y); echo "R3 picks: $PA | R3b picks: $PY" | tee -a $R/logs/wall.txt
  for m in A B; do
    args=(); while IFS=$'\t' read -r mo label F C; do args+=(--part "$label=$F"); done < <(sel | awk -F'\t' -v m=$m '$1==m')
    mon=$MONTH_A; [ $m = B ] && mon=$MONTH_B
    for mode in r3 r3b; do
      lst=$PA; [ $mode = r3b ] && lst=$PY; [ -n "$lst" ] || continue
      s=$(date +%s.%N); $BF regime "${args[@]}" --month $mon --out $R/regime-$m-$mode --threads $TH --$mode $lst > $R/logs/regime-$m-$mode.json 2> $R/logs/regime-$m-$mode.err; rc=$?; wall gate-$m-$mode $rc $s
      [ $rc = 0 ] || exit 1
      for d in $R/regime-$m-$mode/*/; do l=$(basename $d); cp $d/fills-*-$mode.tsv $d/gate-*-$mode.csv $R/regime-$m/$l/ || exit 1; done
    done
  done
  while IFS=$'\t' read -r m label F C; do
    fl=$(ls $R/regime-$m/$label/fills-*-r3.tsv $R/regime-$m/$label/fills-*-r3b.tsv 2>/dev/null | paste -sd,); n=$(echo $fl | tr ',' '\n' | wc -l)
    s=$(date +%s.%N); $BW walk --fills $fl --cache $C --cells $R/cells.one --out $R/walk/$label --threads $TH > $R/logs/walk-r3-$label.json 2> $R/logs/walk-r3-$label.err; rc=$?
    wall walk-r3-$label-cellwalks=$n $rc $s
    [ $rc = 0 ] || exit 1
  done < <(sel)
}
# E0 (spec § 9): the base walked with the gate off (the unfiltered fills file, the stored two-cell file of the one-position run) equals the stored walk: rows.f64, m.f64, cells.txt, per part
e0() {
  ok=0; tot=0; mkdir -p $R/e0; : > $R/logs/e0.txt
  while IFS=$'\t' read -r m label F C; do
    $BW walk --fills $F --cache $C --cells $CELLS_SRC --out $R/e0/$label --threads $TH > $R/logs/e0-$label.json 2> $R/logs/e0-$label.err
    same=1; for f in rows.f64 m.f64 cells.txt; do cmp -s $R/e0/$label/$f /data/tk1125/one-position/walk/$label/$f || same=0; done
    tot=$((tot+1)); ok=$((ok+same)); echo "E0 $label equal=$same" >> $R/logs/e0.txt
  done < <(parts)
  echo "E0 equal $ok of $tot parts" | tee -a $R/logs/e0.txt
}
case "${1:-}" in
gate) gate ;;
e0) CELLS_SRC=/data/tk1125/one-position/cells2.tsv; e0 ;;
r3) r3 ;;
second) r3 && null && labels ;;
walk) walk ;;
null) null ;;
labels) labels ;;
all) gate && walk && null && labels ;;
smoke) ONLY=1; gate && walk ;;
smoke-null) ONLY=1; null ;;
*) echo "usage: $0 gate|walk|null|labels|r3|second|e0|all|smoke|smoke-null"; exit 2 ;;
esac

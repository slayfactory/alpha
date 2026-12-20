#!/usr/bin/env bash
# TK-1125 retune run J: (1) the grid around run I's best book (`edge:36` of run I = E11 0, E1 120 s, K2 f 0.125, K3 2 sigma, E6 0.25, K4 1 800 s): E6 {0.1, 0.15, 0.2, 0.25} x E1 {90, 120} x K2 {0.06, 0.125} x K3 {2, 2.5} crossed (32 combinations, one of them the centre itself), plus run H's best (E6 0.5) as a row;
# (2) the reducer over ctrl + s1 + s1b + s2 + s2r3 + ring + this run's edge stage (the stage label `edge`; run H's `edge` book is NOT passed: the reducer refuses two books of one stage name, as in run H over run F's).
# Tune months only. Glue only: every number is `alpha-wickentry retune gen / run` and `alpha-wick retune-report`.
# On srv, the engine run is `R=$J bash run_stage.sh edge cells-j.tsv 0,250,500,750` under `flock /data/p42-engine.lock` (README «Run J»):
#   bash run_j.sh gen      -> $I/cells-j.tsv
#   systemd-run --unit=tk1125-retune-j-reduce --collect --wait -p MemoryMax=20G bash run_j.sh reduce
set -eu
R=${R:-/data/tk1125/retune}; I=${I:-/data/tk1125/retune-j}; PI=${PI:-/data/tk1125/retune-i}; E=${E:-/data/tk1125/retune-e}
BE=${BE:-$I/bin/alpha-wickentry}; BW=${BW:-$I/bin/alpha-wick}
CEN=${CEN:-$PI/cells-i.tsv:36}   # run I's best book, `edge:36`
GRID=${GRID:-'E6=0.1,0.15,0.2,0.25;E1=90,120;K2=0.06,0.125;K3=2,2.5'}
ONE=${ONE:-'E6=0.5'}   # E6 0.5 at the centre = run H's best book (run I row 0)
GROUP=${GROUP:-edge:j:36}
EDGE=${EDGE:-$I/edge}   # the edge-stage dir the reducer reads
OUT=${OUT:-$I}
case "${1:?gen|reduce}" in
gen)
  mkdir -p "$I"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --centre "$CEN" --levels "$GRID" --group "$GROUP" --first-id 0 --out "$I/cells-grid.tsv"
  n=$(( $(grep -vc '^#' "$I/cells-grid.tsv") - 1 ))      # rows of the grid file: the centre re-run (id 0) + the crossed cells (ids 1 .. n-1); the combination equal to the centre is not repeated
  "$BE" retune gen --axes axes.tsv --kind edge --centre "$CEN" --levels "$ONE" --group "$GROUP" --first-id "$((n-1))" --out "$I/cells-one.tsv"
  # merged: the grid file whole (row 0 = the centre re-run = run I's edge:36) + the one-axis cell (E6 0.5 = run H's best; the edge file's own re-run row, id n-1, is the same centre and is dropped: its cell carries the id n)
  { cat "$I/cells-grid.tsv"; tail -n +3 "$I/cells-one.tsv"; } > "$I/cells-j.tsv"
  echo "rows $(( $(grep -vc '^#' "$I/cells-j.tsv") - 1 )), distinct canon $(tail -n +2 "$I/cells-j.tsv" | cut -f4 | sort -u | wc -l)"
  sha256sum "$I/cells-j.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
  ;;
reduce)
  O=$OUT; mkdir -p "$O"; cd "$R"
  { cat "$E/coin3-all4.tsv"; tail -n +2 "$EDGE/coin3.tsv" | awk -F'\t' 'BEGIN{OFS="\t"} {$1="edge:"$1; print}'; } > "$O/coin3-all5.tsv"
  for spec in registered:100 label:0; do
    n=${spec%%:*}; bar=${spec##*:}
    mkdir -p "$O/$n"
    s=$(date +%s.%N)
    "$BW" retune-report \
      --cells ctrl/cells.tsv,s1/cells.tsv,s1b/cells.tsv,s2/cells.tsv,s2r3/cells.tsv,ring/cells.tsv,"$EDGE/cells.tsv" \
      --book ctrl/book.tsv,s1/book.tsv,s1b/book.tsv,s2/book.tsv,s2r3/book.tsv,ring/book.tsv,"$EDGE/book.tsv" \
      --live ctrl:0,ctrl:1 --coin3 "$O/coin3-all5.tsv" \
      --min-pos-per30 "$bar" --top-plateau 5 --finalist-stage edge --out "$O/$n" > "$O/$n/stdout.txt" 2> "$O/$n/stderr.txt"
    echo "WALL run-j reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
esac

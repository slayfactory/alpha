#!/usr/bin/env bash
# TK-1125 retune run I: (1) the edge grid around the run-H best book (`edge:2` of run H = E11 0, E1 120 s, K2 f 0.125, K3 2 sigma): E1 x K2 x K3 crossed (E11 stays 0), E6 and K4 one level each side;
# (2) the reducer over ctrl + s1 + s1b + s2 + s2r3 + ring + this run's edge stage (the stage label `edge`; run H's `edge` book is NOT passed: the reducer refuses two books of one stage name, as in run H over run F's).
# Tune months only. Glue only: every number is `alpha-wickentry retune gen / run` and `alpha-wick retune-report`.
# On srv, the engine run is `run_stage.sh edge cells-i.tsv 0,250,500,750` under `flock /data/p42-engine.lock` (README «Run I»):
#   bash run_i.sh gen      -> $I/cells-i.tsv
#   systemd-run --unit=tk1125-retune-i-reduce --collect --wait -p MemoryMax=20G -E I=... bash run_i.sh reduce
set -eu
R=${R:-/data/tk1125/retune}; I=${I:-/data/tk1125/retune-i}; E=${E:-/data/tk1125/retune-e}; H=${H:-/data/tk1125/retune-h}
BE=${BE:-$I/bin/alpha-wickentry}; BW=${BW:-$I/bin/alpha-wick}
CEN=${CEN:-$H/edge/cells.tsv:2}
GRID=${GRID:-'E1=45,60,90,120;K2=0.03,0.06,0.125;K3=1.5,2,2.5'}
ONE=${ONE:-'E6=0.25,0.75;K4=1200,3600'}
GROUP=${GROUP:-edge:i:2}
EDGE=${EDGE:-$I/edge}   # the edge-stage dir the reducer reads (the N = 20 twins: EDGE=$I/edgeb OUT=$I/n20)
OUT=${OUT:-$I}
case "${1:?gen|reduce}" in
gen)
  mkdir -p "$I"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --centre "$CEN" --levels "$GRID" --group "$GROUP" --first-id 0 --out "$I/cells-grid.tsv"
  n=$(( $(grep -vc '^#' "$I/cells-grid.tsv") - 1 ))      # rows of the grid file: the centre re-run (id 0) + the crossed cells (ids 1 .. n-1); the combination equal to the centre is not repeated
  "$BE" retune gen --axes axes.tsv --kind edge --centre "$CEN" --levels "$ONE" --group "$GROUP" --first-id "$((n-1))" --out "$I/cells-one.tsv"
  # merged: the grid file whole + the one-axis cells (the edge file's own re-run row, id n-1, is the same centre and is dropped: its cells carry the ids n .. n+3, so the ids run 0 .. last without a gap)
  { cat "$I/cells-grid.tsv"; tail -n +3 "$I/cells-one.tsv"; } > "$I/cells-i.tsv"
  echo "rows $(( $(grep -vc '^#' "$I/cells-i.tsv") - 1 )), distinct canon $(tail -n +2 "$I/cells-i.tsv" | cut -f4 | sort -u | wc -l)"
  sha256sum "$I/cells-i.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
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
    echo "WALL run-i reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
esac

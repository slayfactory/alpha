#!/usr/bin/env bash
# TK-1125 retune run K: the limit ladder around run J's best book (`edge:0` of run J = run I's `edge:36`): rung scale E6 `ls` {0.15, 0.2, 0.225, 0.25, 0.275, 0.3, 0.35}, inner start E8 `lk` {0, 1, 2, 3}, rung count E7 `ln` {6, 8, 10, 12} (clipped to 12 - lk by the engine),
# spacing `lr` {the stored list, geometric 1.25 / 1.4 / 1.6 / 2}, same-side cap E14 {none, 6} (the full product is above 2 000 cells), impulse-extreme stop `ihs` {off, 0.1 %, 0.2 %}; plus the one-axis cross at the centre (cap 10 and the other levels) and the centre with each stop.
# Tune months only. Glue only: every number is `alpha-wickentry retune gen / run` and `alpha-wick retune-report`.
# On srv, the engine run is `R=$K bash run_stage.sh edge cells-k.tsv 0,250,500,750` under `flock /data/p42-engine.lock` (README «Run K»):
#   bash run_k.sh gen      -> $K/cells-k.tsv
#   systemd-run --unit=tk1125-retune-k-reduce --collect --wait -p MemoryMax=20G bash run_k.sh reduce
set -eu
R=${R:-/data/tk1125/retune}; K=${K:-/data/tk1125/retune-k}; PJ=${PJ:-/data/tk1125/retune-j}; E=${E:-/data/tk1125/retune-e}
BE=${BE:-$K/bin/alpha-wickentry}; BW=${BW:-$K/bin/alpha-wick}
CEN=${CEN:-$PJ/cells-j.tsv:0}   # run J's best book, `edge:0`
GRID=${GRID:-'E6=0.15,0.2,0.225,0.25,0.275,0.3,0.35;E8=0,1,2,3;E7=6,8,10,12;E14=0,6'}
CROSS=${CROSS:-'E6=0.15,0.2,0.225,0.275,0.3,0.35;E8=0,1,3;E7=6,8;E14=4'}
GROUP=${GROUP:-edge:k:0}
EDGE=${EDGE:-$K/edge}   # the edge-stage dir the reducer reads
OUT=${OUT:-$K}
HERE=$(cd "$(dirname "$0")" && pwd)
case "${1:?gen|reduce}" in
gen)
  mkdir -p "$K"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --centre "$CEN" --levels "$GRID" --group "$GROUP" --first-id 0 --out "$K/cells-lad.tsv"
  "$BE" retune gen --axes axes.tsv --kind edge --centre "$CEN" --levels "$CROSS" --group "$GROUP" --first-id 0 --out "$K/cells-cross.tsv"
  python3 "$HERE/cells_k.py" "$K/cells-lad.tsv" "$K/cells-cross.tsv" "$K/cells-k.tsv" "$K/cells-k-counts.json"
  sha256sum "$K/cells-k.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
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
    echo "WALL run-k reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
esac

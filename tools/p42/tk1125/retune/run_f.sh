#!/usr/bin/env bash
# TK-1125 retune run F: (1) generate the edge cells around the three carried centres, (2) the reducer over ctrl + s1 + s1b + s2 + s2r3 + ring + edge (tune months only),
# read twice: registered = bar (b) 100 (rejects), label = bar (b) 0 (never rejects). Glue only: every number is `alpha-wickentry retune gen` / `alpha-wick retune-report`.
# On srv, as its own units (the engine run itself is `run_stage.sh edge ...` under `flock /data/p42-engine.lock`, see the README «Run F»):
#   bash run_f.sh gen      -> $F/cells-edge.tsv (+ the three per-centre files in $F/edge-gen/)
#   systemd-run --unit=tk1125-retune-f-reduce --collect --wait -p MemoryMax=20G bash run_f.sh reduce
set -eu
R=${R:-/data/tk1125/retune}; F=${F:-/data/tk1125/retune-f}; E=${E:-/data/tk1125/retune-e}
BE=${BE:-$F/bin/alpha-wickentry}; BW=${BW:-$F/bin/alpha-wick}
LEVELS=${LEVELS:-'E1=150,180,240;E11=0;E12=4320,5760;K2=0.25;K3=2;K4=5400,7200;K5=0.00005,0.0008;E6=0.25'}
PAIR=${PAIR:-E1,E11}
CENTRES=${CENTRES:-"3916 3917 3941"}
case "${1:?gen|reduce}" in
gen)
  mkdir -p "$F/edge-gen"; cd "$R"; k=0; first=1
  for c in $CENTRES; do
    "$BE" retune gen --axes axes.tsv --kind edge --centre "s2/cells.tsv:$c" --levels "$LEVELS" --pair "$PAIR" --first-id $((k * 30)) --out "$F/edge-gen/edge-$c.tsv"
    if [ $first = 1 ]; then cat "$F/edge-gen/edge-$c.tsv" > "$F/cells-edge.tsv"; first=0; else tail -n +2 "$F/edge-gen/edge-$c.tsv" >> "$F/cells-edge.tsv"; fi
    k=$((k + 1))
  done
  wc -l "$F/cells-edge.tsv"; sha256sum "$F/cells-edge.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
  ;;
reduce)
  O=$F; mkdir -p "$O"; cd "$R"
  # the coin3 file of run E (ctrl .. ring, ids qualified) + the edge stage's coin3 with ids qualified `edge:`
  { cat "$E/coin3-all4.tsv"; tail -n +2 "$F/edge/coin3.tsv" | awk -F'\t' 'BEGIN{OFS="\t"} {$1="edge:"$1; print}'; } > "$O/coin3-all5.tsv"
  for spec in registered:100 label:0; do
    n=${spec%%:*}; bar=${spec##*:}
    mkdir -p "$O/$n"
    s=$(date +%s.%N)
    "$BW" retune-report \
      --cells ctrl/cells.tsv,s1/cells.tsv,s1b/cells.tsv,s2/cells.tsv,s2r3/cells.tsv,ring/cells.tsv,"$F/edge/cells.tsv" \
      --book ctrl/book.tsv,s1/book.tsv,s1b/book.tsv,s2/book.tsv,s2r3/book.tsv,ring/book.tsv,"$F/edge/book.tsv" \
      --live ctrl:0,ctrl:1 --coin3 "$O/coin3-all5.tsv" \
      --min-pos-per30 "$bar" --top-plateau 5 --finalist-stage edge --out "$O/$n" > "$O/$n/stdout.txt" 2> "$O/$n/stderr.txt"
    echo "WALL run-f reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
esac

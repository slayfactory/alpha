#!/usr/bin/env bash
# TK-1125 retune run H: (1) generate the joint grid around the run-F best centre `s2:3916` (every combination of E11, E12, E1, K2, K3; E12 only where E11 >= 1),
# (2) the reducer over ctrl + s1 + s1b + s2 + s2r3 + ring + the joint cells (stage label `edge`, group `edge:s2:3916`: the reducer binary of run F, md5 821b8fe9..., is unchanged),
# tune months only, read twice: registered = bar (b) 100, label = bar (b) 0. Glue only: every number is `alpha-wickentry retune gen` / `alpha-wick retune-report`.
# On srv, as its own units (the engine run is `run_stage.sh edge ...` under `flock /data/p42-engine.lock`, see the README «Run H»):
#   bash run_h.sh gen      -> $H/cells-joint.tsv
#   systemd-run --unit=tk1125-retune-h-reduce --collect --wait -p MemoryMax=20G bash run_h.sh reduce
set -eu
R=${R:-/data/tk1125/retune}; H=${H:-/data/tk1125/retune-h}; E=${E:-/data/tk1125/retune-e}; F=${F:-/data/tk1125/retune-f}
BE=${BE:-$H/bin/alpha-wickentry}; BW=${BW:-$F/bin/alpha-wick}
LEVELS=${LEVELS:-'E11=0,1;E12=2880,4320,5760;E1=120,180,240,300,360;K2=0.125,0.25,0.5,1;K3=1.5,2,2.5'}
COLLAPSE=${COLLAPSE:-E12@E11=0}
CENTRE=${CENTRE:-3916}
case "${1:?gen|reduce}" in
gen)
  mkdir -p "$H"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --centre "s2/cells.tsv:$CENTRE" --levels "$LEVELS" --collapse "$COLLAPSE" --group "edge:s2:$CENTRE" --first-id 0 --out "$H/cells-joint.tsv"
  wc -l "$H/cells-joint.tsv"; sha256sum "$H/cells-joint.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
  ;;
reduce)
  O=$H; mkdir -p "$O"; cd "$R"
  # the coin3 file of run E (ctrl .. ring, ids qualified) + the joint stage's coin3 with ids qualified `edge:`
  { cat "$E/coin3-all4.tsv"; tail -n +2 "$H/edge/coin3.tsv" | awk -F'\t' 'BEGIN{OFS="\t"} {$1="edge:"$1; print}'; } > "$O/coin3-all5.tsv"
  for spec in registered:100 label:0; do
    n=${spec%%:*}; bar=${spec##*:}
    mkdir -p "$O/$n"
    s=$(date +%s.%N)
    "$BW" retune-report \
      --cells ctrl/cells.tsv,s1/cells.tsv,s1b/cells.tsv,s2/cells.tsv,s2r3/cells.tsv,ring/cells.tsv,"$H/edge/cells.tsv" \
      --book ctrl/book.tsv,s1/book.tsv,s1b/book.tsv,s2/book.tsv,s2r3/book.tsv,ring/book.tsv,"$H/edge/book.tsv" \
      --live ctrl:0,ctrl:1 --coin3 "$O/coin3-all5.tsv" \
      --min-pos-per30 "$bar" --top-plateau 5 --finalist-stage edge --out "$O/$n" > "$O/$n/stdout.txt" 2> "$O/$n/stderr.txt"
    echo "WALL run-h reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
esac

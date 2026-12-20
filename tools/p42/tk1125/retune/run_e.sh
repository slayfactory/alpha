#!/usr/bin/env bash
# TK-1125 retune run E: the reducer over ctrl + s1 + s1b + s2 + s2r3 + ring (tune months only), read twice:
#   registered = bar (b) 100 (rejects), label = bar (b) 0 (never rejects). Glue only: every number is `alpha-wick retune-report`.
# On srv, as its own unit:  systemd-run --unit=tk1125-retune-e-reduce --collect --wait -p MemoryMax=20G bash run_e.sh
set -eu
R=${R:-/data/tk1125/retune}; O=${O:-/data/tk1125/retune-e}; B=${B:-/data/tk1125/retune-reread/bin/alpha-wick}
mkdir -p "$O"; cd "$R"
# the coin3 file of the ring stage, ids qualified `ring:` (the same rule as coin3-all3.tsv)
{ cat coin3-all3.tsv; tail -n +2 ring/coin3.tsv | awk -F'\t' 'BEGIN{OFS="\t"} {$1="ring:"$1; print}'; } > "$O/coin3-all4.tsv"
for spec in registered:100 label:0; do
  n=${spec%%:*}; bar=${spec##*:}
  mkdir -p "$O/$n"
  s=$(date +%s.%N)
  "$B" retune-report \
    --cells ctrl/cells.tsv,s1/cells.tsv,s1b/cells.tsv,s2/cells.tsv,s2r3/cells.tsv,ring/cells.tsv \
    --book ctrl/book.tsv,s1/book.tsv,s1b/book.tsv,s2/book.tsv,s2r3/book.tsv,ring/book.tsv \
    --live ctrl:0,ctrl:1 --coin3 "$O/coin3-all4.tsv" \
    --min-pos-per30 "$bar" --top-plateau 5 --out "$O/$n" > "$O/$n/stdout.txt" 2> "$O/$n/stderr.txt"
  echo "WALL run-e reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
done

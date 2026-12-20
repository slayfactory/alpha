#!/usr/bin/env bash
# TK-1125 retune re-read without bar (b): the reducer of run D (stored books of ctrl + s1 + s1b + s2 + s2r3, tune months only) read four times,
# bar (b) = 100 (registered) / 0 (not rejecting) / 50 / 25 positions per 30 days; no engine run. Glue only: every number is `alpha-wick retune-report`.
# On srv, as its own unit:  systemd-run --unit=tk1125-reread --collect --wait -p MemoryMax=20G bash reread.sh
# then the tables:           python3 reread.py /data/tk1125/retune /data/tk1125/retune-reread/tables registered=... b0=... b50=... b25=...
set -eu
R=${R:-/data/tk1125/retune}; O=${O:-/data/tk1125/retune-reread}; B=${B:-$O/bin/alpha-wick}
cd "$R"
for spec in registered:100 b0:0 b50:50 b25:25; do
  n=${spec%%:*}; bar=${spec##*:}
  mkdir -p "$O/$n"
  s=$(date +%s.%N)
  "$B" retune-report \
    --cells ctrl/cells.tsv,s1/cells.tsv,s1b/cells.tsv,s2/cells.tsv,s2r3/cells.tsv \
    --book ctrl/book.tsv,s1/book.tsv,s1b/book.tsv,s2/book.tsv,s2r3/book.tsv \
    --live ctrl:0,ctrl:1 --coin3 coin3-all3.tsv \
    --min-pos-per30 "$bar" --top-plateau 5 --out "$O/$n" > "$O/$n/stdout.txt" 2> "$O/$n/stderr.txt"
  echo "WALL reread $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
done

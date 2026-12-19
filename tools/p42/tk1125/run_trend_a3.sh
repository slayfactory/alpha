#!/bin/bash
# TK-1125 trend filter, amendment A3 (Chronicle PS-1427): the one-part-per-month reading and the episodes of the two C4 cells. Glue only: every computation is a Rust command.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-trend-a3 --collect --wait -p MemoryMax=40G -p Nice=19 bash run_trend_a3.sh all
#   stages (each writes its wall to $A3/wall.txt): pair (alpha-wick regimer4pair over the stored R1 / R4 draws) | episodes (regimecheck --check episodes, both months at once) | all
set -u
R=${R:-/data/tk1125/trend-filter}; BW=${BW:-$R/bin/alpha-wick-a3}; C=$R/checks; A3=$R/a3; mkdir -p $A3
PICKS=${PICKS:-c4-w240-y90-e50,c4-w240-y80-e50}
wall() { echo "WALL $1 rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $A3/wall.txt; }
pair() { s=$(date +%s.%N); $BW regimer4pair --parts $C/in/parts-labels.tsv --null $R/null --out $A3/pair > $A3/pair.json 2> $A3/pair.err; rc=$?; wall pair $rc $s; return $rc; }
episodes() {
  s=$(date +%s.%N); pids=(); mkdir -p $A3/episodes
  for m in A B; do
    $BW regimecheck --check episodes --parts $C/in/parts-$m.tsv --cells $R/cells.one --regime $R/regime-$m --picks $PICKS --out $A3/episodes > $A3/episodes-$m.json 2> $A3/episodes-$m.err & pids+=($!)
  done
  rc=0; for p in "${pids[@]}"; do wait $p || rc=1; done; wall episodes $rc $s; return $rc
}
case "${1:-}" in
pair) pair ;; episodes) episodes ;;
all) T0=$(date +%s.%N); pair & p1=$!; episodes & p2=$!; wait $p1; wait $p2; wall all 0 $T0 ;;
*) echo "stage: pair | episodes | all"; exit 2 ;;
esac

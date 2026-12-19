#!/bin/bash
# TK-1125 one position: `ctrl-live` against its `onepos` twin (the owner's «Центр, как сейчас»: ONE exit order for the whole position at the live centre) over the 16 stored parts
# (2 months x 2 bases x 4 phases; month B was held out of per-coin money until the per-coin pre-registration PS-1423 / L-1021 was in the Chronicle, the coordinator, 19.12.2026). Glue only: every computation is a Rust command (`alpha-wick walk --exit-msgs`, `alpha-wick onecmp`).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-onepos --collect --wait -p MemoryMax=40G -p Nice=19 bash run_onepos.sh all
#   stages: cells | walk | cmp | msgs | all; THREADS=8; the walls go to $R/logs/wall.txt
set -u
R=${R:-/data/tk1125/one-position}; BIN=${BIN:-$R/bin/alpha-wick}; TH=${THREADS:-8}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
CELLS_SRC=${CELLS_SRC:-$WA/g56/cells-g56.tsv}
mkdir -p $R/logs $R/walk
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
# the 16 parts: label, fills file, cache file
parts() {
  for t in r3 r2; do for ph in 0 250 500 750; do
    printf 'A-%s-ph%s\t%s/in/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WA $t $ph $WA $t $ph
    printf 'B-%s-ph%s\t%s/entries/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WB $t $ph $WB $t $ph
  done; done
}
case "${1:-}" in
cells)                                                                               # `ctrl-live` row + the same row as `ctrl-live-onepos` with the trailing field `onepos`
  awk -F'\t' '$1=="ctrl-live"' $CELLS_SRC > $R/cells.one
  [ "$(wc -l < $R/cells.one)" = 1 ] || { echo "cells: no single ctrl-live row"; exit 1; }
  { echo "# TK-1125 one position: ctrl-live and its onepos twin"; cat $R/cells.one; sed 's/^ctrl-live\t/ctrl-live-onepos\t/; s/$/\tonepos/' $R/cells.one; } > $R/cells2.tsv
  md5sum $R/cells2.tsv | tee -a $R/logs/wall.txt ;;
walk)                                                                                # per part: both cells, `--exit-msgs`
  while IFS=$'\t' read -r label F C; do
    [ -s $F ] && [ -s $C ] || { echo "missing $F or $C"; exit 1; }
    s=$(date +%s.%N); $BIN walk --fills $F --cache $C --cells $R/cells2.tsv --out $R/walk/$label --threads $TH --exit-msgs > $R/logs/walk-$label.json 2> $R/logs/walk-$label.err; rc=$?; wall walk-$label $rc $s
    [ $rc = 0 ] || exit 1
  done < <(parts) ;;
cmp)                                                                                 # the two cells side by side, per fill and per coin
  args=(); while IFS=$'\t' read -r label F C; do args+=(--part "$label=$F:$R/walk/$label"); done < <(parts)
  s=$(date +%s.%N); $BIN onecmp "${args[@]}" --out $R/cmp > $R/logs/onecmp.json 2> $R/logs/onecmp.err; rc=$?; wall onecmp $rc $s
  cat $R/cmp/compare.md ;;
msgs)                                                                                # the exit order messages per part and cell (venue units of latency-msgs-prereg.md § 6: V = place + amend), then the sums per month
  { echo "| part | cell | places | amends | V total | peak V10 | peak V60 | 10-s buckets over 300 | minutes over 1200 | largest 10 s | largest minute |"; echo "|---|---|---|---|---|---|---|---|---|---|---|"
    while IFS=$'\t' read -r label F C; do tail -n +2 $R/walk/$label/msgs.csv | awk -F, -v p=$label '{print "| "p" | "$1" | "$2" | "$3" | "$4" | "$5" | "$6" | "$7" | "$9" | "$11" | "$12" |"}'; done < <(parts)
    echo; echo "| month | cell | parts | places | amends | V total | max peak V10 | max peak V60 | buckets over 300 | minutes over 1200 | max 10 s | max minute |"; echo "|---|---|---|---|---|---|---|---|---|---|---|---|"
    for c in ctrl-live ctrl-live-onepos; do for m in A B; do
      awk -F, -v c=$c -v m=$m 'FNR>1 && $1==c {n++; pl+=$2; am+=$3; v+=$4; if($5>p10)p10=$5; if($6>p60)p60=$6; b+=$7; mi+=$9; if($11>l10)l10=$11; if($12>l60)l60=$12} END{printf "| %s | %s | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d |\n",m,c,n,pl,am,v,p10,p60,b,mi,l10,l60}' $R/walk/$m-*/msgs.csv
    done; done; } > $R/msgs-table.md
  cat $R/msgs-table.md ;;
all) for st in cells walk cmp msgs; do bash $0 $st || { echo "STOP at $st"; exit 1; }; done ;;
*) echo "usage: $0 cells|walk|cmp|msgs|all"; exit 2 ;;
esac

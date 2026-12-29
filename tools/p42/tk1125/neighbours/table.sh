#!/bin/bash
# Glue: TK-1125 H-638 / H-636, the reader's `cell-rows.tsv` / `cell-months.tsv` laid out as the page's markdown tables. It only
# moves the stored figures into cells.   usage: table.sh rows <label> <cell-rows.tsv> ... | table.sh months <label> <cell-months.tsv> ...
#   (pairs of label and file; a label's two rows are with and without the brake)
set -euo pipefail
export LC_ALL=C
kind=$1; shift
case $kind in
  rows)
    echo "| row | all: fall % / RR / \$ / trades / won % / worst \$ | long | short |"
    echo "|---|---|---|---|" ;;
  months)
    echo "| row | month | all: fall % / RR / \$ / trades / won % / worst \$ | long | short |"
    echo "|---|---|---|---|---|" ;;
  *) echo "rows | months"; exit 2 ;;
esac
while [ $# -ge 2 ]; do
  label=$1; file=$2; shift 2
  awk -F'\t' -v label="$label" -v kind=$kind 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next}
    { row=$h["row"]; side=$h["side"]; m=(kind=="months"?$h["month"]:""); k=row SUBSEP m
      if (!(k in seen)) { seen[k]=1; order[++n]=k }
      v[k, side]=sprintf("%.1f / %.2f / %.0f / %.0f / %.1f / %.1f", $h["fall_pct"], $h["rr"], $h["usd"], $h["trades"], $h["won"], $h["worst"]) }
    END { for (i=1;i<=n;i++) { k=order[i]; split(k, p, SUBSEP)
      printf "| %s, %s |%s %s | %s | %s |\n", label, p[1], (kind=="months"?" " p[2] " |":""), v[k,"all"], v[k,"long"], v[k,"short"] } }' "$file"
done

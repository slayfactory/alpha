#!/bin/bash
# Glue, on srv: TK-1125 H-617, a book store warmed at the sign moments of February - July (days before 15.09 have no snapshot).
# usage: warm.sh <early-pieces.tsv of a feb run> <store> ; the moments = each part piece's time (fill + its offset)
set -euo pipefail
P=$1; S=$2; L=$S.moments.tsv
awk -F'\t' 'BEGIN{print "coin\tms"} $1=="L"{c[$2]=$4; t[$2]=$6} $1=="P" && $4==1 {split($5,a,":"); m=sprintf("%s\t%.0f", c[$2], t[$2]+a[1]); if (!(m in seen)) {seen[m]=1; print m}}' "$P" > "$L"
wc -l < "$L"
/data/tk1125/newdays/alpha-wickentry book warm --list "$L" --store "$S" --threads 3 | tail -5
du -sh "$S"

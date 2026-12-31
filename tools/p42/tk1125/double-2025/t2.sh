#!/bin/bash
# Glue: amendment T2 of PS-1576, counted over the engine's two lot tables of one pass, no $: by table, month, cell and grid the
# lots, those with `how` 3, those held over 600 s, the longest hold; then every `how` 3 lot by coin and time (none = no line).
# usage: t2.sh <pass dir with p0 p500 p250 p750>
export LC_ALL=C
set -euo pipefail
printf 'table\tmonth\tcell\tgrid\tlots\thow_3\tover_600_s\tlongest_s\n'
for t in fills fills-parts; do
  for g in 0 500 250 750; do
    awk -F'\t' -v T="$t" -v G="$g" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i
          if(!("job" in h) || !("cell" in h) || !("how" in h) || !("t_in_ms" in h) || !("t_out_ms" in h)) exit 1; next}
        { k=$h["job"] "\t" $h["cell"]; s=($h["t_out_ms"]-$h["t_in_ms"])/1000; n[k]++; if($h["how"]==3) a[k]++; if(s>600) b[k]++; if(s>m[k]) m[k]=s }
        END{for(k in n) printf "%s\t%s\t%s\t%d\t%d\t%d\t%.1f\n", T, k, G, n[k], a[k], b[k], m[k]}' "$1/p$g/$t.tsv" | sort
  done
done
echo "== how 3 lots: table, grid, cell, coin, fill ms, end ms"
for t in fills fills-parts; do
  for g in 0 500 250 750; do
    awk -F'\t' -v T="$t" -v G="$g" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next}
        $h["how"]==3{print T "\t" G "\t" $h["cell"] "\t" $h["coin"] "\t" $h["t_in_ms"] "\t" $h["t_out_ms"]}' "$1/p$g/$t.tsv"
  done
done

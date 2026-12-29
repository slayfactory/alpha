#!/bin/bash
# Glue: TK-1125, the page's feeds of the four books from three pass directories at one road. Computes nothing:
# `alpha-look assembly --site` does. usage: count.sh <road ms> <out dir> <fj dir> <augsep dir> <oct dir> <quotes fj> <augsep> <oct> [grid0]
# `grid0`: the pass directories are read with their grids 250, 500, 750 as header-only tables (the page shows grid 0).
set -euo pipefail
export LC_ALL=C
K=$1; O=$2; FJ=$3; AS=$4; OC=$5; Q1=$6; Q2=$7; Q3=$8; G=${9:-}
W=${W:-/tmp/tk1125-6ms}; LOOK=$W/tgt/release/alpha-look; N=/data/tk1125/newdays
mkdir -p $O
if [ "$G" = grid0 ]; then
  # a view of a pass directory: everything linked, the three other grids emptied
  view() { local from=$1 to=$2 x p f; rm -rf $to; mkdir -p $to/sn; for x in $from/*; do case ${x##*/} in sn|walk.tsv) ;; *) ln -s $x $to/${x##*/} ;; esac; done
    awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("phase" in h)) exit 1; print; next} $h["phase"]==0' $from/walk.tsv > $to/walk.tsv
    ln -s $from/sn/p0 $to/sn/p0
    for p in 250 500 750; do mkdir -p $to/sn/p$p; for f in $from/sn/p0/*.tsv; do case ${f##*/} in cells.tsv) cp $f $to/sn/p$p/ ;; *) head -1 $f > $to/sn/p$p/${f##*/} ;; esac; done; done; }
  view $FJ $O/view/fj; view $AS $O/view/augsep; view $OC $O/view/oct
  FJ=$O/view/fj; AS=$O/view/augsep; OC=$O/view/oct
fi
s=$(date +%s)
$LOOK assembly \
  --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $FJ 0 0 0 \
  --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range /data/tk1125/week1225 2026-10-01 2026-12-25 $OC 0 0 0 \
  --site-flight $K --threads 4 --out $O --site 4 3 2 1 --quotes $Q1 $Q2 $Q3 > $O/count.log 2>&1 || { tail -8 $O/count.log; exit 1; }
echo "count $(( $(date +%s) - s )) s"

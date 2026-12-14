#!/bin/bash
# merged root of the TK-1055 chain: <run>/all/<window>/<cell> -> the job dirs A / B / C (symlinks); the reader's root.   bash merge55.sh /data/tk1055/run/chain
R=$1; M=$R/all; mkdir -p $M
for j in A B C; do
  for w in $R/$j/run/*/; do
    [ -d "$w" ] || continue
    wn=$(basename $w); case $wn in *.failed*) continue;; esac; mkdir -p $M/$wn
    for c in $w*/; do cn=$(basename $c); [ -d "$c" ] && [ ! -e $M/$wn/$cn ] && ln -s ${c%/} $M/$wn/$cn; done
  done
done
ls $M | wc -l; ls $M/y08 | wc -l

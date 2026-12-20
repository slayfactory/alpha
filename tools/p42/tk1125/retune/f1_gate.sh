#!/usr/bin/env bash
# TK-1125 retune F1: the entry engine's built-in exit (the fast path) against the one-position walker on the 40 cells of
# kb/task/TK-1125/retune/f1-cells.tsv, months A and B. Glue only: the computing code is `alpha-wickentry` and `alpha-wick` (Rust).
#   f1_gate.sh entriesA|entriesB   the engine, every cell, phases 0 and 500, one process
#   f1_gate.sh walk                per filter group and part: union fills -> tape cache -> onepos walks of the cells (the filter axes at 2 parts, the rest at 4)
#   f1_gate.sh cmp                 `alpha-wick fastcmp` over every walked part -> $R/cmp/fastcmp.tsv, and the per-cell summary
# Run under the engine lock, as one systemd-run unit of our own.
set -u
R=${R:-/data/tk1125/retune-f1}; BIN=${BIN:-$R/bin}; TH=${THREADS:-8}
LOCK=${LOCK:-/data/p42-engine.lock}
CELLS=${CELLS:-$R/f1-cells.tsv}
PH=${PH:-0,500}
CTX_A=/data/tk1125/wick-entries/ctx;  CTX_B=/data/tk1125/r7-month-b/ctx
MON_A=2026-10-14:2026-11-13;           MON_B=2026-09-14:2026-10-13
mkdir -p $R/logs
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
# id, engine file tag (r2 / r3, then r2b1 ... in the order of the bases of the engine), filter key kg|cl|nw|sf, tau of the exit centre
table() { grep -v '^#' $CELLS | awk -F'\t' '
  { id=$1; b=$2; split(b,p,";"); core=p[1]; eng=(substr(core,1,2)=="r3")?"r3":"r2";
    k=n[eng]++; tag=(k==0)?eng:eng "b" k;
    kg=0.05; cl=4; nw=1800; sf=0.0002; tx=0;
    for(i=2;i<=length(p);i++){ split(p[i],kv,"="); if(kv[1]=="kg")kg=kv[2]; if(kv[1]=="cl")cl=kv[2]; if(kv[1]=="nw")nw=kv[2]; if(kv[1]=="sf")sf=kv[2]; if(kv[1]=="taux")tx=kv[2]; }
    printf "%s\t%s\t%s|%s|%s|%s\t%s\n", id, tag, kg,cl,nw,sf, tx }'; }
case "${1:-}" in
entriesA|entriesB)
  M=${1#entries}; eval CTX=\$CTX_$M MON=\$MON_$M; X=""; [ $M = B ] && X="--cut-end"
  BASES=$(grep -v '^#' $CELLS | cut -f2 | paste -sd,)
  mkdir -p $R/$M/entries
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wickentry run --ctx $CTX --out $R/$M/entries --threads $TH --month $MON $X --phases $PH --bases "$BASES" > $R/logs/entries$M.json 2> $R/logs/entries$M.err; rc=$?; wall entries$M $rc $s ;;
walk)
  table > $R/table.tsv
  PARTS_ALL="A:0 A:500 B:0 B:500"; PARTS_FILTER="A:0 B:500"
  for G in $(cut -f3 $R/table.tsv | sort -u); do
    if [ "$G" = "0.05|4|1800|0.0002" ]; then PARTS=$PARTS_ALL; else PARTS=$PARTS_FILTER; fi
    KG=${G%%|*}; REST=${G#*|}; CL=${REST%%|*}; REST=${REST#*|}; NW=${REST%%|*}; SF=${REST#*|}
    gid=$(echo "$G" | tr '|.' '__')
    for part in $PARTS; do
      M=${part%%:*}; ph=${part#*:}; E=$R/$M/entries
      : > $R/$M-$gid-ph$ph.fills.list
      # the cells of the group that have fills in this part
      for row in $(awk -F'\t' -v g="$G" '$3==g{print $1 ":" $2 ":" $4}' $R/table.tsv); do
        id=${row%%:*}; rest=${row#*:}; tag=${rest%%:*}; tau=${rest#*:}; f=$E/fills-$tag-ph$ph.tsv
        [ "$(wc -l < $f)" -gt 2 ] && echo "$id $tag $tau $f" >> $R/$M-$gid-ph$ph.fills.list
      done
      [ -s $R/$M-$gid-ph$ph.fills.list ] || continue
      U=$R/union-$M-$gid-ph$ph.tsv
      first=$(head -1 $R/$M-$gid-ph$ph.fills.list | cut -d' ' -f4)
      { head -2 $first; while read id tag tau f; do tail -n +3 $f; done < $R/$M-$gid-ph$ph.fills.list; } > $U
      mkdir -p $R/cache $R/walk
      C=$R/cache/$M-$gid-ph$ph.bin
      s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick cache --fills $U --out $C --threads $TH --kg $KG --cl $CL --nw $NW --sf $SF > $R/logs/cache-$M-$gid-ph$ph.json 2> $R/logs/cache-$M-$gid-ph$ph.err; rc=$?; wall cache-$M-$gid-ph$ph $rc $s
      for tau in $(cut -d' ' -f3 $R/$M-$gid-ph$ph.fills.list | sort -u); do
        CF=$R/cells-tau$tau.tsv
        awk -v t=$tau 'BEGIN{printf "ctrl-live-onepos\t%s\t0", t; for(i=0;i<26;i++)printf "\t0"; printf "\tonepos\n"}' > $CF
        FL=$(awk -v t=$tau '$3==t{print $4}' $R/$M-$gid-ph$ph.fills.list | paste -sd,)
        s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick walk --fills $FL --cache $C --cells $CF --out $R/walk/$M-$gid-ph$ph-tau$tau --threads $TH > $R/logs/walk-$M-$gid-ph$ph-tau$tau.json 2> $R/logs/walk-$M-$gid-ph$ph-tau$tau.err; rc=$?; wall walk-$M-$gid-ph$ph-tau$tau $rc $s
      done
      rm -f $C $U
    done
  done ;;
cmp)
  mkdir -p $R/cmp; ARGS=""
  for L in $R/*-ph*.fills.list; do
    b=$(basename $L .fills.list); M=${b%%-*}; ph=${b##*-ph}; gid=${b#*-}; gid=${gid%-ph*}
    while read id tag tau f; do
      W=$R/walk/$M-$gid-ph$ph-tau$tau; [ -f $W/rows.f64 ] || W=$W/$(basename $f .tsv)   # one fills file: the walk directory itself; several: a directory per file
      [ -f $W/rows.f64 ] && ARGS="$ARGS --part $id.$M.ph$ph=$f:$W"
    done < $L
  done
  s=$(date +%s.%N); $BIN/alpha-wick fastcmp $ARGS --out $R/cmp > $R/logs/fastcmp.json 2> $R/logs/fastcmp.err; rc=$?; wall fastcmp $rc $s
  # per cell: equal when, in every part, rows are bit equal, no coin is off by a cent, the positions are equal
  awk -F'\t' 'NR>1{ split($1,a,"."); id=a[1]; n[id]++; ok=($2==$3 && $2==$5 && $7==0 && $9==0 && $10==0 && $13==$14 && $14==$15); if(!ok)bad[id]++; if($11>mx[id])mx[id]=$11; if($12>mx[id])mx[id]=$12; if($16>mx[id])mx[id]=$16; fills[id]+=$2 }
    END{ for(i in n) printf "%s\tparts %d\tfills %d\tparts_unequal %d\tmax_abs_d_usd %.6f\n", i, n[i], fills[i], bad[i]+0, mx[i] }' $R/cmp/fastcmp.tsv | sort > $R/cmp/per-cell.tsv
  echo "cells: $(wc -l < $R/cmp/per-cell.tsv), unequal: $(awk -F'\t' '$4!="parts_unequal 0"' $R/cmp/per-cell.tsv | wc -l)" ;;
*) echo "usage: f1_gate.sh entriesA|entriesB|walk|cmp"; exit 2 ;;
esac

#!/bin/bash
# TK-1125 gaps 1 / 2 / 8 (G128): the Rust entry engine + the Rust stack walker on the R2 base (W60 / floor 2 % / share 5 / 30 s) and the P8 W120 cell (share 5 / 30 s, own p15 floor), four grid phases, the owner's exits alone and crossed,
# and R3's cap 2 / 3 / 5 x re-entry x the arm (24 h, 12 h) on both bases. Owner: «я писал всё в раст» · «по отдельности и вместе». Computing code is Rust (`alpha-wickentry`, `alpha-wick`); this file is the order of the stages.
# usage (srv): THREADS=3 bash run_wick_g128.sh entries|equal|walk|agg   — one stage per call, every stage under the engine lock; the walls go to $R/logs/wall.txt
set -u
R=${R:-/data/tk1125/g128}; BIN=${BIN:-$R/bin}; CTX=${CTX:-/data/tk1125/wick-entries/ctx}; CAPS=${CAPS:-$R/capitals.csv}; TH=${THREADS:-3}
PY=${PY:-/data/tk592/venv/bin/python}; CODE=${CODE:-$R/code}
mkdir -p $R/logs $R/entries $R/cache $R/walk $R/agg
BASES="r2:60:2:a0.33@0,r2:120:p15:a0.33@0"          # the two plain bases first: tags r2 (R2) and r2b1 (W120)
for B in "60:2" "120:p15"; do
  for ARM in "" ":720:1"; do
    for CAP in 0 2 3 5; do
      for RE in 0 1; do
        [ -z "$ARM" ] && [ $CAP = 0 ] && [ $RE = 0 ] && continue
        BASES="$BASES,r2:$B:a0.33@0:$CAP:1:$RE$ARM"
      done
    done
  done
done
PH="0 250 500 750"
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
tag_of() { awk -F'\t' -v b="$1" '$2==b{print $1}' $R/entries/bases.tsv; }          # base name -> file tag
case "${1:-}" in
entries)
  s=$(date +%s.%N)
  flock /data/p42-engine.lock $BIN/alpha-wickentry run --ctx $CTX --out $R/entries --threads $TH --bases "$BASES" --caps $CAPS > $R/logs/entries.json 2> $R/logs/entries.err; rc=$?
  wall entries $rc $s ;;
equal)                                                                               # the plain bases against the stored Python runs (P1: R2 base, P8: W120)
  : > $R/logs/equal.txt
  for ph in $PH; do
    $PY $CODE/wick_entry_compare.py r2 /data/tk1125/wick-p1r2/run-grid-ph$ph.npz W60-f2-a0.33@5/30 $R/entries/fills-r2-ph$ph.tsv $R/entries/windows-r2-ph$ph.tsv >> $R/logs/equal.txt 2>&1
    $PY $CODE/wick_entry_compare.py r2 /data/tk1125/wick-p8/run-grid-p8ph$ph.npz W120-p15-a0.33@5/30 $R/entries/fills-r2b1-ph$ph.tsv $R/entries/windows-r2b1-ph$ph.tsv >> $R/logs/equal.txt 2>&1
  done ;;
walk)                                                                                # per base and phase: the cache from the plain fills, the 33 cells on the plain fills, the control cell on every variant of the base
  $PY $CODE/wick_g128_cells.py cells $R/cells.tsv
  for PRE in "r2:W60-f2-" "r2:W120-p15-"; do
    PLAIN=$(tag_of "${PRE}a0.33@5/30")
    for ph in $PH; do
      s=$(date +%s.%N)
      flock /data/p42-engine.lock $BIN/alpha-wick cache --fills $R/entries/fills-$PLAIN-ph$ph.tsv --out $R/cache/$PLAIN-ph$ph.bin --threads $TH > $R/logs/cache-$PLAIN-ph$ph.json 2> $R/logs/cache-$PLAIN-ph$ph.err; wall "cache $PLAIN ph$ph" $? $s
      s=$(date +%s.%N)
      flock /data/p42-engine.lock $BIN/alpha-wick walk --fills $R/entries/fills-$PLAIN-ph$ph.tsv --cache $R/cache/$PLAIN-ph$ph.bin --cells $R/cells.tsv --out $R/walk/$PLAIN-ph$ph --threads $TH > $R/logs/walk-$PLAIN-ph$ph.json 2> $R/logs/walk-$PLAIN-ph$ph.err; wall "walk $PLAIN ph$ph cells=33" $? $s
      # the variants of this base (same engine, same first fills or later): the control cell only
      VF=$(awk -F'\t' -v pre="$PRE" -v plain="$PLAIN" -v ph=$ph -v dir=$R/entries 'NR>1 && substr($2,1,length(pre))==pre && $1!=plain {printf "%s%s/fills-%s-ph%s.tsv", (n++?",":""), dir, $1, ph}' $R/entries/bases.tsv)
      s=$(date +%s.%N)
      flock /data/p42-engine.lock $BIN/alpha-wick walk --fills "$VF" --cache $R/cache/$PLAIN-ph$ph.bin --cells $R/cells.tsv --only-cells ctrl-live --out $R/walk/var-$PLAIN-ph$ph --threads $TH > $R/logs/walkvar-$PLAIN-ph$ph.json 2> $R/logs/walkvar-$PLAIN-ph$ph.err; wall "walk-variants $PLAIN ph$ph n=$(echo $VF | tr , '\n' | wc -l)" $? $s
    done
  done ;;
agg)
  for d in $R/walk/*-ph*; do
    n=$(basename $d)
    case $n in
      var-*) base=${n#var-}; for v in $d/*/; do st=$(basename $v); ph=${base##*-ph}; $BIN/alpha-wick agg --fills $R/entries/$st.tsv --walk $v --ctrl ctrl-live --out $R/agg/$st.csv; done ;;
      *) ph=${n##*-ph}; $BIN/alpha-wick agg --fills $R/entries/fills-$n.tsv --walk $d --ctrl ctrl-live --out $R/agg/fills-$n.csv ;;
    esac
  done ;;
*) echo "usage: $0 entries|equal|walk|agg"; exit 2 ;;
esac

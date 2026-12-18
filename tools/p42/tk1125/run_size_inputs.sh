#!/bin/bash
# TK-1125 size levers: `alpha-wick sizeinputs` (the cut capital per coin and K per base from month B), glue only (the computation is Rust, В-339). Reads files, no engine run: no lock.
#   bash run_size_inputs.sh <alpha-wick> <out dir>
# env: BCAPS (month B's capital file, default the R7 chain's), BFILLS (month B's entry fills dir, default the R7 chain's pass 2), WIN (the base month's fills dir).
B=${1:?binary alpha-wick}; O=${2:?out dir}
BCAPS=${BCAPS:-/data/tk1125/r7-month-b/run/capital/capitals.csv}
BDIR=${BFILLS:-/data/tk1125/r7-month-b/run/entries}
W=${WIN:-/data/tk1125/wickwalk/in}
mkdir -p "$O"
A=""; BF=""
for tag in r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750; do
  A="$A${A:+,}$W/fills-$tag.tsv"
  BF="$BF${BF:+,}${tag%%-*}=$BDIR/fills-$tag.tsv"
done
echo "capital file $(sha256sum "$BCAPS" | cut -c1-64) $BCAPS"
for f in ${BF//,/ }; do sha256sum "${f#*=}" | cut -c1-16; done | tr '\n' ' '; echo
TIMEFORMAT="WALL real=%R user=%U sys=%S"
time "$B" sizeinputs --b-capitals "$BCAPS" --a-fills "$A" --b-fills "$BF" --out "$O"

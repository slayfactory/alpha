#!/bin/bash
# TK-1108 parity: the grid engine's per-trade trace of every cell the engine wrote a reference for (`xref-<cell>.csv`), against the engine, trade by trade.
#   bash parity_run.sh <bin> <tables root = build_tables.sh OUT/tables> <entry cells file> <all cells file> <out dir> [graph] [extra xgrid flags, e.g. "--rung 10"]
# For each entry id (line of the entry file): the cells = the names that have an xref file in the first window; the grid engine runs them on the tables of every window.
set -uo pipefail
BIN=${1:?bin}; TB=${2:?tables root}; ENT=${3:?entry cells file}; CELLS=${4:?cells file}; OUT=${5:?out dir}; GRAPH=${6:-/data/p42-review/fx300rk-jw33-0221/graph.json}; EXTRA=${7:-}
mkdir -p "$OUT"
rc=0
while read -r line; do
  id=${line%% *}
  [ -z "$id" ] && continue
  w1=$(ls $TB | head -1)
  : > $OUT/cells-$id.txt
  for f in $TB/$w1/$id/xref-*.csv; do
    n=$(basename $f .csv); n=${n#xref-}
    awk -v n="$n" '$1==n' $CELLS >> $OUT/cells-$id.txt
  done
  dirs=""
  for w in $(ls $TB); do dirs="$dirs --table $TB/$w/$id"; done
  mkdir -p $OUT/par-$id
  $BIN breakout xgrid $dirs --graph $GRAPH --entry "$line" --variants $OUT/cells-$id.txt --out $OUT/par-$id --parity $EXTRA > $OUT/par-$id.log 2>&1 || { echo "FAIL xgrid $id (see $OUT/par-$id.log)"; rc=1; continue; }
  python3 "$(dirname "${BASH_SOURCE[0]}")/parity.py" $TB $OUT/par-$id > $OUT/parity-$id.txt 2>&1 || rc=1
  echo "$id: $(head -1 $OUT/parity-$id.txt)"
done < $ENT
exit $rc

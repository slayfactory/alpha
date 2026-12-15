#!/bin/bash
# TK-1110: R7, the 32 entry lines, one `alpha breakout xgrid` call each on the batch tables of batch_build.sh.
#   bash r7.sh <bin> <src dir> <batch root> <out root>
set -uo pipefail
BIN=${1:?binary}; SRC=${2:?source dir}; BT=${3:?batch root}; OUT=${4:?out root}
SP=$SRC/kb/task/TK-1110/specs; GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; THREADS=${THREADS:-8}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p $OUT; . $HERE/../tk1054/engine-lock.sh; p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
ds=""; for w in $(ls $BT | grep -vE '\.(log|txt)$'); do ds="$ds --table $BT/$w/batch"; done
while read -r line; do
  id=${line%% *}; [ -z "$id" ] && continue
  [ -e $OUT/r7_$id/DONE ] && continue
  s=$(date +%s%3N); rm -rf $OUT/r7_$id
  $BIN breakout xgrid $ds --graph $GRAPH --entry "$line" --spec $SP/r7_entry.txt --out $OUT/r7_$id --threads $THREADS --fc --dump --verify-boxes 2 --topk 1000 > $OUT/r7_$id.log 2>&1; rc=$?
  echo -e "r7_$id\trc=$rc\twall_ms=$(( $(date +%s%3N) - s ))\tthreads=$THREADS\t$(python3 -c "import json;j=json.load(open('$OUT/r7_$id/run.json'));print('variants=%d invalid=%d walks=%d cpu_s=%.1f eval_wall_s=%.2f box_bad=%d unres_variants=%d'%(j['variants'],j['invalid_variants'],j['walks'],j['cpu_s'],j['wall_s'],j['box_cells_different'],j['variants_with_unresolved_lot']))" 2>/dev/null)" >> $OUT/walls.tsv
  [ $rc = 0 ] && touch $OUT/r7_$id/DONE || echo "FAIL r7_$id rc=$rc"
done < $SP/entry_lines.txt

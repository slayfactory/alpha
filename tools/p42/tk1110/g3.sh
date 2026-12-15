#!/bin/bash
# TK-1110 gate G3 (protocol A2): reuse of the TK-1108 tables, checks (ii) and (iii).
#   bash g3.sh <bin> <out dir> [window (m03)]
# (ii) one window rebuilt cold with the sweep's binary (build_tables.sh, both entry configs) equals the stored table file by file (sha256 of xtable.bin and xtable.json);
# (iii) `breakout xcols --check` on the stored K0N tables of all 16 windows. The writer-commit check (i) is `git log` in the card.
set -uo pipefail
BIN=${1:?binary}; OUT=${2:?out dir}; W=${3:-m03}
TB=${TB:-/data/tk1108/run5/tables}; ENT=${ENT:-/data/tk1108/x_entry.txt}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p $OUT; rc=0
for k in 1 2; do
  line=$(sed -n ${k}p $ENT); id=${line%% *}; echo "$line" > $OUT/entry-$id.txt
  bash $HERE/../tk1108/build_tables.sh $BIN $OUT/entry-$id.txt - $OUT/$id $W > $OUT/build-$id.log 2>&1 || { echo "FAIL build $id (see $OUT/build-$id.log)"; rc=1; continue; }
  for f in xtable.bin xtable.json; do
    a=$(sha256sum < $TB/$W/$id/$f | cut -c1-16); b=$(sha256sum < $OUT/$id/tables/$W/$id/$f | cut -c1-16)
    [ "$a" = "$b" ] && echo "G3(ii) $id $W $f: byte-equal ($a)" || { echo "G3(ii) $id $W $f: DIFFERENT stored $a rebuilt $b"; rc=1; }
  done
  cat $OUT/build-$id.log | tail -n 2
done
dirs=""; for w in $(ls $TB); do dirs="$dirs --table $TB/$w/x_e25_cn"; done
$BIN breakout xcols $dirs --check > $OUT/xcols-check.log 2>&1; echo "G3(iii) xcols --check rc=$? : $(tail -n 3 $OUT/xcols-check.log | tr '\n' ' ' | cut -c1-300)"; [ $? = 0 ] || rc=1
exit $rc

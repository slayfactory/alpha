#!/bin/bash
# TK-1114 part S: the stake weights on the stored panel of TK-1108 (run5 tables of the K0N windows, the engine's per-trade files `xref-<cell>.csv`). Not an engine run: `breakout xcols` and the
# per-trade trace of `breakout xgrid --parity` only. The source tables are linked, never changed: the weight columns are imported beside the links (`xcols.wt.*`).
#   bash wt_check.sh <new binary> <work dir> [windows…]      env: SRC (tables root), ENTRY (x_e25_cn), CELLS (the engine cell lines), ENTRYLINE
#  1 export `pre_atr1m_bps` of every window as an engine ftab file, make the weight columns `wt_ia`, `wt_hs` from it (`wt_make.py`), import them as value columns known at the signal
#  2 the engine's cells (every cell with a reference file in the first window) and two weighted twins of each (`<cell>__ia … wt=wt_ia`, `<cell>__hs … wt=wt_hs`) walked with `--parity` on every window
#  3 `wt_parity.py`: the weighted trace = the plain trace × the weight to the bit, = the engine's file × the weight within 1e-9 $, the same trades; a tampered weight is found (negative control)
set -uo pipefail
BIN=${1:?new binary}; WORK=${2:?work dir}; shift 2
SRC=${SRC:-/data/tk1108/run5/tables}; ENTRY=${ENTRY:-x_e25_cn}; CELLS=${CELLS:-/data/tk1110/runs/cells-x_e25_cn.txt}
GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
WINS=${*:-$(ls $SRC)}
ENTRYLINE=${ENTRYLINE:-$(grep "^$ENTRY " /data/tk1108/x_entry.txt | head -1)}
rc=0; mkdir -p "$WORK/tables"; dirs=""
for w in $WINS; do
  d=$WORK/tables/$w/$ENTRY; mkdir -p "$d"
  for f in xtable.json xtable.bin xcols.json xcols.bin; do ln -sf "$SRC/$w/$ENTRY/$f" "$d/$f"; done
  rm -f "$d"/xcols.wt.*; dirs="$dirs --table $d"
done
echo "== 1 weights: export, make, import"
rm -rf "$WORK/ftab" "$WORK/wts"; mkdir -p "$WORK/ftab" "$WORK/wts"
$BIN breakout xcols $dirs --ftab-cols pre_atr1m_bps --out "$WORK/ftab" 2>&1 | tail -1
python3 -I $HERE/wt_make.py "$WORK/ftab" "$WORK/wts"
$BIN breakout xcols $dirs --from-ftab "$WORK/wts/wts-{window}.csv" --ftab-names "wt_ia:1000:signal,wt_hs:1000:signal" --tag wt > "$WORK/import.log" 2>&1 || { echo "FAIL import (see $WORK/import.log)"; rc=1; }
head -2 "$WORK/import.log" | cut -c1-260 | sed "s|$WORK/tables/||"
echo "== 2 cells: the engine's cells and their weighted twins, traced on every window"
w1=$(echo $WINS | cut -d' ' -f1); : > "$WORK/cells-wt.txt"
while read -r name rest; do
  [ -z "$name" ] && continue
  [ -f "$SRC/$w1/$ENTRY/xref-$name.csv" ] || continue
  echo "$name $rest" >> "$WORK/cells-wt.txt"
  echo "${name}__ia $rest wt=wt_ia" >> "$WORK/cells-wt.txt"
  echo "${name}__hs $rest wt=wt_hs" >> "$WORK/cells-wt.txt"
done < "$CELLS"
echo "cells with a reference: $(( $(wc -l < "$WORK/cells-wt.txt") / 3 )), lines $(wc -l < "$WORK/cells-wt.txt")"
rm -rf "$WORK/par"; mkdir -p "$WORK/par"
s0=$(date +%s.%N)
$BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --variants "$WORK/cells-wt.txt" --out "$WORK/par" --parity > "$WORK/par.log" 2>&1 || { echo "FAIL xgrid parity (see $WORK/par.log)"; rc=1; }
tail -1 "$WORK/par.log" | cut -c1-250; echo "trace wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
echo "== 3 parity"
echo "-- the plain cells against the engine (tools/p42/tk1108/parity.py): the reference the twins stand on"
python3 -I $HERE/../tk1108/parity.py "$SRC" "$WORK/par" | head -3
echo "-- the weighted twins: plain × weight to the bit, engine × weight within 1e-9 \$"
python3 -I $HERE/wt_parity.py "$SRC" "$WORK/par" "$WORK/wts" __ia:wt_ia __hs:wt_hs || rc=1
echo "-- negative control: one weight raised by 2^-20"
python3 -I $HERE/wt_parity.py "$SRC" "$WORK/par" "$WORK/wts" __ia:wt_ia __hs:wt_hs --tamper || rc=1
echo "== 4 the evaluator's list path: a cell and its twin at weight 2 (the control), ids 2k and 2k+1, against the cells alone"
awk 'NR%3==1' "$WORK/cells-wt.txt" > "$WORK/cells-a.txt"
awk 'NR%3==1 {print; n=$1; sub(/^[^ ]+ /, ""); print n "__two " $0 " wt=two"}' "$WORK/cells-wt.txt" > "$WORK/cells-b.txt"
for t in a b; do
  rm -rf "$WORK/l$t"; $BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --variants "$WORK/cells-$t.txt" --out "$WORK/l$t" --fc --dump --threads 4 --null-draws 0 > "$WORK/l$t.log" 2>&1 || { echo "FAIL list run $t (see $WORK/l$t.log)"; rc=1; }
done
python3 -I $HERE/wt_dump.py weight "$WORK/la/dump" "$WORK/lb/dump" 2 0 || rc=1
python3 -I $HERE/wt_dump.py double "$WORK/la/dump" "$WORK/lb/dump" 2 1 || rc=1
exit $rc

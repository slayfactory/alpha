#!/bin/bash
# TK-1114 part P: the rules on past trades (`ln`, `cd`) on the stored panel of TK-1108 (run5 tables of the K0N windows, the engine's per-trade files `xref-<cell>.csv`). Not an engine run: `breakout xgrid`
# only (the per-trade trace of `--parity` for the plain cells, a list run with `--fc --dump` for the rule cells). The source tables are linked, never changed.
#   bash pr_check.sh <new binary> <work dir>       env: SRC (tables root), ENTRY (x_e25_cn), CELLS (the engine cell lines), GRAPH
#  1 the plain cells (every cell with a reference file in the first window) traced with `--parity` on every window: the book's per-trade list of each window; `tools/p42/tk1108/parity.py` puts it
#    against the engine's stored files first (link 1: the list the rules read is the engine's)
#  2 the rule twins of every plain cell (`ln=1`, `ln=2`, `ln=3`, `cd=60`, `cd=240`, `ln=2 cd=120`) and the plain cells themselves in one list run (`--fc --dump --threads 1`), with `P42_XPR_KEPT` set: the
#    grid writes one line per candidate of the first-come pass of every rule cell (what it did to it)
#  3 `pr_reader.py`: the replay of the pass by the independent reader over the stored lists — the candidates, the status of each, the dump record of each rule cell — over the grid's own book list
#    (`--src par`, nets to the bit of an f32) and over the engine's stored files (`--src xref`, sets exact, money to float noise)
#  4 the negative controls: the reader's rule changed on purpose (`--tamper`) must be found
#  5 the counted ceiling of the record (`pr_ceiling.py`) on the stored base cells
set -uo pipefail
BIN=${1:?new binary}; WORK=${2:?work dir}; shift 2
SRC=${SRC:-/data/tk1108/run5/tables}; ENTRY=${ENTRY:-x_e25_cn}; CELLS=${CELLS:-/data/tk1110/runs/cells-x_e25_cn.txt}
GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
WINS=$(ls $SRC)
ENTRYLINE=${ENTRYLINE:-$(grep "^$ENTRY " /data/tk1108/x_entry.txt | head -1)}
rc=0; mkdir -p "$WORK/tables"; dirs=""
for w in $WINS; do
  d=$WORK/tables/$w/$ENTRY; mkdir -p "$d"
  for f in xtable.json xtable.bin xcols.json xcols.bin; do ln -sf "$SRC/$w/$ENTRY/$f" "$d/$f"; done
  dirs="$dirs --table $d"
done
w1=$(echo $WINS | cut -d' ' -f1)
echo "== 1 the plain cells: the book's lists against the engine's stored files"
: > "$WORK/cells-plain.txt"
while read -r name rest; do
  [ -z "$name" ] && continue
  [ -f "$SRC/$w1/$ENTRY/xref-$name.csv" ] || continue
  echo "$name $rest" >> "$WORK/cells-plain.txt"
done < "$CELLS"
echo "plain cells with a reference: $(wc -l < "$WORK/cells-plain.txt")"
rm -rf "$WORK/par"; mkdir -p "$WORK/par"
$BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --variants "$WORK/cells-plain.txt" --out "$WORK/par" --parity > "$WORK/par.log" 2>&1 || { echo "FAIL xgrid parity (see $WORK/par.log)"; rc=1; }
tail -1 "$WORK/par.log" | cut -c1-250
python3 -I $HERE/../tk1108/parity.py "$SRC" "$WORK/par" | head -3 || rc=1
echo "== 2 the list run: every plain cell and its rule twins, --fc --dump, one thread, the kept lines on"
: > "$WORK/cells-pr.txt"
while read -r name rest; do
  echo "$name $rest" >> "$WORK/cells-pr.txt"
  echo "${name}__l1 $rest ln=1" >> "$WORK/cells-pr.txt"
  echo "${name}__l2 $rest ln=2" >> "$WORK/cells-pr.txt"
  echo "${name}__l3 $rest ln=3" >> "$WORK/cells-pr.txt"
  echo "${name}__c60 $rest cd=60" >> "$WORK/cells-pr.txt"
  echo "${name}__c240 $rest cd=240" >> "$WORK/cells-pr.txt"
  echo "${name}__l2c120 $rest ln=2 cd=120" >> "$WORK/cells-pr.txt"
done < "$WORK/cells-plain.txt"
echo "cells: $(wc -l < "$WORK/cells-pr.txt") lines"
rm -rf "$WORK/lp" "$WORK/kept"; mkdir -p "$WORK/kept"
s0=$(date +%s.%N)
P42_XPR_KEPT="$WORK/kept" $BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --variants "$WORK/cells-pr.txt" --out "$WORK/lp" --fc --dump --threads 1 --null-draws 0 > "$WORK/lp.log" 2>&1 || { echo "FAIL list run (see $WORK/lp.log)"; rc=1; }
tail -1 "$WORK/lp.log" | cut -c1-250; echo "list run wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
echo "kept files: $(ls $WORK/kept | wc -l), lines $(cat $WORK/kept/kept-*.csv | wc -l)"
echo "== 3 the independent reader"
echo "-- over the grid's own book lists (nets to the bit of an f32)"
python3 -I $HERE/pr_reader.py "$SRC" "$WORK/par" "$WORK/cells-pr.txt" "$WORK/kept" "$WORK/lp/dump" --src par --entry "$ENTRY" --show "$ENTRY" || rc=1
echo "-- over the engine's stored files (sets, order and statuses exact, money to float noise); the cell px_trail0 is left out: its list differs from the engine's file on 6 trades in the stored panel (link 1 above)"
python3 -I $HERE/pr_reader.py "$SRC" "$SRC" "$WORK/cells-pr.txt" "$WORK/kept" "$WORK/lp/dump" --src xref --entry "$ENTRY" --exclude px_trail0 || rc=1
echo "== 4 negative controls: the reader's rule changed on purpose must be found"
for t in ln_plus1 strict entry cd_le no_reset stopless; do
  python3 -I $HERE/pr_reader.py "$SRC" "$WORK/par" "$WORK/cells-pr.txt" "$WORK/kept" "$WORK/lp/dump" --src par --entry "$ENTRY" --tamper $t | tail -1
done
echo "== 5 the counted ceiling on the stored base cells (counts only)"
python3 -I $HERE/pr_ceiling.py "$SRC" "$SRC" "$ENTRY" --entry "$ENTRY" --out "$WORK/ceiling-k0n.txt" | cut -c1-400
if ls $SRC/$w1/k5n_e25/xref-k5n_e25.csv >/dev/null 2>&1; then python3 -I $HERE/pr_ceiling.py "$SRC" "$SRC" k5n_e25 --entry k5n_e25 --out "$WORK/ceiling-k5n.txt" | cut -c1-400; fi
exit $rc

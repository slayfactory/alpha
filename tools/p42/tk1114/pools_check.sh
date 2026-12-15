#!/bin/bash
# TK-1114 part N, F4: the pools of the critic's null on REAL data against the engine's changed trades, in ONE engine run on srv.
#   systemd-run --unit=tk1114-f4 --collect -p MemoryMax=40G -p Nice=10 bash pools_check.sh <bin> <out dir>
# Rule half: the 14 rule cells of the TK-1108 rule parity (`x_cells_rule_grid.txt`, entry x_e25_cn, 16 windows of run7): the grid's `need` (signals the rule changes) and `pool` (signals the donor timer changes) with their
#   identity (`--signal-null-ident`), against the engine's per-trade files of the same cells (`xx=<fire column>` through P42_XE), of the donor timers, and of the twin without the rule (`rl_none`), all in one `breakout tick` call per window.
# Mask half: the four `from=` filter entries of the part B proof (windows y08 m03 wa n1 fwd): the grid's `need` (rows the filter drops) against the engine's trades of the unfiltered config and of the engine-built filtered twins
#   (`fa fo fv fu` of the entry lines), per-trade files of one `breakout tick` call per window.
# The engine lock is taken for each run engine in turn (xgrid, then the engine build_tables.sh takes its own).
set -uo pipefail
BIN=${1:?binary}; OUT=${2:?out dir}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
. /data/tk1107c/code/windows1107.sh
LOCKSH=${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
R7=/data/tk1108/run7/tables; ENTRY=/data/tk1108/x_entry1.txt; GRIDC=/data/tk1108/x_cells_rule_grid.txt; VF=/data/tk1112/vf
BT=$HERE/../tk1108/build_tables.sh
mkdir -p $OUT/rule $OUT/xe $OUT/mask
locked() { ( . $LOCKSH; PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }; "$@" ); }
S0=$(date +%s); STEPS=${STEPS:-rule rulecmp mask maskcmp}
W=${WINDOWS:-"y08 m03 wa n1 fwd"}
for st in $STEPS; do case $st in
rule)
  dirs=""; for w in $(ls $R7); do dirs="$dirs --table $R7/$w/x_e25_cn"; done
  echo "== rule: xgrid null with identity"
  locked $BIN breakout xgrid $dirs --graph $P42_GRAPH --entry "$(head -1 $ENTRY)" --variants $GRIDC --out $OUT/rule --threads 8 --topk 100 \
    --signal-null-draws 4 --signal-null-cells 14 --signal-null-verify 0 --signal-null-ident > $OUT/rule.log 2>&1 || { echo "FAIL rule xgrid"; tail -5 $OUT/rule.log; exit 1; }
  python3 $HERE/pools_vs_engine.py prep $OUT/rule/run.json $GRIDC $ENTRY $OUT || exit 1
  locked $BIN breakout xgrid $dirs --graph $P42_GRAPH --entry "$(head -1 $ENTRY)" --xe-cols "$(cat $OUT/xe_cols.txt)" --out $OUT/xe > $OUT/xe.log 2>&1 || { echo "FAIL xe"; tail -5 $OUT/xe.log; exit 1; }
  wc -l $OUT/xe/xe.csv
  echo "== rule: the engine, one call per window (twin, 14 rule cells, donors)"
  P42_XE=$OUT/xe/xe.csv bash $BT $BIN $ENTRY $OUT/eng_cells.txt $OUT/eng_rule || echo "WARN build_tables rc=$?" ;;
rulecmp)
  python3 $HERE/pools_vs_engine.py prep $OUT/rule/run.json $GRIDC $ENTRY $OUT || exit 1
  python3 $HERE/pools_vs_engine.py rule $OUT/map.tsv $OUT/rule/signull-ident.csv $OUT/eng_rule $OUT/rule-report | tee $OUT/rule-report.txt ;;
mask)
  # the filtered configs are other ENTRY configs of the engine (its xref writer refuses a cell that leaves the table's entry config): one build per config, the config's own cell as the xref cell
  mtabs=""; for w in $W; do mtabs="$mtabs --table $VF/$w/b2/batch"; done
  grep -E '^(a|dyh1|dyh0|dzl1|dzl0) ' $VF/wa/entries1.txt > $OUT/entries_all.txt
  { grep -v '^en' $VF/wa/spec1.txt; echo "en = all"; } > $OUT/spec_mask.txt
  if [ ! -f $OUT/mask/run.json ]; then
    echo "== mask: xgrid null with identity (a blind sample of 40 cells: 10 per filter entry)"
    locked $BIN breakout xgrid $mtabs --graph $P42_GRAPH --entries $OUT/entries_all.txt --spec $OUT/spec_mask.txt --out $OUT/mask --threads 8 --topk 1000 \
      --signal-null-draws 4 --signal-null-sample 40 --signal-null-verify 0 --signal-null-ident > $OUT/mask.log 2>&1 || { echo "FAIL mask xgrid"; tail -5 $OUT/mask.log; exit 1; }
  fi
  # a filter on a value column needs the engine's `--ftab <csv>` of the window (the csv the part B proof exported: `$VF/<w>/ftab/ftab-<w>.csv`), the shared script has `--ftab @hot` only: its copy with the flag read from P42_FTAB_DIR
  sed 's|--ftab @hot|--ftab $( [ -n "${P42_FTAB_DIR:-}" ] \&\& echo "$P42_FTAB_DIR/$w/ftab/ftab-$w.csv" \|\| echo @hot )|' $BT > $OUT/build_tables_ftab.sh
  grep -q 'P42_FTAB_DIR' $OUT/build_tables_ftab.sh || { echo "FAIL the ftab flag was not patched"; exit 1; }
  export ENGINE_LOCK_SH=$LOCKSH P42_FTAB_DIR=$VF
  for e in a yh1 yh0 zl1 zl0; do
    grep -E "^$e " $VF/wa/entries1.txt > $OUT/entry_$e.txt
    awk '{ print "x_" $0 }' $OUT/entry_$e.txt > $OUT/cells_$e.txt
    echo "== mask: the engine, config $e, one call per window"
    bash $OUT/build_tables_ftab.sh $BIN $OUT/entry_$e.txt $OUT/cells_$e.txt $OUT/eng_mask_$e $W || echo "WARN build_tables $e rc=$?"
  done ;;
maskcmp)
  python3 $HERE/pools_vs_engine.py mask $OUT/mask/run.json $OUT/mask/signull-ident.csv $OUT $OUT/mask-report | tee $OUT/mask-report.txt ;;
*) echo "unknown step $st"; exit 2 ;;
esac; done
echo "total wall $(( $(date +%s) - S0 )) s"

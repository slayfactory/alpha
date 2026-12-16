#!/bin/bash
# TK-1112 part A: the column registry and the importers on the real K0N windows (srv). Not an engine run: `breakout xcols` and the loader of `breakout xgrid` only (no engine lock).
#   bash plug_check.sh <alpha binary> <tables root = tk1108 run7/tables> <work dir> [windows…]      env: THREADS (default 8), ENTRY (default x_e25_cn)
# The source tables are linked, never changed: <work>/tables/<w>/<entry>/xtable.* -> the source, the columns are rebuilt beside the links.
#  1 registry: `xcols.bin` of every window byte-identical (md5) to the one beside the source table, `xcols --check` (rows key, native columns = registry)
#  2 xe: the engine's external-exit file written by `xgrid --xe-cols` (the 14 columns compared with the engine), imported back with `xcols --from-xe`; every imported column equal to the native one, row by row
#  3 ftab: three value columns exported with `--ftab-cols` as engine ftab files, imported back with `--from-ftab`; every imported column equal
#  4 ledger: a small `xgrid` run with `xr` over a checked and an unchecked column; the ledger line of `run.json` and of the default `ledger.jsonl` beside it, then the override `P42_XLEDGER`
set -uo pipefail
BIN=${1:?binary}; SRC=${2:?tables root}; WORK=${3:?work dir}; shift 3
ENTRY=${ENTRY:-x_e25_cn}; THREADS=${THREADS:-8}
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}
T25=/data/tk1055/r/tk904w/ticks; T47=/data/tk1055/r/tk947w/ticks; T26=/data/p42-tk599/tick-store
roots() { case $1 in y*) echo "--ticks $T25 --ticks $T26" ;; m0*) echo "--ticks $T47 --ticks $T26 --ticks $T25" ;; *) echo "--ticks $T26 --ticks $T25" ;; esac; }
CHK="bc5m_ms bc30m_ms bc1h_ms nobelowL_60s nofav10_60s underwater_60s btc_bounce_D0_X10 absorb_a3_t1bp_Znone absorb_a2_t0.1atr_Z0 dies_W30_r5_Znone_U15 burst_a2_W30 stuck_60s timer_sig_60s timer_ent_60s"
rc=0
mkdir -p "$WORK/tables" "$WORK/xe" "$WORK/ftab" "$WORK/ledger"
dirs=""
for w in $WINS; do
  d=$WORK/tables/$w/$ENTRY; mkdir -p "$d"
  ln -sf "$SRC/$w/$ENTRY/xtable.json" "$d/xtable.json"; ln -sf "$SRC/$w/$ENTRY/xtable.bin" "$d/xtable.bin"
  rm -f "$d"/xcols.*
  dirs="$dirs --table $d"
done

echo "== 1 registry: the producer under the registry (one process per tick-root family, THREADS threads: TK-1115, was one process and 4 threads per window)"
s0=$(date +%s.%N)
# `--ticks` roots are tried in order per coin-day, so windows with different root lists keep their own process (y*: 2 roots, m0*: 3, the rest: 2 in the other order); all tables of a family go through one call
for fam in y m o; do
  fd=""; fr=""; fw=""
  for w in $WINS; do
    case $w in y*) f=y ;; m0*) f=m ;; *) f=o ;; esac
    [ "$f" = "$fam" ] && { fd="$fd --table $WORK/tables/$w/$ENTRY"; fr=$(roots $w); fw="$fw $w"; }
  done
  [ -n "$fd" ] || continue
  $BIN breakout xcols $fd $fr --threads "$THREADS" > "$WORK/build-fam-$fam.log" 2>&1 || { echo "FAIL build of the family $fam:$fw (see $WORK/build-fam-$fam.log)"; rc=1; continue; }
done
for w in $WINS; do
  d=$WORK/tables/$w/$ENTRY
  a=$(md5sum < "$d/xcols.bin" 2>/dev/null | cut -c1-32); b=$(md5sum < "$SRC/$w/$ENTRY/xcols.bin" | cut -c1-32)
  if [ "$a" = "$b" ]; then echo "$w xcols.bin md5 equal $a"; else echo "$w xcols.bin md5 DIFFERENT new $a old $b"; rc=1; fi
  $BIN breakout xcols --table "$d" --check 2>&1 | tail -1
done
echo "build wall $(awk -v a="$s0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"

echo "== 2 xe: export with xgrid --xe-cols, import with xcols --from-xe"
COLS=$(echo $CHK | tr ' ' ',')
ENTRYLINE=$(grep "^$ENTRY " /data/tk1108/x_entry.txt | head -1)
$BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --xe-cols "$COLS" --out "$WORK/xe" 2>&1 | tail -1
NAMES=$(for n in $CHK; do printf 'imp_%s=%s,' "$n" "$n"; done); NAMES=${NAMES%,}
for w in $WINS; do
  d=$WORK/tables/$w/$ENTRY
  $BIN breakout xcols --table "$d" $(roots $w) --threads "$THREADS" --from-xe "$WORK/xe/xe.csv" --xe-names "$NAMES" --tag xert > "$WORK/xe-$w.log" 2>&1 || { echo "FAIL import $w (see $WORK/xe-$w.log)"; rc=1; continue; }
  head -1 "$WORK/xe-$w.log" | cut -c1-260 | sed "s|$WORK/tables/||"
  n_eq=$(grep -c " 0 different" "$WORK/xe-$w.log"); n_all=$(grep -c " vs " "$WORK/xe-$w.log")
  echo "$w xe round trip: $n_eq of $n_all imported columns equal to the native ones"
  [ "$n_eq" = "$n_all" ] && [ "$n_all" -gt 0 ] || rc=1
done

echo "== 2b negative control: cell 1 (bc5m_ms) moved 5 s later in the file; the import must report it different, the other 13 equal"
awk -F, 'BEGIN{OFS=","} NR>1 && $1==1 {$4=$4+5000} {print}' "$WORK/xe/xe.csv" > "$WORK/xe/xe_shifted.csv"
NEG=$(for n in $CHK; do printf 'neg_%s=%s,' "$n" "$n"; done); NEG=${NEG%,}
tot_eq=0; tot_ne=0
for w in $WINS; do
  d=$WORK/tables/$w/$ENTRY
  $BIN breakout xcols --table "$d" $(roots $w) --threads "$THREADS" --from-xe "$WORK/xe/xe_shifted.csv" --xe-names "$NEG" --tag xeneg > "$WORK/xeneg-$w.log" 2>&1 || { echo "FAIL negative import $w"; rc=1; continue; }
  grep -q "neg_bc5m_ms vs bc5m_ms: .* [1-9][0-9]* different" "$WORK/xeneg-$w.log" || grep -q "neg_bc5m_ms vs bc5m_ms: 0 rows equal" "$WORK/xeneg-$w.log" || { echo "$w negative control: bc5m_ms NOT reported different"; rc=1; }
  grep " vs " "$WORK/xeneg-$w.log" | grep -v "neg_bc5m_ms" | grep -vq " 0 different" && { echo "$w negative control: another column reported different"; rc=1; }
  rm -f "$d"/xcols.xeneg.*
done
grep -h "neg_bc5m_ms vs" "$WORK"/xeneg-*.log | awk '{e+=$(NF-4); d+=$(NF-1)} END{print "negative control, all windows: bc5m_ms " e " rows equal, " d " rows different"}'

echo "== 3 ftab: export with xcols --ftab-cols, import with xcols --from-ftab"
$BIN breakout xcols $dirs --ftab-cols pre_atr1m_bps,pre_flow15_kusd,age_lt_L_ms --out "$WORK/ftab" 2>&1 | tail -1
# the importer takes the names of the file's header; the table already has the native names, so the exported files are renamed (the engine reads the files with the native names)
for f in "$WORK"/ftab/ftab-*.csv; do sed -i '1s/pre_atr1m_bps/imp_atr/;1s/pre_flow15_kusd/imp_flow/;1s/age_lt_L_ms/imp_age/' "$f"; done
$BIN breakout xcols $dirs --from-ftab "$WORK/ftab/ftab-{window}.csv" \
  --ftab-names "imp_atr=pre_atr1m_bps:1000:signal,imp_flow=pre_flow15_kusd:1:signal,imp_age=age_lt_L_ms:1:fire" --tag ftabrt > "$WORK/ftab.log" 2>&1 || { echo "FAIL ftab import (see $WORK/ftab.log)"; rc=1; }
grep -c " vs " "$WORK/ftab.log" | sed 's/^/imported columns compared: /'
grep " vs " "$WORK/ftab.log" | grep -vc " 0 different" | sed 's/^/imported columns with a different row: /'
[ "$(grep " vs " "$WORK/ftab.log" | grep -vc " 0 different")" = 0 ] || rc=1
head -3 "$WORK/ftab.log" | cut -c1-260 | sed "s|$WORK/tables/||"

echo "== 4 ledger: xgrid over a checked and an unchecked column, the imported column too"
cat > "$WORK/spec_l.txt" <<'EOF'
xr = none timer_sig_60s timer_sig_30s imp_bc5m_ms
s = 2.5 4
c = 0 5
EOF
$BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --spec "$WORK/spec_l.txt" --out "$WORK/ledger/run" --threads "$THREADS" --verify-boxes 1 2>&1 | tail -3 | cut -c1-240
# the same run again with the override path: the line goes to that file, not beside the run
P42_XLEDGER="$WORK/ledger/over.jsonl" $BIN breakout xgrid $dirs --graph "$GRAPH" --entry "$ENTRYLINE" --spec "$WORK/spec_l.txt" --out "$WORK/ledger/run2" --threads "$THREADS" 2>&1 | tail -1 | cut -c1-160
echo "default file beside run: $(wc -l < "$WORK/ledger/run/ledger.jsonl") line(s); run2 beside run: $(ls "$WORK/ledger/run2" | grep -c ledger.jsonl) file(s); override file: $(wc -l < "$WORK/ledger/over.jsonl") line(s)"
python3 - "$WORK/ledger/run/run.json" "$WORK/ledger/run/ledger.jsonl" <<'EOF'
import json, sys
r = json.load(open(sys.argv[1])); l = r["ledger"]
line = json.loads(open(sys.argv[2]).read().splitlines()[-1])
print("ledger in run.json equals the line of the default file:", l == line, "| ledger_file:", r["ledger_file"])
for k in ("cells_written", "cells", "walks", "distinct_result_vectors", "columns_used_by_family", "unchecked_columns_used", "unchecked_column_names", "imported_columns_used", "imported_columns_without_asof_used", "spec_fnv64"):
    print(" ", k, l[k])
EOF
echo "plug_check rc=$rc"
exit $rc

#!/bin/bash
# TK-1125 R7: month B (14.09 - 13.10.2026), the stop cell `stk-rgk0.25-offw` against the random-refusal null (prereg PS-1418, amendment PS-1419; `kb/task/TK-1125/r7-prereg.md`).
# Owner: «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». Glue only: every computation is a Rust command (`alpha-wickentry run`, `alpha-wick capital / cache / walk / tables / selnull / reading`).
# usage (srv): THREADS=8 bash run_wick_r7b.sh cells|check|entries1|capital|entries|walk|null|reading   — one stage per call, each under the engine lock; the walls go to $R/logs/wall.txt
# Order of the protocol: entries1 -> capital (no dd and no money is read before it) -> entries (real capitals) -> walk -> null -> reading. `check` = the base month through the same binaries (prereg § 7), before the start.
set -u
R=${R:-/data/tk1125/r7-month-b}; BIN=${BIN:-$R/bin}; CTX=${CTX:-$R/ctx}; TH=${THREADS:-8}
MONTH=${MONTH:-2026-09-14:2026-10-13}
BASECTX=${BASECTX:-/data/tk1125/wick-entries/ctx}; OUT7=${OUT7:-/data/tk1125/wick-entries/out7}; W=${W:-/data/tk1125/wickwalk}
LOCK=${LOCK:-/data/p42-engine.lock}                                                  # `chain` holds the engine lock once and sets a private file here for the stages
mkdir -p $R/logs $R/run
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
# the 8 parts: label, base name, phase ms, fills tag
parts() { for ph in 0 250 500 750; do printf 'r0-ph%s\tR0 gate cell\t%s\tr3-ph%s\n' $ph $ph $ph; printf 'W10s10-ph%s\tW10s10\t%s\tr2-ph%s\n' $ph $ph $ph; done; }
case "${1:-}" in
cells)                                                                               # the three walker cells, rows exactly as on the base month
  awk -F'\t' 'NR==1 || $1=="ctrl-live" || $1=="stk-rgk0.25" || $1=="stk-rgk0.25-offw"' $W/g56/cells-g56.tsv > $R/cells3.tsv
  [ "$(grep -vc '^#' $R/cells3.tsv)" = 3 ] || { echo "cells3: not 3 rows"; exit 1; }
  md5sum $R/cells3.tsv | tee -a $R/logs/wall.txt ;;
check)                                                                               # the base month through the same binaries: entries byte for byte, the three cells' tables against the stored G56 tables
  C=$R/check; mkdir -p $C/entries $C/walk; : > $C/check.txt
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wickentry run --ctx $BASECTX --out $C/entries --threads $TH > $C/entries.json 2> $C/entries.err; rc=$?; wall check-entries $rc $s
  for t in r3 r2; do for ph in 0 250 500 750; do
    for k in fills windows; do
      if cmp -s <(sed 1d $C/entries/$k-$t-ph$ph.tsv) <(sed 1d $OUT7/$k-$t-ph$ph.tsv); then echo "EQ $k-$t-ph$ph (body, meta line aside)" >> $C/check.txt; else echo "DIFF $k-$t-ph$ph" >> $C/check.txt; fi
    done
    # the meta line without the base label
    a=$(head -1 $C/entries/fills-$t-ph$ph.tsv | sed 's/ base=[^ ]*//'); b=$(head -1 $OUT7/fills-$t-ph$ph.tsv | sed 's/ base=[^ ]*//')
    [ "$a" = "$b" ] && echo "EQ meta $t-ph$ph" >> $C/check.txt || echo "DIFF meta $t-ph$ph: $a | $b" >> $C/check.txt
  done; done
  : > $C/runs.tsv
  while IFS=$'\t' read -r label base ph tag; do
    s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick walk --fills $W/in/fills-$tag.tsv --cache $W/cache/$tag.bin --cells $R/cells3.tsv --out $C/walk/$tag --threads $TH > $C/walk-$tag.json 2> $C/walk-$tag.err; rc=$?; wall check-walk-$tag $rc $s
    printf '%s\t%s\t%s\t%s\t%s\n' $label "$base" $ph $W/in/fills-$tag.tsv $C/walk/$tag >> $C/runs.tsv
  done < <(parts)
  $BIN/alpha-wick tables --runs $C/runs.tsv --out $C/tables > $C/tables.json 2> $C/tables.err
  sel() { awk -F'\t' 'NR>1 && ($3=="ctrl-live"||$3=="stk-rgk0.25"||$3=="stk-rgk0.25-offw"){print $1","$2","$3","$4","$9","$11","$13","$14}' $1 | sort; }
  sel $C/tables/tables.csv > $C/tables-new.sel; sel $W/g56/tables/tables.csv > $C/tables-stored.sel
  [ "$(wc -l < $C/tables-new.sel)" = 24 ] || echo "DIFF tables: the selection has $(wc -l < $C/tables-new.sel) rows, not 24" >> $C/check.txt
  if cmp -s $C/tables-new.sel $C/tables-stored.sel; then echo "EQ tables: $(wc -l < $C/tables-new.sel) rows (8 parts x 3 cells: fills, money ex-UAI, money all, dd MTM %, dd coin) equal the stored G56 tables" >> $C/check.txt; else echo "DIFF tables" >> $C/check.txt; diff $C/tables-new.sel $C/tables-stored.sel | head -20 >> $C/check.txt; fi
  echo "EQ lines: $(grep -c '^EQ' $C/check.txt) DIFF lines: $(grep -c '^DIFF' $C/check.txt)" ;;
entries1)                                                                            # pass 1: no capitals (the `cap` column 0), the entries only; B's fills with an entry at or after 14.10.2026 00:00 UTC are dropped
  mkdir -p $R/run/entries1
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wickentry run --ctx $CTX --out $R/run/entries1 --threads $TH --month $MONTH --cut-end > $R/logs/entries1.json 2> $R/logs/entries1.err; rc=$?; wall entries1 $rc $s ;;
capital)                                                                             # one capital per coin from B's own ctrl-live exits (`t_out0` of the entry engine), before any dd or money is read
  : > $R/run/runs-capital.tsv
  while IFS=$'\t' read -r label base ph tag; do printf '%s\t%s\t%s\t%s\t-\n' $label "$base" $ph $R/run/entries1/fills-$tag.tsv >> $R/run/runs-capital.tsv; done < <(parts)
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick capital --runs $R/run/runs-capital.tsv --out $R/run/capital --windows $CTX/windows.tsv > $R/logs/capital.json 2> $R/logs/capital.err; rc=$?; wall capital $rc $s
  md5sum $R/run/capital/capitals.csv | tee -a $R/logs/wall.txt; wc -l < $R/run/capital/capitals.csv; wc -l < $R/run/capital/no-capital.txt ;;
entries)                                                                             # pass 2: the real capitals in the `cap` column; everything else equals pass 1
  mkdir -p $R/run/entries
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wickentry run --ctx $CTX --out $R/run/entries --threads $TH --month $MONTH --cut-end --caps $R/run/capital/capitals.csv > $R/logs/entries.json 2> $R/logs/entries.err; rc=$?; wall entries $rc $s
  # the two passes differ in the `cap` column (17) only
  for f in $R/run/entries/fills-*.tsv; do n=$(basename $f); cmp -s <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' $f) <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' $R/run/entries1/$n) || echo "PASS DIFF $n"; done; echo passcheck-done ;;
walk)                                                                                # per part: the tape cache from the final fills, the three cells
  mkdir -p $R/run/cache $R/run/walk; : > $R/run/runs.tsv
  while IFS=$'\t' read -r label base ph tag; do
    F=$R/run/entries/fills-$tag.tsv
    s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick cache --fills $F --out $R/run/cache/$tag.bin --threads $TH > $R/logs/cache-$tag.json 2> $R/logs/cache-$tag.err; rc=$?; wall cache-$tag $rc $s
    s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick walk --fills $F --cache $R/run/cache/$tag.bin --cells $R/cells3.tsv --out $R/run/walk/$tag --threads $TH > $R/logs/walk-$tag.json 2> $R/logs/walk-$tag.err; rc=$?; wall walk-$tag $rc $s
    printf '%s\t%s\t%s\t%s\t%s\n' $label "$base" $ph $F $R/run/walk/$tag >> $R/run/runs.tsv
  done < <(parts) ;;
null)                                                                                # the MTM selection null: 200 draws per part, Pcg64(7 + draw)
  : > $R/run/runs-null.tsv
  while IFS=$'\t' read -r label base ph tag; do printf '%s\t%s\t%s\n' $label $R/run/entries/fills-$tag.tsv $R/run/cache/$tag.bin >> $R/run/runs-null.tsv; done < <(parts)
  s=$(date +%s.%N); flock $LOCK $BIN/alpha-wick selnull --runs $R/run/runs-null.tsv --cells $R/cells3.tsv --out $R/run/null --seeds 200 --seed 7 --threads $TH > $R/logs/null.json 2> $R/logs/null.err; rc=$?; wall null $rc $s ;;
reading)                                                                             # the counts a / b / c and the label by the pre-registered rule
  $BIN/alpha-wick reading --runs $R/run/runs.tsv --null $R/run/null/mtm-null.csv --out $R/run/reading > $R/logs/reading.json 2> $R/logs/reading.err; echo "rc=$?"; cat $R/logs/reading.json | head -3 ;;
chain)                                                                               # the whole protocol under one hold of the engine lock (the caller: `flock /data/p42-engine.lock bash run_wick_r7b.sh chain`); a mismatch stops it
  export LOCK=$R/logs/chain.lock
  for st in check entries1 capital entries walk null reading; do
    bash $0 $st > $R/logs/chain-$st.out 2>&1; rc=$?
    echo "CHAIN $st rc=$rc $(date -u +%H:%M:%S)" | tee -a $R/logs/wall.txt
    [ $rc = 0 ] || { echo "CHAIN STOP at $st"; exit 1; }
    [ $st = check ] && grep -q '^DIFF' $R/check/check.txt && { echo "CHAIN STOP: the base-month check differs"; exit 1; }
    [ $st = entries ] && grep -q 'PASS DIFF' $R/logs/chain-entries.out && { echo "CHAIN STOP: the two entry passes differ outside the cap column"; exit 1; }
  done; echo CHAIN-DONE ;;
*) echo "usage: $0 cells|check|entries1|capital|entries|walk|null|reading|chain"; exit 2 ;;
esac

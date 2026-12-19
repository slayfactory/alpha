#!/bin/bash
# TK-1125 trend filter v6 (kb/task/TK-1125/trend-filter/SPEC-v8.md, Chronicle PS-1428 + amendment PS-1429): glue only, every computation is a Rust command.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-v6 --collect --wait -p MemoryMax=40G bash run_trend_v6.sh <stage>
#   chain [stage names: kstore source_check gate twins e0 walk null shift4 read_v6] = the stages in order (default all but choice and facts)   (one unit, one engine; a failing stage stops the chain; E8b `twins` stops it BEFORE any walk or label)
#   kstore : `alpha-wickfit kstore --from-fills <16 fills> --month A --month B` -> the k42 bars and the g42 tick records of every gate instant (one tape pass)
#   source : `alpha-wickfit source` (EK5 c) -> source.csv, source-fail.txt (the gate reads the list: --price-unknown-syms)
#   gate   : `alpha-wickfit regime --grid v6 --k42 --g42 --price-unknown-syms` per month (87 cells x 8 parts, e1 = 50)
#   twins  : E8b `alpha-wickfit twins` per month (the base fill sets of the v6 gate and the registered v5 gate must be equal, else it stops)
#   e0     : the unfiltered base walked again equals the stored base (rows.f64, m.f64, cells.txt, 16 of 16)
#   walk   : `alpha-wick walk` of every filtered fills file over the base cache (cell ctrl-live)
#   null   : `alpha-wick regimenull` (R1 + R2 draws; R2 is not read by the v6 reading) NPROC parts x NTH threads
#   shift  : `alpha-wick regimecheck --check shift` R4 draws, both months at once
#   read   : the v6 readings of the registered v5 tools (--grid v6): regimelabels, regimer4, regimer4pair (files only; not read before E8b is clean)
#   choice : `alpha-wick regimechoice` (spec § 7; AFTER the coordinator's «reading rule final»), with the four required inputs of amendment A2
#   facts  : the run-facts file (walls, rates, missing.csv counts, source-fail coins)
set -u
R=${R:-/data/tk1125/trend-filter-v6}; R5=${R5:-/data/tk1125/trend-filter}; BIN=${BIN:-$R/bin}
BF=${BF:-$BIN/alpha-wickfit}; BW=${BW:-$BIN/alpha-wick}; TH=${THREADS:-8}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
MONTH_A=${MONTH_A:-2026-10-14:2026-11-13}; MONTH_B=${MONTH_B:-2026-09-14:2026-10-13}
CELLS_SRC=${CELLS_SRC:-/data/tk1125/one-position/cells2.tsv}; K42=${K42:-/data/bars/k42}
SEEDS=${SEEDS:-500}; NPROC=${NPROC:-4}; NTH=${NTH:-2}
mkdir -p $R/logs $R/in
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $R/logs/wall.txt; }
parts() {   # month label fills cache
  for t in r3 r2; do for ph in 0 250 500 750; do
    printf 'A\tA-%s-ph%s\t%s/in/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WA $t $ph $WA $t $ph
    printf 'B\tB-%s-ph%s\t%s/entries/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WB $t $ph $WB $t $ph
  done; done
}
mon() { if [ $1 = A ]; then echo $MONTH_A; else echo $MONTH_B; fi; }
prep() {
  parts | awk -F'\t' '{print $2"\t"$3"\t"$4}' > $R/parts.tsv
  for m in A B; do parts | awk -F'\t' -v m=$m '$1==m {print $2"\t"$3"\t"$4}' > $R/in/parts-$m.tsv; done
  awk -F'\t' '$1=="ctrl-live"' $CELLS_SRC > $R/cells.one; [ "$(wc -l < $R/cells.one)" = 1 ] || { echo "cells: no single ctrl-live row"; exit 1; }
  while IFS=$'\t' read -r label F C; do [ -s $F ] && [ -s $C ] || { echo "missing $F or $C"; exit 1; }; done < $R/parts.tsv
}
fills_args() { awk -F'\t' '{printf "--from-fills %s ", $2}' $R/parts.tsv; }
kstore() {
  s=$(date +%s.%N); $BF kstore $(fills_args) --month $MONTH_A --month $MONTH_B --out $K42 --threads $TH > $R/logs/kstore.json 2> $R/logs/kstore.err; rc=$?; wall kstore $rc $s; tail -n 3 $R/logs/kstore.json $R/logs/kstore.err 2>/dev/null; return $rc
}
source_check() {
  mkdir -p $R/source
  s=$(date +%s.%N); $BF source $(fills_args) --month $MONTH_A --month $MONTH_B --out $R/source --threads $TH > $R/logs/source.json 2> $R/logs/source.err; rc=$?; wall source $rc $s
  echo "source-fail coins: $(grep -c . $R/source/source-fail.txt 2>/dev/null || echo 0)" | tee -a $R/logs/wall.txt; return $rc
}
gate() {
  for m in A B; do
    args=(); while IFS=$'\t' read -r label F C; do args+=(--part "$label=$F"); done < $R/in/parts-$m.tsv
    s=$(date +%s.%N); $BF regime "${args[@]}" --grid v6 --k42 $K42 --g42 $K42 --price-unknown-syms $R/source/source-fail.txt --month $(mon $m) --out $R/regime-$m --threads $TH --e1 50 > $R/logs/regime-$m.json 2> $R/logs/regime-$m.err; rc=$?; wall gate-$m $rc $s
    [ $rc = 0 ] || return 1
  done
}
twins() {   # E8b: per month, the v5 source fills files are the same files as the v6 parts (--part5)
  mkdir -p $R/twins
  for m in A B; do
    args=(); while IFS=$'\t' read -r label F C; do args+=(--part "$label=$F" --part5 "$label=$F"); done < $R/in/parts-$m.tsv
    s=$(date +%s.%N); $BF twins "${args[@]}" --v6 $R/regime-$m --v5 $R5/regime-$m --month $m --out $R/twins > $R/logs/twins-$m.json 2> $R/logs/twins-$m.err; rc=$?; wall twins-$m $rc $s
    [ $rc = 0 ] || { echo "E8b FAILED month $m: $(tail -n 3 $R/logs/twins-$m.err)"; return 1; }
  done
}
e0() {
  ok=0; tot=0; mkdir -p $R/e0; : > $R/logs/e0.txt; s0=$(date +%s.%N)
  while IFS=$'\t' read -r label F C; do
    $BW walk --fills $F --cache $C --cells $CELLS_SRC --out $R/e0/$label --threads $TH > $R/logs/e0-$label.json 2> $R/logs/e0-$label.err
    same=1; for f in rows.f64 m.f64 cells.txt; do cmp -s $R/e0/$label/$f /data/tk1125/one-position/walk/$label/$f || same=0; done
    tot=$((tot+1)); ok=$((ok+same)); echo "E0 $label equal=$same" >> $R/logs/e0.txt
  done < $R/parts.tsv
  echo "E0 equal $ok of $tot parts" | tee -a $R/logs/e0.txt; wall e0 0 $s0
  [ $ok = $tot ] || return 1
}
walk() {
  n=0; s0=$(date +%s.%N)
  while IFS=$'\t' read -r m label F C; do
    fl=$(ls $R/regime-$m/$label/fills-*.tsv | grep -v -e '-r3\.tsv$' -e '-r3b\.tsv$' | paste -sd,); k=$(echo $fl | tr ',' '\n' | wc -l); n=$((n+k))
    s=$(date +%s.%N); $BW walk --fills $fl --cache $C --cells $R/cells.one --out $R/walk/$label --threads $TH > $R/logs/walk-$label.json 2> $R/logs/walk-$label.err; rc=$?
    wall walk-$label-cellwalks=$k $rc $s
    [ $rc = 0 ] || return 1
  done < <(parts)
  echo "CELLWALKS total $n" | tee -a $R/logs/wall.txt; wall walk-all-cellwalks=$n 0 $s0
}
nullpart() {
  IFS=$'\t' read -r m label F C <<< "$1"
  mkdir -p $R/null-in; printf '%s\t%s\t%s\n' $label $F $C > $R/null-in/$label.tsv
  s=$(date +%s.%N); $BW regimenull --parts $R/null-in/$label.tsv --cells $R/cells.one --regime $R/regime-$m --walk $R/walk --out $R/null --pattern both --seeds $SEEDS --seed 7 --threads $NTH > $R/logs/null-$label.json 2> $R/logs/null-$label.err; rc=$?
  wall null-$label-seeds=$SEEDS $rc $s; return $rc
}
null() {
  export -f nullpart wall; export R BW SEEDS NTH TH
  s=$(date +%s.%N); parts | xargs -P $NPROC -d '\n' -I{} bash -c 'nullpart "$1"' _ {}; rc=$?
  wall null-all-nproc=$NPROC $rc $s; [ $rc = 0 ] || return 1
  cat $R/logs/null-*.json | grep -o '"part_draws":[0-9]*' | awk -F: '{d+=$2} END{print "PART-DRAWS total", d}' | tee -a $R/logs/wall.txt
}
shift4() {
  H=$((TH / 2)); s=$(date +%s.%N); pids=()
  for m in A B; do
    $BW regimecheck --check shift --parts $R/in/parts-$m.tsv --cells $R/cells.one --regime $R/regime-$m --out $R/null --threads $H --draws $SEEDS --seed 7 > $R/logs/shift-$m.json 2> $R/logs/shift-$m.err & pids+=($!)
  done
  rc=0; for p in "${pids[@]}"; do wait $p || rc=1; done; wall shift $rc $s; return $rc
}
read_v6() {   # the files of the registered v5 readings on the v6 grid; nothing is read here
  mkdir -p $R/labels $R/r4 $R/a3
  s=$(date +%s.%N); $BW regimelabels --parts $R/parts.tsv --null $R/null --out $R/labels --grid v6 > $R/logs/labels.json 2> $R/logs/labels.err; rc=$?; wall labels $rc $s
  s=$(date +%s.%N); $BW regimer4 --parts $R/parts.tsv --null $R/null --out $R/r4 --grid v6 > $R/logs/r4.json 2> $R/logs/r4.err; rc2=$?; wall r4 $rc2 $s
  s=$(date +%s.%N); $BW regimer4pair --parts $R/parts.tsv --null $R/null --out $R/a3 --grid v6 > $R/logs/pair.json 2> $R/logs/pair.err; rc3=$?; wall r4pair $rc3 $s
  [ $rc = 0 ] && [ $rc2 = 0 ] && [ $rc3 = 0 ]
}
choice() {   # spec § 7 steps 1 - 6a with the four inputs of amendment A2; --v5-null may fall back
  mkdir -p $R/choice
  s=$(date +%s.%N); $BW regimechoice --grid v6 --parts $R/parts.tsv --null $R/null --out $R/choice --gate-a $R/regime-A --gate-b $R/regime-B --twins-a $R/twins/twins-A.csv --twins-b $R/twins/twins-B.csv --v5-null $R5/null > $R/logs/choice.txt 2> $R/logs/choice.err; rc=$?; wall choice $rc $s; tail -n 3 $R/logs/choice.txt
  return $rc
}
prep
case "${1:-}" in
kstore) kstore ;; source) source_check ;; gate) gate ;; twins) twins ;; e0) e0 ;; walk) walk ;; null) null ;; shift) shift4 ;; read) read_v6 ;; choice) choice ;;
chain) shift; sts=${*:-kstore source_check gate twins e0 walk null shift4 read_v6}; T0=$(date +%s.%N); for st in $sts; do $st || { echo "STAGE $st FAILED"; wall chain-$$ 1 $T0; exit 1; }; done; wall chain-$$ 0 $T0 ;;
*) echo "usage: $0 kstore|source|gate|twins|e0|walk|null|shift|read|choice|chain"; exit 2 ;;
esac

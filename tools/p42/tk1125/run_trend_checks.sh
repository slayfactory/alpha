#!/bin/bash
# TK-1125 trend filter: the registered checks E2, E3, E4, E5, E7, r3-short, the per-fill table and the control R4 of amendment A1 (Chronicle PS-1425). Glue only: every computation is a Rust command.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-trend-checks --collect --wait -p MemoryMax=40G -p Nice=19 bash run_trend_checks.sh all
#   stages (each writes its wall to $C/logs/wall.txt): gate2 | r3chk | e2 | e3 | e4 | perfill | e5 | shift | r4 | all
#   gate2 : the gate of both months again with the new binary (e5.csv, e7.csv for all 94 cells); `cmp` of every fills / gate file against the stored regime-A / regime-B
#   r3chk : the comparator gates again (r3short.csv); `cmp` against regime-A-r3 / -r3b
#   e2 e3 e4 perfill : `alpha-wick regimecheck --check ...` per month, the two months at once (THREADS / 2 each)
#   e5    : the gate at the DECISION second (`--dec`) for the picks, walk, regimenull --only, regimelabels into $R/labels-dec
#   shift : R4 draws (`regimecheck --check shift --draws 500`) into the null directory; r4: `alpha-wick regimer4`
set -u
R=${R:-/data/tk1125/trend-filter}; BF=${BF:-$R/bin/alpha-wickfit-checks}; BW=${BW:-$R/bin/alpha-wick-checks}; TH=${THREADS:-8}
WA=${WA:-/data/tk1125/wickwalk}; WB=${WB:-/data/tk1125/r7-month-b/run}
MONTH_A=${MONTH_A:-2026-10-14:2026-11-13}; MONTH_B=${MONTH_B:-2026-09-14:2026-10-13}
CELLS2=${CELLS2:-/data/tk1125/one-position/cells2.tsv}
C=$R/checks; mkdir -p $C/logs $C/in
H=$((TH / 2))
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a=$3 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $C/logs/wall.txt; }
parts() {
  for t in r3 r2; do for ph in 0 250 500 750; do
    printf 'A\tA-%s-ph%s\t%s/in/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WA $t $ph $WA $t $ph
    printf 'B\tB-%s-ph%s\t%s/entries/fills-%s-ph%s.tsv\t%s/cache/%s-ph%s.bin\n' $t $ph $WB $t $ph $WB $t $ph
  done; done
}
mon() { if [ $1 = A ]; then echo $MONTH_A; else echo $MONTH_B; fi; }
# the parts files of the two months (label, fills, cache) and the picks of the first labels run (the month-B pick of each concept; R3b: C1 - C4)
prep() {
  for m in A B; do parts | awk -F'\t' -v m=$m '$1==m {print $2"\t"$3"\t"$4}' > $C/in/parts-$m.tsv; done
  PA=$(awk -F, 'NR>1 {print $2}' $R/labels/split.csv | paste -sd,); PY=$(awk -F, 'NR>1 && $1 ~ /^C[1-4]$/ {print $2}' $R/labels/split.csv | paste -sd,)
  awk -F'\t' '$1=="ctrl-live"' $CELLS2 > $R/cells.one; [ "$(wc -l < $R/cells.one)" = 1 ] || { echo "no single ctrl-live row"; exit 1; }
}
gateargs() { args=(); while IFS=$'\t' read -r label F K; do args+=(--part "$label=$F"); done < $C/in/parts-$1.tsv; }
# cmp every fills / gate file of the new gate output against the stored one: "<n equal> of <n files>"
cmpdirs() {  # new stored suffix-glob
  eq=0; tot=0
  for d in $1/*/; do l=$(basename $d)
    for f in $d/fills-*.tsv $d/gate-*.csv; do tot=$((tot+1)); cmp -s $f $2/$l/$(basename $f) && eq=$((eq+1)); done
  done
  echo "$eq of $tot"
}
gate2() {
  for m in A B; do gateargs $m
    s=$(date +%s.%N); $BF regime "${args[@]}" --month $(mon $m) --out $R/regime2-$m --threads $TH --e1 0 > $C/logs/gate2-$m.json 2> $C/logs/gate2-$m.err; rc=$?; wall gate2-$m $rc $s; [ $rc = 0 ] || return 1
    echo "CMP gate2-$m fills+gate files equal: $(cmpdirs $R/regime2-$m $R/regime-$m)" | tee -a $C/logs/wall.txt
  done
}
r3chk() {
  for m in A B; do gateargs $m
    for mode in r3 r3b; do lst=$PA; [ $mode = r3b ] && lst=$PY
      s=$(date +%s.%N); $BF regime "${args[@]}" --month $(mon $m) --out $R/regime2-$m-$mode --threads $TH --e1 0 --$mode $lst > $C/logs/gate2-$m-$mode.json 2> $C/logs/gate2-$m-$mode.err; rc=$?; wall r3chk-$m-$mode $rc $s; [ $rc = 0 ] || return 1
      eq=0; tot=0
      for d in $R/regime2-$m-$mode/*/; do l=$(basename $d); for f in $d/fills-*-$mode.tsv; do tot=$((tot+1)); cmp -s $f $R/regime-$m-$mode/$l/$(basename $f) && eq=$((eq+1)); done; done
      echo "CMP r3chk-$m-$mode comparator fills equal: $eq of $tot" | tee -a $C/logs/wall.txt
    done
  done
}
# one check on the two months at once
chk() {  # name cells picks draws [extra]
  s=$(date +%s.%N); pids=(); pk=(); [ -n "$3" ] && pk=(--picks "$3")
  for m in A B; do
    $BW regimecheck --check $1 --parts $C/in/parts-$m.tsv --cells $2 --regime $R/regime-$m ${pk[@]+"${pk[@]}"} --out $C/$1-$m --threads $H --draws $4 --seed 7 --floor-q 25 > $C/logs/$1-$m.json 2> $C/logs/$1-$m.err & pids+=($!)
  done
  rc=0; for p in "${pids[@]}"; do wait $p || rc=1; done; wall check-$1 $rc $s; return $rc
}
e2() { chk e2 $R/cells.one "" 3; }
e3() { chk e3 $R/cells.one c3-w30-q95,c5-l12-q95,c8-w240-q70-s1 3; }
e4() { chk e4 $CELLS2 $PA 3; }
perfill() { chk perfill $R/cells.one $PA 3; }
# E5: the labels of the picks when the gate reads the regime at the decision second
e5() {
  for m in A B; do gateargs $m
    s=$(date +%s.%N); $BF regime "${args[@]}" --month $(mon $m) --out $R/regime-dec-$m --threads $TH --e1 0 --dec --only-cells $PA > $C/logs/e5-gate-$m.json 2> $C/logs/e5-gate-$m.err; rc=$?; wall e5-gate-$m $rc $s; [ $rc = 0 ] || return 1
  done
  for m in A B; do
    while IFS=$'\t' read -r label F K; do
      fl=$(ls $R/regime-dec-$m/$label/fills-*.tsv | paste -sd,)
      s=$(date +%s.%N); $BW walk --fills $fl --cache $K --cells $R/cells.one --out $R/walk-dec/$label --threads $TH > $C/logs/e5-walk-$label.json 2> $C/logs/e5-walk-$label.err; rc=$?; wall e5-walk-$label $rc $s; [ $rc = 0 ] || return 1
    done < $C/in/parts-$m.tsv
  done
  s=$(date +%s.%N); : > $C/in/null-pids
  for m in A B; do
    while IFS=$'\t' read -r label F K; do
      printf '%s\t%s\t%s\n' $label $F $K > $C/in/null-$label.tsv
      echo "$m $label"
    done < $C/in/parts-$m.tsv
  done | xargs -P 4 -L 1 bash -c 'm=$0; l=$1; '"$BW"' regimenull --parts '"$C"'/in/null-$l.tsv --cells '"$R"'/cells.one --regime '"$R"'/regime-dec-$m --walk '"$R"'/walk-dec --out '"$R"'/null-dec --pattern both --seeds 500 --seed 7 --threads 2 --only '"$PA"' > '"$C"'/logs/e5-null-$l.json 2> '"$C"'/logs/e5-null-$l.err'
  rc=$?; wall e5-null $rc $s; [ $rc = 0 ] || return 1
  parts | awk -F'\t' '{print $2"\tf\tc"}' > $C/in/parts-labels.tsv
  s=$(date +%s.%N); $BW regimelabels --parts $C/in/parts-labels.tsv --null $R/null-dec --out $R/labels-dec > $C/logs/e5-labels.json 2> $C/logs/e5-labels.err; rc=$?; wall e5-labels $rc $s
}
shift4() {
  s=$(date +%s.%N); pids=()
  for m in A B; do
    $BW regimecheck --check shift --parts $C/in/parts-$m.tsv --cells $R/cells.one --regime $R/regime-$m --out $R/null --threads $H --draws 500 --seed 7 > $C/logs/shift-$m.json 2> $C/logs/shift-$m.err & pids+=($!)
  done
  rc=0; for p in "${pids[@]}"; do wait $p || rc=1; done; wall shift $rc $s; return $rc
}
r4() {
  parts | awk -F'\t' '{print $2"\tf\tc"}' > $C/in/parts-labels.tsv
  s=$(date +%s.%N); $BW regimer4 --parts $C/in/parts-labels.tsv --null $R/null --out $R/r4 > $C/logs/r4.json 2> $C/logs/r4.err; rc=$?; wall r4 $rc $s; return $rc
}
# the small result files into one tarball: r4*.csv at the top, the rest under checks/ (pulled into kb/task/TK-1125/trend-filter/run/)
pack() {
  P=$C/pack; rm -rf $P; mkdir -p $P/checks
  for m in A B; do
    for k in e2 e3 e4 perfill; do cp $C/$k-$m/$k.csv $P/checks/$k-$m.csv; done
    cp $R/regime2-$m/e5.csv $P/checks/e5-$m.csv; cp $R/regime2-$m/e7.csv $P/checks/e7-$m.csv
    for mode in r3 r3b; do cp $R/regime2-$m-$mode/r3short.csv $P/checks/r3short-$m-$mode.csv; done
  done
  cp $R/labels-dec/labels.csv $P/checks/labels-dec.csv; cp $R/labels-dec/by-part.csv $P/checks/labels-dec-by-part.csv
  cp $R/r4/r4.csv $R/r4/r4-by-part.csv $P/; cp $C/logs/wall.txt $P/checks/wall.txt
  tar -C $P -czf $C/pack.tgz . && ls -l $C/pack.tgz
}
prep
case "${1:-}" in
pack) pack ;; gate2) gate2 ;; r3chk) r3chk ;; e2) e2 ;; e3) e3 ;; e4) e4 ;; perfill) perfill ;; e5) e5 ;; shift) shift4 ;; r4) r4 ;;
all) T0=$(date +%s.%N); for st in gate2 r3chk e2 e3 e4 perfill e5 shift4 r4 pack; do $st || echo "STAGE $st FAILED"; done; wall all 0 $T0 ;;
*) echo "usage: $0 gate2|r3chk|e2|e3|e4|perfill|e5|shift|r4|pack|all"; exit 2 ;;
esac

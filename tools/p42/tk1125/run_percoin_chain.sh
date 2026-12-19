#!/bin/bash
# TK-1125 per-coin run (PS-1423 / L-1021, v6): the chain of stages of run_percoin_walks.sh, one engine, glue only (the walker, the fit, the nulls and the labels are Rust, В-339).
# usage (srv): systemd-run --unit=tk1125-percoin-chain --collect -p MemoryMax=40G -p Nice=19 flock /data/p42-engine.lock bash run_percoin_chain.sh <walks|ctrl|fit>
#   walks  capfile P and X, walk A (S, 6 cuts, NS) on the three months, walk G (S, 10 gates) of P on three months and of X on four, E7 (how 3) on every walk
#   ctrl   E1 (the run binary re-walks 2 parts of 2026-10-14 … 2026-11-13: the stored size-lever cells and the stored coin-lever cells equal byte for byte), E2 (S of 2026-09-14 … 2026-10-13 equals R7's stored S)
#   fit    kx P / X, records of every month, fit P (primary) and X (secondary)
#   eq V   per-coin equity and metrics (`alpha-wick equity`) of the test month of V (P: 2026-09-14 … 2026-10-13, X: 2026-10-14 … 2026-11-13), parts r3-ph0 and r2-ph0: walk A cells (S, 6 cuts, NS) and walk G cells (S, 10 gates), on the ORIGINAL fills (the % denominator, G2)
set -eu
R=${R:-/data/tk1125/percoin}; RUN=$R/run; SC=$(dirname "$(readlink -f "$0")")/run_percoin_walks.sh; AW=${AW:-$R/bin/alpha-wick}
M1=2026-07-14_2026-08-13; M2=2026-08-14_2026-09-13; M3=2026-09-14_2026-10-13; MA=2026-10-14_2026-11-13; W=/data/tk1125/wickwalk
PARTS="r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750"
export R AW
wall() { local s=$1 rc=$2; shift 2; echo "WALL chain $* rc=$rc $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$RUN/wall.txt"; return "$rc"; }
T0=$(date +%s.%N)
case "${1:?stage}" in
walks)
  bash "$SC" capfile P; bash "$SC" capfile X
  for m in $M1 $M2 $M3; do bash "$SC" walkA $m; done
  for m in $M1 $M2 $M3; do bash "$SC" walkG P $m; done
  for m in $M1 $M2 $M3 $MA; do bash "$SC" walkG X $m; done
  D=""; for m in $M1 $M2 $M3; do for t in $PARTS; do D="$D${D:+,}$RUN/$m/walkA/$t"; done; done
  for v in P X; do for m in $M1 $M2 $M3 $MA; do [ "$v" = P ] && [ "$m" = $MA ] && continue; for t in $PARTS; do D="$D${D:+,}$RUN/$v/walkG/$m/$t"; done; done; done
  for t in $PARTS; do D="$D,/data/tk1125/size/run/out/$t"; done
  "$AW" percoin how3 --dirs "$D" 2>&1 | tail -5 | tee -a "$RUN/wall.txt" ;;
ctrl)
  C=$RUN/ctrl; mkdir -p "$C"; MAIN=/data/tk1125/size/run; CA="stk-rgk0.25-offw,stk-rgk0.25-offw-scut1-f0.25,stk-rgk0.25-offw-scut1-f0.5,stk-rgk0.25-offw-scut1-f0.75,stk-rgk0.25-offw-scut2-f0.25,stk-rgk0.25-offw-scut2-f0.5,stk-rgk0.25-offw-scut2-f0.75,stk-rgk0.25-offw-natrsz"; CG="stk-rgk0.25-offw,L1,L2,L3,L4,D1,D2,D3,D4,B1,B2"
  mkdir -p "$RUN/$MA/inputs"; awk -F, 'NR==1||$3=="B"' $MAIN/in/cut-caps.csv > "$RUN/$MA/inputs/cut-caps-B.csv"
  for t in r3-ph0 r2-ph0; do
    b=${t%%-*}; K=$(awk -F'\t' -v b="$b" '$1==b{print $2}' $MAIN/in/natr-k.tsv)
    s=$(date +%s.%N); "$AW" walk --fills $W/in/fills-$t.tsv --cache $W/cache/$t.bin --cells "$RUN/cellsA.tsv" --out "$C/e1a-$t" --threads 8 --cut-caps "$RUN/$MA/inputs/cut-caps-B.csv" --natr-k "$K" > /dev/null 2> "$C/e1a-$t.err"; wall "$s" $? E1a "$t" || exit 1
    "$AW" percoin cellcmp --a "$C/e1a-$t" --b "$MAIN/out/$t" --cells "$CA" | tee -a "$RUN/wall.txt"
    s=$(date +%s.%N); "$AW" walk --fills $W/in/fills-$t.tsv --cache $W/cache/$t.bin --cells "$RUN/cellsG.tsv" --coin-cells "$RUN/coin-cellsG.tsv" --out "$C/e1b-$t" --threads 8 > /dev/null 2> "$C/e1b-$t.err"; wall "$s" $? E1b "$t" || exit 1
    "$AW" percoin cellcmp --a "$C/e1b-$t" --b "$W/coin/out/coin-$t" --cells "$CG" | tee -a "$RUN/wall.txt"
  done
  # E3 coin independence: the part r3-ph0 of 2026-10-14 … 2026-11-13 walked with the fills of 3 coins only (the most, the median and the fewest fills), the cache built for them
  F=$W/in/fills-r3-ph0.tsv; IDS=$(awk -F'\t' 'NR==2{for(i=1;i<=NF;i++){if($i=="coin")c=i}} NR>2{n[$c]++} END{for(k in n)print n[k], k}' "$F" | sort -n | awk '{a[NR]=$2} END{printf "%s,%s,%s", a[1], a[int((NR+1)/2)], a[NR]}')
  echo "E3 coin ids (fewest, median, most fills): $IDS" | tee -a "$RUN/wall.txt"
  awk -F'\t' -v ids="$IDS" 'BEGIN{n=split(ids,a,",");for(i=1;i<=n;i++)w[a[i]]=1} NR==1{print;next} NR==2{for(i=1;i<=NF;i++){if($i=="coin")c=i};print;next} ($c in w){print}' "$F" > "$C/e3-fills.tsv"
  "$AW" cache --fills "$C/e3-fills.tsv" --out "$C/e3-cache.bin" --threads 8 > /dev/null 2> "$C/e3-cache.err"
  K=$(awk -F'\t' '$1=="r3"{print $2}' $MAIN/in/natr-k.tsv)
  "$AW" walk --fills "$C/e3-fills.tsv" --cache "$C/e3-cache.bin" --cells "$RUN/cellsA.tsv" --out "$C/e3-walk" --threads 8 --cut-caps "$RUN/$MA/inputs/cut-caps-B.csv" --natr-k "$K" > /dev/null 2> "$C/e3-walk.err"
  "$AW" percoin cellcmp --a "$C/e3-walk" --b "$MAIN/out/r3-ph0" --cells "$CA" --only "$IDS" | tee -a "$RUN/wall.txt"
  # E2: the S cell of the primary test month (walk A) against R7's stored S, 8 of 8 parts
  for t in $PARTS; do "$AW" percoin cellcmp --a "$RUN/$M3/walkA/$t" --b /data/tk1125/r7-month-b/run/walk/$t --cells stk-rgk0.25-offw | tee -a "$RUN/wall.txt"; done ;;
ctrl2)
  # E1a / E3 for the cut cells: the stored size-lever walk used the FULL cut-caps file (the median fallback rows included), the run's own walks use only the coins with a capital in the month before (J7); the controls take the stored file
  C=$RUN/ctrl; MAIN=/data/tk1125/size/run; CA="stk-rgk0.25-offw-scut1-f0.25,stk-rgk0.25-offw-scut1-f0.5,stk-rgk0.25-offw-scut1-f0.75,stk-rgk0.25-offw-scut2-f0.25,stk-rgk0.25-offw-scut2-f0.5,stk-rgk0.25-offw-scut2-f0.75"
  for t in r3-ph0 r2-ph0; do
    b=${t%%-*}; K=$(awk -F'\t' -v b="$b" '$1==b{print $2}' $MAIN/in/natr-k.tsv)
    "$AW" walk --fills $W/in/fills-$t.tsv --cache $W/cache/$t.bin --cells "$RUN/cellsA.tsv" --out "$C/e1a2-$t" --threads 8 --cut-caps $MAIN/in/cut-caps.csv --natr-k "$K" > /dev/null 2> "$C/e1a2-$t.err"
    "$AW" percoin cellcmp --a "$C/e1a2-$t" --b "$MAIN/out/$t" --cells "$CA" | sed "s/^CELLCMP/E1a-cuts CELLCMP/" | tee -a "$RUN/wall.txt"
  done
  IDS=$(grep "^E3 coin ids" "$RUN/wall.txt" | tail -1 | awk '{print $NF}'); K=$(awk -F'\t' '$1=="r3"{print $2}' $MAIN/in/natr-k.tsv)
  "$AW" walk --fills "$C/e3-fills.tsv" --cache "$C/e3-cache.bin" --cells "$RUN/cellsA.tsv" --out "$C/e3-walk2" --threads 8 --cut-caps $MAIN/in/cut-caps.csv --natr-k "$K" > /dev/null 2> "$C/e3-walk2.err"
  "$AW" percoin cellcmp --a "$C/e3-walk2" --b "$MAIN/out/r3-ph0" --cells "$CA" --only "$IDS" | sed "s/^CELLCMP/E3-cuts CELLCMP/" | tee -a "$RUN/wall.txt" ;;
recpar)
  # the records of the 7 (variant, month) pairs, one process per part, 8 processes at a time (the speed lever: a single process used 2 of 8 cores); the per-part files are joined into records-<month>.tsv in part order
  JOBS=$RUN/recpar-jobs.txt; : > "$JOBS"
  for V in P X; do
    case $V in P) MS="$M1 $M2 $M3";; X) MS="$M1 $M2 $M3 $MA";; esac
    mkdir -p "$RUN/$V/records"
    for m in $MS; do for t in $PARTS; do echo "$V $m $t" >> "$JOBS"; done; done
  done
  one() {
    V=$1; M=$2; t=$3; MF=$RUN/$V/records/manifest-$M-$t.tsv
    if [ "$M" = "$MA" ]; then FL=$W/in/fills-$t.tsv; CA=$W/cache/$t.bin; WA=/data/tk1125/size/run/out/$t
    else FL=$RUN/$M/entries/fills-$t.tsv; CA=$RUN/$M/cache/$t.bin; WA=$RUN/$M/walkA/$t; fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$t" "$FL" "$CA" "$WA" "$RUN/$V/walkG/$M/$t" "$RUN/cellsA.tsv" "$RUN/$M/inputs/cut-caps-B.csv" > "$MF"
    "$AW" percoin records --manifest "$MF" --kx "$RUN/$V/kx.tsv" --out "$RUN/$V/records/records-$M-$t.tsv" --threads 2 > "$RUN/$V/records/records-$M-$t.json" 2> "$RUN/$V/records/records-$M-$t.err"
  }
  export -f one; export RUN AW W MA
  s=$(date +%s.%N); xargs -P 8 -L1 bash -c 'one "$@"' _ < "$JOBS"; wall "$s" $? recpar all || exit 1
  for V in P X; do
    case $V in P) MS="$M1 $M2 $M3";; X) MS="$M1 $M2 $M3 $MA";; esac
    for m in $MS; do
      o=$RUN/$V/records/records-$m.tsv; head -1 "$RUN/$V/records/records-$m-r3-ph0.tsv" > "$o"
      for t in $PARTS; do tail -n +2 "$RUN/$V/records/records-$m-$t.tsv" >> "$o"; done
      echo "recpar $V $m: $(wc -l < "$o") lines; $(cat "$RUN/$V/records/records-$m"-*.json | grep -o '"how3_rows_of_S":[0-9]*\|"e6_diff":[0-9]*\|"e6_coin_parts":[0-9]*' | sort | uniq -c | tr '\n' ' ')" | tee -a "$RUN/wall.txt"
    done
  done ;;
fit2)
  bash "$SC" fit P; bash "$SC" fit X ;;
fit)
  bash "$SC" kx P; bash "$SC" kx X
  for m in $M1 $M2 $M3; do bash "$SC" records P $m; done
  bash "$SC" fit P
  for m in $M1 $M2 $M3 $MA; do bash "$SC" records X $m; done
  bash "$SC" fit X ;;
eq)
  V=${2:?P|X}; case "$V" in P) TM=$M3;; X) TM=$MA;; *) exit 2;; esac; mkdir -p "$RUN/$V/eq"
  : > "$RUN/$V/eq/runs-A.tsv"; : > "$RUN/$V/eq/runs-G.tsv"
  for t in r3-ph0 r2-ph0; do
    b=${t%%-*}
    if [ "$TM" = "$MA" ]; then FL=$W/in/fills-$t.tsv; WA=/data/tk1125/size/run/out/$t; else FL=$RUN/$TM/entries/fills-$t.tsv; WA=$RUN/$TM/walkA/$t; fi
    printf '%s\t%s\t0\t%s\t%s\n' "$t" "$b" "$FL" "$WA" >> "$RUN/$V/eq/runs-A.tsv"
    printf '%s\t%s\t0\t%s\t%s\n' "$t" "$b" "$FL" "$RUN/$V/walkG/$TM/$t" >> "$RUN/$V/eq/runs-G.tsv"
  done
  CA="stk-rgk0.25-offw,stk-rgk0.25-offw-scut1-f0.25,stk-rgk0.25-offw-scut1-f0.5,stk-rgk0.25-offw-scut1-f0.75,stk-rgk0.25-offw-scut2-f0.25,stk-rgk0.25-offw-scut2-f0.5,stk-rgk0.25-offw-scut2-f0.75"
  s=$(date +%s.%N); "$AW" equity --runs "$RUN/$V/eq/runs-A.tsv" --cells "$CA" --cells-file "$RUN/cellsA.tsv" --out "$RUN/$V/eq/A" > "$RUN/$V/eq/A.out" 2> "$RUN/$V/eq/A.err"; wall "$s" $? eqA "$V" || true
  s=$(date +%s.%N); "$AW" equity --runs "$RUN/$V/eq/runs-G.tsv" --cells "stk-rgk0.25-offw,L1,L2,L3,L4,D1,D2,D3,D4,B1,B2" --cells-file "$RUN/cellsG.tsv" --out "$RUN/$V/eq/G" > "$RUN/$V/eq/G.out" 2> "$RUN/$V/eq/G.err"; wall "$s" $? eqG "$V" || true ;;
*) echo "stage: walks|ctrl|ctrl2|recpar|fit2|fit|eq"; exit 2 ;;
esac
wall "$T0" 0 "$1 total"

#!/bin/bash
# TK-1125 per-coin run (registered as PS-1423 / L-1021, v6): inputs and walks of the months, glue only (the walker, the cap rewrite, the fit, the nulls and the labels are Rust, В-339).
# Owner words: «задача стояла такая что каждая монета индивидуальна» · «Центр, как сейчас».
# usage (srv, one engine at a time): systemd-run --unit=tk1125-percoin-walks --collect -p MemoryMax=40G -p Nice=19 flock /data/p42-engine.lock bash run_percoin_walks.sh <stage> [args]
# stages (R = /data/tk1125/percoin, run files in $R/run):
#   prep MONTH PREV      capital (pass 1 -> capitals), entry pass 2 with the capital file, tape cache per part, size inputs (cut caps of the coins WITH a capital in PREV only: the median fallback is dropped, J7; K per base from PREV)
#   linkB                the month 2026-09-14 … 2026-10-13: R7's own pass 2 files, capital and caches (the pipeline reproduces R7's pass 1 byte for byte, step 0b)
#   capfile V            the cap rewrite (`alpha-wick percoin capfile`): V = P (primary: fit 07-14, 08-14) or X (secondary: fit 07-14, 08-14, 09-14)
#   walkA MONTH          S + 6 cuts + NS on the month's own fills (cut caps of PREV, K of PREV)
#   walkG V MONTH        S + the 10 gates on the rewritten fills of variant V
# every call prints WALL lines to $R/run/wall.txt. Months are named by their UTC days.
set -u
ST=${1:?stage}; shift
R=${R:-/data/tk1125/percoin}; RUN=$R/run; AW=${AW:-$R/bin/alpha-wick}; WE=${WE:-/data/tk1125/r7-month-b/bin/alpha-wickentry}
TH=${TH:-8}; W=/data/tk1125/wickwalk
M0=2026-06-14_2026-07-13; M1=2026-07-14_2026-08-13; M2=2026-08-14_2026-09-13; M3=2026-09-14_2026-10-13; MA=2026-10-14_2026-11-13
PARTS="r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750"
mkdir -p "$RUN"
wall() { local s=$1 rc=$2; shift 2; echo "WALL $ST $* rc=$rc $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$RUN/wall.txt"; return "$rc"; }
runs_capital() { # MONTH FILLSDIR -> runs-capital.tsv (label base phase fills run_dir)
  local m=$1 d=$2 t b ph; : > "$RUN/$m.runs-capital.tsv"
  for t in $PARTS; do b=${t%%-*}; ph=${t##*-ph}; printf '%s\t%s\t%s\t%s\t-\n' "$t" "$b" "$ph" "$d/fills-$t.tsv" >> "$RUN/$m.runs-capital.tsv"; done
}
case "$ST" in
prep)
  M=${1:?month}; P=${2:?prev}; a=${M%%_*}; b=${M##*_}; D=$R/$M; O=$RUN/$M
  mkdir -p "$O/capital" "$O/entries" "$O/cache" "$O/inputs"
  runs_capital "$M" "$D/entries1"
  s=$(date +%s.%N); "$AW" capital --runs "$RUN/$M.runs-capital.tsv" --out "$O/capital" --windows "$D/ctx/windows.tsv" > "$O/capital.json" 2> "$O/capital.err"; wall "$s" $? capital "$M" || exit 1
  s=$(date +%s.%N); "$WE" run --ctx "$D/ctx" --out "$O/entries" --threads "$TH" --month "$a:$b" --cut-end --caps "$O/capital/capitals.csv" > "$O/entries.json" 2> "$O/entries.err"; wall "$s" $? entries2 "$M" || exit 1
  for f in "$O"/entries/fills-*.tsv; do n=$(basename "$f"); cmp -s <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' "$f") <(awk -F'\t' 'NR>2{$17="";print}' OFS='\t' "$D/entries1/$n") || echo "PASS DIFF $n" | tee -a "$RUN/wall.txt"; done
  for t in $PARTS; do
    s=$(date +%s.%N); "$AW" cache --fills "$O/entries/fills-$t.tsv" --out "$O/cache/$t.bin" --threads "$TH" > "$O/cache-$t.json" 2> "$O/cache-$t.err"; wall "$s" $? cache "$M" "$t" || exit 1
  done
  # PREV's capital and fills: PREV was prepared the same way (entries = pass 2) or is the capital-only month (entries1)
  PC=$RUN/$P/capital/capitals.csv; PF=$RUN/$P/entries; [ -d "$PF" ] || PF=$R/$P/entries1; [ -s "$PC" ] || PC=$R/$P/capital/capitals.csv
  A=""; BF=""; for t in $PARTS; do A="$A${A:+,}$O/entries/fills-$t.tsv"; BF="$BF${BF:+,}${t%%-*}=$PF/fills-$t.tsv"; done
  s=$(date +%s.%N); "$AW" sizeinputs --b-capitals "$PC" --a-fills "$A" --b-fills "$BF" --out "$O/inputs" > "$O/inputs.json" 2> "$O/inputs.err"; wall "$s" $? sizeinputs "$M" || exit 1
  awk -F, 'NR==1||$3=="B"' "$O/inputs/cut-caps.csv" > "$O/inputs/cut-caps-B.csv"
  echo "cut caps $M: $(( $(wc -l < "$O/inputs/cut-caps-B.csv") - 1 )) coins with a capital in $P of $(( $(wc -l < "$O/inputs/cut-caps.csv") - 1 )) (the rest had the median fallback: dropped, J7)" | tee -a "$RUN/wall.txt" ;;
linkB)
  O=$RUN/$M3; B7=/data/tk1125/r7-month-b/run; mkdir -p "$O"
  ln -sfn "$B7/entries" "$O/entries"; ln -sfn "$B7/capital" "$O/capital"; ln -sfn "$B7/cache" "$O/cache"
  ls "$O/entries" | head -2; PC=$RUN/$M2/capital/capitals.csv
  A=""; BF=""; for t in $PARTS; do A="$A${A:+,}$O/entries/fills-$t.tsv"; BF="$BF${BF:+,}${t%%-*}=$RUN/$M2/entries/fills-$t.tsv"; done
  mkdir -p "$O/inputs"; s=$(date +%s.%N); "$AW" sizeinputs --b-capitals "$PC" --a-fills "$A" --b-fills "$BF" --out "$O/inputs" > "$O/inputs.json" 2> "$O/inputs.err"; wall "$s" $? sizeinputs "$M3" || exit 1
  awk -F, 'NR==1||$3=="B"' "$O/inputs/cut-caps.csv" > "$O/inputs/cut-caps-B.csv"
  echo "cut caps $M3: $(( $(wc -l < "$O/inputs/cut-caps-B.csv") - 1 )) coins with a capital in $M2 of $(( $(wc -l < "$O/inputs/cut-caps.csv") - 1 ))" | tee -a "$RUN/wall.txt" ;;
capfile)
  V=${1:?P|X}
  case "$V" in P) FIT="$M1 $M2"; TGT="$M1 $M2 $M3";; X) FIT="$M1 $M2 $M3"; TGT="$M1 $M2 $M3 $MA";; *) echo "V = P|X"; exit 2;; esac
  CAPS=""; for m in $FIT; do CAPS="$CAPS${CAPS:+,}$m=$RUN/$m/capital/capitals.csv"; done
  for m in $TGT; do
    if [ "$m" = "$MA" ]; then IN=$W/in; else IN=$RUN/$m/entries; fi
    mkdir -p "$RUN/$V/fills-$m"; FL=""; for t in $PARTS; do FL="$FL${FL:+,}$IN/fills-$t.tsv"; done
    s=$(date +%s.%N); "$AW" percoin capfile --caps "$CAPS" --fills "$FL" --out "$RUN/$V/fills-$m" > "$RUN/$V/capfile-$m.json" 2> "$RUN/$V/capfile-$m.err"; wall "$s" $? capfile "$V" "$m" || exit 1
  done ;;
walkA)
  M=${1:?month}; O=$RUN/$M
  if [ "$M" = "$MA" ]; then echo "the secondary's S, cuts and NS are the stored size-lever walks ($ /data/tk1125/size/run/out)"; exit 0; fi
  awk -F'\t' 'NR==1||$1 ~ /^stk-rgk0\.25-offw($|-scut|-natrsz$)/' /data/tk1125/size/run/cells-size.tsv > "$RUN/cellsA.tsv"; echo "cellsA: $(grep -vc '^#' "$RUN/cellsA.tsv") cells"
  for t in $PARTS; do
    b=${t%%-*}; K=$(awk -F'\t' -v b="$b" '$1==b{print $2}' "$O/inputs/natr-k.tsv")
    s=$(date +%s.%N); "$AW" walk --fills "$O/entries/fills-$t.tsv" --cache "$O/cache/$t.bin" --cells "$RUN/cellsA.tsv" --out "$O/walkA/$t" --threads "$TH" --cut-caps "$O/inputs/cut-caps-B.csv" --natr-k "$K" > "$O/walkA-$t.json" 2> "$O/walkA-$t.err"; wall "$s" $? walkA "$M" "$t" || exit 1
  done ;;
walkG)
  V=${1:?V}; M=${2:?month}; O=$RUN/$V
  G=$W/coin; OK='^(stk-rgk0\.25-offw|L[1-4]|D[1-4]|B[12])$'
  awk -F'\t' -v ok="$OK" 'NR==1||$1 ~ ok' "$G/cells-coin.tsv" > "$RUN/cellsG.tsv"; awk -F'\t' -v ok="$OK" 'NR==1||$1 ~ ok' "$G/coin-cells.tsv" > "$RUN/coin-cellsG.tsv"
  echo "cellsG: $(grep -vc '^#' "$RUN/cellsG.tsv") cells, coin-cells: $(grep -vc '^#' "$RUN/coin-cellsG.tsv") rows"
  if [ "$M" = "$MA" ]; then CACHE=$W/cache; else CACHE=$RUN/$M/cache; fi
  for t in $PARTS; do
    s=$(date +%s.%N); "$AW" walk --fills "$O/fills-$M/fills-$t.tsv" --cache "$CACHE/$t.bin" --cells "$RUN/cellsG.tsv" --coin-cells "$RUN/coin-cellsG.tsv" --out "$O/walkG/$M/$t" --threads "$TH" > "$O/walkG-$M-$t.json" 2> "$O/walkG-$M-$t.err"; wall "$s" $? walkG "$V" "$M" "$t" || exit 1
  done ;;
*) echo "stage: prep|linkB|capfile|walkA|walkG"; exit 2 ;;
esac
echo "DONE $ST $* $(date -u +%FT%TZ)" | tee -a "$RUN/wall.txt"

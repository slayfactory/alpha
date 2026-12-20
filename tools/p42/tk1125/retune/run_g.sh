#!/usr/bin/env bash
# TK-1125 run G: what the windows our filters threw away would have earned. The 3 centres of run E (s2:3916 / 3917 / 3941) and the 2 live controls (ctrl:0 R3, ctrl:1 R2) on the OPEN tune windows
# (October, November, December 1 - 18), 4 phases, book v3, one run per window class. Tune months only, no stage 3, Feb - Jul unread. Glue only: every computation is `alpha-wickwin` / `alpha-wickentry` (Rust).
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-run-g --collect --wait --pipe -p MemoryMax=40G -p Nice=19 \
#                -E BW=<alpha-wickwin> -E BE=<alpha-wickentry> bash run_g.sh
# Steps: (1) cells file; (2) a DEFAULT context cut with this binary, byte-compared with the stored context (windows.tsv, tk.tsv, rank.tsv, natr/*); (3) the OPEN context cut (floor from every known burst
# once a ladder exists, label `fl_n`); (4) the class split; (5) one `retune run` per class; (6) tables (run_g_tables.py) and the equality of class i against the stored books.
set -u
BW=${BW:?BW: the alpha-wickwin binary}; BE=${BE:?BE: the alpha-wickentry binary}
HERE=$(cd "$(dirname "$0")" && pwd)
R=${R:-/data/tk1125/run-g}; W=${W:-/data/tk1125/win}; IN=$W/in-c18; RANK=$W/watch-c18; STORED_WINS=$W/out-c18-v2
OPEN=${OPEN:-/data/tk1125/open-windows/open}; DEF=${DEF:-/data/tk1125/open-windows/default}
ST=${ST:-/data/tk1125/retune-v3/ctx/one}; RET=${RET:-/data/tk1125/retune}; TH=${THREADS:-8}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
MONTHS="2026-10 2026-11 2026-12"
mkdir -p "$R"; : > "$R/wall.txt"
t() { date +%s.%N; }
wall() { echo "WALL $1 rc=$3 $(awk -v a=$2 -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$R/wall.txt"; }
ms() { python3 -c "import datetime,sys; y,m=map(int,sys.argv[1].split('-')); a=datetime.datetime(y,m,1,tzinfo=datetime.timezone.utc); b=datetime.datetime(y+(m==12),m%12+1,1,tzinfo=datetime.timezone.utc); print(int(a.timestamp()*1000), int(b.timestamp()*1000))" "$1"; }

echo "== (1) cells: ctrl 0, 1 and the three centres of run E (s2 3916, 3917, 3941)"
{ awk -F'\t' 'NR==1 || /^#/ {print}' "$RET/ctrl/cells.tsv"
  awk -F'\t' 'NR>1 && !/^#/ && ($1==0 || $1==1)' "$RET/ctrl/cells.tsv"
  awk -F'\t' 'NR>1 && !/^#/ && ($1==3916 || $1==3917 || $1==3941)' "$RET/s2/cells.tsv"; } > "$R/cells-g.tsv"
echo "cells: $(( $(grep -vc '^#' "$R/cells-g.tsv") - 1 )) rows, sha256 $(sha256sum "$R/cells-g.tsv" | cut -c1-16)" | tee -a "$R/wall.txt"

echo "== (2) a DEFAULT cut of the stored windows with this binary against the stored context (the open-variant code paths must not touch it)"
: > "$R/default-vs-stored.txt"
for ym in $MONTHS; do
  read -r M0 M1 <<< "$(ms $ym)"; out=$R/ctx-default/$ym; rm -rf "$out"; mkdir -p "$out"; s=$(t)
  "$BW" ctx --inputs "$IN" --rank "$RANK" --wins "$STORED_WINS" --day1 2026-12-18 --out "$out" --ms0 "$M0" --ms1 "$M1" --threads "$TH" > "$out.log" 2>&1; rc=$?
  wall "ctx default $ym" "$s" $rc
  nd=0; nf=0
  for f in windows.tsv tk.tsv rank.tsv; do nf=$((nf+1)); cmp -s "$ST/$ym/$f" "$out/$f" || { nd=$((nd+1)); echo "$ym $f DIFFERS" >> "$R/default-vs-stored.txt"; }; done
  for f in "$ST/$ym/natr/"*; do b=$(basename "$f"); nf=$((nf+1)); cmp -s "$f" "$out/natr/$b" || { nd=$((nd+1)); echo "$ym natr/$b DIFFERS or missing" >> "$R/default-vs-stored.txt"; }; done
  extra=$(comm -13 <(ls "$ST/$ym/natr" | sort) <(ls "$out/natr" | sort) | wc -l)
  echo "$ym: files compared $nf (windows.tsv, tk.tsv, rank.tsv, $((nf-3)) natr), differing $nd, natr files not in the stored $extra" | tee -a "$R/default-vs-stored.txt"
  rm -rf "$out/natr"
done

echo "== (3) the OPEN context cut"
for ym in $MONTHS; do
  read -r M0 M1 <<< "$(ms $ym)"; out=$R/ctx-open/$ym; rm -rf "$out"; mkdir -p "$out"; s=$(t)
  "$BW" ctx --inputs "$IN" --rank "$RANK" --wins "$OPEN" --day1 2026-12-18 --out "$out" --ms0 "$M0" --ms1 "$M1" --threads "$TH" > "$out.log" 2>&1; rc=$?
  wall "ctx open $ym" "$s" $rc
  echo "ctx open $ym: $(( $(wc -l < "$out/windows.tsv") - 1 )) windows, $(grep -c 'nan$' "$out/windows.tsv") with a nan floor, $(ls "$out/natr" | wc -l) natr files" | tee -a "$R/wall.txt"
done

echo "== (4) the class split"
python3 -I "$HERE/run_g_split.py" "$R/ctx-open" "$R/ctx-cls" "$ST" | tee "$R/split.out"

echo "== (5) one run per class (the 5 cells x 4 phases x 3 tune blocks, book v3)"
for c in $(awk -F'\t' 'NR>1 && $3>0 {print $1}' "$R/ctx-cls/classes.tsv" | sort -u); do
  o=$R/g-$c; mkdir -p "$o"; s=$(t)
  "$BE" retune run --stage "g-$c" --cells "$R/cells-g.tsv" --ctx-root "$R/ctx-cls/$c" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --out "$o" > "$o/stdout.json" 2> "$o/stderr.log"; rc=$?
  wall "retune run $c" "$s" $rc
  [ $rc -eq 0 ] || { echo "class $c failed, see $o/stderr.log"; tail -3 "$o/stderr.log"; }
done

echo "== (6) tables"
python3 -I "$HERE/run_g_tables.py" "$R" "$R/tables" "$RET/ctrl/book.tsv:0,1" "$RET/s2/book.tsv:3916,3917,3941" | tee "$R/tables.out"

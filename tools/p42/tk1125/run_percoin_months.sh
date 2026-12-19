#!/bin/bash
# TK-1125 per-coin step 0b (counts only, no walk, no dd, no money): the month context and the entry fills of earlier months.
# Owner words: «задача стояла такая что каждая монета индивидуальна». Glue only: the context is the exporter `wick_entry_export.py ctx` (same code as the base month and R7), the entries are `alpha-wickentry run` (Rust).
# usage (srv, under the engine lock, one systemd-run unit):
#   systemd-run --unit=tk1125-percoin-months --property=Nice=19 --property=MemoryMax=14G flock /data/p42-engine.lock bash run_percoin_months.sh FIRST:LAST [FIRST:LAST ...]
# a month = its UTC days, both inclusive, e.g. 2026-08-14:2026-09-13; per month: $R/<FIRST>_<LAST>/{ctx,entries1}; every step's wall -> $R/wall.txt (the lock wait is not inside: the lock is held before this script starts).
set -u
R=${R:-/data/tk1125/percoin}; BIN=${BIN:-/data/tk1125/r7-month-b/bin}; CODE=${CODE:-/data/tk1125/code-r7}; TH=${THREADS:-3}
FIT=/data/tk1125; PY=/data/tk592/venv/bin/python
mkdir -p "$R"
wall() { echo "WALL $1 threads=$TH rc=$2 $(awk -v a="$3" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$R/wall.txt"; }
for m in "$@"; do
  a=${m%%:*}; b=${m##*:}
  ms0="$(date -u -d "$a 00:00:00" +%s)000"
  ms1="$(( $(date -u -d "$b 00:00:00" +%s) + 86400 ))000"
  tag=${a}_${b}; D=$R/$tag
  rm -rf "$D.tmp" && mkdir -p "$D.tmp"
  s=$(date +%s.%N)
  ( cd "$CODE" && env OMP_NUM_THREADS=$TH OPENBLAS_NUM_THREADS=$TH NUMBA_NUM_THREADS=$TH R7_MS0=$ms0 R7_MS1=$ms1 PYTHONPATH="$CODE" \
      $PY wick_entry_export.py ctx $FIT/coin-fit/s1/attrs.npz $FIT/setups/tape/events.npz $FIT/levers/watch/watch.npz $FIT/wick-k1 "$D.tmp/ctx" ) > "$D.tmp/ctx.log" 2>&1; rc=$?
  wall "ctx $tag" $rc $s; cat "$D.tmp/ctx.log"
  [ $rc = 0 ] || { echo "STOP: ctx $tag"; exit 1; }
  s=$(date +%s.%N); mkdir -p "$D.tmp/entries1"
  "$BIN/alpha-wickentry" run --ctx "$D.tmp/ctx" --out "$D.tmp/entries1" --threads $TH --month "$a:$b" --cut-end > "$D.tmp/entries1.json" 2> "$D.tmp/entries1.err"; rc=$?
  wall "entries1 $tag" $rc $s
  [ $rc = 0 ] || { echo "STOP: entries $tag"; exit 1; }
  rm -rf "$D" && mv "$D.tmp" "$D"
  ( cd "$D/ctx" && md5sum windows.tsv tk.tsv rank.tsv ) | tee -a "$R/wall.txt"
done

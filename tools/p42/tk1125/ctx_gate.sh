#!/usr/bin/env bash
# TK-1125 month C: equality gate of `alpha-wickwin ctx` (the Rust port of `wick_entry_export.py ctx`). Glue only: the computation is the Rust binary.
# The A and B contexts cut by the Rust binary from the Rust windows (`alpha-wickwin build` output, stored A / B inputs) against the contexts the Python exporter cut from the STORED frozen / skipped npz (`ctxcmp.sh`): every file byte-identical.
#   flock /data/p42-engine.lock systemd-run --unit=tk1125-ctxgate --collect --wait -p MemoryMax=40G -p Nice=19 -E BIN=<alpha-wickwin> bash ctx_gate.sh
# env: IN (stored A / B inputs), WINS (alpha-wickwin build output of them), REF (dir with A-stored B-stored, the Python contexts), OUT (default /data/tk1125/win/ctx-rs), THREADS
set -u
BIN=${BIN:?BIN: the alpha-wickwin binary}
IN=${IN:-/data/tk1125/win/in-ab}; WINS=${WINS:-/data/tk1125/win/out-ab2}; REF=${REF:-/data/tk1125/win/ctx}
OUT=${OUT:-/data/tk1125/win/ctx-rs}; THREADS=${THREADS:-8}
rm -rf "$OUT"; mkdir -p "$OUT"
rc=0
for m in A B; do
  if [ $m = B ]; then ms="--ms0 1789344000000 --ms1 1791936000000"; else ms="--ms0 1791936000000 --ms1 1794614400000"; fi
  s=$(date +%s.%N)
  # shellcheck disable=SC2086
  "$BIN" ctx --inputs "$IN" --wins "$WINS" --out "$OUT/$m" --day1 2026-11-13 --threads "$THREADS" $ms | tail -1
  echo "WALL ctx $m $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.2f", b-a}') s"
  for f in windows.tsv tk.tsv rank.tsv; do
    if cmp "$REF/$m-stored/$f" "$OUT/$m/$f"; then echo "$m $f byte-identical ($(wc -l < "$OUT/$m/$f") lines)"; else echo "$m $f DIFFERS"; rc=1; fi
  done
  if diff -rq "$REF/$m-stored/natr" "$OUT/$m/natr"; then echo "$m natr/ identical ($(ls "$OUT/$m/natr" | wc -l) files)"; else echo "$m natr/ DIFFERS"; rc=1; fi
done
exit $rc

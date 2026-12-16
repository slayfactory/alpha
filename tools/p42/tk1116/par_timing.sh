#!/bin/bash
# TK-1116: paired timing of two `breakout grid` binaries on the heavy wb sample (the 15 heaviest sampled level sets, 1 cell a set, 8 threads, cap 2 - the `screen_cap_probe.sh` layout "1 8 2"),
# plus the equality of their `screen-cells.tsv` (every set x window x cell x segment). Caller holds the engine lock (exclusive: a timing proof):
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 bash run_locked.sh bash par_timing.sh <binA> <binB> <tools dir> <list dir> <out dir> [rounds, 2]
# <list dir> = a directory with `levels-heavy.txt` and `items.tsv` (the sample of `screen_cap_probe.sh`). Order per round alternates (A B, then B A, ...); one summary line a run.
set -uo pipefail
A=${1:?binA}; B=${2:?binB}; T=${3:?tools dir}; L=${4:?list dir}; OUT=${5:?out dir}; ROUNDS=${6:-2}
mkdir -p "$OUT"
bin_of() { if [ "$1" = A ]; then echo "$A"; else echo "$B"; fi; }
for r in $(seq 1 "$ROUNDS"); do
  if [ $((r % 2)) -eq 1 ]; then ord="A B"; else ord="B A"; fi
  for k in $ord; do
    d="$OUT/r$r-$k"
    rm -rf "$d"
    echo "== round $r binary $k ($(bin_of "$k"))"
    python3 -I "$T/screen_pass.py" --bin "$(bin_of "$k")" --levels "$L/levels-heavy.txt" --items "$L/items.tsv" --out "$d" \
      --windows wb,y08 --cells base --procs 1 --threads 8 --shards 1 --cap-gb 2 2>&1 | grep -E '^(task|SCREEN PASS)' | cut -c1-300
    rm -rf "$d/wb" "$d/y08"
  done
done
for r in $(seq 1 "$ROUNDS"); do
  if cmp -s "$OUT/r$r-A/screen-cells.tsv" "$OUT/r$r-B/screen-cells.tsv"; then
    echo "round $r: screen-cells.tsv equal ($(wc -l < "$OUT/r$r-A/screen-cells.tsv") lines)"
  else
    echo "round $r: screen-cells.tsv DIFFERS"
  fi
done

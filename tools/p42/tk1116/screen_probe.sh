#!/bin/bash
# TK-1116: the screen pass probe under ONE engine-lock hold (run_locked.sh): (1) every line of the list through the grid on the small window n1 (a bad line aborts loudly) = the n1 pass wall;
# (2) the same pass on two monthly windows (y08, wb) for a 1/8 sample of the list in three layouts (procs × threads × shards) to pick the layout of the full pass.
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -E PRIORITY=speed bash run_locked.sh bash screen_probe.sh <bin> <tools dir> <out root>
set -uo pipefail
BIN=${1:?bin}; T=${2:?tools dir}; OUT=${3:?out root}
mkdir -p "$OUT"
python3 -I "$T/screen_levels.py" "$OUT/list" --values "$T/values-398.tsv" || exit 1
awk 'NR%8==1' "$OUT/list/levels.txt" > "$OUT/list/levels-sub.txt"
echo "sample sets: $(wc -l < "$OUT/list/levels-sub.txt")"
echo "== 1. all lines on n1 (procs 1 x threads 7)"
python3 -I "$T/screen_pass.py" --bin "$BIN" --levels "$OUT/list/levels.txt" --items "$OUT/list/items.tsv" --out "$OUT/n1-all" --windows n1 --cells base --procs 1 --threads 7 --shards 1 || exit 1
RSS=${RSS:-3}   # GiB of the largest process, replaced by the measured value after the first layout; a layout whose procs x RSS passes 16 GiB is skipped (the unit's MemoryMax is 20G)
for cfg in "2 4 1" "4 2 2" "8 1 4"; do
  set -- $cfg
  if python3 -c "import sys; sys.exit(0 if $1 * $RSS <= 16 else 1)"; then
    echo "== 2. y08+wb, sample, procs $1 threads $2 shards $3 (RSS assumed $RSS GiB)"
    python3 -I "$T/screen_pass.py" --bin "$BIN" --levels "$OUT/list/levels-sub.txt" --items "$OUT/list/items.tsv" --out "$OUT/sweep-$1-$2-$3" --windows y08,wb --cells base --procs "$1" --threads "$2" --shards "$3" | tee "$OUT/sweep-$1-$2-$3.out" || echo "CONFIG FAILED $cfg"
    r=$(grep -o 'largest process RSS [0-9.]*' "$OUT/sweep-$1-$2-$3.out" | grep -o '[0-9.]*$'); [ -n "$r" ] && RSS=$(python3 -c "print(max($RSS * 0 + $r, 0.1))")
    rm -rf "$OUT/sweep-$1-$2-$3"/y08 "$OUT/sweep-$1-$2-$3"/wb   # the sample's cells.bin and logs are not kept: the summary tables stay
  else
    echo "== 2. SKIPPED procs $1 threads $2 shards $3: $1 x $RSS GiB > 16 GiB"
  fi
done

#!/bin/bash
# TK-1116: tick-cache / thread layout probe on the heavy sets (the 12 tf=15 sets of the sample + 6 heavy others) of the monthly window wb, under ONE engine-lock hold.
#   systemd-run --unit=<own> --collect -p MemoryMax=20G -E PRIORITY=speed bash run_locked.sh bash screen_cap_probe.sh <bin> <tools dir> <out root>
set -uo pipefail
BIN=${1:?bin}; T=${2:?tools dir}; OUT=${3:?out root}
mkdir -p "$OUT"
python3 -I "$T/screen_levels.py" "$OUT/list" --values "$T/values-398.tsv" >/dev/null || exit 1
grep -E '^(L38[4-9]|L39[0-9]|L40[0-9]|L000|L001|V_L-129_both_k1|V_L-129_both_d0.3) ' "$OUT/list/levels.txt" | awk 'NR%2==1' > "$OUT/list/levels-heavy.txt"
echo "heavy sample sets: $(wc -l < "$OUT/list/levels-heavy.txt")"
for cfg in "1 8 2" "1 8 6" "2 4 2"; do
  set -- $cfg
  echo "== wb heavy sample: procs $1 threads $2 cap-gb $3"
  python3 -I "$T/screen_pass.py" --bin "$BIN" --levels "$OUT/list/levels-heavy.txt" --items "$OUT/list/items.tsv" --out "$OUT/cap-$1-$2-$3" --windows wb,y08 --cells base --procs "$1" --threads "$2" --shards 1 --cap-gb "$3" || echo "CONFIG FAILED"
  rm -rf "$OUT/cap-$1-$2-$3"/wb "$OUT/cap-$1-$2-$3"/y08
done

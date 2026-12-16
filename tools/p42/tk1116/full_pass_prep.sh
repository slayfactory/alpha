#!/bin/bash
# TK-1116: the three level lists of the full screen pass (no engine, no lock): main = the 480 of TK-790 / TK-792 + the 46 short lines of the 398 (526), evar = the two base lines (a second e axis), long = the TK-493 long lines (14).
#   bash full_pass_prep.sh <tools dir> <out root>
set -uo pipefail
T=${1:?tools dir}; OUT=${2:?out root}
mkdir -p "$OUT/list"
# LF copies of the values files (a `git archive` on the PC turns the .tsv into CRLF; the readers also strip CR)
tr -d '\r' < "$T/values-398.tsv" > "$OUT/list/values-398.tsv"
tr -d '\r' < "$T/values-398-long.tsv" > "$OUT/list/values-398-long.tsv"
python3 -I "$T/screen_levels.py" "$OUT/list/main" --values "$OUT/list/values-398.tsv" || exit 1
grep -E '^(#|B_)' "$OUT/list/values-398.tsv" > "$OUT/list/evar-values.tsv"
python3 -I "$T/screen_levels.py" "$OUT/list/evar" --no-grid --values "$OUT/list/evar-values.tsv" || exit 1
python3 -I "$T/screen_levels.py" "$OUT/list/long" --no-grid --values "$OUT/list/values-398-long.tsv" || exit 1

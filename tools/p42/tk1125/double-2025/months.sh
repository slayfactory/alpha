#!/bin/bash
# Glue: TK-1125, a label and no mark: version 4, C and B by month under the launch brake (`alpha-rows`' default), the rows of
# `kb/task/TK-1125/dec30.md`, from C's sealed lot tables and the sent orders `beside.sh` made of the sealed lists. Computes
# nothing: `alpha-rows` does. Run only after C's and B's words are pushed.
# usage: months.sh <work>/double <sends dir> <out.tsv>
set -euo pipefail
export LC_ALL=C
[ $# -eq 3 ] || { sed -n 2,5p "$0"; exit 2; }
BIN=${BIN:-/root/tk1125-double-2025/beside-bin}
cat > "$3.rows" <<'ROWS'
version 4: v4 road=4 judge=send
C: d4 life=40 caps=300 room=500 resting=on road=4 judge=send
B: d4 life=40 caps=300 room=500 resting=on beside=pair road=4 judge=send
ROWS
"$BIN/alpha-rows" --threads 3 --extra --blows "$1/v" --rows "$3.rows" "$1/tables" "$2" > "$3" 2> "$3.err" || { tail -5 "$3.err"; exit 1; }
# fall % / risk-reward / $ by row and period (all, then each month), both sides together
awk -F'\t' '$1=="row"' "$3" | wc -l

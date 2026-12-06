#!/bin/bash
# TK-905: fetch only the listed Binance USD-M files (data.binance.vision, sha256 against .CHECKSUM) with the `one` function of /data/p42-premium-dl.sh.
#   bash fetch.sh <tasks file: «SYM premium YYYY-MM-DD» | «SYM fundingRate YYYY-MM»> <OUT>      (srv)
#   premium → $OUT/<SYM>/<SYM>-1m-<day>.zip, funding → $OUT/funding/<SYM>/<SYM>-fundingRate-<month>.zip; not-200 / bad sha → $OUT/log/miss.tsv
set -uo pipefail
TASKS=${1:?tasks}; OUT=${2:?out}; L=$OUT/log; mkdir -p "$L"
eval "$(sed -n '/^one() {/,/; }$/p' /data/p42-premium-dl.sh)"
declare -F one > /dev/null || { echo "no one() in /data/p42-premium-dl.sh"; exit 1; }
export -f one; export OUT L
: > "$L/miss.tsv"
echo "$(date -u +%T) start: $(wc -l < "$TASKS") tasks" | tee -a "$L/run.log"
xargs -a "$TASKS" -P "${PAR:-8}" -L 1 bash -c 'one "$@"' _
echo "$(date -u +%T) zip $(find "$OUT" -name '*.zip' | wc -l), miss $(wc -l < "$L/miss.tsv")" | tee -a "$L/run.log"

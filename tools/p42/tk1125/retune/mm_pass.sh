#!/usr/bin/env bash
# TK-1125 retune run M-MACD, ON SRV (PS-1443 § 7 + amendments PS-1444 - PS-1446): the passes of the list, each: the disk floor, ONE engine pass under the engine lock (macd_pass.sh: the combos' `dump-site` stage,
# the stop rule of the pass wall), the fillstat reduce (`ladder-mm-fillstat`, the lot statistics and the lots closed before the stop arms) and only then the removal of the pass's fills.tsv / positions-all.tsv.
# GLUE ONLY (В-339): every number is the engine or the Rust tables.
#   mm_pass.sh <root> <engine bin> <tables bin> <pass id>...     pass id = M<chunk>-p<phase ms> (cells: <root>/<id>/cells.tsv, written by cells_m_macd.py), C-p<phase> for the cost pass
#   env: MIN_GB (start floor, default 12), MODEL_FIXED / MODEL_ROW (the stop rule: 2 x (fixed + row x rows) s, default 36 / 0.57), MP (macd_pass.sh)
set -u
ROOT=$1; BE=$2; BT=$3; shift 3
HERE=$(cd "$(dirname "$0")" && pwd)
MP=${MP:-$HERE/../macd_pass.sh}
for ID in "$@"; do
  free=$(df --output=avail -BG /data | tail -1 | tr -dc 0-9)
  [ "$free" -ge "${MIN_GB:-12}" ] || { echo "STOP $ID: free ${free} GB < ${MIN_GB:-12}"; exit 4; }
  MODEL_FIXED=${MODEL_FIXED:-36} MODEL_ROW=${MODEL_ROW:-0.57} bash "$MP" "$ROOT" "$BE" "$ID" || exit $?
  D=$ROOT/$ID
  if [ ! -s "$D/out/fillstat.tsv" ]; then
    "$BT" retune ladder-mm-fillstat --pass "$D" --g-s 10 > "$D/fillstat.log" 2>&1 || { echo "FAILED fillstat $ID"; exit 5; }
  fi
  if [ -s "$D/out/risk.tsv" ] && [ -s "$D/out/fillstat.tsv" ]; then
    echo "sizes_before_rm: out $(du -sb "$D/out" | cut -f1) fills $(stat -c %s "$D/out/fills.tsv" 2>/dev/null) positions-all $(stat -c %s "$D/out/positions-all.tsv" 2>/dev/null) macd-shape $(stat -c %s "$D/out/macd-shape.tsv" 2>/dev/null)" >> "$D/pass.log"
    rm -f "$D/out/fills.tsv" "$D/out/positions-all.tsv"
    echo "sizes_after_rm: out $(du -sb "$D/out" | cut -f1) free_gb $(df --output=avail -BG /data | tail -1 | tr -dc 0-9)" >> "$D/pass.log"
  fi
done
echo "mm_pass done: $*"

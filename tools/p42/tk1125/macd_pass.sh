#!/usr/bin/env bash
# TK-1125 MACD exit, runs ON SRV (the pre-registration L-1058, prereg-draft § 8 - 9): the passes of one list, each under the engine lock, one driver pass per (host, stage, phase).
#   macd_pass.sh <root> <bin> <pass id>...      pass id = <host>-p<phase ms>, e.g. H-H-p0 ; the cells of a pass: <root>/<id>/cells.tsv (written by macd_cells.py)
# ONLY_COINS=<comma list> (optional, TK-1125 bar100 coin-out row): the passes read only these coins (`retune run --only`); unset = every coin, as before.
# LOT_DROP_DIR=<dir> (optional, TK-1125 offstop S-part): the pass reads the lot filter <dir>/<pass id>.tsv (`retune run --lot-drop-file`: the lots that are out); unset = no filter, as before.
# A pass whose out/run.json exists is skipped (resume). Output <root>/<id>/out/ (book.tsv, coin3.tsv, run.json, fills.tsv, positions-all.tsv, macd-shape.tsv), <root>/<id>/pass.log (wall, rows, load, RSS - no money).
set -u
ROOT=$1; BIN=$2; shift 2
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
for ID in "$@"; do
  D=$ROOT/$ID; PH=${ID##*-p}
  [ -s "$D/out/run.json" ] && { echo "skip $ID"; continue; }
  ROWS=$(($(wc -l < "$D/cells.tsv") - 1))
  exec 9>/data/p42-engine.lock
  T0=$(date +%s); flock 9; T1=$(date +%s)
  echo "$ID rows=$ROWS cores=$(nproc) load_at_start=$(cut -d' ' -f1-3 /proc/loadavg) waited_for_lock_s=$((T1-T0))" > "$D/pass.log"
  mkdir -p "$D/out"
  "$BIN" retune run --stage dump-site --cells "$D/cells.tsv" --ctx-root /data/tk1125/retune-v3/ctx/one --blocks "$BLOCKS" --phases "$PH" --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 ${ONLY_COINS:+--only "$ONLY_COINS"} ${LOT_DROP_DIR:+--lot-drop-file "$LOT_DROP_DIR/$ID.tsv"} --out "$D/out" > "$D/stdout.json" 2> "$D/stderr.log"
  RC=$?; T2=$(date +%s)
  echo "rc=$RC wall_s=$((T2-T1)) wall_per_row_s=$(awk -v w=$((T2-T1)) -v r=$ROWS 'BEGIN{printf "%.3f", w/r}') load_at_end=$(cut -d' ' -f1-3 /proc/loadavg) fills_bytes=$(stat -c %s "$D/out/fills.tsv" 2>/dev/null) dir_bytes=$(du -sb "$D/out" 2>/dev/null | cut -f1)" >> "$D/pass.log"
  echo "rss_peak_gb=$(grep -o 'rss_peak_gb": [0-9.]*' "$D/out/run.json" 2>/dev/null | head -1 | grep -o '[0-9.]*$')" >> "$D/pass.log"
  flock -u 9; exec 9>&-
  [ "$RC" -eq 0 ] || { echo "FAILED $ID rc=$RC"; exit "$RC"; }
  # the stop rule of the entry (§ 8): a pass over 2 x the model (36 + 0.75 s a row = 325 s for 385 rows) stops the run for a re-plan
  LIM=$(awk -v r="$ROWS" -v m="${MODEL_FIXED:-36}" -v k="${MODEL_ROW:-0.75}" 'BEGIN{printf "%d", 2*(m+k*r)}')
  [ -n "${NO_STOP_RULE:-}" ] || [ $((T2-T1)) -le "$LIM" ] || { echo "SLOW $ID wall=$((T2-T1))s limit=${LIM}s: re-plan" | tee -a "$D/pass.log"; exit 3; }
done
echo done

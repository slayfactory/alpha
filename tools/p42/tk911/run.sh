#!/bin/bash
# TK-911 (SP7 + SP1, prereg PS-1184; klines SP12 / 14 / 16 / 17 / 18, PS-1185; ticks PS-1186 / 1187): spot `.m42` store from the TK-907 klines (read-only) → gate GS → per window bars-ref + levels-dump (spot, cell keys) → join → klines features → tick features → report.
#   BIN=/data/tk908/alpha-tk908-plain.54892559 DONE=<YYYY-MM or empty> systemd-run --unit=tk911 --collect -p MemoryMax=40G -p CPUQuota=400% -p Nice=15 bash /data/tk911/repo/tools/p42/tk911/run.sh
# One engine process at a time (/data/p42-engine.lock); /data/spot is only read.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BIN=${BIN:?BIN — the alpha binary with breakout levels-dump}
DONE=${DONE:-}
PY=/data/tk592/venv/bin/python
ROOT=/data/tk911
KL=/data/spot/klines
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
LV="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 l_days=7 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"
cd "$ROOT" || exit 1
$PY -I "$HERE/spot.py" trades "$ROOT/trades.csv" >> "$LOG" 2>&1 || fail trades
rm -rf "$ROOT/store.new"; $PY -I "$HERE/spot.py" store "$KL" "$ROOT/store.new" 4 "$ROOT/trades.csv" >> "$LOG" 2>&1 || fail store
rm -rf "$ROOT/store"; mv "$ROOT/store.new" "$ROOT/store"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
if [ ! -s "$ROOT/gate-gs.ok" ]; then
  rm -rf "$ROOT/rgate"; P42_T0=2024-12-12 $BIN breakout bars-add --src "$KL" --store "$ROOT/rgate" --threads 4 >> "$LOG" 2>&1 || fail "bars-add gate"
  $PY -I "$HERE/spot.py" gate "$KL" "$ROOT/store" "$ROOT/rgate" >> "$LOG" 2>&1 || fail "gate GS"
  tail -1 "$LOG" > "$ROOT/gate-gs.ok"; rm -rf "$ROOT/rgate"
fi
rm -rf "$ROOT/syms" "$ROOT/lv"; mkdir -p "$ROOT/syms" "$ROOT/lv"
$PY -I "$HERE/spot.py" syms "$ROOT/trades.csv" "$ROOT/syms" >> "$LOG" 2>&1 || fail syms
for f in "$ROOT"/syms/*.syms; do
  w=$(basename "$f" .syms); mkdir -p "$ROOT/lv/$w"
  P42_T0=$(cat "$ROOT/syms/$w.t0") $BIN breakout bars-ref --store "$ROOT/store" --out "$ROOT/lv/$w/cache" --end "$(cat "$ROOT/syms/$w.end")" --symbols "$(cat "$f")" >> "$LOG" 2>&1 || fail "bars-ref $w"
  sets=(); for kv in $LV; do sets+=(--set "$kv"); done
  syms=$(cd "$ROOT/lv/$w/cache" && ls | sed 's/\.b42$//' | paste -sd,)
  [ -n "$syms" ] || { say "window $w: no spot bars"; continue; }
  P42_T0=$(cat "$ROOT/syms/$w.t0") $BIN breakout levels-dump --cache "$ROOT/lv/$w/cache" --symbols "$syms" --side short "${sets[@]}" --out "$ROOT/lv/$w/s30s.csv" --threads 4 >> "$LOG" 2>&1 || fail "dump $w"
  say "window $w: coins $(echo "$syms" | tr , '\n' | wc -l), levels $(( $(wc -l < "$ROOT/lv/$w/s30s.csv") - 1 ))"
done
flock -u 9
$PY -I "$HERE/spot.py" join "$ROOT/trades.csv" "$ROOT/lv" "$ROOT/joined.csv" >> "$LOG" 2>&1 || fail join
$PY -I "$HERE/spot.py" feat "$ROOT/joined.csv" "$ROOT/lv" "$ROOT/feat.csv" >> "$LOG" 2>&1 || fail feat
$PY -I "$HERE/tick.py" feat "$ROOT/feat.csv" "$ROOT/lv" "$ROOT/tickf.csv" 4 >> "$LOG" 2>&1 || fail tick
$PY -I "$HERE/spot.py" report "$ROOT/tickf.csv" "$ROOT/tables.md" $DONE >> "$LOG" 2>&1 || fail report
say "READY"

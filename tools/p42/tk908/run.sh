#!/bin/bash
# TK-908 (H16, PS-1181): level dumps of our engine's detector per window → join → report. No trade run.
#   systemd-run --unit=tk908 --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk908/repo/tools/p42/tk908/run.sh
# One engine process at a time (/data/p42-engine.lock); the forward bot's cache is only read (the traded coins copied to /data/tk908/fwd-cache).
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BIN=${BIN:?BIN — the alpha binary with breakout levels-dump}
PY=/data/tk592/venv/bin/python
ROOT=/data/tk908
LOG=$ROOT/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
mkdir -p "$ROOT/lv" "$ROOT/fwd-cache"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy > 60 min"
LV="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 l_days=7 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"
B4="tf=240 k=2 d=0.8 n_bounce=2 tau=0.2 l_days=7 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"
B4D="tf=240 k=2 d=2.0 n_bounce=2 tau=0.2 l_days=7 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"
W4="tf=240 k=2 d=0.8 n_bounce=2 tau=1.0 l_days=14 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"   # PS-1183
W2="tf=120 k=2 d=0.8 n_bounce=2 tau=0.5 l_days=14 lm=1 lz=1 pp=1 li=1 lr=1 bt=0 pk=0"   # PS-1183
$PY "$HERE/nested.py" syms "$ROOT/syms" >> "$LOG" 2>&1 || fail syms
for s in $(tr , ' ' < "$ROOT/syms/fwd.syms"); do [ -s "$ROOT/fwd-cache/$s.b42" ] || cp /data/tk855/bot/cache/$s.b42 "$ROOT/fwd-cache/" || fail "copy $s"; done
declare -A C=([m01]=/data/p42-tk621/m01/cache [m02]=/data/p42-tk621/m02/cache [m03]=/data/p42-tk621/m03/cache [m04]=/data/p42-tk621/m04/cache
  [m05]=/data/p42-tk621/m05/cache [m06]=/data/p42-tk686/wj/cache [wa]=/data/p42-tk621/wa/cache [wb]=/data/p42-tk621/wb/cache
  [wc]=/data/p42-tk621/wc/cache [n1]=/data/p42-tk621/n1/cache [fwd]=$ROOT/fwd-cache)
for i in 01 02 03 04 05 06 07 08 09 10 11 12; do C[y$i]=/data/tk904/w/y$i/cache; done
dump() {  # <w> <name> <side> <keys>; an existing dump is kept (the binary and the keys are fixed)
  [ -s "$ROOT/lv/$1/$2.csv" ] && return 0
  local sets=() kv; for kv in $4; do sets+=(--set "$kv"); done
  P42_T0=$(cat "$ROOT/syms/$1.t0") $BIN breakout levels-dump --cache "${C[$1]}" --symbols "$(cat "$ROOT/syms/$1.syms")" --side "$3" "${sets[@]}" --out "$ROOT/lv/$1/$2.csv" --threads 4 >> "$LOG" 2>&1 || fail "dump $1 $2"
}
for w in y01 y02 y03 y04 y05 y06 y07 y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd; do
  mkdir -p "$ROOT/lv/$w"
  dump $w g30s short "$LV"; dump $w b4s short "$B4"; dump $w b4l long "$B4"; dump $w b4ds short "$B4D"; dump $w b4dl long "$B4D"
  dump $w g30l long "$LV"; dump $w w4s short "$W4"; dump $w w4l long "$W4"; dump $w w2s short "$W2"; dump $w w2l long "$W2"
  say "dump $w: $(for n in g30s g30l b4s b4l b4ds b4dl w4s w4l w2s w2l; do echo -n "$n $(( $(wc -l < "$ROOT/lv/$w/$n.csv") - 1 )) "; done)"
done
flock -u 9
P42_NUMBA=0 $PY "$HERE/nested.py" join "$ROOT/lv" "$ROOT/trades.csv" >> "$LOG" 2>&1 || fail join
$PY "$HERE/nested.py" report "$ROOT/trades.csv" "$ROOT/tables.md" >> "$LOG" 2>&1 || fail report
say "READY"

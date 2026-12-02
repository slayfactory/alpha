#!/bin/bash
# TK-834 gate (PS-1132 / task item 3): keys off - R2 on the 10 TK-800 windows byte-identical to the base of TK-822.
#   gate.sh <binary>      (on srv; run_r2.sh from tools/p42/tk822 next to this file's code copy in /data/p42-tk834/code)
# Runs run_r2.sh (one engine at a time, waits for other engine units), then cmp short-trades.csv and short-lots.csv per window; prints GATE n/10.
set -u
BIN=$1
OUT=/data/p42-tk834/gate
CODE=/data/p42-tk834/code
TK822_WAIT=1 bash $CODE/run_r2.sh gate "$BIN" "$OUT" /data/p42-tk822/var-r2.txt
ok=0
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  r=1
  for f in short-trades.csv short-lots.csv; do
    cmp -s /data/p42-tk822/base/$w/r2/$f "$OUT/$w/r2/$f" || { echo "DIFF $w $f"; r=0; }
  done
  ok=$((ok + r))
done
echo "GATE $ok/10"

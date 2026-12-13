#!/bin/bash
# TK-1048 R3 fixed point (srv; one engine at a time: run.sh waits for /data/p42-engine.lock and for any other `breakout tick`)
#   systemd-run --unit=tk1048-r3 --collect -p MemoryMax=40G bash /data/tk1048/code/r3loop48.sh "4,13,18,19,17"
# pass N writes /data/tk1048/p/r3_p<N>; xe.csv grows by `xk48.py fix` until no row is added (max 20 passes: more = a written deviation, protocol §11 R3). Binary = the TK-1040 R3 binary.
SEL=${1:-4,13,18,19,17}   # usage: r3loop48.sh "<cell numbers>"
PY=/data/tk592/venv/bin/python
D=/data/tk1048/r3
BIN=/data/tk999/bin/alpha-tk999.65dcbf12
mkdir -p $D
$PY -I /data/tk1048/code/xk48.py make $D "$SEL" >> $D/loop.log 2>&1 || { echo "FAIL make" >> $D/loop.log; exit 1; }
export P42_XE=$D/xe.csv OFFS="x_e25_cn" THREADS=${THREADS:-8}
# G4 smoke slice = the window m02 FIRST (its G-off byte gate against the stored cell stops the pass at once), then the other 13 windows
export WINS="m02 y08 y09 y10 y11 y12 m01 m03 m04 m05 m06 wa wb wc"
# run.sh waits up to 1 h for the lock and fails with «lock busy»: retry (another task's engine run holds it; never run beside it)
runpass() {
  for t in $(seq 1 400); do
    bash /data/tk1048/code/run.sh $BIN $D/cells_r3.txt $1 >> $D/loop.log 2>&1 && return 0
    grep -q "FAIL lock busy" $1/run.log 2>/dev/null || return 1
    echo "$(date -u +%FT%TZ) lock busy, retry $t" >> $D/loop.log
    sleep 30
  done
  return 1
}
for p in $(seq 1 20); do
  echo "$(date -u +%FT%TZ) pass $p start" >> $D/loop.log
  runpass /data/tk1048/p/r3_p$p || { echo "FAIL run $p" >> $D/loop.log; exit 1; }
  out=$($PY -I /data/tk1048/code/xk48.py fix $D "$SEL" /data/tk1048/p/r3_p$p/run 2>&1 | tail -1)
  echo "pass $p fix: $out" >> $D/loop.log
  case "$out" in *"reached: True"*) echo "final=/data/tk1048/p/r3_p$p/run" >> $D/loop.log; exit 0;; esac
done
echo "not converged in 20 passes" >> $D/loop.log

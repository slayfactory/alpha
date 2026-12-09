#!/bin/bash
# TK-968 batch B (re-validation critic R2 / R4): the eat / SR / stall cells read q2 / q2b, so they run apart from the q1-only batch A of d9chain.sh.
# Holds until the part-2 code (U1 raw margin, U3, U7, speed) is deployed (touch /data/tk968/full2/.go-q2) → q2 → q2b (prints the R4 gate: park vs SR
# precision at equal counts on the live-state frames, both years) → cells batch B → engine eng2b ONLY if the gate says yes (else «не проверено движком»).
#   systemd-run --unit=tk968-chainB --collect -p MemoryMax=40G -p CPUQuota=300% -p Nice=12 /bin/bash /data/tk968/code/tk968/d9chainB.sh
set -uo pipefail
C=/data/tk968/code/tk968
PY=/data/tk943/venv/bin/python
F2=/data/tk968/full2
LOG=/data/tk968/chain.log
say() { echo "$(date -u +%FT%TZ) [B] $*" >> "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
step() { [ -e "$F2/.done-$1" ]; }
mark() { touch "$F2/.done-$1"; say "$1 done"; }
export PYTHONPATH=/data/tk968/code/tk955
cd $C || fail "no $C"
step q2 || { say "waiting for the part-2 code (touch $F2/.go-q2)"; while [ ! -e $F2/.go-q2 ]; do sleep 60; done; }
step q2 || { $PY q2.py $F2 $F2/q > $F2/q2.log 2>&1 || fail q2; mark q2; }
step q2b || { $PY q2b.py $F2 $F2/q > $F2/q2b.log 2>&1 || fail q2b; mark q2b; }
# R4 (pending the live critic): batch B goes to the engine only if q2b's gate file says yes; the hold below is the critic's PASS on amendment 13
step cellsB || { say "waiting for the critic's PASS on amendment 13 (touch $F2/.go-cellsB)"; while [ ! -e $F2/.go-cellsB ]; do sleep 60; done; }
if grep -q '^yes' $F2/q/r4-gate.txt 2>/dev/null; then
  step cellsB || { TK968_CELLS=B $PY cells.py $F2 $F2/q /data/tk968/eng2b/x > $F2/cellsB.log 2>&1 || fail cellsB; mark cellsB; }
  step engB || { TK968_ROOT=/data/tk968/eng2b bash $C/run.sh || fail eng2b; mark engB; }
  say CHAIN-B-ENGINE-DONE
else
  say "R4 gate: park does not beat SR in both years (or no gate file) — batch B not run: «не проверено движком: парк не предсказывает съедание лучше простого правила»"
fi

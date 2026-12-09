#!/bin/bash
# TK-968 part-2 smoke (code path only, never a result): the new q1 (fires, desc), q2, q2b and cells (A, B, unbatched) on a COPY of the smoke dir.
#   systemd-run --unit=tk968-h1-smoke --collect -p MemoryMax=20G -p Nice=15 -p CPUQuota=200% bash /data/tk968/h1/code/tk968/smoke_part2.sh <smoke dir> <work dir>
# <smoke dir> = a feature dir (features.tsv, info.jsonl, f/, frames.npz); <work dir> gets q/ (q1 / q2 / q2b outputs), xA, xB, xall and smoke.log.
set -uo pipefail
D=${1:-/data/tk968/smoke-h1}
O=${2:-/data/tk968/smoke-h1/out}
C=$(cd "$(dirname "$0")" && pwd)
PY=/data/tk943/venv/bin/python
export PYTHONPATH=/data/tk968/code/tk955
mkdir -p "$O/q"
LOG=$O/smoke.log
run() { local n=$1; shift; local t0=$(date +%s); "$@" > "$O/$n.log" 2>&1 && echo "ok   $n $(( $(date +%s) - t0 )) s" >> "$LOG" || { echo "FAIL $n" >> "$LOG"; tail -20 "$O/$n.log" >> "$LOG"; exit 1; }; }
: > "$LOG"
run q1fires env TK968_Q1_PASS=fires $PY "$C/q1.py" "$D" "$O/q"
run q1desc env TK968_Q1_PASS=desc $PY "$C/q1.py" "$D" "$O/q"
run q2 $PY "$C/q2.py" "$D" "$O/q"
run q2b $PY "$C/q2b.py" "$D" "$O/q"
run cellsA env TK968_CELLS=A $PY "$C/cells.py" "$D" "$O/q" "$O/xA"
run cellsB env TK968_CELLS=B $PY "$C/cells.py" "$D" "$O/q" "$O/xB"
run cellsAll $PY "$C/cells.py" "$D" "$O/q" "$O/xall"
echo "ALL OK" >> "$LOG"

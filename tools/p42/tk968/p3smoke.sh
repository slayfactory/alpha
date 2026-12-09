#!/bin/bash
# TK-968 P-3 smoke (code path only; never a result — the outputs are discarded, no money is read): the pre-D9 feature dir /data/tk968/full (+ its q1-fires.pkl), two windows
# (y12 of 2025, n1 of 2026), a null of 20 draws. Checks: the gate (c5n byte-equal to /data/tk951 with the new binary), cells3 → engine → stop-be gate → [grid batch] → q3c rows1 → null pass 1 →
# rows2 → null pass 2 → read run end to end. TK968_MIN_EFF=0 opens the gates (the pass path); the default 20 runs the gate-FAIL / skipped-null path.
#   TK968_P3S=/data/tk968/p3smoke systemd-run --unit=tk968-p3smoke --collect -p Nice=15 -p CPUQuota=150% bash /data/tk968/code/p3/tk968/p3smoke.sh
set -uo pipefail
C=${TK968_P3_CODE:-/data/tk968/code/p3/tk968}
PY=/data/tk943/venv/bin/python
S=${TK968_P3S:-/data/tk968/p3smoke}
LOG=$S/smoke.log
export TK968_BIN=/data/tk968/bin/alpha-m968b TK968_MD5=${TK968_MD5:-25d02b90} TK968_W25=y12 TK968_W26=n1 TK968_FWD=0 TK968_SMOKE_W=y12,n1 TK968_SMOKE_NULL=20
export PYTHONPATH=/data/tk968/code/tk955 TK968_INFO=/data/tk968/full/info.jsonl
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
nvar() { [ "$(wc -l < "$1")" -gt 1 ]; }
eng() { local r=$1 s=$2 last; last=$(tail -1 $r/x/cells.txt | cut -d' ' -f1); if nvar $r/x/cells.txt; then TK968_ROOT=$r TK968_SET=$s TK968_LAST=$last bash $C/run.sh || return 1; else say "no variants in $r: skipped"; fi; }
cd "$C" || fail "no $C"
rm -rf $S/eng $S/engg $S/b; mkdir -p $S/eng $S/b
$PY $C/cells3.py /data/tk968/full /data/tk968/full/q $S/eng/x $S/engg/x > $S/eng/cells.log 2>&1 || fail cells
say "cells done: $(head -1 $S/eng/cells.log)"
$PY $C/tight_stop.py /data/tk968/full /data/tk968/full/q $S/eng/tight.md > $S/eng/tight.log 2>&1 || fail tight
LAST=$(tail -1 $S/eng/x/cells.txt | cut -d' ' -f1)
TK968_ROOT=$S/eng TK968_LAST=$LAST bash $C/run.sh || fail eng
$PY $C/q3c.py gate $S/eng $S/b > $S/b/gate.log 2>&1 || fail gate
head -1 $S/b/gate.log | tee -a "$LOG"
if grep -q '"stopbe": true' $S/b/gate.json; then
  LASTG=$(tail -1 $S/engg/x/cells.txt | cut -d' ' -f1)
  TK968_ROOT=$S/engg TK968_LAST=$LASTG bash $C/run.sh || fail engg
fi
$PY $C/q3c.py rows1 $S/eng $S/b > $S/b/rows1.log 2>&1 || fail rows1
tail -4 $S/b/rows1.log | tee -a "$LOG"
eng $S/b/p1/n25 25 || fail p1n25
eng $S/b/p1/n26 26 || fail p1n26
$PY $C/q3c.py rows2 $S/eng $S/b > $S/b/rows2.log 2>&1 || fail rows2
tail -3 $S/b/rows2.log | tee -a "$LOG"
eng $S/b/n25 25 || fail n25
eng $S/b/n26 26 || fail n26
$PY $C/q3c.py read $S/eng $S/b > $S/b/read.log 2>&1 || fail read
tail -4 $S/b/read.log | tee -a "$LOG"
say SMOKE-DONE

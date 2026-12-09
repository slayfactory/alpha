#!/bin/bash
# TK-968 P-3 (amendments 11 / 11a / 11b / 11c, Fable fable-all 3.2 + third pass T2 / T3): the chain of the stop-be (`xbe xbm=1`) and add-on (`x2 x2m=3 x2f=50`) cells. Waits for the main chain's q1
# (fires) and eng2 (the engine lock serialises the rest), then: cells3 → the post-hoc tighter-stop table (frames, no engine) → engine batch eng3 (binary alpha-m968b; the 12 stop-be cells, the
# `vxba` and twin cells, the add-on cells and the add-on grid) → the stop-be GATE (>= 20 effective setups in a cell in both years) → [only on a pass: the stop-be grid batch eng3g] → q3c rows1
# (picks; a null job whose picked cell has < 20 affected setups in either year is skipped) → null pass 1 → rows2 → null pass 2 (b267c) → waits for the critic → q3c read.
#   systemd-run --unit=tk968-p3 --collect -p Nice=15 -p CPUQuota=150% bash /data/tk968/code/p3/tk968/p3chain.sh
# Done steps are skipped on a rerun (marks /data/tk968/eng3/.done-*); log /data/tk968/p3chain.log. `tk968-chain` and the running binary `alpha-m` are not touched.
set -uo pipefail
C=${TK968_P3_CODE:-/data/tk968/code/p3/tk968}
PY=/data/tk943/venv/bin/python
F2=/data/tk968/full2
E3=/data/tk968/eng3
E3G=/data/tk968/eng3g
NB=/data/tk968/b267c
export TK968_BIN=/data/tk968/bin/alpha-m968b
export TK968_MD5=${TK968_MD5:-25d02b90}
export TK968_LOCKWAIT=${TK968_LOCKWAIT:-21600}  # the engine lock may be held by the main chain's batches: wait up to 6 h
LOG=/data/tk968/p3chain.log
say() { echo "$(date -u +%FT%TZ) $*" >> "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
step() { [ -e "$E3/.done-$1" ]; }
mark() { touch "$E3/.done-$1"; say "$1 done"; }
nvar() { [ "$(wc -l < "$1")" -gt 1 ]; }  # a variants file with more than the c5n line
eng() {  # <root> <set> [extra env]: the engine batch of a root; a variants file with only c5n (no null job this year) is not run
  local r=$1 s=$2 last
  last=$(tail -1 $r/x/cells.txt | cut -d' ' -f1)
  if nvar $r/x/cells.txt; then TK968_ROOT=$r TK968_SET=$s TK968_LAST=$last bash $C/run.sh || return 1; else say "no variants in $r/x/cells.txt besides c5n: the engine run is skipped"; fi
}
export PYTHONPATH=/data/tk968/code/tk955
cd "$C" || fail "no $C"
[ -x "$TK968_BIN" ] || fail "no binary $TK968_BIN"
mkdir -p $E3 $NB
say "start; waiting for $F2/.done-q1 and $F2/.done-eng"
while [ ! -e $F2/.done-q1 ] || [ ! -e $F2/.done-eng ]; do sleep 60; done
step cells || { $PY $C/cells3.py $F2 $F2/q $E3/x $E3G/x > $E3/cells.log 2>&1 || fail cells; mark cells; }
# the post-hoc table of the tighter stop after a W fire (frames only, labelled «post-hoc, не движок»)
step tight || { $PY $C/tight_stop.py $F2 $F2/q $E3/tight.md > $E3/tight.log 2>&1 || fail tight; mark tight; }
LAST=$(tail -1 $E3/x/cells.txt | cut -d' ' -f1)
step eng || { TK968_ROOT=$E3 TK968_LAST=$LAST bash $C/run.sh || fail eng3; mark eng; }
# the stop-be gate (Fable T2): the grid 401…490 and the stop-be nulls only if some cell has >= 20 effective setups in BOTH years
step gate || { $PY $C/q3c.py gate $E3 $NB > $E3/gate.log 2>&1 || fail gate; mark gate; }
if grep -q '"stopbe": true' $NB/gate.json; then
  LASTG=$(tail -1 $E3G/x/cells.txt | cut -d' ' -f1)
  step eng3g || { TK968_ROOT=$E3G TK968_LAST=$LASTG bash $C/run.sh || fail eng3g; mark eng3g; }
else
  say "stop-be gate FAIL: the stop-be grid and the stop-be nulls are skipped («мало сделок», mechanism lines in the read)"
fi
# two-pass null (amendment 11b): pass 1 = candidates → the engine → the first N_m effective ones per month are the draw → pass 2 = the draws alone → the engine
step rows1 || { $PY $C/q3c.py rows1 $E3 $NB > $E3/rows1.log 2>&1 || fail rows1; mark rows1; }
step p1n25 || { eng $NB/p1/n25 25 || fail p1n25; mark p1n25; }
step p1n26 || { eng $NB/p1/n26 26 || fail p1n26; mark p1n26; }
step rows2 || { $PY $C/q3c.py rows2 $E3 $NB > $E3/rows2.log 2>&1 || fail rows2; mark rows2; }
step n25 || { eng $NB/n25 25 || fail n25; mark n25; }
step n26 || { eng $NB/n26 26 || fail n26; mark n26; }
say "waiting for the critic's check (touch $E3/.critic-ok)"
while [ ! -e $E3/.critic-ok ]; do sleep 60; done
step read || { TK968_INFO=$F2/info.jsonl $PY $C/q3c.py read $E3 $NB > $E3/read.log 2>&1 || fail read; mark read; }
say P3-DONE

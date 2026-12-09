#!/bin/bash
# TK-968 amendment 10a (critic FIX 1 of PS-1289): the extractor-version control. The NEW extract955.py WITHOUT --nosnap on 12 exact 2026 windows
# (5 engine trades + 5 touches + 2 no-fills, seeded draw), feat.py on them, features vs the stored full2 (cells within eps, printed).
#   systemd-run --unit=tk968-snapwarm-ctl --collect -p Nice=15 -p CPUQuota=100% -p MemoryMax=10G bash /data/tk968/code/sw/tk968/snapwarm_ctl.sh
# Separate from snapwarm.sh on purpose: the running unit reads that script by offset. Marks $ROOT/.done-* (a rerun skips done steps).
set -uo pipefail
ROOT=/data/tk968/snapwarm-ctl
C=/data/tk968/code/sw
PY=/data/tk943/venv/bin/python
LOG=$ROOT/run.log
mkdir -p $ROOT
say() { echo "$(date -u +%FT%TZ) $*" >> "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
step() { [ -e "$ROOT/.done-$1" ]; }
mark() { touch "$ROOT/.done-$1"; say "$1 done"; }
. /root/.chft.env && export CRYPTOHFTDATA_API_KEY
cd $C/tk968 || fail "no $C"
step prep || { $PY snapwarm.py prep /data/tk955/win/meta.jsonl /data/tk955/setups.csv $ROOT --control >> $LOG 2>&1 || fail prep; mark prep; }
step extract || {
  mkdir -p $ROOT/raw
  $PY $C/tk955/extract955.py $ROOT/setups.csv $ROOT/raw $ROOT/win 1 >> $LOG 2>&1 || fail extract
  E=$(grep -c '"status": "error"' $ROOT/win/meta.jsonl); say "extract: $(wc -l < $ROOT/win/meta.jsonl) meta lines, $E errors"
  [ "$E" = 0 ] || fail "extract errors $E"
  mark extract
}
step feat || { $PY feat.py $ROOT/win /data/tk943/out/natr.csv /data/tk931/liq $ROOT/feat 1 >> $LOG 2>&1 || fail feat; mark feat; }
step compare || { $PY snapwarm.py control /data/tk968/full2 $ROOT/feat /data/tk955/win/meta.jsonl $ROOT/win/meta.jsonl $ROOT/report.md >> $LOG 2>&1 || fail compare; mark compare; }
say CONTROL-DONE

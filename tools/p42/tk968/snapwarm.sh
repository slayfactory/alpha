#!/bin/bash
# TK-968 amendment 10 (PS-1289, Fable 968-A): warm vs snapshot-anchored replay of the 366 exact 2026 windows.
#   systemd-run --unit=tk968-snapwarm --collect -p Nice=15 -p CPUQuota=150% -p MemoryMax=20G bash /data/tk968/code/sw/tk968/snapwarm.sh [smoke]
# prep -> extract955.py --nosnap -> feat.py -> annot.py -> snapwarm.py compare; marks $ROOT/.done-* (a rerun skips done steps).
# Code tree on srv: /data/tk968/code/sw/{tk954,tk955,tk968} (copies of the repo's tools/p42/tk95{4,5}, tk968; chft.py / l2.py flattened into tk955).
set -uo pipefail
SMOKE=${1:-}
ROOT=/data/tk968/snapwarm${SMOKE:+-smoke}
C=/data/tk968/code/sw
PY=/data/tk943/venv/bin/python
STORED=/data/tk968/full2
LOG=$ROOT/run.log
mkdir -p $ROOT
say() { echo "$(date -u +%FT%TZ) $*" >> "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
step() { [ -e "$ROOT/.done-$1" ]; }
mark() { touch "$ROOT/.done-$1"; say "$1 done"; }
. /root/.chft.env && export CRYPTOHFTDATA_API_KEY
cd $C/tk968 || fail "no $C"
step prep || { $PY snapwarm.py prep /data/tk955/win/meta.jsonl /data/tk955/setups.csv $ROOT ${SMOKE:+--smoke} >> $LOG 2>&1 || fail prep; mark prep; }
step extract || {
  mkdir -p $ROOT/raw
  $PY $C/tk955/extract955.py $ROOT/setups.csv $ROOT/raw $ROOT/win 2 --nosnap >> $LOG 2>&1 || fail extract
  N=$(wc -l < $ROOT/win/meta.jsonl); E=$(grep -c '"status": "error"' $ROOT/win/meta.jsonl)
  say "extract: $N meta lines, $E errors"
  # amendment 10 critic note: a window the extractor lost (error record) is dropped from both sides and listed in the report header by
  # snapwarm.py compare (find_dropped) — no stop here. (The unit started 09.12 11:37 UTC runs the earlier copy of this script, which fails
  # on an error: after such a stop copy this file to srv and rerun the same systemd-run line, done steps are skipped.)
  [ "$E" = 0 ] || say "extract: $E windows with an error record -> dropped (listed by compare)"
  mark extract
}
step feat || { $PY feat.py $ROOT/win /data/tk943/out/natr.csv /data/tk931/liq $ROOT/feat 2 >> $LOG 2>&1 || fail feat; mark feat; }
step annot || { $PY annot.py $ROOT/win/meta.jsonl $ROOT/feat/info.jsonl >> $LOG 2>&1 || fail annot; mark annot; }
step compare || { $PY snapwarm.py compare $STORED $ROOT/feat $ROOT/win/meta.jsonl $ROOT/report.md >> $LOG 2>&1 || fail compare; mark compare; }
say SNAPWARM-DONE

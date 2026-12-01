#!/usr/bin/env bash
# TK-824: copies tools/p42/tk824/* to srv (/data/p42-tk824/code) and runs a command there.
#   bash tools/p42/tk824/srv.sh 'python3 tables.py'
#   UNIT=decomp bash tools/p42/tk824/srv.sh 'python3 decomp.py'   — longer than a minute: systemd unit tk824-<UNIT>, one core, log <UNIT>.log
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/../../_ssh.sh"
KEY=("${SSH_ID[@]}" -o BatchMode=yes -o ConnectTimeout=15)
D=/data/p42-tk824
tar -C "$HERE" -czf - $(cd "$HERE" && ls) | ssh "${KEY[@]}" root@5.231.25.224 "mkdir -p $D/code && tar -C $D/code -xzf - && sed -i 's/\r\$//' $D/code/*.py $D/code/*.sh"
if [ -n "${UNIT:-}" ]; then
  ssh "${KEY[@]}" root@5.231.25.224 "cd $D/code && systemd-run --unit=tk824-$UNIT -p MemoryMax=40G -p CPUQuota=100% --collect --quiet --working-directory=$D/code bash -c '$* > $D/$UNIT.log 2>&1'"
else
  ssh "${KEY[@]}" root@5.231.25.224 "cd $D/code && $*"
fi

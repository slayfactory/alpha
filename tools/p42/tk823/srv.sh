#!/usr/bin/env bash
# TK-823: копирует скрипты tools/p42/tk823/*.py на srv (/data/p42-tk823/) и выполняет команду там.
#   bash tools/p42/tk823/srv.sh 'python3 phase_a.py'
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/../../_ssh.sh"
KEY=("${SSH_ID[@]}" -o BatchMode=yes -o ConnectTimeout=15)
tar -C "$HERE" -czf - $(cd "$HERE" && ls *.py *.tsv) | ssh "${KEY[@]}" root@5.231.25.224 'mkdir -p /data/p42-tk823 && tar -C /data/p42-tk823 -xzf -'
ssh "${KEY[@]}" root@5.231.25.224 "cd /data/p42-tk823 && $*"

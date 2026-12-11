#!/usr/bin/env bash
# TK-646 / TK-1019: put tools/chron.py on srv (/data/chron/chron.py: the nightly backup unit runs it) and install the backup timer (chron-backup.timer -> Storage Box).
# There is no site and no kb-page unit (TK-1019). The DB (/data/chron/chron.sqlite) is not touched. Run from anywhere: bash tools/chron_deploy.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_ssh.sh"
cd "$(dirname "$0")/.."
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
tar -c tools/chron.py tools/systemd/chron-backup.service tools/systemd/chron-backup.timer | ssh "${KEY[@]}" "$HOST" 'set -e
mkdir -p /data/chron/backup /data/chron/new && tar -x -C /data/chron/new
cmp -s /data/chron/new/tools/chron.py /data/chron/chron.py || { cp /data/chron/new/tools/chron.py /data/chron/chron.py.tmp && mv /data/chron/chron.py.tmp /data/chron/chron.py; }
for u in chron-backup.service chron-backup.timer; do cmp -s /data/chron/new/tools/systemd/$u /etc/systemd/system/$u || { cp /data/chron/new/tools/systemd/$u /etc/systemd/system/$u; systemctl daemon-reload; }; done
rm -rf /data/chron/new
systemctl enable --now chron-backup.timer >/dev/null 2>&1
python3 /data/chron/chron.py stats | head -3'

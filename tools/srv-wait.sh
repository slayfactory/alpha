#!/usr/bin/env bash
# Watchdog on the server: waits for the end of a long job and prints one summary line + the log tail (owner 17.11:
# «давай попробуем сторожа на сервере» — instead of polling srv from the thread, which eats context).
#   tools/srv-wait.sh unit:<unit name>  [minutes, default 240]   — waits until the unit stops being active/activating
#   tools/srv-wait.sh file:<path>       [minutes]                     — waits for a file to appear (for example .../DONE)
# Run from a thread in the background (Bash run_in_background): the loop runs on the server, the thread gets one notification on
# completion. CHECK_HOST=srv (default) | vps. A dropped ssh kills the server loop too — nothing is left hanging.
set -euo pipefail
WHAT="${1:?unit:<имя> | file:<путь>}"
MIN="${2:-240}"
. "$(dirname "${BASH_SOURCE[0]}")/_ssh.sh"
KEY=("${SSH_ID[@]}" -o BatchMode=yes
     -o ConnectTimeout=15 -o ServerAliveInterval=30 -o ServerAliveCountMax=4)
case "${CHECK_HOST:-srv}" in srv) HOST=root@5.231.25.224 ;; vps) HOST=root@13.140.29.171 ;; *) echo "CHECK_HOST: srv|vps"; exit 2 ;; esac
case "$WHAT" in
  unit:*) U="${WHAT#unit:}"
    REMOTE="timeout ${MIN}m bash -c 'while systemctl is-active -q $U || [ \"\$(systemctl is-active $U)\" = activating ]; do sleep 20; done'; rc=\$?
      [ \$rc = 124 ] && echo \"WAIT-TIMEOUT $U ${MIN}m\" || systemctl show $U -p Result -p ExecMainStatus -p ActiveState --value | paste -sd' ' | sed \"s/^/DONE $U /\"
      journalctl -u $U -n 5 --no-pager -o cat 2>/dev/null | cut -c1-300" ;;
  file:*) F="${WHAT#file:}"
    REMOTE="timeout ${MIN}m bash -c 'until [ -e \"$F\" ]; do sleep 20; done' && echo \"DONE file $F\" || echo \"WAIT-TIMEOUT file $F ${MIN}m\"" ;;
  *) echo "unit:<имя> | file:<путь>"; exit 2 ;;
esac
ssh "${KEY[@]}" "$HOST" "$REMOTE"

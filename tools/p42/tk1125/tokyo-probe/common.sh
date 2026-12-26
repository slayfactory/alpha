# TK-1125: paths shared by setup.sh and read.sh.
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
PROBE_SSH=(-i /c/Users/Георгий/.ssh/tokyo_probe -o UserKnownHostsFile=/c/Users/Георгий/.ssh/known_hosts -o StrictHostKeyChecking=accept-new -o ConnectTimeout=15 -o ServerAliveInterval=30)
SRV_BIN=/data/tk1125/tokyo-probe/alpha

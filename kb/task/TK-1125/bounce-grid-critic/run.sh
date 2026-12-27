#!/bin/bash
# sends the scripts to srv and runs one of them there (stored tables only): run.sh <name>
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); . "$D/../../../../tools/_ssh.sh"; H=root@5.231.25.224; O=/data/tk1125/bounce-grid-critic
for f in lib "$1"; do ssh "${SSH_ID[@]}" $H "cat > $O/$f.py" < "$D/$f.py"; done
ssh "${SSH_ID[@]}" $H "systemd-run --unit=tk1125-bgcrit-$1 --collect --wait --pipe -q -p MemoryMax=3G -p CPUQuota=100% python3 $O/$1.py $O 2>&1" | tee "$D/$1.txt" | cut -c1-1500 | tail -${2:-60}

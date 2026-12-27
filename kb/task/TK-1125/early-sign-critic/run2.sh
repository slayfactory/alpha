#!/bin/bash
# run2.sh <name>: the script on both ranges at once (two threads together), stored pieces only
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); . "$D/../../../../tools/_ssh.sh"; H=root@5.231.25.224; O=/data/tk1125/early-sign-critic
tar -cf - -C "$D/../exit-split-critic" lib.py sp.py -C "$D" $(cd "$D" && ls es.py g4.py) "$1.py" | ssh "${SSH_ID[@]}" $H "tar -C $O -xf -"
ssh "${SSH_ID[@]}" $H "for q in fj od; do systemd-run --unit=tk1125-esign-$1-\$q --collect --wait --pipe -q -p MemoryMax=3G -p CPUQuota=100% python3 $O/$1.py $O \$q > /tmp/esign-$1-\$q 2>&1 & done; wait; cat /tmp/esign-$1-fj /tmp/esign-$1-od; rm -f /tmp/esign-$1-fj /tmp/esign-$1-od" | tee "$D/$1.txt"

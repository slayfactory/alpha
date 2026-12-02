#!/bin/bash
# one engine at a time: waits for other tk8* / rv-run* / coord-* units, then runs feat_m02.sh in unit tk845-feat
busy() { systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -v pull | grep -v tk845-feat | grep -q .; }
while busy; do sleep 10; done
systemd-run --unit=tk845-feat -p MemoryMax=40G -p CPUQuota=600% --wait --collect --quiet bash /data/p42-tk845/code/feat_m02.sh 6
date -u +%FT%TZ > /data/p42-tk845/feat/DONE

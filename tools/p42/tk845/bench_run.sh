#!/bin/bash
# TK-845 step 3: the bench driver. One engine at a time: waits for other tk8* units, then runs in unit tk845-bench (7 threads of 8 for the single fits, 3 x 2 threads in parallel).
#   1 lgb 7 thr  2 lgb 7 thr (determinism: same prediction hash)  3 cb 7 thr  4 three parallel lgb 2 thr  5 three parallel cb 2 thr      -> /data/p42-tk845/bench/*.json
IT=${1:-100}; O=/data/p42-tk845/bench; mkdir -p $O; PY=/data/tk592/venv/bin/python; B=/data/p42-tk845/code/bench_lib.py
busy() { systemctl list-units --state=running 'tk8*' 'rv-run*' 'coord-*' --no-legend | grep -v pull | grep -v tk845-bench | grep -q .; }
while busy; do sleep 10; done
cat > $O/job.sh <<J
#!/bin/bash
$PY $B lgb 7 $IT $O/lgb7_a.json > $O/lgb7_a.out 2>&1
$PY $B lgb 7 $IT $O/lgb7_b.json > $O/lgb7_b.out 2>&1
$PY $B cb 7 $IT $O/cb7.json > $O/cb7.out 2>&1
for i in 1 2 3; do $PY $B lgb 2 $IT $O/lgb2_\$i.json > $O/lgb2_\$i.out 2>&1 & done; wait
for i in 1 2 3; do $PY $B cb 2 $IT $O/cb2_\$i.json > $O/cb2_\$i.out 2>&1 & done; wait
J
chmod +x $O/job.sh
systemd-run --unit=tk845-bench -p MemoryMax=40G -p CPUQuota=700% --wait --collect --quiet $O/job.sh
date -u +%FT%TZ > $O/DONE

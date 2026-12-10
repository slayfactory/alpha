#!/bin/bash
# TK-956 (PS-1240 / PS-1242): the chain after the data passes — no step reads a result before its prereg.
#   systemd-run --unit tk956-pipe -p MemoryMax=24G -p CPUQuota=150% -p Nice=15 bash /data/tk956/code/tk956/pipeline.sh
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
C=$R/code/tk956
LOG=$R/pipe.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
wait_unit() { while systemctl is-active --quiet "$1"; do sleep 60; done; }
say "start"
wait_unit tk956-ext; wait_unit tk956-walls
say "pass 1 / 2 done: $(wc -l < $R/walls/days.jsonl) days"
[ -s $R/model/pool.npz ] || $P $C/model.py pool $R/walls $R/model 2 $R/jobs3000.csv >> $LOG 2>&1 || { say "FAIL pool"; exit 1; }
[ -s $R/model/fit.json ] || $P $C/model.py fit $R/model 2 >> $LOG 2>&1 || { say "FAIL fit"; exit 1; }
[ -s $R/model/lomo.json ] || $P $C/model.py lomo $R/model 2 >> $LOG 2>&1 || { say "FAIL lomo"; exit 1; }
say "step 1 models done"
wait_unit tk956-ext2
[ -s $R/apply/fires.csv ] || $P $C/apply.py $R/set/setups.csv $R/setstore $R/model $R/apply 2 >> $LOG 2>&1 || { say "FAIL apply"; exit 1; }
say "step 2 fires: $(wc -l < $R/apply/fires.csv)"
wait_unit tk956-long
[ -s $R/outcome/rows2.csv ] || (cd $C && $P $C/outcome_rows.py $R/outcome/rows2.csv) >> $LOG 2>&1 || { say "FAIL rows2"; exit 1; }
[ -s $R/outcome/res/report.json ] || $P $C/outcome.py $R/outcome/rows2.csv $R/outcome/res >> $LOG 2>&1 || { say "FAIL outcome"; exit 1; }
say "step 3 done; chain done"

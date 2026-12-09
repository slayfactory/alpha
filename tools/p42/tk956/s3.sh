#!/bin/bash
# TK-956 step 3 chain (amendment 09.12, critic S2): decoupled from tk956-ext2 / step 2. Start only after the critic PASS on the amendment.
#   systemd-run --unit tk956-s3 -p MemoryMax=40G -p CPUQuota=250% -p Nice=15 bash /data/tk956/code/tk956/s3.sh
# long mirror (run_long.sh, engine) → rows2 (outcome_rows.py) → outcome.py (models, offline lines, xk.csv / xk0.csv)
# → engine batch x3 (K5N + xk, run_x.sh /data/tk956/x3) → engine batch x0 (K0z + xk, run_x0.sh) → analyze_x.py of both.
# Nothing here reads a result for a decision; the reading follows the prereg rule.
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
C=$R/code/tk956
LOG=$R/s3.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "start"
grep -q "run done" $R/long/run.log 2>/dev/null || bash $C/run_long.sh >> $LOG 2>&1 || { say "FAIL long"; exit 1; }
[ -s $R/outcome/rows2.csv ] || (cd $C && $P $C/outcome_rows.py $R/outcome/rows2.csv) >> $LOG 2>&1 || { say "FAIL rows2"; exit 1; }
[ -s $R/outcome/res/report.json ] || $P $C/outcome.py $R/outcome/rows2.csv $R/outcome/res >> $LOG 2>&1 || { say "FAIL outcome"; exit 1; }
say "step 3 models done"
$P $C/build_x.py - $R/outcome/res/xk.csv $R/x3 >> $LOG 2>&1 || { say "FAIL build x3"; exit 1; }
bash $C/run_x.sh $R/x3 >> $LOG 2>&1 || { say "FAIL engine x3"; exit 1; }
$P $C/build_x.py k0 $R/outcome/res/xk0.csv $R/x0 >> $LOG 2>&1 || { say "FAIL build x0"; exit 1; }
bash $C/run_x0.sh >> $LOG 2>&1 || { say "FAIL engine x0"; exit 1; }
$P $C/analyze_x.py $R/x3 $R/x3/res.json > $R/x3/res.txt 2>> $LOG || { say "FAIL analyze x3"; exit 1; }
$P $C/analyze_x.py $R/x0 $R/x0/res.json > $R/x0/res.txt 2>> $LOG || { say "FAIL analyze x0"; exit 1; }
say "step 3 chain done"

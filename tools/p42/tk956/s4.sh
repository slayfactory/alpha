#!/bin/bash
# TK-956 amendment 4 chain (PS-1272 / PS-1273, critic review 4): candidate run (run_cand.sh) → candidate features (outcome_rows.py, TK956_CAND)
# → outcome.py with the candidates (res4: filed lines + xk0all.csv + k5cal + boost null) → engine batch x0all (K0z + xk, every candidate
# scored; gate c0z == TK-957) → analyze_x.py → cand_keys.py (traded keys outside the candidate set) → report3.py (x3 / x0 / x0all).
#   systemd-run --unit tk956-s4 -p MemoryMax=40G -p CPUQuota=300% -p Nice=15 bash /data/tk956/code/tk956/s4.sh
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
C=$R/code/tk956
LOG=$R/s4.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "start"
grep -q "run done" $R/cand/run.log 2>/dev/null || bash $C/run_cand.sh >> $LOG 2>&1 || { say "FAIL cand"; exit 1; }
[ -s $R/outcome/cand.csv ] || (cd $C && TK956_CAND=$R/cand/run $P $C/outcome_rows.py $R/outcome/cand.csv --no-check --no-long > $R/outcome/cand.log 2>&1) || { say "FAIL cand rows"; exit 1; }
say "cand rows $(( $(wc -l < $R/outcome/cand.csv) - 1 ))"
[ -s $R/outcome/res4/report.json ] || $P $C/outcome.py $R/outcome/rows2.csv $R/outcome/res4 $R/outcome/cand.csv >> $LOG 2>&1 || { say "FAIL outcome"; exit 1; }
$P $C/build_x.py k0 $R/outcome/res4/xk0all.csv $R/x0all >> $LOG 2>&1 || { say "FAIL build x0all"; exit 1; }
bash $C/run_x0.sh $R/x0all >> $LOG 2>&1 || { say "FAIL engine x0all"; exit 1; }
$P $C/analyze_x.py $R/x0all $R/x0all/res.json > $R/x0all/res.txt 2>> $LOG || { say "FAIL analyze x0all"; exit 1; }
$P $C/cand_keys.py $R/x0all $R/cand/run > $R/x0all/cand_keys.txt 2>> $LOG || { say "FAIL cand_keys"; exit 1; }
$P $C/report3.py $R/outcome/res4 $R/x3/res.json $R/x0/res.json $R/outcome/res4/report3.md $R/x0all/res.json > /dev/null 2>> $LOG || { say "FAIL report3"; exit 1; }
say "s4 done"

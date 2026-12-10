#!/bin/bash
# TK-956 step 2b (amendment 15 PS-1312): apply.py sig2b (frame forced at the signal) → build_sig.py → run_x.sh /data/tk956/xs2b. No read.
#   systemd-run --unit tk956-s2bb -p MemoryMax=30G -p CPUQuota=600% -p Nice=10 bash /data/tk956/code/tk956/s2bchain.sh
set -uo pipefail
R=/data/tk956; P=/data/tk943/venv/bin/python; C=$R/code/tk956; LOG=$R/s2b.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "start (2b)"
mkdir -p $R/sig2b
(cd $C && $P apply.py sig2b $R/sig/cands.csv $R/setstore $R/model $R/sig2b 6) >> $LOG 2>&1 || { say "FAIL apply sig2b"; exit 1; }
say "apply sig2b: $(cut -d, -f4 $R/sig2b/sigscores.csv | sort | uniq -c | tr '\n' ' ')"
$P $C/build_sig.py $R/sig/cands.csv $R/sig2b/sigscores.csv $R/xs2b 400 $R/model >> $LOG 2>&1 || { say "FAIL build_sig"; exit 1; }
say "build_sig: $(wc -l < $R/xs2b/cells.txt) cells"
bash $C/run_x.sh $R/xs2b >> $LOG 2>&1 || { say "FAIL run_x"; exit 1; }
say "step 2b batch done"

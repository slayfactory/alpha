#!/bin/bash
# TK-956 step 2 chain (amendments 9 / 9b PS-1286 / PS-1288; started by after_fit.sh once fit.json exists): wait for the setup coin-day
# extraction (tk956-ext2, started by coord-ext2-resume) → apply.py sig → build_sig.py → run_x.sh /data/tk956/xs. No read (read_sig.py is
# run by the executor).
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
C=$R/code/tk956
LOG=$R/s2.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "start"
[ -s $R/model/fit.json ] || { say "FAIL no fit.json"; exit 1; }
while systemctl is-active -q coord-ext2-resume; do sleep 60; done
sleep 30
while systemctl is-active -q tk956-ext2; do sleep 60; done
systemctl is-failed -q tk956-ext2 && { say "FAIL ext2 failed: $(tail -2 $R/ext2.log | tr '\n' ' ')"; exit 1; }
say "ext2 done: $(wc -l < $R/setstore/meta.jsonl) coin-days in meta; $(tail -1 $R/ext2.log)"
$P $C/apply.py sig $R/sig/cands.csv $R/setstore $R/model $R/sig 4 >> $LOG 2>&1 || { say "FAIL apply sig"; exit 1; }
say "apply sig: $(( $(wc -l < $R/sig/sigscores.csv) - 1 )) candidates; status $(cut -d, -f4 $R/sig/sigscores.csv | sort | uniq -c | tr '\n' ' ')"
$P $C/build_sig.py $R/sig/cands.csv $R/sig/sigscores.csv $R/xs >> $LOG 2>&1 || { say "FAIL build_sig"; exit 1; }
say "build_sig: $(wc -l < $R/xs/cells.txt) cells"
bash $C/run_x.sh $R/xs >> $LOG 2>&1 || { say "FAIL run_x"; exit 1; }
say "step 2 batch done"

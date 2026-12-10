#!/bin/bash
R=/data/tk956; P=/data/tk943/venv/bin/python; C=$R/code/tk956; LOG=$R/s2.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "s2b: build_sig rerun (null xk 11000+, engine limit 65535)"
mv $R/xs $R/xs.fail-xk71000
$P $C/build_sig.py $R/sig/cands.csv $R/sig/sigscores.csv $R/xs 400 $R/model >> $LOG 2>&1 || { say "FAIL build_sig"; exit 1; }
say "build_sig: $(wc -l < $R/xs/cells.txt) cells, max xk $(grep -o "xk=[0-9]*" $R/xs/cells.txt | cut -d= -f2 | sort -n | tail -1)"
bash $C/run_x.sh $R/xs >> $LOG 2>&1 || { say "FAIL run_x"; exit 1; }
say "step 2 batch done"

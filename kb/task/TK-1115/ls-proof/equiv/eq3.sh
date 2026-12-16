#!/bin/bash
# the formal guard.py equiv over the deterministic table files of the 16 windows: master's tables (eqold) against the branch binary's cold (eqnew1) and warm (eqnew2) tables.
# xtable.xm (the mapped copy, a derived file whose header holds the mtime of xtable.bin in ns: it differs between two runs of ONE binary) is not a table content file and is not paired.
S=/dev/shm/tk1115eq; OLD=$S/eqold; NEWBIN=/data/tk1115/alpha-ls2-plain; OLDBIN=/data/tk1115/alpha-mst-plain
W="y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd"
F="batch/xbatch.json batch/xmask.bin batch/super/xtable.bin batch/super/xtable.json batch/super/xcols.bin batch/super/xcols.json"
PAIRS=(); for n in eqnew1 eqnew2; do for w in $W; do for f in $F; do PAIRS+=(--pair $OLD/$w/$f $S/$n/$w/$f); done; done; done
export REG_DIR=/data/tk1115/reg-ls; mkdir -p $REG_DIR
python3 /data/tk1115/regtools/guard.py equiv --new $NEWBIN --old $OLDBIN --scope list-rowcache "${PAIRS[@]}" | tee /data/tk1115/equiv-row.json | cut -c1-300
echo "pairs: $(( ${#PAIRS[@]} / 3 ))"

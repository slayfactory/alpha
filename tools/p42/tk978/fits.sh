#!/bin/bash
# TK-978 fits on srv (after the critic's C4 PASS): norm (Gn) → pool → 16 fits (2 lines × 8 sets, 3 at a time, 1 thread each) → score → entries.
# Run inside: systemd-run --unit=tk978-fit -p MemoryMax=24G -p CPUQuota=300% -p Nice=15 --working-directory=/data/tk978/code/tk978 bash fits.sh
set -euo pipefail
P=/data/tk943/venv/bin/python
F=/data/tk978/out/feat
W=/data/tk956/walls
E=/data/tk977/out/eps
O=/data/tk978/fit
mkdir -p $O
[ -f $O/norm.npz ] || $P fit.py norm $F $E $O 3 > $O/norm.log 2>&1
[ -f $O/pool.npz ] || $P fit.py pool $F $W $E $O 3 > $O/pool.log 2>&1
for line in clean full; do for s in W G1 G2 G3 G123 Gn shufC permM; do echo "$line $s"; done; done |
  xargs -P 3 -L 1 bash -c "$P fit.py fit $O \$0 \$1 1 > $O/fit-\$0-\$1.log 2>&1"
$P fit.py score $F $W $E $O /data/tk956/model 3 > $O/score.log 2>&1
$P read978.py ent /data/tk977/out/f $F $W $O 3 > $O/ent.log 2>&1
echo FITS DONE > $O/done

#!/bin/bash
# Glue: TK-1125 fast rows, srv: every table of February - July and 1 October - 18 December, October first. February - July in
# two runs: its four flights at once took 18.8 GB (unit tk1125-dset-capfj), two take under the unit's 14 GB.
set -euo pipefail
W=/dev/shm/tk1125-rows; C3=3:7103:8703; C4=4:8504:8704; C6=6:8506:8706; C8=8:8508:8708
bash $W/dump.sh $W/tables "$C4 $C3 $C6 $C8" oct
bash $W/dump.sh $W/tables "$C4 $C3" fj
bash $W/dump.sh $W/tables "$C6 $C8" fj
echo ALL-DONE

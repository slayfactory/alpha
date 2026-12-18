#!/bin/bash
# TK-1125 P5d: the 8 base-phase runs of `run_wick_p5d.sh` as systemd units, three at a time (srv is shared): r3 = R0's gate cell, r2 = W10s10, phases 0 / 250 / 500 / 750 ms.
# usage: systemd-run --unit=tk1125-p5d-queue --collect bash /data/tk1125/code-p5d/queue_wick_p5d.sh
date +%s > /data/tk1125/wick-p5d/queue-start.txt
printf '%s\n' "r3 0 0.33:0:1:0" "r2 0 10:p15:a0.33@1" "r3 250 0.33:0:1:0" "r2 250 10:p15:a0.33@1" "r3 500 0.33:0:1:0" "r2 500 10:p15:a0.33@1" "r3 750 0.33:0:1:0" "r2 750 10:p15:a0.33@1" |
  xargs -P ${PAR:-3} -L 1 bash -c 'systemd-run --unit=tk1125-p5d-$0-$1 --wait --collect --property=Nice=19 --property=MemoryMax=7G --setenv=ENGINE=$0 --setenv=CELL=$2 --setenv=PHASE=$1 --setenv=TAG=ph$1 bash /data/tk1125/code-p5d/run_wick_p5d.sh'
echo $(( $(date +%s) - $(cat /data/tk1125/wick-p5d/queue-start.txt) )) > /data/tk1125/wick-p5d/queue-wall.txt

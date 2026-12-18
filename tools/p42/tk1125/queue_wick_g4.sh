#!/bin/bash
# TK-1125 G4: the units of `run_wick_g4.sh` as systemd units, ONE at a time with NPROC coins in parallel (srv is shared and at load 7 of 8 when this was written: <= 2 processes): the R2 base at phase 0 first (the blind check), then R0's gate cell (r3) and W10s10 (r2) at phases 0 / 250 / 500 / 750 ms.
# usage: systemd-run --unit=tk1125-g4-queue --collect bash /data/tk1125/code-g4/queue_wick_g4.sh
mkdir -p /data/tk1125/wick-g4
date +%s > /data/tk1125/wick-g4/queue-start.txt
printf '%s\n' "r2base 0" "r3 0" "r2 0" "r3 250" "r2 250" "r3 500" "r2 500" "r3 750" "r2 750" |
  xargs -P ${PAR:-1} -L 1 bash -c 'systemd-run --unit=tk1125-g4-$0-$1 --wait --collect --property=Nice=19 --property=MemoryMax=7G --setenv=ENG=$0 --setenv=PHASE=$1 --setenv=NPROC=${NPROC:-2} bash /data/tk1125/code-g4/run_wick_g4.sh'
echo $(( $(date +%s) - $(cat /data/tk1125/wick-g4/queue-start.txt) )) > /data/tk1125/wick-g4/queue-wall.txt

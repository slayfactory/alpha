#!/bin/bash
# TK-1125 P5b: all of R5's stack cells (the six exits alone and together; names in $STACKFILE) on the fills of ONE base cell at ONE grid phase, month 14.10-13.11.2026, on srv. Thin wrapper of run_wick_p5.sh (the engine, the walker and the 1-s marks are wick_p5.py's).
# usage (8 processes: 2 bases x 4 phases, one worker each):
#   for ph in 0 250 500 750; do
#     systemd-run --unit=tk1125-p5b-r3-$ph --property=Nice=19 --property=MemoryMax=7G --setenv=ENGINE=r3 --setenv=CELL=0.33:0:1:0 --setenv=PHASE=$ph --setenv=TAG=ph$ph bash /data/tk1125/code-p5b/run_wick_p5b.sh
#     systemd-run --unit=tk1125-p5b-r2-$ph --property=Nice=19 --property=MemoryMax=7G --setenv=ENGINE=r2 --setenv=CELL=10:p15:a0.33@1 --setenv=PHASE=$ph --setenv=TAG=ph$ph bash /data/tk1125/code-p5b/run_wick_p5b.sh
#   done
set -e
export CODE=${CODE:-/data/tk1125/code-p5b}
export OUT=${OUT:-/data/tk1125/wick-p5b}
export CAPS=${CAPS:-/data/tk1125/p5b-in/capitals.csv}
export STACK=$(cat ${STACKFILE:-/data/tk1125/p5b-in/stack_names.txt})
export NPROC=${NPROC:-1}
exec bash $CODE/run_wick_p5.sh

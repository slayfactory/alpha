#!/bin/bash
# TK-1125 P5c: the 13 stack cells of R5 that were inert in P5b (stk-stopnat2/4/8, stk-takenat0.5/1/2, stk-rr-nat2-1/2-2/4-1/4-2, stk-mem5/20/80) + 26 check cells that were active (ctrl-live, the stack stop, every other exit family; the file $STACKFILE, 39 names, `wick_p5c_check.py` proves them equal to P5b's)
# on the fills of ONE base cell at ONE grid phase, month 14.10-13.11.2026, on srv, with the walker given the NATR and the centre memory (wick_p5.py, P5c). Thin wrapper of run_wick_p5b.sh.
# usage (8 units at once: 2 bases x 4 phases, one worker each):
#   for ph in 0 250 500 750; do
#     systemd-run --unit=tk1125-p5c-r3-$ph --property=Nice=19 --property=MemoryMax=8G --setenv=ENGINE=r3 --setenv=CELL=0.33:0:1:0 --setenv=PHASE=$ph --setenv=TAG=ph$ph bash /data/tk1125/code-p5c/run_wick_p5c.sh
#     systemd-run --unit=tk1125-p5c-r2-$ph --property=Nice=19 --property=MemoryMax=8G --setenv=ENGINE=r2 --setenv=CELL=10:p15:a0.33@1 --setenv=PHASE=$ph --setenv=TAG=ph$ph bash /data/tk1125/code-p5c/run_wick_p5c.sh
#   done
set -e
export CODE=${CODE:-/data/tk1125/code-p5c}
export OUT=${OUT:-/data/tk1125/wick-p5c}
export CAPS=${CAPS:-/data/tk1125/p5c-in/capitals.csv}
export STACKFILE=${STACKFILE:-/data/tk1125/p5c-in/stack_names.txt}
export NPROC=${NPROC:-1}
exec bash $CODE/run_wick_p5b.sh

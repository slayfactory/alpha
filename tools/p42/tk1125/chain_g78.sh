#!/bin/bash
# TK-1125 gap rows 7-8: one grid phase, the engine cells then the R2-engine cap cells, one process, into /data/tk1125/wick-g78. usage: PHASE=<ms> systemd-run --unit=tk1125-g78-chain-<ms> --property=Nice=19 --property=MemoryMax=40G --setenv=PHASE=<ms> bash chain_g78.sh
set -e
export PHASE=${PHASE:-0} NPROC=1 OUT=${OUT:-/data/tk1125/wick-g78}
cd /data/tk1125/code-g78
MODE=eng bash run_wick_g78.sh
MODE=r2 bash run_wick_g78.sh

#!/bin/bash
# TK-1115 LS equivalence probe, OLD side: master's binary builds the 16 windows' tables from phase 1's own stream as a list (no cache, no lean: master has neither)
B=/data/tk1115/code-ls/tools/p42/tk1115/build_set.sh; OLDBIN=/data/tk1115/alpha-mst-plain
L=/data/tk1115ll/dump16/lists; REF=/data/tk1115/sets/u16
export SETS_ROOT=/dev/shm/tk1115eq NO_LOCK=1 WIN_PAR=2 ENGINE_LOCK_SH=/data/tk1107c/code/tk1054/engine-lock.sh
mkdir -p $SETS_ROOT; s0=$(date +%s)
SIGLIST=$L THREADS=8 bash $B $OLDBIN eqold $REF/variants.txt > $SETS_ROOT/eqold.build.log 2>&1; echo "eqold rc=$? wall $(( $(date +%s)-s0 )) s"
grep -E "list rows|WARN|FAIL" $SETS_ROOT/eqold.build.log | cut -c1-200
echo EQ1-DONE

#!/bin/bash
# TK-979 batch: v2.py run on every tick-store coin (≤ 3 processes) → /data/tk979/out/<SYM>.npz; then the reader.
# usage: run_all.sh <syms file> <out dir>   (every X of v2.py XS is detected in one pass; X* is chosen in read.py)
cd /data/tk979/code/tools/p42/tk979
SY=${1:-/data/tk979/syms.txt}; OUT=${2:-/data/tk979/out}
mkdir -p $OUT
xargs -a $SY -P 3 -I{} sh -c "[ -f $OUT/{}.npz ] || /data/tk592/venv/bin/python v2.py run {} $OUT >> $OUT.log 2>&1 || echo FAIL {} >> $OUT.log"
echo ALLDONE >> $OUT.log

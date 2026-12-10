#!/bin/bash
# TK-979 event pass (amendment 3 = PS-1330): ev.py run on every coin (≤ 3 processes) → /data/tk979/ev/<SYM>.npz + tape/; waits for the
# 4-ms batch and its reads (one engine at a time on srv). usage: ev_all.sh [syms file] [out dir]
cd /data/tk979/code/tools/p42/tk979
SY=${1:-/data/tk979/syms.txt}; OUT=${2:-/data/tk979/ev}
until grep -q ALLDONE /data/tk979/out2.log; do sleep 120; done
while systemctl is-active -q tk979-run2 || systemctl is-active -q tk979-read2; do sleep 60; done
mkdir -p $OUT/tape
echo "$(date -u +%FT%T) start" >> $OUT.log
xargs -a $SY -P 3 -I{} sh -c "[ -f $OUT/{}.npz ] || /data/tk592/venv/bin/python ev.py run {} $OUT >> $OUT.log 2>&1 || echo FAIL {} >> $OUT.log"
echo ALLDONE >> $OUT.log

#!/bin/bash
# TK-979 sizing (no outcome): V2 events per month × Z × NATR bucket on every tick-store coin.
cd /data/tk979/code/tools/p42/tk979
xargs -a /data/tk979/syms.txt -P 3 -I{} sh -c "/data/tk592/venv/bin/python v2.py count {} /data/tk979/cnt 2>>/data/tk979/cnt.err || echo FAIL {} >> /data/tk979/cnt.err"
echo ALLDONE > /data/tk979/cnt.done

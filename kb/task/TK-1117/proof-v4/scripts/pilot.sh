#!/bin/bash
# TK-1117 proof v4 pilot: 3 coin-wide + 3 day-wide + 2 planted, 300 draws, 4 workers (warms the `$IN` export cache of the sets once before the main run fans out)
B=/data/tk1117/calib-v4
GATE_MIN_GIB=12 MEM_GB=16 bash $B/gate_run.sh tk1117-v4-pilot $B/pilot SET=u16 NOISE=coin,day FAMILIES=1 K=3 YIELD=0 PLANTS="0.10:1 0.20:1" WORKERS=4 CHUNK=4 DRAWS=300 V4_STATS=1 COMPANION=/data/tk1117/calib-v3/main/family-ledger.jsonl

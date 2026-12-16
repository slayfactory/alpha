#!/bin/bash
# TK-1117 proof v4, the main run: 30 coin-wide + 30 day-wide noise features, 6 planted (corr 0.10 / 0.20 x seeds 1-3), 2000 draws, 8 workers x 1 thread, the engine lock per chunk of 22 runs
B=/data/tk1117/calib-v4
GATE_MIN_GIB=12 MEM_GB=20 bash $B/gate_run.sh tk1117-v4-main $B/main SET=u16 NOISE=coin,day FAMILIES=1 K=30 YIELD=0 PLANTS="0.10:1 0.10:2 0.10:3 0.20:1 0.20:2 0.20:3" WORKERS=8 CHUNK=22 DRAWS=2000 V4_STATS=1 COMPANION=/data/tk1117/calib-v3/main/family-ledger.jsonl IID_LEDGER=/data/tk1117/calib/family-ledger.jsonl

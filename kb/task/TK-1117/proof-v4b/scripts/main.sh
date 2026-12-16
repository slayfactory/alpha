#!/bin/bash
# TK-1117 proof v4b, the main run: 60 NEW day-wide noise features (families calib-cd2, calib-cd3; seeds 40001-40030 / 41001-41030, clear of 7001-7030, 9001-9030 and 10001-20003) + the ref_net dump job, 2000 draws,
# 8 workers x 1 thread, the engine lock per chunk of 22 runs (the same lever as proof v4: 624 s for 66 runs)
B=/data/tk1117/calib-v4b
CMD=/data/tk1117/code7/tools/p42/tk1115/family_calib.sh GATE_MIN_GIB=12 MEM_GB=20 bash $B/gate_run.sh tk1117-v4b-main $B/main SET=u16 NOISE=day FAM_FROM=2 FAMILIES=2 K=30 SEED_SHIFT=30000 YIELD=0 NO_PLANTED=1 DUMPREF=1 WORKERS=8 CHUNK=22 DRAWS=2000 V4B_STATS=1 PRIOR_LEDGER=/data/tk1117/calib-v4/main/family-ledger.jsonl

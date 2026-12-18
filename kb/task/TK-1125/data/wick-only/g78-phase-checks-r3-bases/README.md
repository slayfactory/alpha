# TK-1125 gap rows 7-8 — the +0 choices at four grid phases, R3's cap on R2's W60 base and on P8's W120 cell (executor, 18.12.2026) — STATE FILE, NOT THE RESULT YET

**State at the context cut (18.12 ~10:55 UTC): code written and committed, the full runs are on srv, tables not yet made. Resume from here.**

Brief owner words: «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»

## What exists
- Code (branch `t3/tk1125-gap-rows-7-8-phase-checks`, `tools/p42/tk1125/`): `wick_g78.py` (P7 engine: E1's four rules stop4d / stop1d / tstop_a0_b0.25 / ttakeI4V, R3's caps ungated 6 / 4 / 2 ± re-entry, R4's reln_30 cut 7.158 as a derived cell of L0, controls L0 / L1), `wick_r2_kernel.py` + `wick_r2.py` (R3's cap in the R2 grid engine, `W:floor:gate:cN`, cap 0 = the stored cells), `run_wick_g78.sh`, `chain_g78.sh`, `wick_g78_agg.py` (tables stage; its docstring holds every definition and reading rule, written before any number), `test_wick_g78.py` (7 tests; 6 passed on the smoke, the 7th fixed afterwards).
- Already run elsewhere and re-read from the stored files (no new engine run): E2's frozen centre (P7 `wick-p7/`), R3's caps on R0's gate cell (P7b), R6's top 20 / 3 h (P9), the W120 cell (P8), L0 / L1 (P1).
- srv `/data/tk1125/code-g78` (the code copy), runs `/data/tk1125/wick-g78/run-grid-g78-ph{0,250,500,750}.npz` (engine cells, 14 each) and `run-grid-g78r2ph{...}.npz` (R2-engine cells, 8 each), logs `/data/tk1125/wick-g78/logs/`, units `tk1125-g78-chain-{0,250,500,750}` (one process each, engine then R2). Smoke on 4 coins at +250: `/data/tk1125/wick-g78-smoke`, aggregator smoke `/data/tk1125/g78-agg-smoke`.

## Next
1. Wait for `WALL g78 r2 phase <ph>` x4 in `/data/tk1125/wick-g78/logs/wall.txt`.
2. Tables: `cd /data/tk1125/code-g78; PYTHONPATH=. NUMBA_CACHE_DIR=/data/tk1125/numba-g78 /data/tk592/venv/bin/python wick_g78_agg.py /data/tk1125/wick-g78 /data/tk1125/wick-p7 /data/tk1125/wick-p7b /data/tk1125/wick-p9 /data/tk1125/wick-p8 /data/tk1125/wick-p1r2 /data/tk1125/g78-root /data/tk1125/g78-agg 3` (systemd-run, ~20 min); copy `g78-agg/*` and `wick-g78/run-grid-*.npz` (to `runs/`) and `logs/` here.
3. Pytest on srv (`test_wick_g78.py` with the full runs), then write this README (result, controls, readings, weak points, development paths), commit, report.

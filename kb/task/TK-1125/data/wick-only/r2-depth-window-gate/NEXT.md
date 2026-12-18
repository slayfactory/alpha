# TK-1125 R2 — state and Next (executor handoff, 18.12.2026; written at context 265k; not the task card)

Branch `t3/tk1125-r2-depth-window-gate` (R1 already merged from master). Code in `tools/p42/tk1125/`: `wick_r2_kernel.py` (floor %, depth gate in V, approach-share gate on both clocks), `wick_r2.py` (driver), `wick_r2_agg.py` (tables, rule, ranking, final outputs), `run_wick_r2.sh`, `test_wick_r2.py` (7 tests pass on srv).

## Done
- Smoke on 4 coins: grid W10 / p15 reproduces the E1 base fill for fill (467 of 467, net to the stored 3 decimals); event W10 / p15 reproduces R1's best cell fill for fill (1 691 of 1 691, all columns).
- Full grid flags pass (5 cells, 118 s) and full event pass (5 cells, 128 s): the first look; the floor as a FLAG on the no-floor pass is bad on the event clock (no cell of 144 keeps 90 % of the ex-UAI money; the shallow fills use up each rung's one entry). Kept as `flags-v1-floor-flagged` (srv) = 288 cells looked at, not ranked.
- Second pass: the floor INSIDE the engine, 17 cells per clock (W 10 / 20 / 30 / 60 x floor none / 1 / 2 / 3 % + W10 p15 reference), gates as flags. Grid done: `/data/tk1125/wick-r2/flags/run-grid-flags.npz`. Event: systemd unit `tk1125-r2-event-flags2` (chained), writes `run-event-flags.npz` in the same dir.
- Month cut by entry instant in the aggregation (the grid pass had 2 fills of 1000RATS before 14.10; R1's 8 532 includes 10 entries outside the month, 8 522 inside).

## Next (in order)
1. When `tk1125-r2-event-flags2` has ended: `cd /data/tk1125/code-r2; PYTHONPATH=. /data/tk592/venv/bin/python -W ignore wick_r2_agg.py flags /data/tk1125/wick-r2/flags /data/tk1125/wick-r2/agg-flags` -> `ranking-flags.json` has `runs_to_do` (3 per clock; the event clock may have none above 90 % -> fallback by money, written after the look, say so).
2. Runs of the 3 best cells per clock with the gate inside the engine: `R2_CLOCK=<clock> R2_TAG=runs R2_CELLS=<specs> OUT=/data/tk1125/wick-r2/runs NPROC=8 systemd-run --unit=tk1125-r2-<clock>-runs --property=Nice=19 --property=MemoryMax=40G bash run_wick_r2.sh` (one at a time). Then `python wick_r2_agg.py final <dir with flags + runs npz together> <out>` (copy both npz sets into one dir).
3. Layer wk-r2 for the best cell: add `r2` to `LAYER_ORDER` (`wick_page_runs.py`), `FLOOR_MODE`, titles and notes dicts (`wick_trades_export.py`), `wick_page_layers.json`, `TR_RUNS` in `trades-app/src/App.tsx` (as R1 commit 8abe2652c); export the fills of `layer-run/`; `publish.sh --no-restart` keeping every live TR_RUNS entry; never two publish.sh at once.
4. README of this dir (rule verbatim, all cells counted, noise band of the grid clock = median 2.53 pp over 56 coins / 6.42 pp over the 17 coins with >= 30 trades, tables per coin in %, flags against runs, thesis verdict as a direction), copy tables from `agg-*` here, `python tools/kb.py check`, commit (no word "fix" in the subject), report <= 5 lines.

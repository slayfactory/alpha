# TK-965 executor handoff (08.12 ~09:20 UTC)

## Done
- Protocol: PS-1247 … PS-1255, **PS-1256** (amendment 6) + Deviations in `kb/task/TK-965.md` (fill bias ≤ $5k; fits / RL replay subsample; 40 RND per RL seed + RND null as mean over seeds; zero-price trades dropped).
- Engine at 2c589f89f+: zero-price trade rows dropped (15,249), runs wait for preds files (`/data/tk965/alpha5`). Sanity + smoke (owner order: before any full run, also for EVAA / POWER): `kb/task/TK-965/sanity-fight.md`, `smoke-report.md`; scripts `tools/pump/tk965_sanity.py`, `tk965_report.py`, smoke dirs `/data/tk965/smoke/{stream,b}`.
- First B run void (zero prints) → `/data/tk965/fight-void`.

## Running
- srv `tk965-fit` (CPUWeight 1000): LightGBM on the rebuilt `/data/tk965/fight` (90,781 decisions), started 08:55 UTC, ≈ 2.5 h → fight/preds.bin, preds_placebo.bin. RL-A stopped (design changed).
- Three in-process subagents (worktree isolation, branches off this one) — results to merge into this branch:
  1. fast roguelike runs: jumps between own events, ≤ 100 µs/run, dense starts (every decision point) for B, A, 128 candidates (≈ 11.7 M runs); nulls (RND / PLACEBO / LONG / SHORT / MOM / MR / HOLD) at the 1,214 five-minute starts; `runs_dense.bin` + `runs.csv`.
  2. pass cache (`pass.bin` written by build, loaded by runs) + pass ≤ 1 µs/event, byte-identical outputs on the smoke slice.
  3. RL (critic, final): lockstep envs at EVERY decision point = learning + evaluation; rounds ≥ 200 new unique closed decision points AND ≥ 30 min, 50 steps; per-point reservoir K = 64; batched forward; measure 10k-start sample, report µs/env-step + projection to coordinator and critic (no scale-down).

## Next
1. Merge the agents' branches, tests on Sofia (`test pump`), binrel srv.
2. When fits end: B (dense) on all cores (`--threads 7`, CPUWeight 1000) → report (`tk965_report.py` needs a dense section: run count, distributions, experience curve) → critic. Then RL-A / RL-C (dense) → report. Then EVAA / POWER (sanity + smoke first).
3. Coordinator wants per-stage speed before → after (≤ 5 lines): pass 830–1,060 s (≈ 15 µs/event) repeated 4×; fits 8,884 s (row-wise −18 % exact, subsample ×1.9 deviation; leaf refit measured no gain); RND 242,800 runs 3,614 s on 4 threads; runs 16 ms/run.

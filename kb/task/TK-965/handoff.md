# TK-965 executor handoff (08.12 ~09:45 UTC, context limit)

**Read first: `kb/decision/В-265.md` BINDING CHECKLIST (git merge master). Owner: ONE direction — LightGBM + frame only until its FIGHT result is reported; RL PAUSED (no RL work until the coordinator says).**

## Done
- Protocol: PS-1247 … PS-1255, **PS-1256** (amendment 6) + Deviations in `kb/task/TK-965.md` (fill bias ≤ $5k; fits / RL replay subsample; 40 RND per RL seed + RND null as mean over seeds; zero-price trades dropped).
- Engine at 2c589f89f+: zero-price trade rows dropped (15,249), runs wait for preds files (`/data/tk965/alpha5`). Sanity + smoke (owner order: before any full run, also for EVAA / POWER): `kb/task/TK-965/sanity-fight.md`, `smoke-report.md`; scripts `tools/pump/tk965_sanity.py`, `tk965_report.py`, smoke dirs `/data/tk965/smoke/{stream,b}`.
- First B run void (zero prints) → `/data/tk965/fight-void`.

## Running
- srv `tk965-fit` restarted ~09:45 UTC with FULL history (critic 09:03 withdrew the subsample; `RECENT = 10**12` in tk965_fit.py = no subsample, weight 1; bins from the first fit set, causal). ETA ≈ 4 h (estimate) — coordinator wants one line with the ETA measured after 10 models (`tail fight/fit.log`). Log the withdrawal in the card Deviations (not yet done). The coordinator mentions c5c9fc4b7 (bin-edge reuse = reference to the previous fit's Dataset) — check that commit on master / this branch and apply if it is the critic's spec.
- In-process subagents (lost on /clear — their worktree branches remain; find them with `git worktree list` / `git branch -a | grep worktree`):
  1. fast runs engine (≤ 100 µs/run, dense starts) — NOTE: nulls (RND 200 seeds / PLACEBO / LONG / SHORT / MOM / MR / HOLD) must ALSO run from every decision point (critic, checklist item 1) — its brief said 1,214; fix after merge.
  2. pass cache + pass ≤ 1 µs/event (byte-identical outputs on the smoke slice).
  3. RL dense — STOPPED (owner pause): branch worktree-agent-aed051acec5d2d576, WIP 0b207e24d (only a golden-fingerprint test in tests.rs); do not merge.
- tk965-rla stopped.

## Next
0. TOP PRIORITY — owner «нужно не в 10 а максимально»: MAXIMUM fit speed, not ×10 — algorithmic first (continue boosting / incremental, one shared dataset + histograms across all 142 models, compute only what changed), then engine (Rust or LightGBM C API, all cores, no per-fit Python overhead); same learning content; ship the first fast version as soon as it beats the running fit, keep optimizing; report measured per-fit cost + FIGHT wall time. Earlier text: (coordinator 08.12 ~10:00, owner «ты даун?»): a ≥ ×10 faster LightGBM fit scheme for FIGHT with the same learning content (whole-pump history, same cadence) — critic picks the scheme; measure on the 4 h smoke slice (/data/tk965/smoke/b, fit there took 140 s on 7 procs as a baseline), project FIGHT wall time; if projection + build time ends before the running tk965-fit (≈ 14:20 UTC), stop it and run the fast one, else let it finish. Report measured numbers to the coordinator.
   **Critic scheme (08.12 ~10:05, binding; running FIGHT fit NOT touched):** warm start — first fit 150 trees on the first 200 closed labels; each refit = init_model previous booster + 10 trees on ALL closed rows < T_r (same params); Dataset reference = previous refit's Dataset (no re-binning, free_raw_data=False); 7 procs × n_jobs 1; PLACEBO same. Gate on FIGHT, one model (A template, long), warm vs scratch over the whole schedule: (a) s/refit, (b) Spearman of predictions per interval (median, min), (c) prequential MSE next interval; accept if ≥ ×10 AND MSE not worse > 2 %, else m = 20 and re-measure. Then refit all FIGHT models warm (reported next to the scratch verdict; FIGHT end state for EVAA / POWER). Log as a prereg amendment before any EVAA / POWER fit. Ideas measured so far: row-wise −18 % (applied), leaf refit no gain; untested: one Dataset per model built once in close order + `subset()` per refit (no re-binning, construction 0.18 s of ~3.7 s), LightGBM `num_threads` > 1 per fit with fewer procs, histogram pool, fewer bins only with the critic.
1. Fit ETA line to the coordinator; Deviations: subsample withdrawn.
2. Merge agents 1 and 2 (tests `test pump` on Sofia, binrel srv), make nulls dense, sanity + smoke on /data/tk965/smoke before the full run.
3. When fits end: B dense on all 7 cores (CPUWeight 1000) → report (`tk965_report.py` + dense section: run counts, distributions, experience curve) → critic (В-264 cells, checklist) → coordinator. EVAA / POWER: sanity + smoke first.
4. Speed before → after per stage for the coordinator (≤ 5 lines): pass ≈ 15 µs/event × 4 repeats; fits 8,884 s subsampled (full history ≈ 4 h); RND 242,800 runs 3,614 s on 4 threads; runs 16 ms/run.

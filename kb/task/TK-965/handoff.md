# TK-965 executor handoff (09.12 ~22:20 UTC, context limit)

Read: `kb/decision/В-265.md` (BINDING CHECKLIST), `kb/task/TK-965.md` (Deviations — all rulings since 08.12 evening), prereg amendments `kb/task/TK-965/amend8.md` (PS-1258), `amend9.md` (PS-1259), `amend9a.md` (PS-1260, position limit $5,000), `amend10.md` (PS-1261, market v2 + 2 RL arms, condition (4) at 95 %), `amend11.md` (PS-1262, failed RVI), `amend11a.md` (PS-1263, current learner). Critic thr_54iehchbse, coordinator thr_ty6ae9r46y. srv only (Sofia not usable: 18 GB stream).

## State
- Market v1 (19 quantile + R_60m, + placebo twins): `/data/tk965/mfit/` done; pipeline checks 1–7 PASS (`kb/task/TK-965/mlabels-sanity.md`); 15 of 19 lose to placebo out-of-sample (only U_nd / D_nd have skill).
- RL v1 rerun RUNNING: unit `tk965-rl1b` started 22:00:52 UTC, binary `/data/tk965/alpha-rl5` (live per-round files), out `/data/tk965/rl1` (`rl_965` = VOID seed from the first run, kept); stage 1 = rl 966–969 + pl 965–969; then void list (`tk965_rl_void.py` → `/data/tk965/rl1/void.txt`), rules, RND 200 from non-void seeds. ETA stage 1 ≈ 23:10, all ≈ 23:25 UTC. Background waiter in my session may be lost on /clear.
- Interim peek (critic-allowed, coordinator asked at ≈ 50 % of points): `ssh srv 'cd /data/tk965/rpt && nice -n 19 /data/tk965/venv/bin/python tk965_interim.py /data/tk965/rl1 /data/tk965/stream'` (script `tools/pump/tk965_interim.py`); label «interim, not a verdict», seed 965 excluded. At 27 % of W clock (14k points) RL mean −$2,406 vs PLACEBO −$3,001, HOLD +$5,841 — NOT yet sent; send the ≈ 50 % table to the coordinator.
- Market v2 (PS-1261) fit: unit `tk965-mfit2` FROZEN by the coordinator until no tk965-rl* unit runs (`tk965-autothaw4` thaws); 16 / 40 jobs done, ≈ 1 h left unfrozen; gate auto-writes `/data/tk965/mfit/v2/gate.md` (watcher `tk965-mgate`). Pass → RL v2 = `/data/tk965/rl2v2/run.sh` (check it matches the rl1b rerun layout + void/RND logic; flag-only guard).

## Next
1. When rl1b ends: `void.txt` (post-hoc guard: seed void if |bias| or |f_level| > sd_return ≥ 3 rounds in a row, rl or pl; void in either arm → dropped from both; ≥ 2 void → v1 unclear). Then `tk965_rl_report.py /data/tk965/rl1 --w0 2026-11-28T22:00 --w1 2026-12-03T08:00` (+ `--p99-adverse-bps` from adverse.json) → report: HOLD first, key metrics, verdict PS-1258 §7 with (4) at 95 %, exploit audit (top-50 by hand vs ticks), void seed's calib table + $ marked VOID after the verdict, the 25k timing-slice note; then critic (В-264 cells) → coordinator.
2. Market v2 gate → RL v2 run or report FAIL (no v3 without the owner).
3. Transfer EVAA / POWER (PS-1252) on any outcome — engine transfer mode not built (`--save-weights` keeps weights per round).
Helpers (in-process, lost on /clear; branches remain): RL engine `worktree-agent-af0b4b2d6c424dec4` (6944d1bf7), labels/fits `worktree-agent-abfde0e5ec47ba9c0` (805ed67f7), report `worktree-agent-a0719f495ea368a5e` — all merged into this branch.

# TK-965 executor handoff (context limit, 08.12 ~02:45 UTC)

## Done
- Protocol chain (all prereg / locked): PS-1247 → PS-1250 → PS-1251 (final design) → PS-1252 (transfer arms) → **PS-1253** (amend 4: engine deviations + RL arms RL-A / RL-C, LOCKSTEP Double DQN; `amend4.md`) → **PS-1254** (RL round = 200 newly closed UNIQUE decision points, sampling by decision point) → **PS-1255** (amend 5: latency 4 ms per owner, one clock = exchange T, exact book walk via per-message ladder, no +1 bps, maker limits strictly through for take / partial / pullback legs at 1.26 bps, stop-market taker, liquidation on mark; `amend5.md`). Critic PASS on all (last review @ bd0b9b053).
- Engine `src/pump/` (commit e277e9689): evc, book, pass (exchange-time merge across hourly files), label (fill engine, sparse first-touch on trades + mark), runs (frames, 128 candidates seed 965, shadow scores, B / A / LONG / SHORT / MOM / MR / PLACEBO / RND / HOLD, FixedPolicy for RL baselines), rl (lockstep DDQN, matched baselines), io, cli (`alpha pump build|runs --arms B|RLA|RLC`). 8 tests green on Sofia incl. noise-after-t for decisions and for the RL policy. Clippy clean.
- `tools/pump/tk965_fit.py`: online LightGBM per (template, side) + PLACEBO → preds.bin / preds_placebo.bin.
- Data: FIGHT stream rebuilt (first build OOM at 4G → rebuilt with 10G, exit 0), `.evc.zst` done in /data/tk965/stream. EVAA build running (tk965-evaa, MemoryMax raised to 10G), POWER queued (tk965-power, 10G).
- Binary on srv: /data/tk965/alpha.b03b29e3 (pre-RL; rebuild needed for `--arms`, `binrel` with CHECK_HOST=srv BIN_OUT=/data/tk965/alpha).

## First FIGHT pass (build stopped before labels — see blockers)
55.9 M trades, 12.8 M book msgs, 12.1 M ladders (554 M entries ≈ 4.4 GB; peak RSS 9.7 GB), **189,318 decisions**, chain breaks 1, crossed 0, late (clamped) 107. Trade vs book top on T ordering: equal 4.91 M, better than top 2.53 M (22 %), deeper 3.99 M — better-than-top did NOT fall from 14 % (diff batches aggregate updates; report to critic).
Raw event counts (whole stream 118 h ≈ 425 k s): E1 burst 8.03 M (≈ 19 / s), E7 imbalance 2.30 M (≈ 5.4 / s) — both > 1 / s → PS-1251 §2 rule «one fixed rescale ×2 / ÷2 logged before any label». Decisions by type: [0, 11237, 25309, 3788, 185, 9129, 5600, 129074, 180, 18, 3862, 936] (E7 dominates 68 %).

## Blockers — sent to critic thr_54iehchbse
1. Rescale E1 / E7 per §2 (interpretation: raw events vs decision points; E1 3× → 6× mean, $2k → $4k? E7 0.30 → 0.60) — log as amendment before labels.
2. LightGBM cadence: 189 k decisions → ≈ 946 refits per model × 2 (PLACEBO) × ~140 models ≈ 265 k fits ≈ 10 h on 7 cores (estimate). Need a critic decision (e.g. refit every max(200, 5 % of closed rows)), which also sets the RL round cadence.
3. Better-than-top 22 % on T ordering (above).

## Next (in order)
1. Critic answers → amendment 6 (chron psec --prereg) → edit thresholds in `pass.rs` (E1 in `trade()`, E7 in `grid_upto()`), cadence in `tk965_fit.py` (K0 logic) and `rl.rs` (`round_every`).
2. Rebuild binary (binrel srv), rerun `pump build` (unit tk965-build, MemoryMax 24G, CPUQuota 700 %; command in `systemctl show tk965-build` history: `--w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --step-e8 100 --levels 1370500 --threads 7`, out /data/tk965/fight).
3. `python tk965_fit.py /data/tk965/fight --models $(cat models.txt) --procs 7` (copied to /data/tk965).
4. `pump runs ... --preds fight/preds.bin --placebo fight/preds_placebo.bin --arms B` → runs.csv, trades_*.csv, eq_*.csv, cand_scores.csv; report B (HOLD share captured, key metrics, experience curve); then `--arms RLA,RLC` (consider parallelising DQN training over the batch: ~10 min per seed single-thread, 20 trainings).
5. EVAA (concurrent transfer) and POWER (clean transfer) with the FIGHT end state; report script for the verdict (PS-1251 §9 per arm) still to write.

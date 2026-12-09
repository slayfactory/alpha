# TK-965 rl2: the learned-policy engine of amendments 8 / 9 (PS-1258 / PS-1259) — what it is, how fast it is, the calibration gate (08.12)

Code: `src/pump/policy.rs` (constants: every grid, count, rate, bracket, the bound and the capital in one place) and
`src/pump/policy/{env,gemm,net,sweep,rules,run}.rs`; tests `src/pump/policy/tests.rs` (24, green on srv; a separate file, not
`src/pump/tests.rs`, so the helper branches do not both append to one file). CLI: `alpha pump rl2 …` (arms `rl`, `placebo`, `rules`,
`rnd`) and `alpha pump rl2-bench` (kernel and gradient-step speed on random data). Binary on srv: `/data/tk965/alpha-rl4` (amendment 11a).

```
alpha pump rl2 --stream /data/tk965/stream --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --step-e8 100 --levels 1370500 \
  --mpreds /data/tk965/mfit/mpreds.bin --mpreds-placebo /data/tk965/mfit/mpreds_placebo.bin \
  --mpreds-r60 /data/tk965/mfit/mpreds_r60.bin --mpreds-r60-placebo /data/tk965/mfit/mpreds_r60_placebo.bin \
  --seeds 965,966,967,968,969 --arms rl,placebo --threads 10 --out <dir>      # then --arms rules ; then --arms rnd --rnd-seeds 200
```
One thread per arm (10 arms on 7 cores share the cores fairly); `--max-points N` = first N decision points (speed slices and the gate),
`--no-merge` = the exactness gate, `--save-weights` = the weights of every round, `--synthetic` = timing only. Outputs per arm under
`<out>/<arm>/`: `sessions.csv` (every start point), `stream_fills.csv` (the immortal stream, fill by fill), `stream_hourly.csv`,
`rounds.csv`, `calib.csv` (the calibration probes per round), `usage.csv`, `final_net.bin`, `timing.txt`. The log lines print no P&L.

## Design as built (amendment 9 applied)

- **BDQ (PS-1259 §1).** Q_d(s, a_d) = V + A_d(s, a_d) − mean A_d(s, ·) per dimension; target y = n-step return + mean_d Q_d^target(s', argmax_a
  Q_d^online(s', a)); Huber per dimension on Q_d(s, a_d) vs y, averaged over the dimensions; greedy = per-dimension argmax. The value of the chosen
  actions is computed and differentiated in a gather form (no GEMM on the heads; test: equal to the full heads, finite-difference gradient).
- **Exploring starts, no cut (§2).** ε = 0.2 per dimension on the FIRST rollout action only; steps 2–32 greedy under the policy of that clock time
  (a rollout that straddles a round continues with the new weights); full n-step return to the end of the rollout (32 steps or death), bootstrap from
  the target net at 32 steps, terminal at death. A transition is drawn only if it closed strictly before the round's decision time (asserted).
- **Brackets (§4, owner: bound $5,000).** `BOUND_USD = 5,000` (exposure 1.0), `CAPITAL_USD = 1,500`, `TIERS` = ≤ $5k 20× mm 2.5 % cum 0; ≤ $10k 10× 5 %
  $125; ≤ $50k 5× 10 % $625 (lookup tolerance 0.5 % for the fill slippage at a bracket limit). Leverage = grid value clamped to [min feasible
  (notional / L ≤ capital), bracket max] (counted: `lev_raised`, `lev_capped`). Isolated liquidation on the mark with the bracket's mm and cum:
  long vwap · (1 − 1/L − cum/N)/(1 − mm), short vwap · (1 + 1/L + cum/N)/(1 + mm), N = |qty| · vwap.
- **Trailing take (§5).** Dormant until a print reaches p0 ± τ on the profit side AND beyond the entry VWAP (never active at a loss); then the best
  price is followed; a print at or through best ∓ τ closes the whole position by a reduce-only market order (+ 4 ms, taker, kind `take`). The fixed
  take stays a maker limit (strictly-through + queue).
- **Greedy-median (§6)** reads the R_60m q0.5 prediction (`--mpreds-r60`, raw f32 [n_dec]; `--mpreds-r60-placebo` adds the arm `gm_pl`); never a
  policy input.
- Unchanged from amendment 8: the exact session engine (phases A / B, in-flight exit, queue-aware maker fills, ladder walk + prints beyond it,
  death at $300, funding on mark), the exact merge of identical sessions with the stretch monoid, the keyed rules / RND, the reservoir of 64, rounds
  of ≥ 200 points AND ≥ 30 min with `max(100, ⌈generated / 4096⌉)` steps, calibration of the value head.
- Calibration probes (PS-1259 §3): at every decision point after the first round 2 greedy sessions start from uniformly drawn evaluation states;
  each stores the mean over the dimensions of Q_d of its first (taken) action and its realised 32-step return (marked-equity change / $100, to death
  or step 32); per round (policy version at the start) n, mean Q, mean return, bias, sd.
- Not built: the EVAA / POWER transfer mode (weights are saved by `--save-weights`).

## Checks

- 24 tests green on srv (`test pump::policy`), clippy `-D warnings` and fmt clean: GEMM and row independence, shared-market forward bit for bit,
  gather = full heads (per dimension and the target mean), gradient of the per-dimension loss vs finite differences, limit fills (strictly through +
  queue, both ways), trailing stop vs a replica, **trailing take (activation, callback, market exit, dormant at a loss)**, liquidation with the
  bracket formula, death → flat new life, funding, fills beyond the ladder, in-flight exit, keep, keyed RND, the leverage brackets, stretch monoid,
  noise after t, transitions closing at / after the round never drawn, closing within 32 steps, flat before the first round, **merged == unmerged**
  (RL: per-start $ to 1e-7 and the learner's loss bit for bit; rules; **RND on 3 seeds**).
- Exactness gate on real FIGHT data, merged vs `--no-merge` (PS-1259 §7): RND, 3 seeds × the first 10,000 start points — max |Δ| = 0 and 0 mismatches in
  deaths / fills / round trips / liquidations / first death (merge ×130–140, 36 classes per point). (Before amendment 9, 6,000 points: the RL arm and the six
  rules, the same result.)

## Calibration gate (PS-1259 §3) on the first 25,000 FIGHT points, seed 965, real predictions — FAIL

Last half of the rounds (27–52, n = 28,622 probes): bias (mean Q − mean return) +3.48, sd of the return 0.534, |bias| / sd = **6.52** (limit 0.25);
mean Q not strictly rising (Spearman with the round index +0.79): **FAIL**. Mean Q per round (return ≈ −0.05 … +0.1 throughout):
rounds 1–10 ≈ +0.2, rounds 11–34 between −0.7 and +0.7, then 0.9, 1.3, 1.7, 2.0, 1.8, 1.0, 1.7, 2.2, 2.8, 3.9, 2.0, 3.3, 5.6, 7.0, 8.7, 8.1 and 9.0 at round
52 (slope +0.47 per round over rounds 35–52). Full table: `/data/tk965/rl2/cal25k/rl_965/calib.csv` (columns round, n, mean Q, mean return, bias, sd).
The same run on the first 10,000 points (26 rounds) passes (|bias| / sd = 0.10, Spearman −0.26): the drift starts after round ≈ 34 (≈ point 16,000).
Reading (to the critic): with γ = 1 the state "flat, no order" is a zero-reward loop whose value has no anchor — every offset is a fixed point of the
max-bootstrap — so any optimism of the argmax (per dimension, averaged, Double DQN) is carried into the next round's target and accumulates linearly
while the realised return stays ≈ 0. No tuning was done (F7); no P&L of the slice was printed or read.

## Measured speed (srv, 8 vCPU, load 15–17 from other jobs, thread-CPU seconds; 25,000 of 90,781 points; real predictions)

| | measured |
|---|---|
| merge ratio, RL arm (session-steps / class-steps) | ×135 (92.6 classes per point); RND ×130–140 (36 classes) |
| rollouts | 51.7 M rollout steps (2,068 per point: with greedy continuation almost all live the full 32 steps); 53.6 M observation rows, 6.3 M distinct (12 %) |
| rollout step, everything but learning | 2.4 µs = scan 1.4 + forward 0.4 (3.6 µs per distinct row) + act 0.4 + obs / book 0.14 |
| gradient step, batch 4,096 | 64 ms in the run (11,704 steps, 748 s); `rl2-bench` 51–87 ms depending on the host load (460 M MAC; 6–10 GMAC/s: the host, not the kernel, is the limit) |
| one RL arm, 25k points | 873 s CPU = train 748 + rollouts 125 |
| nulls (25k points, before amendment 9) | HOLD 40 s (2,643 classes per point), LONG / SHORT / MOM / MR / greedy-median 5–10 s each, RND 1 s per seed |

## Projection for the full FIGHT run (5 seeds real + 5 PLACEBO + nulls, 7 cores), ×3.63 from the 25k slice (model, on the assumption that the rest behaves like it)

| | per RL arm (CPU s) | 10 arms |
|---|---|---|
| training: 42.5 k steps (11.7 k × 3.63) × 64 ms | 2,720 | 27,200 |
| rollouts etc. | 450 | 4,500 |
| nulls: HOLD ≈ 520, 6 other rules ≈ 400, RND 200 × 4 s | | ≈ 1,700 |
| **total CPU** | | **≈ 33,400 s → 80 min on 7 cores** at the loaded host's 64 ms / step; ≈ 62 min at the 51 ms / step seen with CPUWeight 10000 on a lighter moment |

The amendment-9 rollouts live longer (greedy continuation instead of cut-at-exploration), so the steps per arm are the upper case of the earlier
projection (≈ 45 k) and the projection moved from ≈ 61 to ≈ 80 min. The only lever left that does not touch the design is the host load.

## Amendment 11 (PS-1262, RVI average-reward targets): implemented, calibration gate FAILED (08.12)

Implemented as written: y = Σ_{k<n} r_k − n·f + mean_d Q_d^target(s_n, argmax Q_d^online) for a live transition, y = Σ r_k − n·f for a death
(no bootstrap; n = the steps taken, the death loss is in r). `f` = **mean over 4,096 reference states of the target net's greedy BDQ value**,
f = mean_s mean_d max_a Q_d^target(s, a) = mean_s [V + mean_d (max_k A_d − mean_k A_d)], no division (the coordinator's fallback reading of
"value per step": the standard RVI reference value, a LEVEL of Q); the states are the observations of 4,096 transitions drawn (keyed RNG,
same sampler as the batches) from those closed strictly before the round's decision time, resampled at every round start, f fixed within the
round and stored (`rounds.csv`, column f). Gate probes: Q(s, a) − V_tgt(s_n) + n·f vs the realised Σ r over the same n steps (probes that ran
across a round boundary are dropped; V_tgt(s_n) = 0 at death), per round and pooled over the last half. 27 tests green, clippy / fmt clean.

Gate on the first 25,000 FIGHT points (seed 965, real predictions, 52 rounds, last half n = 27,116 probes): **(1) FAIL** |bias| / sd = 3,826
(bias 3,283, sd of the realised return 0.858); **(2) FAIL** range of the per-round mean Q 68,223 vs sd 0.858 (ratio 79,510); **(3) FAIL** f = 108.8
(step-weighted mean over the last half) vs the realised mean reward per decision point −0.0020, se 0.00017, z = 636,722 (0 of 26 rounds within 2 s.e.).
No full run was launched. Per round (f, mean Q of the taken action, realised mean return of the probes):
round 1: f +0.06, Q −1.9, return 0.00 · round 2: f −1.1, Q +20.8 · round 3: f +19.2, Q −97.2, return −0.12 · round 4: f −79.7, Q +59.0 ·
round 5: f +39.8, Q −58.5 · round 6: f −46.8, Q +26.2 · round 8: f −32.3, Q +317 · round 13: f −370, Q +7,558 · round 16: f +4,551, Q +1,572 ·
round 35: f +21,830, Q +815 · round 40: f −5,742, Q +1,250 · round 52: f +5,335, Q −44,600 (realised return within ±0.1 in every round).
Cause (arithmetic, not tuning): with f a LEVEL of Q and the n-step target y = Σ r − n·f + Q(s_n), a uniform shift c of Q moves y by c − n·c =
−(n − 1)·c, so the level iterates c → −(n − 1)·c: for the 32-step transitions of exploring starts the gain is ≈ −31 per round — the observed sign-
alternating, growing f (−1.1, +19, −80, +40, …). RVI is shift-invariant only for 1-step targets (y = r − f(Q) + Q(s'), shift c → 0). Candidates for the
critic (not applied): f as a per-step RATE with the level anchored separately, e.g. y = Σ r − n·ρ̂ + Q(s_n) − f_level with ρ̂ = Σ g / Σ n over the
reference transitions (shift c → 0 for any n), or 1-step targets.

## Amendment 11a (PS-1263, rate + level, death = reset): implemented, calibration gate: (3) and (4) pass, (1) and (2) fail (09.12)

Implemented as written. Live transition: y = Σ_{k<n} r_k − n·ρ̂ + mean_d Q_d^target(s_n, argmax Q_d^online) − f_level. ρ̂ = Σ realised n-step returns /
Σ n and f_level = mean over the same states of the target net's greedy BDQ value, both over the 4,096 reference transitions (closed before the
round, keyed sample, resampled at every round start; `rounds.csv` columns rho_hat, f_level). A death is a reset: the transition closes with the
fresh life (flat, no orders, drawdown budget untouched) and the market inputs of the death point as s', y = Σ r (loss included) − steps·ρ̂ + V_tgt(s_fresh)
− f_level; no terminal transitions remain. Gate probes: predicted Σ r = Q(s, a) − V_tgt(s_n) + n·ρ̂ + f_level (V_tgt of the fresh state at a death).
Test `average_reward_target_is_shift_invariant_and_a_death_resets`: the formula, and shifting all Q by c (3, −17.5, 400) leaves y unchanged for n = 1,
7, 32 and for death rows. 27 tests green on srv, clippy / fmt clean.

Gate on the first 25,000 FIGHT points (seed 965, real predictions, 52 rounds, last half n = 27,092 probes; no $ printed or read):

| gate | measured | limit | |
|---|---|---|---|
| (1) \|bias\| / sd(realised n-step return) | 0.136 / 0.450 = **0.302** | ≤ 0.25 | FAIL |
| (2) range of the per-round mean Q / sd | 2.914 / 0.450 = **6.48** (mean Q −0.99 … +1.93) | ≤ 1 | FAIL |
| (3) ρ̂ vs the realised mean reward per decision point | −0.002183 vs −0.002326, se 0.000087, z = 1.64 (4 of 26 rounds individually within 2 se) | ≤ 2 se | PASS |
| (4) f_level over the last half | max 0.229, mean 0.137, within ± 0.450 (1 sd) | ≤ 1 sd | PASS |

The divergence is gone (mean Q of PS-1259 reached 9.0, of PS-1262 ±68,000): over the last half the mean Q of the taken action stays in −1.0 … +1.9, the per-round
bias in −0.10 … +0.49 (mean +0.129), f_level in 0.055 … 0.229, ρ̂ ≈ −0.0022 every round. What fails: the mean Q of the taken action on the evaluation states runs
at −0.2 … −1.0 in rounds 28–46 and at +0.9 … +1.9 in rounds 48–51 (slope +0.065 per round over the last half) while the n-step-consistent prediction
Q − V_tgt(s_n) + n·ρ̂ + f_level stays within 0.03 … 0.18 of the realised mean; the evaluation states (mostly flat) sit at another level than the reference states
(transitions of the exploring-start rollouts, f_level ≈ +0.1). The full run was NOT launched (a gate failed). Ready for the critic's word:
`systemd-run --unit tk965-rl1 -p CPUWeight=1000 -p CPUQuota=700% -p MemoryMax=50G /data/tk965/rl1/run.sh` (the script runs 5 real + 5 PLACEBO with
`--threads 10`, then the rules incl. greedy-median with the R_60m files, then RND 200 keyed seeds into `/data/tk965/rl1`; `BIN` defaults to alpha-rl4).

## Live outputs and v2 preparation (09.12; no change to learning or decisions)

Every update round the RL arms now APPEND and flush to `<out>/<arm>/` (formats as the final files, which are rewritten whole at the end with
the same bytes): `stream_fills.csv` (the immortal stream's new fills), `stream_hourly.csv`, `rounds.csv`, `calib.csv` (rows of the rounds that
are final — a round is final when the next one starts), `live_stats.csv` (a running snapshot per round: decision index, clock, live sessions,
classes, rollouts, stream deaths / fills / realised / marked equity) and a fresh `usage.csv` (write + rename). A session finishes at W end
only, so there are no partial session summaries; `tools/pump/tk965_rl_report.py <out> --partial` reads these files (clock covered, stream so
far, calibration so far; no session means, no verdict).
New columns at the END of `stream_fills.csv`: `lev` (leverage of the position after the fill) and `liq_dist_bps` (distance of the fill price
to the liquidation price of the position after the fill, bps; 0 when flat or for the liquidation fill); the report script reads them. The out
dir also gets `adverse.json`: the p99 over the start seconds of W of the largest 1-minute adverse mark move (long: fall, short: rise) in
bps, pooled and per direction (`--p99-adverse-bps` of the report).
`/data/tk965/rl2v2/run.sh` = the v1 run script with `BIN` alpha-rl5, `--mpreds*` from `/data/tk965/mfit/v2/`, out `/data/tk965/rl2v2`
(it exits 2 when a v2 file is missing); not launched.

## OPEN

- The amendment-11a calibration gate: (1) and (2) fail, (3) and (4) pass (above): numbers to the critic; the full run is not launched.
- Placeholders: none left (`L_MAX` is the first bracket's 20×). The starting capital is a constant (`CAPITAL_USD`) if the critic changes it.
- EVAA / POWER transfer mode.

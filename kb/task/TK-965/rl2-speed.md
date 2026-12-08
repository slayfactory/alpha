# TK-965 rl2: the learned-policy engine of amendment 8 (PS-1258) — what it is, how fast it is (08.12)

Code: `src/pump/policy.rs` (constants: every grid, count, rate in one place) and `src/pump/policy/{env,gemm,net,sweep,rules,run}.rs`;
tests `src/pump/policy/tests.rs` (22, green on srv; deviation from the brief: a separate file, not `src/pump/tests.rs`, so the two
helper branches do not both append to one file). CLI: `alpha pump rl2 …` (arms `rl`, `placebo`, `rules`, `rnd`) and
`alpha pump rl2-bench` (kernel and gradient-step speed on random data). Binary on srv: `/data/tk965/alpha-rl2d`.

```
alpha pump rl2 --stream /data/tk965/stream --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --step-e8 100 --levels 1370500 \
  --mpreds /data/tk965/mfit/mpreds.bin --mpreds-placebo /data/tk965/mfit/mpreds_placebo.bin \
  --seeds 965,966,967,968,969 --arms rl,placebo --threads 10 --out <dir>      # then --arms rules ; then --arms rnd --rnd-seeds 200
```
One thread per arm (10 arms on 7 cores share the cores fairly); `--max-points N` = first N decision points (speed slices),
`--no-merge` = the exactness gate, `--save-weights` = the weights of every round (policy version per clock time), `--synthetic` = timing only.
Outputs per arm under `<out>/<arm>/`: `sessions.csv` (every start point: $, deaths, fills, round trips, liquidations, first death, max
drawdown, market $ and $ outside the ladder, $ by fill kind), `stream_fills.csv` (the immortal stream, fill by fill: kind, $, price, fee,
position), `stream_hourly.csv`, `rounds.csv`, `calib.csv` (predicted value vs realised 32-step return per round), `usage.csv` (greedy
option counts per hour and dimension, the RND marginals), `final_net.bin`, `timing.txt`.

## Design as built (what the text left open — all in one place, change = one constant or one function)

- Engine = exact, between decision points by the per-second first-touch sparse tables (an O(1) range screen first), touched seconds
  trade by trade; fills: market = exact ladder walk at t + 4 ms, remainder by the following same-side prints by volume (a print is never
  used twice by one session: per-session cursors; share outside the ladder reported), limit = strictly-through print AND opposite-aggressor
  $ at or through ≥ queue + own size (queue = ladder $ at the price at placement, 0 inside the spread / between levels / beyond the ladder),
  stop-market on a print at or through (+ 4 ms), liquidation and the in-interval death check on the mark, funding at the settlement on
  mark × position, death at a $300 drawdown from the life's peak (checked at every fill, at every decision point at the last trade, on the
  mark between points) closes at market and starts a new life flat.
- Causality: a decision point runs phase A (events before t) → checkpoint → observation → action → phase B (events in [t, q]) → orders at
  q = t + 4 ms. An exit whose market order would arrive after t (a stop printed < 4 ms before t) stays in flight and executes in phase B:
  the observation cannot see the fill price (tests: noise-after-t on observations and actions; in-flight exit).
- Leverage grid {1,2,3,5,10,20}; isolated margin = notional / L must be ≤ $1,500 (L raised to the minimum feasible, counted in `lev_raised`);
  liquidation on mark at adverse 1/L − mm. **OPEN (executor):** `L_MAX = 20` and `MM_RATE = 0.005` are placeholders — the real first-tier
  values of FIGHTUSDT go into `policy.rs` (`BOUND_USD = 1,500 × L_MAX` follows).
- Stop / take are reduce-only and close the whole position; a stop set while only a limit is pending is dormant until the fill; trailing
  stop = level follows the best trade price since set; **trailing take (reading of "a trailing limit that follows the best price at τ"):**
  level = best price since set + τ on the profit side, re-priced at every new best, so it only fills when one print jumps through the
  previous best by more than τ (queue 0 after a re-price: the book at an arbitrary time is not stored). Critic: confirm or give the other reading
  (follow the adverse extreme) — one function (`on_trade`, step 4).
- Rules (state-free): HOLD = $1,500 long, LONG / SHORT / MOM / MR / greedy-median = ±$4,500, market, L = 3, no stop / take; an open position of
  the target's sign is held (`keep_size`), a flat target closes. RND = keyed `splitmix64(seed, point, dimension)` draws from the per-hour
  marginal of the RL arms' greedy usage (`usage.csv`). Greedy-median has no R_60m model, so its median move = U_60m q50 − D_60m q50.
- Policy: 19 predictions (signed log) + σ5 bps, spread, funding rate, time to funding + 11 own-state values; trunk 128 → 128, five advantage
  heads (exposure 21, execution 13 = market / 11 limit offsets / keep, leverage 6, stop 26 = keep / none / 12 distances × fixed / trailing,
  take 26) + V, Q = V + Σ (A − mean A). Rollouts: 64 per decision point from uniformly drawn started sessions, ε = 0.2 per dimension, 32 steps or
  death; targets = n-step returns cut at the first exploratory action (Watkins), bootstrapped from the target net at the cut / truncation,
  terminal at death; 64 transitions per decision point kept; a round = ≥ 200 newly closed points AND ≥ 30 min (the first without the gap),
  `max(100, ⌈generated / 4096⌉)` Huber / Adam(1e-3) steps of 4,096; the target net is synced per round; a transition is drawn only if it closed
  strictly before the round's decision time (asserted). The policy is flat before the first round.
- Dense evaluation: one greedy session per start point to W end; sessions with the identical full state (`Sess::key`: position, VWAP, leverage,
  open time, drawdown gap, every resting order, in-flight exit, print cursors) are ONE class (exact: the future is identical); each start keeps its
  own result through a chain of stretches (`Seg::then`, an exact monoid of $, min / max / drawdown of the marked equity, counts). The rollouts are
  drawn over the starts, so merged and unmerged runs train identically. The immortal stream is a separate unmerged session with the fill list.
- Not built: the F5 "one stream per seed + death chain" engine — the generic merge already puts RND at 4 classes per point (1 s CPU per seed
  per 25k points); EVAA / POWER transfer mode (run given weights without learning; the weights are saved by `--save-weights`).

## Checks

- 22 tests green on srv (`test pump::policy`): GEMM vs naive and row independence, shared-market forward = full forward bit for bit, gather
  form of the heads = full heads (Q and the whole gradient), finite-difference gradient, limit fill only strictly through and behind the
  queue (both ways), fixed take maker / strictly through, trailing stop vs a tick-by-tick replica, trailing take, liquidation on mark,
  death → flat new life, funding, fills beyond the ladder (no print twice), in-flight exit, keep, keyed RND, stretch monoid vs the whole
  path, noise after t, transitions closing at or after the round are never drawn, every closed transition closes within 32 steps,
  flat before the first round, **merged == unmerged** (per-start $ to 1e-7, counts, the learner's loss bit for bit).
- clippy `-D warnings` and fmt clean.
- Exactness gate on real FIGHT data (first 6,000 decision points, real `mpreds.bin`, merged vs `--no-merge`): RL arm and all six rules —
  max |Δ$| = 0, 0 mismatches in deaths / fills / round trips / liquidations / first death, stream $ identical.

## Measured speed (srv, 8 vCPU, load average 15–30 from other jobs, thread-CPU seconds; real FIGHT predictions, first 25,000 of 90,781 points)

| | measured |
|---|---|
| merge ratio of the RL arm (unmerged session-steps / class-steps) | ×619 (20 classes per point); placebo ×730; first 6,000 points ×269; RND ×2,800 (4 classes) |
| rollout step (everything but learning) | 4.9 µs = scan 2.5 + forward 1.4 (3.0 µs per distinct row, 46 % of rows distinct) + act 0.8 + obs / book 0.13 |
| eval class-step | RL ≈ the same per class (0.5 M class-steps in total: negligible); rules 0.6 µs (HOLD: 66 M class-steps, 40 s) |
| gradient step, batch 4,096 | 65.8 ms in the run, 82 ms in `rl2-bench` at normal priority, **51 ms at CPUWeight 10000 / nice −15**; 460 M MAC → 6–9 GMAC/s (the kernel is AVX2/FMA 6×16 register tiles; the host, not the kernel, is the limit) |
| stages of a step (ms, priority run) | online forward on the closing states 11.7, target trunk 8.9, online trunk 9.1, backward 20.8 |
| rounds / gradient steps in 25k points | 52 rounds, 7,768 steps (≈ generated / 3,850); the 30-min gap binds (≈ 29 h of clock) |
| one RL arm, 25k points | 657 s CPU = train 511 + rollouts 145 |
| nulls on 25k points | HOLD 40 s (2,643 classes per point), LONG / SHORT / MOM / MR / greedy-median 5–10 s each, RND 0.9 s per seed |

Optimisations applied (design untouched): heads of the chosen actions in gather form (−28 % MAC per step, tests prove equal gradient),
touch pre-filter in the scan (rollout scan 5.4 → 2.5 µs), one forward per distinct own-state row, shared market part in the first layer
(bit-identical), explicit register tiles, row-chunked Aᵀ·B, one rule action per point.

## Projection for the full FIGHT run (5 seeds real + 5 PLACEBO + nulls, 7 cores) — extrapolated ×3.63 from the 25k slice (model, on the assumption that the later part behaves like the first)

| | per RL arm (CPU s) | 10 arms |
|---|---|---|
| training: 28 k steps (as in the slice) × 66 ms | 1,860 | 18,600 |
| rollouts etc. | 530 | 5,300 |
| nulls: HOLD ≈ 520 (classes grow with the start points), 5 other rules ≈ 400, RND 200 × 4 | | ≈ 1,700 |
| **total CPU** | | **≈ 25,600 s → 61 min on 7 cores** (normal priority, loaded host); ≈ 48 min at CPUWeight 1000 (×0.8, from the 51 vs 66 ms) |

Upper case: if the rollouts live the full 32 steps everywhere (2,048 per point instead of the 1,195 seen), the steps per arm are ≈ 45 k:
≈ 3,900 s per arm → ≈ 97 min (loaded) / ≈ 75 min (priority). The pass cache loads in ≈ 20 s (9.7 GB resident), each arm adds ≈ 1 GB.

## Findings that need the critic before the real run (not tuned: PS-1258 F7)

- **The value head diverges on the first 25k real FIGHT points** (seed 965, untouched design): mean Q 124 and mean predicted V 350 against a realised
  32-step return ≈ 0 (`calib.csv`), loss 25; the greedy stream loses $99–148k and dies 1,300–1,950 times (PLACEBO the same order). Cause as read from the
  numbers: γ = 1 with a bootstrap at the truncation and a max over 92 options adds a positive bias at every target sync, which an undiscounted chain does
  not damp. A bug is unlikely (tests cover the targets' closing times, the gather gradient, the merge) but a reward / target check by the critic is cheap.
- OPEN placeholders: `L_MAX`, `MM_RATE`; trailing-take reading; greedy-median proxy; EVAA / POWER transfer mode.

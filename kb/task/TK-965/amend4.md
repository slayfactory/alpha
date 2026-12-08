Amendment 4 to PS-1251 / PS-1252 — written 08.12.2026 BEFORE any model run (only data download / build has run: no label, no model, no trade simulation, no outcome looked at). Decisions of the critic thr_54iehchbse (binding, 08.12). B runs first; RL arms do not block B.

Owner (08.12, verbatim): «продолжай. памп рл, лайт + рамка, лайт + рамка + рл» · «все вопросы - критику».

## 1. Engine deviations (from the draft code, decided before any run)
1. Split-3 pullback legs at 0.33 R / 0.66 R (PS-1251 §4 had 0.5 R / 1 R; a leg at 1 R coincides with the stop). Split-2 stays at 0.5 R.
2. E8 own-position events are run-local rule triggers (add-on, pause), not shared-model decision points.
3. E4 wall threshold «rolling median level notional over 10 min» = median of the per-second medians over the last 10 min.
4. Market fills (entry, exit, stop / take trigger order, death close): fill price = the WORSE of (a) the book-walk VWAP of the full notional on the 50 ms book grid state at or before the order arrival (≤ 50 ms stale) and (b) the price of the first opposite-aggressor trade with receive time ≥ arrival; then +1 bps, fee 3.15 bps. Unverified-book stretches (PS-1251 §1): (b) only.

## 2. Arms (same stream, menu, costs, death rule, start points, decision points, baselines; HOLD = target for every arm)
Names (to avoid PS-1251's A / C): **B** = LightGBM + frame (PS-1251 §5–§6 unchanged). **RL-A** = RL alone. **RL-C** = LightGBM + frame + RL.

## 3. RL environment (equal to B's)
- The PS-1251 fill engine and nothing else: taker only (no limit / maker / queue orders), arrival +200 ms, worse-of fills (§1.4), +1 bps, fee 3.15 bps / side, funding, isolated liquidation (32 %), ≥ 1 s between a run's own orders.
- Same decision points (events E1–E7 + heartbeat), same start points (every 5 min), death $300 from the life's peak (secondary $100); lives continue inside a run, dying never resets losses.
- Reward = Δ account $ between consecutive decision points, in R (R of the open position, else the current 1 R of the template), clipped ±3 R; no shaping, no death bonus / penalty beyond the $ lost.

## 4. Observations and actions
- RL-A obs = the 47 B features + own state (units, side, open P&L in R, time in position, drawdown to death, life #).
- RL-C obs = RL-A obs + LightGBM predicted R long and short for the current B frame's template (fits < t only) + frame id.
- Actions (both): sit out / enter long / enter short / exit now / add 1 unit (≤ 3 units). Position management after entry = the template: RL-A = the default frame A template (full · bracket · k_sl 1 · H 15 · k_tp 1.5); RL-C = the current B frame's template (the frame chosen at the life's start, carried to the next pump).
- Weak point stated in advance: RL's menu (5 actions on one template) is smaller than B's 128-frame space.

## 5. Learning without the future (LOCKSTEP)
- All runs of an arm advance on ONE replay clock as parallel environments; one shared learner per arm per seed. No sequential episodes over W (an episode trained on another episode's whole path = the future).
- A transition is usable at T only if its reward is realised (the unit / position closed, or the next decision point passed with no position) at a time < T — assert in code; the noise-after-t unit test applies to the policy output (decision at t identical when every tick ≥ t is noise).
- Learner (fixed now, no tuning after any run): Double DQN, MLP 2 × 64 (ReLU), Adam lr 1e-3, batch 256, replay = all closed transitions < T, an update round every 200 newly closed transitions (= the LightGBM refit cadence), 50 gradient steps per round, target net synced each round, discount with half-life 60 min of clock time (γ per transition = 0.5^(Δt / 60 min)), ε-greedy 0.2 → 0.02 linear over the first 6 h of clock, then 0.02; exploration trades count in P&L. Before the first round: ε = 1 among sit out / long / short is NOT used — the policy is «sit out» until the first update round (no trades from an untrained net).
- Seeds 965–969 per RL arm; the verdict uses the mean over seeds; every seed is listed.

## 6. Baselines and verdict
- PLACEBO per RL arm: rewards permuted in time inside the replay set at each update round. RND / LONG / SHORT / MOM / MR per arm, side- and hour-matched to that arm (as PS-1251 §7 for B).
- Verdict = PS-1251 §9 per arm. Arms compared paired by start point (90 % bootstrap of 4-h blocks); «best of 3 arms» is flagged; trial count = 3 arms × 9 procedures = 27.
- HOLD (PS-1251 §8a) reported first for every arm: share of HOLD captured per run and per time third, key metrics, experience curve (first → last start-time bucket).

## 7. Transfer
- FIGHT end state (DQN weights per seed, LightGBM fits, frame scores) = POWER start (clean transfer, PS-1252). EVAA = concurrent transfer (FIGHT state at the same clock time, PS-1252 §1).

## 8. Order of runs
B on FIGHT → RL-A and RL-C on FIGHT → EVAA → POWER (each arm).

## 9. Critic fix (PS-1253 PASS @ e63ffeff8, written before any RL run)
An RL update round fires every 200 newly closed UNIQUE decision points (not transitions summed over the parallel runs); the replay batch is sampled uniformly by decision point (then a transition of that decision point uniformly among the runs that have one).

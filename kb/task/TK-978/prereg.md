# TK-978 prereg — H-369: real vs fake size at the wall (per-level flow groups G1–G3 beside the wall model W)

Problem statement (binding): `docs/research/reviews/h369-fable-restatement-2026-12-10.md` (Fable `thr_m6v4ged5x4`), § 2 thesis, § 3 feasibility, § 4 re-stated task. Owner (verbatim, 10.12.2026): «можно эти все сигналы разметить и протестить в лайте вместе со стеной?» · «я думаю что что то конкретное может увеличить процент угадывания и/или деньги». Amended for the critic's review 0 (`docs/research/reviews/tk978-critic-2026-12-10.md` on `bb/tk-978-979-fable-v1-thr_76q8w4fmrp` @ 80e737b09). Written before any TK-978 outcome exists; nothing of TK-978 has been computed. Search mode: the best working variant first.

**Thesis (before the run, § 2).** At a wall the money is not in the wall's fate (foresight ≤ fees) — if the park adds anything, it is by telling real size from fake size per level: an old big wall that is hit and refilled (real) against a wall that blinks or is pulled (fake). It must show as ≥ +5 right of 100 at the same number of signals (R1), or as a named subset with net money > 0 in both years (R2), or as ≥ 70 right of 100 on old big walls (R3), or as a money-label model with net > 0 in both years (R4, critic A1); if none — the park is closed at walls.

## Data and population

- Coin-days: the 2 436 scored coin-days of TK-956 / TK-977 (`/data/tk977/out/eps`, `jobs3000.csv`, test months 2025-09 … 2026-11). Stores `/box/alpha/tk956/store/<sym>/<day>.t956` read in place; frames `/data/tk956/walls/<sym>/<day>.npz` (X = W's 59 features, M = [episode, τ, dist]); episodes `/data/tk977/out/eps` (t_eat10, dirty, why, t_end).
- **Restricted frames:** a TK-956 frame enters only if the wall has ≥ 12 500 $ left at τ: ZL(τ) = $ of the 5 levels c ± 2 from the replay of the store at τ (rows with t < τ applied, the TK-956 rule) ≥ 12 500 $. Live = τ < t_eat10 and the episode not dirty (the TK-956 w2 population). Label w2 = t_eat10 ∈ (τ, τ + 2 s].
- **Gap-clean subset:** frames with τ before the first unverified gap that follows a provider gap (the TK-977 `cut` rule, store meta); every read is given on the gap-clean subset (primary) and the full set (beside).
- **Pool for the fits:** every restricted live w2-positive frame (weight 1) + every restricted live negative whose deterministic hash (sym, day, episode, τ / 250) is 0 mod 32 (weight 32) — unbiased for the restricted population; the same rows for every feature set.

## The flow accounting (kernel), § 3

One numba pass per coin-day over the store, in row order, the TK-935 / `tools/p42/h369/store_probe.py` accounting unchanged: trades with t ≤ row time are added to the traded quantity of their level (side by the maker flag); anchors drop the levels outside the band; a reset clears the book and all per-level state; the first hour of the store and enter rows (b_f = 2) set the level and are not flow. For a level change Δ = q − q_old:
- Δ < 0 → fill = min(−Δ, traded since the level's last update), cancel = −Δ − fill;
- Δ > 0 → add; refill = min(Δ, Σ fills at the level within the last 1 s) if any;
- blink = a cancel ≥ 2 500 $ with no fill in the same change, ≥ 0,5 of a pending add ≥ 2 500 $ at that price made ≤ 3 s earlier;
- laddered add = an add ≥ 2 500 $ that is at least the 3rd add ≥ 2 500 $ on that side within 10 ticks and the last 5 s.
- Identity with `store_probe.py` and look-ahead: gates 1–2 below.

## Features (16, all side-normalised to the wall; s = the wall side, o = the other side = the side that pushes the price into the wall; Z = levels c ± 2 on s; P = the wall's running peak = ZL / `ZL_P`; windows end at τ, events with t < τ)

| group | feature | definition |
|---|---|---|
| G1 real size | `refill10_P`, `refill30_P` | refill $ at Z in the last 10 s / 30 s ÷ P |
| G1 | `refill_fill30` | refill $ ÷ fill $ at Z over 30 s (nan if no fill) |
| G1 | `absorb30_P` | fill $ at Z over 30 s ÷ P if ZL(τ) ≥ 0,8 · P, else 0 (taker flow absorbed with the wall still standing) |
| G1 | `still30` | share of the fill $ at Z over 30 s booked at a row time t where the near best of s just before t (rows < t) equals the near best of s at t − 1 s; nan if no fill |
| G2 fake size | `canc10_lvl_P` | cancel $ at Z in the last 10 s ÷ P, per level gross (not netted against adds as W's `canc10_P`) |
| G2 | `cwf30` | cancel $ ÷ (cancel $ + fill $) at Z over 30 s (nan if both 0) |
| G2 | `blink30_P` | blink $ at Z in 30 s ÷ P |
| G2 | `blink30_rel` | blinks at Z in 30 s ÷ (1 + the coin's blink rate over the whole band, both sides, per 30 s) — the rate over [max(τ − 60 min, the start of flow), τ), the start of flow = the end of the warm-up hour or the last reset; nan if < 5 min elapsed (critic F7) |
| G2 | `pull30_P` | $ of single cancels ≥ 12 500 $ on s within 1 % of c, outside Z, in 30 s ÷ P |
| G2 | `repost30_P` | $ of adds ≥ 2 500 $ on s 3 ticks … 1 % beyond c (away from the price) made ≤ 3 s after a cancel ≥ 2 500 $ at Z, in 30 s ÷ P |
| G3 who pushes | `ladder30_P` | $ of laddered adds on o within 50 bps of mid(τ) in 30 s ÷ P |
| G3 | `odepth_r30` | depth of o within 20 bps of its best at τ ÷ the same at τ − 30 s (nan if 0) |
| G3 | `oblink30_d` | blink $ on o within 20 bps of mid(τ) in 30 s ÷ depth of o within 20 bps at τ |
| G3 | `ocanc30_d` | cancel $ on o within 20 bps of mid(τ) in 30 s ÷ depth of o within 20 bps at τ |
| G3 | `btw_r10` | depth of s between the wall zone and the price (bid wall: levels c + 3 … the best bid; ask wall: the best ask … c − 3; W's `between` region) at τ ÷ the same at τ − 10 s, same c (nan if 0) |

Limits (§ 3, stated in the report): rows are net per provider batch (p50 53–164 ms) — a blink or add + cancel inside one batch is invisible; L2 has no order ids (refill = add after a fill at the price); snapshot / enter rows and the first row after a clear are not flow; liquidations are not in the stores; 2025 books have no snapshots and 47 % of 2025 episodes follow an unrepaired gap → the gap-clean subset.

## Feature sets and fits

- W = the 59 TK-956 features; W + G1; W + G2; W + G3; W + G1–G3 (16 new); **W + 16 columns shuffled** (the G1–G3 block, rows permuted jointly within each coin-day, seed fixed) = the R1 bar for «more columns» (it keeps coin-day-level information); **W + G block permuted over all rows of the month** (train and test months separately, seed fixed) = the gate-4 chance line.
- **Baseline = W refitted on the same restricted pool rows, months and parameters** (critic B2). W as fitted in TK-956 (the existing `model-w2-<mo>.txt` on the restricted frames) is beside only.
- Same LightGBM parameters as PS-1240 (`tools/p42/tk956/model.py` PARAMS, 300 trees), monthly walk-forward, train = all restricted pool rows of days < month start − 1 day embargo, test months 2025-09 … 2026-11. **3 seeds per set** (`seed` = 1, 2, 3; LightGBM derives the bagging / feature-fraction seeds from it). Per set, seed and month: test AUC and train AUC (the TK-954 overfit check), stated.
- **Look-ahead (critic B3):** every G feature uses only book rows with t < τ and prints with t < τ (the TK-956 «rows with t < τ applied» rule; a fill is booked at its book row, from prints at or before that row); the `blink30_rel` normaliser is the strictly past window [τ − 60 min, τ).

## Primary set (critic A4)

**The gap-clean subset is primary** (the G features count cancels and blinks, which an unrepaired provider gap fakes; 2025 books have no snapshots): W and every W + G set of the primary line are fitted on gap-clean pool rows only and read on gap-clean frames / entries; the full line is its own fit on all rows (critic F3), beside. If the full set and the gap-clean subset disagree on a read, that read is «не решено» with the cause (data quality), not «не работает» and not «работает».

## Reads (one read, all four; numbers per year and month, gap-clean primary, full beside)

**R1 hit share of «съедят».**
- θ_W per month = the weighted 98 % quantile of W's predictions on the last train month (train months only). Per episode the signal = the first restricted live frame with score ≥ θ; the episodes are de-duplicated (one signal per wall) before any count. k_m = the number of episodes W fires in test month m at θ_W, fixed per month.
- **Rank-matched line (main):** every other set fires exactly k_m episodes in month m (θ_set = the k_m-th largest per-episode max score of that month; ranks only, no labels). **Train-only line (beside, critic B5):** each set at its own θ = the weighted 98 % quantile of its predictions on its last train month, with its own n.
- Right = the signal frame is w2-positive. «из 100 сигналов верны N» per set, per year and month, with «из 100 случайных кадров съедают M» (weighted restricted pool) beside. Beside N (critic B4): the share of right signals with the wall already ≥ 50 % eaten at the signal (ZL ≤ 0,5 · P), and N_late with the label «eaten in (τ + 200 ms, τ + 2 s]».
- ΔN = N(W + group) − N(W refit), per seed pair (seed i vs seed i). Seed spread = max − min of N(W refit) over its 3 seeds, per year.
- **Passes when**, for a set, in both years: mean ΔN over the 3 seeds ≥ +5 of 100 and > the seed spread; for every seed pair the paired calendar-day-block bootstrap interval (2 000 draws, level 1 − 0,05 / 4 — 4 sets) of ΔN above 0; ΔN > 0 in ≥ 2 / 3 of the months; ΔN above the shuffled-columns line (mean over seeds); ΔN > 0 without the top 3 coins and, separately, without the top 3 days (by signal count); ΔN_late > 0 with its interval above 0; the train-only line ΔN > 0. A per-coin table (signals, N, ΔN) is in the read.

**R2 money of named subsets on the existing TK-977 entries** (no new fills; `/data/tk977/out/f`, the TK-977 validity rule, wall left ≥ 12 500 $ at the decision). Trade lines: E (with the eaters) at 2 s and 10 s; Bc (bounce, no model exit) at 5 min and 30 min. Named features (2 per group), read at the entry frame, with the **predicted direction from the mechanism** (critic B6):

| feature | E (with the eaters) | Bc (bounce) | mechanism |
|---|---|---|---|
| `refill30_P` (G1) | high | high | real size: when eaten — a real stop-run; when it holds — a bounce |
| `absorb30_P` (G1) | high | high | the same |
| `canc10_lvl_P` (G2) | low | low | a wall without cancels is not pulled: eaten (E) or holds (Bc); a cancelling wall is pulled |
| `blink30_rel` (G2) | low | low | the same, by blinking |
| `ladder30_P` (G3) | high | low | real pressure from the pushing side eats the wall |
| `odepth_r30` (G3) | high | low | the pushing side stacking eats the wall |

- Subset = low (≤ the 1/3 quantile) or high (≥ the 2/3 quantile), the cut taken on the entries of the other year. 6 features × 2 directions × 4 lines = 48 cells looked at; the 24 predicted cells can pass; a pass in the opposite direction = «лид», needs a replication.
- Net per trade taker + taker 7,0 bps (Bybit VIP 3, В-269), 4 ms, 2 500 $; 200 ms beside on every line; maker exit 4,9 bps (net + 2,1) and the maker bound (net + 4,2 + 2 × the entry spread — «модель, на допущении: заявка всегда исполнена у края, спред на выходе = спред на входе, без отбора»; it can only close a line) beside. Every line: wins n · $, **stops n · $** (< −15 bps) and **small minuses n · $** (−15 … 0) as separate lines, per year and month; max stops / minuses in a row per coin; the one-position-at-a-time line (TK-977 accept rule) and the per-signal line (no filter) side by side; against all entries of the line and a same-size subset by the TK-956 W score. В-268 line: signals a month × net → % a month unleveraged (P&L ÷ notional in use), «модель» (random-day sample).
- **Passes when** (TK-977 rule, one-position line): net > 0 in both years and in ≥ 2 / 3 of the months of each year; the day-block interval at 1 − 0,05 / 24 excludes 0 on 2026 (the confirming year); still > 0 without the top 3 coins and without the top 3 days; the 200-ms line has the same sign. A maker-bound-only pass → a queue-model replay as its own prereg (not a money claim).

**R3 old big walls.** Stratum: restricted frames with ZL(τ) ≥ 28 000 $ and W's `age_s` ≥ 84 s (cuts from § 1.5 of the statement — «найдено на этих данных»). W + G1–G3 vs W refit: threshold per month = the weighted top 1 / 0,5 / 0,1 % of that month's stratum pool scores; signals = the first stratum live frame of an episode at or above it (de-duplicated per wall); right of 100 and n per year and month, W refit's own precision at the same rate and the stratum base rate («из 100 случайных кадров страты») beside. Stratum frame and episode counts per year are reported from the smoke / batch before any outcome (critic A3). **Passes when** W + G1–G3 is ≥ 70 right of 100 at some rate with ≥ 100 signals in each year, the calendar-day-block bootstrap lower bound (1 − 0,05 / 6) ≥ 60 (critic F6), on all 3 seeds, still ≥ 70 without the top 3 coins and without the top 3 days, **and** N(W + G1–G3) − N(W refit) > the W seed spread at that rate (critic F1) → «кандидат, найдено на этих данных». W refit alone ≥ 70 by the same rule = «W finding», not H-369 (it still goes to fills) → fills (`tools/p42/tk977/run.py fill` on those signals) → money by the R2 rule (own step, after the critic). < 100 signals in a year → «проверка слепа» for that year, not a fail.

**R4 money label (critic A1).** On the same TK-977 entries as R2 (E 2 s, E 10 s, Bc 5 min; gap-clean primary), W vs W + G1–G3 at the entry frame, LightGBM regression on the net bps (4 ms, 2 500 $, clipped to ± 100 bps for the fit only), the PS-1240 parameters with `objective = regression` and `min_data_in_leaf = 200` (the entry sample is ≈ 10³–10⁴ a year), monthly walk-forward, 3 seeds. Expected one-position trades per year (TK-977, full set, before the G cut): E 2 s 12 221 / 1 194, E 10 s 10 200 / 1 118, Bc 5 min 3 533 / 4 634 (2025 / 2026); the gap-clean counts are stated from the batch before outcomes. Taken = entries with predicted net ≥ the 2/3 quantile of the predictions on the train months (train-only threshold), then the one-position accept rule. **Passes when** W + G1–G3 meets the R2 rule (interval level 1 − 0,05 / 3) on all 3 seeds; W's own line beside (a W pass with no G lift = a W finding, not H-369). R4 is reported with R2's lines (wins / stops / small minuses n · $ per year and month, 200 ms, one-position + per-signal, В-268 line; critic F9). Beside, «модель», lead only (critic O1): on Bc, the bottom third of the predicted bounce net taken as the mirror «with the eaters at the touch» (net = −gross − 2 × the entry spread − 7,0 bps).

- **Blind rule (critic F5):** in R1 / R2 / R4 a year with < 100 signals (episodes) or < 100 one-position trades in the line → «проверка слепа» for that year; months with < 10 signals / trades are shown but not counted in «≥ 2 / 3 of the months». Expected n per year (from gate 3 and the smoke / batch, no outcome) is stated before the read. Reference sizes (TK-977): E first signals on walls ≥ 12 500 $ ≈ 14 000 / 1 500 a year per covered signal; an R2 tercile subset ≈ 4 000 / 400 (2025 / 2026).
- **Outcome per read (critic F2):** pass / «лид, один год» (= every per-year condition of the read's pass rule holds in exactly one year; the year named, with its next step) / fail / «проверка слепа» / «не решено» (full and gap-clean disagree, with the cause).
- **Trials:** R1 4 sets × 3 seeds (+ shuffled × 3, W × 3); R2 48 cells (24 predicted); R3 3 rates × 2 sets × 3 seeds = 18; R4 3 lines × 2 sets × 3 seeds = 18. Stated in the report with the per-read multiplicity: R1 1 − 0,05 / 4, R2 1 − 0,05 / 24, R3 Wilson 1 − 0,05 / 6, R4 1 − 0,05 / 3.
- No account curve / перехай / Sharpe on this sample (random coin-days) — money per trade, per year and month, as TK-977; continuous days only if a read passes.
- **Verdict.** Any read passes → «кандидат» with its next step (R1 → R2 on the new model's signals with new fills; R2 / R4 maker bound only → queue-model replay; R2 / R4 taker pass → continuous days; R3 → fills, then continuous days). «не работает» only when every read is «fail» (a «лид, один год», «проверка слепа» or «не решено» read is named as such) → H-369 «не работает» **for the tested population only** (critic A2): the 16 G1–G3 features beside W, on TK-956 K = 3 wall frames with ≥ 12 500 $ left, for the eat label (R1, R3) and for the money of W's entries (R2, R4) with market orders and by the maker bound. **Not tested (fixed now):** entries other than W's signals, holds > 30 min, K > 3, per-order data (L3), blinks faster than a provider batch, other exchanges, walls at a level (H-368), liquidations, the 165 other park / shape columns, with-the-eaters entries at the touch (beyond the O1 model line).

## Gates before the batch (critic, gate 2; numbers sent to the critic)

1. **Identity:** kernel counts and $ of add / cancel / fill / refill / blink / first-seen = `tools/p42/h369/store_probe.py` exactly on 3 coin-days (TWT 2026-08-03, LRC 2025-11-26, 2Z 2025-10-04 = 21,8 M rows); ZL(τ) / P from the kernel = W's `ZL_P` to 1e-4 on every restricted frame. 0 mismatches.
2. **Truncation:** the 16 features at ≥ 1 000 random frames (from the 3 coin-days) are identical when the store is cut at the frame time (rows and prints with t < τ only).
3. **Base reproduction (after the fits, before the reader touches a G set):** the hit share of W as fitted in TK-956 at its θ, on the TK-977 E entries with ZL ≥ 12 500 $ (covered, per signal), recomputed from `/data/tk977/out/f` and from this pipeline on the same population, must match ± 1 of 100 (binding reference 13 / 38; 19 / 47 first signals is indicative where its population differs, critic F8); W refit on the restricted pool within ± 5 of 100 of W as fitted on the restricted first signals. Otherwise stop and report the cause.
4. **Chance line (critic F4):** stop gate = the G block permuted over all rows of the month (train and test separately), |ΔN| inside the W seed spread in both years (else the fit machinery is suspect → stop). The within-coin-day shuffle keeps coin-day-level information: it is the R1 bar (reported), not a stop gate.
5. **Reader on synthetic planted data** (as `tools/p42/tk977/synth_read.py`): a planted lift is found, no lift reads as none.

## Order of work

prereg (this file; Fable critic `thr_76q8w4fmrp` review 0 A1–A4, B1–B8 and review 1 F1–F9 closed here) → critic PASS → `chron.py psec add P-42 --prereg`; no outcome read before the PASS → kernel → gates 1–2 + smoke (3 coin-days, seconds and GB, restricted-frame and stratum counts) → critic PASS → feature batch on srv (systemd-run, MemoryMax ≤ 24 G, ≤ 3 cores, Nice 15) → fits → gates 3–5 → critic PASS before the reader touches a G set → reader on synthetic data → one read R1–R4 → critic on the read → Chronicle verdict.

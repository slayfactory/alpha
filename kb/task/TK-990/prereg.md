# TK-990 — the fattest breakouts: pre-registration of definitions and reads — written 11.12.2026 BEFORE any number of it is computed

Executor `thr_4r829t6kxy`, coordinator `thr_ty6ae9r46y`, critic `thr_ze86mztkv6`. Step 1 = description only («works / fails» is not said); no engine run; no rule is proposed. Frame: `docs/research/VESSELS.md` (В-276), В-271, В-272, В-274, В-263, В-264.

Owner 11.12 (verbatim): «также. неплохо бы выяснить какие пробои были самые жирные. в чем их суть была можем ли мы такие ловить чаще, если они вообще бывают» · «причем можно посмотреть не только по зафиксированной прибыли а в целом по ходу цены после пробоя. если она сильно уходила за сетап вверх все потяно. если немного касалась пробивного уровня, ретестила и шла опять вниз такое тоже неплохо посмотреть».

Reading of the second sentence: SUPERSEDED by § 10 item 1 (critic round 1 + coordinator): the owner's side is ambiguous; four pictures are printed, none collapsed.

## 0. The vessels row (VESSELS § 2)

| field | content |
|---|---|
| vessel | wins (W per win, n of big wins); second vessel (§ 10 item 1): stops / small minuses (classes P2, P4, C) |
| reason | if the biggest moves after a break share something visible at the entry or in the first seconds after the break, a far hold (open candidate «far take alone», TK-985 part 3) can be aimed at them, or more of them can be traded; if they are indistinguishable, a far take is a lottery and the search stops there |
| ceiling | hindsight, counted first from stored rows + the tape (§ 3); a bound that no rule can reach (unreachable by construction), so it only tells whether the room exists: «left on the table» pp a month for the two lines, vs the gap to the next rung (TK-984 ladder, Aug–Dec 2025 / 2026): 500 $ K0N + e 0,74 / 0,75, K5N + e 0,15 / 0,10 pp; 2 500 $ K0N + e 0,80 / 0,82, K5N + e 0,13 / 0,01 pp |
| size of the move | none claimed: step 1 describes; hypotheses at the end are rows, not rules |
| data | tick store (price path of the break, 1-s and tick level), minute bars `.b42` (NATR, 2025 H1 path), the stored engine rows / orders / setup of TK-960 cells (what we took, level, setup features) |

## 1. Frame, units, population

- **Trade frame.** Both lines (K0N + e 0,25 = cell `x_e25_cn`, K5N + e 0,25 = `k5n_e25`) are SHORT trades; level L = the support (the `level` row of `short-setup.csv`, e8 integer); a stop is a rise. Every move is written favourable (+, price down) / adverse (−, price up), in bps of the reference price. **Depth beyond the level** `g(t) = (L − P(t)) / L × 10⁴` bps (+ = beyond the level, in the trade direction); the entry sits at `g_e < 0` (above the support, ≤ 25 bps by e 0,25). Side stated once here and in the findings header.
- **NATR unit.** NATR30 of the minute before the signal minute = simple mean of the true ranges of the last 30 closed 1-min bars / close (the engine's `natr_of`, `src/breakout/data.rs`), from the window `.b42` cache; distances in NATR = bps / (NATR % × 100). Unit-tested against the engine formula on synthetic bars.
- **Windows (as TK-985 / TK-960).** Rows = the owned entry days of the 23 engine windows (as `slots_check.py`). **Tape block T** = entries 01.07.2025 – 13.11.2026 (the tick store holds days from 28.06.2025; tick days ≥ 14.11.2026 are NEVER opened — TK-985 isolation C4, the forward dates stay forward; trades entering ≥ 14.11 are in no table). Sub-periods: T25 = Jul–Dec 2025 (the ladder's Aug–Dec 2025 is printed separately), T26 = 01.01–13.11.2026. **Minute block M** = entries 01.01–30.06.2025 (no ticks): minute-bar path, MFE / ceiling only, no classes, printed in its own table, never pooled with T.
- **Population levels.**
  - **P_L (traded)** = the engine trades of the two lines, first-come flag fc = 1 (one position at a time, TK-983 basis) and fc = 0 (engine trade at p = 3 that p = 1 would skip: «position busy»), K0N and K5N joined by key (window, sym, level, signal ms); a trade in both lines is ONE breakout. Money lines per line as in TK-985 (x = pnl / 2 500, fc = 1).
  - **P_O (seen, not traded by the lines)** = levels (sym, level price e8, window) traded by another stored TK-960 cell (`c0`, `e40`, `nc95`, `t60`, `c0l`; b1 batch) and not by either line. Reason by the first true test in this order, computed from the engine's own columns: night (`s0004` = 1), hot hour (`h3n` / `h3` = 1 on the K5N side), entry zone (signal distance > 25 bps), coin activity (`nc24` < 190 000), else «other». Their «what we took» = none (counted as not traded; the other cell's result is never added to money).
  - **Coverage** (printed per window and total): the engine's `signals_total` of the K0N cell; its meta split — filtered (night), consumed (repeat signal of a spent level), no outcome, entry-rejected (zone / beyond), traded; share of the pre-filter levels that P_L ∪ P_O covers. Signals the stored cells never traded are NOT in the population and are said to be missing (no sig-cache is stored; dumping them needs an engine run — a proposed next step, not done).
- **Dedupe.** A breakout = (window, sym, level) with its first signal; later signals of the same level are repeats (`consumed`) and not separate breakouts.
- **Tape gates.** A breakout is `readable` if every tick day of [signal − 30 min, break + 60 min] is readable; unreadable / missing days are counted and listed, never filled. Gate G-tape: the entry price of the engine fill is inside the tape's [lo, hi] of the entry second.

## 2. Path definitions (one value each)

Ticks of the coin in [signal, signal + 120 min + 60 min]; times from tick timestamps; entry = engine entry ms `te` and price `Pe`.

- **Touch** `t0` = first tick with `g ≥ 0` after the signal (the engine's «touched»). **Gate G-touch:** `t0` equals the order-log `rt place … touched` time for ≥ 95 % of trades that have the event (otherwise the engine rule is read from the code and the definition is aligned to it, recorded as a deviation, never tuned).
- **Chatter guard** `c = max(0,15 NATR, 3 ticks)` (tick from the `tick` row of the setup; owner «с учетом дребезга»). Zones by `g`: Above `g ≥ +c`, Band `−c < g < +c`, Below `g ≤ −c`.
- **Confirmed break** `tc` = first tick with `g ≥ +c` within 120 min of the signal. **D (never broke)** = none within 120 min (split D1 never touched `g ≥ 0`, D2 touched but never reached `+c`).
- **Far** `F = 2,0 NATR` beyond the level (`g ≥ F`).
- After `tc`, within 60 min, read in time order the first of: **far** (`g ≥ F`), **fail** (`g ≤ −c`, back through the level past the guard), and **retest** = a tick with `g ≤ 0` while the price has not yet failed (touches the broken level back, price on the Above side before it):
  - **A (far at once)** = far before any retest and before fail;
  - **B (retest, then on)** = a retest occurs, then far before fail;
  - **C (pierced and came back)** = fail before far (sub-flag `C+` = far reached later inside the 60 min; `C_re` = a retest preceded the fail, i.e. the «retested and went back against the trade» reading);
  - **E (stall)** = none of far / fail in 60 min (sub-flag `E_re` = retested);
  - D as above.
  The five classes are exhaustive and exclusive; N per 100 breakouts printed for T, T25, T26 and per line.
- **Fat** = peak depth beyond the level within 60 min of `tc`, `MFE_b60 ≥ T_fat` NATR. **T_fat is set in two steps, both before any feature is looked at:** (i) the pooled distribution of `MFE_b60` in NATR over P_L ∪ P_O of block T is printed (quantiles only); (ii) `T_fat` = the integer NATR value closest to the pooled 90th percentile, registered as an amendment in the Chronicle before § 5 is run. Rationale: the pooled P90 gives ≈ 100 fat breakouts, the unit of the owner's «из 100» reads; the engine ladder tops out at 5 NATR from entry. Never re-chosen after § 5.
- **Plant test (before the real run):** synthetic tick paths with known class for each of A, B, C, C+, C_re, D1, D2, E; chatter cases (±1–2 ticks around the level, around `+c`, around `−c`) must not create a retest / fail / break; a path that touches `g = −c + ε` must not fail; far at exactly `F` counts; the classifier must reproduce all planted labels. Code `tools/p42/tk990/classify.py`, tests `tools/p42/tests/test_tk990_classify.py`.

## 3. Per-breakout path numbers (step 1, items 2 and the ceiling)

For every readable breakout, in the trade frame:

- Break-anchored (from `tc`), horizons H = 5 / 15 / 30 / 60 min: `MFE_b(H)` = max `g` in [tc, tc + H] in bps and NATR; `t_peak(H)`; `MAE_pre(H)` = the largest adverse move from `Pe` (price above `Pe`, bps and NATR) between `te` and the peak time (the stop that would have survived); the engine's own stop is 2,5 %.
- Entry-anchored (from `te`), the ceiling: `MFE_e(H)` = max over [te, te + H] of `(Pe − P)/Pe × 10⁴`, H = 5 / 15 / 30 / 60 min.
- What we took (traded breakouts): `gross`, `net`, `fees` (engine rows, ×5 as TK-985), bps of entry notional, exit kind, hold time; **captured share** = realised gross bps / `MFE_e(60)` (and per H).
- **Ceiling (counted first, in minutes, before § 4–7).** Per line, per sub-period: `left_i = notional_i × (MFE_e(H) − realised_gross_bps_i) / 10⁴` ($), pp a month = Σ `left_i` over fc = 1 trades / 2 500 / months × 100 (position = deposit, no leverage, simple sum per month then mean; same basis as TK-985 `x = pnl / 2 500`). Printed for H = 5 / 15 / 30 / 60, all trades, and the part from fat trades only. Read against the TK-984 gaps of § 0 at 500 $ and 2 500 $ (the pp is the same on engine fills; the TK-984 depth cost applies to market exits only — said once, no depth model run). A ceiling that is hindsight-only is labelled so; the reachable part is not claimed in step 1.

## 4. The owner's microscope (item 4) — before any average

Top 30 breakouts of P_L ∪ P_O (block T) by `MFE_b60` in NATR, one row each: coin, date and time GMT+4 (signal, entry, break), level, entry distance, `MFE_b60` bps and NATR, time to peak, `MAE_pre`, what we took (gross / net bps, $ at 2 500 $, kind, hold) or «not traded: reason» (P_O reason, or fc = 0 busy), class, and per row `retest first?`. Then the pooled quantiles and `T_fat` (§ 2).

## 5. What the fat ones share (item 5)

Fat vs not-fat over P_L ∪ P_O of block T, **features known at the entry only** (strictly before `te`, from ticks / bars / stored engine columns). Each feature has ONE binary cut, fixed here (median = pooled median of the block, computed once and printed):

| # | feature (E = at entry) | cut |
|---|---|---|
| E1 | hour block of the signal, GMT+4 | 04–12 / 12–20 / 20–24 (night skipped by the lines; P_O night rows are a 4th level only for P_O) — 3-level, reported as 3 rates |
| E2 | hot last hour (`h3` of `ftab-live.csv`) | = 1 |
| E3 | coin 24 h trade count (`nc24`) | ≥ median |
| E4 | NATR30 | ≥ median |
| E5 | entry distance to the level in NATR (`−g_e` / NATR) | ≥ median |
| E6 | level setup age (`setup_age_min` of the `age` row) | ≥ median |
| E7 | pivots in the level (`members`) | ≥ 3 |
| E8 | cascade width % | ≥ median |
| E9 | longest gap between pivots (`max_gap_min`, TK-863 «first pivot far from the rest») | ≥ median |
| E10 | consolidation share in the 120-min band (`share_pct` of the `consol` row) | ≥ median |
| E11 | coin move in the trade direction over the prior 24 h (minute bars) | ≥ median |
| E12 | coin move in the trade direction over the prior 15 min (ticks) | ≥ median |
| E13 | BTCUSDT move in the trade direction over the prior 60 min | ≥ median |
| E14 | coin identity: a coin with ≥ 2 breakouts in block T = «repeat coin» vs one-off | share of fat breakouts per coin tabulated (concentration), not a binary test |

Features from the first seconds after the break (K, known at `tc + 10 s`, label = **continuation** `MFE` from the price at `tc + 10 s` over the following 60 min, fat_K = same `T_fat`): K1 depth `g` at `tc + 10 s` (≥ median), K2 tick count in [tc, tc + 10 s] (≥ median), K3 taker-sell share of the notional in [tc, tc + 10 s] (≥ 0,6; the aggressor bit of the tape). The K label starts at `tc + 10 s`, so the feature window and the outcome window do not overlap.

Read per feature: «of 100 fat, N have X; of 100 not fat, M have X», Wilson 95 % intervals, n of each group; the difference in pp with a permutation band (fat labels shuffled 5 000 times; the band for the MAX |difference| over the E block gives the best-of-many threshold; E block = 14 degrees of freedom: E1 = 2, E2–E13 = 12, E14 is a concentration table, not a test; the K block = 3 binary features with its own band; trials printed = 14 + 3). Year stability: T25 vs T26 same sign. A feature is shown as «visible» only if its difference is outside the max-band AND the same sign in both sub-periods; anything else is «not separated» or «framing» (В-264, preferences п. 48). K features are a separate block.

## 6. How often (item 6)

Fat breakouts per month (block T) and per coin, split P_L / P_O; counts per month printed next to total breakouts and our trades; how many fat were on signals not traded and why (§ 1 reasons); how many months have ≥ 1 / ≥ 3 / ≥ 5 fat. «Every month or a few episodes a year» answered from the monthly counts, per line.

## 7. Outputs

`docs/findings/fat-breakouts-2026-12-11.md` (answer first, then tables), card `kb/task/TK-990.md` (status, «Дальше», «Weak points»), tables ≥ 100 rows to the srv DB / `/data/tk990/out` with a pointer (В-179), Chronicle: this prereg as a section before the run, the `T_fat` amendment, the result entry. Ends with hypotheses as vessel rows (vessel, reason, pp a month, ceiling, data), not with a rule. Money lines: wins / small minuses / stops as separate lines with counts, per month. Compute: srv units `tk990-*`, ≤ 2 cores, MemoryMax 8G, Nice 10.

## 8. Limits stated in advance (no «not seen» without them)

- Population is the stored engine trades only; signals the stored cells never traded are not in it (no sig-cache stored; engine dump = next step). The coverage share is a result, printed.
- Hindsight ceilings are bounds, not income; no fill model, no depth, no fees on the hypothetical hold; the MDE of a feature at n ≈ 100 fat vs ≈ 600 others is ≈ ±10 pp (Wilson) — a feature below it is «not separated», not «absent».
- K features are the only ones usable after the entry; they describe, they do not select a rule.
- Block M (Jan–Jun 2025, minute bars) cannot see sub-minute order inside a bar: MFE and ceiling only.
- 2026 is read to 13.11; the forward dates (14.11–04.12) are untouched.

## 9. Open points for the critic (answer before compute)

1. `c` = 0,15 NATR (≥ 3 ticks), `F` = 2 NATR, break window 120 min, post-break window 60 min — one value each; any change now, none after.
2. The retest definition (`g ≤ 0` after Above, before fail) and the A / B / C / E split; the two readings of the owner's sentence.
3. `T_fat` rule (P90 → integer NATR, amendment before § 5).
4. Feature list and cuts (E block 14 degrees, K block 3, own bands); the max-|difference| permutation band as the best-of-many guard.
5. The ceiling arithmetic (hindsight, entry-anchored, pp = Σ left / 2 500 / months) and its label.
6. Population: P_L + P_O only, coverage printed, signals never traded by any stored cell reported as missing.

## 10. Amendments of round 1 — written before any number; they supersede the lines they name

Critic `thr_ze86mztkv6` round 1 = PASS with 8 items taken verbatim; coordinator `thr_ty6ae9r46y` on item 1. Same commit as this text, before the compute.

1. **Owner's second sentence — four pictures, none collapsed** (critic: his first sentence is in the trade direction, so «немного касалась пробивного уровня, ретестила и шла опять вниз» = barely pierced, retested, went BACK against the trade; coordinator: do not collapse to one reading). The owner picks from one table, «из 100 breakouts» each, with how the trade ended (wins / small minuses / stops, n and pp a month, separate lines):
   - **P1 far with, at once** = class A (+ `A_near`, item 7);
   - **P2 far AGAINST beyond the setup** = flag `adv_far`: the price reaches `g ≤ −F` (2 NATR on the far side of the level, the trade's stop side) anywhere in the life window [signal, tc + 60 min] (or [signal, signal + 120 min] if it never broke); split by «had broken first» (class C+adv) / «never broke» (D1+adv);
   - **P3 pierced a little, retested, then WITH the trade** = class B;
   - **P4 pierced a little, retested, then AGAINST the trade** = the union **D2 ∪ C_re** (touched `g ≥ 0` or broke, came back to the retest band, and failed or never confirmed), printed as ONE row under the owner's words, with its parts.
   The partition A / B / C / E / D of § 2 stays (exclusive, exhaustive); P2 is a flag over it and overlaps C, D1, E.
   **Class × vessel table:** per class and line, wins / small minuses / stops as three separate lines, n and pp a month, by year and by month (traded fc = 1 breakouts only; not-traded classes get counts). § 0 gets the second vessel: **stops / small minuses** (P2, P4 and C live there), beside wins.
2. **Fat unit.** Position = deposit, so the money of a breakout is bps. **Primary fat** = `MFE_b60` in bps ≥ `T_bps` = the pooled P90 of `MFE_b60` (bps, block T, P_L ∪ P_O) rounded to the nearest 10 bps. **Second line** = NATR-fat (the § 2 rule, integer NATR nearest the P90 of `MFE_b60 / NATR`). Both thresholds are fixed in a Chronicle amendment before § 4 and § 5. E5 (entry distance) is in bps. A scale feature (E4, E5, E8, E11, E12, E13) is «visible» only if its sign agrees under both labels (an NATR-fat shares a denominator with E4, E5, E8: association by construction). Trials printed for both lines; the max-band is on the primary label.
3. **Order of reads.** pooled quantiles → `T_bps` / NATR threshold amendment in the Chronicle → only then § 4 (top-30; it shows coin, hour, entry distance and class, which are features) and § 5.
4. **Clustering.** The permutation band shuffles labels by day blocks: 5 000 circular shifts of the fat-label vector ordered by signal time (days stay intact, the labels' day clustering is preserved, alignment to the features is broken); the max |difference| over the E block under these shifts is the band. Printed beside the fat set: distinct days, distinct coins, top-3-day share (10.10.2025 is in block T). A feature is «visible» only if it also holds with the top day removed.
5. **Ceiling rows.** Besides the hindsight bound of § 3 (a bound, not a gate, since a hindsight Σ over all trades exceeds any gap), the row that matches the vessel reason: **perfect classifier + fixed far take** = Σ over fat traded (fc = 1) of (take at depth `T_bps` beyond the level − realised gross, bps of the entry notional) as pp a month per line and sub-period, against the gap to the next rung; the take price = `L × (1 − T_bps / 10⁴)`, filled at its price (gross, no slippage; fees as the engine's maker take). Beside it: **of 100 fat traded, N had `MAE_pre` ≥ the stop distance (2,5 % = 250 bps, the engine's hard stop) before the peak** — reachable only by sitting through (the owner's «пересидка»), not counted as room — and N that ended as a stop. Quoted beside, no recompute: TK-985 part 3 «far take alone» (s 2,5 m 2) vs base, month %, Aug–Dec 2025 / 2026: K0N + e +4,43 / +3,41 vs +3,05 / +3,25; K5N + e +4,49 / +4,29 vs +3,85 / +3,90. Label: engine fill line (the fill-line audit TK-989 is open).
6. **Population in the headline.** «How often» and «can we catch more» are answered among breakouts that some stored cell traded; no «rare / every month» statement about all breakouts. Printed per window: the count of entry-rejected signals (zone / beyond, `short-entryrej.csv` + the meta counter) — the at-once fattest may sit exactly there; they are named as missing, never filled.
7. **Retest chatter.** A return that misses the level by ticks is class A (`g ≤ 0` kept). New sub-flag **`A_near`**: after `g ≥ 2c` the price came back to `g ≤ +c` before far (counted, with a plant case: a path that reaches `2c`, dips to `+c`, never to 0, then far = A with `A_near`; the same dip to 0 = B).
8. **Small.** One breadth feature **E15** = number of other coins with a candidate signal within ± 5 min of the signal (`ftab-live.csv` candidates of the K0N batch), ≥ median; trials printed 15 (E1 = 2, E2–E13 = 12, E15 = 1) + 3 (K). `fat_K` gets its own pooled P90 of the continuation `MFE_k` (bps), fixed in the same amendment (the depth threshold does not transfer).

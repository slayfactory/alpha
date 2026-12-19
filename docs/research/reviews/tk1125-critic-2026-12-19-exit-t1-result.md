# TK-1125 critic: T1 result «не закрывать ниже входа» (PS-1430, L-1032) — FIX

Date 2026-12-19. Role: critic (read only, no run). Read: branch `t3/tk1125-exit-target-coin-audit` @ 9b0d6c8a1 — `kb/task/TK-1125/exit-and-coin/README.md` § 6, `t1/exitt1.md`, `t1/exitt1.csv`, `t1/exitt1-coins.tsv`, `t1/exitt1-forced.tsv`, `src/wickwalk/exitcarry.rs`, `src/wickwalk/exitt1.rs`, commit 7c61e1922 (swept R1′ table); Chronicle PS-1430, L-1032; critic records `tk1125-critic-2026-12-19-exit-coin-audit{,-2,-3}.md`.
Owner words: «а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал… за пару минут!» · «вот тебе тейки на тесты» (В-345).
All numbers below are recomputed from the committed tables (measured), except the `z` without the flagged exits (model: T1 side changed, the R1′ draws kept as stored, `sd` recovered as (pooled change − draw mean) / z).

**Verdict: FIX.** The label V0 and «не ясно» follow the registered rule. But the reading's central caveat is wrong in direction: the cache does not bias money only AGAINST T1. Carried exits lifted above the floor by a later window's centre are booked at the new window's price after an unobserved gap; they carry most of the phase-750 pair's B result, and without them no choice is above the bar. README § 6.4 and L-1032 must say so, and the raw-tape read must cover these exits as well as the open positions.

## Answers to the five questions

1. **Does the verdict follow from PS-1430?** Yes. V1 needs ≥ 75 % of k = 8 choices above the bar with both months positive, i.e. ≥ 6; the count is 2 at every margin. 0 are below the low bar, so it is not VC. The label is V0. A5 is registered as «if V0, add the open bound; over the bar in any choice → read the raw tape before any reading»: it fired, so «не ясно» is the registered outcome. The choice names match: `r3` = `r0`, `r2` = `W10s10` (trend-filter SPEC line 26). One sentence the prereg asks to print is wrong: «money biased against T1» (item F1).
2. **Without QUSDT.** At m = 0, summed over the 8 choices: A +17 933 → +12 471 $ without QUSDT, B +12 758 → +4 191 $. Per choice, A stays positive in 7 of 8 and B in 4 of 8 (README is right). The phase-750 pair stays positive in both months without QUSDT (A +2 660 / +2 284, B +3 070 / +3 618). Its pooled `z` drops by about 0.56 / 0.73 to 2.40 / 2.37 (model), still above the bars 1.90 / 2.03. **So the label stays V0 and the same 2 choices stay above: QUSDT does not decide the label.** QUSDT is up in 15 of 16 parts across 11 – 24 touched positions per part, so it is a broad gain on one coin. The one exception is the A short carried for 402 h (+1 144.65 $ at m = 5 / 10), which belongs to F1. The «46 %» is a share of a net sum that includes negative parts; report it as +14 029 $ next to the positive and negative part sums instead.
3. **Does the open bound (24 of 24) mean marks on still-open positions drive the result?** No. The open marks are NEGATIVE in every part (−695 … −11 670 $) and pull the result down. For example, B `r0-ph0` m = 0 has 7 open positions at −2 060 $ against a change of +334 $. What lifts the result is F1. A5 firing 24 of 24 is nearly automatic: the bound adds +1.0 … +3.7 to `z`, because the bound equals 1.0 … 3.7 R1′ standard deviations. It is also one-sided: every T1 open position is assumed to reach its floor, while the R1′ open marks and the F1 bonus are left as they are. So «over the bar with the bound» tells us only that the open positions decide. It is no support for T1, and the reading must not cite it as support.
4. **Is the raw-tape read the right next step?** Yes, but it must answer three questions, not one (F4). (a) The open T1 positions: does the price reach the floor before month end? (b) The carried exits lifted by the centre: at what price would the resting order really have filled? (c) The R1′ carried positions on the same tape. Then re-label by PS-1430 unchanged.
5. **Did the swept table change the null?** No, by code reading (F5). For every delay it gives the same first centre exit at or after `t_close + d` over the same stream (the base window, then the later windows), the same open mark (the last cached print, one maker fee) and the same random stream. Each touched position takes one `splitmix` call, and its index maps to the same delay through the rank of a stable sort. The new logic is only the memo; the test `the_r1p_table_sweeps_the_delays_and_equals_the_single_delay_result` compares the memo with a fresh single-delay search. No run compared the old loop with the new table on real data. This changes how the draws are computed, not what they are. Note it in the card as a post-prereg implementation change, with no effect on the label.

## Items

**F1 (major, changes the reading).** Gap bias runs both ways. `walk_tapes` (`exitcarry.rs:113-140`) books a carried exit at `e = order_at(…)`, the order price at the first print through it. In a later window that is `max(centre of THIS window, floor)`, and the centre is the new window's own grid (`order_at`, line 85). A position is carried because it is below its floor at the end of its window. So a carried exit lifted ABOVE the floor (`at_centre = true`) means the price crossed the floor while the cache saw nothing. A real resting order at `max(live centre, floor)` would most likely have filled at the floor (≈ +m bps, about 0 $). The exception is the live centre lagging above the price at the crossing; then the fill lands between the floor and the booked price. The cache books the move across the whole gap instead.
* Count (carried, `at_order = true`, `at_centre = true`; the sum is `$` above the floor `$`):
  * B `r0-ph750` m0: 4 exits, +2 557 of +3 643 $. One position, 1000000BOBUSDT long 8 lots after an 86-h gap (0.015402 → 0.024890), is +2 463 $.
  * B `W10s10-ph750` m0: 3 exits, +3 195 of +5 150 $ (BOB, 10 lots, +3 137 $).
  * A `r0-ph750` m0: 6 exits, +1 516 $. IRYSUSDT short after a 123-h gap: +791 $.
  * A `W10s10-ph750` m0: 5 exits, +1 193 $.
  * A `r0-ph0` m0: 5 exits, +811 $. At m = 5 / 10 these include the QUSDT short with 5 lots, 402 h and worst mark −9 655 $, which ended +1 145 $.
* Pooled `z` with these exits put at the floor (model): `r0-ph750` 1.40 / 1.52 / 1.53 against the bar 1.90; `W10s10-ph750` 1.63 / 1.63 / 1.65 against 2.03. That is **0 of 8 choices above the bar**.
* With only the first-print subset (`gap_exit = true`) at the floor: 1.80 / 1.96 / 1.93 and 2.04 / 2.02 / 2.06. That is right at the bar, 3 of 6 rows over it.
* The pair's «above» therefore rests on a handful of gap bookings, mainly one BOB position per B part.
* Fix: in README § 6.4 and an amendment to L-1032, replace «money is biased AGAINST T1» with «biased against T1 on the open positions, FOR T1 on carried exits lifted by the centre». In `exitt1.md`, print per part the count and `$` above the floor of those exits and the `z` with them at the floor.

**F2 (reading).** Do not cite A5's «24 of 24» as support (see answer 3). Write in its place: the open marks are −695 … −11 670 $ per part and decide B. For example, B `r0-ph0` would be +2 394 $ instead of +334 $ if all 7 open positions reached the floor.

**F3 (reading).** QUSDT: replace the «46 %» line with the counts in answer 2. State that without QUSDT the label and the 2 choices above the bar do not change (model). BOB (F1) is what moves the pair in B.

**F4 (next step; what the raw-tape read must answer).** Read it per unique position. The 8 choices share positions, so the list is a few dozen positions, not 16 × 19.
* (a) Open T1 positions (`at_order = false`, 5 – 19 per part): the first floor print before month end, its time and the `$` at the floor. This replaces the bound with a measured sum.
* (b) Carried exits lifted by the centre (`at_centre = true`, 3 – 12 per part; BOB, the QUSDT short, IRYS, AGT, IDOL, INIT, AIN, PTB): the first floor crossing in the gap and the live centre at that moment, which gives the real fill price.
* (c) The R1′ carried positions (13 – 21 in A, 7 – 17 in B) on the same tape, so that both arms of the comparison come from the same data.
* Then re-label by PS-1430 with nothing else changed, and send the result to the critic.

**F5 (record).** In the card, record the swept table (7c61e1922, after PS-1430) as a post-prereg implementation change that does not change the null (answer 5).

**F6 (minor, output bug).** In `exitt1.csv` the column `z_with_bound` holds the bound `$` and `above_with_bound` is empty (`exitt1.rs:740-746` writes `rw.bound` and a trailing empty field). The `exitt1.md` A5 table is correct. Fix the CSV writer.

**F7 (minor, evidence).** The claim «base rows byte-identical (`cmp`) to the stored walks» has no output on disk: `t1/wall.txt` holds only the md5 of `cells.t1`. Put the `cmp` lines in `wall.txt`.

**F8 (minor, capital).** T1 ties up capital that the % column does not count. At A `r0-ph0` m0 the capital·hours locked are 2.37 M $·h. Over a 720-h month that is about 3 290 $ on average (model), against about 19 500 $ of touched-coin capital (2 838.95 $ / 14.56 %). There are also 95 – 306 joins per part: later fills of the coin while a carried position is open, which means two positions on one coin, outside the one-position rule. Print the % with the carried capital included.

## Per month, the base part (`r0-ph0`, the part of the −3 738.10 $ A / −2 812.44 $ B below-entry loss), m = 0

| month | T1 change `$` (share of the loss recovered) | open at the end (mark `$`) | change with the F1 exits at the floor (model) |
|---|---|---|---|
| A | +2 838.95 (76 %) | 9 (−1 307.54) | +2 028 (54 %) |
| B | +334.00 (12 %) | 7 (−2 059.80) | +165 (6 %) |

Base and T1 touch slightly different sets (198 / 190 touched against 195 / 179 below entry), so the shares are approximate.

## Summary lines

* **Scope vs owner words:** in scope. T1 answers «почему достижение тейков ниже входа любого?» directly. But for «провал… за пару минут!» the floor turns a two-minute dip into holds of up to 402 h, with worst marks down to −9 655 $ for one 5-lot position and ≥ −17 346 $ gross per part (A `r0-ph0` m10). The owner should see the MAE and the hold next to any money figure.
* **Speed first:** read only, no run. The next step (F4) is one tape read over a few dozen unique positions plus one re-label, a small fraction of the 143.4-s T1 stage; no new grid is needed.
* **False positive:** the phase-750 pair «above the bar» is likely a gap artefact. Booked at the floor, the carried centre-lifted exits leave 0 of 8 choices above the bar (z 1.40 – 1.65 against 1.90 / 2.03, model); one BOB position makes +2 463 / +3 137 $ of the B result.
* **False negative:** if the 5 – 19 open positions per part do reach their floors on the raw tape, B could recover far more (for example `r0-ph0` +334 → +2 394 $). V0 on the cache does not rule T1 out; the tape read decides, and it must cover both directions (F4 a–c).

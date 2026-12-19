# TK-1125 critic, second reading: trend filter result (PS-1424 + A1 = PS-1425, L-1028) — FIX

Read: branch `t3/tk1125-trend-filter-regime-checks-3` @ b6fb56bd0 (git show, no checkout): `kb/task/TK-1125/trend-filter/README.md`, `SPEC.md` § 8 and § 13, `run/r4-by-part.csv`, `run/t1-qusdt-b2usdt-by-part.csv`, `src/wickwalk/regimeshift.rs`, `regimer4.rs`, `regimenull.rs`; Chronicle PS-1425, L-1028. First record: `tk1125-critic-2026-12-19-trend-filter-result.md`.

Owner words: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «я вроде говорил что если идёт ровно и даёт пики это наше».

**Scope vs owner words:** in scope. 10 concepts × 94 cells titrated; his regime (C8 / C8q) now has a size-matched answer and the per-fill answer. Nothing outside his words was added.

**Speed first:** checks + R4 chain 495.4 s, R4 draws 15 100 part-draws/s (measured), under my 40 s model ×1.3. The items below are reads of stored draws or one small amendment; none needs a walk.

## First-record items: closed?

| item | state | why |
|---|---|---|
| FP1 C8 / C8q «beyond random» | closed | z16 R1 −0.37 / +0.39, R4 −0.29 / +0.31 at the picks; 0 of 8 parts below the R4 p5 |
| FP2 TC = «hurts» | closed | 51 C-R2 only, 10 C-R1 only, 12 C-R4; matched-only 23; sentence withdrawn |
| FP3 C4 one observation | partly | distinct values (4 B, 6 A), coins, fills per part given; positions / wick episodes still not counted (FIX 3) |
| FN1 split pass | closed | README § 3 and L-1028, with the R2-degenerate caveat |
| FN2 11 cells above R1 | closed as asked; reopened by FP1 below | 8 above both bars is not robust to part dependence |
| FN3 per-fill | closed | § 6, ten picks, pooled and per coin |
| FN4 chance 0 / 0 vacuous | closed | § 7; but see FN1 below: the L4 chance count as planned would be biased low too |
| Verdict 5 R4 registered | closed | PS-1425 stamped 10:10 «до счёта»; R4 code commit 11d07c3b3 at 10:34, run after |
| Verdict 7 checks | closed | E2 8/8, E3 / E4 0 over a cent, E5 604 of 2 040 834, tiers 10/10, r3-short 0 of 6 657 |

## Is the R1 + R4 reading inside the rule as amended

Yes, as a side reading. PS-1425 was written before R4 ran (10:10 vs code 10:34). It does not change the registered labels; it says «No verdict follows from R4». Its bar is stricter than R1 alone: max(R1 p95, R4 p95), min of the p5s.

But it was written AFTER the C4 numbers against R1 were seen. My first record printed C4 z16 on R1 10.8 / 11.0. In `r4-by-part.csv`, month B y90 is above the R1 p95 in 8 of 8 parts. So the T0 → T1 move of C4 was predictable when A1 was written. The change that makes it happen is «every part counts», not R4 itself. Under R1 alone with every part counted, C4 is already T1. R4 only lowers month B from 8 to 6 parts. The label earns «L4 T1, an amendment reading of a cell already seen», not «registered T1». The README and L-1028 state the registered T0. But README § 11 («label `T1`») and answer 2 drop the qualifier.

## False positive

1. **z16 and the best-of-94 bars assume 16 independent parts. The observed parts are not independent.** The R1 and R4 draws are keyed by the part label: `part_h = fnv(label)` (`regimeshift.rs:149`, `regimenull.rs:330`). So the draws of `B-r2-ph0` and `B-r3-ph0` are independent. The observed `m_p` of C4 is identical in the two (0.859267 both, all four phases of B). For other cells, `r3` fills are 0.89 – 0.92 of the `r2` fills. The null sd of the 16-part sum is therefore too small, and every observed z16 is inflated by √(16 / k), where k is the effective number of independent parts. The registered § 5 design has the same flaw; I missed it in four spec readings.
   Bound (model): C4 stays above the R4 bar 3.35 while k > 2.4 (8.58 / 3.35 = 2.56 → k > 16 / 2.56²). With only r2 = r3 pairing (k ≈ 8), the eight cells «above both bars» keep 2 – 3: C4 ×2, and `c2-w240-lo70-hi90` needs k > 6.4. `c3-w30-q95` needs k > 7.6, `c1-w30-q90` > 10.1, `c3-w30-q85` / `q70` > 11.4 / 11.7, `c1-w30-q98` > 15.8. Those six fall below. Month B of C4 may be near k = 2 (two coins, 2 – 5 refused fills per part, the same wick events at four phases). At k = 2 the z is 3.03, below the R4 bar. So «8 of 11 above both size-matched bars» is not safe, and C4's pass is not decided until FIX 1. The same inflation sits in the negative z16 of C8 / C8q (−12.45 etc.).
2. **The «≥ 6 of 8 parts» counts (a_M, C) are about «≥ 3 of 4» when the r2 / r3 pairs are equal.** At C4 month B the six parts above the bar are 4 `r3` + 2 `r2` of four phases. In `r2`, ph0 is 0.859 against an R4 p95 of 1.243, and ph250 is 1.311 against 1.514: both below. The `r2` null is wider (more fills, same refusals). So the 6 is 4 phases in one base plus 2 repeats.
3. **«Two T1 cells» is one finding.** y90's refusals lie inside y80's. qy has only these two values, so their being neighbours is the whole qy axis. Along W the pattern does not repeat (w120-y80 z16 R1 2.81, w60 0.76; w60-y90 is TC), and e25 is empty. Each cell makes the other «not isolated» only through nesting. The label earned: «one C4 setting at W = 240, isolated along W, carried by 2 coins (B) and 1 coin (A, y80 only)». y90's T1 stands on month B alone, since A is H0. y80's month-A H1 stands on AINUSDT crossing +1 pp: +1.37 at y80, +0.94 at y90 and thus «mixed». That is a knife edge on one coin.

## False negative

1. **The L4 by-chance count, as planned (path d: «draw-grids of R1 and R4 read with the L4 rule»), would be biased low.** The draw-grids use part-independent draws, so a null cell rarely gets ≥ 6 of 8 parts above p95. The observed cells get there through dependent parts. Under independence ≈ 0.09 null T1 cell-months in 188 (model: ≥ 3 of 4, 0.05³). With fully dependent parts it would be 9.4. The missing count does not by itself make T1 unreadable. It is only informative with a null that keeps the cross-part dependence, so computing it from the present draws would mislead.
2. **What would decide C4 cheaply and was not done:** the reading on one part per month. Take, for example, each of the four phases of `r2` separately: z over 2 parts (A + B) against the same stored R4 / R1 draws, and its best-of-94 bar on the same statistic. That removes the dependence by construction, at seconds of cost.

## Verdict: FIX

1. Register a one-paragraph amendment A2 (`psec add --prereg`) before computing. For each of the 8 (base, phase) choices, compute z over the 2 parts of that choice (one per month) on R1 and R4, with its best-of-94 bar from the stored draws. C4 «above the bar» is read only if it holds in ≥ 6 of 8 choices. Print the same for the 11 cells. Until then, README answer 2, § 5, § 7, § 11 and L-1028 say «z16 assumes independent parts; r2 / r3 parts are equal for C4: not decided».
2. README answer 2, § 2 and § 11, and L-1028: «L4 T1 (amendment reading, A1 written after the C4 R1 z was seen; registered label T0)». Use «one C4 setting at W = 240 at two nested thresholds», not «two T1 cells». Add the knife edge of y80 month A (AINUSDT +1.37 vs +0.94 pp).
3. Count the wick episodes, not fills: the number of distinct gate runs holding the refused fills of QUSDT, B2USDT and AINUSDT per month (from `gate-<cell>.csv`). The month-B T1 should be stated as «N episodes on 2 coins».
4. README § 7 and path (d): the L4 chance count needs a null that keeps the cross-part dependence. The present draws, keyed per part, would understate it. Say so, and drop «draw-grids read with L4» as the plan.

## C8 / C8q, the owner's regime: final reading

At W = 240, s = 1 (the picks), keeping only «ровно и даёт пики» cancels 60 – 76 % of fills. It loses what a random skip of the same count, clustered or not, loses: z16 ±0.4, 0 of 8 parts below the R4 p5, and FP1 shrinks that further. Per fill, the kept set is not richer: 4 pooled readings split 2 : 2, per-coin medians −8.4 … +18.5 bps. Label: «not separated from cancelling fewer fills; no per-fill edge». The 5 C-R4 cell-months (W = 120 or s = 3) read «loses beyond a clustered same-count skip in one month», with the ≥ 3-of-4 caveat (FP2). It is a «no» for this way of reading «ровно», not for his idea. `Qt_W` and `Y_W` are relative to the coin's own recent past, so «ровно» here means «calmer than usual for this coin», not flat in absolute terms.

## Development paths (a direction, not a closure)

* Best working variant: C4 W = 240, pending FIX 1. If it holds on one-part-per-month z, the registered conditional step (SPEC § 13: months 14.07 – 13.08, 14.08 – 13.09) covers the y90 pick only. y80 there needs its own registration. Count episodes and coins, not fills.
* A dependence-keeping null (R5): one calendar-time circular shift of the coin's gate-minute mask per (draw, coin, month), shared by all 8 parts. Accept a draw only if the refused count is within ±20 % of the cell's (size-matched). This one null serves FIX 1, the L4 chance count, and every future grid of this kind.
* The owner's regime: C8a with coin-absolute quietness (spec § 3), and the per-fill test on the kept set directly (money per kept fill vs a same-count random kept set). His «наше» is a claim about kept fills, not about refused ones.
* C3 w30 q95 as a capital / size lever: its R4 pass does not survive k ≈ 8 (needs k > 7.6). Read it as «costs about nothing per money», not «above the bar».

# TK-1125 exit and coin: spec of four candidate tests (T1 – T4), revision 2 — written, NOT registered, no walker cell run

Status: revision 2 (19.12.2026) after the critic's record `docs/research/reviews/tk1125-critic-2026-12-19-exit-coin-audit.md` (verdict FIX, F1 – F6 applied; each is marked «F1» … «F6» below). Revision 1 was written before any count of this audit was read; the grids of T1, T2, T3 and the label rule are unchanged from it (fixed before any count); the T4 grid was cut by F4 AFTER the counts were read (marked there). The cheap arithmetic the critic asked for (the T1 return count, the T2 / T3 lots removed) was run on the stored positions before any walker cell: § 1. Decision card: `kb/decision/В-345.md`. Rules fixed before the audit run: `RULES-fixed-before-run.md` (committed first).

## 0. Owner words (verbatim)

«написано "лимит на цели", то есть вышли по целям, дошли до тейков. а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал. и не за час два, а за пару минут!» · «также отрыв от калмана значительный. ужно проверять» · «+характер монеты надо смотреть. на истории же видно что монета даёт не шпили а палки с выносом стопов без резкого возврата» · «вот тебе тейки на тесты».

Scope vs owner words: four tests, one per thing he named — the target below the entry (T1), the fast drop («за пару минут», T2), the distance from Kalman (T3), the coin character (T4). Nothing else is added. «Тейки на тесты» is read as «takes for the tests» (candidates to titrate), not as «take-profit» (the engine has no take from the entry: the exit is the live centre, `position.rs` header).

## 1. What the audit counted (descriptive; the tables are in `README.md`, `summary.md`, `t1-return.csv`, `t23-lots.csv`)

Shown part r0-ph0 of the stored one-position walks, month A / month B.

* **The cause.** The «target» is the base's Kalman centre (`position.rs:284-287`, `kernel.rs:101-153`, gain 0.05, 20-s memory); no take from the entry exists («no take from the average entry», `position.rs:4`). A falling price pulls the centre under every entry.
* **(a)** closed below the average entry: A 195 of 759 (−3 738.10 $), B 179 of 633 (−2 812.44 $); all closed «на цели». **Identity, not a finding:** every one of them had the live centre under the average entry before the exit (195 of 195, 179 of 179), none of the 1 004 clear positions did — the exit fills AT the centre, so an exit under the entry means the centre was under it.
* **One-fill losers:** about half of the below-entry positions have ONE fill: A 94 positions −667 $, B 95 −530 $. No guard on adds (T2, T3) can touch them; only T1 and T4 can. The ≥ 2-fill losers carry A −3 072 $ (101), B −2 282 $ (84).
* **(b)** a fall of ≥ 4 % from the first fill within 5 min: A 66 of 101 closed below entry (−3 052 $), B 53 of 77 (−2 148 $); under 0.5 %: A 13 of 260, B 24 of 249. Partly mechanical (a below-entry exit needs a fall; the table is capped at the exit).
* **(c) the Kalman distance at the first fill — the share is flat, the money is not (critic § 1.3).** Share closed below entry: A 23 – 32 %, B 21 – 32 % in every band (binomial SE ≈ 3 pp at n ≈ 150 – 250, 9 – 11 pp at n = 28 / 16: «none larger than about 10 pp between the end bands»). Net `$` per position RISES with the distance, and the loss per losing position deepens 4 – 10 ×:

| Dk band (bps) | A positions, $ / position | A below entry, $ / position | B positions, $ / position | B below entry, $ / position |
|---|---|---|---|---|
| < 100 | 181, +0.66 | 52, −7.18 | 251, −0.11 | 81, −6.06 |
| 100 – 200 | 227, +1.33 | 54, −15.75 | 156, +2.22 | 39, −15.80 |
| 200 – 400 | 213, +4.60 | 50, −27.46 | 153, +3.32 | 42, −24.66 |
| 400 – 800 | 110, +7.47 | 30, −28.70 | 57, +12.41 | 12, −30.21 |
| ≥ 800 | 28, +11.06 | 9, −31.15 | 16, +4.30 | 5, −61.39 |

  So Dk works as a size / volatility scale, not as a marker of the losers: a guard on a large Dk removes the biggest winners together with the biggest losers. **Dk is the rung depth from the fill-second centre** (the stored decision-second centre equals the live centre at the fill second: 0 of 759 and 0 of 633 differ), it separates nothing from the ladder depth. The «centre travel after the first fill ≥ 800 bps» table (A 33 of 37, B 21 of 28 below entry) is an **outcome measure, not a predictor** (it contains the exit price): no test uses it.
* **(d)** coin character by the rule fixed before the `$` (R < 0.5 «stick», ≥ 5 earlier fills): A 25 positions, 11 below entry (44 %) against 26 % for the spike class (z ≈ 2.0 on 25); B 36, 8 below entry (22 %) against 28 %. **A separates on 25 positions, B does not on 36: not replicated, too few** (not «does not separate»). Terciles of R are flat on the share (A 26 / 27 / 26 %, B 29 / 22 / 31 %), their net `$` per position has no common order (A 3.87 / 3.78 / 2.21, B 1.63 / −0.18 / 3.46).

### 1.1 The T1 return count (critic F1; first-order, own lots, floor from the average entry at the base exit)

Touched = base exit under the floor `A + 2.8 + m` bps. «Back» = the tape prints through the (tick-rounded) floor by more than half a tick at or after the base exit, inside the window's tape; «never» = it does not, and the walker would close the position as a taker at the window's LAST print (a forced close). Later adds of the window would lower a long's floor, so return times here are upper bounds. `T1 $` = the position's own lots at the floor (two maker fees) or at the last print (maker in, taker out).

| month, m | touched | back inside the window: n, base $ → T1 $ | never: n, base $ → T1 $ | all touched: base $ → T1 $ | longest hold of a never position | later same-window fills that would join (n, their base $) |
|---|---|---|---|---|---|---|
| A, 0 | 198 | 169, −2 508 → +10 | 29 (14.6 %), −1 231 → **−3 338** | −3 739 → −3 328 (+411) | 7 672 s | 8, +45 |
| A, 5 | 208 | 177, −2 449 → +99 | 31, −1 287 → −3 440 | −3 737 → −3 342 (+395) | 7 672 s | 8, +45 |
| A, 10 | 236 | 203, −2 381 → +208 | 33, −1 336 → −4 969 | −3 718 → −4 761 (−1 043) | 7 672 s | 10, +22 |
| B, 0 | 190 | 163, −1 442 → +13 | 27 (14.2 %), −1 372 → **−3 533** | −2 813 → −3 520 (−707) | 7 669 s | 17, −34 |
| B, 5 | 203 | 174, −1 419 → +92 | 29, −1 393 → −3 703 | −2 811 → −3 611 (−800) | 7 795 s | 20, −24 |
| B, 10 | 219 | 189, −1 396 → +177 | 30, −1 408 → −3 733 | −2 804 → −3 556 (−752) | 7 795 s | 22, −14 |

Of the positions that come back, 93 of 169 (A, m = 0) and 83 of 163 (B) do so within 60 s of the base exit; 1 – 2 positions need ≥ 1 h. **Reading (counts, not a verdict): the gain of T1 sits entirely in the positions that come back (+2 519 $ A, +1 454 $ B at m = 0 against their base); the 29 / 27 that never come back lose 2 108 $ / 2 161 $ MORE than the base, so the sign of T1 with the forced closes is +411 $ in A and −707 $ in B at m = 0: it flips between the months and with the forced closes removed it does not. By the rule of F1 this is «not decided» for every m; the longest holds are 2.1 h against 677 s / 767 s in the base.**

### 1.2 The T2 / T3 lot arithmetic (critic F3; action «no more adds until the position closes», § 3)

Per cell: positions with the trigger fired before the base exit, those with a lot removed, the lots removed, the stored `$` of those lots (the money change is the minus of it: the exit, the centre, does not change). Full table: `summary.md` (per month), `t23-lots.csv`.

| cell | A: fired, positions with a lot removed, lots, removed lots' base $ | B: fired, positions with a lot removed, lots, removed lots' base $ |
|---|---|---|
| T2 fall ≥ 0.5 % in 1 min | 483, 108, 184, +827 | 376, 75, 109, +499 |
| T2 fall ≥ 1 % in 1 min | 337, 63, 104, +636 | 240, 50, 73, +329 |
| T2 fall ≥ 2 % in 1 min | 189, 28, 43, +274 | 129, 21, 36, +135 |
| T2 fall ≥ 1 % in 2 min | 358, 64, 107, +661 | 252, 50, 73, +329 |
| T2 fall ≥ 2 % in 5 min | 211, 31, 53, +312 | 144, 24, 41, +147 |
| T3 Dk ≥ 100 bps | 578, 153, 259, +924 | 382, 95, 149, +579 |
| T3 Dk ≥ 200 bps | 351, 98, 170, +821 | 226, 62, 96, +393 |
| T3 Dk ≥ 400 bps | 138, 33, 50, +323 | 73, 24, 31, +220 |
| T3 Dk ≥ 800 bps | 28, 4, 5, +105 | 16, 8, 14, +74 |

(The other T2 cells are within these ranges; every one of the 26 cells has a POSITIVE removed-lot `$`, so the arithmetic money change is negative in every cell and both months.) Among the removed lots, those of positions that closed below entry did lose (A −135 … −568 $ for T2, −925 $ for T3 at 100 bps; B −204 … −425 $, −625 $), but the removed lots of the positions that closed clear of the fees won more: the adds that fall into a loss and the adds that fall into a win look alike when they are filled. **A1-until-close therefore needs no walker cell to be read: it loses money by arithmetic on the shown part, in both months. What is left for a walker cell is NOT this action: it is «rest of the window» (§ 3), an exit rule, or a coin gate.**

## 2. Base and parts

Base = `ctrl-live-onepos` (one net position per coin, one exit order at the live Kalman centre «Центр, как сейчас», no exit time-out: the owner's order В-333). Parts and choices as the trend-filter spec v7 (`kb/task/TK-1125/trend-filter/SPEC-v7.md` on `t3/tk1125-kalman-trend-concepts-v6` § 7): 8 choices = base `r3` / `r2` × phase 0 / 250 / 500 / 750, each with two parts (month A 14.10 – 13.11.2026, month B 14.09 – 13.10.2026). Every test is a cell of the walker (`src/wickwalk/position.rs`, Rust, В-339); nothing changes for the base cell. Money = per coin in % of its capital (В-337), counts per month, no average (В-322).

## 3. The four candidate tests

**Action A1 (T2, T3), defined (F3): «no more adds until the position closes».** At the trigger the unfilled rungs of this position's window are cancelled (the cancel arrives `lat` = 4 ms later: lots filled up to then stay); they are re-armed when the position closes; the exit order stays at the live centre as now. Then the exit time and price do not change and the money change is minus the stored `$` of the lots filled after the trigger: § 1.2 is that arithmetic. The variant **«rest of the window»** (the rungs stay cancelled to the window's end) also removes the NEW positions of that window and is not arithmetic (a later position loses its first lot and exits elsewhere): it needs a walker cell and is a separate cell family, not counted in § 4 until the critic asks for it. A stop or a taker exit at the trigger is NOT in this spec (В-333).

**What each test does with a position that never comes back (the owner's «no exit time-out», В-333):** T1 — the walker holds it to the window's tape end and closes it as a taker at the last print: a hidden time-out of the window length (up to 2.1 h in the stored windows; the live robot has no window end and would carry it); it is NOT removed or capped by the spec — it is counted per cell (forced closes, their `$`, their lots at the close, the fills of the window after the base exit that would join, the hold beyond the base exit) and the label is given WITH and WITHOUT the forced closes (§ 5). T2 / T3 (A1-until-close) — no change: the exit stays the centre. T4 — a refusal: no entry, no exit.

### T1 — the exit target never below the average entry plus fees (the owner's «а почему достижение тейков ниже входа любого?»)
* Rule: the exit order price of a long = `max(centre_tick_rounded, A + (2·MK + m) bps)`, a short = `min(…, A − (2·MK + m) bps)`, `A` = the position's average entry, `MK` = 1.4 bps, re-placed on every add (A moves) and at every second as the centre moves (the floor only lifts the order). Later fills of the window join the open position (adds) instead of opening a new one.
* Grid (fixed before any count): `m` ∈ {0, 5, 10} bps → 3 cells.
* Touched set: the positions whose centre exit was under the floor (A 198 / 208 / 236, B 190 / 203 / 219; § 1.1).
* **Controls (F2).** T1 is an exit-rule change of the whole population, not a trigger; its touched set is defined by the outcome (the floor never binds on a position whose centre never crossed A: 0 of the 1 004 clear positions), so «R1 random skip» and «R4 circular shift» are degenerate for it (R4 puts the floor where it does nothing, plus a few truly touched positions: a shrunk copy of the real effect with the same sign; R1 draws the floor offsets from the same gaps: the same defect; both would clear their bars almost automatically). **They are dropped for T1.** **R1′** = the same touched positions, exit at the CENTRE as now but delayed: the order is placed at `t_base_exit + d`, `d` drawn at random (500 draws, nested per (draw, coin, part)) from T1's own extensions (the return times of § 1.1, the window end for a never position): it answers «is the gain more than just holding longer?». Reported beside it: the per-coin sign count of the cell's money change, both months.
* Reads: money change with and without the forced closes, drawdown, forced closes, hold time. Cannot see: the cost of capital held longer; the later fills of the window that would join (A 8, B 17 at m = 0: their base `$` is NOT in the § 1.1 numbers).

### T2 — a fast-drop guard (the owner's «и не за час два, а за пару минут!»)
* Trigger: after the first fill of a position, the worst adverse excursion from the FIRST fill's price `p0`, measured over the first `m` minutes and capped at the current time, reaches `X` % → A1 at the first print where it does so.
* Grid (fixed before any count): `m` ∈ {1, 2, 5} min × `X` ∈ {0.5, 1, 2} % → 9 cells.
* Touched set and lots: § 1.2. By arithmetic every cell loses money under A1-until-close on the shown part.
* Controls: **R1** = the same number of positions per coin-part drawn at random, the trigger instant of each = the offset after the first fill of a real trigger drawn at random from the cell's own offsets (a position already closed at that offset is redrawn among the open ones); **R4** = the trigger flags with their offsets, rotated circularly in the coin's entry order.
* **Cannot see:** the one-fill losers (A 94 positions −667 $, B 95 −530 $: nothing is added there, so nothing can be cancelled); an idle trigger on a position with no later add (printed); the adverse excursion from `p0` is partly produced by the ladder itself (an add is a deeper fill).

### T3 — a Kalman-distance guard (the owner's «также отрыв от калмана значительный. ужно проверять»)
* Trigger: at the FIRST fill, `Dk = sd·(c − p_in)/p_in·1e4` bps (the live base centre at the exit rule's own reading second) ≥ `D` → A1 at once.
* Grid (fixed before any count): `D` ∈ {100, 200, 400, 800} bps → 4 cells.
* **Dk is the rung depth, not a drift measure (corrected):** the stored decision-second centre equals the fill-second centre in 0 of 759 / 0 of 633 positions, so «Dk at the decision second beside it» separates nothing; a T3 cell is a cap on the rung depth. The net `$` per position rises with Dk (§ 1: 0.66 → 11.06 $ in A): the guard removes the biggest winners with the biggest losers, and § 1.2 shows A1 under it loses in all 4 cells and both months.
* **Overlap with K2 of the trend-filter spec v7** (`Dk_W = |Σ sd_j| / (60 W)`, the mean signed displacement of the price from the centre in σ over `W` = 1 … 240 min, a gate on NEW entries): both read the price's distance from the SAME centre `c`; they differ in the instant (K2: the minutes before the arming of an entry, a window mean, in σ, refuses the entry; T3: the instant of the first fill, a point value, in bps, keeps the first fill and removes the adds) and in the action. **Rule for the family: T3's 4 cells join the K2 grid of v7 as extra cells (a column `W = 0`, bps threshold) for the best-of-N bar and the E8 overlap check (Jaccard of the touched sets with every K2 cell and with a rung-depth cap of the same bps), never a separate bar.**
* Controls: as T2.
* **Cannot see:** the one-fill losers (as T2).

### T4 — a coin-character filter (the owner's «+характер монеты надо смотреть … палки с выносом стопов без резкого возврата»)
* Rule (from `RULES-fixed-before-run.md`, no look-ahead): at the first fill of a coin's window, the coin's earlier fills with a fully known outcome (`t_in + N < T0`) give `R` = the share that returned half the way to the decision centre within `N` = 120 s; class «stick» when `R` < `Rc` with at least `n_min` earlier fills. Action: the orders of a «stick» coin are not placed (no entry at all); the class is re-read at each arming.
* **Grid (F4, cut AFTER the counts were read):** the cells with a touched set too small to read are dropped — `Rc` 0.25 (both `n_min`) touches 14 / 8 positions (n_min 5) and 6 / 0 (n_min 10); `Rc` 0.5 with `n_min` 10 touches 11 / 11; a sum of about −200 $ over about 25 positions is about 1 SE. Kept: **(Rc 0.5, n_min 5)** — the primary, fixed before any count (25 / 36 positions) — and **(Rc 0.75, n_min 5)** (305 / 270) → **2 cells**. A cell at the tercile edge 0.67 would be chosen after the tercile `$` were read; if it is ever added it is marked «post-`$`».
* Controls: **R1** = the same number of fills per coin-part refused at random; **R4** = the refused flags rotated circularly in the coin's entry order.
* **Cannot see (F5): the owner's object is not measured.** He looks at the coin's history («на истории же видно …»), the whole tape; `R` is built from the engine's OWN earlier fills only (at wick levels), and «half way back within 120 s» is the usual case here (the terciles of R sit at 0.67 / 0.80: the median coin returns on about three fills of four, almost every coin is a «spike»). A null on T4 is a null of this proxy, not of the owner's claim. **A second proxy, defined for the registration and NOT run here:** from ALL prints of the coin before `T0` (no look-ahead), the share of minute moves of at least `k` σ (the coin's own σ of the 1-min close-to-close move over the earlier 24 h) that revert half-way within `N` = 5 min; «stick» below a fixed share. It needs the whole tape and a new Rust reader; it is a candidate cell family, not a cell yet.
* Also cannot see: a coin with fewer than `n_min` earlier fills is «unknown» and never refused (counted: month A reads month B as its history, month B only itself); with the A-month sign (11 of 25 below entry, z ≈ 2) and the B-month non-sign (8 of 36) the audit shows a lead of 25 positions that is not replicated.

## 4. Trials and the bar

Cells: T1 3 + T2 9 + T3 4 (joined to the K2 grid) + T4 2 = **18** new cells (F6; revision 1 counted 22). The best-of-N bar per control uses N = every cell the reading looks at (the 18 and, for the K2 / T3 family, the 21 K2 cells), never a bar per test. T1's control is R1′ with its own best-of-N over its 3 cells.

## 5. Label rule (fixed before any run; the same as v7 § 7, steps 1 – 6a; decided by code, a label and no closure)

Per choice `h` (8) and cell `c`: `m̃_{c,h}` = the money change pooled over the two parts (A, B) of `h` in % of the touched coins' capital; `z^{R}` against the cell's own 500 draws of `R` ∈ {R1, R4} (T1: R1′ only); bar = the 95th percentile over draws of the best-of-N `z` per control. «Above in `h`» = above BOTH bars (T1: above R1′). **V1** = above in ≥ 75 % of `k` ≥ 4 distinct choices AND the same sign of the money change in both months in those choices; **VC** = below the 5th percentile of the min over cells in 75 % of the choices; **V0** otherwise; **VU** when `k` < 4. Counts always beside the label: `k`, the choices above, touched positions and the share per month, coins touched, episodes (maximal runs of consecutive touched positions of a coin), idle triggers (T2 / T3), forced closes (T1). T1 additionally reports the drawdown (the MTM drawdown of the coin, % of its capital).

**F1 (T1):** the label is given for the cell WITH the forced closes and again WITHOUT them (the forced-close positions removed from both arms); a sign that flips between the two reads **«not decided»**. **F6 (the choices are not independent):** the 8 choices (`r2` / `r3` × 4 phases) cover the same coins and the same days; «`k` ≥ 4 choices» are NOT independent repeats. The month split (A and B, the same sign) is the only near-independent replication and is the stronger half of V1; this is written beside every label. A coordinator states no verdict from these labels: the critic reads the result first («моё рассуждение, не вердикт»).

## 6. What is NOT in this spec

A stop or a taker exit at the trigger; an exit time-out (В-333); «rest of the window» for A1 (a separate cell family if asked); a different centre (a slower or a faster Kalman gain; «Центр, как сейчас» stays); the 30-s centre of the old passes; a per-coin tuned threshold; concrete take levels, if the owner sent any with «вот тебе тейки на тесты» (none were in the brief: the coordinator checks his message); the second proxy of T4 (defined in T4, not run).

## 7. Order of work

1. Done: the T1 return count and the T2 / T3 lot arithmetic on the stored positions (§ 1.1, § 1.2; `alpha-wick exitaudit`, 14.9 s). 2. The critic reads this revision. 3. Walker cells only for what the arithmetic cannot give: T1 with its forced-close report and R1′, the T4 gate, and «rest of the window» if asked; T2 / T3 under A1-until-close are NOT built (negative by arithmetic in all 26 cell-months; the open question is the action, not the trigger). 4. Registration (`chron.py psec add --prereg`, one hypothesis row per test). 5. The run on srv under `flock /data/p42-engine.lock`, one `systemd-run` unit. 6. The critic on the result. **Nothing is registered or run by this document.**

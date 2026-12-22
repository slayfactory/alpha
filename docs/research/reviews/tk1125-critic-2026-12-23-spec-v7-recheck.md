# TK-1125 critic, fresh eyes: the live spec v7 and the re-check protocol (23.12.2026)

Object: `spec-v7-draft.md`, `recheck-prereg-draft.md`, `pool-2026-12-23.md` @ 2fd6ec10e. Code: `src/wickentry/` @ 42a327b5e. My counts: stored lots of `/data/tk1125/all-coins` (1504, 1522, 1528, 1604, 401) and `/data/tk1125/line-wait` (504), LYNUSDT out, price of our side (`own`), a grid = sum / 4, bands = 3-day blocks, 4 000 draws. Scripts and outputs: `/data/tk1125/critic-recheck/`. Gate of my reader: 1504 = 1 354 $, drawdown 156 (stored 1 360, 156); 504 = 607 $, 50 (606, 50). Nothing after 18.12.2026 was opened. The engine was not run: «accepted / refused» below is read from the key checks.

**Verdict B (the protocol): FIX, 15 texts (§ 1; items 12, 13 and § 5 added after a second question, items 12, 14 and 15 after a third, item 3 corrected). Verdict A (the spec): FIX, 8 texts (§ 2). Do not start the run before § 1 items 1 - 4 and 12 - 14 are in.**

Scope vs owner words: «перепроверить заново весь пул» - the map re-checks our numbers on the entry of today, but half of its words cannot be earned (item 1); «таймер мне совсем не нравится» - no cell takes the clock out (item 5); «взлом системы за счет риска» - no such hack found in the live cell, the stop loses 1.02 R on average.
Speed first: stored tables only, 2 - 8 s a script, 161 public minute mark prices; the protocol names no wall time (item 11).
Drop basis: 11 conditions, 3 checked as detectors, 0 only label (checked: the $ cap of a fill, the exchange's bound § 3, the order of the deposit; the other 8 drop lots unchecked: list, 5 %, minute, 2 % bounce, post-only reject, life of the order, LYNUSDT, the word «Goes»).
False positive: 1504 has 57 % of its $ in October, 26 % in its ten best trades, 17 % in one coin, 2 % in the last quarter of its lots; mean R by month +0.29 / +0.27 / +0.12.
False negative: the same lots without those filled later than 1 s after the order: 1 381 $ and drawdown 72 instead of 1 354 and 156 (seen days, found by looking); the list gives up 747 $ for a drawdown of 50 instead of 156.

## 1. Part B: the protocol
**What the bands can see.** 1504 makes 292 R a grid. 2.8 SE of D, all lots:

| cell against 1504 | D, R | 2.8 SE | share of the base |
|---|---|---|---|
| 1522 (2 ms) | +272 [172..377] | 147 | 50 % |
| 1528 (8 ms) | -88 [-158..-17] | 102 | 35 % |
| 1604 (blow 4 %) | -34 [-249..137] | 275 | 94 % |

So a rule that brings a third of all the money can be missed. After Holm over 28 cells «Better without» asks for about 145 - 390 R (model), half to all of the base.

**The tool.** A one-change map is right for «is our number a peak» and «does the form matter». It is wrong for «this rule can go». 28 cells are not too many as labels; they are too many for a word each.

1. **MAIN 1, words → replace the three bullets by:** "2.8 SE of D is printed first, in R and as a share of the base's sum. «Carries»: the cell that takes the rule out or weakens it is below zero by its band. «Can go»: the lower edge of its D is above -21 R (10 % of the base of item 14). Everything else: «not told apart (sees from X R)»; the rule stays as it is, marked unproven, and nothing is replaced. «Candidate»: D above zero by its band after Holm, the same sign in October and in November - December, above zero without the best coin. Two replacements are decided now by the owner's words, not by the map: one MACD for the order and the exit (P13), and no clock of the quiet as soon as a form without a clock exists; each is refused only if its cell is below the base by its band."
2. **P26 is P25.** `rx=r;rt=1` and `rx=s;rw=1:0` do the same thing: after +1 R the stop goes to the entry, the next break leaves, before it a break in plus does not leave (`riskexit.rs:666-676`, `:772-800`); they differ by the fees and 2 ticks in the level. → "P26: life of the order `wf=3;ws=26;wg=10` (shorter than 6/52/21; found by the critic on these days)."
3. **P28 is refused, known now:** a second set (`zf`) with any `rx` stops the parser (`run.rs:626-639`). → "P28: `bf=5;ml=4`, the entry alone 1 ms later. The two settings (H-465) are not run: the engine refuses them with a real stop." (My first text had `sl=1` here; § 5 shows the delay of the exit moves nothing.)
4. **P23, P24 do not add a target, they take rule 11 out:** `rx=t` reads no MACD (`riskexit.rs:516`). → "P23, P24: without the colour, stop or target of 2 / 3 risks only. This is the cell that takes the MACD exit out." And for P23 - P27: "targets and moved stops are live 50 ms after their print (`riskexit.rs:33`), not 4: a loss here is not a word against the form."
5. **P09 is still a clock, and it doubles the risk.** The list of a side goes on while a lot is open (`engine.rs:2516-2529`): at 60 s no two lots overlap (0 of 1 318), at 15 s they can, 10 $ on one coin. → "P09: 15 s; lots that open while one of the same coin and side is open are counted and the cell is read with and without them. It says whether the minute matters, not that the clock is gone; the form without a clock (a new blow only after the wave of the last one has ended) needs a key."
6. **P01 - P04 are not nested.** At 4 % 355 of the 1 318 lots of 5 % disappear (+0.36 R each) and 978 come (+0.08 R): the smaller blow takes the minute and an earlier extreme. → "For P01 - P06 three rows: lots kept, lots lost, lots new, each with its R."
7. **P20, P21:** the stop is cut at 5 % of the price (`riskexit.rs:86-87`): 0.8 % of lots at 0.25, 3.5 % at 0.35, 13 % at 0.5. → "P20, P21 carry `rsh=20`." P22: "`ihs=1;sr=a;sg=0` in place of `rs=0.25`" (both together are refused).
8. **«What would refute the whole» cannot fail:** 1528 shares 1 188 of 1 318 lots with the base, 4 % is known at +0.13 R. → "Peak = the base less the mean of its two neighbours (`be` 4 and 6, `bb` 1 and 3, `rs` 0.15 and 0.35, periods 8/70/28 and 18/156/63), with its band. Above zero by the band in two of the four = the live number is a fit, and the owner hears that first."
9. **MAIN 2 answers nothing new.** 96 % of the shorts of 1504 have a fill of the plain cell within 5 s, the lots the candidate was found on. 2.8 SE between two halves of the shorts is about 0.46 R (model), the effect 0.22. → move it to the labels: "after a bounce / one run, shorts and longs, R; no word. The test is new days."
10. **Drawdown cannot order two books over 79 days.** $ for each $ of drawdown, all / list: 8.7 / 12.0; in 51 % of the draws the list is better, the ratio lies in [0.43..2.69]. The mean over the SD of a day's $ is twice as narrow: 0.47 / 0.40, difference +0.07 [-0.11..0.29]; at the list's daily SD all contracts make 717 $, the list 607. → "Two books are compared at an equal SD of the daily $ (79 days, days without a trade counted), with a paired band; the drawdown is printed, no word stands on it."
11. **Gate, cost, drop basis.** Gate → "equal to cell 1504 in every column of `fills.tsv`; without the dead keys in every column but `centre`" (`centre` is written from `kg cl nw sf`, `engine.rs:494-512`; `np=1` stays, the driver asks for it). Cost → "about 4 min a grid for the engine, 16 in all; the walk 40 - 60 min (model from 452 s for 7 552 exit moments); 19 GB free, the run stops under 15." Drop basis → a table with the 8 unchecked conditions above, not «none but LYNUSDT».

12. **The price step: MAIN 3, first whether, then why.** The rows on 1504 are seen, so both stand on other lots: blows of 3 - 4 % of P01 with no lot of 1504 or 1604 of the same coin and side within 60 s (nobody has opened them). → "MAIN 3 («проверь еще с ебаным шагом цены монеты»). x = log10 of the step of the day over our price, v = log10 of the $ of the day before. 3-day blocks, 2.8 SE first.
   - **3a, whether.** The slope of R on x beside v. «The step carries»: below zero by its band; else «not told apart (sees from X)».
   - **3b, why: a sparse book.** S = log10 of ($ standing within 2 % of the best price on the side the blow eats, in the last book at least 1 s before the print of the blow) less v. Three things must hold: S rises with x beside v; R falls with S beside x and v; with S put in, the slope of x loses at least half. **Refuted** if S does not rise with x by its band, or the upper edge of the share lost is under a half. Else «not told apart». Read only if 3a carries; more than 15 % of books unknown = not read.
   - **3c, the other reasons**, the same regression: log10 of the age of the listing and of the price beside x and v. If the slope of x loses half to one of them, that one is the reason and the sparse book is not.
   - Labels: the share of empty prices (it grows with a fine step by arithmetic, so it proves nothing); the slope inside one coin (sees only from 0.34 R); R before and after on the 55 coins whose step changed; three classes of step; the same on 1504. No lot is dropped."
   - Known on the seen lots: age, volume and price level are not the reason (§ 5). 3b needs a Rust read of the book at the moments of the blows; its cost is not counted.
13. **The milliseconds.** → "P29: `bf=6;ml=4`. For every cell a row without the engine: lots and R by the wait from the arrival to the fill, 1 / 2 / 3 / 4 / 5 - 20 / 21 - 1 000 ms / later, and the R of the lots filled later than 20 ms." 29 cells.
14. **Which base the map reads: the proposal is turned round.** The words of MAIN 1 on the fine step, every contract beside it. The power gained on every contract is small (2.8 SE of 2 ms / 8 ms: 50 / 35 % of its base, on the fine step 58 / 41 %), and its D answers for lots the base does not hold: at 2 ms +97 R fine and +175 R the rest, at 8 ms -91 and +3. → "One run on every contract; the step of the day stands beside each lot. Words of MAIN 1: lots under 0.01 %. Every contract and the rest: D with bands, no word of their own; a word of the fine step gets «only there» if the rest does not show the same sign by its band, and is withdrawn if the rest shows the other sign by its band. The two books are compared by item 10, not by $ for each $ of drawdown. The border of 0.01 % was chosen after a look: a row of the drop basis, a label until the look of item 15."
    - The fine step is not shown to be the better book: mean over SD of a day 0.53 against 0.47, difference +0.05 [-0.15..0.24]. To tell them apart takes about 2 000 days (model). It is a choice of risk, not a result.
15. **The honest look: a question to the owner, no run.** Days until «above zero» (two-sided 95 %, 3-day blocks, one deposit) comes with a chance of 80 %, from the stored spread (25 $ a day fine, 37 $ all):

| $ a day of the fine step | days, fine | days, all contracts | chance fine at 30 / 60 / 90 days |
|---|---|---|---|
| 13.1, as stored (October 20.9) | 30 | 33 | 0.84 / 1.00 / 1.00 |
| 8.0, as in November - December | 72 | 60 | 0.30 / 0.71 / 0.92 |
| 6.5, half of the stored | 108 | 114 | 0.15 / 0.47 / 0.72 |

    → "The rate of a rule chosen on these days is too high, so the plan is 108 days, not 30. Either forward from 19.12.2026 to about 5 April 2027, or the 181 days of February - July 2026 (В-348) if the owner lifts В-358: 0.98 at half of the rate, 0.57 at 0.3 of it. One look, the rule and the word written before, nothing read on the way. The 4 - 5 days since 18.12.2026 answer nothing (chance about 0.07)."

**Pairs of keys.** Accepted: `be bw bb bq bo wf/ws/wg mf/ms/mg rs ihs` and `rx=t / r / s` with `bx=2;br=w`. Refused: `zf` with `rx`; `sl` with any form but `rx=b`; `bn` with `br=w`.
**After the map** → add: "At most three changes and the base go to the closed days, once, if the owner opens them (В-358)."

## 2. Part A: the spec, rule by rule
«Synthetic» = for its own sake. No rule looks ahead in its decision; two sizes or tolerances use later prints (rows 1, 8).

| # | does the code do it (file:line) | whose | synthetic |
|---|---|---|---|
| 1 list | yes, rank and 24-h volume at the hour's start (`wickfit/watch.rs:65`, `grid.rs:360`; read, not recomputed). Not said: 6 bursts known before the window opens; the price step is taken from the whole window's prints (harmless) | his idea, the rest ours | the known wick: unproven |
| 2 blow | yes (`blow.rs:330`, `:371`) | ours | no |
| 3 quiet | yes, from the blow that opened the minute, also when no order followed (`blow.rs:335`) | ours | **yes** |
| 4 bounce | more than said: the last print of that ms must be 2 % back too (`blow.rs:777`) | his, 2 % ours | no |
| 5, 6 send, flight | yes: sent after ms T, live from T+5.0 (`blow.rs:756`, `:801`), exactly 4 ms. The delay of the data feed is inside these 4 ms | his 4 ms | no |
| 7 order | partly: in 479 of 1 318 lots the order rests at an extreme already passed while it flew (+0.25 R); after a reject it is sent again: 106 lots, +0.46 R | his, form ours | no |
| 8 fill | **no:** the size counts prints AT our price too, and for a whole second after the touch (`fillcap.rs:19`, `:62`); cuts 4.7 % of lots | fact | no |
| 9 life | yes; the wave starts again at each new extreme until the send (`blow.rs:897`, `engine.rs:518`) | ours | **yes** |
| 10 stop | yes, but kept inside 0.3 - 5 % of the price (`riskexit.rs:86`, `:236`): 10.5 lots | his notion, 0.25 ours | the 5 % cut: unsaid |
| 11 exit | **not as written** (`macd.rs:758`, `:886-893`) | his rule, periods ours | no |
| 12 size | yes, fees inside (`riskexit.rs:247`, `followtables.rs:295`) | his | no |
| 13 price | the worst of three SUMS, not of three prices (`book/flight.rs:686`) | fact | no |
| 14 grids | yes | measurement | no |

**Texts for the spec**
1. Rule 11 → "Leaves at the first weaker bar after the histogram has crossed zero into our favour; until that cross only the stop works, and an entry already in our colour waits for a new cross."
2. Rule 13 → "Exit = our side's print 4 ms later, 1 354 $. The worst of the three readings for each lot: 830 $ [258..1 460], drawdown 209 (list 491 [180..834], 76). The lowest is a floor, not the expected value."
3. Rule 12 → "5 $ is the plan: a stop costs 5.09 $ on average (list 4.78), 17 % of stops cost more than 7.5 $, the worst 31.5 $ = 6.3 % of the deposit."
4. Rule 8 → "size not above the $ traded at our price or beyond in the second after the touch".
5. Rule 3 → "counted from the blow that opened the minute, order or no order".
6. Rule 10 → add "never under 0.3 % or over 5 % of the price".
7. Add a row «fees» → "maker 1.4, taker 3.5 bps, his (В-269); at 2 / 5 bps the book makes 1 286 instead of 1 354 $."
8. The rule «no order when the stop would lie past the bound» → out, see § 3.

**What the engine does and the spec does not say**
- **The stop is up to 1 ms kinder than the entry.** The entry is live after the ms T+4, the stop's order takes the first print of our side IN the ms T+4 (`walk.rs:129`). It costs little: the same fills with a stop 4 ms later lose no more than 2 R of 292 (§ 5). 65 lots a grid are stopped by the first such print, 4 ms after the fill (-272 $); 181 within 20 ms (-733 $).
- **The stops carry the price gap:** model less own side is 982 $ on stops, 136 $ on both breaks.
- **Late fills earn nothing:** filled within 1 s of the arrival +0.33 R (940 lots), later -0.05 R (378); difference 0.38 [0.17..0.53]; in each month the late ones are lower. The order's life is where rule 9 matters, and P13 only makes it longer.
- **Two sides of one coin:** 16 pairs of open lots a grid (list 2), +4 $; on the exchange they need hedge mode. Say it, no rule.
- **First come, first served:** 179 lots refused; with every tenth signal lost at random the book makes 1 182 - 1 393 $. Not a hidden choice.
- Not checked: a halted contract, a rate limit, a lost connection with an open lot. The spec must say who holds the stop: the robot or the exchange.

## 3. The bound of a market order
- Repeated: 77.5 lots a grid (list 21), +71 $ at our side's price, 35 lose, 30 reach the stop (-140 $).
- With the exchange's own minute mark price (open of the minute of the exit; 161 minutes read, 2 lots without): 58 lots, +46 $, 23 reach the stop.
- **In all 23 the print that set the stop off stands past that bound, in 22 the exit's print of our side too.** Nobody could trade there if the mark had stayed, so it had moved. With the mark's best price of that minute 0.75 lots are left, none of them stopped. Caveat: the exchange's own liquidation orders may be exempt from the bound; a minute is coarse.
- What happens to such a stop: it fills up to the bound, the rest is cancelled by the exchange and the position stays open. The risk is a robot that does not send again. Each extra 1 R on the 30 stops costs 151 $ a grid (model).
- → text: "On a stop answered with an unfilled rest the robot sends the rest again at once, until it is flat; counted in the log. No lot is refused for the bound." A filter here would drop 58 - 78 lots that make money: a synthetic.

## 4. Part C: the pool
- **Marked out without grounds:** a pause of the stop (PS-1472): «not visible» on the old entry is no ground, and it is his notion → «old»; coin ban after an avalanche: read on the ladder only → «old».
- **Wrong word:** clean breakeven «today» was read at 50 ms on the list (-187 $ on grid 0) → «old». «At an equal drawdown list 602, all 437» → «not told apart» (§ 1 item 10).
- **Missing:** the delay itself (2 ms +272 R, 8 ms -88 R, the only changes told apart on stored tables); the shorter life of the order; what the robot does with an unfilled stop; the stop held at the exchange.
- **First three for a better trade at the same risk:**
  1. **The price step** (MAIN 3, § 5): lots under 0.01 % of the price make 1 032 $ of the book with a drawdown of 42; all lots 1 354 and 156. Candidate, the cut is mine and seen.
  2. **The true delay.** 2 / 4 / 8 ms = +0.40 / +0.22 / +0.17 R a lot. Measure feed + decision + order on the real account with the smallest post-only orders; money and an order, so it is the owner's word.
  3. **A shorter life of the order** (P26 `3/26/10`; later a price form: taken away when the return has passed half of the blow). A cut at 1 s on the stored lots: the same $, half of the drawdown; found after seven cuts by time, a candidate only.
  4. (next in line) **What happens after +1 R.** 54 % of stopped lots had been there (367 a grid, -1 713 $); lots that won keep 60 % of their best move. P25 and P27, then `rw=1:-0.5`. Early breakeven lost before, so expect «no»; it also cuts lots that would have won, which the stored lots cannot show.

## 5. Added: the price step and the milliseconds
**The step carries more than the row of 0.05 % shows** (1504, R a lot; the cut of 0.05 % was written in PS-1504 before the money, 0.01 % is mine, after a look at seven bins):

| step, % of the price | lots | coins | R [band] | Oct / Nov / Dec | one deposit, $ / drawdown | at 2 / 4 / 8 ms, R |
|---|---|---|---|---|---|---|
| under 0.01 | 408 | 54 | +0.52 | +0.60 / +0.64 / +0.25 | 1 032 [639..1 504] / 42 | 0.67 / 0.52 / 0.33 |
| 0.01 - 0.05 | 640 | 152 | +0.15 | +0.13 / +0.23 / +0.12 | 383 [25..753] / 122 | 0.35 / 0.15 / 0.14 |
| 0.05 and more | 270 | 84 | -0.06 [-0.25..0.08] | -0.27 / -0.17 / +0.05 | -13 [-214..197] / 142 | 0.06 / -0.06 / -0.01 |

- **Against chance.** 0.05 % and more less the rest: -0.36 R [-0.60..-0.17], 2.8 SE 0.30; 0 of 4 000 shuffles of the coins give as much. Slope for a tenfold step beside the volume: -0.34 [-0.51..-0.22]. Blows of 4 - 5 % without a base lot near (695 lots, the same days, 90 % on the same coins): +0.65 / +0.29 / +0.11 R, slope -0.42 [-0.86..-0.10].
- **It takes the volume's place:** beside the step the volume gives +0.02 R a tenfold [-0.06..0.11]. It takes most of the list's too: inside one class of step the list has +0.57 / +0.20 / +0.02 R, the other coins +0.49 / +0.14 / -0.08.
- **Not shown that it is the step itself.** Age of the listing, volume and price level are not behind it: beside all three the slope stays -0.31 [-0.45..-0.19] (coins as blocks [-0.53..-0.11]), theirs are -0.09, +0.02, +0.04, all across zero; in both halves of each the fine step has +0.36 to +0.53 R more. But inside one coin the slope is -0.08 [-0.33..0.15], 2.8 SE 0.34: the step may only name a kind of coin. In five coins sit 54 % of the R of the lowest class.
- **Mechanisms, counted.** Price of a step at entry and exit: one step is 0.003 / 0.014 / 0.039 / 0.091 R (0.05 - 0.1 / over 0.1 apart). Two steps given back leave +0.53 / +0.18 / +0.05 / +0.04, so it is not the cost. The gap to our side's price is the same in all (0.14 - 0.19 R). The bounce of 2 % is about 28 steps at the median of the coarse class: not too coarse. The queue is charged already (a fill needs a print one step beyond). What differs is the trade: the second hit comes within 4 ms in 44 / 26 / 17 / 6 % of lots, +1 R is reached in 78 / 70 / 56 / 64 %.
- **Guess:** with a fine step the levels are thin, 5 % is a hole and it closes; with a coarse one every level is thick, 5 % is real money and it stays. The count that decides is item 12, 3b.

**The 4 ms: the edge sits before the fill, not after it.** D of 2 ms = +272 R:

| part | lots | R |
|---|---|---|
| lots only the 2-ms robot has | 157.5 | +264 (1.68 a lot; 148 of them filled within 2 ms of its arrival) |
| lots only the 4-ms robot has | 52 | +39 lost |
| the same blow, another fill | 357 | +35 |
| the same blow, the same fill, the exit 2 ms sooner | 909 | +12 |

- So no: nothing is earned in the milliseconds after the fill. It is a race from the bounce to the second hit: who rests in the book first. 5 coins carry 144 of the 264 R.
- **The number is fragile.** 386 of the 1 318 lots are filled within 4 ms of the arrival and carry 148 [69..229] of 292 R; the first ms alone 111 [47..171]. From 4 to 8 ms 130 lots go, all of them from these, -123 R, new ones bring +47.
- **The floor:** lots filled later than 20 ms after the arrival: 848, +103 R [16..201], a third of the money, hardly touched by the delay.
- Cheapest row: the wait from arrival to fill, from the stored tables (item 13). Then P28 and P29: what 1 and 2 ms more cost at the entry alone. `sl` and `ml` are not worth a cell.
- For the spec, rule 6 → "4 ms holds the feed, the decision and the order. Half of the R sits in lots filled within 4 ms of the arrival: at 2 / 4 / 8 ms a lot makes +0.40 / +0.22 / +0.17 R."

## Development
- **What works:** the limit at the extreme filled within a second, on both sides (+0.38 R longs, +0.28 R shorts) and in each month (+0.38 / +0.36 / +0.26 R).
- **Why (guess):** the hole is closed in the first second; a price that comes back later comes with a trend.
- **Next:** § 1 items 1 - 4 and 12 - 14 into the protocol, then one engine turn; MAIN 3, P26, P28, P29 are read first; item 15 goes to the owner.
- **Outsiders to keep:** the list (half of the $, a third of the drawdown); the late fills on the list (+0.22 R, 99 lots, not told apart from the early ones: 0.17 [-0.18..0.52]); the 8 ms robot (+0.17 R), the floor if the delay is worse than hoped.
- **Watch:** December +0.12 R a lot (the fine step 6 $ a day against 20.9 in October; its shorts +21 $, its longs of November +48 $), and the last quarter of the lots brings 2 % of the $. No rule of the map explains it; the closed days will.

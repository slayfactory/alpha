# TK-1125 / H-618: a stick that builds and a stick that leaves

Owner: «шорт на стоячих не выйдет скорее всего потому что когда лонг пробивает это с большей вероятностью набор» · «когда шорт пробивает с большей вероятностью выход» · «ну и я так понимаю это просто отличие рыночных механик наследуемых от спота» · «я про пробойные мувы говорил не подборные. у нас подборные» · «не, шортить палки внутри диапазона тоже неверно. глянь сирен ему диапазоны до пизды он просто вверх прет перехаями и все».

## First: the best working thing

**No short on a coin that made a new 24 h high in 16 or more of the last 72 hours.** Known at the send. The critic's count on the stored lots, live list, one 500 $ deposit a grid, seen days, not verified. Pairs are February - July / October - December.

| live list | largest fall of closed $ | risk / reward | $, old post-only rule (H-621) |
|---|---|---|---|
| as is | 68.1 / 52.4 | 1.57 / 1.53 | 2 102 / 895 |
| no such short | 66.6 / 39.8 | 1.61 / 1.62 | 2 066 / 899 |

- Risk / reward = the mean winning lot's $ over the mean losing lot's.
- **895, not the 954 of other pages:** this page leaves out the first day of each range (its 24 hours before are not read), so 1 October's lots are out. With them, as is: 954 $, fall 52.4, risk / reward 1.53 (February - July with 1 February: 2 141 $, 68.1, 1.57). Old post-only rule (H-621).
- **The October - December fall is one coin on one day:** IRYSUSDT, 23 - 24 October. Without that coin the lever takes the fall from 41.0 only to 39.1.
- **The threshold was picked after seeing 26 marks** (and 9 thresholds of this one).
- The $ change is noise: -36 [-182, +112] and +5 [-83, +108] $ (old post-only rule, H-621). Outside the list the mark does not repeat (R +0.09 [-0.21, +0.35] and +0.09 [-0.32, +0.40]).

### The count, exactly (for the next reader)
- Bars: the coin's own Binance futures 1-minute highs. The send minute m is the minute of the blow that sends the order; neither m nor anything later is read.
- The 96 hours before are cut into blocks of 60 minutes counted back from m, not clock hours: the last block is minutes m-60 ... m-1. A block's high is the highest of the minute highs it has.
- A block **made a new 24 h high** if its high is strictly above every high of the 24 blocks before it. The count is the number of such blocks among the last 72 (0 ... 72). The short is refused at 16 and more.
- Missing history: a missing minute is skipped; a block with no minute is not counted as new; of the 24 before it the missing ones are skipped, and with all 24 missing it is not counted. The count is **unknown, and the lot is kept**, if the coin has no bar file, has no close in the 60 minutes before m, or m is less than 5 760 minutes after the first minute of the range's bars (1 February, 1 October). Known on 4 242 of 4 440 and 1 558 of 1 624 list lots.

### Next
This count on version 4 of H-621's lots (the near limit, the long on a still coin, the risk set, the limit at the stop, half at 2.5 %), shorts refused at 12, 16, 20 and 24 hours in one table, the count as written above, no new threshold search and no other mark. Read the largest fall and risk / reward first, then $, on both ranges, with and without IRYSUSDT.

Thesis: a stick up that leaves its range is somebody building a position (open interest rises, the price stays or goes on); a stick down that leaves it is somebody leaving (open interest falls, the price comes back). So the long into the fall pays and the short into the rise does not. The owner's guess of the cause: spot has buyers who build and holders who sell.

## Rule, written before this reader's numbers

**Not blind:** seen before: long-line's R (long 0.83 / 1.01, short 0.29 / -0.54 on coins under 5 %); the coordinator's count for table 6 (SIRENUSDT shorts after a kept up-stick -22 $ on 24 lots, but all list coins +338 $ on 218; cell 1504; $ under the old post-only rule (H-621)).

### Days, sticks, lots
- Seen days: sticks and lots of 2 February - 31 July and 2 October - 25 December 2026 (the first day of each range is left out: its 24 hours before are not read). No bar, file or tick before 1 February, none of 1 - 30 September for the second range, none after 25 December. A horizon that runs past the range is missing. 603 of the 12 228 October - December sticks are from 19 - 25 December, past the lots' last day; cut at 18 December there are 11 625 and no sign changes (critic).
- **Stick** = a row of the stored blow list (the engine's detector at 2.5 % within 5 s), its reference price and minute; the tip = the furthest minute low (fall) or high (rise) of that minute and the next; kept if the tip is 5 % or more from the reference. Rows of a coin and side within 5 minutes of a kept one are the same stick. LYNUSDT out. No minute bars, no stick (counted).
- **Lots** = the stored lots of the live cell 3404, every contract (as long-line), 1 February - 31 July and 1 October - 18 December; the week 19 - 25 December is not in the lots. R = a lot's $ over 5; sums are over the four grids / 4; no deposit limit, no engine run.
- **List** = the live rule's fine step (under 0.01 % of the price on the day); list and outside apart.
- Range before = highest over lowest minute CLOSE of the 240 minutes before the stick's minute, less 1: under 5, 5 - 10, 10 - 20, over 20 %. Still = under 10 %.

### Marks
- **B, the breakout:** the tip goes beyond the highest (rise) / lowest (fall) minute price of the 240 minutes before the stick's minute; B24 the same over 1 440 minutes. How far: % beyond and share of the stick. Otherwise inside.
- **B at the send** (known to us, table 5): a lot's order price is already beyond the 240-minute extreme.
- Open interest: daily `metrics` files; the stamp's meaning per file by the rule of `open-interest.md`, with the contract's minute close in place of the mark price (no mark files are fetched); a file that does not tell keeps its stamp, except 28 October - 17 November, where it is dropped. Over the stick: last snapshot at or before it to the next; then the next 15 and 60 minutes; before: 4 and 24 hours up to that first snapshot. A missing row or file = unknown, counted.
- Funding: the funding rows of the minute-bar store. In force = the last settled rate at or before the stick, unknown if older than 8 hours; sum = the rows of the 24 hours before.
- Spot, by today's index constituents (24 December): **Binance spot** (binance or a cross pair); **elsewhere** (another exchange's spot); **none** (futures, Binance Alpha and DEX only); unknown (no file).

### Tables
1. Price, breakout first: the share of the stick given back at the minute close 1, 5, 15, 60, 240 minutes after the stick's minute (0 = at the tip, 1 = back at the reference), median and quartiles; the share of sticks that go beyond the tip in minutes 2 - 60. By side, breakout / inside (B, B24), list / outside, range before, range of days.
2. Position: open interest change % over the holding interval, the next 15 and 60 minutes: median, share rising and falling. Same cells.
3. Within a side: falls where open interest FELL against ROSE, rises the same: share given back at 60 and 240 minutes and R of the filled longs (falls) / shorts (rises). And the 2 x 2: still / not x breakout / inside.
4. Spot classes x side: table 1's share at 60 minutes and R.
5. Known before the send: B at the send, the sign of the open interest drift over 4 and 24 hours, the sign of funding: R of longs and shorts. Live's lots (list) and the assembly's (list + longs outside on still coins) with the shorts beyond the range refused: R sum and R a lot.
6. **The coin that climbs**, shorts and longs apart, list and outside:
   - a. funding in force at or under -0.1 %; 24-hour sum at or under -0.3 %; open interest up over 24 h with the price up; open interest up with the price down (the contrast);
   - b. price over 24 h above +20 %; over 3 days above +50 %; straight: change over the sum of absolute hourly changes at or above 0.3 with the price up 10 % (24 h) / 20 % (3 days);
   - c. the last same-way stick of the coin in the 24 hours before (at least 5 minutes earlier) is **kept** (under a third given back at the minute close before this stick), and any of a (not the contrast); kept and any of b;
   - d. kept sticks in a row, same way, back over 72 hours: 0, 1, 2, 3 and more.
   For each: R a lot of shorts and longs marked and not; the $ of the marked shorts (what a refusal takes away) over all coins, without SIRENUSDT, and on SIRENUSDT, RAVEUSDT, POWERUSDT, IRYSUSDT.

### Reading
Bands: 95 %, coin-days drawn with return, 2 000 draws. The number of cells read is printed. No verdict word.
- **R1, price (his guess):** D = median share given back at 60 minutes, falls beyond the range less rises beyond the range. The guess needs D above 0 with the band off 0 on both ranges. **Against it:** D at or under 0 on both ranges, or the band's upper edge under +0.10 on both. Anything else: not shown.
- **R2, position:** against it if open interest rises over the holding interval in 50 % or less of rises beyond the range, or falls in 50 % or less of falls beyond it, on both ranges.
- **R3, the mark against mere side:** longs on falls should earn more where open interest fell than where it rose, shorts on rises more where it fell. Against it for a side if the difference of R is at or under 0 on both ranges; a band over 0 = not shown.
- **R4, spot:** if D (R1) on coins with no spot is as large as on coins with Binance spot, or larger, spot is not the cause.
- **R5, inside the range:** «sticks inside come back on both sides» is against the data if a side's median given back at 60 minutes is under 0.33.
- **R6, a mark of table 6 is worth a row** only if the shorts it would refuse LOSE $ on both ranges without SIRENUSDT.

## Table 7: funding, extreme and moving (added 27.12, before this reader's numbers)

Owner: «кстати да. если у монеты предельный фандос то скорее всего там будут продолжительные палки. или динамика в набор отрицательного фандоса».
**Seen before this rule** (the coordinator's count, stored lots of cell 1504; every $ here under the old post-only rule (H-621); $ a lot, Feb - Jul | Oct - Dec): short with the 24-hour sum under -1 %: +208 $ on 113 lots | +29 $ on 17; short with the sum still positive but fallen by over 0.2 pp in a day: -0.31 (15) | -1.31 (10), long there +5.67 (19) | +7.41 (3); sum negative and deeper by 0.2 pp: short +2.29 | +1.60, long +1.95 | +0.08; sum above +1 %: short -2.29 (11) | +6.39 (2), long -0.35 | -5.34.

- Funding rows: monthly public files (February - July; no January file is read), the minute-bar store (October - 19 December); unknown after. A rate is read only from the minute after its stamp. Cap = today's `fundingInfo.json` (not the day's); a coin not in it has no share of cap.
- **The stick on the prints** (every stick, both sides, every contract): the order's price is taken as 5 % from the reference; from the first print at or through it, the furthest print before a 2 % turn or 120 s after the stick's first mark. Size = reference to that extreme; past = the order's price to it; length = seconds from the list's mark to it. No such print: not counted.
- Sticks a coin-day: every coin-day with minute bars, classed by the funding state at its first minute.
- **With the squeeze:** a rise at a negative 24-hour sum, a fall at a positive one; against it, the two others.
- State: rate as a share of cap (at or under -50 %, -50 - -10, -10 - +10, +10 - +50, +50 and more) and the 24-hour sum (at or under -1 %, -1 - -0.3, -0.3 - 0, 0 - +0.1, +0.1 - +1, over +1).
- **Motion:** the 24-hour sum now less the 24-hour sum 8 hours, 24 hours, 3 days before: falling (by 0.2 pp or more), flat, rising; the crossing from a positive sum to a negative one and back (24 h) apart; open interest over the 24 hours up or down beside it.
- **R7, extreme (claim 1):** against it if rises at a 24-hour sum at or under -1 % run neither further past the order's price nor longer (medians) than rises at 0 - +0.1 % on both ranges.
- **R8, motion (claim 2):** holds on the sticks if rises with the 24-hour sum falling by 0.2 pp in a day run further past the order's price or longer than rises with a flat sum, band off 0, on both ranges.
- **Book rows** (live, one 500 $ deposit; both ranges), read as the answer only if R8 holds: no short where the sum fell by 0.2 pp in a day; the same and the long there twice the size; beside each, as many short lots removed at random (2 000 draws), and the row without live's three best coins; coins outside the list as a check of the sign.

## Numbers (after the rule; 2 343 cells read with a band)
Tables: `build-or-leave/t1 … t7d.tsv`, the rule answers in `reading.tsv`. $ = stored lots, made under the old post-only rule (H-621): the engine refused a post-only send when the last print before its arrival was beyond its price, an exchange refuses it only when the best quote crosses. «both» = both ranges together. Two ranges are written Feb-Jul / Oct-Dec.
In every $ table the largest fall and risk / reward stand first; «not counted» where the stored tables do not hold them. R tables and stick tables are groups, not a book: they have neither.

**Sticks:** 23 694 / 12 228 (603 of the latter from 19 - 25 December; 11 625 to 18 December). **Lots:** 12 283 / 5 231.

### 1. Price: the guess's direction is not there (R1)
| median share given back, breakout of 4 h | 60 min | 240 min |
|---|---|---|
| falls | 0.50 / 0.59 | 0.53 / 0.56 |
| rises | 0.58 / 0.62 | 0.66 / 0.71 |

- D (falls less rises, 60 min) -0.082 [-0.114, -0.041] / -0.028 [-0.094, 0.035]: against the guess by R1. Up-breakouts come back more than down ones at 60 min on February - July only (to 18 December: -0.016 [-0.082, +0.047] on October - December, critic); at 240 min on both (-0.13, -0.14). Inside the range the same gap is larger (-0.404, -0.296), so it is the side, not the breakout. The tip decides what is a breakout, so this mark is not known at the send.
- Past the tip within the hour, breakout: falls 0.54 / 0.52, rises 0.58 / 0.60.
- Inside the range: falls give back 0.33 / 0.38, rises 0.50 / 0.44. Falls of Feb-Jul are at R5's line (0.329 against 0.33).

### 2. Position: it moves as he says (R2), breakouts only
| breakout of 4 h | open interest, median | rises | falls |
|---|---|---|---|
| rise, both | +0.49 % | 59 % | 41 % |
| fall, both | -0.93 % | 28 % | 72 % |

Rises inside the range: open interest rises in only 36 %. So the up-breakout is a build in 59 of 100 and the down-stick a leave in 72 of 100, and the price follows for rises: with open interest up they give back 0.55 / 0.55 at 60 min, with it down 0.64 / 0.70, both bands of the difference off 0 (critic).

### 3. Within a side (R3)
| lots, R a lot, both | OI fell | OI rose | difference Feb-Jul / Oct-Dec |
|---|---|---|---|
| longs on falls | 0.37 (7 249) | 0.14 (2 218) | +0.32 [0.13, 0.50] / -0.03 [-0.38, 0.31] |
| shorts on rises | 0.25 (4 743) | 0.27 (3 232) | -0.07 / +0.12, both bands over 0 |

- Longs: the mark shows on Feb-Jul only. Shorts: nothing.
- Falls with OI fell give back 0.45 against 0.36 with OI rose; rise breakouts with OI fell 0.66 against 0.55.

### 4. Spot (R4)
- D is under 0 in every class: Binance spot -0.16 / -0.04, elsewhere -0.05 / -0.02, none -0.08 / -0.33 (wide). The price asymmetry he names spot for is not in the sticks.
- Found after the numbers, not in the rule: R of lots, long on falls against short on rises, both ranges: Binance spot 0.42 [0.24, 0.60] / 0.15 [-0.02, 0.32]; spot elsewhere 0.31 / 0.30; none 0.10 / 0.07. The long-short gap sits only on Binance-spot coins (0.25 / 0.37). One cell group of many, bands overlap.

### 5. Breakout and marks known before the send
| R a lot, all coins | longs Feb-Jul / Oct-Dec | shorts |
|---|---|---|
| order already beyond the 4 h extreme | 0.50 / 0.24 | 0.33 / 0.13 |
| order inside | 0.22 / 0.28 | 0.32 / 0.15 |
| coin still (range under 10 %) | 0.70 / 0.65 | 0.41 / -0.13 |
| not still | 0.21 / 0.17 | 0.29 / 0.22 |
| OI fell over the 4 h before | 0.48 / 0.33 | 0.38 / 0.11 |
| OI rose | 0.24 / 0.21 | 0.28 / 0.17 |

| shorts only on sticks inside the range, no deposit limit | largest fall | risk / reward | $ all shorts → inside only, old post-only rule (H-621) |
|---|---|---|---|
| live, Feb-Jul / Oct-Dec | not counted | not counted | 2 106 → 1 453 / 955 → 609 |
| assembly, Feb-Jul / Oct-Dec | not counted | not counted | 3 316 → 2 663 / 1 282 → 937 |

- Breakout shorts earn; refusing them costs.
- **Still × breakout** (`t3b_still_break.tsv`; critic's reading): order already beyond the 4 h extreme, coin still (range under 10 %):

| R a lot, long less short | Feb-Jul | Oct-Dec |
|---|---|---|
| list | +0.70 (300 lots) less +0.69 (502) = +0.01 [-0.36, +0.43] | +0.57 (81) less +0.29 (196) = +0.28 [-0.51, +1.27] |
| outside | +0.76 (1 170) less +0.22 (599) = +0.54 [+0.26, +0.83] | +0.56 (377) less -0.54 (252) = +1.10 [+0.57, +1.64] |

- «шорт на стоячих не выйдет» holds outside the list, bands off 0; on the list there is no difference. Moving coins outside show no gap (-0.24, -0.18).

### 6. The coin that climbs: none of these 15 marks is worth a row (R6)
- Hours with a new 24 h high in the last 72 were not among them: at 20 and more the refused shorts lose 14 and 37 $ (old post-only rule, H-621; SIRENUSDT not in it; critic, picked after the numbers). By R6 that is a mark worth a row (first section).
- Every row of `t6_refused.tsv` (15): the shorts it would refuse EARN on both ranges. Refused lots' $ under the old post-only rule (H-621), Feb-Jul / Oct-Dec, e.g. funding sum at -0.3 % or under 587 / 21; OI up with price up 549 / 435; last same-way stick kept 407 / 362; 3 or more kept in a row 222 / 171.
- Coins apart (SIRENUSDT, RAVEUSDT, POWERUSDT, IRYSUSDT) and the rest without SIRENUSDT: `t6_climbing.tsv`.
- Longs on a climbing coin pay more in one mark only: 2 kept sticks in a row, 0.76 / 0.66 against 0.32 / 0.24. 3 and more: 0.12 / 0.28. Not monotone.

### 7. Funding
**Claim 1, extreme: far more sticks, longer ones, not further ones (R7 not against).**

- **Far more sticks:** 0.98 / 0.84 rises a coin-day at a 24 h sum ≤ -1 % against 0.08 / 0.11 at 0 … +0.1 %.
- **The tail, a sum at or under -5 % a day** (critic), against 0 … +0.1 %: rises a coin-day 4.92 against 0.07 and 2.64 against 0.09; of 10 % and more 1.23 against 0.013 and 0.52 against 0.020; 90th percentile of a rise 13.7 against 12.7 % and 11.5 against 13.4 %; rises give back 0.72 against 0.53 and 1.32 against 0.48 in 60 min, falls 0.19 against 0.40 and 0.00 against 0.49. It holds 7.1 / 3.2 % of the sticks on 0.18 / 0.17 % of coin-days.

| lots of the list at -5 % and under | largest fall | risk / reward | lots, $ (old post-only rule, H-621), R |
|---|---|---|---|
| shorts, Feb-Jul | not counted | 1.85 | 242, +150 $, +0.50 [+0.15, +1.01] |
| longs, Feb-Jul | not counted | 2.32 | 242, +149 $, +0.49 [-0.09, +0.96] |
| shorts, Oct-Dec | not counted | 1.54 | 24, +10 $, +0.32 [-1.20, +1.84] |
| longs, Oct-Dec | not counted | 0.16 | 20, -18 $, -0.74 [-1.11, +0.16] |

- 19 and 4 coin-days of shorts: a lead, not a rule.

| rises | 24 h sum ≤ -1 % | 0 … +0.1 % |
|---|---|---|
| length, median s, Feb-Jul / Oct-Dec | 23.8 / 26.4 | 14.0 / 17.7 |
| past the order's price, median % | 1.15 / 1.10 | 1.11 / 1.09 |

- Length: +9.8 s [6.3, 13.5] / +8.7 [2.8, 16.7]. Past: +0.04 / +0.00, bands over 0. Size the same (6.2 %).
- Falls at cap ≤ -50 %: 25 / 32 s against 13 / 15 s at -10 … +10 %.
- With or against the squeeze it is not the side: falls at a negative sum are longer too (20 / 29 s against 12 / 12 s).

**Claim 2, motion into negative: holds on length only (R8).**
- Rises with the sum fallen 0.2 pp in a day against flat: +9.2 s [6.7, 12.0] / +5.0 [1.2, 10.2]; past +0.04 / +0.01 %, bands over 0.
- Rising funding is longer than flat too on Feb-Jul (20 against 15 s), not on Oct-Dec (15 against 18). Open interest up or down beside the fall: no steady difference (23 against 25 s; 26 against 21).
- On the list's lots with funding falling and open interest up over 24 h: R +0.11 (414 lots) and -0.02 (92) against +0.41 and +0.50 for the rest; differences +0.30 [-0.10, +0.75] and +0.52 [-0.16, +1.18], bands over 0 (critic).

**Book rows (live, one 500 $ deposit; $ under the old post-only rule (H-621)). Feb-Jul / Oct-Dec:**

| row | largest fall $ | risk / reward | $, old post-only rule (H-621) |
|---|---|---|---|
| as is | 68.1 / 52.4 | 1.57 / 1.53 | 2 102 / 895 |
| no short where the sum fell 0.2 pp | 86.0 / 40.0 | 1.57 / 1.54 | 1 836 (random removal median 1 841) / 884 (random 852; 6.5 % of draws at or above) |
| and long there twice | 91.8 / 43.9 | not counted | 1 674 / 865 |
| as is, without 3 best coins | 94.0 / 46.8 | 1.51 / 1.42 | 1 579 / 536 |
| no short, without 3 best | 110.9 / 37.1 | not counted | 1 362 (random 1 377) / 578 (random 511) |

No short at falling funding lowers the fall on October - December (52 to 40) and raises it on February - July (68 to 86).

- No row adds $ on either range with all coins. Outside the list: Feb-Jul worse than random, Oct-Dec slightly better.
- Lots, R a lot: shorts at a sum ≤ -1 % 0.50 / 0.12 against all shorts 0.32 / 0.14: shorting negative funding is not worse.
- One cell loses: shorts at a sum above +1 %, -0.35 [-0.61, -0.06] both (-0.51 / -0.18; 314 lots). It was in the coordinator's count seen before the rule.

### What the thesis gets and does not
- Gets: open interest moves as he says on breakouts, and after up-breakouts the price follows it on both ranges; outside the list, on still coins beyond the range, longs beat shorts; longs into a fall with OI fell pay more on Feb-Jul; a long-short gap in R on Binance-spot coins.
- Does not: the up-breakout does not hold better than the down one (at 240 min it holds worse on both ranges, and that is the side, not the breakout); on the list still coins show no long-short gap; none of the 15 marks of section 6 refuses losing shorts (the count of new highs, outside them, does at 20 and more).
- To look at next: the count of new highs on H-621's lots («Next», first section). The Binance-spot long-short gap ranks below: found after the numbers, one of many cells.

### Deviations and what was not checked
- The stamp of a `metrics` file is told with the contract's minute close, not the mark price.
- **June and July files are stamped 5 minutes early on many coin-days** (830 of 2 163 and 774 of 1 494 read), not only 30 Oct - 15 Nov (`open-interest.md`). Checked against mark-price files: June and July value/OI = mark at stamp + 5 min on about half of rows, April at the stamp. The reader reads each file's own stamp. 365 of 15 500 files do not tell and keep it.
- The tick store was read (lot loader, table 7's past and length): the brief's lever said minute bars only.
- «With the squeeze» has no row of its own; read from the sum bins.
- Lots of 19 - 25 December are not in the stored lots. Cap is today's, not the day's. Spot is by 24 December's constituents.
- Seen days only, no engine run. Code: `looks/src/buildleave/`, run `tools/p42/tk1125/build_or_leave.sh`, srv `/data/tk1125/build-or-leave/`.

### Drop basis
9 conditions, 0 checked as detectors (critic):
- 1 only labels: the fine step (list and outside are both shown).
- 8 reject: the 5 % size (53 555 / 22 021 list rows), the 5-minute merge of one stick (8 962 / 4 885), LYNUSDT, one broken lot (BABYUSDT), the first day of a range, no minute bars (7 874 rows, February - July), untold `metrics` stamps in the early days (8 files), the 500 $ deposit (book rows).

Lots stand on the old post-only rule (H-621); the stick tables do not. H-621 can turn any row whose gap is under the 8 and 21 % that rule has moved elsewhere: «no row adds $», the R of shorts at negative funding on October - December, and the lever of the first section (-2 and +0.4 % in $).

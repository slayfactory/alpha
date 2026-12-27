# TK-1125 / H-618: a stick that builds and a stick that leaves

Owner: «шорт на стоячих не выйдет скорее всего потому что когда лонг пробивает это с большей вероятностью набор» · «когда шорт пробивает с большей вероятностью выход» · «ну и я так понимаю это просто отличие рыночных механик наследуемых от спота» · «я про пробойные мувы говорил не подборные. у нас подборные» · «не, шортить палки внутри диапазона тоже неверно. глянь сирен ему диапазоны до пизды он просто вверх прет перехаями и все».

Thesis: a stick up that leaves its range is somebody building a position (open interest rises, the price stays or goes on); a stick down that leaves it is somebody leaving (open interest falls, the price comes back). So the long into the fall pays and the short into the rise does not. The owner's guess of the cause: spot has buyers who build and holders who sell.

## Rule, written before this reader's numbers

**Not blind:** seen before: long-line's R (long 0.83 / 1.01, short 0.29 / -0.54 on coins under 5 %); the coordinator's count for table 6 (SIRENUSDT shorts after a kept up-stick -22 $ on 24 lots, but all list coins +338 $ on 218; cell 1504).

### Days, sticks, lots
- Seen days: sticks and lots of 2 February - 31 July and 2 October - 25 December 2026 (the first day of each range is left out: its 24 hours before are not read). No bar, file or tick before 1 February, none of 1 - 30 September for the second range, none after 25 December. A horizon that runs past the range is missing.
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
**Seen before this rule** (the coordinator's count, stored lots of cell 1504; $ a lot, Feb - Jul | Oct - Dec): short with the 24-hour sum under -1 %: +208 $ on 113 lots | +29 $ on 17; short with the sum still positive but fallen by over 0.2 pp in a day: -0.31 (15) | -1.31 (10), long there +5.67 (19) | +7.41 (3); sum negative and deeper by 0.2 pp: short +2.29 | +1.60, long +1.95 | +0.08; sum above +1 %: short -2.29 (11) | +6.39 (2), long -0.35 | -5.34.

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
Tables: `build-or-leave/t1 … t7d.tsv`, the rule answers in `reading.tsv`. $ = stored lots; «both» = both ranges together. Two ranges are written Feb-Jul / Oct-Dec.

**Sticks:** 23 694 / 12 228. **Lots:** 12 283 / 5 231.

### 1. Price: the guess's direction is not there (R1)
| median share given back, breakout of 4 h | 60 min | 240 min |
|---|---|---|
| falls | 0.50 / 0.59 | 0.53 / 0.56 |
| rises | 0.58 / 0.62 | 0.66 / 0.71 |

- D (falls less rises, 60 min) -0.082 [-0.114, -0.041] / -0.028 [-0.094, 0.035]: against the guess by R1. Up-breakouts come back MORE than down-breakouts.
- Past the tip within the hour, breakout: falls 0.54 / 0.52, rises 0.58 / 0.60.
- Inside the range: falls give back 0.33 / 0.38, rises 0.50 / 0.44. Falls of Feb-Jul are at R5's line (0.329 against 0.33).

### 2. Position: it moves as he says (R2), breakouts only
| breakout of 4 h | open interest, median | rises | falls |
|---|---|---|---|
| rise, both | +0.49 % | 59 % | 41 % |
| fall, both | -0.93 % | 28 % | 72 % |

Rises inside the range: open interest rises in only 36 %. So the up-breakout is a build and the down-stick a leave, but the price after them does not follow.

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

- Shorts only on sticks inside the range: live 2 106 → 1 453 $ and 955 → 609 $; assembly 3 316 → 2 663 and 1 282 → 937 $. Breakout shorts earn; refusing them costs.
- Still × breakout: `t3b_still_break.tsv`.

### 6. The coin that climbs: no mark is worth a row (R6)
- Every row of `t6_refused.tsv` (15): the shorts it would refuse EARN on both ranges. Refused $ Feb-Jul / Oct-Dec, e.g. funding sum at -0.3 % or under 587 / 21; OI up with price up 549 / 435; last same-way stick kept 407 / 362; 3 or more kept in a row 222 / 171.
- Coins apart (SIRENUSDT, RAVEUSDT, POWERUSDT, IRYSUSDT) and the rest without SIRENUSDT: `t6_climbing.tsv`.
- Longs on a climbing coin pay more in one mark only: 2 kept sticks in a row, 0.76 / 0.66 against 0.32 / 0.24. 3 and more: 0.12 / 0.28. Not monotone.

### 7. Funding
**Claim 1, extreme → longer sticks: longer yes, further no (R7 not against).**

| rises | 24 h sum ≤ -1 % | 0 … +0.1 % |
|---|---|---|
| length, median s, Feb-Jul / Oct-Dec | 23.8 / 26.4 | 14.0 / 17.7 |
| past the order's price, median % | 1.15 / 1.10 | 1.11 / 1.09 |

- Length: +9.8 s [6.3, 13.5] / +8.7 [2.8, 16.7]. Past: +0.04 / +0.00, bands over 0. Size the same (6.2 %).
- Falls at cap ≤ -50 %: 25 / 32 s against 13 / 15 s at -10 … +10 %.
- With or against the squeeze it is not the side: falls at a negative sum are longer too (20 / 29 s against 12 / 12 s).
- Sticks a coin-day are far more often at an extreme rate: 0.98 / 0.84 rises a day at a sum ≤ -1 % against 0.08 / 0.11 at 0 … +0.1 %.

**Claim 2, motion into negative: holds on length only (R8).**
- Rises with the sum fallen 0.2 pp in a day against flat: +9.2 s [6.7, 12.0] / +5.0 [1.2, 10.2]; past +0.04 / +0.01 %, bands over 0.
- Rising funding is longer than flat too on Feb-Jul (20 against 15 s), not on Oct-Dec (15 against 18). Open interest up or down beside the fall: no steady difference (23 against 25 s; 26 against 21).

**Book rows (live, one 500 $ deposit), $:**
| row | Feb-Jul | Oct-Dec |
|---|---|---|
| as is | 2 102 | 895 |
| no short where the sum fell 0.2 pp | 1 836 (random removal median 1 841) | 884 (random 852; 6.5 % of draws at or above) |
| and long there twice | 1 674 | 865 |
| as is, without 3 best coins | 1 579 | 536 |
| no short, without 3 best | 1 362 (random 1 377) | 578 (random 511) |

- No row adds $ on either range with all coins. Outside the list: Feb-Jul worse than random, Oct-Dec slightly better.
- Lots, R a lot: shorts at a sum ≤ -1 % 0.50 / 0.12 against all shorts 0.32 / 0.14: shorting negative funding is not worse.
- One cell loses: shorts at a sum above +1 %, -0.35 [-0.61, -0.06] both (-0.51 / -0.18; 314 lots). It was in the coordinator's count seen before the rule.

### What the thesis gets and does not
- Gets: open interest moves as he says on breakouts; longs into a fall with OI fell pay more on Feb-Jul; a long-short gap in R on Binance-spot coins.
- Does not: after the hour the up-breakout does not hold better than the down one; no mark refuses losing shorts.
- To look at next: the Binance-spot long-short gap (pre-registered, a band on the gap itself).

### Deviations and what was not checked
- The stamp of a `metrics` file is told with the contract's minute close, not the mark price.
- **June and July files are stamped 5 minutes early on many coin-days** (830 of 2 163 and 774 of 1 494 read), not only 30 Oct - 15 Nov (`open-interest.md`). Checked against mark-price files: June and July value/OI = mark at stamp + 5 min on about half of rows, April at the stamp. The reader reads each file's own stamp. 365 of 15 500 files do not tell and keep it.
- The tick store was read (lot loader, table 7's past and length): the brief's lever said minute bars only.
- «With the squeeze» has no row of its own; read from the sum bins.
- Lots of 19 - 25 December are not in the stored lots. Cap is today's, not the day's. Spot is by 24 December's constituents.
- Seen days only, no engine run. Code: `looks/src/buildleave/`, run `tools/p42/tk1125/build_or_leave.sh`, srv `/data/tk1125/build-or-leave/`.

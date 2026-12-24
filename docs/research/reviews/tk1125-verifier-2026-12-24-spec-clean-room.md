# TK-1125 verifier: the live spec rebuilt from its own words (spec v8 on master 0d3a5ad8a), 24.12.2026

Scope vs owner words: «чек спеки. калибровка» · «не забывай проверять себя в спеке на хуйню» · «запрещено пользоваться пересидкой как взломом системы» - asked: does the text alone give the engine's trades. Done for entry, stop, exit, size and the clock of cell 3404; money at tape prices only, not at the book.
Speed first: own small Rust reader, built on Sofia (41 s, then 2 s), no engine run. 40 coin-days in 43 s on one core; 31 readings at once over 1 376 coin-days in about 16 min.

## Answer
**The engine does what we think it does; the text does not say it.**
- With the readings below my reader gives **59 of 59 lots of the 40 coin-days, no lot too many, every field equal** to the one-clock cell 3404 (blow, send, arrival, price, fill, size, stop, exit ms, reason, exit price): **47.23 R on both sides**. Against cell 1504 (old clock) 55 are equal and 4 leave earlier: 46.81 R; that is the amendment itself.
- The same reader on every coin-day of the fine step with an engine order (grid 0): **416 of 416 lots, none too many, all fields equal, 284.9 R = 284.9 R, 1 383 $ = 1 383 $**. Orders on these coin-days: 1 451 of 1 460 sent ones equal; the other 9 are ties and no lot of the book: 4 bounces of exactly 2.000 %, 1 blow of exactly 5.000 % (rounding of the last digit), 4 prints off the price grid (the engine wants more than half a step for a new extreme). On 167 drawn fine-step coin-days where the engine sent nothing the reader sends nothing.
- **From the words alone** (every silent place read the plain way): 67 lots against 59, **38 the same fill, 36 equal**, 21 missed, 29 too many. On all days 558 lots against 416, 252 the same.
- That still used one thing I knew from earlier replays: what «the MACD colour breaks» means. A stranger who takes «the first lower bar» gets 18 of 59 fills and 5 equal lots; «the sign turns» 33 and 16.

I am not a full stranger: I replayed orders and fills of this engine for H-536, H-537 and H-539. `src/wickentry/` was opened after the first comparison; the resend, the life and the step rule were taken from the code, the arrival ms, the taker's side and the start of the extreme were found from the prints before it.

## Object
Seed 1125: 26 coin-days with a lot (59 lots, 20 coins, 34 out by the MACD, 25 by the stop, 5 after a refusal, 2 cut in size), 8 with an engine order and no lot, 6 with nothing. Raw prints of the tick store, grid 0 (`mo=125`), stored lots of `/data/tk1125/reject/runs.tgz` p0.

## Whose fault
| | count |
|---|---|
| the engine is wrong | **0** |
| the text is wrong | **1**: row 12 «The limit of 500 $ never acts» (place 2) |
| the text is silent | **16 places** (place 2 among them), 13 move lots or money on these days |
| my reader was wrong | 3, repaired: a step limit that skipped one coin-day, the exit stamped by the arrival and not by its print, the first build of the reading «60 s from the end» |

## The silent places and the words to add
One place turned to the other plain reading, the rest as in the engine; all 416 lots of grid 0, one clock, tape prices, no deposit. Lots gone / new / same fill with another size or exit.

| # | place | other reading | gone / new / other | $ (1 383) |
|---|---|---|---|---|
| 1 | the price step | common divisor of the day's prints | 0 / 122 / 0 | 1 522 |
| 2 | one deposit | every lot is taken (4 grids: 413 lots, 1 385 $) | with the rule 406 lots, 1 322 $ | -63 a grid |
| 3a | «colour breaks», exit | first lower bar · sign turns | 0 / 0 / 308 · 0 / 0 / 235 | 940 · 1 109 |
| 3b | the same, life of the order | first lower bar · sign turns | 156 / 0 / 0 · 55 / 20 / 0 | 1 202 · 1 294 |
| 4 | prints of the arrival's ms | they stand after the order | 149 / 160 / 3 | 1 389 |
| 5 | which print fills | any side's | 2 / 2 / 0 | 1 383 |
| 6 | the extreme runs from | the first 5 % print | 11 / 12 / 2 | 1 386 |
| 7 | the bounce of 2 % | the blow's own print may be it | 0 / 0 / 0 (13 orders) | 1 383 |
| 8 | «if the bounce stands» | the last print is 2 % back · any print was | 8 / 7 / 0 · 10 / 12 / 2 | 1 363 · 1 396 |
| 9 | the life starts at | the blow's print | 1 / 0 / 0 | 1 383 |
| 10 | 60 s | one for both sides · from the end of the order | 18 / 3 / 0 · 4 / 4 / 1 | 1 411 · 1 425 |
| 11 | the blow of the stop | against the price 1 s before the send | 0 / 0 / 133 | 1 417 |
| 12 | the exit's print | any side's · strictly after the arrival | 0 / 0 / 144 · 0 / 0 / 157 | 1 490 · 1 248 |
| 13 | where a bar begins | `mo` 0 / 187 / 62 | 6 / 1 / 210 · 3 / 1 / 200 · 6 / 1 / 203 | 1 391 · 1 364 · 1 402 |
| 14 | start of the MACD, empty bars | 10 min or 1 h of history, not 24 h | 0 / 0 / 0 | 1 383 |
| 15 | two opposite lots of a coin | netted | 4 pairs open together, not counted in $ | |
| 16 | the second of the size cut | from the fill's print · only beyond our price | 0 / 0 / 5 · 0 / 0 / 6 | 1 379 · 1 370 |

A larger $ in the last column is no better rule: seen days, one grid, no drawdown.

**Words, ready to paste** as a section «How it is read» after «The trade»:
1. **Price step.** The coarsest of 1, 2, 5 x 10^k that at least 80 % of the prints of the UTC day before the blow stand on, divided by the price of the order. Not the common divisor (one settlement print makes it ten times finer) and not the exchange's present tick size. Without a day before, the step of the day itself (2 of 416 lots; it reads ahead, live such a contract waits a day).
2. **Deposit.** 500 $ without leverage. Lots are taken in the order of their fills, a lot only while its whole size fits beside the open ones; 6.75 of 413 lots a grid are refused (63 $ at tape prices). A resting order holds nothing. Row 12 becomes: «The limit of 500 $ never cuts one lot (the largest is 385 $); together the open lots reach it: 6.75 lots a grid are not taken.»
3. **The colour breaks.** Histogram of the MACD on closed bars, in our favour = above zero for a long, below for a short. First it must cross into our favour on the bar of the fill or a later one (a histogram already in our favour at the fill does not count, it must leave and come back). Then the first closed bar whose histogram is lower in our favour than the one before is the break. No bar before the one after the fill's can break. The order's life ends by the same rule with 6/52/21, counted from the print of its extreme.
4. **Arrival.** All prints of the arrival's ms stand before our order: they decide on the refusal and cannot fill it.
5. **Fill.** The first ms with a print strictly beyond our price in which the other side's taker trades at our price or beyond it.
6. **Extreme.** The furthest print since the reference print (the last one at or before 1 s before the first 5 % print), not since the blow.
7. **Bounce.** At the end of a ms: its last print is 2 % back from the extreme, no print of that ms from the bounce on made a new extreme, and it comes after the blow's own print.
8. **Resend.** At the news of the refusal, at once and at the newest extreme, if since that extreme one ms has ended 2 % back, wherever the price is now; else at the next such ms.
9. **Life.** Counted from the print of the extreme the order is sent at; every new extreme before the send starts it anew; the taking back flies 4 ms.
10. **60 s.** For each coin and side, from the first 5 % print, filled or not; the next blow counts when more than 60 s have passed.
11. **Stop.** A quarter of |extreme at the send / reference print - 1|, from our entry price; the reference stays that of the first 5 % print. Any side's print at the stop or beyond it triggers, from the fill's own print on.
12. **Exit.** The market order leaves at the trigger or at the bar's close, not before the news of the fill, flies 4 ms and gets the first print of our side at or after that ms (tape) or the book.
13. **Bars.** 0.25 s, begun at 0, 62, 125 or 187 ms after the quarter second; the headline is the mean of the four, **the robot must be given one**.
14. **History.** 40 times the slow period: 520 s for the life, 1 040 s for the exit; a bar without a print keeps the last price.
15. **Two sides.** Opposite lots of a coin stand beside each other: the account must be in hedge mode, else the exchange nets them.
16. **Size cut.** Other side's takers at our price or beyond, from the start of the fill's ms, 1 000 ms, the last one out.

## The keys that are not in the text
Proof in the code (master 0d3a5ad8a), and beside it the 416 equal lots of a reader that has none of them.

| keys | state | why |
|---|---|---|
| `kg` `cl` `nw` `sf` `taux` `rg` `dmax` `ls` `lk` `ln`, base `120:2.5:a0.275@2`, `rn` | **dead** | `ba=1`: the ladder is not run (`retune/driver.rs`, `blow.alone`); a window without an armed second still runs the blow; centre and sigma only fill the columns `level` / `centre` of a blow lot |
| `topn=0`, `2880:0` | **dead** | `armed_at` with 0 known wicks and rank 0 is always true (`grid.rs`) |
| `np=1` | **dead** | netting is skipped when `rx` is on (`driver.rs`, `rr.on()`); see place 15 |
| cap `10:1` | alive in the code, **never acts** | refuses the 11th lot of a side, and a second lot at the same price; on these days no two lots of one side of a coin were open together |
| `mt=2` | alive in the model's price only | 416 exits equal the tape's print less two steps (12 $ a grid) |
| `fc=100` | **alive** | cuts 12 of 416 lots; also makes the fill and the exit ask for the right taker (places 5, 12) |
| `rq=1`, `rs=0.25`, `rx=b`, `mx=1` | alive, in the text | 1 % of a fixed 500 $: 5 $ does not grow with the deposit |
| `mr=P`, `mo`, `ml=4`, `br=w`, `bx=2` | **alive**; `mr`, `mo` not said | places 3, 13 |

Defaults that act and are not in the string: `bq` 60 000 ms, `bw` 1 000 ms, `rsl` / `rsh` 0.3 / 5 %, `wf/ws/wg` 6/52/21, `rd` 500 $, fees 0.014 / 0.035 %.

## Not checked
- The headline 954 $: it is at the book, this is the tape. With the deposit the four grids give 409 / 405 / 407 / 404 = 406 trades, the headline's count.
- Contracts of a coarser step; the exchange itself (refusal, queue, margin of resting orders, mark price).
- Place 15 in $; places turned two at a time (only all at once).
- Beside, no proposal: without any quiet time 953 lots and 2 812 $ at tape prices, deposit and drawdown not counted.

Files on srv, `/data/tk1125/vq-clean/`: `main.rs` (the reader), `sample.tsv`, `fine.tsv`, `w1` - `w4` lots and orders by reading.

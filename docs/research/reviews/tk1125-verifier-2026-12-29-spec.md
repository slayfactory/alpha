# TK-1125 verifier: the spec v9 of version 4 against today's code and the raw ticks, trade by trade

**SPEC DOES NOT HOLD: a stranger with the text gets the same trades but not the same money, because 9.5 and 11.4 do not give the stored exit price; 6.3 also lacks half of the refusal rule.** The engine's trades themselves hold.

Object: `kb/task/TK-1125/spec-v9.md` against master `ee64d042a`. Version 4, a third off at +2.5 %, whole road 4 ms, 500 $ fixed. All numbers are measured on the backtest's stored lots and raw prints unless marked.

Owner words: «пока собираешь параллельно спеку провалидируй» · «не забывай проверять себя в спеке на хуйню» · «нужна максимальная правдоподобность движка» · «слушай а нет тут нигде никакого заглядывания в будущее?»

## 1. The count

| sample (fixed by a seed before looking) | equal | not equal |
|---|---|---|
| 60 lots: reference, extreme, send, limit, refusals, fill, size, stop, exit reason, exit ms, list, take | **60** | 0 |
| the same 60, $ within 0.02, exit priced the stored way (texts 9.5 and 11.4 below) | **57** | 3: no book on record at the exit |
| the same 57, $ within 0.02, exit priced by a full book at our first print | 23 | 34 |
| 10 orders taken away by the wave, 10 filled over 1 s after arrival | **20** | 0 |
| 10 refused orders, by the text of 6.3 alone | 2 | 8 |
| the same 10, with the missing clause (`seen`) | **8** | 2: a send new in the last pass is not judged |
| MAGMAUSDT 27 - 28 December, engine's fields | **18** | 0, and one stick is missing from the store (§4) |
| every other stick of the same coin-days, 664 | 663 stored | the same missing MAGMA stick; one send 1 ms apart (TUTUSDT 1786259127812), same fill and $ |

- 60 lots = 20 list long, 20 list short, 20 still-coin long, February - December, at 4 ms (seed 20261229). 30 orders: seed 20261230.
- MAGMA's $ are **not compared**: the executor's version 4 sizes for those days did not exist when I finished. The $ in §5 are mine.
- The three lots without a book: CTUSDT long 1790840702728 (+10.146 stored), RAVEUSDT long 1775829966426 (-4.923), STARUSDT long 1778736602578 (-0.132).

**The $ of the exit price.** On the 57 lots: 221.98 $ by my full book at our first print, **203.45 $ stored**. The stored side is lower on 45 of 57, by 8 % in sum.

| largest differences | mine, $ | stored, $ |
|---|---|---|
| DUSDT short 1775336827843 | +1.115 | -3.050 (**4.16 $ apart, the largest**) |
| BTWUSDT short 1791222402863 | +2.593 | -0.968 |
| BRUSDT short 1788434721552 | -1.548 | -4.926 |
| PHBUSDT long 1778659206823 | -3.258 | -4.919 |

Who is right: neither can be proved. The place of our order inside one millisecond is unknown. The stored side takes the end of that ms, so it is the harsh one, and I would keep it. Most of the gap is that choice (first print or last print of our side in the ms: -27.11 $ on the first sale, before the limit at the stop gives part back); the book kept as 14 distances costs -1.41 $.

**The two orders that differ** are sends that appeared only in the engine's second pass. Nobody asks the book about them, and they rest:
- PIEVERSEUSDT short 1776661200535: stored 2 refusals and a fill at 1.6764; judged, 5 refusals and a fill at 1.7348.
- CTUSDT short 1792395601175: stored 1 refusal, fill 0.36492, -5.17 $; judged, 125 refusals, fill 0.3998, -6.70 $.
- Limit of the effect: the last passes had 11 (February - July) and 2 (October - December) such sends on the four grids (`post-only.md`). $ over the ranges: not counted.

## 2. Nothing known later is used, but for the size cap

The tape and the book were cut at each decision's ms and the decision was made again: **1 216 decisions, 9 change, all of them the size cap.** Sends, order sizes, refusals, fills, stops, colour exits, takes, limits at the stop, sales and cancels: 0 change.

- The cap (8.2) reads the prints of the second after the fill: 9 of 94 fills (AGTUSDT, BANUSDT, BSBUSDT, CHIPUSDT, JTOUSDT, MAGMAUSDT, SKYAIUSDT, STARUSDT, XANUSDT). The spec already says so.
- It only cuts. In the sample it made 4 of 95 lots smaller; at full size they would have made 21 $ more (same exit price assumed, a model).
- Also set after the moment, and not a decision: the exit's price is held to the last print of its ms (harsh); an exit without a book is charged from the whole range's lots (R5).
- My reader was cut, **not the stored engine**. The two make the same trades (§1).

## 3. «To repair»: what is left, in $

| # | now | $ |
|---|---|---|
| R1 rounding at exactly 2 % and 5 % | open | 1 of 664 sends moved, by 1 ms; its fill and $ are the same: **0 $ here** |
| R2 price off the grid | version 1 only: version 4's limit is rounded to the step. Off-grid prints still make extremes | **0 $** for version 4's limit price |
| R3 still coins | **the stored side was right in the two lots whose address is on record**: CHIPUSDT 1776323900288 has 1.1 %, ARXUSDT 1782191629228 has 4.1 % in 240 minutes, by the text. All 115 filled longs off the list in my set get the stored class. AZTECUSDT and GENIUSUSDT: their blow is not written in the old record, not checked | **22.4 of the 23 $ closed** |
| R4 tolerance of the stop | the real gap is another: the reader takes the stop from a per cent rounded to 1e-4 % (up to 3e-7 of the price). 0 stop crossings moved among those both readings have; no stored exit ms differs where a book is on record | **0 $ here** |
| **R5, new** an exit without a book can be charged nothing | the charge is the worst quarter of the gaps in the coin's volume band. On the range's first day the day before has no volume, so the coin falls in a band of its own: on 1 October it holds **one** lot, gap -0.004 bps. The other bands charge 61 - 181 bps (`src/wickentry/book/recheck.rs:500`, `517`) | CTUSDT long 1790840702728: stored +10.15 $; at its own day's band (123 bps) about **-4.3 $** of that. The short beside it (1790840704337) has the same fault |
| **R6, new** the last half hour of a range is not read | §4 | about +12 $ on 28 December, one grid (my estimate from prints, no book on record) |

R5 repair, one line: an unknown volume, or a band with fewer than 20 walked lots, takes the charge of all bands together.

## 4. The missing MAGMA stick

MAGMAUSDT long, blow 1798500235659 (28.12, 23:23:55.659 UTC). By the text: sent .660, filled .665 at 1.02628, 364 $; a third at 1.05194; colour exit near 1.0671. The store has no order for it.

Cause: `src/wickentry/retune/driver.rs:1507` asks the tape for the window's end + 1 800 s + 60 s; past the last readable day the window is dropped (`wins_dropped_at_tape_end` = 5 on that run). **Every range loses the sticks of about its last half hour.** This matters for the days of card `В-399`: the 28th is not complete without the 29th's tape, which is closed.

## 5. Three trades, told in order

MAGMAUSDT, 28 December 2026, UTC. Road 4 ms. Price step 0.00001. Size = 5 $ / (stop + 0.049 % of fees), at most 500 $.

### A. Short, +19.11 $

| time | what happens |
|---|---|
| 17:42:52.196 | the price one second before: **0.98501** |
| 17:42:53.182 - .195 | buyers run it from 0.99 to 1.0235 in 14 ms |
| .196 | 226 prints, 126 332 $ bought, up to 1.0351. **5 % above the price of a second ago (1.03426): the stick counts** |
| .197 | the top is 1.0353; the last print of the same ms is 0.966. **More than 2 % back: we send** a sell limit at 1.0353 less 0.05 % = **1.03479** |
| .198 - .200 | on the road. The price prints 1.0406; our price does not move |
| .201 | the order arrives. Best bid 0.9901, far under us: **not refused**. This ms also prints 1.0413, but the prints of the arrival's own ms do not fill us |
| .204 | a print at 1.04338, past our price: **filled at 1.03479**. The top was 5.105 % above the reference; a quarter of it is the stop, 1.276 %. Size 5 / (0.01276 + 0.00049) = **377.25 $**, 364.6 coins. Stop at **1.04800** |
| .206 | the worst moment: 1.04487, 0.3 % short of the stop |
| .208 | we hear of the fill and send the take: a third at 2.5 % |
| .212 | the take stands at 1.00892; the price drops to 1.00187 in the same ms: **121.5 coins sold back, +3.14 $** |
| 17:42:56.625 | the MACD of the 0.25-s bars turns our way (-5.6) and deepens to -190.6 at 17:43:00.125; the price has been at 0.9493 |
| 17:43:00.375 | the bar closes at -186.6, **the first one weaker than the one before: exit** |
| 17:43:00.379 | the market order buys 243 coins at **0.96846** (first print 0.96586, the ms ends at 0.96611, the book is dearer): +16.12 $ |
| | fees -0.15 $. **Total +19.11 $** in 7.2 s |

### B. Long, +3.53 $

| time | what happens |
|---|---|
| 20:22:53.885 | the price one second before: **1.15911** |
| 20:22:54.874 - .884 | sellers push it from 1.121 to 1.102 |
| .885 | 1.10000. **5 % under the price of a second ago (1.10115): the stick counts** |
| .890 | the bottom is 1.08958; the last print of the same ms is 1.11437, 2.3 % back: **we send** a buy limit at 1.08958 plus 0.05 % = **1.09012** |
| .893 | on the road; the price prints 1.08295. Not ours yet |
| .894 | the order arrives. The best ask on record is 1.122: **not refused** |
| .895 | a print at 1.081: **filled at 1.09012**. The stick was 5.999 %, the stop a quarter, 1.500 %: **1.07377**. Size 5 / (0.0150 + 0.00049) = **322.86 $**, 296.2 coins |
| .901 | the worst moment: 1.07909, 0.5 % above the stop |
| 20:22:56.387 | one burst of 47 198 $ of buying to 1.12108: **the take, 98.7 coins at 1.11738, +2.69 $** |
| 20:23:00.180 | the best price, 1.13791. The rest is not sold there: no signal yet |
| 20:23:01.375 | the MACD turns our way (+5.2), then 9.0, 15.1 |
| 20:23:02.125 | the bar closes at -7.6: **exit**. The price has fallen from 1.121 to 1.097 inside that bar |
| 20:23:02.133 | first seller's print after the 4 ms: 1.09625. 197.4 coins sold at 1.09506 by the stored rule (+0.98 $), 1.09542 by the full book |
| | fees -0.14 $. **Total +3.53 $** (3.60 by the full book) in 7.2 s |

### C. Stopped long, -4.93 $

| time | what happens |
|---|---|
| 17:44:51.697 | the price at or before one second earlier: **1.16629** |
| 17:44:52.700 | 201 prints in one ms, 110 301 $ sold, from 1.122 to 1.09988. **Under 1.10798: the stick counts** |
| .701 | the bottom is 1.09722; the last print of the same ms is 1.12201: **we send** a buy at **1.09776** |
| .704 | the price prints 1.09748, a ms before we arrive: not ours |
| .705 | the order arrives; best ask 1.12417: **not refused** |
| 17:44:53.182 | 0.48 s later 1.09604: **filled at 1.09776**. The stick was 5.922 %, the stop 1.481 %: **1.08151**. Size 5 / (0.0148 + 0.00049) = **326.89 $**, 297.8 coins |
| .184 | the best it gets: 1.10165. The take (1.12521) is never near |
| .533 | 1.08086: **the stop is crossed**, 0.35 s after the fill |
| .537 | our order arrives as a limit **at the stop**, 1.08151; the market would pay less, so it rests, 100 ms at most |
| .541 | buyers take 3 863 $ at 1.08244 and higher: **all sold at 1.08151**, as a maker |
| | -4.84 $ and fees -0.09 $. **Total -4.93 $** |

The stop and the size are both known at the send: the stop is a quarter of the stick already printed, the size is 5 $ over that stop. Only the cap of §2 is read afterwards.

## 6. Texts for v10

Line numbers are of `ee64d042a`. `L:` = `looks/src/`, `S:` = `looks/sitecount/src/`, `E:` = `src/wickentry/`. Every function named in v9 still exists. Sections not listed (1.1 - 1.5, 2, 3, 4, 5, 7, 8.1, 8.2, 9.1 - 9.3, 10, 11.1 - 11.3, 12) gave the same result on the sample and need no change. The order of ties in 13.1 was not checked.

**1. Header, «Replaces ...» and «Code names».** Put: «Code: master `ee64d042a`. `P:` is gone, H-621 is on master. Cells 3404 and 7101 are the runs 2504 and 9101 of rule `bx=4` under the old names. August - September was read once (`exam`). The site shows version 4 at 4 ms.» *(The site stood at 6 ms on 29.12 while I read; check before landing.)*

**2. Words, «Flight = 4 ms each way».** Put: «Road = **4 ms** from the exchange's stamp of a print to our order standing there (news and order together; beside the exchange 2.2 ms at the middle, 2.7 in a crowd, `delay-tail.md`). After our own fill or refusal the page charges it twice, 4 for the news and 4 for the order (6.4, 9.4, 10.2). That is harsher than the measurement.»

**3. 0.1, days.** Add: «August - September and 19 - 28 December 2026 are open since. The engine drops a window that ends less than 1 860 s before the end of the last readable day (`E:retune/driver.rs:1507`), so the last half hour of a range has no lots. A range that starts before February takes its own first day as the floor (`L:longline/still.rs:45`, `floor_from`).»

**4. 6.2.** Replace by: «Old rule (`bx=2`, the last print alone): no stored lot of today stands on it.»

**5. 6.3.** Replace by: «Refused when, at the arrival, **either** of two prices crosses or equals ours (long: at or under our price + half a step; short: the mirror):
(a) the best quote of the other side from the last book picture, moved past every print since it;
(b) the last print since that picture whose taker met the other side (long: a buyer), moved past the prints after it.
No picture = the order rests. The last print alone refuses nothing (`L:bgrid/quote.rs:106` `crosses`, `275` `judge`, `944` `listed`; `E:crossed.rs`). The engine reads no book: refused sends are listed from a first pass and the engine runs again, a third time only if the new sends are over a tenth of the list. Sends new in the last pass are not judged and rest: 11 in February - July, 2 in October - December, four grids together.»

**6. 8.3.** Add: «Both ends are counted, the extreme and the stop (`L:riskset/books.rs:56`).»

**7. 9.5.** Replace the second and third sentences by: «The stored market sale stands only if **both** the exit's print made two steps worse **and the price the lot is charged by 11.4** are at the level or better (tolerance 1e-9; `L:assembly/read.rs:435` `limit_sale`; at the lot's own size `S:count.rs:213` `leave`). Else a limit at the level arrives trigger + 4 and waits 100 ms; it fills on the other side's takers a whole step past it, up to their coins; maker fee. What is left goes to market at: the charged price + (the book's sale at trigger + 108 less the book's sale at trigger + 4), both held to the tape's last print of any side.»

**8. 11.4, the price.** Replace «the book as of the ms of the print taken, walked for our size, held to our own side's print» by: «Take the last print of **our own side in that ms**, if it is newer than the book; without one, the last print of any side (`E:book/walk.rs:1002` `tape_at`, `1074` `own_caps`). Everything the book shows better than that print is gone. Our coins are sold into what is left, never better than that print. The book is kept as the $ within 14 distances of the best (0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1, 1.5, 2, 3, 4, 5, 7, 10 %), spread evenly between them; past 10 %, the first book after the moment, else 12 % (`S:book.rs:62` `through_tape`, `8` `BEYOND`). Our coins = the engine's size (8.1 - 8.2, before 8.3) and the other lots of the position leaving in that ms.»

**9. 11.4, no book.** Replace «less the worst quarter of the ... gaps» by: «less the mean of the worst quarter of the gaps between the print price and the walked price, in the coin's band (`E:book/recheck.rs:506`, `517`). A coin without a volume for the day before is in a band of its own; on 1 October that band holds one lot and charges nothing (R5).»

**10. 13.2.** Put: «Largest fall is in % of 500 $.»

**11. New section 14, the brake.** «Fall = the highest running sum of closed results / deposit, less the sum now, over closed pieces. The next order is a **half** from a fall of 4 % until under 2 %, a **quarter** from 7 % until under 3.5 %. Lots are counted with it and without it; the row says which (`S:brake.rs:23` `LAUNCH`, `brake.md`).»

**12. New section 15, the launch rule** (the robot's, not in the backtest's $). «From the 20th lot on, a fall over 8.6 % sends the orders to 20 $; the count goes on, on paper, as if the quarter had been sent. Back to the quarter under 7 %. After 100 small lots in all, off. The line of the lots won (0.540 x lots - 13.6) is only logged (`launch.md` §5; drawn at 6 ms).»

**13. «Ours, not the exchange's», row 4 ms.** «4 ms each way» → «4 ms, the whole road».

**14. «Known only afterwards».** Add two rows: «the exit's price is held to the last print of its ms | 11.4 | harsh, 8 % of the $ on 57 lots»; «sticks of a range's last half hour are not read | 0.1 | sign unknown». In the row of the exit without a book, «harsh side» → «harsh side, but nothing on a range's first day (R5)».

**15. «To repair».** R3: closed for two of four lots, the stored side was right. R4: the text of §3 above. Add R5 and R6.

## 7. How it was checked, and what was not

- Own reader in Rust, throwaway, not from the project's code: own decoders of the tick and book files. **The logic of order, life, fill, stop and colour exit was written from the text before I opened `blow.rs`, `macd.rs` or `engine.rs`.** Read by then: `L:assembly/read.rs`, `S:count.rs`, the two file formats and the record of 27.12, so 9.5 and 11.4 are not blind.
- Added after comparing, and therefore not from the text: the clause (b) of 6.3, the last print of the ms, the 14 distances. These are the three places where the text fails.
- A first sample was drawn from the site's feed, which had been moved to 6 ms. I threw it away and drew again from the 4 ms feed with the same seed. No lot of the first draw had been opened.
- 8 lots outside the sample also differ in exit price. One is the CTUSDT short of R5; all 8 have no book in the stores I read.
- Files: srv `/dev/shm/tk1125-sv/` (`sample-lots.tsv`, `sample-orders.tsv`, `fin2/mine.tsv`, `fin2/diff.tsv`, `fin2/cuts.tsv`, `tell/`), in memory only: lost at a restart.
- No engine pass, no lock, closed days not opened. Own units at 2 cores and 3 - 4 GB. **Deviation:** my first counting unit started with about 7 GB free, under the floor of 8; the builds did not check the floor. The runs of the reader did.
- Not checked: MAGMA's $ against the executor's; the constants (the critic's part); August - September as a range beyond the sampled lots; the stored engine on a cut tape.

Scope vs owner words: «последовательно посмотреть на сделку от возникновения палки» is §5; «заглядывания в будущее» is §2, one place, it only makes a lot smaller; «правдоподобность движка»: trades 60 of 60, the money errs to the harsh side except R5. Nothing was added beyond the brief but R5 and R6, both found on its sample.

Speed first: n/a, reading and a replay of a small sample; the reader's run went from 113 - 131 s to 64 - 68 s by keeping the opened books.

# TK-1125 critic: the hypothesis bank, entry A1 without a ladder — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/hypothesis-bank.md` at a08ab7a94 (below: «bank»), its `bank/scripts` and `bank/out`, and the ladder run PS-1463. My scripts and tables: srv `/data/tk1125/critic-bank/`. All numbers are measured by a model on 1 Oct – 18 Dec 2026, LYN out, one 500 $ order. Bands are 95 %, 3-day blocks. Every split of mine was found after the look. No Rust run, no other month opened.

**Verdict: FIX before A1 goes to the owner as more than «my reasoning».** The arithmetic is right and I found no look-ahead. The sentence over it is not right:

1. The plus depends on a stop that sleeps for 10 s. Awake at once, the same trades make -404 $ [-747..-91].
2. The gain of the slow exit comes from trades that are in minus. By В-363 item 2 only the plus side counts, and there it is -70 $ [-541..+298].
3. «Inside the engine's gate» and «2 h after a known wick» describe a different filter from the one that was applied.

What stands: the blow itself matters (smaller blows and quiet moments lose), and A1 trades mostly on blows the ladder did not take.

## Corrected sentence for the owner

> After a blow of 4 % within 1 s, one order at the blow's extreme made +1 372 $ on 624 trades in three seen months. That needs a stop which sleeps for the first 10 s. With a 3 % stop awake at once +948 $ [+281..+1 774] is left. With today's exit 6/52/21 it is +636 $ [-185..+1 487]. Mostly different blows from the ladder's. A model in Python, not yet in the Rust engine.

## Verdict per item

| item | verdict | in one line |
|---|---|---|
| 1 look-ahead and fills | PASS on causality, FIX on the stop and the gate's name | 624 of 624 trades recomputed equal |
| 2 selection | PASS with the widened band | +113 $ at the lower end over 292 cells, +998 $ when the cell is picked on two months and read on the third |
| 3 concentration | FIX the wording | October 53 %, top 10 trades 37 %; the ladder books have the same fat tails |
| 4 A1 against the ladder | PASS, additional money | 430 of 624 trades have no 4350 fill of that side within 60 s, +1 288 $ |
| 5 PS-1463 | FIX | the label of 4352 lacks «edge, not bracketed»; no neighbour test ran in group (f) |
| 6 sections 3, 4, 5, 7 | FIX | the avalanche line of section 4 rests on 3 blows |

## 1. A1 line by line

**Recount.** My own event loop (`csim.py`, prices as integers, written from the text of the bank) gives 624 trades and +1 372.06 $. Fill time, exit time, price and dollars are equal on 623; the last one differs by 1 ms in the event time (exactly 4.00 %, float rounding) and has the same dollars. 25 random rows: `recount25.tsv`. Both programs share the tick store and its decoder.

| point | finding |
|---|---|
| extreme | prints up to 50 ms before the order arrives: clean |
| event second | reference = last print at or before t - 1 000 ms: clean |
| hour rank | 3-h range and 24-h volume from minute bars that end before the hour (`wickfit/bars.rs` `natr_one`, `hour_series_span`): known at the hour |
| window start | a wick is stamped at the close of its candle (all 3 239 stamps are whole minutes; only 2 events fall in the first minute after one, 40 in the minute before one): known at D. The strict rule of 6 earlier bursts is used |
| MACD | bar close = last print strictly before the bar end, exit price 100 ms later: clean. The other three bar offsets give +1 352 / +1 395 / +1 454 |
| day edges | no A1 event in the first minute of a day |
| one event a minute | ours. 37 trades start while another of the same coin is open; one order at a time gives 587 trades, +1 280 $ |
| fill | needs a print strictly beyond the level: conservative for the queue |
| volume | 65 fills saw less than 500 $ printed beyond us within 100 ms; filled only by that volume the sum is +1 230 $ |
| post-only | 19 doubtful trades (the other side at or beyond our level) make +73 $; without them +1 299 $ |
| exit side | last print of either side - 2 ticks. Last own-side print: +1 193 $; own side - 2 ticks: +1 073 $; first own-side print after the order: +1 475 $ |

**The stop is the result.** Same 624 trades, exit 12/104/42:

| stop | $ | Oct / Nov / Dec |
|---|---|---|
| 0.1 % beyond the extreme, awake at once | -404 [-747..-91] | -216 / -96 / -92 |
| awake after 1 s | +16 [-424..+485] | -3 / +49 / -30 |
| 3 s | +278 [-241..+797] | +110 / +212 / -44 |
| 5 s | +769 [+200..+1 353] | +301 / +295 / +173 |
| 7 s | +1 127 [+542..+1 784] | +588 / +396 / +144 |
| **10 s (the bank)** | **+1 372 [+728..+2 115]** | +728 / +402 / +242 |
| never | +1 368 [+691..+2 110] | +706 / +375 / +287 |
| fixed 1 % from our price, awake at once | +383 [-103..+877] | +128 / +188 / +66 |
| fixed 2 % | +626 [+77..+1 204] | +343 / +264 / +19 |
| **fixed 3 %** | **+948 [+281..+1 774]** | +528 / +323 / +97 |
| fixed 5 % | +1 012 [+300..+1 805] | +628 / +304 / +80 |

- All 15 cells with X 3 – 5 % and W 150 ms – 2 s are negative with the stop awake at once (-138 to -938 $).
- The sleeping stop adds nothing over no stop (+4 $). 165 trades (26 %) end on it, -2 063 $.
- It is not the book's stop either. The engine puts it beyond the extreme of the first 10 s, the bank beyond the extreme at the fill. With the book's rule A1 makes +1 246 $ [+604..+1 960].
- 365 trades (58 %) go deeper than 1 % against us, net -1 078 $; 146 of them came back to plus, +1 517 $. That is more than the whole result.
- The 3 % stop also cuts the tail: worst trade -33 $ instead of -79 $, worst 1 % -24 $ instead of -49 $.

**The exit.** Against 6/52/21 on the same trades 12/104/42 adds +736 $ [+295..+1 333]: +806 $ [+310..+1 410] on the 255 trades in minus at 6/52/21, -70 $ [-541..+298] on the 369 in plus.

**It is close to a timer**, which matters after «таймер мне совсем не нравится». Half of the MACD exits come 8.1 – 12.2 s after the blow. A plain hold gives +1 058 $ at 10 s, +1 096 $ at 15 s and +1 334 $ at 20 s. The MACD beats them by +314 [-23..+671], +276 [-233..+768] and +38 [-598..+602] $: not distinguishable.

**The gate has the wrong name.** `gtag.py` tests rank 1 – 25 and «inside a row of `windows.tsv`».
- Those rows are 24-h arms after a wick (72 h for the top 20), cut into pieces of at most 2 h. For 455 of 624 trades (+1 075 $ of +1 372 $) the last known wick is older than 2 h.
- The engine has more conditions than these two, so A1 also trades blows the engine did not take. Correct name: «the engine's coin list and armed hours».

**Ours, not his:** the 5-s life of the entry order (1 s +769, 5 s +1 372, 20 s +1 217 $), the 10-s sleep of the stop, the 4 % threshold, the 1-s ruler, one event a minute.

**Rust.** A1, A2 and the bank's tape results are Python passes over the tick store. By В-339 the pass goes to `src/` before the result is called more than a scan.

## 2. Selection and controls

- Family of `react5`: 315 cells, 292 with 40 trades or more. A1 is second by dollars. SE 368 $, z 3.72, widened band **[+113..+2 631]**, chance of such a maximum 1.2 %.
- With the 486 cells of `react3` added (gate and all coins): 778 cells, [+19..+2 725], 2.8 %. The other scans are not in this family, so the true width is larger.
- Choosing the best cell on two months and reading the third: +728 / +251 / +19, together **+998 $**. The optimism of taking the top cell of `react5` is about 300 $. A fair expectation on such months is about 1 000 $, before the stop question.
- The neighbourhood is even: 177 of 180 cells of kind B are positive; of kind A 54 of 112.
- The count of trials: section 10 adds up to about **2 600**, not 1 500. I added about 60 rows.

| control (same exit and stop) | trades | $ each | $ |
|---|---|---|---|
| quiet moment, same coin within 30 min of the blow | 16 321 | -0.67 | -10 936 [-13 911..-8 083] |
| blow 1 – 1.5 % | 9 371 | -0.63 | -5 872 [-7 248..-4 582] |
| blow 1.5 – 2 % | 3 534 | -0.61 | -2 170 [-3 185..-1 187] |
| blow 2 – 3 % | 2 297 | -0.32 | -728 [-1 546..+17] |
| blow 3 – 4 % | 774 | +0.05 | +36 [-495..+555] |
| **4 % and more (A1)** | 624 | +2.20 | +1 372 [+728..+2 115] |
| the same blows by market 0.3 s later, all orders | 1 634 | -0.54 | -884 [-2 697..+459] |
| 4 % outside the coin choice | 1 719 | +0.52 | +898 [-855..+2 731], Dec -256 |

The dollars per trade grow with the size of the blow, and the quiet moment loses. This is the strongest support for A1. The market order shows that the money is the distance to the extreme, not the direction alone.

## 3. Concentration

- October 53 % of the money, December 18 %. Top 10 trades 37 %. IRYSUSDT alone +393 $ (29 %).
- Without the best 5 % of trades +290 $; without the best and the worst 5 % +1 461 $. Without the best 5 coins +283 $; without the best and the worst 5 +600 $.
- The ladder book 4350 behaves the same way: +795 $ without the best 5 % of positions, +6 671 $ without both tails.
- Reading: fat tails on both sides are the nature of the entry. The warning is the coins and October, not the best 5 %.

## 4. A1 against the ladder books

| book | A1 trades with no ladder fill of that side within 60 s | their $ | ladder on A1's blows | ladder elsewhere |
|---|---|---|---|---|
| 4034 | 405 | +1 281 | -2 351 | +4 629 |
| 4005 | 446 | +1 267 | -1 673 | +5 761 |
| 4350 | 430 | +1 288 | -1 788 | +6 898 |

- Columns 2 and 3 use 60 s around the blow, columns 4 and 5 use 10 s.
- Additional money, not the same. Correlation by day with 4350 +0.18, by 3-day block -0.19. The ladder loses on the blows they share. Why the ladder is absent on the others is not counted.
- «$ a phase» is the right unit: one phase is one run of the strategy, and A1 is one run. Two limits: the ladder's figure is a mean of four runs and has less noise; a phase of 4350 sees 1 680 of the 2 772 separate blows that the four phases see together.
- On his deposit, one 500 $ order at a time: A1 +1 280 $, 4350 +1 193 $ and 4351 +1 435 $ (means of four phases). A1 is level with them, not better.
- **Both on the same single order:** with 4350 +2 102 $, with 4351 +2 333 $, 63 – 76 % more than the ladder alone. A model, with the sleeping stop in both.

## 5. The ladder run PS-1463 by its section 4

| cell | label by the written rule | against 4301, $ | per 1 000 $ traded |
|---|---|---|---|
| 4350 | repeats the known direction, edge, not bracketed | +2 865 {+851..+4 879} | +1.46 {+0.60..+2.32} |
| 4351 | not visible (2.8 SE = 2 549 $) | +2 438 {-105..+4 980} | +2.62 {+0.96..+4.28} |
| 4352 | repeats the known direction, **edge, not bracketed** | +7 251 {+2 666..+11 836} | +2.69 {+1.12..+4.27} |

- 4352 lies outside both axes (`ls` 0.7, `lr` 1.1), so the edge note belongs to it. `ladder_read.py:85` adds it only for values on the list.
- `ladder_read.py:80` limits neighbours to cells below 4340. For group (f) the list is empty and the condition passes by itself. Group (f) was also added after the critic of the protocol.
- 4352 changes ladder and exit at once. Apart: the exit on the same ladder (4343) +4 512 $ [+2 307..+6 893], the ladder under the same exit (4350) +4 386 $ [+2 033..+6 703].
- The exit's gain split by В-363 item 2:

| ladder | total | lots in minus at 6/52/21 | lots in plus | plus share |
|---|---|---|---|---|
| 4301 → 4350 | +2 865 | +1 881 | +1 033 [+495..+1 626] | 36 % |
| 4341 → 4351 | +2 454 | +1 452 | +1 021 [+517..+1 574] | 42 % |
| 4343 → 4352 | +4 512 | +2 387 | +2 152 [+1 113..+3 345] | 48 % |

The worst move against the lot (MPU) grows with it, -129 → -149 bps on the base ladder; the best move (MPP) 123 → 145.

**The one safe sentence:** «On the three seen months the slow exit 12/104/42 made more than 6/52/21 on each of the three ladders; between a third and a half of the gain comes from lots already in plus, the rest from holding lots in minus.» Not safe: that 4352 is the better ladder for his 500 $. It holds up to 13 000 $ at once and pays 2 477 of its 9 496 $ for size.

## 6. The other claims

| claim | reading |
|---|---|
| § 3 «a blow at the END of a long breakout pays 2.7 times more» | 4350: +5.16 against +1.92 $, difference +3.23 [+1.03..+5.52], widened for 24 looks [-0.26..+6.73]. 4034: +1.28 against +0.99, +0.29 [-2.79..+3.10]. Safe only for a daily breakout 4 – 8 h old in the ladder books: 4034 +3.51, 4350 +4.16 $ a position, both widened bands above 0, all months of one sign. Not in the ladder-free entry (-0.11) |
| § 3 «a fresh hourly breakout pays nothing» | 4350: -3.33 [-9.01..+1.13], December of the other sign: not distinguishable |
| § 3, the definition | «first minute close beyond the N-hour extreme within 8 h» is ours. Age is not «конец»: ask him what he sees as the end |
| § 4 the spread closes in 3 – 5 ms | mostly, in the median: 4.1 bps before, 16.3 at the fill, 7.2 at 3 ms, 7.8 at 5 ms, 5.0 at 50 ms. In one event of ten still 30.7 at 5 ms and 19.5 at 50 ms. My count of the same days: 74 events, 44 separate blows, 10 coins, 3 days |
| § 4 «after an avalanche fill … 2.7 % BELOW at 5 ms» | **not safe.** 30 lots are 3 separate blows on 2 coins; the figure comes from one blow (-7.3 %), the other two give -0.4 and -0.5 % |
| § 4, no output | no file of section 4 lies in `bank/out` |
| row C, +10 252 $ at 1 ms | a ceiling of the tape, not a proposal, until the delay of a triggered order is measured |
| § 5 cost of size | safe as a sign and an order (depth known for 99 % of exits). The size waits for the full-book count: the snapshot comes every 30 s and the exit about 10 s after the blow, so many snapshots show the book before it and the cost is probably too low (not counted) |
| § 7 bans, marks, leaving at once | safe as «not visible on these days» |
| § 7 one-sided blow (≥ 90 %) | another count needed: one bin of eight. The next bins (80 – 85 %, 85 – 90 %) give -77 and +168 $ in 4034, no trend |
| § 7 «none removes the blow deeper than 12 %» | safe: negative in all 24 cells. The class is known only afterwards |

## FIX list

1. `hypothesis-bank.md:13`, `:54`, `:66` → add the stop table: awake at once -404 $, 3 % awake at once +948 $; name the 10-s sleep as ours.
2. `:13` → add the split of the exit: +806 $ on trades in minus, -70 $ on trades in plus; with 6/52/21 A1 makes +636 $ [-185..+1 487].
3. `:34`, `:43`, `:54` → «rank 1 – 25 and armed 24 / 72 h after a wick», not «the engine's own gate», not «2 h».
4. `:13` → widened band [+113..+2 631]; +998 $ picked on two months and read on the third.
5. `:69` → «level with a hold of 20 s»: the exit is not shown to be better than a timer.
6. `react5.py` → the pass in Rust under `src/`, with the book's stop, before the next reading.
7. `ladder_read.py:80`, `:85` → neighbours inside group (f) or the note «no neighbour»; edge for values outside the list.
8. `:85` → the sentence on the breakout narrowed to 4 – 8 h; 4034 shown beside 4350.
9. `:93` → 3 blows, 2 coins; the 2.7 % line out until more avalanche days are read. The output of section 4 into `bank/out`.
10. `:126` → «one bin of eight», not «candidate».
11. `:147` → the total, about 2 600.
12. Drop basis table missing in the bank → add it (below).

## Record lines

- Scope vs owner words: «не скупись на гипотезы и тесты» is met; the bank stays inside his three months. «запрещено пользоваться пересидкой как взломом системы»: by the letter of В-363 a stop awake after 10 s is allowed, only variants without it are out; by mechanism A1's plus comes from sitting through a loss, so it goes to him with that sentence.
- Speed first: own passes over 806, 1 941 and 285 coin-days at 2 processes, 1 to 5 min each. Short table checks ran a few times beside them, so a third process was up for some seconds.
- Drop basis: 7 conditions, 0 checked as detectors, 0 only label; 7 reject: LYNUSDT out (his) · rank 1 – 25 and armed window (ours, together 1 719 trades, +898 $) · 6 earlier bursts (ours, inside the window, not counted apart) · blow of 4 % (ours; 3 – 4 % is 774 trades, +36 $) · one event a minute (ours, not counted) · order life 5 s (ours, 948 orders not reached) · price already beyond the level (62 orders). The six that are ours: show the result with and without each.
- False positive: December holds 18 % of A1, the best month (October) 53 %, the top 10 trades 37 %; all of it goes when the stop is awake at once.
- False negative: X 5 %, W 1 s has 3.48 $ a trade and wr 62 % for 279 $ less; X 5 %, W 150 ms loses least with the stop awake at once (-138 $) for 300 $ less; the 3 % awake stop cuts the worst trade from -79 to -33 $ for 424 $ less.
- Cell: the blow as a place to enter = lead, leaning true plus (dose, quiet control, neighbours). The size of A1 = framed, our sleeping stop.

## Development

- **What works and why.** The size of the blow: dollars per trade rise from -0.63 to +2.20 as the blow grows from 1 to 4 %, and +2.76 at 5 %. The order at the extreme earns the distance; a market order at the same moment loses.
1. **A1 with an honest stop.** 3 – 5 % from our own price, awake from the fill, no sleep: about two thirds of the money stays. First variant for Rust.
2. **An exit that earns on the plus side.** The earlier exit scan found flow MACD 16/64 and three weaker bars to be more than a hold. Neither was tried on A1.
3. **A1 beside the ladder.** One 500 $ order for both gives +2 102 to +2 333 $. Count why the ladder is absent on 430 blows: the condition that stops it may be worth opening for the ladder too.
4. **The first 100 ms.** 127 fills within 100 ms make 0.12 $ each, the later 497 make 2.73 $. Test an order that is pulled when the price rushes at it.
5. **Life of the order by event** instead of 5 s: until the first bounce of a set size, or until the next blow. This removes a timer.
6. **Blows of 5 %** and the slower order (1 s): fewer, larger trades that need no fast robot.
7. **Outside the coin choice:** +898 $, October only. Kept as an outsider; look for what differs in December.
8. **The end of a breakout:** daily, 4 – 8 h old, as a size rule in the ladder, after his own definition of «конец».
9. **The hole:** more avalanche days from the vendor's book before the triggered exit is discussed in dollars.

Not checked: the queue and the real delay, the effect of our own order, other months, the reason for the ladder's absence, the bank's rows E and F, the marks of section 9.

# Round 2 (22.12): what was added at 279261eae after the first record — FIX

Read: `kb/task/TK-1125/macd-exit/hypothesis-bank.md` at 279261eae, sections 2.4, 2.5, 2.6, 5, 6 (line numbers below are of that file) and the scripts `realexit.py`, `bookpx.py`, `obq.py`, `lstop.py`, `react6.py`, `react7.py`, `react7b.py`, `early.py`. Own scripts and outputs: srv `/data/tk1125/critic-bank/q1` … `q9`. Money: $ a phase (4 phases) for the books, $ in all for the one-order entry; bands 95 % over 3-day blocks. No Rust run, no other months.

| item | verdict | the number that decides |
|---|---|---|
| 1. exits through the vendor's book (§ 5) | **PASS** | own walk gives the same +732 / +4 034 / +1 134; the filter gives the same money at 0.2, 0.5, 1, 2 s |
| 2. the sleeping stop (§ 2.6) | **FIX** | the 0-s row is right (−848 / −354 by the engine's rule); missing: awake stop AND real book together, 4350 +2 898, 4034 +259 [−2 003..+2 406] |
| 3. second order, clock-free entry (§ 2.4, 2.5) | **FIX** | the bounce form holds: +1 173 $ against +1 012 of the clock; `react6.py` made one attempt a blow and lost 557 of 938 fills |
| 4. marks of the book (§ 6) | **PASS**, narrower words | marks before the blow: only a gain of about 1 000 $ or more could be seen |

## Safe sentences for the owner

- **The 10-s sleep:** «A stop at the edge of the wick cannot live with a ladder: awake at once it turns 4350 from +5 110 into −354 $ a phase. A stop 5 % from the average price, awake from the first fill, keeps +3 999 in the model and about +2 900 [+1 100..+4 700] at the real book prices. For the site book 4034 the same count is +259 $, not distinguishable from zero. No stop tried here removes avalanches.»
- **The entry without the 300-ms timer:** «The order can wait for a bounce of 1–3 % instead of 300 ms, the money is the same (+925 … +1 173 against +1 012 $). The second timer stays: fills later than about 5 s after the blow lose 370–565 $.»

## Item 1. The real book — PASS

- **Side and size.** Long leaves on the bid, short on the ask, size walked through the bins. My own walk, written apart, gives 4034 +732, 4350 +4 034, A1 +1 134. The change is even by side: 4034 −720 long / −826 short, 4350 −564 / −512.
- **The 2 ticks are not counted twice.** `p_out` holds the ticks and the book price replaces it: `net_bps` is the gross by `p_out` minus 4.9 bps on every lot (1 %, 50 %, 99 % quantiles all 4.9).
- **What the change is made of.** The best quote is better than the model's price: +443 $ (4034), +482 $ (4350). Walking the size costs −1 989 and −1 558 $. No single exit carries it (largest −56 / +33 $).
- **The frozen-feed filter is fair.** Limits of 0.2 / 0.5 / 1 / 2 s give 4034 +732 … +736, 4350 +4 034, A1 +1 134; at 5 s 4034 has +721. A1 has 9 stale exits, 8 of them in one freeze of 1000000BOBUSDT. Leaving them out: +1 213 $.
- **The clock is the same.** The vendor's near quote against the last own-side print on the tape, shifted by −500 … +500 ms: the gap is smallest at −10 … 0 ms (2.4–3.6 bps from 50 ms after the fill on) and grows both ways. In the first 25 ms after the fill the book lags the tape: 55.6 bps at the fill itself, 5.9 bps 25 ms later. Exits are far from that moment.
- **To add in words.** 4034 through the book [−1 651..+2 986] includes 0. «Keeps a third» (line 170) is a point, not a finding.

## Item 2. The stop awake from the first fill — FIX

The engine's rule (`src/wickentry/engine.rs`, `grace_stop`): the level is the extreme of the tape up to the last fill PLUS the sleep. `lstop.py` keeps the extreme at the last fill. At 0 s the two agree; at 1–10 s they do not. My replay by the engine's rule returns the stored books (4034 +2 266 of +2 278, 4350 +5 073 of +5 110), so the replay is sound.

| stop | 4034 model | 4034 with the book | 4350 model | 4350 with the book |
|---|---|---|---|---|
| 0.1 % beyond, sleeps 10 s (stored rule) | +2 266 | +718 | +5 073 | +3 940 [+1 571..+6 144] |
| sleeps 5 s | +1 748 | +138 | +3 985 | +2 622 [+427..+4 632] |
| sleeps 3 s | +1 233 | −477 | +2 915 | +1 489 [−673..+3 562] |
| awake at once | −848 | −2 782 | −354 | −1 883 [−2 751..−1 133] |
| 3 % from the average, at once | +1 622 | −51 | +3 118 | +1 886 [+116..+3 667] |
| 5 % from the average, at once | +1 827 | +259 [−2 003..+2 406] | +3 999 | **+2 898 [+1 124..+4 676]** |
| 8 % from the average, at once | +1 807 | +281 | +4 609 | +3 572 [+1 289..+5 645] |

«With the book»: the walk of item 1 where the stop does not act; where it acts, the last own-side print minus the mean walk of that many lots. A stop leaves into a falling book, so this is still kind to the stop.

- **«The same stop awake at once» is the engine's rule at 0 s**, difference 22–25 $. But it is another strategy: it stands above the next rung, 1 070 of 4 911 lots (4034) and 905 of 3 953 (4350) are never bought. Say «the ladder is switched off», not «the stop is honest and the book loses».
- **The stored stop hardly exists.** In 4034 it acts on 2 of 2 076 positions a phase, in 4350 on 64 of 1 681. The book without it is the book.
- **The money of sitting through** in 4350: +4 034 with the sleep, +2 898 with 5 % awake. About 1 100 $ a phase come from positions that stood more than 5 % against us.
- **Avalanches.** The awake 5 % stop has more positions at −100 $ and worse, not fewer: 4350 17.5 against 13.2 a phase, 4034 20.2 against 18.5. 6+ lots: 4350 −1 972 against −1 648 $. Line 126 is right.

## Item 3. Second order and the clock-free forms — FIX

**The order sent on a bounce (line 111) was tested with one attempt a blow.** `react6.py` takes the first bounce only. If the level breaks in the 50 ms of flight, the blow is dropped; if the price comes the whole way back, the order is gone for good. Counted again with the order following each new extreme (same 1 634 blows, same exit, 5 % stop awake, 50 ms of flight, no 300 ms anywhere):

| bounce before the order | fills up to 5.3 s | $ | $ each | Oct / Nov / Dec | minus the clock | fills after 5.3 s |
|---|---|---|---|---|---|---|
| the clock: 300 ms, life 5 s | 624 | +1 012 [+327..+1 850] | 1.62 | +628 +304 +80 | | |
| 0.5 % | 682 | +1 039 [+363..+1 837] | 1.52 | +734 +233 +72 | +27 [−222..+301] | −370 [−755..−21] |
| 1 % | 597 | **+1 173 [+378..+2 173]** | 1.96 | +829 +219 +125 | +161 [−128..+448] | −447 [−879..−53] |
| 2 % | 373 | +1 064 [+477..+1 755] | 2.85 | +595 +238 +230 | +52 [−326..+434] | −565 [−1 082..−96] |
| 3 % | 214 | +925 [+451..+1 498] | **4.32** | +538 +78 +309 | −86 [−629..+428] | −496 [−925..−106] |

- The clock row returns the bank's 624 trades and +1 012 $, so the counter is the same. At 1 % the bank's version misses 557 of my 938 fills; 346 of them come within 5.3 s and hold +1 050 $.
- So line 111 is wrong twice: the form holds, and larger bounces are better a trade, not worse. «The money is not in a return after a bounce» goes. The same is seen inside the bank's own clock trades: 124 fills after a bounce under 0.5 % make −3 $, 382 fills after more than 1 % make +847 of the +1 012 $. The name «second prick» fits.
- All six bounces (0.25–3 %) are positive, but they were counted after the look, on the same three months: a candidate, not a proof.

**«Fresh for about 3 s» (line 113) was chosen after the look.** 0.1–3 s minus 3–5 s: +1.14 $ a trade [−1.47..+4.04], not resolved. Against 5–20 s: +2.74 [+0.91..+4.52]. By the life of the order the money is flat from 3 to 20 s (+923 / +1 012 / +928 / +937 / +940 at 3 / 5 / 7 / 10 / 20 s), so 5 s are not tuned. Safe: «nothing more is earned later than about 5 s after the blow».

**The order taken away by a bounce (line 112) — PASS.** It is worse than the 5-s clock by −857 / −660 / −515 / −420 $ at 1 / 2 / 3 / 4 %, bands below 0. This follows from the table above: it removes the order just before the good fills.

**The second order (lines 97, 107).**
- «Adds 40–70 %» is +7 … +66 % over the rows shown: 0.5 % lower +532 [−107..+1 449] (3 % stop), +668 [+45..+1 491] (5 %); 2 % lower +67 and +430 [−14..+897]. One of four bands is above 0.
- It is more money put in, not a better trade: $ a lot 1.54–1.74 against 1.52–1.62. The same 500 $ cut into two halves make 172–441 $ less than one order.
- «The first lot loses, the lots below make the money» holds by construction: a second fill means the price went on falling. Not a finding.
- «Positive in all 24 cells» (line 97) is the sleeping stop; say so.

## Item 4. Marks of the full book — PASS, narrower words

- **Before the blow (line 177).** Range −950 … +458 $ on 4034 confirmed; best mark +458 [−162..+1 325], on 4350 +428 [−130..+1 280]. The error is about 400 $, so the test sees a gain of about 1 000 $ and more. Write «no gain of 1 000 $ or more is visible in single marks», not «nothing helps». The marks together were not tried.
- **After the fill (line 178).** The cut by the middle 1 s later shows +2 609 $, and it is the loss itself: rightly refused. As a real exit it loses at 1–6 % (4034 at 2 %: −3 142 / −2 001 / −1 878 with a look at 50 / 100 / 300 ms).
- **«Most positions that deep come back»** holds at 1–6 % beyond (staying is better in 59–80 %). At 8 % and more it is a coin toss (staying is better in 52–66 %, 25–58 % end in plus), and for 6+ lots in 4034 too (40–63 %). Add the range.

## FIX list, round 2

1. Line 111 → replace by the re-armed count above; delete «larger bounces are worse» and «the money is not in a return after a bounce». Heading of 2.5 (line 109) → «the 300 ms can go, the 5 s cannot yet».
2. Line 113 → «nothing more is earned later than about 5 s after the blow; 3 s against 5 s is not resolved».
3. Line 107 → «+7 … +66 %, one of four bands above 0; $ a lot unchanged; on the same 500 $ less money».
4. Line 97 → «24 of 24 with the sleeping stop»; «the first lot loses» → by construction.
5. Lines 119–124 → say that the awake 0.1 % stop switches the ladder off (905–1 070 lots never bought); add the column «with the real book».
6. `lstop.py`, rows awake 1 / 3 / 5 s → not the engine's rule; do not quote them (4350 at 5 s: +3 451 there, +3 985 by the engine).
7. Line 170 → 4034 through the book is not distinguishable from 0.
8. Line 163 and A1 in § 5 → both carry the sleeping stop. Beside them: 4350 +2 898, A1 4 % +827 [+188..+1 547] (5 % awake; its 123 stopped exits still at the model's price).
9. Lines 177, 178 → words of item 4.

## Record lines, round 2

- Scope vs owner words: «таймер мне совсем не нравится» — one of two timers can go (item 3), the bank said neither. «запрещено пользоваться пересидкой как взломом системы» — about 1 100 $ a phase of 4350 are that; the numbers with the 5 % awake stop are the ones to show. «в анализе используй мпп и мпу тоже» — the bank gives `МПУ` for A1 only (line 66), `МПП` nowhere, neither for the ladder: open. «надо конкретно разобраться как убрать лавины» — not solved by any stop or mark here. «сравни с бинансом» — done, § 6.
- Speed first: own passes 1–4 min each at 2 processes with `nice`, 285 coin-days for the entry; one short table check beside them at times. The bank's tape passes are Python (`react6.py`, `react7.py`, `lstop.py`): fine as a scan, the candidate goes to Rust (В-339).
- Drop basis: 4 conditions, 1 checked as detectors, 0 only label. Checked: the 5-s life (fills after it −370 … −565 $). Not checked: the frozen-feed filter (keeps the trade, changes its price), one attempt a blow in `react6.py` (ours, wrong), lots after the stop not taken (follows from the stop).
- False positive: the re-armed bounce of 1 % has 31 % of its money in one 3-day block and 71 % in October; the 2 and 3 % forms are evener (23 and 22 %, 56 and 58 %), with 373 and 214 trades.
- False negative: line 111 closed a form worth +925 … +1 173 $; line 177 cannot see a mark worth less than about 1 000 $.
- Cell: entry by bounce = lead, leaning true plus (six neighbours, both sides, three months positive). 4350 with 5 % awake and the real book = lead. 4034 = unresolved.

## Development, round 2

- **What works and why.** The first bounce shows that the seller has stopped; the second push through the same extreme then finds few sellers left. The larger the bounce, the more a trade earns: 1.52 → 1.96 → 2.85 → 4.32 $ from 0.5 to 3 %.
1. **Bounce entry in Rust**, 1 / 2 / 3 %, the order follows the extreme, 5 % awake stop, protocol written before the run. First variant.
2. **An event in place of the 5 s.** What differs between a fill at 3 s and at 20 s: dollars traded since the blow against its own size, the speed of trades fallen to its usual level, a new blow on the market. The sign is known (late fills −370 … −565 $), the event is not.
3. **Size by bounce.** 3 % earns 4.32 $ a trade, 0.5 % 1.52: one order size for both wastes the deposit. A form for the 500 $ limit.
4. **The bounce condition for the ladder's lower rungs:** the next rung only after a bounce from the last extreme. This is a direct attempt at avalanches, where six limits fill in one second without any bounce. Not counted.
5. **`МПП` and `МПУ` of 6+ lots** against the rest, by second: does an avalanche ever stand in plus before it loses? Decides whether the exit or the entry is to be changed.
6. **Marks of the full book together**, not one by one, once there are more than 60 avalanches a phase to learn from.

Not checked: the queue and the real delay; the walk at the very moment of a stop; books 4005, 4351, 4352 by the engine's rule; the bounce entry through the real book; X other than 4 % in the re-armed form.

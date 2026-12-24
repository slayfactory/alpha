# TK-1125 critic, 24.12.2026: H-543, our own mark price

Page: `kb/task/TK-1125/own-mark-draft.md` @ `d4798f69a` (t3/tk1125-behind). Blind: no $, no R, no order was counted. Counts and code: `kb/task/TK-1125/own-mark/critic/`.

**Verdict: FIX, 7 texts.** The mark can be rebuilt, but not by the formula of the page. In a stick the printed mark is **the index of the same row x the last ratio mark / index, moving at most 3 % a row**. Our own quotes add nothing. The mark is also a real event: **the exchange throws people out 50 - 250 ms after the whole second**, and when the row moved, the ends of the sticks stand there too. That is worth more than the wall and comes first.

Scope vs owner words: «можно ли собирать свой марк?» - in part from the printed row alone (the catch-up of the cap), the rest only from the spot of the venues. «возможно ускорение марк прайса это и есть наш взлом?» and «ивент дривен марк даже гипотеза похож на взлом?» - the event is there by counts; whether it pays is not counted. «наверно надо выфснить ведущий спот более ликвидный. или агрегат. хз» - cannot be told from the tapes we can have (section 4). «сначала мвп собирай» - the first run is one pass, about a minute (section 5).
Speed first: stored rows only; the longest count 54 s (tape and liquidations), the others 1 - 36 s.
Drop basis: 3 conditions, 1 checked as detectors, 2 only label (checked: the mark already over 15 % off the index a minute before, 31 of 779 blows, nearly all contracts before a delisting. A first wider cut took 50, of them 19 ordinary jumps of the index, and was mended; labels: LYNUSDT out, coins without weights).
False positive: a row that moves and a liquidation may both be the blow itself; the ms of the second speaks against it (4 times fewer ends in the first 50 ms than in the next 50), the money of the event is not counted.
False negative: asked by the first 5 / 20 / 50 ms the event looks flat (0.0 - 0.3 % of the liquidations): it starts at 50 ms.

## 1. The formula in a stick

66 blows (every fourth of those whose book is stored; 62 - 63 after the delisting hours are out), best quotes at every mark stamp, 200 s before to 60 s after.

| seconds after the blow | nearest to the printed mark: index / index + 30 s mean / futures | row's move foretold: index of now x last ratio | the page's median of three | index + mean |
|---|---|---|---|---|
| 0 - 2 | 0.72 / 0.27 / 0.02 | **0.83** | 0.51 | 0.48 |
| 2 - 5 | 0.70 / 0.24 / 0.06 | **0.88** | 0.69 | 0.61 |
| 5 - 10 | 0.53 / 0.35 / 0.12 | **0.74** | 0.28 | 0.00 |
| 10 - 60 | | **0.50** | -0.16 | -1.07 |

"Foretold" = 1 - the sum of errors / the sum of the rows' own moves; all with the 3 % cap; the index is that of the row itself, so this is the formula and not yet a forecast.

- **The second number is not the median there**: it is the nearest one in a quarter of the rows. The ratio mark / index stays the same from row to row in 47 % of the rows of the first 10 s. Then the mark is the first number (index with funding).
- **The cap, not on the page.** 66.2 M rows of the store: 3 774 steps of exactly 3.000 %, 2 larger, on 262 coins. The index has no such cap (3 480 steps over it). In 452 of 748 blows a row stands at the cap in the first 10 s; those rows carry 44 % of all the way of the mark there.
- **Is 30 s right?** Before the blow the error is smallest at 30 s (median 0.075 %, against 0.105 at 20 s and 0.078 at 45 s). By rows that hit the printed value within 0.01 %: November peaks at 28 - 35 s (0.12 - 0.15), December at 32 - 35 s (0.10 - 0.12), October has no peak (0.02 - 0.06 at every length). After the blow no length hits over 0.04. So 30 s is not refuted for November and December, **not shown for October**, and does not matter in a stick.

The live check of the page (0.009 / 0.042 / 0.084 %) was a calm market; in the first 10 s of a blow the same formula, with the cap added, is 0.17 - 0.23 % off in the middle and 0.95 % at 90 of 100; index x last ratio 0.00 and 0.40 - 0.51 %.

## 2. What moves a row: the index or the walk of the mean

| seconds after the blow | a row's move toward the blow, % | index | walk of the mean | 748 blows: foretold by the index of now + cap | by the printed rows alone + cap | the same at H-537's fills |
|---|---|---|---|---|---|---|
| 0 - 2 | 0.459 | 0.401 | 0.121 | 0.82 | 0.04 | **0.27** |
| 2 - 5 | 0.916 | 1.017 | 0.064 | 0.89 | 0.29 | **0.42** |
| 5 - 10 | 0.276 | 0.200 | 0.025 | 0.75 | 0.18 | **0.23** |

- The index is nearly all of it. The mean's own walk is 26 / 7 / 9 % of the way, and as a forecast it brings nothing: printed rows + cap foretell 0.07 / 0.26 / 0.12 on the 62 blows, the same with our quotes of now and the index held **-0.01 / 0.24 / -0.11**. **Step 2b is empty.**
- Step 2c (our own futures inside the index): the index does 0.33 of the futures' way at the furthest row where our futures have no weight (12 blows), 0.21 under 0.25 (23), 0.41 at 0.25 and more (16); 3 s later 0.75 / 0.52 / 0.69. No order in it. **Not shown, too few.**
- **What is free: the catch-up of the cap.** The row prints index and mark together. When the index has jumped and the mark stands at the cap, the next row is foretold some 900 ms before its stamp, sometimes two or three rows ahead (462 runs of two capped rows and more). Two numbers of one message, no spot feed. **How good:** 2 893 rows foretold to move 0.3 % and more (235 coins, 664 coin-days, 2 049 first of their run): the row went that way in 81 %, at least half as far in 75 %, error 0.48 % in the middle and 3.3 % at 90 of 100, because the index may jump back meanwhile. Foretold 3 %: 712 rows, exact in the middle, the wrong way in 28 %. *(Mended in the second pass, P0: 525 of these rows point back against the capped row and are right in 21 %; the other 2 368 in 95 %.)*

## 3. Step 1

- **500 and 1 000 ms before the stamp is no ceiling of an own mark.** The index of the row does not exist yet: the setting looks at the spot of the next second. It then keeps the orders where the spot follows the futures and drops the others, which no robot could. It also changes who is armed (within 8 % of the wall) and who is pushed out of the 2 500 $, because both read the row. The honest ceiling of a rebuilt row is **+ 0 ms**.
- **The bar.** 445 / 554 / 654 $ mixes two books: 554 is the 1x deposit; like with like it is 445 / **589** / 654 $ (plain). So 250 -> 95 ms was worth 65 $. A flight of 20 ms made 231 $ and one of 100 ms 389 $: the path alone moves the sum by 150 - 350 $. **100 $ is inside that noise.**
- **367 lots.** The band of the main cell is +0.38 R [0.09; 0.85], about 165 - 1 560 $. A difference of 100 $ cannot be seen by sums; only by pairs, lot by lot, with the band of 3-day blocks.

## 4. Who leads

Weights of today, by lots:

| | wall lots (349 with weights, 88 coins) | live 1504, fine step (407, 51 coins) |
|---|---|---|
| Binance Alpha, no tape | 0.215 | 0.257 |
| Binance spot | 0.202 | 0.048 |
| our own futures | 0.107 | 0.185 |
| MEXC / KuCoin, no tape | 0.097 / 0.082 | 0.067 / 0.085 |
| Gate / Bitget / OKX / Bybit | 0.095 / 0.074 / 0.049 / 0.017 | 0.139 / 0.122 / 0.028 / 0.016 |
| **covered by tapes** (OKX, Bybit, Bitget, Kraken, Binance, Gate) | **0.44** | **0.35** |
| with our own futures | 0.54 | 0.54 |
| lots with 0.8 and more covered by tapes | 12 % | 3 % |

- The heaviest source of our coins has no tape. «One leads» would be said about less than half of the index.
- Clocks: a few tens of ms between exchanges do not matter for "whose move is in the next index row" (one row a second). They do matter for "who is first by ms", and there is a worse fault: a venue with more prints is first by having more prints. "The more liquid leads" would come out true by construction.
- Gate's archive answers for POWER_USDT 11.2026 (1.5 MB). KuCoin's archive answers for BTCUSDT (15.11.2026) and gives 404 for POWERUSDT: per coin, not probed further.
- **A shorter way:** `/fapi/v1/constituents` prints every venue's price beside its weight, Alpha included. A few days of it, one call a second on 20 coins, say who leads without any archive. It is a collector: the owner's word is needed.

## 5. The phase of the second

Stamps of the mark rows: 99.98 % stand in the first 10 ms of the whole second, so the ms of the second is the time since the row. 3 970 blows of 5 % and more, 1 October - 18 December; liquidations to 10 December 20:00 UTC, by their own trade time.

| set | n | first 5 / 20 / 50 ms, % | **50 - 250 ms, %** |
|---|---|---|---|
| even | | 0.5 / 2 / 5 | 20 |
| d. ms with prints in a calm minute | 1 769 minutes | 0.5 / 2.0 / 5.2 | 21 |
| **a. liquidations inside a blow, its side** | 19 477 | 0.0 / 0.1 / 0.1 | **82** |
| a. liquidations far from any blow | 1 648 634 | 0.0 / 0.1 / 0.3 | **87** |
| bursts of taker $ on prints alone, row quiet | 288 514 | 0.5 / 2.0 / 5.1 | 22 |
| **the same, row moved 0.3 % and more their way** | 39 056 | 0.4 / 1.8 / 4.5 | **36** |
| b. first 1 % | 3 970 | 0.7 / 2.2 / 5.3 | 22 |
| b. first 5 % | 3 741 | 0.5 / 2.2 / 5.4 | 24 |
| **b. first 5 %, row moved** | 860 | 0.2 / 1.7 / 4.8 | **36** |
| c. last extreme in 60 s | 3 970 | 0.5 / 2.1 / 5.2 | 27 |
| **c. the same, row moved** | 1 325 | 0.3 / 1.3 / 3.3 | **43** |
| c. the same, row quiet | 2 645 | 0.6 / 2.5 / 6.1 | 19 |

- **a is bunched, very strongly, but not in the first 50 ms.** Liquidations begin at about 50 ms, peak at 100 - 200, and are over by 300.
- **It is not made by the stream.** The one row a second of the stream could bunch crowded seconds, not lonely rows far from any blow. 90 % of the rows (494 103 of 548 033) have a taker print of the same side in their own ms. And the bursts, counted on raw prints without the stream, rise nearly 3 times in the 50 - 100 ms bin when the row moved their way (288 against an even 100), 1.2 times when it did not.
- **b and c are bunched only when the row itself moved.** The start of a blow (first 1 %) is flat: the mark does not start them. The run to 5 % and the end of the stick are not: 43 % of the ends stand in the 50 - 250 ms after a row that moved, about one and a half points of error (binomial, mine). Falls and rises are the same (27.4 and 27.2 % over all).
- **The size of the row calls them.** Share of seconds with a liquidation of the row's side: row under 0.05 % 0.5 %, 0.05 - 0.3 % 3 %, 0.3 - 1 % 20 %, 1 - 2.9 % 46 %, at the cap 66 %; of the other side about 1 %.
- **Rows foretold a second before** (cap, printed rows alone, 0.3 % and more): 2 102 in the hours whose liquidations we hold; 53 / 63 / 53 % of them had a liquidation of that side in their second. Not foretold ones: 21 %.
- **The printed row is late for this.** It reaches a robot at + 95 ms at best, the wave has begun at 50. Only a foretold row is in time.

By the coordinator's rule: a is bunched, b (5 %) and c too, **the event is real and the row foretold is worth more than the wall**. What the price does around it was not looked at.

One more use for H-537: the wall itself moves at most 3 % a row, so a stop behind it is passed by at most that per second.

## Texts

**1.** Replace "Mark = the median of three ..." up to the end of "What follows, a guess until counted ..." with:
"Mark in a stick, counted on stored rows (critic, 24.12): **the index of the same row x the last ratio mark / index, at most 3 % a row** (3 774 steps of exactly 3.000 %, 2 larger, in 66.2 M). It gives back 0.83 / 0.88 / 0.74 of the rows' moves 0 - 2 / 2 - 5 / 5 - 10 s after a blow; the public median of three 0.51 / 0.69 / 0.28. The mean of our own quotes adds nothing to a forecast. So the next row has two parts: **the catch-up of the cap, foretold from the last printed row about 900 ms before the stamp** (right way in 95 % of 2 368 rows; where the formula points back against a row at the cap the ratio is old and it is silent, 525 rows), and the index's own next step, known only from the spot of other venues."

**2.** Replace the thesis with:
"See: a printed row whose index has run ahead of its mark. Do: act before the next row, not after it. Why: liquidations are called by the mark and come 50 - 250 ms after the whole second (82 % of them in a blow, 20 % would be even); after a row that moved 0.3 % and more 43 % of the sticks' ends stand there. A printed row reaches us at + 95 ms, a foretold one is there before. If it is false, the price has already gone before the wave and nothing is left between our send and its end."

**3.** Replace step 1 with:
"## Step 1. Does the event pay (one run, one word)
Every row foretold from the row before to move 0.3 % and more by the cap (index x last ratio, at most 3 %), 1 October - 18 December, LYNUSDT and the last half hour before a delisting out. We send at the last row's stamp + 95 ms, 4 ms of flight, market, the way of the foretold row; out at market at the next stamp + 250 ms, 4 ms of flight; own side's prints, fees as live. One lot a coin and side at a time.
**Zero:** seconds of the same blows' minutes with no foretold row, the same coin and side, the same third of the price's move in the last second; the same send and the same way out.
**Word:** «the event pays» = the mean net % above zero and above the zero's, both with the wider band (3-day blocks, coin-days) off zero, without the largest coin and the largest day too. Else «the event is real, not paid this way».
Before any money (known: 2 893 rows, 2 049 first of their run, 235 coins, 664 coin-days, before the delisting cut): $ of the best three levels at the send; what the spread of the move lets us see.
Rows, no word: out at + 1, + 5 and + 10 s; the other way round (against the row) in at the next stamp + 250 ms; rises and falls; foretold 0.3 - 1 / 1 - 2.9 / 3 %. Tries: 1."

**4.** Replace step 2 with:
"## Step 2. Done by the critic, blind
2a and the cap: section 2 of the record. 2b (own quotes, index held) foretells less than the printed rows alone: dropped. 2c (own futures' share): not shown on 51 blows, dropped. 2d waits for step 3."

**5.** Replace step 3 with:
"## Step 3. Who leads: not from archives
The tapes we can have cover 0.44 of the index on the wall's lots and 0.35 on live's; Binance Alpha (0.22 - 0.26, the heaviest) has none. The question is put to a live record instead: `/fapi/v1/constituents` once a second on 20 coins for a week (every venue's own price and weight). **Read:** the venue whose move of the last second foretells the next index row best, beside the weighted sum; no «first by ms». Only after step 1 says that the event pays, and on the owner's word (a collector)."

**6.** Replace step 4 with:
"## Step 4. The wall with the foretold row (only a reason of its own, not the event)
The held cell of H-537, the order's price from the foretold row (last printed row + cap) at its stamp + 95 ms in place of the printed one; arming and the 2 500 $ still read the printed row, so the same orders are armed. Paired lot by lot against + 95 ms, the band of 3-day blocks off zero is the word. The row at its stamp + 0 ms is a ceiling, a row without a word. 500 and 1 000 ms before the stamp are not run: they look at the spot of the next second."

**7.** In the thesis and step 1 of the page 445 / 554 / 654 $ becomes "445 / 589 / 654 $ (plain sums; 554 $ is the 1x deposit of the + 250 cell)".

**What to cut for one short run:** everything but text 3. Its rows are already found (36 s), the tape of the same days takes 54 s, both measured.

## The mark hypotheses left alive, best first

| | hypothesis | what the counts give it | the one test |
|---|---|---|---|
| 1 | Before the wave: a row foretold by the cap, in with it, out when the wave is over | 2 368 rows foretold on, 95 % the right way (525 that point back are out, P0); 53 - 63 % with a liquidation against 0.5 % in a quiet second | text 3 |
| 2 | The end of the stick is the end of the last wave: against the stick at the stamp + 250 ms, when the next row is foretold quiet («иссякание ее инерции») | 43 % of the ends in the 50 - 250 ms after a moved row; 19 % after a quiet one | the net move from the stamp + 250 ms over 10 s, next row foretold under 0.05 %, against the same entry when it is foretold 0.3 % and more |
| 3 | The live rule by the phase of the second: do not enter before the wave of a foretold row, enter after it | the same | live's stored lots split by "a row foretold against us at the fill": one table, a label first |
| 4 | The wall of H-537 moved by the foretold row | 0.27 / 0.42 / 0.23 of the rows' moves at its fills | text 6 |
| 5 | The index from the venues' spot, a row at its stamp and not at + 95 ms | the index is 0.75 - 0.89 of a row | text 5, only after 1 or 2 pays |

Not alive by these counts: the mean of our own quotes; the mark as the **start** of a blow (first 1 % flat, 22 against 21 %); "who leads" from archives.

## Development

- Best working part: two numbers of one public message foretell the next row at the cap, 8 times of 10 the right way. No spot feed, no new server.
- Tests 1 and 2 are one pass over the same rows: the row in before the wave, and the row against it after. If 1 pays and 2 does not, the wave moves the price for good; if 2 pays and 1 does not, the price is ahead of the wave.

## Not checked

- Any price move, $ or R around the event: left for the page on purpose.
- When the wall itself steps inside the second (at the stamp or with the liquidations at 50 ms).
- The length of the mean in October; funding was not read, only the ratio.
- The mark rows exist for hours near a blow or near the wall, so the rates of section 5 are of such hours; liquidations after 10 December are not held.
- The weights are of 24.12.2026, not of the days counted.
- The trade time of the vendor's liquidation row is taken as Binance's own.

## Reproduce

`kb/task/TK-1125/own-mark/critic/`: `om.rs` (list of stamps; the three numbers), `fair.rs` (forecasts on the same rows), `len.rs` (length of the mean, own futures), `tell.rs` (748 blows and 331 of H-537's 429 stored fills; the other 98 had the mark 15 % off the index a minute before), `told.rs` (how good a foretold row is), `phase.rs` (ms of the second), `capliq.rs` (liquidations by the row's size; both built with `phase-cargo.txt` as Cargo.toml), the outputs beside them. Quotes: `book quotes` over the book store at the stamps. Blows: `wall-beyond.tsv` (779) and `who-blow/marks25.tsv` (5 % and more). On srv, 1 - 54 s each.

---

# Second pass, 24.12.2026: the event page (H-544, H-545)

Page: `kb/task/TK-1125/mark-event-draft.md` @ `73f25e832`. Three counts that decide were run, 3 s, 7 s and under 75 s: `back.txt`, `groups.txt`, `study.txt`. No price of the futures was opened.

**Verdict: FIX, 7 texts.** The largest fault is in my own `told.rs`: 525 of its 2 893 foretold rows are foretold the wrong way, and test 1 would have sent a lot after each. Test 1's zero is blind to the wave we land in (my fault too). Test 2 compares rows at the cap with rows off the cap. Test 3 lacks the column that makes it a rule: did we know the row in time.

Scope vs owner words: «иссяканию ее инерции» - test 2 is the only one that asks it, and must not answer it by the size of the row. «ивент дривен марк даже гипотеза похож на взлом?» - test 1.
Speed first: one pass over the same rows for all three tests (base 36 s for the rows, 54 s for the tape, measured).
Drop basis: 5 conditions of the page, 3 checked as detectors, 2 not (LYNUSDT by name, the stored hours); one is added, "foretold back", 525 rows, checked: 21 % right.
False positive: test 2 would say yes by the size of the row: 1 474 of 1 474 rows of one group are at the cap, 65 of 29 640 of the other.
False negative: test 1 sends 525 of 2 893 lots the wrong way and drops the second row of every run.

## P0. The foretold row itself: cut it in two

| foretold | rows | runs | went that way | at least half as far | error p50 / p90, % |
|---|---|---|---|---|---|
| **on**, the way of the capped row | **2 368** | 1 703 | **0.946** | 0.882 | 0.30 / 1.59 |
| **back**, against it | 525 | 422 | 0.211 | 0.128 | 3.30 / 6.00 |
| both, as `told.rs` has it | 2 893 | 2 049 | 0.812 | 0.745 | 0.48 / 3.33 |

- Why: a mark that has just gone the full 3 % was pulled further than 3 %. If "index x last ratio" then stands behind it, the ratio is old, not the mark too far. The formula contradicts itself and must be silent.
- Both facts are on the printed row, so the cut is known in time. My "81 % the right way" of the first pass is a mix of 95 and 21.
- "Back" is no sign of a turn either: in 79 % of such rows the mark did not come back.

## P1. Test 1

- **Every foretelling row is itself at the cap: 3 155 of 3 155.** By the formula it cannot be otherwise. So every lot is sent inside the strongest wave there is (66 % of such seconds have a liquidation), and "first of a run / later ones" parts nothing: the first one stands in a wave as well.
- **The zero is blind to it.** Seconds without a foretold row stand mostly after a small row. The nearest honest zero: rows of 1 - 3 % off the cap, the blow's way (7 927; 46 % with a liquidation). Rows at the cap with nothing foretold would be better, there are 65.
- **What parts it is the way itself, cut into legs:** the rest of the wave we land in (arrival to + 250 ms), the calm between (+ 250 to + 1 050), the foretold wave (+ 1 050 to + 1 250). The same lots, no new try.
- "One lot at a time" throws out the second row of every run: at its + 95 ms the first lot is still open until + 250. Hold on instead: one run = one lot.
- 2 893 is the number of rows that were foretold **and** came within 1.5 s; the rows that foretell are 3 155. Say which one is reproduced.

## P2. Test 2

| next row foretold, rows the blow's way | rows | of them at the cap | the next row went on 0.3 % and more |
|---|---|---|---|
| quiet | 29 640 | 65 | 0.25 (row 0.3 - 1 %), 0.35 (row 1 - 3 %) |
| more to come | 1 474 | **1 474** | 0.92 |
| back | 263 | 263 | 0.75 |

- **By construction, yes, in two ways.** The groups differ in the size of the row (3 % against mostly 0.3 - 1 %), so in everything that grows with a blow. And "more" says that the index has run at least 3.3 % in that row: at the same price the futures stand nearer to the index, there is less to come back. The difference would come out of the gap without any wave.
- One control is not enough, two are: the same **size** of the row (1 % and more) and the same **gap** futures / index. The seconds since the blow are the third, because a later row is nearer to the end by the clock alone.
- **"Quiet" is not "the last wave".** It only says that the mark owes nothing: a quarter to a third of these rows were followed by another one. So the mark can say "not over yet" (0.92) and has no word for "over". For his «не втыкаться посередине палки если она еще летит» the first is the useful half: it is a veto on entering against, and test 3 asks exactly that.

## P3. Test 3

- **30 lots a grid is no fair bar.** With a spread of 1.8 R thirty lots see 0.9 R; a group as good as + 0.3 R shows a loss about once in six times. Sixty see 0.65 R.
- **The missing column: did we know it.** A row reaches us at + 95 ms and an order is pulled 4 ms later. A fill in the first 99 ms after a stamp could not have been avoided by that row; the row known then is the one before. Without this column the table shows a rule nobody can trade.
- Also missing: a wave foretold **for** us (the page has only "against"), and $ a grid beside R.

## P4. Drops and blind counts

- The store is nearly whole for this event: 1 981 minutes with a capped row and a range of 2.9 % and more inside. Outside lie 8 290 minutes with such a range by the public mark candle, in 5 026 coin-hours, with about 114 capped minutes expected (6 %). They can be fetched (7 452 hours took 85 s); then the list is a full one and "the rows are of such hours only" falls away. PUMPBTCUSDT holds 1 440 of those minutes.
- GUAUSDT has 353 of the 549 foretelling rows of 15 - 17 December, 3 - 5 December hold 523: every mean also with one vote a coin-day.
- Nobody has looked whether the futures went along: a broken or thin venue can throw the index alone. A blind count and a split, no drop.

## Texts for the event page

**1.** "A foretold row", add after "reset it)":
"**Only rows foretold the way of the capped row count: 2 368 rows, 1 703 runs, 227 coins, 639 coin-days, 95 % went that way, 88 % at least half as far.** When index x last ratio stands behind a mark that has just gone the full 3 %, the ratio is old and the formula is silent: 525 rows, 21 % right, out of all three tests, counted." In "What is counted already" replace "the right way in 81 %" by "81 % the right way as a mix: 95 % of the 2 368 that go on, 21 % of the 525 that point back".

**2.** Test 1, replace from "Every row foretold" to "at a time." with:
"Every row that foretells the next one by 0.3 % and more. We send at its stamp + 95 ms, market, the way of the foretold row. If the next row, read at its own + 95 ms, again foretells 0.3 % and more the same way, the lot is held; else it goes out at market at that row's stamp + 250 ms; no next row within 1.5 s: out at market then. One run = one lot. Our own side's first print after the arrival; printed beside: how long after the arrival it came, and how many lots had none before their way out."

**3.** Test 1, replace the zero with:
"**Zero:** rows of 1 - 3 % off the cap, the blow's way (7 927): we land in a wave too, nothing is foretold. The same send, held as many seconds as the matched run. Matched by side, by thirds of the futures' move in the last second and by thirds of the gap futures / index at the stamp.
**Legs, on the same lots, summed over the rows of a run:** arrival to + 250 ms (the rest of the wave we land in), + 250 to + 1 050 (between), + 1 050 to + 1 250 (the foretold wave). «The event pays» is about the whole lot. «Because the row was foretold» may be said only if the last two legs together stand above the zero's same legs with the band off zero; else the money, if any, is of the wave that had already begun."

**4.** Test 2, replace the groups and the word with:
"Rows of 1 % and more, the blow's way only. **Owes:** the next row is foretold 0.3 % and more the same way (1 474). **Owes nothing:** the next is foretold under 0.05 % (7 992). Compared inside cells: thirds of the gap futures / index at the entry x seconds since the blow (0 - 2, 2 - 5, 5 - 60); a cell with under 30 rows in either group is out and counted; cells are weighted by the smaller group.
**Word:** «when the mark owes nothing, the price comes back sooner» = the mean move our way in 10 s is larger in the second group inside the cells, the wider band off zero, also without the largest coin and the largest day. If over half of the rows that owe find no cell: «cannot be parted from the gap», no word. It is not called «the last wave»: a quarter to a third of the rows that owe nothing were followed by another one."

**5.** Test 3, replace the columns and the last sentence with:
"At each fill: the ms since the last stamp; **the last row we knew in time to pull (stamp + 99 ms at or before the fill)**; its size; what it foretells: 0.3 % and more against us / for us / 0.05 - 0.3 / nothing; beside it the same by the last row printed, known or not. R a lot, $ a grid, stopped within 1 s, lots a grid. Under 30 lots a grid only the count is printed. A page of its own is opened if the group «against us, known in time» holds 60 lots a grid or more, stands at least 0.65 R under the rest, and is under it on each of the four grids."

**6.** "Before any money", add:
"4. The 5 026 coin-hours outside the store whose minute mark candle spans 2.9 % and more are fetched first (about 114 capped minutes expected beside 1 981). 5. Rows where the futures themselves went under 1 % that way in the last 10 s (the index alone): counted, a split, no drop. 6. The same with the row known at + 150 and + 250 ms: how many runs are left. 7. Which count is reproduced: 3 155 rows that foretell; 2 893 of them foretold and come, 2 368 on and 525 back."

**7.** To every mean of tests 1 and 2: "beside it the mean with one vote a coin-day (GUAUSDT has 353 foretelling rows in three days)."

# How this study must be built so that it gives neither a false yes nor a false no

## S1. The cut into halves

**3-day blocks are the right kind of cut; dealt alternately they are uneven.** Blind counts of the foretelling rows:

| cut | rows, one part / the other | runs |
|---|---|---|
| odd / even blocks | 928 / **2 227** | 731 / 1 615 |
| first 13 blocks / the rest | 1 153 / 2 002 | 857 / 1 489 |
| **dealt by count (below)** | 1 584 / 1 571 | 1 149 / 1 197 |
| the same, only rows foretold on | 1 196 / 1 172 | 840 / 863 |

Two blocks hold a third of all rows (3 - 5 December 523, 15 - 17 December 549), and both are even. So: sort the 27 blocks by their runs, deal them A B B A. No price was used.

- **Open half:** blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27.
- **Closed half:** blocks 4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25. Block n = days 3n - 2 to 3n counted from 1 October.

**Is it independent enough?** Against chance and many looks: yes. Only 3 of 2 346 runs have a neighbour of the same coin under 6 h away across a border of 3-day blocks, so squeezes are not cut in two. Against "the same coins": no, with alternate blocks 75 - 83 % of the rows stand on coins of both parts; so the closed half is also read on the coins the open half did not have, as a row. For "will it last": no, both are one autumn. That needs other months, and `В-358` closes them until he says otherwise.

**What is no longer blind.** The ms of the second, the cap, how often a foretold row comes, the ends of the sticks and H-534's moves at the wall were counted on all days; the live lots of test 3 were seen on all days. The closed half is closed for moves and $ around the rows only; the page must say it.

**What each half sees** (a model: spread of a lot 3 %, a guess until the zero is read; lots of one block alike by 0 / 0.5 / 2 %): 0.29 / 0.37 / 0.55 % a lot. The page's 0.15 % is out of reach. It is no small thing: 0.15 % on 500 $ and 1 703 runs is about 1 280 $, what the live rule makes in the same days. So the halves can find a large effect and cannot refuse a middling one.

**The ledger.** Every look at the open half gets a line (question, cut, horizon, result), empty ones too. To the closed half goes one frozen rule a question, at most four in all, in a fixed order; each is read whatever the one before said, and the four are judged together (Holm). A rule changed after its closed read is a new hypothesis for new days.

## S2. Controls against a false yes

| control | needed? | what it kills |
|---|---|---|
| clock + 500 ms, the same rows | **yes**, anatomy | "it is only the blow going on": a wave must be gone half a second later. Says nothing about lots held whole seconds |
| the same price move, quiet row | **yes**, all | "a fast price goes on or comes back anyway" |
| the same gap futures / index, quiet row | **yes**, all | "the futures only close their gap": the strongest rival |
| another coin's row in the same second | nearly empty | all coins share the stamp, so it only asks whether the second itself does something; the quiet rows already answer: ends 19 %, bursts 22 %, even is 20 |
| random coin-hours | not for the cap: **a full list is cheaper** (P4). For rows of 0.3 - 1 % still needed | "waves without a blow lose the money" |
| **missing: a drawn zero** | **yes**, all | inside every blow deal the labels «moved / foretold» anew among seconds of the same age since the start, 1 000 times: the noise of every table, many horizons included |
| **missing: index alone / with the futures** | yes | a thrown index of a thin venue |
| **missing: our futures in the index, weight 0 against above 0** | yes, a row | the price moving its own mark: then the row is an echo and not a cause |
| **missing: our own side's print against the book** | yes, money | a print that exists only because the wave took the other side |
| **missing: the minute's first second left out** | cheap, a row | what robots do at :00 |

Order of strength: the drawn zero, the gap, the price move, the clock. In the anatomy a yes must pass all four, for money the first three.

## S3. What would give a false no

| cause | the form that still sees it |
|---|---|
| too few rows | ask the mechanics on all rows that moved 0.3 % and more (some 31 600 the blow's way), as a slope over the size of the row and not a threshold; keep the 1 703 runs for money. Pairs inside a blow (this second against its own quiet second) in place of means between coins. Beside the mean the share of signs: half the runs see about 55 - 57 of 100 |
| the wrong way out | no way out in the anatomy: the whole path from - 1 s to + 60 s, with the furthest point each way. Ways out are chosen on the open half from the path, at most three |
| the wrong way in | the gross move first, from the price before the row, then what each way in costs: market at our own side's prints, a limit laid before the wave (passed strictly or not). «No» for the taker is not «no» for the limit |
| the wrong horizon | 50, 100, 250, 500 ms, 1, 2, 5, 10, 30, 60 s, judged by the largest of all against the drawn zero: ten horizons, one test |
| we know the row too late | the result as a curve over the lateness (0, 50, 95, 150, 250 ms), not at + 95 only: if it pays at 50 and not at 95, that is a reason for a nearer server and not a no |
| two opposite groups in one mean | three splits named beforehand: which wave of the run, thirds of the gap, fall / rise. P0 is the example: 95 and 21 made 81. All other splits go to the ledger |
| the effect has the other sign | every question is asked two-sided: with the row and against it |

**Three words only.** Yes: off zero against the drawn zero and inside the gap cells. **No: the upper edge of the band is under the cost of the cheapest way in and out** (0.049 % limit and market, 0.07 % market twice). Everything else is «not decidable, sees X %». A table without its X is not a result.

## S4. The questions, by worth

| | question | the count that decides | gate |
|---|---|---|---|
| 1 | **Anatomy.** What does the price do from - 1 s to + 60 s around a row: by its size, foretold or not, wave after wave, by the gap | the path against the drawn zero, open half | everything below reads its rows; first and alone |
| 2 | **Forecast by the cap.** How far will the mark go on: the whole debt (index against mark), 2 - 3 rows ahead, not one row | the debt against what was really walked, rows foretold on (95 % the right way for one row) | cheap, beside 1 |
| 3 | **Our live lots by the phase:** the veto "do not enter against while the mark owes" | text 5 | any time, a label; the money is already ours |
| 4 | **Money after the wave,** against the stick when nothing is owed | text 4, then the net of the group | if 1 shows a way back inside the gap cells |
| 5 | **Money before the wave,** with the row, taker | texts 2 and 3 | if 1 shows a move after + 99 ms larger than the fees |
| 6 | **A limit laid out for the wave** where 1 says that it ends | strict passes and the move after them | if 1 shows a depth the wave reaches and leaves |
| 7 | **When the exchange reads the mark:** liquidations (seen from 50 ms), the crowd's stops by the mark, the step of the wall | bursts on prints in seconds with a moved row and no liquidation row; the first print beyond the old wall by ms | needed for 6; stops by the mark are not seen before 50 ms so far (bursts 89 against an even 100) |
| 8 | **Forecast by the spot of the venues** | a live record of their prices | only if 4, 5 or 6 pays more when the row is known earlier; a collector, his word |
| 9 | **The rest of the formula** (length of the mean in October, funding) | exact hits by month | last: it does not move a row in a stick |

Mechanics stand at 7 and 9, not first: the ms and the cap are known well enough to start the anatomy. His own «как взять палку ближе к ее концу» is numbers 3 and 4, so it stands before the ride with the wave.

**The first run** is number 1 on the open half with its four controls, one pass, no word about money.

## Not checked in this pass

- Every price move and every $ around the rows. The 3 % spread behind S1 is a guess, the 1.8 R of P3 is that of earlier live lots.
- A capped row in the first second of a minute can hide from the minute candle (its step falls between two candles): about one in sixty is missed by the full list.
- Whether the crowd's stops are called by the mark or by the last price: the exchange lets each choose, the shares are not public.
- Why the ratio is old in the 525 rows (the futures ran, or the 30 s mean walked): not looked at.

## Reproduce, second pass

`kb/task/TK-1125/own-mark/critic/`: `back.rs` (foretold on / back, 3 s), `groups.rs` (the groups of test 2 by the row's own size, 7 s), `study.rs` (rows by 3-day block, the minute candles outside the store); outputs beside them, `.txt`. All read the stored mark rows on srv.

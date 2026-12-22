# TK-1125: the hypothesis bank of the wick / impulse strategy with the MACD exit (22.12.2026)

Owner words: «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «не то что бы мне это не нравится просто если это прям механика, то давай туда тоже гипотезы ебанём» · «Еще как гипотезу возьми - нахождение в конце проьойного сетапа» · «ты можешь погонять какие то микроструктурные вещи нормально подключив сторедж к серверу» · «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом».

**State: descriptive, NO critic record yet.** Every number is a model on 1 Oct – 18 Dec 2026 (LYN out), one market regime, the same three months for the search and for the reading. No forward run (В-358). Nothing here is a verdict.

How to read: «$ a phase» = the sum over the four start phases / 4, one limit 500 $. Three months as Oct / Nov / Dec, L / S = long / short. [a..b] = 95 % band of a bootstrap over 3-day blocks. Book 4034 = the site book (MACD 6/52/21), 4005 = the same with 12/104/42, 4350 = the ladder run's base ladder with 12/104/42 (PS-1463). Fees: maker 1.4, taker 3.5 bps + 2 ticks. Scripts and outputs: `bank/`.

## 1. Best directions first

| # | hypothesis | what the tape says | what decides it |
|---|---|---|---|
| A1 | **No ladder, no race: after a blow of 4 % within 1 s, one order at the blow's own extreme, sent 0.15–1 s later, stands 5 s, left by 12/104/42** | §2.3, inside the engine's gate: 624 trades +2.20 $ each, **+1 372 [711..2 146], +728 / +402 / +242, L +864 S +509** at 300 ms; the same at 150 ms (+1 405), 500 ms (+1 336), 1 s (+1 059) | the critic; the same in the Rust engine |
| A2 | The fast version: one order 0.5 % below the bid 50–250 ms after the blow | §2.1–2.2, inside the gate: +1 519 [933..2 217] at 50 ms, +1 173 at 100 ms, +1 293 at 250 ms; the fast fills are the bad ones | real delay; A1 looks sturdier for the same money |
| B | **Slower exit 12/104/42 instead of 6/52/21** | 4034 +2 278 → 4005 +4 088; ladder run 4301 +2 245 → 4350 +5 110 (+2 260 / +1 225 / +1 625; L +2 727 S +2 382), difference +2 865 [1 507..4 314] | already registered (PS-1463), the critic's reading |
| C | **An exit order triggered by the fill itself, resting half way back** | 4034: +10 252 / +7 062 / +5 383 / +4 362 / +3 735 $ at a delay of 1 / 3 / 5 / 8 / 12 ms, +2 478 at 100 ms (book +2 278); 4005: +4 230 / +3 902 at 8 / 12 ms (book +4 088), so with the slow exit the gain ends at about 10 ms | the real delay of a triggered order on Binance; the hole closes in 2–5 ms (§4) |
| D | **The end of a breakout** (the owner's idea) | §3: an old daily breakout the blow's way 5.1 $ a position against 1.9 $ without one | sizing test, the critic |
| E | Leaving by a resting order at the exit signal (0.05 % better than the ask, then market) | 4034 +611 [39..1 139], 4005 +638 [288..957] at 3 s | real queue; the book replay |
| F | Coins without a Binance spot market | 4350: 1 378 positions +4 657 $ (3.38 $ each) against 302 positions +453 $ (1.50 $ each) on coins with spot | known beforehand, confounded with the coin's kind |

## 2. Entry without a ladder (A1, A2)

A blow = the price stands X below the price one second earlier (above, for shorts). `delay` ms later ONE post-only 500 $ order goes `deeper` below the last sell print and stands 1 s; it fills only on a print beyond it. Stop 0.1 % beyond the extreme, live 10 s after the fill. One event per coin and side a minute.

### 2.1 All coins and days of the tick store (41 233 coin-days, 429 coins; the first scan saw only the coin-days where a ladder had filled and is not quoted)

| X, delay, deeper | trades | $ each | $ a phase | months | 
|---|---|---|---|---|
| 4 %, 50 ms, 0.5 % | 3 022 | 1.10 | +3 318 [1 415..5 171] | +2 594 +1 115 **−391** |
| 4 %, 100 ms, 0.5 % | | | +2 836 [1 146..4 576] | +2 322 +815 −301 |
| 4 %, 250 ms, 0.5 % | | | +2 372 | +2 330 +1 118 −1 076 |
| 5 %, 50 ms, 0.5 % | 1 875 | 1.46 | +2 734 [1 434..4 149] | +1 600 +625 +509 |

### 2.2 The coin choice decides: the engine's own gate (rank 1–25 of the hour AND inside 2 h after a known wick)

| 4 %, 50 ms, 0.5 % | trades | $ each | $ | months |
|---|---|---|---|---|
| **inside a window, rank 1–25 (the gate)** | 785 | 1.93 | **+1 519 [933..2 217]** | +767 +604 +148, L +930 S +589 |
| inside a window, rank worse | 86 | | −14 | |
| no known wick, rank 1–25 | 852 | −0.05 | −39 | Dec −317 |
| no known wick, rank worse or unknown | 1 299 | 1.43 | +1 853 [21..3 735] | +1 654 +318 −120: October |

Inside the gate (`react4.out`, `combo.out`, `rob.out`, `dep.out`):
- Blow 3 % (50 ms): +1 646 on 1 333 trades, thinner a trade (1.23 $); without the best 5 % of the trades it is −229.
- An order when the fall STALLS (no new low for 20–500 ms) is worse at the bid (+640 … +884) and at the market (−213 … +424); at the extreme +738 … +1 074.
- Deeper orders: 1 % +1 120 on 443 trades (2.53 $), 2 % +411, 3 % about zero.
- A resting target on the whole way back adds a little (+1 826 against +1 708 on the same sample), half way back takes from it (+1 450).
- Exits: 12/104/42 +1 519, 8/70/28 +1 329, 20/170/70 +1 225; the controls: hold 5 s +242, 10 s +1 072, 20 s +1 029, 60 s +669.
- Coins above 300 M$ a day: 131 trades, 5.31 $ each, all months positive; below 70 M$: 0.76 $ each.
- **Fills later than 300 ms after the order: 260 trades, 3.60 $ each, wr 68 %, +936 [384..1 573]; within 20 ms at a 100-ms delay: −2.31 $.** The same at both delays. A quick fill = the fall is still running. That gave A1.

### 2.3 The second prick (A1): wait, then rest at the extreme already seen

W ms after the blow ONE order goes to the extreme known 50 ms earlier; a print beyond it fills it; it stands 5 s. `react5.out`, `dep5.out`, all inside the gate.

| X | sent after | trades | $ each | $ a phase | months | L / S |
|---|---|---|---|---|---|---|
| 4 % | 150 ms | 629 | 2.23 | +1 405 [779..2 178] | +785 +343 +277 | +885 +520 |
| 4 % | 300 ms | 624 | 2.20 | +1 372 [711..2 146] | +728 +402 +242 | +864 +509 |
| 4 % | 500 ms | 593 | 2.25 | +1 336 [594..2 282] | +909 +251 +175 | +821 +515 |
| 4 % | 1 s | 527 | 2.01 | +1 059 [373..1 797] | +653 +215 +191 | +578 +481 |
| 4 % | 2 s | 472 | 1.84 | +868 [393..1 386] | +529 +190 +150 | +486 +381 |
| 5 % | 300 ms | 372 | 2.76 | +1 025 [445..1 599] | +568 +214 +243 | +711 +314 |
| 5 % | 1 s | 314 | 3.48 | +1 093 [439..1 932] | +675 +144 +273 | +615 +477 |

- 4 %, 300 ms: wr 59 %, mean win 10.9 $, mean loss −10.4 $; adverse excursion (МПУ) mean −2.3 %, worst 1 % −15 %, worst −21 %; the worst trade −79 $; days: drawdown 75 $, worst −73 $, sharpe of days 6.7.
- One 500 $ order at a time over all coins: 587 trades, +1 280 $ (+632 +391 +257), drawdown 173 $; with reinvesting 500 → 4 868 $, drawdown 32 %. At 1 s: +1 008 $, 500 → 2 941 $.
- Concentration: without the best 5 coins +283, without the best 5 days +578, without the best 5 % of the trades +290; 71 % of 56 coins positive. Extra cost of 0.1 / 0.2 % a trade: +1 060 / +748.
- It does not need a fast robot: 150 ms to 1 s cost a quarter of the money. Deeper than the extreme (0.25–1 %) is not better a trade; standing 20 s instead of 5 s takes Dec to about zero; at X 3 % the band includes 0.

## 3. Where the blow stands inside a breakout (D, the owner's idea)

Breakout of N hours = the first minute close beyond the extreme of the N hours before it. `with` = the blow goes the breakout's way (its last leg), `against` = the blow shakes the breakout out. `brk.out`.

| 4350, positions | n | $ each | $ | months |
|---|---|---|---|---|
| no daily breakout the blow's way in 8 h | 1 099 | 1.92 | +2 113 | +918 +136 +1 058 |
| daily breakout the blow's way, 1–60 min old | 153 | 5.8 | +892 | +367 +267 +259 |
| … 61–240 min old | 251 | 3.60 | +902 | +355 +417 +130 |
| … 241–480 min old | 178 | 6.76 | +1 202 | +619 +405 +178 |
| hourly breakout the blow's way, 1–15 min old (a FRESH one) | 290 | 0.28 | +82 | −126 −104 +312 |
| hourly breakout, 16 min and older | 1 323 | 3.62 | +4 788 | +2 270 +1 308 +1 211 |
| daily breakout AGAINST the blow, 1–15 min old | 75 | −0.40 | −30 | −213 +232 −49 |

- The idea holds in the ladder books: a blow at the END of a long breakout pays about 2.7 times more a position than one without a breakout; a fresh hourly breakout (≤ 15 min) pays nothing and carries 703 of the 988 $ lost in avalanches.
- It does NOT separate in the ladder-free entry (0.91 against 0.98 $ a trade): there the 4 % blow is the selection itself. A fresh breakout against the blow is bad in both (−0.6 … −1.4 $ a trade).
- As a filter it adds nothing in dollars (the cut group is about zero); it is a size or capital rule.

## 4. The hole: what the real book does (68 of our events, Tardis free full days, quotes in microseconds)

- The spread of our coins is 0.05 % (median) before the blow; at the fill 0.17 %, in one event of ten 0.6–0.8 %, and it is closed again after 3–5 ms. This is a market mechanic, not a fault of our data and not wash trading.
- No warning: the $ standing near the price do not thin out before the blow (4 561 $ at −1 s, 4 443 $ at −20 ms, within 25 levels).
- After an avalanche fill (6+ limits, 30 lots) the real bid stands 1.5 % ABOVE our price at 0 ms, 0.4 % at 3 ms and 2.7 % BELOW at 5 ms: the gain of (C) exists for about 3 ms only. For 1–2 limits the bid stays above our price for good.
- Public reports of the order round trip from Tokyo are 4–6 ms (a forum post, not measured by us), so a robot that first hears of its fill is too late; only an order that already waits at the exchange can do it.

## 5. Cost of size: the model's exit is too cheap for several lots

The model leaves at the last print − 2 ticks whatever the size. Walked through the depth really standing there:

| book | model $ a phase | cost of size (Binance bookDepth, 30 s) |
|---|---|---|
| 4034 | +2 278 | −1 241 |
| 4005 | +4 088 | −880 |
| 4301 | +2 245 | −962 |
| 4350 | +5 110 | −1 008 |
| 4351 (first rung 3.5 %) | +4 682 | −665 |
| 4352 (dense and deep) | +9 496 | −2 477 |

One lot costs about 0.02 %, two 0.04 %, 3–5 0.06 %, 6+ 0.09 % (Tardis levels, 133 exits: +0.01 / −0.04 / −0.08 / −0.24 % against the model). Part of it is already in the 2 ticks. The exact version, every exit walked through the vendor's full book, is being computed (`obq.py`, `ob_read.py`).

## 6. The vendor's book against the others

CryptoHFTData, Binance futures `orderbook`, AKE 1 Nov, 657 moments: the $ within 0.1 % of the bid equal Tardis exactly (ratio 1.00 at the 10th, 50th and 90th percentile), the best bid equal in 56 % of the moments and within 0.05 % in 87 % (the vendor writes a message every 25 ms, Tardis every quote); no crossed book, no broken chain. Binance's own public bookDepth (30 s) agrees in the median (0.97–1.04) and is too coarse for a blow. So: the vendor is good for depth and shape at 25 ms, Tardis or our own recording is needed for the first milliseconds.

The marks of the full book around all blows (365 948 moments, 2 347 coin-hours) are being computed.

## 7. Avalanches (6+ limits within 1 s: 60 a phase, −2 737 $ in 4034; 41, −980 $ in 4005)

| idea | result | status |
|---|---|---|
| leave right after it is seen (100 ms, 0.5 s, 1 s) | 4034 −2 737 → −2 205 / −1 711 / −1 670, bands include 0; under 12/104/42 worse than waiting | not better than the slow exit |
| leave at 35–50 % of the way back | −1 872 / −1 978 | same |
| ban the coin 1–99 days after one | no gain over a random cut (best +339 [−404..1 218]) | does not work |
| single marks, a logistic of all marks (AUC 0.51–0.65) | no gain with thresholds from the other months | does not work |
| leave when the other side's quotes went too | +261 [−339..1 132], October only | unclear |
| a one-sided blow (≥ 90 % of the $ on its side) left at +350 ms | 4034 −658 → −185, 4005 −546 → −87 | candidate, known only after the fill |
| ladders of the registered run (24 cells) | none removes the blow deeper than 12 %; it loses in every cell | the first rung at 3.5 % trims it |

## 8. Exit by the MACD

| idea | result | status |
|---|---|---|
| feed it a cleaner price (median of 3 bars, middle of the bar, size-weighted mean) | 6/52/21: +1 167 [433..2 009] / +855 / +743; 12/104/42: none | **only a longer hold**: the book's own exit 0.5–0.75 s later gives the same (+3 780 against +3 884), 6–10 s later +6 232 / +6 337 |
| resting target / resting exit at the signal | see E | candidate |
| the MACD on own-side prints or the middle of the two sides | +389 / +395 | small |

## 9. Marks known one second before (thresholds from the other two months)

About 40 marks of price, flow, liquidations, time and 30 of depth, open interest and premium, each on two books. Beyond noise: the coin's price (cheap coins lose; +732 [−16..1 768], but it is a mark of the coin, so its noise level is understated), liquidations on the blow's side in the last minute (+611 [−1..1 322] in 4034, +62 in 4005), few trades in 5 minutes (+351 / +432), the first three minutes of a quarter hour (−1 435 of the −2 737 $ of avalanches; the cut gives +306, December −262), little depth within 1 % (+424 [−96..1 193] / +202), small open interest (+307 / +378). None has a band clear of 0; most of the depth marks are the same thing, a small coin.

Spot (17 % of the blows are on coins with a Binance spot pair): the split by spot's own move over the same second does not separate; the coins without spot carry the result (row F).



## 10. Trials

avexit 108, bans and marks ≈ 165, hole ≈ 80, triggered exits 192, one side 21, resting exits 30, entries around the hole 46, marks ≈ 80, depth marks ≈ 60, ladder-free entry 288 + 480 (first scans) + 27 × 9 (all coins) + 16 gate splits + 144 (stalls, depths, targets) + 60 splits + 315 (second prick) cells, breakout splits ≈ 40 × 5 books, spot 21 × 4. The three months were read hundreds of times: a band from this page is not a test. The ladder run (24 cells) is the only registered part; 84 ladders had been run earlier under MACD exits (M-MACD).

## 11. Not checked

The queue in front of a resting order (a fill needs a print beyond the price); the delay of a triggered order; the effect of our own order on the thin book; the coin choice of the job lists; other months.


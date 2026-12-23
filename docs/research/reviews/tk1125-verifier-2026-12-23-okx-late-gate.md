# TK-1125 verifier: the gate of OKX's old price on 27 October days (H-515, PS-1525 + PS-1527), 23.12.2026

Object: `t3/tk1125-okx-late` @ 0b6895884672bc4394be91c50b61b8fd8af696b4 (17 files). Notes: `kb/task/TK-1125/okx-late.md`, `okx-late-gate.md`.
**Ruling: GOES ON, by the letter of point 4. The word is «not stopped», not «passed»: at + 1 s the sum is OKX's, the vote by coin-days is even and tells nothing.**
**Verdict: LAND.** The gate's numbers are right. Three texts (section 5) and one fault of the reader to mend before step 2 (section 4); it touches 2 of the 837 fills and no vote.
Scope vs owner words: «да ищем взлом везде где можно, но не там где не можем доказать» - an even vote is no proof and must not be quoted as one; the word is still asked of November - December only. «ну оставляй окекс тогда» - it stays.
Speed first: no engine, no build, 2 threads. Raw prints of all 837 fills 89 s, books of 34 arrivals 21 s, the rest seconds.
CI of the head SHA: GC success, Quality success. No net %, no $ and no R of a result was read, computed or printed.

## 1. The counts
- From `size.tsv`: 3 405 orders, **837 fills**, 91 contracts, 193 coin-days; size = the smaller of B and C on every row; **median 428 $**, quartiles 0 and 3 173, 514 at 100 $ and more, 404 at 500 $. Without IRYSUSDT 23 October 412 $; the book before alone 1 345 $. Waits 218 / 466 / 153. Floor 753, fills x 48 / 31 = 1 394. All equal.
- From the vendor's raw books, own reader, 34 arrivals of 24 coin-hours drawn by lot: the size equal on 34 of 34.
- From the raw prints of both exchanges, own reader, all 837 fills: the fill, its wait and the limit equal on 837; gap and shares equal on 835, the other two are section 4.
- The 428 $ is firm against the floor of 100 $: coin-days drawn again give 250 .. 547, none under 100. It is not what most coins hold: the median of the coin-days' own medians is 236 $, 82 of 193 are under 100 $.

## 2. Which price does point 4 ask for
**Its words name none** («Binance's share is the larger one by the sum or by coin-days»). What fixes it is what the words point to:
- The page's own paragraph on the danger gives 80 / -4 and «20 of 29». The critic counted these by last prints, and the 9 : 7 in his ruling, beside the text of PS-1527, too. He used middle prices once, as a control («it is not made by the spread»).
- The code's word reads last prints since commit 87714b572, 19:57; the pass ran at 22:16. The price was chosen before the numbers.

So last prints is the page's price and the executor read it rightly. The middle prices (94 : 99) may not stop the page, and could not have been called in to save it.

## 3. Is it right when a tie decides
| 27 days, own count at full precision | OKX % | Binance % | coin-days OKX : Binance |
|---|---|---|---|
| last prints, + 1 s | 56.4 | -6.7 | **97 : 96** |
| middle prices, + 1 s | 52.9 | -1.5 | 94 : 99 |
| last prints, + 5 s | 50.7 | 17.6 | 73 : 120 |
| without IRYSUSDT 23.10, last prints, + 1 s | 42.5 | 15.4 | 96 : 96 |

- **The 97th vote is no vote.** NEARUSDT 24 October, one fill: OKX -0.02325 %, Binance -0.02328 %; both went one tick, OKX away from us, Binance too. Honestly it is 96 : 96 and one even.
- **The letter does not hang on it.** Point 4 stops when Binance's share is the *larger* one; even is not larger. With 96 : 96, as without the largest coin-day, the page goes on as well. One coin-day the other way and it would have stopped.
- **The vote has no power here.** Coin-days drawn again: OKX less Binance -25 .. +27 votes, Binance ahead in 47 % of the draws (by the middle -31 .. +23, 64 %). 125 of the 193 votes are one fill; the choice of the price turns 9 of them.
- **The sum does tell.** OKX closes more than Binance gives back: at or under zero in 0.5 % of the draws, 1.4 % without IRYSUSDT 23.10.
- **After 5 s most coin-days are Binance's** (73 : 120, all draws). It is «written beside» by the page and stops nothing; it says a trade that does not close within the first second mostly meets Binance coming back.

Why not «Binance came back»: neither count says so at + 1 s. Why not a new, harder gate now: it would be written after the numbers. Step 2 has its own two stops (the mean under zero; under zero without the largest coin-day), reads only October, and waits for the owner's word on the account (PS-1527 point 7).

Rows for later, cut by me after the numbers, no word: fills within 100 ms of the arrival 75 : 89 (684 fills, 51 % against -6 %), later ones 37 : 16 (153); 1 - 15 October 50 : 63 and 25 % against 26 %, 16 - 31 October 46 : 33 and 77 % against -28 %.

## 4. To mend before step 2: OKX prices with more than 8 decimals
The trade reader keeps a price x 1e8. On OKX four of the contracts have finer steps: BONK and SHIB 1e-9, PEPE 1e-10, SATS 1e-12. A price like 0.000004045 is rounded to a step of 0.25 %, half of the 0.5 % gap the rule asks for. `TradeRow` marks it (`px_inexact`); `assemble` in `lagtake/data.rs` does not look.
- In the gate: 1000BONKUSDT, 2 orders, 2 fills. Gaps by the true prices 0.243 and -0.003 % against 0.267 and 0.181 in the table; both votes stay OKX's, the median does not move.
- Not counted: triggers of 1000PEPEUSDT, 1000SHIBUSDT and 1000SATSUSDT lost or made by the rounding. The cell has no order in them.
- In step 2 the entry and the exit prices would carry the same error. Either read the price in full, or leave out the contracts with such prints and count them.

## 5. Texts
1. `okx-late.md`, heading of the gate: «passed, deposit 428 $, «who went to whom» by one coin-day» -> «not stopped, deposit 428 $; at + 1 s the sum is OKX's, the coin-days are even».
2. The same, the + 1 s line, «**By coin-days: OKX more 97, Binance more 96.**» add: «The 97th is one fill of NEARUSDT, one tick on each exchange: in truth 96 : 96 and one even. Coin-days drawn again give -25 .. +27, so the vote tells nothing; the page stops only when Binance's share is the larger one.»
3. The same, «The page names no price; the last print is read here, as in the critic's count.» -> «Point 4 names no price. The page's own 80 / -4 and 20 of 29 and the critic's 9 : 7 are by last prints, the middle was his control; the code read last prints before the pass (19:57 against 22:16).»

For step 3, no change asked: the 1 394 trades against the floor of 753 are not independent. One coin-day is 350 of October's 900; without it 852, and October's 210 coin-days x 48 / 31 are 325.

## Not checked
The orders that did not fill and the blocks between them (the walk was read, not rebuilt); 12 209 moments put aside as another asset; the sd of the net % (it stays hidden, taken from the table); RPI orders; OKX's band of October.

LAND t3/tk1125-okx-late 0b6895884672bc4394be91c50b61b8fd8af696b4

# TK-1125 verifier: H-509 first step, Bybit's quotes at the late blows, 23.12.2026

Object: `t3/tk1125-bybit-quotes` @ 480679d5777958d8bb8102ee086ffda8a734a44e (10 files, +1 781 over 45bcb6f9a). Rules: `bybit-quotes-draft.md` with Amendment 1.
**Verdict: RETURN, for the text only.** Every count is right. The note does not say that L5 is known only after the fact, and its 4.30 M$ include the first 5 ms, where two thirds of that money is.
Scope vs owner words: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «и 4мс даже длинная задержка для колокации» - one count on the other exchange at 5 ms; no money, no engine; nothing beyond the page.
Speed first: 866 trade files (1.74 GB) in 144 s on 1.5 cores with the gate check beside it (14 s); the recount of all 441 blows in about 30 s. All 441 were done, not 40.
CI of the head SHA: GC success, Quality success.

## 1. The row of prints, recounted
Own script, own files: the raw trades of both exchanges from the vendor (the branch reads Binance from the tick store), own halves, own standing difference.

| | the note | mine |
|---|---|---|
| L5 of the blows after the move | 441 of 1 070 | 441 of 1 070 |
| Binance's half / Bybit's half, ms | - | equal on 441 / 441 |
| prints on the blow's side | 58 125 | 58 125 |
| of them 1 % and more behind | 33 945 | 34 044 |
| $ behind | 4.304 M | 4.317 M |
| blows with any / with 500 $ and more | 377 / 288 | 377 / 288 |
| median $ of the 377 | 2 966 | 2 966 |

- 440 blows are equal to the print and the $. One differs: event 1628 EVAAUSDT, 226 prints and 18 758 $ in the branch, 325 and 31 721 $ in mine (0.3 % of the $). Binance has 200 and more prints in one ms there; the cause was not traced.
- Side: buys on a rise, sells on a fall. Right. Unit ratio: read from the prices themselves, 6 blows have one other than 1. Right.
- Standing difference: mine is within 0.01 % on 432 blows, at most 0.09 % off; with mine the row does not move (377, 288, 4.317 M$).
- «Binance's last print» = the last one at or before the print's ms, by exchange time. It takes the same ms in; strictly before the ms gives 379 blows, 292, 4.330 M$. No look ahead that matters.
- $ of a print = Bybit's price x quantity. No print is in two blows (34 044 distinct).
- **What a print is:** one fill of one resting order. A taker who sweeps ten orders is ten prints; the $ are counted once. The prints behind fall in 2 074 separate ms (median 10.5 prints in a ms), so 33 945 is not a number of takers.

## 2. The same money by the time it was still there (new; all 441 blows)

| printed 1 % and more behind, from Binance's half | $ | share | blows with any | blows with 500 $ and more | without EVAAUSDT | ten largest blows |
|---|---|---|---|---|---|---|
| + 0 ms (the note's row) | 4.317 M | 100 % | 377 | 288 | 265 | 26 % |
| + 4 ms | 1.727 M | 40 % | 300 | 164 | 144 | 40 % |
| **+ 5 ms** | **1.392 M** | **32 %** | **248** | **135** | 117 | 46 % |
| + 8 ms | 0.965 M | 22 % | 181 | 93 | 79 | 58 % |

Behind the price a robot already had (Binance's last 4 / 5 / 8 ms before the print): 1.504 / 1.145 / 0.855 M$, blows with 500 $ and more 141 / 119 / 77.

| at + 5 ms | blows | $ | 500 $ and more |
|---|---|---|---|
| Bybit's half 5 - 19 ms after | 249 | 0.708 M | 71 |
| 20 - 43 ms | 38 | 0.207 M | 10 |
| 44 ms and more | 154 | 0.477 M | 54 |
| November from the 12th | 124 | 0.764 M | 42 |
| December 1 - 18 | 317 | 0.628 M | 93 |

These $ are the turnover of others, up to Bybit's half only; a second taker would share them, not add to them.
This table is a Python check (scripts: srv `/data/tk1125/vq-quotes/`). By В-339 / В-367 the next step may rest on it only after `between` in `quotes.rs` prints it from + 4 / + 5 / + 8.

## 3. «No word» by the page's gate
Right, on both conditions. Amendment 1: a book renewed every 20 ms or slower cannot tell 5 ms; the note's median is 20 ms. My sample, 16 L5 blows: 647 gaps, median 20, 90 % 25 ms, under 5 ms 0.8 %; the age at A5 equals the stored one on all 16.
The control must show `left` >= 1 % less often than L5: C5 65 of 100, L5 280 of 441 (63.5 %). It does not, so no word either way. Broken books 0 of 11 640 reads.
The note's tables by month, by coin and of the first page's late blows, and the check at `ref`, are equal to my count from `blows.tsv` and `prints.tsv`; the four small tables in the branch are the files on srv.

## 4. Hindsight
Not said in the note. «Between Binance's half and Bybit's half» has two choices made afterwards: the blow (5 % was made on Binance) and Bybit being late. Between the halves Bybit has by definition not made half of the blow, so prints behind are to be expected there. At Binance's half nobody knows whether the blow is one of the 441 or of the other 629.

## 5. Money
None of ours was read or claimed: no R, no fee, no fill of ours in the code or the note. The $ are quotes and prints of others.

## Exact texts for `kb/task/TK-1125/bybit-quotes.md`
1. In the row of prints, replace «33 945 prints (of 58 125), **4.30 M$**, median 2 966 $ a blow» by:
   «33 945 prints (of 58 125; a print is one resting order filled, not one taker), **4.30 M$** of others' turnover, median 2 966 $ a blow».
2. Directly after that paragraph add:
   «**L5 is chosen with hindsight.** That Bybit's half comes 5 ms and more after Binance's is known only when it has come, and that the move becomes a blow only later still; at Binance's half nobody can tell these 441 from the other 629 blows after the move, nor from the moves that stop. Between the two halves Bybit is behind by the choice of the set, so this row says how much was traded at the old price, not that a robot could have known to take it.»
3. After it add:
   «The row counts from Binance's half on. By the verifier's check 32 % of it (1.39 M$, 135 of 441 blows with 500 $ and more) was printed 5 ms and more after the half, 22 % (0.96 M$, 93 blows) 8 ms and more after.»
4. Replace «C5 (Bybit followed within 5 ms)» by «C5 (Bybit's half less than 5 ms after Binance's, or before it: 17 of the 100)».

## Not checked
The $ of the book at A5 and B5 by a replay of my own (only ages and gaps); the first page's 389 late blows from raw files (only from the stored tables); whether a taker was a liquidation; what is printed behind after Bybit's half.

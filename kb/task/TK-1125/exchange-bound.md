# TK-1125 / H-503 (PS-1532): a blow and the exchange's own bound of a market order

Owner: «а ты разобрался что это за магические 5% и почему именно 5?» · «ну про механику рынка вопрос». The page (the steps and the gate, written before the count): `exchange-bound-draft.md` on `t3/tk1125-records-5`. A count and a look, no engine turn, seen days (1 Oct – 18 Dec 2026, LYNUSDT out). No verdict here.

**The mechanics.** Binance does not fill a market order further than `marketTakeBound` from the mark price. Of the 775 blows counted, the coins' bounds are: 10 % — 13 blows, 15 % — 617, 20 % — 90, 25 % — 43, 30 % — 7, 40 % — 5. None of them is on a 5 % coin (the 5 % question of the old list: no crowd there, ratio 1.02, `new-highs.md`).

**Inputs.** The 20 417 blows of the bunching list: 775 of 8 % and more counted, 19 638 under the size, 4 without a mark minute. Mark price = close of the public one-minute candle before the blow (429 of 432 coin-days fetched; 3 files absent, 404). Bounds = one snapshot of 22 December (a bound changed since October is not seen). Tables: `exchange-bound/bound-*.tsv`. Code: `alpha new-highs bound` at `967d96356`, binary md5 `b67362c1df3f1b383ae7b7873ed2a5d9`; candles by `tools/p42/tk1125/mark_fetch.py`.

## Step 1: the count

`d` = distance of the blow's extreme from the bound's price, % of it, plus = beyond. Test: |d| < 0.25 against 0.5 ≤ |d| < 2; ratio per equal width; p by 3-day blocks.

| reference price | near / beside | ratio | p | placebo swap | placebo 12.5 % |
|---|---|---|---|---|---|
| mark, minute before (the test) | 43 / 64 | 4.03 | 0.0001 | 1.14 | 0.82 |
| price 60 s before (the old measure) | 41 / 72 | 3.42 | 0.0001 | 1.38 | 0.73 |
| mark, lowest of the blow's minute | 32 / 52 | 3.69 | 0.0001 | 0.99 | 0.58 |
| mark, highest of the blow's minute | 20 / 37 | 3.24 | 0.0003 | 1.16 | 0.82 |

The gate of the page (ratio ≥ 2, p < 0.01, both placebos under 1.3) is met: step 2 was run.

**The thesis** («measured from the mark price the crowd is sharper than from the price 60 s before») depends on the window:
- the window of this test: 4.03 from the mark against 3.42 from the price;
- the old list's narrow window (±0.1 % against 0.1–0.5 %): 2.0 (20 / 40) against 2.11 (20 / 38).

So the growth is seen on one window of two: weak support. The crowd itself is seen from both.

**Open the sum.**
- Before the bound [−0.25, 0): 30 blows; after [0, +0.25): 13.
- The two sides of the control differ: left only (−2 … −0.5) ratio ≈ 2.6, right only ≈ 9. The count falls towards the bound and past it, so the two-sided ratio mixes a step with a slope.
- Long 2.80 (14 / 30), short 5.12 (29 / 34). 15 % coins 3.93 (38 / 58 of 617), 10 % coins 9.0 (3 / 2 of 13).
- The 43 near blows are on 36 coins (at most 5 a coin) and 30 days (at most 6 a day).

**Beyond the bound** (`bound-beyond.tsv`): 56 of 775 blows (7.2 %) have their extreme past it.
- The first print beyond comes after a median 7 ms (p90 4 044 ms).
- $ traded beyond: median 67 187 (p90 370 523), 17 % of the blow's $ (p90 66 %). Median print 100 $ beyond, 87 $ inside; median share of the blow's way among the aggressors' $ 0.82.
- The mark price moved the blow's way in all 56; in 55 its extreme inside the blow's own minute covers the excess. 41 of the 56 first prints beyond come within 1 s of the blow, and the minute's extreme may be later than they are: whether the mark had moved before them is not shown (H-534 counts it by the second). On these coins the limit-price fields of the snapshot equal the bound, so a limit order past it would be refused too.

## Step 2: a look (no word)

**(a) The live rule's own lots** (`lots.tsv` of the site's 1x fixed counting), by their blow's `d`. R = net over the stop's distance with fees.

| part | lots a grid | R a lot [95 %] | won | stopped |
|---|---|---|---|---|
| blow within 0.5 % of the bound | 4.0 | −0.50 [−1.90, +0.88] | 0.50 | 0.50 |
| the rest | 402.25 | +0.52 [+0.38, +0.69] | 0.57 | 0.45 |
| — of it, a listed blow farther off | 45.0 | +0.06 [−0.38, +0.55] | 0.58 | 0.44 |
| — of it, no listed blow (under 8 %) | 357.25 | +0.58 [+0.43, +0.78] | 0.57 | 0.46 |

Four lots a grid, all short: too few to say how a lot at the bound does.

**(b) A limit resting 0.1 % before the bound**, over all 775 blows. «Back» / «on» = the furthest the price came back / went on after the first print at the level, median, % of the level.

| centre | touched | within 1 s: back / on | back > on | within 10 s: back / on | back > on |
|---|---|---|---|---|---|
| the coin's own bound | 99 | 5.90 / 0.39 | 0.73 | 6.86 / 1.48 | 0.68 |
| placebo, 12.5 % on all | 227 | 6.07 / 2.31 | 0.65 | 7.63 / 2.98 | 0.63 |

- Every touch went strictly through the level.
- The placebo's level lies before the bound for most coins, and the price goes on to the bound: on the 95 blows that touch both, its 2.96 % less the way between the levels is 0.31, against 0.40. So this is the crowd of step 1 seen again, not a second fact.
- The level is met 6 ms after the blow is seen at the median, in 42 of 99 under 4 ms: only a limit that rests beforehand meets them. Set each minute on the same coin-days it is touched 346 times, not 99 (back 1.98 / on 0.95 in 1 s): the list holds only blows whose final size is 8 % and more. Mean against the level at 1 / 10 / 60 s for the 99: +2.16 / +0.66 [-0.92 .. +2.13] / +2.04 % (verifier, 24.12).
- Still on the price's side after 1 s: 0.63 own, 0.50 placebo; after 10 s: 0.63, 0.59.
- Long 40 touches, short 59 (`bound-limit.tsv`); 10 % coins: 8 touches, nothing to read.

**What this does not say.** No fill queue, no fees, no exit rule, no money: «back» is the best point of a window, not a price one would get. The placebo's level is touched by another set of blows. The thesis was made on 31 of these blows, so anything here is a candidate for days not seen.

**Next, if taken up:** a limit that rests beforehand, every touch counted, the place 1 - 2 % before the bound beside 0.1 %, the exit just past the bound, on days not seen (H-534, PS-1542 with two amendments).

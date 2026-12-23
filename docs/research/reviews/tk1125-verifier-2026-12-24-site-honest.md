# TK-1125 verifier: honest exits on the site, the page's head, the exchange's own bound (PS-1532), 24.12.2026

Object: `t3/tk1125-site-honest` @ 981968a41d7422d4c52c712cb8de7cb2d469c6d3 (39 files; what is new since `t3/tk1125-leverage-2` @ 49e8968e0).
**Verdict: LAND.** Every number I recounted is right. Five texts (section 6). The expensive one: **«back 5.90 / on 0.39 %» is right as a count, but it is not yet a trade** - 42 of the 99 touches come before any order sent at the blow could arrive, and the difference from the placebo is only the distance between the two levels.
Scope vs owner words: «вот этот мусор в порядок приведи …» · «мне нужно 2 варианта / компаундинг без плеч и с плечом» · «зачемвкладки. просто настройки такие сделай» - done: one row of switches, a drop-down for the book. «а ты разобрался что это за магические 5% и почему именно 5?» - the note answers: no blow of the 775 is on a coin with a 5 % bound; the crowd is at the coin's own bound, mostly 15 %.
Speed first: no engine run; own readers on srv, 3 - 4 threads, each part under a minute (the exits 49 s, the blows 56 s); the flag-off pair run again detached.
CI of the head SHA: GC success, Quality success.

## 1. The mended exits
What the price is: the stored book's last state at or before the exit's moment, walked by the order's size, **and never better than the last print of our own side** by that ms (without a fresh one, than the last print). So it is not the print itself, it is the worse of the two.
- Own check of all 6 443 walked lots (four books, four grids) against the raw prints: **better than the print it may use: 0**; at it 28, worse 6 415. No look-ahead: a print of the exit's own ms can only make the price worse.
- Against the first own-side print *after* the moment, which the code does not read, our price is worse by 18.8 bps on the mean at 1x (median 3.6), 20.4 at 2x, 22.1 and 30.4 reinvested; it is better in 17 / 12 / 11 / 5 % of the lots. It leans against us.
- One place does read later: the two exits past the 10 % band (FIGHTUSDT and POWERUSDT, on each grid) take the first book after the moment, again not better than the print. They are the ones of my leverage-2 record.
- The same code and flags for the four books. 4.5 lots a grid have no book and take the charge of all lots: ENAUSDT, AGTUSDT, QUSDT, CTUSDT, 91 - 153 bps against the model. The 30-lot rule now reaches CTUSDT at 2x too (111 - 121 bps).
- **Page = tables.** Grid 0 from the live index: 1 496.33 / 2 381.52 / 2 963.86 / 6 819.18 $ on 409 / 409 / 410 / 412 lots; each lot's $, size and exit price equal to the reader's. The live `index.html` and the branch's file: md5 269ccf78… both.

## 2. The Equiv line
The branch adds one line with its explanation under it, not two.
- `da6ac8363` is in the branch, `src/` is the same at 967d96356, da6ac8363 and the head; after da6ac8363 only the card.
- The digest b64325af… comes back from the three stored files by the branch's own `guard.py` code. Binaries f7a4172e… and b67362c1… are on srv with these md5.
- Run again by me with the new binary, no new flag, on my own copy of the store: `walk.tsv` of 1x and 2x and `lots.tsv` of 1x byte for byte the stored ones (about 8 minutes, the books asked from the vendor).

## 3. PS-1532, step 1: right
Own reader of the list, the mark candles and the bounds: 775 blows, `d` equal on 775 of 775.

| | near / beside | ratio | 95 % |
|---|---|---|---|
| mark, minute before | **43 / 64** | **4.03** | 2.8 .. 6.0 |
| price 60 s before | 41 / 72 | 3.42 | 2.3 .. 4.9 |
| swap / 12.5 % on all | 41 / 216, 23 / 169 | 1.14 / 0.82 | |

- The minute is the one before the blow's; its candle closed before the blow. The bound of a rise is above the mark, of a fall below it; both right.
- The placebos are stronger than the page asks. On the 15 % coins a false bound at 11, 12, 13, 14, 16 and 17 % gives 0.93, 0.96, 0.65, 0.72, 0.40, 0.29. A slope makes ratios under 1, so the 4.03 is no slope.
- Mark against price: the two intervals lie over each other. «Weak support» is the right word.

## 4. Step 2 (b): the count is right, the reading is not
Own reader: **99 touches, back 5.90 / on 0.39 % in 1 s, 6.86 / 1.48 in 10 s**; placebo 227, 6.07 / 2.31. All equal.
- «Touched» reads nothing later than the print, and every touch goes through the level. The level of a rise is 0.1 % *below* the bound, of a fall above it: right.
- Spread: 69 coins, 45 days, 87 coin-days; at most 10 on a coin (AGTUSDT), 11 on a day (13 October); October 50, November 21, December 28. One touch a coin-day: 5.95 / 0.32. Without the five largest coins: 5.79 / 0.30. It does not hang on one coin or day.

**What is wrong with it as a trade:**
1. **An order sent at the blow is late.** The level is met 6 ms after the blow is seen (2.5 % in 1 s) at the median, in 42 of 99 in under 4 ms. Those are the good ones: back 10.73. What an order arriving at 4 ms could meet: 57 touches, back 3.64 / on 0.38; at 8 ms 47, 2.86 / 0.39; at 60 ms 26, 1.21 / 0.90.
2. **A limit that rests beforehand meets more than 99.** The list holds only blows whose *final* size is 8 % and more, which nobody knows at the touch. On the same coin-days a limit set each minute from the minute before is touched **346** times: back 1.98 / on 0.95 in 1 s, 4.16 / 2.40 in 10 s. 238 of them are inside no blow of the list. Coin-days without an 8 % blow were not counted, there are no candles for them.
3. **«0.39 against 2.31» is the distance between the levels.** 95 of the 99 blows touch both. There the placebo's «on» is 2.96, and less the way from its level to the bound's 0.31, against the bound's own 0.40.
4. **Medians hide the tail.** Mean result against the level at 1 / 10 / 60 s: +2.16 [+1.50 .. +2.98], +0.66 [-0.92 .. +2.13], +2.04 [-0.81 .. +4.24] %. Shorts at 10 s -0.39 [-2.65 .. +1.57]; in one of ten the price goes on 12.7 % and more.

**What works in it.** On the 15 % coins, the same 617 blows, by the place of the limit:

| level, % from the mark | 13 | 14 | 14.5 | at the bound | 15.5 | 16 |
|---|---|---|---|---|---|---|
| touches | 160 | 125 | 112 | 83 | 41 | 31 |
| mean at 10 s, % | +1.68 | +1.56 | +1.79 | +0.89 | -1.95 | -2.08 |
| band | +0.26 .. +2.91 | +0.53 .. +2.63 | +0.64 .. +2.98 | -0.41 .. +2.22 | -4.42 .. +0.52 | -4.95 .. +0.08 |

The bound splits: before it the price comes back, past it, on 31 - 41 touches, it goes on. So a money test would better ask **a limit 1 - 2 % before the bound with the exit just past it**, resting, on every touch, than a limit 0.1 % before it. All 346 resting touches together: +0.80 [+0.27 .. +1.42] at 10 s, before fees and queue. These cuts are mine, made after the numbers, on seen days and on days chosen by their large blow.

**Step 2 (a)** counted again: 4.0 lots a grid, -0.50 R; far 45.0, +0.06; no listed blow 357.25, +0.58. Equal. The four at the bound are four shorts (AIA, CT, KOMA, NMR), one a grid each: four trades, not sixteen.

**Beyond the bound.** 56 blows, equal. The conclusion about the mark is too strong. 41 of the 56 first prints beyond come within 1 s of the blow, 38 within 100 ms, and the minute's extreme may lie after them. And on all 178 coins the limit-price fields of the snapshot (1.15 / 0.85) equal the bound, so by them a limit order past it would be refused too: the page's «reached only by limit orders» does not hold for these coins.

## 5. The page
From the executor's shots at 1366 and the page's code; I opened no browser.
- One row of controls, the totals once, everything inside 1366 px, the book a drop-down.
- The volume filter: from 100 m $ a day 313 of 410 lots, +1 704 $, 54.3 % won by my count, as on the shot. The two lots without a volume fall out.
- With the filter on, the total stands twice («+1 704 $ · 313 из 410» and «Итог +1 704 $»). Small.
- **A wrong head on the equity sheet:** the column «От 500 $» holds the month's % of the deposit at the month's *start* when the size is reinvested. November: +1 018 $ is shown as +65.5 % under «От 500 $»; from 500 $ it is 203.6 %. The number is the right one, the head is not. In the fixed books both agree.
- Sharpe 9.80 on the page against 9.98 in the note's table: days by UTC against days by UTC+4. Not an error.

## 6. Texts
1. `exchange-bound.md`, step 2 (b), «The difference from the placebo is in how far the price goes on (0.39 % against 2.31 % in 1 s), not in how far it comes back.» -> «The placebo's level lies before the bound for most coins, and the price goes on to the bound: on the 95 blows that touch both, its 2.96 % less the way between the levels is 0.31, against 0.40. So this is the crowd of step 1 seen again, not a second fact.»
2. The same, add: «The level is met 6 ms after the blow is seen at the median, in 42 of 99 under 4 ms: only a limit that rests beforehand meets them. Set each minute on the same coin-days it is touched 346 times, not 99 (back 1.98 / on 0.95 in 1 s): the list holds only blows whose final size is 8 % and more. Mean against the level at 1 / 10 / 60 s for the 99: +2.16 / +0.66 [-0.92 .. +2.13] / +2.04 %.»
3. The same, «Next, if taken up: the same limit …» -> «Next, if taken up: a limit that rests beforehand, every touch counted, the place 1 - 2 % before the bound beside 0.1 %, the exit just past the bound, on days not seen.»
4. The same, «So these are not market orders through the bound measured from a standing mark.» -> «41 of the 56 first prints beyond come within 1 s of the blow, and the minute's extreme may be later than they are: whether the mark had moved before them is not shown.»
5. The page, equity sheet: «От 500 $» -> «К депозиту», with the hint «% от депозита на начало периода».

## Not checked
The queue and the fees of such a limit; the bound's changes since October; how Binance treats a resting limit near the bound; clicks on the live page; the reinvested books with the flag off.

LAND t3/tk1125-site-honest 981968a41d7422d4c52c712cb8de7cb2d469c6d3

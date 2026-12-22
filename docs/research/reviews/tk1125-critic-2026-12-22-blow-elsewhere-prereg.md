# TK-1125 critic: protocol of the blow entry outside the list (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/blow-elsewhere-prereg.md` @ 49434928e, code of `t3/tk1125-blow-elsewhere`, counts `gate2/`. My scripts: `/data/tk1125/critic-else/`. **No money of a trade outside the list was read:** the columns net_usd, net_bps, p_out, mfe, mae and also `how` were never loaded for them; everything in $ below is from seen trades of the list.

**Verdict: FIX, 10 edits; after them it can be registered without a new reading.** O is the right object and holds no look ahead that helps it. The counts of § 4 are wrong (620 and 440 trades; it is 513, corrected by the coordinator meanwhile), the answer «слабее» rests on a noisy point, and on thin coins the protocol prices the exit but not the entry.

Scope vs owner words: «искать взлом рынка в другом месте» is met; «от 70 лямов дейли вольюм» is only a line in a table, though it is 168 of the 513 trades: it becomes the first cut with a band.
Speed first: open columns of stored tables, 4 s of `book quotes` on 2 threads for seen trades, 0 downloaded, engine lock not touched.
Drop basis: 4 conditions, 2 checked as detectors, 2 only label (checked: the 5 % mark, one deposit; label: LYNUSDT out, contracts listed after 13 November missing).
False positive: with no effect at all the band stands above 0 in 2 – 4 % of my draws; thin coins are 199 of 513 trades and their entry has no queue in the model.
False negative: half the inside effect is seen in 49 – 59 % of cases, so «не видно» is the likely answer to a real but weaker edge.

## 1. Is O the right object?
Yes. Looked at one by one:
- **Windows chosen by a blow of 2.5 %:** harmless. A move of 4 % in 1 s is itself such a blow, so no order depends on what came later. 4 of 37 414 blows lie outside a window (block ends).
- **MACD warm-up:** covered by the gate, 397 exits of 397 equal.
- **Price step from the whole day:** looks ahead in form only; the exchange publishes the step.
- **The coin list:** all 539 crypto contracts of the table of 19 November, 16 of them being settled, so delisted coins are in. **Contracts first listed after 13 November are missing** for five weeks. That is a hole, not a bias toward plus; it must be named.
- **Volume of the day before:** clean, 2 fills without a file.
- **Not checked:** whether the old windows themselves could be known at that second. O is their complement, so O is causal only if they are.

## 2. The counts and the power
| one grid, 5 % and more | raw | one deposit | without 4 Dec |
|---|---|---|---|
| O | 623 | **513** | 467 |
| N / H | 219 / 404 | 178 / 357 | 156 / 319 |
| I (seen) | 229 | 225 | 221 |

- **754, 620 and «0.71 (226 of 316)» are not in the files.** The coordinator's correction, sent while I was counting, says the same: 623 raw, 512 on one deposit (my 513: fills of one millisecond), about 510 at the bounce print. Both counts are of the gate with one price step a coin and **block**; the gate with a step a coin and **day** is being written over `gate2/` now, so the final numbers come from there. The bounce print takes almost nothing: a deeper print in the 50 ms of flight starts the order anew, so only the moving reference can lift the mark. 608 of the 623 have the whole move over 5 % too (502 after the deposit).
- Months 169 / 137 / 207, sides 253 / 260, 27 of 27 blocks, 444 market events. 4 December: 123 raw, 46 taken.
- **Spread between trades:** 7.85 $ a blow. The 8.8 $ was mine and came from the error of the sum. Sizes outside are a little smaller (5 – 6 %: 43 % against 34 %); at the inside means that is 1.78 $ a trade, not less.
- **Correlation:** seen trades within 10 minutes 0.03, same day 0.00. For the event of 4 December I let it run up to 0.5: error 0.33 – 0.40 $ a trade, **2.8 SE 0.94 – 1.12 $**; the full inside effect is seen in 94 – 99 %, half in 49 – 59 %.
- **Same days, other moments:** 44 of the 513 lie within a minute of a listed blow, 144 within an hour; daily counts go together at 0.05. The events are new, the season is not.

| cut, one deposit | trades | 2.8 SE, $ a trade | full effect seen in |
|---|---|---|---|
| 70 M$ a day and more | 168 | 1.75 | 73 % |
| 5 M$ and more | 334 | 1.24 | 95 % |
| under 5 M$ | 199 | 1.60 | 80 % |
| N / H | 178 / 357 | 1.70 / 1.20 | 75 / 96 % |

## 3. One deposit
- «First fill» assumes that every order stands and the others are cancelled in time. In 3 of 513 cases another coin fills within 50 ms, in 8 within 200 ms: the cancel is no problem.
- **The margin is.** Two or more orders stand together at 400 of 2 971 sendings, ten or more at 41, the most is 40; a lot is about 300 $. 40 of them are 12 000 $ on a deposit of 500.
- If the first **order** takes the deposit until it is gone or closed, about 480 trades stay. 7 % fewer, and it needs no assumption. That is the fair account.

## 4. MAIN 2
**It holds on X3's own stops** (seen, 202 a grid, book 150 ms after the stored exit against the exit):

| | +50 ms | **+150** | +250 | +400 | +900 |
|---|---|---|---|---|---|
| $ a grid | +50 [15..90] | **+82 [44..123]** | +53 [−5..115] | +58 [−20..138] | −35 [−151..64] |

- 0.42 $ a stop. 250 ms after the touch stays the moment: on 5 % and more it is +53 and rises to +77 at +400, under 5 % it falls after +150.
- One number for both sides is right: long +26 [−2..65], short +56 [24..89], same sign.
- 39 % of the stops sell lower, by 1.08 $ on average, the worst by 5.0.
- Outside about 550 stops a grid (51 % of 1 078): 2.8 SE about 0.18 $ a stop. Even half the effect is seen in nine cases of ten. **This is the stronger question of the two.**
- On a thin coin both moments may read the same book row. Such a pair is zero by construction and must be counted apart.

## 5. A price nobody gets
253 of the 623 trades are on coins under 5 M$ a day, 47 under 1 M$ (inside: 45 of 229 under 5 M$). The exit is walked through a book; **the entry is not looked at**: any print one step beyond the limit fills all of it, the queue is not in it. Entry and exit share the hour in 99.7 % of the trades, so the same file answers both and nothing more is fetched.

## 6. Cheaper or stronger?
- **Cheaper:** the model price first. The book only takes away. If the sum in the model minus 0.17 $ a trade is not above 0, the answer is (iii) and nothing is fetched. This stop works on the minus side only, so it cannot make a false plus. Else about 730 coin-hours (one grid), about 18 GB at 25 MB each.
- **Stronger yardstick: not found.** On the seen trades plain $ stand 3.6 errors above zero; clipped $ 3.2 and 3.9, share of wins 2.4, a sale 5 – 30 s after the fill 2.5 – 3.8 in % (the best of six moments). Keep the $.
- **Stronger evidence is days, not cells:** the same row on days after 18 December, about 6.5 trades a day, 80 days for the same power.

## 7. Edits, ready text
1. **§ 2, the rule:** «A filter on X3's stored orders: the largest move within one second over the prints up to and including the bounce print is 5 % or more. An order under it is not sent and the blow is dropped for its minute. A blow whose order was passed by the price in flight counts with its last bounce print; the number of such blows is printed.»
2. **§ 2, groups:** «The coin list is that of 19 November: contracts first listed after 13 November are not in O. The old windows are known at the second they are used: <where this is shown>.»
3. **§ 4, account:** «One deposit = the first order sent takes the 500 $ until it is cancelled or its lot is closed (about 480 trades a grid). Beside it: the first fill (513), and the number of orders that stand together.»
4. **§ 4, MAIN 1:** «One number: mean $ a trade at the real price on O, both sides, band by 3-day blocks; R beside it.»
5. **§ 4, power:** «Counts of grid 0 (to be replaced by those of the gate with one step a coin and day): 623 trades raw, 512 by the first fill, about 480 by the first order; at the bounce print 1 – 2 % fewer. 7.85 $ a trade between blows, 2.8 SE 0.95 – 1.15 $. The inside effect is seen in 94 – 99 % of cases, half of it in about half.»
6. **§ 4, answers:** «(i) the band above 0, **and** the sum above 0 without 4 December, without the best month, and on coins of 5 M$ and more → «перенеслось на другие монеты в те же недели»; if one of the three fails → «плюс держится на <что>», no more. (ii) across 0 → «не видно»; «слабее, чем на списке» only when the band of outside minus inside lies below 0. (iii) unchanged.» Reason: 1.61 $ is itself 0.7 – 2.5 wide and was chosen on these days.
7. **§ 4, order of the cuts:** «First 70 M$ and more (the owner's line, 168 trades, 2.8 SE 1.75 $), then under 5 / 5 – 20 / 20 – 70, then N and H, sides, months.» The two bullets on the largest day become one.
8. **§ 3, the exit:** «A trade without a book: the model minus the worst quarter of the gaps of its volume band; the sum is printed with these trades and without. More than 15 % unknown **in a volume band** → that band is «не посчитано».»
9. **§ 3, new, the entry:** «From the same hour's book and the tape, by volume band, before any $: (a) $ resting at our price and better when the order comes to stand; (b) $ traded at our price and beyond in the second after the fill; (c) the share of fills where (b) is under (a) plus our lot: these are fills nobody can count on; (d) the exit lot over the $ within 0.5 % of the best price; (e) price step over price. MAIN 1 is printed with (c) out; if the sign turns, answer (i) is not given.»
10. **§ 4b:** «Object: all stop exits of X3 on O, no deposit (about 550 a grid). Difference: the book 150 ms after the engine's stop exit minus the book at that exit. Pairs that read the same book row are counted and the band is given without them too. Expected from seen trades: +0.42 $ a stop, 2.8 SE outside about 0.18. No key when the mean loss at the stop grows. Worst twentieth printed.» And as step 0 of § 3: «Model price first: the sum minus 0.17 $ a trade not above 0 → (iii), no book is fetched.»

## Development
1. **The delayed sale does not have to wait for this run:** it holds on the seen stops of X3 with a band of [44..123]; O is its clean check.
2. **H against I is the paired test of the list:** the same 115 coins in other hours. If H pays and N does not, the edge is the coin; if neither, the hour.
3. **Start the clock now:** register the same row for the days after 18 December, read once at 500 trades (`В-358` is for the coordinator to check).

# TK-1125 critic: the reading of the blow map, PS-1476 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/blow-map-reading.md` @ 2b9a470d9, protocol `blow-map-prereg.md`. Recount from the walked lots and the orders of 15 of the 64 cells on four grids with my own scripts (`/data/tk1125/critic-map/`): trades and $ of every cell I took equal the tables; the own trades differ by up to 10 $ (another choice among doubles).

**Verdict: FIX, 8 edits.** Both labels stand; the exclusion does not make them, it flatters them. Two explanations are wrong (the 5 % cell, the wide windows), «from 5 %» is not shown for shorts, and X3 is no candidate under this protocol's own bar.

Scope vs owner words: «Почему именно 4% за одну секунду?» gets an honest answer (a scan; under 4 % it loses); «сджелки реально охуевше приносят» does not: the best line makes 1.6 $ a trade.
Speed first: stored lots only, four scripts of up to a minute, 2 threads, nothing downloaded, engine lock not touched.
Drop basis: 5 conditions, 2 checked as detectors, 3 only label (checked: the 60 s cut, one blow a minute; label: LYNUSDT out, the grey line of 40 trades, the deposit).
False positive: «5 % and more» was found on these days; the difference to 4 – 5 % is +2.03 $ a trade [−0.35..4.26] long and +0.86 [−2.11..3.45] short.
False negative: 87 shorts of 4 – 5 % in the centre make +91 $ (1.05 $ a trade); «from 5 %» would throw them away.

$ = real book, 1 Oct – 18 Dec 2026, four grids / 4, seen days, 3-day blocks.

## 1. Is «own» negative by construction? No, the other way round
- **From the other side:** centre trades without a fill of a neighbour are as good as the rest. Shorts against the 3 % / 1 s cell: 18 trades +1.98 $ each, the other 184 +1.50. Against the 5 % cell: 74 at +1.96, 129 at +1.30. The exclusion as such does not produce losses. (No neighbour at all: 2 trades, no test.)
- **The cut looks 60 s ahead, and that helps «own».** A small blow that grows into a 4 % blow loses, and then the centre fills and the trade is struck out. In the 3 % / 1 s cell: 6 longs at −12.77 $ and 18 shorts at −2.37 $.
- **Without the look ahead** (all trades under 4 % when the order stands, whatever came later): short **−402 $ [−641..−190]** on 180, long **−176 $ [−432..68]** on 185. Both labels hold; the long point is eight times worse than −21.
- 12 of the 146 own shorts are blows of 4 % and more whose centre order died with the wave (−40 $). They are neither smaller nor slower. Without them −266 [−426..−106].
- **«Slower» is not shown:** MAIN 2 is across zero on both sides. The words «меньшие и медленные» hold for the smaller ones.
- **The wide stop,** which the protocol wants looked at first: 3 – 4 % under 1.5 % loses too, but not visibly (short −179 [−429..86], long −285 [−762..123]; bounce 1.5 %).

## 2. Is `max1s_pct` known in time?
Known when the order **stands**, not when it is sent. The code takes the prints before `t_order`, that is 50 ms of flight after the bounce print. It hardly matters: a deeper print in flight starts the order anew, so only a moving reference can lift the mark. Rows where the mark is 5 % while the whole move is below: 3 of 226 a grid (+62 $). For a rule end the window at the bounce print. By the whole move instead of one second the same line has 254 trades and +291 $, not 226 and +363.

## 3. The hole on the shorts: +222 against +94
| part | trades | ring → 5 % cell |
|---|---|---|
| the very same order and exit | 108 | +182 → +163 (another reference, another size) |
| same fill, other exit; other fill | 1; 3 | +11 → −10 |
| only in the ring | 4 | +29 → 0 |
| only in the cell | 24 | 0 → −59 |

- **The reason given in § 3 («another extreme, other fills») is wrong for 109 of 116 trades.** Half of the gap are 24 more trades. In about 13 the centre had already been filled under 5 % on the same rise; 6 are blows where its order died with the wave.
- **It is not visible:** cell minus ring −127 $ [−343..9] short, +103 [−12..283] long, **both sides −25 [−93..50]**. Together the cell makes +338 [95..607] on 267 trades, the ring +363 [119..632] on 226. The two are the same thing; the hole is the split by side.
- **But the mark is not yet a rule.** If the order under 5 % is passed over, nothing is filled, the rise goes on, and at 5 % a new order would stand: that is the cell, not the ring. The ring needs the sentence «one order a blow; under 5 % the blow is dropped for the minute».

## 4. The windows
Centre → 5 s cell, shorts +313 → −23, difference −336 $:

| what | trades | $ |
|---|---|---|
| another order on the same blow (0.5 s earlier, 1.8 % less far out) | 24 | −112 [−231..−11] |
| new trades, 57 of 66 slower than 4 % in 1 s | 66 | −85 |
| centre trades lost: 22 because an earlier blow holds the minute, 7 because over 5 s it is no blow | 32 | −80 |
| the same order with a wider stop and a smaller size | 147 | −60 |

So «they arm on an earlier extreme and spoil the entry on the same blows» is **a third** of it, on shorts. On longs the other orders are better (+83 [−78..320]). And «slower than 2 s is worse» rests on the 5 s cell alone: the 2 s cell gives longs +163 against +87 and shorts +167 against +313.

## 5. No new candidate, and X3
Right, and it goes further. This protocol asks of a candidate: widened band above zero, win / loss 1.3, the four direct neighbours of one sign on their own trades. X3 shorts have [−23..648], 1.48, and **own neighbours −190, −28, −36, −76: all four below zero**. The band was [34..592] over 41 rows; only the count of rows changed. X3 stays the base of the search, not a candidate.

## 6. What a reader with 500 $ would still ask
For «5 % and more», both sides: 2.9 trades a day, average size about 270 $; 51 of 79 days have a trade, 31 of them end in plus (28 – 34 by grid); drawdown 37 – 45 $; worst trade −14.5 $. **Months +243 / +58 / +62: two thirds is October.** Without the ten best blows +144 $. The page gives him none of it. He would ask why it fades, and what a queue in front of his limit costs: the fill rule needs a print through the price, a real queue is not in it.

## 7. Edits
1. § 2: add the count without the look ahead (−402, −176); say that the cut helps «own».
2. § 2, label (iii): «smaller», not «smaller and slower».
3. § 3: «known when the order is sent» → «when it stands».
4. § 3 and § 6: 4 – 5 % is grey for longs only (−54 $ on 73); for shorts it pays +91 on 87. «From 5 % on it pays» is a direction; 5 against 4 – 5 is not visible on either side.
5. § 3, last bullet: replace the reason by the table of § 3 here; both sides −25 [−93..50].
6. § 4 and § 6: the windows by the table of § 4 here; «slower than 2 s» → «5 s».
7. § 5: X3 is the base, not a candidate, by two of three conditions.
8. § 6: months, days, drawdown, ten best of the 5 % line; the result under the wide stop.

## 8. § 7 of the reading: the row on other coins
**Right row, with six additions before it is registered:**
1. **The rule** in full: one order a blow, dropped for the minute if the move is under 5 % at the bounce print. Print the 5 % cell beside it.
2. **Coins never in the list** apart from listed coins in other hours. Only the first were not seen; 36 coins made this line.
3. **The days are the same.** October may pay everywhere. Print months, and the trades within a minute of a blow on a listed coin apart.
4. **Costs first:** the spread of these coins at the moment of the exit; the gap of 0.17 $ is measured on listed coins.
5. **Controls in the same table:** under 4 % and 4 – 5 %. The row answers «does it pay elsewhere», not «is 5 better than 4»: that difference would need 2.1 – 2.5 $ a trade.
6. **Three answers:** band above zero → carried over; upper end below the 1.61 $ a trade of here → «weaker than on the list»; band below zero, or the sum not above zero → not carried over, and the mark goes back to a direction.

**Power at 2.5 times the events (my estimate, trades as independent as here):** about 565 trades, 2.8 SE ≈ 590 $ or 1.04 $ a trade; long 1.05, short 1.31. If the effect is as large as here (1.61), it is seen almost surely. If half of it is choice (0.8), the band clears zero in about 58 % of cases, by side in 40 – 53 %. So make the **sum of both sides** the main question and the sides the second.

Not checked: the other 49 cells; whether earlier scans of this entry touched coins outside the list; the queue.

## Development
1. **The sum of both sides as the first number** of the 5 % line: ring and cell agree on it, the sides do not.
2. **A blow that grows after the fill is the avalanche.** Small blows that later became 4 % cost 12.77 and 2.37 $ a trade. The same count for 4 → 5 % and 5 → 6 % gives the touch study its class of losers by size, without a threshold of ours.
3. **Drop the minute after a small blow:** 22 shorts and 27 longs of the centre are lost in the 5 s cell to it (+21 and +38 $). A larger blow should replace a smaller one.

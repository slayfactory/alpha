# TK-1125 critic: the reading of the pause run, PS-1472 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/pause-reading.md` @ e5a691b7b, protocol `pause-prereg.md`, tables `/data/tk1125/pause/read/`, lots `walk.tsv`, first touches stored in PS-1470 (cell 167).

**Verdict: FIX, 9 edits.** Both MAINs are «не видно», right. Three sentences are not what the tables say: «does not come back within the pause» (about half do), «the one form that keeps his ratio» (a plain 1.5 % stop does too), and «above every row of § 3» (the best pause row was left out). My own touch record had a mistake in the clock; it is corrected in § 5.

Scope vs owner words: his «чтобы дышал импульс» is answered for the average only; that half of the trades do breathe, and what eats it, is missing.
Speed first: stored lots only, scripts of seconds, 2 threads, no engine lock.
Drop basis: 3 conditions, 1 checked as detectors, 2 only label (checked: pauses of 3 s called waiting; label: unknown books, netted legs).
False positive: the 0.05 s row on shorts is one of 4 differences of 72 whose plain band lies above 0 (chance alone gives about 2); no widened band does.
False negative: the pause of 1 s, dropped by its average, gains 144 $ (long) and 272 $ (short) on the trades that come back and loses 127 and 193 on the rest.

$ = real book, 1 Oct – 18 Dec 2026, four grids / 4, 500 $ a trade, seen days. Bands: 3-day blocks.

## 1. The MAINs: right, one number wrong
The protocol says one factor a cell for both sides; `split.py` takes one a side. With the registered factor, at 5 $ a mean stop:

| | long | short |
|---|---|---|
| MAIN 1 | +6 [−155..148] | **+1 [−156..160]**, not −10 |
| MAIN 2 | +61 [−132..273] | −100 [−335..86] |

So «the two sizes disagree in sign for MAIN 1» goes. The answer stays: not visible four times.

## 2. § 1 (e): the stop hit by our own sweep
**The price is right, the size is understated, and it is a choice of the bot.**
- 14 is a sum over four stop sizes (5 + 6 + 2 + 1), 6 at 1 %. They trigger up to 46 ms after the fill, not within 4: `mae` starts later than the stop does. `МПУ` leaves out about the first 50 ms.
- The class itself is much larger: **50 of 255 stops a grid (22 long, 28 short) are touched 0 – 4 ms after the fill.** They cost 117 and 151 $; the same lots without a stop −9 and −1.
- A bot that watches the tape and sells at the market can do what the engine does: it sees its fill and the next prints together, and the engine sells 100 ms later. A stop **order** sent after the fill cannot stand there yet; its row is `a1-p0.05`.
- The difference is not small on shorts: `a1-p0.05` − `a1-p0` = **+119 $ [13..275]**, 2.8 SE 190, widened across 0; +105 of it in the touches of 0 – 4 ms. Eight blocks up, 3 down; +112 of it in December. Longs +21 [−16..58].

## 3. «Does not come back within the pause»: not what the split says
The split shows sums by group, not returns. Counted (1 % stop, touched before the pause ends; the share depends on how long after the wake a sale still counts as the wake's own):

| pause 1 s | touched | above −1 % at the wake | gain of those | of the rest | mean loss of the rest, at once → after the pause |
|---|---|---|---|---|---|
| long | 84 | 47 % (39 – 59) | +144 | −127 | 1.57 → 2.16 % |
| short | 89 | 56 % (48 – 68) | +272 | −193 | 1.31 → 2.31 % |

- **The thesis is half right:** the burst does turn for about half of them; the others are sold lower, and that eats it. This is the question of the touch protocol, now with its price: 144 and 272 $ are what a mark could keep.
- «170 – 224 with any pause up to a second» is wrong for the 1 % stop on shorts: 100 at 0.05 s, 140 at 0.25 s, 170 at 1 s.
- «The one row that goes the other way is a quarter of a second»: two rows do. 0.05 s stands at +275 $ at 5 $ a mean stop, above +244; it is missing from the table and the text.

## 4. § 4: X3 on shorts
- **Four rows, not four confirmations.** Of 209 shorts a grid 76 are never stopped in any of the four, 94 are stopped in all; 38 make the difference (−102, +110, +233, +243 $). Lot results of 0.25 go with 0.2 and 0.3 at 0.91 and 0.95. The neighbours show that the fraction is not finely tuned; they add no evidence that it earns. (My join leaves out a few netted lots: sums up to 13 $ apart from the tables.)
- **What the reading must print** (the protocol asks for it):

| short | $ | Oct / Nov / Dec | three best coins | without the ten best blows |
|---|---|---|---|---|
| 0.15 | +181 | +100 / +29 / +46 | 96 % | −77 |
| 0.20 | +240 | +115 / +78 / +48 | 83 % | −7 |
| 0.25 | +313 | +132 / +122 / +46 | 63 % (AGTUSDT 35 %) | +77 |
| 0.30 | +243 | +103 / +107 / +37 | 58 % | +56 |

- **It is not the one form.** Shorts with a plain 1.5 % stop and 0.05 s: +387 [182..633], widened [39..734], ratio 1.57, both neighbours in time and in size above 0: the same bar of the protocol. 1.5 % with 0.25 s: +368, widened from +16, 1.53.
- **At one real risk nothing is told apart.** 5 $ a mean stop: X3 +283, `a1-p0.05` +275, `a1.5-p0.05` +222. X3 minus them +7 [−163..169] and +61 [−50..170].
- **«Candidate row» is allowed** by the registered bar (widened above 0, ratio 1.53 in %, 1.48 in $, neighbours of one sign), as one of three rows, on days that chose it. 0.25 came from my own scan on these lots.

## 5. Edits
1. § 2: the registered factor (one a cell) with bands; strike the sign sentence.
2. § 1 (e): 6 lots at 1 %, up to 46 ms; name the class of 50 stops and the two kinds of bot.
3. § 3: add the 0.05 s row to the table; two rows go the other way.
4. § 3: replace «does not come back» by the table above; replace «170 – 224».
5. § 4: «above every row of § 3» out; X3 against the best pause row at 5 $ is +7 [−163..169].
6. § 4: months, coins, ten best; one plateau of the same trades.
7. § 5: «the one form» out; three candidate rows for shorts: X3, 1.5 % with 0.05 s, 1.5 % with 0.25 s.
8. § 4, last line: «No row has a long side off zero» is false. The rows with 3 s behind the new extreme are: `w1-p3` +433 [25..903], `w0.5-p3` and `w0.3-p3` +361 and +360 (from +3 and +1); ratio 1.0, widened across 0, about 50 $ without the three best coins. Write «no long row with a ratio above 1.1». They stay waiting by the rule of the protocol.
9. Name one trade: 1000000BOBUSDT, 5 Oct 08:43, long, −22 %, −111 $ in two of four grids, on a book frozen for 11 minutes (a model price). It takes 56 $ from every long row whose worst loss is 22.3 % (all of 1.5 and 2 %, and a few others); without a stop it is netted and missing.

**The sentence for the owner:** «Пауза стопа 1 % на секунду заметно не помогла: из 173 касаний за первую секунду вернулась примерно половина, но остальные потеряли в полтора раза больше. Шорты: +305 $ вместо +219 $, разница не видна.»

**Correction to my touch record, edit 7** (`tk1125-critic-2026-12-22-touch-prereg.md`, already taken over into the protocol): «a stop can trigger from 4 ms after the fill» is wrong. The engine looks from the fill's own print: 27 touches a grid come at 0 ms and all 27 are stopped in cell 167. The touch must be counted from the fill's print in both sets, else gate (b) loses about 50 of 257 touches.

Not checked: the price at the wake itself (I infer the return from the exit time); the queue of a real stop order.

## Development
1. **X3 and 1.5 % with a stop that stands 50 ms after the fill** (X3 was run only at 0 ms): one row each, shorts, and spec v6 should say which bot it means, a watcher or an order at the exchange.
2. **The second look of the touch protocol has its price now:** at 1 s half are back. Ask the marks there, on the trades still beyond −1 %, whose loss grows by 0.6 % (long) and 1.0 % (short).
3. **Own sweep as an entry question:** 28 shorts a grid go 1 % beyond us within 4 ms and make −1 $ without a stop. Whether a limit deeper than the extreme meets them at a better price is not counted.

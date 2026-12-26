# TK-1125 / H-593: going in at once where the stick has stopped with money ahead

**Result: no. Going in at once loses: the named row (one a stick, market, stop at the extreme, 10 s, high third of `reach`) is -0.326 R a lot [-0.426 .. -0.235] on 683 lots, -1 114 $ in ten days, below the other two thirds by 0.232 [0.137 .. 0.343]. No row of the run is above zero with its band. Stage 2 was not run.** (Frozen at 3bf2f93a8, rows added at a3ff584b4, blind counts and power at cce266563, all before the money.)

Owner: «ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» · «хотяб верхнюю/нижнюю треть четверть пятую» · «либо где огромный винрейт типа 90%+» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «запрещено пользоваться пересидкой как взломом системы» · «проверь еще с ебаным шагом цены монеты».

**Thesis.** Much money ahead and nobody pushing for 100 ms means the hand has stopped; the hole is still open, so the first who buys gets the return without waiting for a second hit. False if the high third of `reach` earns no more a lot than the other thirds, or not above zero after the book and the fees.

**Known before.** H-479 (market at a stall of 20 - 500 ms, old ladder, no mark: -213 .. +424 $, best price +640 .. +884, worse than the limit at the extreme); L-1164 (deeper, later, earlier limits). H-591 (`fresh-book.md`): `reach` tells whether the price goes on within 1 s (39.1 / 25.9 / 3.4 of 100), not how the filled limit ends (1.05).

## Frozen (stage 1, 1 - 10 November, a finding stage: the mark was found here)

- **Moments** of `fresh-book.md` with their `reach` and its third borders by kind and step class (high third = nobody pushing, much ahead). Three sets: **one a stick** (the first of either kind, the named one), live's moments, third of the way.
- **The send** = arrival in Tokyo of the calling print. An order reaches the venue 4 ms after it.
- **Price at arrival** = the first book record at or after the arrival, if within 100 ms; else the best quotes then; else the first print from it. Levels kept within 30 % of the price; a lot past the last level takes its price.
- **Entries.** (a) market, the whole lot walked through the book, taker 0.035 %; (b) post-only at our side's best price in the book known at the send, refused if it would cross at arrival, filled only by a print strictly beyond it within 1 s, maker 0.014 %.
- **The lot** = 5 $ at the stop with fees, at most 500 $, planned on the best price known at the send.
- **Stops.** The extreme, a hair beyond (0.1 % or one price step, the larger); beside it a quarter of the way beyond the extreme. A print at or past the level triggers; the taker exit arrives 8 ms later (news 4, flight 4), walked through the book.
- **Way out.** 10 s after the fill (live's stand-in); beside it a limit half / the whole way back from the extreme to the reference price (maker, placed 8 ms after the fill, filled by a print strictly beyond), 60 s at most, then the market.
- **Live's limit beside** = a maker at the extreme on the same moment: sent at the send, refused if it would cross, life 5 s, filled by a taker print strictly beyond, live's stop (a quarter of the blow, 0.3 - 5 %), out after 10 s.
- **One 500 $ deposit beside:** lots in the order of their fills; one is taken when the open lots' $ plus it stay within 500 $ (no leverage).
- **The bar:** one a stick, market, stop at the extreme, 10 s, the high third of `reach`: R a lot above zero with its 95 % band by coin-days, and above the other two thirds together (the difference's band above zero).
- **Guess:** not met. R a lot of the high third between -0.10 and +0.05: the entry is already well off the extreme (a third of the way, or 2 %), so the stop is far and the fees and the spread eat the small return. Post-only fills mostly when the price goes back to the extreme, so it reads like live's limit, not better.

## Added 26.12, before any money was read (the verifier of H-591)

The high third of `reach` goes on in 3.4 of 100 within 1 s but in 41.7 within 60 s (live's moments 0.0 and 27.3): the mark says nobody is pushing this second, not that the stick is over. The frozen rows and bar stand. Beside them:

1. **Way out 1 s and 3 s** after the fill, as well as 10 s.
2. **The takers' $ counted by their arrival** (prints of the 100 ms that had arrived at the send): `reach` with it, and **the push alone** (those $, no book; its B is 3.17 against 2.67) in place of `reach`, the high third = the least push. Third borders by kind and step class over all moments, blind.

Code `looks/src/tipquotes/enter.rs` (`alpha-look tip-quotes --stage enter-blind | enter-read`); the books recut with 65 s past the last moment (`fresh_book.sh`, `AFTER=65000`). Speed base: H-591's marks 19 s and reading 16 s on 8 threads; lever: the cut, no engine run.

## Blind (no money read)

- The books recut with 65 s past the last moment: 419 of 419 coin-days, 1.2 GB, crossed 0. All 2 856 moments have a market order, the price at arrival from the book in every one (no best quotes, no prints).
- **Named set** (one a stick): 762 / 694 / 683 lots by the thirds of `reach`; the high third's lot is 455 $ at the middle (37 of 100 at the 500 $ cap: the stop is near the entry), the low third's 176 $.
- **Power** (model, clustering x 1.5): a mean R above zero shows at 80 % from 0.13 a lot (R sd 1) or 0.26 (sd 2) in the named high third; live's moments 0.22 / 0.44.

Files: `enter-at-once/enter-blind.md`.

## Result (seen days, 1 - 10 November; 95 % bands by coin-days; R = $ / 5)

Named set (one a stick), high third of `reach`, R a lot [band], won of 100.

| entry, stop | 10 s | 1 s | 3 s | half back | whole back |
|---|---|---|---|---|---|
| market, extreme | -0.326 [-0.426 .. -0.235], 33 | -0.295, 26 | -0.295, 30 | -0.241, 55 | -0.264, 38 |
| market, quarter beyond | -0.195 [-0.285 .. -0.111], 38 | -0.194, 28 | -0.190, 33 | -0.152, 62 | -0.171, 46 |
| post-only, extreme (353 fills) | -0.173 [-0.279 .. -0.065], 34 | -0.092, 35 | -0.146, 37 | -0.084, 52 | -0.154, 33 |
| post-only, quarter beyond | -0.112 [-0.211 .. -0.015], 41 | -0.061, 37 | -0.106, 42 | -0.033 [-0.131 .. +0.064], 64 | -0.104, 43 |

- **Thirds** (market, extreme, 10 s): low -0.082 [-0.117 .. -0.050] (762 lots), middle -0.107 [-0.150 .. -0.060] (694), high -0.326 (683). The high third is the worst, not the best.
- **The high third** by the named row: mean win over mean loss 1.00, $ -111 a day (-223 % of 500 $), sum of minuses -2 147 $, fall 1 130 $, worst -20.7 $, against us before the way out 0.95 % at the mean and 3.9 % at the most, stopped within 0.1 / 1 s 3 / 12 of 100. Post-only there: -306 $, fall 336 $.
- **Every stratum of the named row is below zero:** long -0.250, short -0.414, fine -0.281, coarse -0.364, without the best 3 coins -0.340, without the best hour -0.338, without the best day -0.342; way thirds -0.349 / -0.334 / -0.236; day $ thirds -0.426 / -0.399 / -0.113 [-0.270 .. +0.035].
- **The added marks** (takers counted by arrival), named set, market, 10 s, high third: `reach` -0.319 [-0.421 .. -0.229], the push alone -0.345 [-0.441 .. -0.256]. Counting by arrival changes nothing.
- **Live's moments** alone, high third: market -0.169 [-0.308 .. -0.025] (243), post-only -0.049 [-0.222 .. +0.159] (133).
- **Live's limit at the extreme** on the same moments (simulated here, not live's own orders): on the high third's moments 235 fills, -86 $; low 253, -359 $; middle 310, -183 $. 448 of our 683 high-third market lots are on moments live never fills.
- **One 500 $ deposit** (one a stick, high third, extreme, 10 s): ours market -945 $ (651 lots taken), post-only -278 $ (340); live's limit on live's moments alone -49 $ (220), with ours -862 / -305 $. It adds only loss.
- **Guess** (-0.10 .. +0.05): wrong, it is well below. **Thesis**: false by its own words (the high third earns less than the others and is below zero).

**Attack.** It is not the size of the blow, the coin's volume or one evening: every stratum above is negative. A share of wins near 33 with a win as large as a loss cannot pay.

**What the loss is made of** (the verifier's split, `docs/research/reviews/tk1125-verifier-2026-12-26-enter-at-once.md`; it replaces «the rest is the price»): **of -0.326 R a quarter is the price's own way, -0.082 [-0.165 .. -0.005] mid to mid, three quarters are cost, -0.245 [-0.270 .. -0.223]**: spread 0.087, depth 0.098, fees 0.059. The gap of 0.232 to the other thirds: way 0.101, cost 0.131 (depth 0.067, spread 0.032, fees 0.031). Without a stop the price goes nowhere after we are in: -3 bps [-10 .. +3] in 1 s, -5 [-22 .. +10] in 10 s: the stick stands, there is no return to sell. From the last quote known at the send to the arrival the mid has gone 15 bps [10 .. 20] away from us, 0.17 R: before the entry, not a part of the -0.326.

**The low and middle thirds (-0.082, -0.107) are too good:** the price at the arrival is the next book message, 14 ms later at the middle; by the best quote of the arrival's own ms they are about -0.13 to -0.17. Their post-only rows (16 of 762 and 38 of 694 filled) say nothing: the price came from a book of before the blow.

**Stage 2** (the other seen days): not run; the frozen condition (high third above zero) is not met.

## The path from here: falls on quiet coins, in and out by a maker's order (H-597; a lead, not a result)

- Before costs the way is above zero at the other end of the mark, while the push is still on. **Falls, the coin's $ of the 24 h before under 56 M: +48 bps [+31 .. +64] in 10 s** (416 moments, 126 coins, over all thirds of `reach`: +60 / +53 / +14 [-20 .. +46]; days 1 - 5 / 6 - 10: +41 / +52; without the 3 best coins +39 [+24 .. +54]); falls on larger coins +15 / -4; rises on the same quiet coins -2 [-20 .. +15].
- At the market the cost eats it: -0.036 R [-0.087 .. +0.012] with a stop a quarter beyond, out after 10 s; +0.047 [-0.076 .. +0.173] without a stop to 60 s.
- Live's limit at the extreme saves the cost of the way in, not of the way out: on the same falls way +0.31 R, less 0.20 for the market way out and 0.05 of fees, R +0.08 [-0.17 .. +0.35] (113 fills); on the rises -0.41 [-0.65 .. -0.18] (78). So a way out by a limit stands beside the clock's in H-597.
- Caveats: picked after 1 624 overlapping looks, on seen days, ten days of one market; in `calm-before.md` the pool leaned to falls and the live order to rises, so the side alone is no rule.
- Next: the rule written before the reading (falls, under 56 M $ of the 24 h before, 10 s), on the other seen days, rises beside it as the control.

Files: `enter-at-once/enter-read.md` (every row), `enter.tsv` stays on srv (`/dev/shm/tk1125-book75/out/`, 8 MB).

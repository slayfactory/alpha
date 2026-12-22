# TK-1125 reading of the risk run, PS-1470 (22.12.2026)

Eight edits of the critic are in (`docs/research/reviews/tk1125-critic-2026-12-22-risk-reading.md`). Protocol: `risk-reward-prereg.md`. $ = one 500 $ deposit, sum of four grids / 4, exits at the real order book, 1 Oct – 18 Dec 2026 (days seen hundreds of times). […] = band of 3-day blocks. Tables on srv: `/data/tk1125/rr-read/out2/` (`cells, months, pair, need, check .tsv`, `read.md`), base rows without a stop `/data/tk1125/rr-read/base/out/`.

## Gates
(a), (b) byte-equal to the reference, verifier LAND b56c9ba01 and 700c9d087. (c) passes on all four grids: 364 / 366 / 368 / 366 of as many replay trades found, the engine's own 29 – 33 all on blows the replay gave up. (d) loss at the stop at real prices: 1.10 – 1.22 % of the deposit in the main rows, at most 1.27 % in any cell, against the planned 1 % (limit 1.5); worst single stop 5.6 % in the main rows, 14.4 % in the map. (e) unknown books 0.86 % of all exits, no cell above 5 % (after the second pass that prices every piece). Second pass: its `fills.tsv` equals the registered run on four grids, 0 bad lots. Engine against `book risk` at model prices: 16 of 28 512 rows differ by one trade of about 0 $ counted as a win or not (cell 261, 0.003 $).

## Main questions (longs and shorts are two strategies)

| question | long | short | together | label |
|---|---|---|---|---|
| 1. led stop, four steps − bare 1 % stop | −223 [−554..25] | −260 [−431..−108] | −483 [−920..−155], 2.8 SE 557 | short **loses**, long not visible |
| 2. led stop alone, one deposit | −210 [−468..29], ratio 1.20 | −72 [−180..32], 1.33 | −282 [−554..−19], 1.27 | **not visible** on each side; the sum below 0 is a reference line |
| the bare 1 % stop beside it | −3 [−274..286], 1.95 | +184 [−9..413], 1.77 | +181 [−212..611], 1.84 | not visible |
| 3. target 2 R, 1 % stop | −85 [−305..131], 1.35 | +111 [−91..336], 1.40 | +26 [−289..372], 1.38 | not visible; wins against the share needed: long 39.8 / 38.2 %, short 45.2 / 37.4 % |

**Where the led stop loses it** (same 393 positions): all losers cut smaller 109.5 trades, +514 $; all winning trades thrown out by a moved stop 89.5 trades, −1 010 $ (at −0.5 R 16, −249; at zero 33, −388; at +1 R 27, −297; higher 11, −116). It is not the real prices (the model says −1 001) and not the 50 ms. The single step `1:0` loses the same, −474 [−950..−153]: the whole led form leaves this entry, not only the table of steps. 15.5 trades that made ≥ 3 R under the bare stop end below 1 R: −434 $. The mean loss does fall, −1.27 → −0.97 R, and losers better than −0.5 R go from 26 to 80; the mean win falls more, 2.34 → 1.23 R. So «в ЛЮБОМ случае ослабить убыток» works as a sentence about losses and is paid twice over by the wins: after a 4 % blow the price swings through the entry (91 % of the trades return to 0, 65 % touch −1 R) before it goes.

## His bar (В-369): no cell passes
297 cells × 2 sides on one deposit: the widened band is above 0 in none. Longs: 0 of 30 / 30 / 30 / 72 cells of the forms `m` / `r` / `h` / `s` have a band above 0; one row has the widened band above 0 for the sum, the bare 5 % stop (`blow-b2-s5`, +187 $, from +12), and fails by the ratio 0.82; the only long rows with a plain band above 0 are the bare 5 % stops, +86 each, win / loss 0.88 and 0.79. Shorts: 25 rows with the plain band above 0, eight of them with mean win / mean loss ≥ 1.5:

| shorts, 206 – 209 trades | $ | wins | win / loss | without 10 best |
|---|---|---|---|---|
| bare stop 1.5 %, exit 12/104/42 | +191 [68..339] | 47 % | 1.49 | +3 |
| bare stop 2 %, exit 12/104/42 | +207 [98..338] | 53 % | 1.27 | +62 |
| stop 1.5 %, target 3 % (`blow-m-s1.5-k2-q1`) | +148 [30..280] | 40 % | 1.95 | +51 |
| stop 2 %, target 3 % (`blow-m-s2-k1.5-q1`) | +139 [41..246] | 42 % | 1.84 | +66 |
| stop 1.5 %, target 2.25 % (`blow-m-s1.5-k1.5-q1`) | +179 [63..311] | 48 % | 1.52 | +96 |
| stop 0.25 of the blow, target 1.5 R (`blow-r1-f0.25-k1.5-q1`); its neighbour at 0.15 of the blow is −140 $, so the registered neighbour rule fails | +196 [74..332] | 46 % | 1.66 | +25 |

One sample of 209 trades with different exits, not eight finds. The direction is **shorts, stop 1.5 – 2 % or a quarter of the blow**; the target adds nothing (the bare stop earns the same or more). Months of the bare 2 %: +88 +86 +33; rows above 0 by stop: 1 % 16 of 18, 1.5 % 14 of 14, 2 % 14 of 14, a quarter 16 of 16. Thin in coins: AGTUSDT gives 38 – 50 %. 1.5 and 2 % are above his list («0.1 - 0.3 - 0.5 - 0.7 - 1%»).

**The ladder's first limit (site rows): with any stop of 0.3 – 2 % shorts lose** (1 of 90 rows above 0: the bare 5 %, +27), longs stand at −392 … +86.

## Without a stop, the same entries
E3 (slower MACD 12/104/42, no stop, 500 $): +1 076 $ [638..1 560], long +484 [141..886], short +591 [217..943], win / loss 0.92, 63.5 % wins. By how far the trade went against the entry (four grids / 4):

| against the entry | trades | no stop | 1 % stop | 2 % stop |
|---|---|---|---|---|
| under 1 % | 143 | +1 815 | +1 618 | +852 |
| 1 – 3 % | 109 | +661 | −485 | +55 |
| 3 – 5 % | 64 | −113 | −495 | −330 |
| over 5 % | 58 | −1 250 | −425 | −323 |

A 1 % stop costs 1 145 $ on the second group, 382 on the third, 197 on the small ones and saves 825 on the avalanches: net −899. The money is made by the trades that never went 1 % against us (+1 815); all others together lose 702 $: so the sum is not earned by sitting through a minus, but without a stop 58 avalanches stay open, and В-363 / В-368 do not allow that. **When the −1 % touch comes** (259 of 397 trades): 73 within 50 ms of the fill, 175 within one second.

**Phantom rows:** the base rows without a stop count the zero leg of a netted pair as a trade (11 – 23 a grid in `303` / `299`, 0 $): the count of trades is too high and the share of wins too low by that much; the $ are not touched. `hold.tsv` reads them as losers of 0 s.

## What follows by § 6
No cell of E1 passes his bar → the search **adds** the entry with the blow (H-486, «искать взлом рынка в другом месте»). This entry stays open («либо в этом со стопом») for three things: his pause of the stop, shorts by themselves, the cells of PS-1471. The led stop goes out of the spec (the critic's rows B12, B13). What stays as knowledge: after a blow the price goes through the extreme more often than not, so a limit AT the extreme and a stop right behind it are two bets against each other.

**Not checked:** the pause («очень короткий, без стопа, чтобы дышал импульс»): none of the 297 cells has it, protocol `pause-prereg.md`; how much of the 409 $ of the first 50 ms is a stop we could not have placed yet; seconds spent in minus (the tables hold time in trade, not time below the entry); other months; the queue at the extreme (a resting limit is filled at a print through its price).

# TK-1125 critic: H-618, a stick that builds and a stick that leaves

Read: `kb/task/TK-1125/build-or-leave.md` @ 45ca0dee1 with its tables and `looks/src/buildleave/`; CI of that SHA: GC and Quality green. Own count: `kb/task/TK-1125/build-or-leave-critic/` (`prep.py` marks every stored lot from funding rows, minute bars and `metrics` files by its own code; `a1` - `a11` are the tables, outputs beside them; the marked lots: srv `/data/tk1125/bol-critic/*.pkl`). Days: 2 February - 31 July and 2 October - 18 December 2026. Pairs of numbers are these two ranges. $ / fall = one 500 $ deposit a grid, the largest fall of closed $.

**Verdict: FIX (10 texts). The numbers are right, three readings are not.**
1. **His mechanism is in the price.** Up-breakouts with open interest up give back less than those with it down: 0.547 against 0.640 and 0.550 against 0.701 of the stick at 60 min, both bands off 0. The page says the price does not follow.
2. **«шорт на стоячих не выйдет» holds outside the list.** Still coins, long less short: +0.53 R [+0.23, +0.80] and +1.02 [+0.58, +1.51]. On the live list it does not: -0.09 and +0.35, both bands over 0.
3. **«прет перехаями» has a mark, and the page did not try it:** the hours of the last 72 in which the coin renewed its 24 h high.

**Best working variant: no short on a coin that renewed its 24 h high in 16 or more of the last 72 hours.** Known at the send.

| live list, $ / fall, risk / reward | February - July | October - December |
|---|---|---|
| as is | 2 102 / 68.1, 1.57 | 895 / 52.4, 1.53 |
| no such short | 2 066 / 66.6, 1.61 | 899 / 39.8, 1.62 |
| such shorts at half size | 2 085 / 66.6, 1.61 | 897 / 46.0, 1.61 |
| list + longs outside on still coins, as is | 3 313 / 64.6, 1.58 | 1 182 / 53.7, 1.57 |
| the same, no such short | 3 278 / 63.2, 1.62 | 1 187 / 40.6, 1.65 |

It costs 36 $ and gives 5, and takes the fall down 1.5 and 12.6. **Caveat: the October - December fall is one coin on one day** (IRYSUSDT, 23 - 24 October); without it 41.0 goes to 39.1. The threshold was picked after seeing 26 marks.

Scope vs owner words: his funding, build / exit and still-coin words each have a table; «прет перехаями» was read as funding, price growth and kept sticks, not as renewed highs; «просадка и риск ревард» is missing from the page (`t7d_book.tsv` holds the fall, the page dropped it; risk / reward is nowhere).
Speed first: stored lots only, no engine run, no lock, `nice`. Marks 45 s and 95 s, tables under about two minutes each, the ranges side by side.
Drop basis: 9 conditions, 0 checked as detectors, 1 only label (the fine step: list and outside both shown), 8 reject (5 % size, the 5-minute merge, LYNUSDT, one broken lot, the first day of a range, no minute bars: 7 874 rows, untold stamps in the early days: 8 files, the 500 $ deposit). The page has no such section.
False positive: live's ten best trades hold 17 and 30 % of its $, the best 30 days 31 and 52 %, the last quarter 26 and 20 %. The lever's gain in $ is noise: -36 [-182, +112] and +5 [-83, +108]; its fall rests on one coin in October - December; outside the list the mark does not repeat (R +0.09 [-0.21, +0.35] and +0.09 [-0.32, +0.40]).
False negative: «no climbing mark is worth a row» drops the mark above; «no book row adds $» hides that no short at falling funding takes the fall from 52.4 to 40.0 on October - December, and from 68.1 to 86.0 on February - July.

## 1. The object: funding

- **Known at the send: yes.** The last settled Binance rate from before the stick's minute, not older than 8 hours. It is there for 99.4 and 99.2 % of the sticks. Not read: the rate now forming, which the mark-price stream shows; the settled one can be hours behind it.
- Payment: 8 lots of 17 514 stood over a funding stamp, 0.0 $.
- **«предельный» was not read apart.** The page stops at a day's sum of -1 %. At -5 % and under:

| 24 h sum at or under -5 % against 0 - 0.1 % | February - July | October - December |
|---|---|---|
| share of coin-days / of sticks | 0.18 % / 7.1 % | 0.17 % / 3.2 % |
| rises a coin-day | 4.92 against 0.07 | 2.64 against 0.09 |
| rises of 10 % and more a coin-day | 1.23 against 0.013 | 0.52 against 0.020 |
| 90th percentile of a rise, % | 13.7 against 12.7 | 11.5 against 13.4 |
| given back in 60 min, rises | 0.72 against 0.53 | 1.32 against 0.48 |
| given back in 60 min, falls | 0.19 against 0.40 | 0.00 against 0.49 |
| shorts on the list | 242 lots, +150 $, R +0.50 [+0.15, +1.01] | 24 lots, +10 $, +0.32 [-1.20, +1.84] |
| longs on the list | 242 lots, +149 $, R +0.49 [-0.09, +0.96] | 20 lots, -18 $, -0.74 [-1.11, +0.16] |

- So the tail has **many sticks, not further ones**; rises come back, falls go on. 19 and 4 coin-days of shorts: a lead, not a rule. The coin-day's state is taken at midnight, the stick's at the stick.
- **Longer is not only negative funding.** Rises at a sum above +1 % last 25.3 s on February - July (23.8 at -1 % and under), but 17.9 against 26.4 on October - December. A hot coin of any sign was not held apart from negative funding.
- A positive extreme is the one funding state that loses: shorts above +1 %, every contract, -103 $ on 160 lots and -35 $ on 154.

## 2. Build against exit

- Open interest was read over the stick on 12 211 and 5 231 lots; over the 24 hours before on 12 076 and 5 231 (mine). It counts contracts, not who opens them. The same `metrics` files carry the taker buy / sell ratio and were not read for it. «The up-breakout is a build» is 59 against 41 %.
- **Price after a breakout, OI fell less OI rose, share given back:**

| | 60 min | 240 min |
|---|---|---|
| rises | +0.093 [+0.031, +0.143] / +0.150 [+0.043, +0.244] | +0.115 [+0.030, +0.179] / +0.184 [+0.068, +0.288] |
| rises on still coins | +0.108 [+0.051, +0.170] / +0.087 [+0.005, +0.165] | +0.108 [+0.030, +0.181] / +0.149 [+0.048, +0.249] |
| falls | +0.137 [+0.056, +0.220] / -0.009 [-0.086, +0.107] | +0.176 [+0.044, +0.284] / +0.016 [-0.134, +0.243] |

  All of it as he says for rises on both ranges, for falls on February - July. The stamp comes up to 5 minutes after the stick: it is a mark for holding, not for the send.
- **Up-breakouts come back more than down ones** at 60 min on February - July only (-0.082 [-0.113, -0.040]; -0.016 [-0.082, +0.047] to 18 December), at 240 min on both (-0.130, -0.138). Inside the range the gap is larger (-0.404, -0.296), so it belongs to the side, not to the breakout. The tip decides what is a breakout, so that mark is not known at the send.
- **Long less short, R, order already beyond the 4 h extreme, still coin (range under 10 %):**

| | February - July | October - December |
|---|---|---|
| list | +0.70 (300 lots) less +0.69 (502) = +0.01 [-0.36, +0.43] | +0.57 (81) less +0.29 (196) = +0.28 [-0.51, +1.27] |
| outside | +0.76 (1 170) less +0.22 (599) = +0.54 [+0.26, +0.83] | +0.56 (377) less -0.54 (252) = +1.10 [+0.57, +1.64] |

  The set already uses it (longs outside on still coins, no shorts there). Moving coins outside show no gap (-0.24, -0.18).
- OI over the 4 hours before, longs of the list: down +0.51 and +0.88, up +0.25 and +0.51. Half size where it was up: 1 668 / 55.3 and 697 / 37.1. It takes the fall and the $ together.

## 3. SIRENUSDT and the coins that go up by new highs

- **SIRENUSDT itself does not lose:** its shorts on the list make +32 $ a grid (224 lots, February - July), none on the list later. Outside it is one blow, 13 October, -36 $. Its highs were renewed in 1 - 13 of 72 hours at the list's shorts, so the mark names others there (its 36 lots outside on February - July, most at 15 - 18 hours, make +25 $): RAVEUSDT, POWERUSDT, BULLAUSDT, BTWUSDT, IRYSUSDT.
- **Shorts of the list by hours of 72 with a new 24 h high:** 0 - 15: R +0.46 and +0.45; 16 and more: +0.07 and -0.02. Difference +0.38 [+0.08, +0.70] and +0.47 [-0.09, +0.84].
- 20 and more: -14 $ (180 lots) and -37 $ (109 lots), SIRENUSDT not in it. **By the page's own R6 that is a mark worth a row.** 22 and 24 hours: -53 / -46 and -60 / -19.
- Against as many short coin-days refused at random (60 draws), the refusal at 16 keeps more $ than 100 and 92 % of them and has the lower fall in 85 and 95 %.
- Longs on such coins do not lose on the list (20 and more: +54 and +168 $).
- The other marks as levers: funding at or under -0.1 % refused gives 1 824 / 96.8 and 865 / 41.3; price up 50 % in 72 h 1 886 / 67.0 and 727 / 52.1. Neither lowers the fall cheaply on both.

## 4. The numbers

- **Reproduced exactly from the stored lots:** 12 283 and 5 231 lots; 4 440 and 1 624 on the list; 2 102 / 68.1 and 895 / 52.4; without the three best coins 1 579 / 94.0 and 536 / 46.8; no short at falling funding 1 836 / 86.0 and 884 / 40.0.
- **Days:** the stick tables run to 25 December, outside the days given here. To 18 December: 11 625 sticks, not 12 228. No sign changes.
- Cells: 2 343 on the page; here 26 marks refused and halved on both ranges, 9 thresholds of the chosen one, about 200 bins.

**The funding rows with their fall:**

| live, $ / fall, risk / reward | February - July | October - December |
|---|---|---|
| as is | 2 102 / 68.1, 1.57 | 895 / 52.4, 1.53 |
| no short where the sum fell 0.2 pp | 1 836 / 86.0, 1.57 | 884 / 40.0, 1.54 |
| no lot at all where the sum fell and OI rose over 24 h | 2 032 / 75.3, 1.57 | 896 / 40.3, 1.55 |

«набор отрицательного фандоса» read as both at once: R +0.11 (414 lots) and -0.02 (92) on the list against +0.41 and +0.50 for the rest; the differences +0.30 [-0.10, +0.75] and +0.52 [-0.16, +1.18]. Outside the list the shorts there earn (+307 $ on 386 lots, +5 on 72).

## 5. The old post-only rule (H-621)

- **Stand whatever H-621 gives:** all stick tables (1, 2, the sticks of 7). They hold no order.
- An order was refused once or more in 1 - 6 % of cases on February - July and 0 - 12 % on October - December. At a sum of -1 % and under, shorts: 4.5 against 2.3 % at 0 - 0.1, then 2.8 against 4.7. The extreme is not hit harder in one direction.
- **Could turn:** every row whose gap is under the 8 and 21 % that rule moved elsewhere: «no row adds $» (-13 and -1 %), the R of shorts at negative funding (0.12 on October - December), and my lever (-2 and +0.4 % in $). The refused sends are those where the stick still flies, which is where a coin that goes up by new highs would hurt.
- **Not likely to turn:** long less short on still coins outside the list.

## Development

What works: a coin's habit of renewing its high separates the shorts of the list; open interest separates breakouts that hold from those that come back. Next, in this order:
1. **The new-high count on H-621's lots,** thresholds 14 - 20 as one row, no other mark; read fall and risk / reward first. Then shorts at half size, the milder form.
2. **The extreme apart, -5 % a day and under:** the short held longer (rises give back 0.72 and 1.32 in an hour), the long not taken. Few coin-days: count first what other exchanges and earlier days hold.
3. **Open interest as a hold mark:** the exchange answers it on request within seconds. After an up-breakout with it falling, the short may be held; with it rising, taken off early.
4. **Who builds:** open interest up with the taker ratio beside it, from the same files.
5. Outsiders kept: half size where OI rose over 4 h (the lowest falls here, 55 and 37, at a fifth of the $); no lot where funding falls and OI rises.
The Binance-spot gap the page names next was found after the numbers in one of many cells; it ranks below these.

## FIX (`kb/task/TK-1125/build-or-leave.md` @ 45ca0dee1)

1. `:12`, `:62` -> cut the sticks at 18 December, or say beside the count that 603 of the 12 228 are from 19 - 25 December.
2. `:73` -> «At 60 min on February - July only; at 240 min on both (-0.13, -0.14). Inside the range the same gap is larger, so it is the side, not the breakout.»
3. `:83` «but the price after them does not follow» -> «and the price follows for rises: with open interest up they give back 0.55 / 0.55, with it down 0.64 / 0.70 (critic)»; «is a build» -> «is a build in 59 of 100».
4. `:109` -> read the table: outside the list, still and beyond, long less short +0.54 and +1.10, bands off 0; on the list no difference. His words on still coins hold there.
5. `:111`, `:112` -> «None of these 15 marks. Hours with a new 24 h high in the last 72 were not among them: at 20 and more the refused shorts lose 14 and 37 $ (critic, picked after the numbers).»
6. `:117`, `:127` -> put first: «Far more sticks»; add the tail at -5 % a day from section 1 here, with its lots and $.
7. `:133` - `:142` -> add the fall and risk / reward to every row, and the sentence: «no short at falling funding lowers the fall on October - December (52 to 40) and raises it on February - July (68 to 86).»
8. `:131` -> add: «On the list's lots with funding falling and open interest up over 24 h: R +0.11 and -0.02 against +0.41 and +0.50; bands over 0.»
9. After `:157` -> add a «Drop basis» section (the 9 conditions above) and the line: «Lots stand on the old post-only rule; the stick tables do not.»
10. `:148`, `:149` and the card `kb/task/TK-1125.md:17` -> bring in line with 2 - 5; next step = the new-high count on H-621's lots.

**FIX, 10 texts.**

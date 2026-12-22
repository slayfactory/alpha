# TK-1125 reading of the bare spec, PS-1471 (22.12.2026)

The critic's ten edits are in (`docs/research/reviews/tk1125-critic-2026-12-22-spec-v6-reading.md`). Protocol `spec-v6-prereg.md`. $ at the real order book, four grids / 4, 1 Oct – 18 Dec 2026 (days seen hundreds of times); […] = band of 3-day blocks, «wide» = the widened one. B = the blow entry (1 % risk, one 500 $ deposit); A = the ladder, `1×500` = its first limit on one deposit, `ladder` = every limit 500 $. Tables: srv `/data/tk1125/spec6/read/`, `walk.tsv`.

## Gates
(a) Rows 0 and 1 equal the stored rows 167 and 4350 on all four grids: 397 and 3 884 / 3 958 / 4 020 / 3 949 lots, 0 differ. (b) 17 cells a grid, rc 0. (c) Unknown books ≤ 2.4 % a cell. (d) Real loss at the awake stop: X10 mean 0.89 % (L) and 0.86 % (S) of a lot, worst 9.9 %; X15 3.25 and 2.62 %, worst 10.6 %. Positions of two lots: 3 – 14 a cell.

## Main questions

| | long | short | label |
|---|---|---|---|
| 1. bare B − B (X13) | +256 [−219..1 071], 2.8 SE 1 019 | −235 [−534..−18], 2.8 SE 371 | these days cannot answer, on both sides; the shorts' band below 0 is a hint beside it |
| 2. bare A − A (X12), ladder | +1 390 [−1 647..4 160], 2.8 SE 4 240 | +589 [−1 944..2 869], 3 429 | these days cannot answer |

- **Shorts of B:** the hint comes from the minute between blows (X5 −146 [−399..20], months −90 −23 −32), the second MACD for the order a little (X7 −62 [−169..33]), 20 coins nothing. The 79 shorts added by the shorter clock lost 27 $; the other 116 $ are 8.5 old trades a grid that vanish, because an earlier blow takes their place in the count. The minute stays as it is, not proven. For longs the same change stands at +391 [−85..1 246]; one coin (IRYSUSDT) gives 328 of the 361 $.
- **The range gate of A: these days cannot say:** without it 5 771 positions instead of 1 682, +6 089 $ against +4 059 (ladder), +1 883 against +1 109 (`1×500`), 2.8 SE 6 384. The risk of one position is the same: 2.72 % of positions end at −3 % and worse without the gate, 2.77 % with it; it is 3.4 times the trades at half the money each (0.47 $ a lot against 1.03), drawdown on one deposit 553 against 221. It stays a setting of the reference ladder; no more runs on it while A has no stop.

## The stops

| cell | long | short | together | wins | win / loss | without 10 best | drawdown |
|---|---|---|---|---|---|---|---|
| B, 1 % | −2 [−273..287] | +217 [20..454] | +215 [−184..641] | 38 % | 1.88 | −154 | 235 |
| **X3, a quarter of the blow** | **+88 [−100..305]** | **+313 [134..514]**, wide [34..592] | **+401 [101..745]**, wide [−85..888] | 48 % | 1.55 | +115 | 83 |
| X4, 0.35 of the blow | +42 [−142..230] | +218 [100..352] | +260 [−5..533] | 52 % | 1.24 | +42 | 94 |
| X14, a quarter, bare B | +363 | +178 | +541 [−10..1 407] | | | | |
| X2, his 0.1 % | −179 | −149 | −327 [−540..−129] | 37 % | 1.11 | −515 | 329 |
| X8, his 2/39/15 | −182 | −28 | −210 [−455..31] | 44 % | 1.11 | −433 | 254 |

- **X3**, a stop that scales with the impulse: 386 trades, every month above 0 on both sides (long +26 +4 +59, short +144 +122 +48), win / loss between 1.5 and 1.7 in every month and side, median excursion against us 1.4 %, the drawdown a third of B's. Against B: +186 [−111..490]: not visible. The shorts' widened band is above 0 when it is widened over the 17 cells of this run (half-width 279 $) and crosses 0 (313 − 332) with the factor of the 297 cells of PS-1470. Ratio 1.53 in % of the position, 1.48 in $: on his line, not above it.
  - **What it rests on:** ten best trades 71 % of the $, three coins 59 %, shorts 17 blocks up and 6 down; the longs carry nothing (12 up, 13 down). 140 trades that never went 1 % against us make +1 218 $, all the others lose 813. Not on size: the stop is 1.15 / 1.38 / 1.86 % by quartiles, one in ten above 2.8 %, so it trades **smaller** than B, 324 $ against 471. Not on instant fills: later than 250 ms after the order 327 fills, +351 $.
  - The fraction 0.25 comes from a scan of five fractions on these same days: the run repeats the find, it does not confirm it. Against a fixed 1.5 % and 2 % stop, lot by lot: the same direction four times, not visible once.
- X14 − X13 (one deposit) +305 [48..580], long +109 [−59..281], short +196 [23..390]: above 0 for shorts only → by § 5 the fixed 1 % is not replaced yet.

**The ladder with a stop:** with a stop of 1 % from the mean the ladder gives −1 262 $ [−2 367..−232], win / loss in $ 0.69 (1.18 in % of the position: it adds to the losing ones); with a stop of 3 % +1 789 $ [170..3 475], 0.62 in $; without a working stop +4 059 [1 679..6 158], 0.70 in $, 1.02 in %. Lots with −3 % and worse: 173 (−4 633 $) → 65 (−1 477) at 1 %, 257 (−5 340) at 3 %: a 3 % stop closes more lots at a loss than would have fallen there by themselves. On one deposit (`1×500`): no stop +1 109 [536..1 655], wide [297..1 920], long +777 [467..1 080], short +333 [−57..714], 60 % wins; 1 % −320, 3 % +510 [14..992] (long +482, short +28), both only roughly: the first lot's stop moves with rungs this account does not hold. **No form of the ladder passes the bar of 1 to 1 in money.** By В-368 a rule without a stop is told with its worst trades, not hidden: +1 109 $ on one 500 $ limit, longs +272 +271 +234 by month, 60 % wins, ratio 0.85; 65 trades lost 3 % and more (−1 644 $), 24 lost 5 % and more, the worst 77 $ of 500.

**20 coins instead of 25:** costs A 218 $ of 4 059 ([−435..−52]), B nothing. His number stands; that is its price.

## What follows
1. The base of B stays the 1 % stop, exit 12/104/42, one blow a minute; X3 stands beside it until PS-1472.
2. The next question of B is his pause (`pause-prereg.md`) and the neighbours of X3: 0.15, 0.2, 0.3 of the blow at 12/104/42.
3. The ladder is not offered as a strategy while no stop fits it. A stop that scales with its impulse does not save it (stored first lots, share of the distance to the centre): 0.15 −747 $, 0.25 −838, 0.35 −628, 0.5 −388, 0.75 −131, 1.0 +194 against +850 without one on the same lots; no run needed. What is open: telling a dip from an avalanche at the −1 % touch, 731 touches a grid here, three times those of B.
4. No verdict on the strategy.

# TK-1125 reading of the bare spec, PS-1471 (22.12.2026)

For the critic. Protocol `spec-v6-prereg.md`. $ at the real order book, four grids / 4, 1 Oct – 18 Dec 2026 (days seen hundreds of times); […] = band of 3-day blocks, «wide» = the widened one. B = the blow entry (1 % risk, one 500 $ deposit); A = the ladder, `1×500` = its first limit on one deposit, `ladder` = every limit 500 $. Tables: srv `/data/tk1125/spec6/read/`, `walk.tsv`.

## Gates
(a) Rows 0 and 1 equal the stored rows 167 and 4350 on all four grids: 397 and 3 884 / 3 958 / 4 020 / 3 949 lots, 0 differ. (b) 17 cells a grid, rc 0. (c) Unknown books ≤ 2.4 % a cell. (d) Real loss at the awake stop: X10 mean 0.89 % (L) and 0.86 % (S) of a lot, worst 9.9 %; X15 3.25 and 2.62 %, worst 10.6 %. Positions of two lots: 3 – 14 a cell.

## Main questions

| | long | short | label |
|---|---|---|---|
| 1. bare B − B (X13) | +242 [−265..1 087], 2.8 SE 1 046 | −227 [−495..−25], 2.8 SE 334 | long: these days cannot answer; **short: a removed rule was worth its place** |
| 2. bare A − A (X12), ladder | +1 390 [−1 647..4 160], 2.8 SE 4 240 | +589 [−1 944..2 869], 3 429 | these days cannot answer |

- **Shorts of B:** the minute between blows carries it (X5 −146 [−399..20], months −90 −23 −32), the second MACD for the order a little (X7 −62 [−169..33]), 20 coins nothing. The second blow within a minute is a worse short. For longs the same change stands at +391 [−85..1 246], and 426 of its 361 $ come from one coin (IRYSUSDT).
- **The range gate of A does not pay and does not cost anything one can see:** without it 5 771 positions instead of 1 682, +6 089 $ against +4 059 (ladder), +1 883 against +1 109 (`1×500`), but 3.7 times as many lots with −3 % and worse (700 against 173), drawdown 1 755 against 810, $ a position 1.06 against 2.41, win / loss 0.71 against 0.85. By the registered rule it stays out; by his risk rule it makes A worse.

## The stops

| cell | long | short | together | wins | win / loss | without 10 best | drawdown |
|---|---|---|---|---|---|---|---|
| B, 1 % | −2 [−273..287] | +217 [20..454] | +215 [−184..641] | 38 % | 1.88 | −154 | 235 |
| **X3, a quarter of the blow** | **+88 [−100..305]** | **+313 [134..514]**, wide [34..592] | **+401 [101..745]**, wide [−85..888] | 48 % | 1.55 | +115 | 83 |
| X4, 0.35 of the blow | +42 [−142..230] | +218 [100..352] | +260 [−5..533] | 52 % | 1.24 | +42 | 94 |
| X14, a quarter, bare B | +365 | +128 | +492 [−67..1 378] | 43 % | 1.69 | +60 | 165 |
| X2, his 0.1 % | −179 | −149 | −327 [−540..−129] | 37 % | 1.11 | −515 | 329 |
| X8, his 2/39/15 | −182 | −28 | −210 [−455..31] | 44 % | 1.11 | −433 | 254 |

- **X3 is the best shape so far of what he asked for:** a stop that scales with the impulse, 386 trades, every month above 0 on both sides (long +26 +4 +59, short +144 +122 +48), win / loss between 1.5 and 1.7 in every month and side, median excursion against us 1.4 %, the drawdown a third of B's. Against B: +186 [−111..490]: not visible. The shorts pass the marks of his bar that can be read here (band and wide band above 0, ratio 1.53, +123 without the best 3 coins, neighbour 0.35 of the same sign); not known: the neighbour 0.15 at this exit (−140 at 6/52/21 with a target), and it is the same 209 trades as before; AGTUSDT gives a third.
- X14 − X13 +264 [−3..544], long +140 [−33..307], short +124 [−102..351]: the same direction, no band above 0 on both sides → by § 5 the fixed 1 % is not replaced yet.

**The ladder with a stop:** со стопом 1 % от средней лестница даёт −1 262 $ [−2 367..−232], win / loss 0.69; со стопом 3 % +1 789 $ [170..3 475], 0.62 in $; без рабочего стопа +4 059 [1 679..6 158], 0.70. Lots with −3 % and worse: 173 (−4 633 $) → 65 (−1 477) at 1 %, 257 (−5 340) at 3 %: a 3 % stop closes more lots at a loss than would have fallen there by themselves. On one deposit (`1×500`): no stop +1 109 [536..1 655], wide [297..1 920], long +777 [467..1 080], short +333 [−57..714], 60 % wins; 1 % −320, 3 % +510 [14..992] (long +482, short +28), both only roughly: the first lot's stop moves with rungs this account does not hold. **Ни один вариант лестницы не проходит планку 1 к 1.** The money is real by band and month (longs +272 +271 +234), the form is what he calls a hack: small wins against rare large losses.

**20 coins instead of 25:** costs A 218 $ of 4 059 ([−435..−52]), B nothing. His number stands; that is its price.

## What follows
1. The base of B: stop a quarter of the blow, exit 12/104/42, one blow a minute, the order's own MACD harmless and out for simplicity only if shorts keep it (−62).
2. The next question of B is his pause (`pause-prereg.md`) and the neighbours of X3: 0.15, 0.2, 0.3 of the blow at 12/104/42.
3. The ladder is not offered as a strategy while no stop fits it; what remains open is a stop that scales with its impulse, as X3 does, instead of a level.
4. No verdict on the strategy.

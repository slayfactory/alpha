# TK-1125: the fine step and the ten minutes before the blow, on the lots of the live entry (PS-1509, H-504)

**Carries over to the live order, on seen days: a lot on a blow under the border makes 0.43 R more than one over it (0.66 R against 0.23 R), p 0.0057; on the part that is no copy 0.49 R (p 0.016). Beside it, by the protocol: an effect of 0.29 R gives p < 0.05 in only 42 - 46 % of draws, and a mark without meaning chosen by the pool passes in 8 - 11 % (critic's counts).**

Owner: «проверь еще с ебаным шагом цены монеты» · «отделить / падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом».

The word is not «Кандидат» and the mark does not enter the engine: these are the days that found it. One test; behind it 20 looks inside the fine step, 20 outside, three borders, the split by side and by 5 %.

## Object and reader
- Lots of cell 1504 (5 % blow, 4 ms, four grids), 1 Oct - 18 Dec 2026, LYNUSDT out; exit at the own-side price (`walk.tsv` `own_px`), 0.014 % / 0.035 %. R = net $ of the lot / 5 $.
- Fine step: the exchange's step of the day over the price of the order < 0.01 %. Under / over: range of the ten minutes up to `ref` below / from 14.6 %.
- Reader: `alpha-wickentry book meta calm` (`src/wickentry/book/meta/calm.rs`); srv `/data/tk1125/meta/calm/`. No engine run, 131 s on 3 threads.
- Unknown exits (53 of 5 271 lots, 18 of them fine; the protocol does not say): the model $ less the mean gap of the worst quarter of the walked lots, the critic's rule.

## Gate, before any money
| | critic (protocol) | this reader |
|---|---|---|
| fine blows / lots | 413 / 1 632 | 413 / 1 632 |
| coins | 52 | 54 |
| blows that are no copy | 301 | 300 |

- The gap: the critic's counts divide the step by the price at `ref`, the protocol by the price of the order. By the price at `ref` this reader gives 52 coins and 301 too; 28 blows (112 lots) change class.
- Feature 6 equals the stored value on all 259 blows whose `ref` is the same print as in the pool (72 more share the second but not the print: 5 % mark against 4 %). The price at `ref` equals the order's `ref_price` on every blow.
- 2 blows (8 lots) without ten minutes of prints are out: 411 blows, 1 624 lots in MAIN.

## Counts by month (fine step, cell 1504)
| month | side | under: lots / blows / coins / days | over: lots / blows / coins / days |
|---|---|---|---|
| Oct | rises | 328 / 82 / 21 / 24 | 158 / 40 / 10 / 12 |
| Oct | falls | 213 / 54 / 19 / 23 | 166 / 42 / 11 / 17 |
| Nov | rises | 178 / 45 / 13 / 20 | 50 / 13 / 6 / 8 |
| Nov | falls | 79 / 20 / 9 / 12 | 32 / 8 / 4 / 5 |
| Dec | rises | 226 / 58 / 13 / 18 | 64 / 16 / 3 / 7 |
| Dec | falls | 78 / 20 / 13 / 8 | 52 / 13 / 7 / 7 |

## MAIN and what stands beside it (cell 1504, R a lot, under less over)
| look | difference | 95 % by 3-day blocks | by coins | p |
|---|---|---|---|---|
| **MAIN** | **+0.43** | 0.10 .. 0.81 | 0.04 .. 0.83 | 0.0057 |
| no copy | +0.49 | 0.08 .. 1.02 | 0.05 .. 1.04 | 0.016 |
| rises (one SE 0.25) | +0.67 | 0.10 .. 1.12 | 0.08 .. 1.13 | |
| falls (one SE 0.34) | +0.25 | -0.32 .. 0.99 | -0.31 .. 0.95 | |
| without AGTUSDT (the coin that lowers it most) | +0.36 | -0.03 .. 0.78 | -0.03 .. 0.83 | 0.023 |
| the walk's own price | +0.43 | 0.10 .. 0.81 | 0.05 .. 0.82 | 0.0047 |
| ten minutes ending 10 s before `ref` | +0.44 | 0.09 .. 0.90 | 0.00 .. 0.91 | 0.0045 |
| «no other 4 % blow of the coin in ten minutes» | +0.43 | 0.11 .. 0.80 | 0.03 .. 0.83 | 0.0087 |
| border 10 / 12 / 17 / 20 (after the word) | +0.31 / +0.37 / +0.47 / +0.47 | | | 0.027 / 0.013 / 0.003 / 0.005 |
| coarse step | -0.13 | -0.47 .. 0.09 | -0.35 .. 0.08 | 0.87 |

- The side rows carry no word (protocol).
- **The caveat that changes the reading: the neighbour delays are weaker.** Cell 1522 (2 ms) +0.29 R, p 0.050, no copy +0.15 (p 0.28); cell 1528 (8 ms) +0.23 R, p 0.077, no copy +0.18 (p 0.19). Rises keep it on both (+0.52, +0.58), falls do not (+0.04, -0.17). The word is by 1504, the delay of the live order.
- The slow-blow doubt (a blow counting its own start) does not explain it: the window ending 10 s earlier gives the same.

## Money on one 500 $ deposit (fine step; a blow is a trade, four grids / 4)
| cell, set | trades | profit $ | largest drawdown $ | profit at drawdown 50 $ | profit factor | won % | Oct / Nov / Dec $ |
|---|---|---|---|---|---|---|---|
| 1504 all | 411 | 1 053 | 45 | 1 162 | 2.10 | 57 | 651 / 273 / 129 |
| 1504 under | 279 | 903 | 32 | 1 398 | 2.65 | 63 | 505 / 284 / 115 |
| 1504 over | 132 | 150 | 75 | 100 | 1.37 | 44 | 146 / -10 / 14 |
| 1522 all / under / over | 462 / 317 / 145 | 1 538 / 1 200 / 338 | 39 / 29 / 64 | 1 987 / 2 097 / 262 | 2.60 / 3.17 / 1.83 | 60 / 64 / 51 | |
| 1528 all / under / over | 368 / 239 / 129 | 600 / 482 / 118 | 50 / 39 / 62 | 605 / 611 / 95 | 1.63 / 1.88 / 1.29 | 51 / 55 / 44 | |

- Leaving the over-border blows out gives up 150 $ of 1 053 and takes the drawdown from 45 to 32 $.
- Over the border the rises lose (-38 $ on 69 trades), the falls earn (188 $ on 63).
- Coarse step, cell 1504: 931 trades, 397 $, drawdown 168 $; its sign by the mark is the other way round, as in the pool.
- All metrics (Sharpe, worst trade, MAE, MFE, weeks under zero, long / short, without the best coin) by step, side and set: `macd-exit/calm-tables.tsv`; tests: `calm-test.tsv`; counts: `calm-months.tsv`, `calm-gate.tsv`, `calm-unknown.tsv`.

## Thesis
Not refuted on these days: the lots over the border earn less in R, and the difference does not stand in one coin (without the best one +0.36, the band touches zero). The reason (a push through a hole in the book against a step of a move) was not tested.

## Not checked
Days after 18 December and before October; anything about the book; a second reader of these numbers (the fine-step total agrees with H-501's 1 040 $ on 402 trades: 1 053 $ on 411).

## Next
1. The same mark, border frozen, registered for days from 19 December: only they can prove it (0.29 R needs about 880 blows, critic's model).
2. Carry «the coin's first 4 % blow in ten minutes» beside it: the same difference here, and the robot knows it from its own blows.
3. The falls and the neighbour delays say the effect is firm on rises only; do not split the robot by side on this.

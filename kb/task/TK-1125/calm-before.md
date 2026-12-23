# TK-1125: the fine step and the ten minutes before the blow, on the lots of the live entry (PS-1509, H-504)

**Carries over to the live order, on seen days: a lot on a blow under the border makes 0.42 R more than one over it (0.64 R against 0.22 R), p 0.006, on the part that is no copy 0.47 R (p 0.017), while an effect of 0.29 R gives p < 0.05 in only 42 - 46 % of draws and a mark without meaning chosen by the pool passes in 8 - 11 % (critic's counts).**

Owner: «проверь еще с ебаным шагом цены монеты» · «отделить / падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом».

The word is not «Кандидат» and the mark does not enter the engine: these are the days that found it. One test; behind it 20 looks inside the fine step, 20 outside, three borders, the split by side and by 5 %.

Repaired after the verifier (`docs/research/reviews/tk1125-verifier-2026-12-23-calm-before.md` on `t3/tk1125-all-coins-verify`): the 500 $ limit in the money rows, the step of the day before as the main row, the words on the sides.

## Object and reader
- Lots of cell 1504 (5 % blow, 4 ms, four grids), 1 Oct - 18 Dec 2026, LYNUSDT out; exit at the own-side price (`walk.tsv` `own_px`), 0.014 % / 0.035 %. R = net $ of the lot / 5 $.
- **Fine step: the exchange's step of the day BEFORE the blow** (1 October: its own) over the price of the order < 0.01 %; the robot can know it. PS-1509 wrote the day's own step: it stands beside and gives the same word. Under / over: range of the ten minutes up to `ref` below / from 14.6 %.
- Reader: `alpha-wickentry book meta calm` (`src/wickentry/book/meta/calm.rs`); srv `/data/tk1125/meta/calm2/`. No engine run.
- Money rows: one 500 $ deposit a grid, a lot taken only while its whole size fits, first come by fill time; mean of the four grids. The tests in R take every lot.
- Unknown exits (53 of 5 271 lots, 18 of them fine; the protocol does not say): the model $ less the mean gap of the worst quarter of the walked lots, the critic's rule.

## Gate, before any money
| | critic (protocol) | day's own step | day before (main) |
|---|---|---|---|
| fine blows / lots | 413 / 1 632 | 413 / 1 632 | 418 / 1 652 |
| coins | 52 | 54 | 53 |
| blows that are no copy | 301 | 300 | 305 |

- The gap to the critic: his counts divide the step by the price at `ref`, the protocol by the price of the order. By the price at `ref` this reader gives 52 coins and 301 too; 28 blows (112 lots) change class.
- Feature 6 equals the stored value on all blows whose `ref` is the same print as in the pool (262 of them; 73 more share the second but not the print: 5 % mark against 4 %). The price at `ref` equals the order's `ref_price` on every blow.
- 2 blows (8 lots) without ten minutes of prints are out: 416 blows, 1 644 lots in MAIN.

## Counts by month (fine step of the day before, cell 1504)
| month | side | under: lots / blows / coins / days | over: lots / blows / coins / days |
|---|---|---|---|
| Oct | rises | 332 / 83 / 21 / 25 | 162 / 41 / 10 / 12 |
| Oct | falls | 229 / 58 / 19 / 24 | 166 / 42 / 11 / 17 |
| Nov | rises | 178 / 45 / 13 / 20 | 50 / 13 / 6 / 8 |
| Nov | falls | 79 / 20 / 9 / 12 | 32 / 8 / 4 / 5 |
| Dec | rises | 222 / 57 / 12 / 18 | 64 / 16 / 3 / 7 |
| Dec | falls | 78 / 20 / 13 / 8 | 52 / 13 / 7 / 7 |

## MAIN and what stands beside it (cell 1504, R a lot, under less over)
| look | difference | 95 % by 3-day blocks | by coins | p |
|---|---|---|---|---|
| **MAIN** | **+0.42** | 0.10 .. 0.81 | 0.06 .. 0.85 | 0.0060 |
| no copy | +0.47 | 0.06 .. 1.02 | 0.04 .. 1.00 | 0.017 |
| MAIN / no copy, the day's own step | +0.43 / +0.49 | | | 0.0057 / 0.016 |
| rises (one SE 0.26) | +0.68 | 0.11 .. 1.13 | 0.09 .. 1.15 | |
| falls (one SE 0.37) | +0.21 | -0.41 .. 0.99 | -0.35 .. 0.92 | |
| without AINUSDT (the coin that lowers it most) | +0.36 | 0.04 .. 0.72 | -0.01 .. 0.78 | 0.017 |
| the walk's own price | +0.43 | 0.10 .. 0.81 | 0.07 .. 0.85 | 0.0045 |
| ten minutes ending 10 s before `ref` | +0.44 | 0.09 .. 0.90 | 0.04 .. 0.93 | 0.0047 |
| «no other 4 % blow of the coin in ten minutes» | +0.40 | 0.08 .. 0.79 | 0.04 .. 0.79 | 0.012 |
| border 10 / 12 / 17 / 20 (after the word) | +0.30 / +0.36 / +0.46 / +0.47 | | | 0.026 / 0.013 / 0.003 / 0.003 |
| coarse step | -0.13 | -0.48 .. 0.09 | -0.35 .. 0.08 | 0.87 |

- The side rows carry no word (protocol). **By side nothing can be said; the pool leaned to falls, the live order leans to rises.**
- **The caveat that changes the reading: the neighbour delays are weaker.** Cell 1522 (2 ms) +0.30 R, p 0.041, no copy +0.14 (p 0.29); cell 1528 (8 ms) +0.24 R, p 0.059, no copy +0.19 (p 0.18). The word is by 1504, the delay of the live order.
- The slow-blow doubt (a blow counting its own start) does not explain it: the window ending 10 s earlier gives the same.

## Money on one 500 $ deposit (fine step of the day before; a blow is a trade)
| cell 1504 | trades | profit $ | largest drawdown $ | profit at drawdown 50 $ | profit factor | won % | Oct / Nov / Dec $ |
|---|---|---|---|---|---|---|---|
| all | 409 | 984 | 52 | 939 | 2.02 | 57 | 599 / 277 / 108 |
| under | 280 | 875 | 37 | 1 189 | 2.58 | 63 | 485 / 288 / 102 |
| over | 132 | 117 | 75 | 78 | 1.28 | 43 | 114 / -10 / 14 |
| all, the day's own step | 405 | 1 023 | 42 | 1 215 | 2.07 | 57 | 638 / 277 / 108 |
| under, own step | 276 | 880 | 37 | 1 197 | 2.62 | 63 | 491 / 288 / 102 |
| over, own step | 132 | 150 | 75 | 100 | 1.36 | 44 | 146 / -10 / 14 |

| neighbour cells, all / under / over | trades | profit $ | drawdown $ | at drawdown 50 $ | profit factor |
|---|---|---|---|---|---|
| 1522 | 460 / 320 / 144 | 1 501 / 1 208 / 307 | 42 / 29 / 64 | 1 809 / 2 110 / 238 | 2.55 / 3.17 / 1.74 |
| 1528 | 367 / 241 / 129 | 562 / 486 / 85 | 49 / 37 / 62 | 570 / 649 / 69 | 1.59 / 1.89 / 1.21 |

- **No gain at an equal drawdown is shown.** By the day before the books under the border stand better at 50 $ of drawdown (1 189 against 939), by the day's own step they do not (1 197 against 1 215): the comparison turns on a few lots. What is better by both is the trade: profit factor 2.58 against 2.02 (2.62 against 2.07).
- The limit refuses 27 lots of 1 644 in four grids.
- Over the border the rises lose (-44 $ on 70 trades), the falls earn (188 $ on 63).
- Coarse step, cell 1504: 788 trades, 358 $, drawdown 168 $; its sign by the mark is the other way round, as in the pool.
- All metrics (Sharpe, worst trade, MAE, MFE, weeks under zero, long / short, without the best coin) by step, side and set: `macd-exit/calm-tables.tsv`; tests: `calm-test.tsv`; counts: `calm-months.tsv`, `calm-gate.tsv`, `calm-unknown.tsv`.

## Thesis
Not refuted on these days: the lots over the border earn less in R, and the difference does not stand in one coin (without the one that lowers it most +0.36). The reason (a push through a hole in the book against a step of a move) was not tested.

## Not checked
Days after 18 December and before October; anything about the book; MAE, MFE, Sharpe and weeks by a second reader (the verifier recounted MAIN, the gate and the money at the limit).

## Next
1. The same mark, border frozen, registered for days from 19 December: only they can prove it (0.29 R needs about 880 blows, critic's model).
2. Carry «the coin's first 4 % blow in ten minutes» beside it: nearly the same difference here, and the robot knows it from its own blows.
3. Do not split the robot by side on this.

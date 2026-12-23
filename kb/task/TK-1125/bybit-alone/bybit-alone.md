# Bybit's own blows only: its lots where Binance was silent (TK-1125, H-527 / PS-1530, a look)

**By the page's reading rule: a row, no word.** On the 49 days beside November the mean R of the fine step is +0.238 [-0.020 .. +0.580] (not over zero with its band), and 500 $ on each exchange at Binance's drawdown is 126.7 % against 144.7 % of Binance alone.

Owner, 23.12.2026: «да ищем взлом везде где можно, но не там где не можем доказать» · «Проверь спеку, нагенерь гипотез и погнали».

## The rule as counted

A lot of the stored run of H-511 stage 2 (cell 1504, Bybit's tape, 1 October - 18 December 2026, seen; four grids / 4) is taken only if Binance had no blow of the rule (5 %, same coin and side) from 60 s to 60 ms before Bybit's send. The taken set is replayed on one 500 $ deposit a grid. No engine run.

- Send = the arrival of the entry order less its 4 ms flight (`t_order_ms - 4`).
- Binance's blows = the stored `thin-window/run-db/p*/blow-orders.tsv` (filled or not; the same on the four grids). It holds the blows of the coins the selector had armed; the check below reads Binance's tape without the selector.
- No clock correction between the exchanges (the daily one of stage 2 had a median of 2 ms).
- Look-ahead violations (a refusing blow younger than 60 ms at the send): **0**. Every decision reads only blows at or before `send - 60 ms`.
- Lots refused: 1 118 of 3 332 (four grids). The quiet time after a refused lot stays as the engine had it.
- Price = Bybit's book at the exit (the headline of stage 2). The stage-2 rows reproduce: fine +0.152 [-0.001 .. +0.367], 296.5 lots.

## Fine step and every contract (500 $ a grid)

| set | lots | mean R [band] | $ (%) | drawdown $ (%) | Sharpe | won % | win / loss | worst $ | MFE / MAE % | long / short $ |
|---|---|---|---|---|---|---|---|---|---|---|
| fine, 79 days | 187.75 | +0.258 [+0.039 .. +0.527] | 242 (48) | 93 (19) | 4.16 | 47.8 | 1.56 | -24.5 | 2.88 / -1.46 | 117 / 125 |
| **fine, 49 days** | 138.75 | **+0.238 [-0.020 .. +0.580]** | 165 (33) | 93 (19) | 3.80 | 48.7 | 1.44 | -24.5 | 2.84 / -1.49 | 129 / 36 |
| every, 79 days | 553.5 (542.75 trades) | +0.126 [-0.023 .. +0.300] | 356 (71) | 157 (31) | 3.17 | 45.5 | 1.45 | -24.5 | 2.63 / -1.52 | 185 / 172 |
| every, 49 days | 362.25 (355.5 trades) | +0.127 [-0.055 .. +0.348] | 242 (48) | 157 (31) | 3.08 | 45.9 | 1.43 | -24.5 | 2.60 / -1.55 | 122 / 120 |
| refused: fine, 79 days | 108.75 | -0.029 [-0.226 .. +0.201] | -16 (-3) | 74 (15) | -0.40 | 45.1 | 1.16 | -14.0 | 2.44 / -1.53 | 28 / -44 |
| refused: every, 79 days | 279.5 | -0.062 [-0.236 .. +0.167] | -76 (-15) | 213 (43) | -1.08 | 42.1 | 1.25 | -17.9 | 2.36 / -1.55 | -3 / -73 |

On the 49 days the refused lots are +0.070 [-0.055 .. +0.344] (88.25 lots); taken less refused +0.168 [-0.204 .. +0.552]: the mark is not told apart from no mark there. With every Bybit lot the pair makes 121.9 % at Binance's drawdown, with the mark 126.7 %.

Months, fine: October +0.341 [-0.186 .. +0.883] (67.75 lots, 115 $), November +0.312 [+0.003 .. +0.731] (49, 77 $), December 1-18 +0.140 [+0.011 .. +0.422] (71, 50 $).

## Beside Binance

| book | set | $ | % | drawdown % | Sharpe | worst day % | % at Binance's drawdown |
|---|---|---|---|---|---|---|---|
| fine, 49 days | Binance alone, 500 $ | 723 | 144.7 | 10.5 | 11.41 | -7.1 | **144.7** |
| fine, 49 days | Bybit alone, 500 $ | 165 | 33.0 | 18.5 | 3.80 | -5.7 | 18.7 |
| fine, 49 days | 500 $ on each | 888 | 88.9 | 7.4 | 10.99 | -4.2 | **126.7** |
| fine, 79 days | Binance alone, 500 $ | 1001 | 200.1 | 10.5 | 10.53 | -7.1 | 200.1 |
| fine, 79 days | 500 $ on each | 1242 | 124.2 | 7.4 | 10.59 | -4.2 | 177.1 |
| every, 49 days | Binance alone, 500 $ | 945 | 189.0 | 31.2 | 10.80 | -12.2 | 189.0 |
| every, 49 days | 500 $ on each | 1187 | 118.7 | 23.6 | 8.73 | -9.8 | 157.2 |
| every, 79 days | Binance alone, 500 $ | 1334 | 266.9 | 31.2 | 9.97 | -12.2 | 266.9 |
| every, 79 days | 500 $ on each | 1691 | 169.1 | 23.6 | 8.39 | -9.8 | 223.9 |

## What the forward half of the old row had removed

The old row «without a Binance lot within 60 s» (+0.54 on 132.5 fine lots) by what it did, and what the causal rule does with the same lots:

| old row | causal rule | fine lots | mean R | every lots | mean R |
|---|---|---|---|---|---|
| kept it | takes | 100 | +0.613 | 324.5 | +0.501 |
| kept it | refuses (a Binance blow without a lot) | 32.5 | +0.316 | 79.5 | +0.304 |
| removed only by a Binance lot too late to be known (39.75 of the 129.25 entered in the last 60 ms up to the send, 89.5 after it) | takes | 87.75 | -0.147 | 228 | -0.400 |
| removed only by a Binance lot too late to be known (39.75 of the 129.25 entered in the last 60 ms up to the send, 89.5 after it) | refuses | 41.5 | -0.149 | 108 | -0.317 |
| removed by a lot known at the send | takes | 0 | - | 1 | -1.884 |
| removed by a lot known at the send | refuses | 29.5 | -0.301 | 84 | -0.067 |
| lots on both sides | refuses | 5.25 | +0.307 | 8 | -0.189 |

The forward half had removed **129.25 fine lots of -0.148 R** (every contract: 336 of -0.373 R). That removal is what made the old +0.54; the causal rule keeps 87.75 of those lots.

## The other exit prices, the best coin, the way of the news (fine)

| row | 79 days | 49 days |
|---|---|---|
| Bybit's book (headline) | +0.258 [+0.039 .. +0.527] | +0.238 [-0.020 .. +0.580] |
| the last state alone | +0.694 [+0.487 .. +0.977] | +0.708 [+0.447 .. +1.069] |
| the first state after alone | +0.298 [+0.081 .. +0.568] | +0.281 [+0.026 .. +0.620] |
| PS-1513's print rule | +0.474 [+0.246 .. +0.772] | +0.475 [+0.200 .. +0.850] |
| without BTWUSDT (80 $ a grid of the 242 $) | +0.214 [-0.028 .. +0.506] | +0.229 [-0.040 .. +0.600] |
| way of news 0 ms (needs Binance's news at once) | +0.665 [+0.210 .. +1.139], 59 lots | +0.667 [+0.093 .. +1.320], 39 lots |
| way of news 200 ms | +0.243 [+0.052 .. +0.468], 212.75 lots | +0.242 [+0.025 .. +0.520], 160.75 lots |
| of the taken: a Binance blow 0 - 60 ms before the send | +0.071 [-0.200 .. +0.346], 128.75 lots | +0.071 [-0.214 .. +0.371], 99.75 lots |

So «Bybit alone» at 60 ms is mostly not alone on the tape: 128.75 of the 187.75 taken fine lots had a Binance blow within the last 60 ms, and they earn +0.07 R. The 59 lots with no Binance blow at all up to the send carry the row.

## Checks

- **Binance's tape, selector or not** (a 5 % move of the rule's definition in the same window): refuses 1 166 lots against 1 118 by the stored list, none the list refuses is let through. Taken, fine: +0.275 [+0.053 .. +0.547] (79 days), +0.262 [-0.003 .. +0.611] (49 days). The reading does not change.
- **82 lots whose coin has no Binance print there** (PUFFERUSDT, HEIUSDT, PROMPTUSDT, B3USDT, EPICUSDT, MOVRUSDT, PTBUSDT): their files in the tick store end before the lot days (likely delisted; not checked against Binance's list). They count as silent. All are coarse-step lots, so no fine row moves. Every contract without them: +0.098 [-0.040 .. +0.271] on 533 lots (79 days), +0.101 [-0.061 .. +0.313] on 343.75 (49 days).

On the 49 days the largest coin is QUSDT (62 $): without it +0.163 [-0.160 .. +0.551]. 1 - 3 October give 101 of the 165 $ on 12 lots: without them +0.101 [-0.061 .. +0.289].

## Three taken and three refused lots by hand

Grid 0, fine step, the first in time with a Binance blow of the coin and side within 10 minutes; read back from `blow-orders.tsv` and `lots2-4.tsv`. Times are UTC ms.

| coin, side | Bybit blow | Bybit send | Binance blow | send - Binance | taken | R |
|---|---|---|---|---|---|---|
| BTWUSDT long | 1790855711666 | 1790855711667 | 1790855711619 | 48 ms | yes | +2.05 |
| BTWUSDT long | 1790864281377 | 1790864281384 | 1790864281333 | 51 ms | yes | +3.68 |
| BTWUSDT short | 1790949979886 | 1790949979907 | 1790949979848 | 59 ms | yes | +1.68 |
| SAGAUSDT long | 1790961291840 | 1790961293190 | 1790961291764 | 1 426 ms | no | +1.05 |
| BTWUSDT long | 1791055205994 | 1791055206689 | 1791055205953 | 736 ms | no | +0.64 |
| BTWUSDT long | 1791063867777 | 1791063867781 | 1791063867718 | 63 ms | no | -1.06 |

## Files and run

- Code: `src/wickentry/bybit/alone.rs` (`bybit alone`), step `alone` of `tools/p42/tk1125/bybit_venue.sh`.
- Tables: `rows.tsv`, `beside.tsv`, `old.tsv`, `hand.tsv`, `counts.tsv` beside this note; per lot on srv `/data/tk1125/bybit-venue/alone/lots-read.tsv`.
- Reading over stored tables: 18 s wall, 2.1 GB peak, 4 threads.

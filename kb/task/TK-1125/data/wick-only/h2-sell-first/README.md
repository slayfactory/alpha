# TK-1125 H2 — sell first, buy behind a phase guard (17.12.2026)

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно».
Hypothesis: H2 of `docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md` (branch `t3/tk1125-per-coin-hypotheses`). Seen data only (tick store 2025-12-12 .. 2026-11-13): a description, not a registered trial. Trials of this run: 2 guards.

## What was run
Same machinery as the v2 headline (`wick_only.py`): the frozen windows, live Kalman centre, ladder A = 40 / 55 / 80 sigma, armed while the 1-s range >= 1.5 live sigma inside the selector, target = the live centre (re-pegged every second), no time-out, 4 ms, 500 $ a position, maker 1.4 / taker 3.5 bps. Only the arming per side differs (`wick_kernel_h2.py`, equal to `wick_kernel.machines3` when both masks are equal: `test_wick_h2.py`, 6 passed).

| id | row | sells | buys |
|---|---|---|---|
| 0 | base (stored, 5 known rungs, 600-s exit) | always | always |
| 1 | v2 | as v2 headline | as v2 headline |
| 2 | sell-only | as v2 | off |
| 3 | **H2** (headline) | as v2, always | only while the slow centre (exponential, alpha 1/600 per second, ~10 min) is not falling over the last 300 s |
| 4 | H2-slow | as v2 | slow centre alpha 1/1800 (~30 min), not falling over 900 s |

The guard is a tape state known before each second (the crocodile's slow line against its own value 5 / 15 min earlier; the live Kalman centre is the fast one); no number is taken from money or from the coin's earlier bursts, the same rule on every coin, and it decides in the moment per coin: a coin whose price has been falling for minutes gets no buy rung, a coin that is flat or rising gets it. The literal wording of the thesis («the up-burst has topped out and is reverting») was not implemented as such; the record's rule («the slow centre is not falling») was.

Reconcile (measured): the base setting reproduces the stored 8 533 fills, 16 765.91 $, max |net difference| 0.000 bps and 0 ms; the v2 row equals the stored v2 fills (830 / 830, max 2.3e-13 bps); the sell-only sells equal the v2 sells (419 / 419, max 0). Windows 5 713 on 103 coins, 10 947 fills over the 5 rows, 0 fills without an episode.

## Where the numbers are
- `tables.md` — per coin, by side (buy = long fills, sell = short fills), fills and $, for the last month (entries 14.10.2026 00:00 UTC .. 13.11.2026) and the last two months (from 14.09.2026): the 13 coins the critic read, and counts of coins. No pooled sum, no average anywhere.
- `per-coin-last-month.csv`, `per-coin-last-2-months.csv` — every coin with a fill: n / $ by side, total, worst stack, for base / v2 / sell-only / H2 / H2-slow; `per-coin-by-side-*.csv` the same long (also worst single fill).
- `counts-of-coins-*.csv`, `guard-effect-by-coin-*.csv` — counts of coins; `fills.csv.gz`, `windows.csv.gz` — all fills of the 5 rows (the Trades layer `wk-h2` = row 3); `reconcile*.csv`, `run.log`.
- A stack = one side of one coin, entries within 600 s of each other (one break / burst); its $ is the worst the coin had.
- Days are UTC (the critic's note says GMT+4: the base column here equals the critic's for AIN, Q, AGT, PTB, UAI, ICNT, IRYS, TRUTH, ESPORTS to the dollar; the two-month BR / BULLA / AIN differ because the window is longer).

## Reading (measured, per coin; counts of coins, last month / last 2 months)
- Sells are kept exactly (H2 sells = v2 sells on every coin by construction). Buy fills: the guard removed some on 14 of 33 coins / 19 of 53, added none.
- H2 total vs v2 total: above on 6 / 5 coins, below on 8 / 14, equal on 19 / 34. Worst stack above v2's on 7 / 9 coins, below on 2 / 5.
- On the coins the critic named, last month, buys v2 → H2 ($): Q −129 → +68, AIN −108 → +32, AGT −108 → −27, UAI −428 → −334 (2 buys, one event on 08.11 carries it: −334 stack), PTB −41 → −47; worst stack Q −188 → −62, AIN −171 → −114, UAI −479 → −334.
- The same guard cut winners: of the coins whose v2 buys earned (> 0) H2 earned less on 7 of 7 (last month) / 12 of 13 (2 months), among them BULLA +83 → +1, TRUTH +63 → +47, ICNT +40 → 0; of the coins whose v2 buys lost, H2 lost less on 6 of 7 / 5 of 8.
- The slow guard G2 does not beat G1 on the critic's coins (UAI: 3 buys, −479 stack, the break of 08.11 not stopped).

## Caveats
- The guard blocks the second and later fills of a stack, not the first (a break is a wick at the touch): UAI keeps 2 buys and −334 $ in the last month. Every number rests on 1–7 episodes per coin.
- Base vs v2 vs H2 is not paired by rung: v2 / H2 have 830 fills against 8 533 of the base (ladder A, 1-s gate); v2 total is below base total on 25 of 33 coins last month, so H2 is better than base on 9 coins and below on 24.
- The kill tests of the record are NOT run here: the guard-label shuffle inside the coin (same count) and the unopened window 14.11–13.12.2026 (not in the tick store). Without the shuffle the 7 of 7 / 6 of 7 split above is a description, not a result.
- Wall: run 415 s on 3 shards (srv shared with two other runs, load 6.5), agg 6 s; the v2 run was 199 s on 8 shards (56 settings; here 5).

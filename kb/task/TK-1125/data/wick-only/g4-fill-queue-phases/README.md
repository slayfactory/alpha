# TK-1125 G4 (rows 4 and 7, the P2 / P3 part, of the gap list) — P2's fill models on R0's gate cell and W10s10 at four grid phases, with 1-s marks (executor, 18.12.2026)

Owner words (brief): «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»
Stored fills: `../p5d-stop-from-rung/runs/` (the `ctrl-live` rows, the engine's own fills, one order per price across windows, no re-entry, maker 0.014 % / taker 0.035 % / 4 ms; bit-identical to P4 / P5 / P5b). Fill models: P2's (`../p2-fill-model/`, `wick_p2_fill_model.at_through`). Marks: P3's kernel, new `mtm_add_sized` in `wick_p3_kernel.py` (size 500 $ gives `mtm_add` bit for bit). Driver `wick_g4_fillq.py`, tables `wick_g4_agg.py` (`wick_p5b_agg.one()` unchanged), queue `queue_wick_g4.sh`, tests `test_wick_g4.py`.
Thesis (brief): the fill model (the whole order fills at the first print through the level) was tested only at phase +0 of R2's base. There, a 10 % queue share costs 12.3 % of the money and a 25 % share 5.3 %. On R0's gate cell, the candidate, it was never tested at any phase, and the tail under a queue model is unknown.

**Result (label: «измерено» — one month 14.10–13.11.2026 by UTC entry date, seen data, nothing registered, no critic record; my reading, a direction, not a verdict). Thesis by this count: R0's gate cell pays 4.7 – 9.6 % of its money at a 10 % queue share and the share does not cut its tail; the §1.2 reading does not change at any of 88 base-phase × model cells.** All % are of the coin's ONE capital (the E1 base's, the same for every model) unless a column names another denominator; «money» = ex-UAI money in % of the SAME base and phase under the current fill model (500 $ whole); $ appears only as a cost column.
- **Money (R0's gate cell, +0 / +250 / +500 / +750 ms).** Queue share 10 %: 95.3 / 90.4 / 92.2 / 92.1 % (cost 4.7 – 9.6 %), 25 %: 96.9 / 97.2 / 98.1 / 96.3 %, 50 %: 98.2 / 100.0 / 98.6 / 96.1 %. W10s10: 10 %: 90.7 / 91.1 / 88.4 / 90.8 %, 25 %: 93.2 – 97.5 %, 50 %: 94.3 – 100.3 %. The R2 base at +0 (P2's own base) gives 88.6 % at 10 % and 95.0 % at 25 %: R0's cell is the least queue-sensitive of the three at +0 (95.3 against 90.7 and 88.6 %). Across the four phases R0's 10 % cell moves 4.9 pp (90.4 – 95.3 %), about the size of the step from the 10 % to the 25 % share (means 92.5 → 97.1 %).
- **Fills lost.** At 10 %: 3.8 – 4.0 % of R0's fills (3.8 – 4.3 % of W10s10's) are under 50 $ and lost, another 18 – 21 % are held at a part size; at 25 %: 1.8 – 2.1 % lost; at 50 %: 1.0 – 1.3 %. Notional filled 86.4 / 93.5 / 96.2 % of 500 $ × fills (R0), while money kept is 92.5 / 97.1 / 98.2 %: the cut fills earn less than the average fill (the lost 4 % are thin-print fills: THEUSDT loses 24 % of its R0 fills at 10 %, PTBUSDT 23 %, IDOLUSDT 46 fills = 3.9 %, `coin-loss.csv`).
- **Tail (R0, W10s10).** The largest drawdown at 1-s marks does not move where it is carried by a coin whose fills print deep: R0 19.9 / 17.0 / 20.4 / 18.2 % (current) → 19.9 / 16.0 / 20.4 / 18.2 % at 10 % (−1.0 pp at +250, where PTB is replaced by QUSDT as the carrier), W10s10 20.3 / 20.4 / 24.2 / 20.5 → 20.3 / 19.4 / 24.2 / 20.5 % at all three shares. Largest realised drawdown R0: 13.7 / 15.7 / 14.5 / 14.0 → 12.5 / 14.0 / 14.0 / 14.2 % at 10 % (the band «13.7 – 15.7 %» of P1 becomes 12.5 – 14.2 %), W10s10 unchanged at 18.2 / 17.8 / 15.9 / 17.0 % (UAIUSDT) at every share. Over the 8 base-phases the largest marked drawdown changes by −1.02 … +0.17 pp and the realised one by −1.76 … +0.26 pp under the three shares (zero change at 5 – 6 of 8). AGTUSDT, UAIUSDT keep whole fills (their drawdowns are identical under every model; QUSDT 17.4 → 17.0 % at 10 %); the thin coins shrink: PTBUSDT MTM drawdown 17.3 → 13.4 % and net −11.6 → −9.9 % at 10 %, LYNUSDT 12.0 → 10.2 %, because a smaller position loses less.
- **The tail shrinks less than the money.** Ten worst episodes ex-UAI at a 10 % share: 95.0 % of the current model's (R0) and 95.6 % (W10s10) at 92.5 % / 90.3 % of the money; against the money-matched null (the same base's fills refused at random to the same money) the cell is below its p5 at **0 of 8** base-phases at 10 %, 1 of 8 at 25 % (R0 +500, q_m 0.019), 2 of 8 at 50 % (both at money ≥ 100 %, where the null refuses nothing: not evidence). The caps at 4 ms / 100 ms are «selective» 8 of 8 each, 6 and 4 of them at money ≥ 100 % (degenerate null).
- **§1.2 reading.** «Lower» (below the episode-level random-refusal null's p5 at the base's own fill share on (i) episodes < −2 % or (ii) the ten worst episodes, both ex-UAI) holds at 4 of 4 phases for every one of 11 models on both bases: **88 of 88 cells, 0 differ from the current model.** Margin: (ii) is below p5 in all 88 cells; (i) in 54 of 88 (R0's current model 1 of 4 phases, 2 of 4 at 10 %; `tables.md` 3b).
- **Printed-through caps** (P2's windows 4 ms / 100 ms / 1 s): money R0 101.9 / 100.7 / 98.2 %, W10s10 100.9 / 99.9 / 97.1 % (means of four phases): the sign flips with the window, as in P2 (+1.7 / −1.3 / −3.3 %). The caps cut the ten worst episodes by 0.7 – 5.4 % and the largest marked drawdown by 0 … 1.5 pp over the 8 base-phases (R0 +250, 4 ms: 17.0 → 15.6 %).
- **Partial fills kept against lost.** Over the 8 base-phases × 3 shares the 50 $ minimum changes the money by at most 0.31 pp (R0 10 %: 95.3 vs 95.4, 90.4 vs 90.5, 92.2 vs 92.3, 92.1 vs 92.2 %), the largest marked drawdown by 0.0 pp, the realised one by ≤ 0.002 pp and the ten worst episodes by ≤ 0.02 pp: dropping the under-50 $ fills is not what costs the money; the cost is in the smaller fills of a share.
- **Why (my reasoning, not a verdict).** 75 – 78 % of R0's fills print at least 5 000 $ at or through the level within a second (10 % × 5 000 $ = 500 $), so a 10 % share fills them whole; the share binds on thin-print fills of thin coins (PTB, THE, LYN, IDOL …), which are the weaker fills and not the tail carriers (AGT, QUSDT, UAI print deep). The fill model is therefore a cost on the money and a small trim of the thin coins' drawdowns, not a tail reducer.

## Tables (R0's gate cell, W10s10: the four phases side by side; every cell in `tables.md`; per coin: `per-coin-tables.md`, `tail-coins.md`)

**A. R0's gate cell (the gate on the fill), 1 357 / 1 438 / 1 448 / 1 428 fills of the month**

| fill model | largest dd at 1-s marks %, +0 / +250 / +500 / +750 ms | largest realised dd %, the four | ex-UAI money, % of the same base-phase under the current model | fills lost, % of fills | fills held under 500 $, % of fills | ten worst episodes ex-UAI, loss pp | «lower» §1.2 (of 4) | below the money-matched null (of 4) |
|---|---|---|---|---|---|---|---|---|
| `ctrl-live` current model: 500 $ whole | 19.9 / 17.0 / 20.4 / 18.2 | 13.7 / 15.7 / 14.5 / 14.0 | 100.0 / 100.0 / 100.0 / 100.0 | 0.0 / 0.0 / 0.0 / 0.0 | 0.0 / 0.0 / 0.0 / 0.0 | 44.6 / 37.1 / 43.8 / 42.9 | 4 | 0 |
| `fq-thr4ms` cap min(500, through in 4 ms) | 19.9 / 15.6 / 20.4 / 17.2 | 13.7 / 14.1 / 14.6 / 13.9 | 102.9 / 102.5 / 100.6 / 101.6 | 0.0 / 0.0 / 0.0 / 0.0 | 13.0 / 12.0 / 12.8 / 11.6 | 39.3 / 35.9 / 43.7 / 40.1 | 4 | 4 |
| `fq-thr100ms` cap, through in 100 ms | 19.9 / 15.7 / 20.4 / 17.2 | 13.2 / 14.3 / 14.7 / 14.0 | 101.7 / 101.0 / 100.4 / 99.6 | 0.0 / 0.0 / 0.0 / 0.0 | 9.7 / 8.5 / 9.3 / 8.8 | 42.0 / 36.4 / 43.8 / 42.5 | 4 | 4 |
| `fq-thr1s` cap, through in 1 s (P2 b) | 19.9 / 16.4 / 20.4 / 18.2 | 13.2 / 14.2 / 14.6 / 13.8 | 98.4 / 100.3 / 98.1 / 95.9 | 0.0 / 0.0 / 0.0 / 0.0 | 5.3 / 5.1 / 5.0 / 4.9 | 44.0 / 35.9 / 43.8 / 43.3 | 4 | 1 |
| `fq-thrat1s` cap, through + at/2 in 1 s (P2 c) | 19.9 / 16.4 / 20.4 / 18.2 | 13.8 / 14.2 / 14.6 / 13.8 | 98.5 / 101.0 / 98.4 / 96.2 | 0.0 / 0.0 / 0.0 / 0.0 | 4.5 / 4.2 / 4.0 / 4.2 | 44.1 / 35.9 / 43.8 / 43.4 | 4 | 1 |
| `fq-q10` queue share 10 %, under 50 $ lost | 19.9 / 16.0 / 20.4 / 18.2 | 12.5 / 14.0 / 14.0 / 14.2 | 95.3 / 90.4 / 92.2 / 92.1 | 4.0 / 3.8 / 3.9 / 4.0 | 20.0 / 21.4 / 19.7 / 18.4 | 41.2 / 35.3 / 41.3 / 42.1 | 4 | 0 |
| `fq-q25` queue share 25 %, under 50 $ lost | 19.9 / 16.6 / 20.4 / 18.4 | 13.1 / 14.4 / 14.2 / 13.9 | 96.9 / 97.2 / 98.1 / 96.3 | 2.1 / 2.0 / 1.8 / 2.1 | 9.9 / 9.5 / 9.5 / 8.8 | 42.8 / 36.0 / 41.8 / 42.6 | 4 | 1 |
| `fq-q50` queue share 50 %, under 50 $ lost | 19.9 / 16.4 / 20.4 / 18.3 | 13.6 / 14.2 / 14.5 / 13.9 | 98.2 / 100.0 / 98.6 / 96.1 | 1.3 / 1.2 / 1.0 / 1.3 | 5.4 / 5.1 / 5.5 / 5.2 | 43.6 / 35.9 / 43.1 / 43.3 | 4 | 1 |
| `fq-q10p` share 10 %, partial fills kept | 19.9 / 16.0 / 20.4 / 18.2 | 12.5 / 14.0 / 14.0 / 14.2 | 95.4 / 90.5 / 92.3 / 92.2 | 0.0 / 0.0 / 0.0 / 0.0 | 24.0 / 25.2 / 23.5 / 22.4 | 41.2 / 35.3 / 41.3 / 42.1 | 4 | 0 |
| `fq-q25p` share 25 %, partial kept | 19.9 / 16.6 / 20.4 / 18.4 | 13.1 / 14.4 / 14.2 / 13.9 | 96.9 / 97.2 / 98.2 / 96.4 | 0.0 / 0.0 / 0.0 / 0.0 | 11.9 / 11.5 / 11.3 / 10.9 | 42.8 / 36.0 / 41.8 / 42.6 | 4 | 1 |
| `fq-q50p` share 50 %, partial kept | 19.9 / 16.4 / 20.4 / 18.3 | 13.6 / 14.2 / 14.5 / 13.9 | 98.2 / 100.0 / 98.7 / 96.3 | 0.0 / 0.0 / 0.0 / 0.0 | 6.7 / 6.3 / 6.4 / 6.4 | 43.6 / 35.9 / 43.1 / 43.2 | 4 | 1 |

**B. W10s10 (W10 / p15 / share 10 / 60 s), 1 524 / 1 593 / 1 610 / 1 575 fills**

| fill model | largest dd at 1-s marks %, +0 / +250 / +500 / +750 ms | largest realised dd %, the four | ex-UAI money, % of the same base-phase under the current model | fills lost, % of fills | fills held under 500 $, % of fills | ten worst episodes ex-UAI, loss pp | «lower» §1.2 (of 4) | below the money-matched null (of 4) |
|---|---|---|---|---|---|---|---|---|
| `ctrl-live` current model: 500 $ whole | 20.3 / 20.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 100.0 / 100.0 / 100.0 / 100.0 | 0.0 / 0.0 / 0.0 / 0.0 | 0.0 / 0.0 / 0.0 / 0.0 | 45.1 / 38.3 / 46.0 / 46.2 | 4 | 0 |
| `fq-thr4ms` cap min(500, through in 4 ms) | 19.9 / 19.4 / 24.2 / 20.5 | 17.1 / 17.8 / 15.6 / 16.0 | 99.4 / 102.4 / 99.8 / 101.9 | 0.0 / 0.0 / 0.0 / 0.0 | 13.5 / 12.2 / 13.3 / 12.5 | 40.3 / 37.1 / 45.8 / 43.5 | 4 | 4 |
| `fq-thr100ms` cap, through in 100 ms | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 99.1 / 101.1 / 99.4 / 99.8 | 0.0 / 0.0 / 0.0 / 0.0 | 10.2 / 8.9 / 9.4 / 9.5 | 43.0 / 37.6 / 45.9 / 45.8 | 4 | 4 |
| `fq-thr1s` cap, through in 1 s (P2 b) | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 96.8 / 100.9 / 96.1 / 94.9 | 0.0 / 0.0 / 0.0 / 0.0 | 5.6 / 5.3 / 5.0 / 5.4 | 44.8 / 37.1 / 45.9 / 46.5 | 4 | 1 |
| `fq-thrat1s` cap, through + at/2 in 1 s (P2 c) | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 97.1 / 101.2 / 96.5 / 94.1 | 0.0 / 0.0 / 0.0 / 0.0 | 4.7 / 4.3 / 4.1 / 4.6 | 44.8 / 37.1 / 45.9 / 46.7 | 4 | 1 |
| `fq-q10` queue share 10 %, under 50 $ lost | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 90.7 / 91.1 / 88.4 / 90.8 | 4.2 / 3.8 / 3.9 / 4.3 | 20.5 / 21.5 / 19.9 / 19.4 | 42.1 / 36.5 / 43.7 / 45.6 | 4 | 0 |
| `fq-q25` queue share 25 %, under 50 $ lost | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 93.2 / 97.5 / 94.8 / 94.9 | 2.2 / 1.9 / 1.9 / 2.4 | 9.9 / 9.7 / 9.8 / 9.0 | 43.8 / 37.2 / 44.1 / 45.9 | 4 | 0 |
| `fq-q50` queue share 50 %, under 50 $ lost | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 95.6 / 100.3 / 95.7 / 94.3 | 1.4 / 1.1 / 0.9 / 1.3 | 5.6 / 5.5 / 5.8 / 5.7 | 44.6 / 37.1 / 45.2 / 46.5 | 4 | 1 |
| `fq-q10p` share 10 %, partial fills kept | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 90.8 / 91.2 / 88.7 / 91.1 | 0.0 / 0.0 / 0.0 / 0.0 | 24.7 / 25.3 / 23.9 / 23.7 | 42.1 / 36.5 / 43.7 / 45.6 | 4 | 0 |
| `fq-q25p` share 25 %, partial kept | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 93.4 / 97.5 / 95.1 / 95.2 | 0.0 / 0.0 / 0.0 / 0.0 | 12.1 / 11.6 / 11.6 / 11.4 | 43.8 / 37.2 / 44.1 / 45.8 | 4 | 0 |
| `fq-q50p` share 50 %, partial kept | 20.3 / 19.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 95.8 / 100.3 / 95.8 / 94.6 | 0.0 / 0.0 / 0.0 / 0.0 | 7.0 / 6.6 / 6.8 / 7.0 | 44.6 / 37.1 / 45.2 / 46.4 | 4 | 1 |

**C. Tail kept against money kept, means of the four phases** (a pure size scaling would keep the same share of the tail as of the money; «largest dd» columns are the largest-coin number, the ten worst episodes the sum over the book's ten worst episodes ex-UAI)

R0's gate cell:

| fill model | money kept %, mean of 4 phases | notional filled % | largest dd at marks, % of the current model's | largest realised dd, % of the current model's | ten worst episodes ex-UAI, % of the current model's | episodes < -2 % ex-UAI, mean of 4 (current model 15.5) |
|---|---|---|---|---|---|---|
| `fq-thr4ms` | 101.9 | 92.2 | 96.4 | 97.3 | 94.6 | 13.8 |
| `fq-thr100ms` | 100.7 | 94.3 | 96.5 | 97.2 | 97.9 | 14.0 |
| `fq-thr1s` | 98.2 | 97.0 | 99.0 | 96.5 | 99.1 | 15.2 |
| `fq-thrat1s` | 98.5 | 97.6 | 99.0 | 97.6 | 99.3 | 15.2 |
| `fq-q10` | 92.5 | 86.4 | 98.4 | 94.5 | 95.0 | 14.2 |
| `fq-q25` | 97.1 | 93.5 | 99.5 | 96.1 | 96.9 | 14.0 |
| `fq-q50` | 98.2 | 96.2 | 99.1 | 97.0 | 98.5 | 14.8 |
| `fq-q10p` | 92.6 | 86.6 | 98.4 | 94.5 | 95.0 | 14.2 |
| `fq-q25p` | 97.2 | 93.6 | 99.5 | 96.1 | 96.9 | 14.0 |
| `fq-q50p` | 98.3 | 96.3 | 99.1 | 97.0 | 98.5 | 14.8 |

W10s10:

| fill model | money kept %, mean of 4 phases | notional filled % | largest dd at marks, % of the current model's | largest realised dd, % of the current model's | ten worst episodes ex-UAI, % of the current model's | episodes < -2 % ex-UAI, mean of 4 (current model 17.0) |
|---|---|---|---|---|---|---|
| `fq-thr4ms` | 100.9 | 91.8 | 98.2 | 96.6 | 95.0 | 15.0 |
| `fq-thr100ms` | 99.9 | 94.0 | 98.8 | 100.0 | 98.1 | 15.2 |
| `fq-thr1s` | 97.1 | 96.9 | 98.8 | 100.0 | 99.2 | 16.8 |
| `fq-thrat1s` | 97.2 | 97.5 | 98.8 | 100.0 | 99.3 | 16.8 |
| `fq-q10` | 90.3 | 86.0 | 98.8 | 100.0 | 95.6 | 15.5 |
| `fq-q25` | 95.1 | 93.2 | 98.8 | 100.0 | 97.4 | 15.5 |
| `fq-q50` | 96.5 | 96.0 | 98.8 | 100.0 | 98.7 | 16.2 |
| `fq-q10p` | 90.4 | 86.2 | 98.8 | 100.0 | 95.6 | 15.5 |
| `fq-q25p` | 95.3 | 93.3 | 98.8 | 100.0 | 97.4 | 15.5 |
| `fq-q50p` | 96.6 | 96.1 | 98.8 | 100.0 | 98.7 | 16.2 |

**D. The coins that carry the largest drawdown of the current model (AGTUSDT, QUSDT, UAIUSDT, PTBUSDT, LYNUSDT), mean over the 8 base-phases of the coin's own numbers, % of the coin's one capital, $ last** (`tail-coins.md`: all five models and the win rate, losses in a row)

| coin | fill model | trades, mean of 8 | net % | max dd % (realised) | MTM dd % (min - max of 8) | worst trade % | win % | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | `ctrl-live` | 56 | 21.2 | 2.1 | 19.6 (15.6 - 24.2) | -4.8 | 83 | 3000 | 637 |
| AGTUSDT | `fq-q10` | 55 | 20.8 | 2.1 | 19.6 (15.6 - 24.2) | -4.8 | 83 | 3000 | 624 |
| AGTUSDT | `fq-q50` | 56 | 21.2 | 2.1 | 19.6 (15.6 - 24.2) | -4.8 | 83 | 3000 | 636 |
| QUSDT | `ctrl-live` | 191 | 6.7 | 14.4 | 17.4 (15.9 - 18.3) | -28.7 | 69 | 4000 | 270 |
| QUSDT | `fq-q10` | 190 | 6.6 | 14.2 | 17.0 (15.6 - 18.2) | -28.7 | 69 | 4000 | 263 |
| QUSDT | `fq-q50` | 191 | 6.8 | 14.4 | 17.4 (15.9 - 18.3) | -28.7 | 70 | 4000 | 273 |
| UAIUSDT | `ctrl-live` | 42 | -4.2 | 11.6 | 13.6 (6.8 - 20.3) | -28.2 | 71 | 5000 | -209 |
| UAIUSDT | `fq-q10` | 41 | -5.0 | 11.6 | 13.6 (6.8 - 20.3) | -28.2 | 72 | 5000 | -252 |
| UAIUSDT | `fq-q50` | 41 | -4.3 | 11.6 | 13.6 (6.8 - 20.3) | -28.2 | 71 | 5000 | -213 |
| PTBUSDT | `ctrl-live` | 24 | -11.6 | 14.2 | 17.3 (15.6 - 20.4) | -13.4 | 41 | 2500 | -289 |
| PTBUSDT | `fq-q10` | 17 | -9.9 | 10.8 | 13.4 (12.3 - 14.3) | -13.4 | 30 | 2500 | -248 |
| PTBUSDT | `fq-q50` | 21 | -11.4 | 12.9 | 15.4 (14.6 - 16.3) | -13.4 | 37 | 2500 | -286 |
| LYNUSDT | `ctrl-live` | 27 | -9.5 | 9.5 | 12.0 (8.2 - 15.6) | -9.3 | 39 | 2500 | -237 |
| LYNUSDT | `fq-q10` | 26 | -8.1 | 8.1 | 10.2 (7.9 - 13.5) | -9.3 | 38 | 2500 | -202 |
| LYNUSDT | `fq-q50` | 26 | -9.3 | 9.3 | 11.7 (7.8 - 15.4) | -9.3 | 38 | 2500 | -232 |

**E. Blind check: the R2 base at phase +0 against P2's stored numbers** (`../p2-fill-model/headline.csv`; same fills, the tape windows and the size rules of P2)

| fill model (window 1 s unless named) | Σ $ pooled, this run | Σ $, P2 `headline.csv` | ex-UAI money, % of the same-phase reference, this run | P2 | largest realised dd %, this run | P2 |
|---|---|---|---|---|---|---|
| `ctrl-live` | 2815.04 | 2815.04 | 106.660 | 106.660 | 17.60 PTB | 17.60 PTB |
| `fq-thr4ms` | 2862.45 | 2862.45 | 108.581 | 108.581 | 15.98 IRYS | 15.98 IRYS |
| `fq-thr100ms` | 2779.05 | 2779.05 | 105.772 | 105.772 | 15.98 IRYS | 15.98 IRYS |
| `fq-thr1s` | 2722.69 | 2722.69 | 103.404 | 103.404 | 17.21 PTB | 17.21 PTB |
| `fq-thrat1s` | 2733.49 | 2733.49 | 103.785 | 103.785 | 17.22 PTB | 17.22 PTB |
| `fq-q10` | 2468.62 | 2468.62 | 94.522 | 94.523 | 15.98 IRYS | 15.98 IRYS |
| `fq-q25` | 2664.92 | 2664.92 | 101.367 | 101.367 | 15.98 IRYS | 15.98 IRYS |

## Checks (blind checks and what each one saw)

| check | result |
|---|---|
| P2 reproduced on its own base (table E) | Σ $ and the ex-UAI share equal to the cent in all 7 models; the fills lost at 10 % / 25 % are P2's 25 / 13 of 1 472 |
| the rebuilt `ctrl-live` against the engine's own exits (t_out, net) | 9 of 9 base-phases equal (`reconcile-ctrl-live.csv`) |
| the sized series at 500 $ against P5d's stored MTM and realised drawdowns per coin | 479 of 479 coins equal (`stored-reconcile.csv`) |
| the current model's means against P5d's `ctrl-live` row (8 base-phases) | largest MTM drawdown 20.1 % (worst 24.2), realised 15.9 % (18.2), ten worst 43.0 pp, episodes 16.2 — all equal to `../p5d-stop-from-rung/README.md` table A |
| the money column recounted from the run files with a second script (numpy / pandas only, no aggregator code) | 99 of 99 cells, largest difference 0.00005 pp (`recount-money.csv`) |
| size rules on every fill: windows nested, shares nested, the lost sets nested, cap ≤ cap + at/2, every size ≤ 500 $, every T > 0 | 9 of 9 base-phases (`size-invariants.csv`) |
| tests | `test_wick_g4.py` 4 passed, with `test_wick_p3.py` and `test_wick_p2.py` 14 passed on srv |

## Weak points and what was not checked

- **The share is a fixed rule, not a measurement** (P2's H7 rule at 10 / 25 %, 50 % added by the brief), and the tape has no taker side, so A (printed AT the level) includes the other side. My reasoning, not a verdict: under price-time priority a print strictly beyond the level means the bids at the level were executed first, so for fills the base takes at a through-print the whole order fills whatever its queue place, and the shares read as a pessimistic bound; the unmeasured parts are the orders the base never fills (touch and return), the placement latency, and an order partly cancelled by the exchange.
- **Not modelled:** the engine's cap across windows counts positions at 500 $ (a smaller fill frees capacity); a partly filled order does not fill its remainder later; no market impact; the exits are the engine's as stored (an exit fill model was not run); the share models were not combined with the stack stops of P5 / P5d (the sizes would scale their $ the same way, not their trigger).
- **Capital** is the E1 base's fixed capital for every model: a smaller fill on the same capital lowers a coin's % by construction (the «money» column is the like-for-like ratio).
- One month, seen data, nothing registered, 23 of 51 coins under 10 trades on the R2 base (P2); a coin with 1 – 4 fills moves a lot in %. Other bases (W120 of P8, the R2 base at +250 / +500 / +750) were not run.
- The §1.2 null of a cell uses the BASE's fill share (a model that loses 4 % of the fills has a slightly lower own share); the money-matched null covers it through the money.

## Deviations from the brief

1. **The R2 base at phase +0 was added** (one unit, 473 s) as the blind check against P2; it is not part of the 8 base-phases of the means.
2. **«Partial fills»** is read as the share models with the 50 $ minimum off (a fill of any size > 0 is held at its capped size, `fq-*p`), beside the same shares with the minimum (`fq-q*`, a fill under 50 $ lost, H7's rule). A model in which the remainder of a part-filled order fills later is not built.
3. The printed-through cap is run at P2's three windows (4 ms / 100 ms / 1 s) and with half of the at-level print (P2's (c)), not at 1 s only.
4. One unit (R0, +750) was killed by the 7 G memory cap and re-run at 14 G (same code, +166 s).
5. The task card is not edited and no layer is published (the brief).

## Development paths (what part works, why, what to try next)

- **What works:** the whole of R0's gate cell survives every fill model with 90 – 100 % of its money at the four phases and the same §1.2 reading; the 10 % share is the price (4.7 – 9.6 %).
- **Why:** the money and the tail are made on deep, large-print wicks that fill whole under any share; the queue only trims thin-print fills.
- **Next:** (i) measure the share (own orders on the live book, or the raw aggTrades `m` flag to split the taker side) — it is the one number that moves the money; (ii) the touch-and-return fills as their own row (the base never fills them); (iii) the share models with the stack stops of P5d (sizes × stops) and on W120; (iv) R7's second month with the fill model written into the engine (so the cap across windows and the sizes interact).

## Speed

Wall: 9 units of the tape pass, 2 161 s in all (R2 base +0 473 s; R0 +0 / +250 / +500 / +750: 356 / 171 / 173 / 166 s; W10s10: 288 / 211 / 179 / 144 s), queue wall 2 092 s one unit at a time with 2 coin processes (srv load 7 – 12 on 8 cores; the first R0 +750 attempt was killed at 7 G, so the queue holds one lost unit), re-run 166 s; aggregation 523 s on 2 processes for 99 cells (base 143 s: P5d's 8 base-phases × 8 cells). **Slow:** srv was at 100 %, the brief capped the run at 2 processes, and 99 cells against 64 — the base of 143 s measures the aggregator on stored rows only, not the tape pass that the stored rows already contained. No engine pass was run (the lever: re-pricing stored fills). A coin's tape is decompressed once per unit (3.6 s of the 6.6 s that a 55-fill coin takes, profiled), so one pass over all four phases of a base would save the other three loads; not built.

## Files

`tables.md` (1 per base, 2 the 8 base-phases, 3 tail kept against money kept, 3b margin of the §1.2 reading, 3c coins that lose fills, 4 blind checks) · `summary-phase-base-cell.csv` (every cell, every column of `wick_p5b_agg.one()` plus the money, lost, cut, notional, and the flips against the current model) · `compact-base-cell.csv` · `means-8-base-phases.csv` · `per-coin-phase-base-cell.csv.gz` (every coin, base, phase, model: the standard columns of the «Result tables» rule + MTM drawdown) · `per-coin-tables.md` (the current model, the 1 s cap, the shares 10 / 25 / 50 %) · `tail-coins.md` · `coin-loss.csv` · `size-invariants.csv`, `stored-reconcile.csv`, `reconcile-ctrl-live.csv`, `recount-money.csv` · `runs/run-<engine>-ph<P>.npz` (the re-priced fills of every model: `F` rows with net scaled to the size, `P` the printed notional T / A at 4 / 100 / 1 000 ms per fill, `S` the size of every fill under every model, `M` the per-coin drawdowns at the marks) · `logs/`. Run: `systemd-run --unit=tk1125-g4-queue --collect bash /data/tk1125/code-g4/queue_wick_g4.sh` on srv (inputs `/data/tk1125/p5d-in/runs`, `/data/tk1125/g4-in`; outputs `/data/tk1125/wick-g4`), tables: `wick_g4_agg.py <runs> /data/tk1125/p4-root <out> /data/tk1125/p5b-in/capitals.csv 2`.

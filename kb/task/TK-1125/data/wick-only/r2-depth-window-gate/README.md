# TK-1125 R2 — entry depth in %, leg window W and one slide gate, titrated jointly, on two clocks (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, nothing registered, no critic record; every number is a coin or a count of coins; the ex-UAI money is a pooled share used only as the cost column of a trade-off; measured = «измерено»).**
**(1) One cell of the written grid reaches the thesis's drawdown and money numbers on the 1-s grid clock: the RUN grid W60 / floor 2 % / approach share ≥ 0.33 on windows 5 / 30 s keeps 107 % of the ex-UAI money with the largest drawdown 17.6 % (coin PTB; base 53.6 % on UAI), on 1 472 fills = 74 % of the base's 1 998 and 51 coins.** By the critic's written rule it is «not different» from the base (outside the band on ≥ 30-trade coins: 4 above / 3 below, difference +1; ex-UAI 0, ex-six 0). UAI over the month: −4.2 % of its capital (base −51.2 %).
**(2) «About half the fills and messages gone» is NOT reached together with the drawdown.** Fills 74 % of the base (not 50 %); rung orders (rung-seconds on the grid, an upper bound, not the messages) 4.03 M against 3.78 M for the base W10 / p15 — not lower. Four grid FLAG cells have 43–50 % of the fills with the drawdown 18.9–21.0 % at 90–98 % of the money (W60, floor 3 %); none of them was run with the gate inside the engine.
**(3) On the event clock the drawdown cut is a flag artefact.** The three best event flag cells (W60 / W20 / W30, floor 3 %, share ≥ 0.33 on 20 / 120 s) say drawdown 16.7–17.0 % at 101–111 % of the money; run with the gate inside the engine they give 37.2 / 38.9 / 32.7 % (coin IRYS; below the base's 53.6 % but above the base's own 22.6 % without UAI) and 89 / 82 / 93 % of the money (ex-six: −10 / −11 / −19 %: the money lives in six coins). The event clock keeps its R1 band of 0.000 pp, but no event cell of the 3 run reaches the 17–21 % drawdown.
**(4) On the grid clock the floor in % is the axis that decides whether a cell keeps the money; the share gate is the axis with the lowest drawdown.** The floors 1 / 2 % keep ≥ 90 % of the ex-UAI money in 36 of 36 cells each (no floor: 15 of 36); the approach-share gate ≥ 0.33 gives a median largest drawdown 21–23 % against 41.6 % with no gate; the depth-in-V gates are weaker (median 27.5 %).
**(5) The four bad episodes are cut by the best run, the money is kept** (UAI 08.11 −29.1 → +0.3 % of the capital, SIREN 16.10 −11.7 → −4.0, Q 27.10 −8.0 → +1.8, IRYS 23.10 0.0 → +5.0); over the month IRYS is −3.8 % (base −0.3 %) and PTB −10.6 % (base −10.9 %); the largest drawdown moves from UAI to PTB, a coin the base already lost on.
Nothing here is a verdict on the study (the critic's); no cell is «different» from the base by the rule among the 6 runs.

## The one caveat that changes the decision

Of the 144 ranked flag cells per clock the best is chosen on seen data in one month (look-elsewhere: 294 ranked cells, 608 full-month evaluations in all). The grid winner's drawdown 17.6 % sits on one coin (PTB) with 39 trades and a −10.6 % month; the same run has 17 of 51 coins net negative and the band of the 12 coins with ≥ 30 trades in this run is 0.96–19.31 pp (median 6.8 pp), and 28 of the 51 coins are inside their own band against the base. A second month is not run (R7 is the owner's question).

## The rule for «different» (critic record §4, verbatim, written before R1)

> A rule for «different», written before R1 (answer to questions 1, 3, 6, 8): a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the ≥ 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to ≥ 90 % of the ex-UAI money. Every cell looked at is counted. The headline count stays over all coins, with the ≥ 30-trade count beside it and the episode count per coin.

Used as written. «The band» = the P1a range of the net $ of a coin over the four grid phases (0 / 250 / 500 / 750 ms) / the coin's fixed capital, in pp; «one capital» = the E1 base capital per coin (`base-per-coin.csv`; coins without a base row: the maximum over the passes / runs, marked in `cap_src`). The six heaviest: AGT, AIN, BULLA, UAI, Q, SIREN. The reference of a grid cell and of the 6 runs is the E1 base (the grid W10 / p15 / no gate re-run equals it fill for fill: 1 998 of 1 998 fills, entry time and net equal to the stored 3 decimals); the reference of an event cell is also checked against the event reference (the R1 best cell re-run), column `different_vs_clock_ref`.

## Owner words

«почему 10 секунд? что за магические числа?» · «почему 15 процентиль?» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!» — the floor is a distance in % of the price (1 / 2 / 3 %) instead of the coin's own p15 in σ; the window W is titrated 10 / 20 / 30 / 60 s; the gate is one slide gate; the table of every coin is in % of its capital, dollars last.

## 1. Run — what was computed

Thesis (written in the brief): titrating the entry depth in %, the leg window W and one slide gate JOINTLY cuts the largest drawdown to about 17–21 % at ≥ 90 % of the ex-UAI money, with about half the fills and messages gone.

- **Grid (written before the run, all crossed):** W 10 / 20 / 30 / 60 s × floor in % of the price none / 1 / 2 / 3 % × the gate: none, depth in V ≤ 10 or ≤ 15 (the rung's distance from the live centre / V), or the approach share R_short / R_long ≥ 0.2 or ≥ 0.33 with the windows 5 / 30, 10 / 60, 20 / 120 s = 9 gates → 4 × 4 × 9 = **144 ranked cells per clock**; **two clocks** (1-s grid base, E1 composed base; event clock R1 best cell τ 5 s / H 8 s) = 288 flag cells; + the 3 best per clock run with the gate inside the engine (6 runs) = **294 ranked cells**.
- **Floor inside the engine, gate as a flag.** W × floor = 16 engine passes per clock (+ the W10 / p15 reference), each a full pass of the 71 coins and the 1 835 armed windows of E1; the 9 gates are flags on the fills of a pass (a refused fill is dropped, nothing re-armed). Flags are biased (a shallow fill uses up the rung's single entry slot), hence the 6 runs with the gate inside the engine and the table «flag against run» (section 3).
- **Month cut by the ENTRY instant**, [14.10.2026 00:00, 14.11.2026 00:00) UTC, as E1 (R1's 8 532 fills include 10 entries outside the month: 8 522 inside; the grid pass had 2 fills of 1000RATS before 14.10).
- **Kept:** one order per price (ledger across windows); no re-entry; maker 1.4 bps, taker 3.5 bps, 4 ms; the target guard; the cap across windows. One capital per coin.
- The coin's own p15 floor in σ appears only in the reference rows (W10 / p15).

Counts of what was looked at (`cell-counts.txt`, `cells-summary-final.csv`):

| kind | grid | event | what |
|---|---|---|---|
| flag cells, ranked (floor in the engine, gate as a flag) | 144 | 144 | 17 engine passes per clock |
| runs (gate inside the engine), ranked | 3 | 3 | the 3 best by the rule per clock |
| floor as a flag on the no-floor pass (`floor-flag-vs-engine.md`) | 12 | 12 | comparison rows, not ranked |
| references re-run | 1 | 1 | grid W10 / p15 / none = E1 base (read from file, not counted); event W10 / p15 / none = R1 best cell |
| **first look, floor + gate both as flags** (`v1-floor-as-flag/`) | 144 | 144 | **288 looked at, not ranked** (redesigned: the floor as a flag was badly biased on the event clock) |

Full-month evaluations in R2: 288 + 288 + 6 + 24 + 2 = **608**, of them 294 ranked (+ 10 smoke settings on 4 coins). The critic's running count «above 729» after R1 becomes **above 1 337**.

**Noise band of the grid clock** (P1a range over the four phases, same capital): median **2.53 pp over the 56 base coins**; the 17 base coins with ≥ 30 trades: median **6.42 pp**, min 0.62, max 19.31. The event clock: 0.000 pp by construction (R1 tape-shift test).

Smoke (4 coins): the grid W10 / p15 reproduces the E1 base fill for fill (467 of 467); the event W10 / p15 reproduces the R1 best cell fill for fill (1 691 of 1 691, every column).

## 2. Every cell on one capital — the 6 runs against the references and the first 10 of the ranking

All columns in % of the coin's own capital (the E1 capital); «ex-UAI money» = the pooled share of the base's ex-UAI money (a cost column only). «diff / ex-UAI / ex-six» = outside the band ≥ 30-trade coins above minus below, with UAI removed, with the six removed. The full list of 294 ranked cells and 27 further rows: `cells-summary-final.md` / `.csv`; every coin of every cell: `per-coin-all-cells-final.csv.gz`.

**runs and references**

| cell | fills | coins | ex-UAI money % of base | ex-six % | largest dd % (coin) | dd ex-UAI % | worst coin % | UAI % | AGT % | coins net + / − | outside band ≥30 tr. above / below | diff / ex-UAI / ex-six | by the rule |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| BASE (1-s grid, E1) | 1998 | 56 | 100 | 100 | 53.6 (UAI) | 22.6 | -51.2 | -51.2 | 37.2 | 41 / 14 | 0 / 0 | 0 / 0 / 0 | reference |
| event W10 p15 none (reference re-run) | 8522 | 66 | 107 | 33 | 33.6 (UAI) | 32.9 | -32.0 | -28.5 | 45.5 | 47 / 19 | 3 / 6 | -3 / -4 / -6 | worse |
| grid W10 p15 none (reference re-run) | 1998 | 56 | 100 | 100 | 53.6 (UAI) | 22.6 | -51.2 | -51.2 | 37.2 | 41 / 14 | 0 / 0 | 0 / 0 / 0 | not different |
| event RUN W60-f3-a0.33@20/120 | 2108 | 53 | 89 | -10 | 37.2 (IRYS) | 37.2 | -29.6 | -20.5 | 41.2 | 39 / 14 | 4 / 3 | 1 / 0 / -2 | not different |
| event RUN W20-f3-a0.33@20/120 | 2249 | 52 | 82 | -11 | 38.9 (IRYS) | 38.9 | -26.1 | -26.1 | 30.3 | 37 / 15 | 4 / 4 | 0 / -1 / -3 | not different |
| event RUN W30-f3-a0.33@20/120 | 2177 | 52 | 93 | -19 | 32.7 (IRYS) | 32.7 | -24.1 | -24.1 | 41.0 | 37 / 15 | 5 / 4 | 1 / 0 / -2 | not different |
| grid RUN W10-f1-a0.33@20/120 | 4002 | 61 | 146 | 101 | 25.3 (UAI) | 18.5 | -16.6 | -13.6 | 55.4 | 46 / 14 | 5 / 2 | 3 / 2 / 0 | not different (direction fails ex-UAI / ex-six) |
| grid RUN W60-f2-a0.33@5/30 | 1472 | 51 | 107 | 84 | 17.6 (PTB) | 17.6 | -10.6 | -4.2 | 29.7 | 34 / 17 | 4 / 3 | 1 / 0 / 0 | not different |
| grid RUN W10-f1-a0.33@10/60 | 3826 | 61 | 137 | 125 | 28.0 (UAI) | 18.7 | -18.7 | -18.7 | 43.8 | 46 / 13 | 4 / 3 | 1 / 0 / -1 | not different |

**grid, first 10 of the rule's ranking (flags and runs together)**

| cell | fills | coins | ex-UAI money % of base | ex-six % | largest dd % (coin) | dd ex-UAI % | worst coin % | UAI % | AGT % | coins net + / − | outside band ≥30 tr. above / below | diff / ex-UAI / ex-six | by the rule |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| grid W10 f1 a0.33@20/120 | 3711 | 61 | 128 | 82 | 16.9 (ZEREBRO) | 16.9 | -16.1 | -5.8 | 51.5 | 44 / 16 | 5 / 2 | 3 / 2 / 0 | not different (direction fails ex-UAI / ex-six) |
| grid RUN W60-f2-a0.33@5/30 | 1472 | 51 | 107 | 84 | 17.6 (PTB) | 17.6 | -10.6 | -4.2 | 29.7 | 34 / 17 | 4 / 3 | 1 / 0 / 0 | not different |
| grid W60 f2 a0.33@5/30 | 1401 | 51 | 96 | 79 | 17.6 (PTB) | 17.6 | -10.6 | -3.0 | 29.7 | 34 / 17 | 4 / 3 | 1 / 0 / 0 | not different |
| grid W10 f1 a0.33@10/60 | 3455 | 61 | 123 | 98 | 17.6 (UAI) | 16.7 | -15.0 | -8.7 | 41.8 | 46 / 14 | 4 / 2 | 2 / 1 / 0 | not different |
| grid W60 f3 a0.33@20/120 | 869 | 49 | 95 | 70 | 18.9 (PTB) | 18.9 | -14.8 | -0.5 | 26.1 | 38 / 11 | 3 / 4 | -1 / -2 / -2 | not different |
| grid W60 f3 a0.33@10/60 | 860 | 49 | 98 | 81 | 19.0 (PTB) | 19.0 | -14.6 | -1.1 | 25.4 | 36 / 13 | 3 / 4 | -1 / -2 / -2 | not different |
| grid W30 f1 a0.33@20/120 | 3237 | 61 | 142 | 115 | 19.0 (ZEREBRO) | 19.0 | -12.6 | -10.0 | 49.4 | 46 / 14 | 4 / 1 | 3 / 2 / 0 | not different (direction fails ex-UAI / ex-six) |
| grid W30 f1 a0.33@10/60 | 3281 | 61 | 140 | 130 | 19.0 (ZEREBRO) | 19.0 | -13.5 | -10.6 | 44.1 | 43 / 16 | 4 / 2 | 2 / 1 / 0 | not different |
| grid W60 f2 a0.33@20/120 | 1522 | 52 | 107 | 70 | 19.6 (PTB) | 19.6 | -15.6 | -2.8 | 36.0 | 37 / 15 | 4 / 2 | 2 / 1 / 0 | not different |
| grid W60 f1 a0.33@10/60 | 3090 | 61 | 137 | 134 | 20.1 (ZEREBRO) | 20.1 | -11.6 | -9.5 | 36.8 | 43 / 17 | 3 / 3 | 0 / -1 / -2 | not different |

**event, first 10**

| cell | fills | coins | ex-UAI money % of base | ex-six % | largest dd % (coin) | dd ex-UAI % | worst coin % | UAI % | AGT % | coins net + / − | outside band ≥30 tr. above / below | diff / ex-UAI / ex-six | by the rule |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| event W60 f3 a0.33@20/120 | 1490 | 51 | 106 | 50 | 16.7 (LIGHT) | 16.7 | -15.8 | -1.1 | 37.1 | 36 / 14 | 4 / 4 | 0 / -1 / -2 | not different |
| event W20 f3 a0.33@20/120 | 1571 | 51 | 101 | 69 | 16.7 (LIGHT) | 16.7 | -15.7 | -0.9 | 31.4 | 40 / 11 | 4 / 3 | 1 / 0 / -2 | not different |
| event W30 f3 a0.33@20/120 | 1529 | 51 | 111 | 59 | 17.0 (PTB) | 17.0 | -15.7 | -3.8 | 45.5 | 41 / 10 | 4 / 4 | 0 / -1 / -2 | not different |
| event W10 f3 a0.33@20/120 | 1722 | 52 | 109 | 67 | 19.2 (LIGHT) | 19.2 | -18.1 | -10.9 | 30.0 | 38 / 13 | 3 / 3 | 0 / -1 / -3 | not different |
| event W20 f1 a0.33@20/120 | 7282 | 64 | 118 | 72 | 20.5 (LIGHT) | 20.5 | -17.5 | -6.3 | 44.5 | 45 / 19 | 3 / 4 | -1 / -2 / -2 | not different |
| event W30 f1 a0.33@20/120 | 7175 | 64 | 109 | 54 | 20.6 (LIGHT) | 20.6 | -17.7 | -8.6 | 48.1 | 40 / 23 | 4 / 5 | -1 / -2 / -2 | not different |
| event W60 f3 a0.33@10/60 | 1550 | 49 | 98 | -10 | 23.0 (PTB) | 23.0 | -17.6 | -11.5 | 45.0 | 36 / 13 | 3 / 3 | 0 / -1 / -3 | not different |
| event W20 f2 a0.33@20/120 | 3006 | 57 | 133 | 93 | 23.7 (LIGHT) | 23.7 | -20.6 | -1.8 | 41.5 | 42 / 13 | 6 / 4 | 2 / 1 / -1 | not different |
| event W30 f2 a0.33@20/120 | 2967 | 57 | 131 | 110 | 23.7 (LIGHT) | 23.7 | -20.7 | -4.7 | 48.3 | 41 / 15 | 7 / 5 | 2 / 1 / -2 | not different |
| event W60 f2 a0.33@20/120 | 2921 | 57 | 129 | 97 | 23.7 (LIGHT) | 23.7 | -20.5 | -3.6 | 43.3 | 39 / 16 | 6 / 4 | 2 / 1 / -1 | not different |


The 9 grid flag cells called «better» by the rule (more coins outside the band above, ≥ 3) hold the direction with UAI and with the six removed (diff ≥ +3, ex-UAI ≥ +2, ex-six ≥ +1), none of them was run with the gate inside the engine; the nearest runs are «not different» (W10 f1 a0.33@10/60: diff +1; W10 f1 a0.33@20/120: diff +3 but ex-six 0, the direction fails). «Better» here is the number of coins whose net is above the base's band, not the drawdown: e.g. W20 f1 a0.33@10/60 (flag; 3 351 fills = 168 % of the base, dd 20.2 %, ex-UAI money 135 %, diff +3 / +2 / +1) is the one «better» cell that is also inside the 17–21 % drawdown band, with MORE fills than the base. The 2 «worse» grid flag cells have no floor (W30 none a0.2@5/30 and W60 none a0.33@5/30: diff −3). Verdicts by the rule over the 294 ranked cells (`tallies.txt`): grid flags 133 not different / 9 better / 2 worse; event flags 93 not different / 51 worse / 0 better; all 6 runs not different.

Cells with the largest drawdown ≤ 21 % AND ≥ 90 % of the ex-UAI money: 18 grid flag cells, 6 event flag cells, 1 grid run. Of them with fills ≤ 50 % of the base: 4 grid flag cells, 0 runs.

## 3. Flag against run (`flag-vs-run.md`) and floor as flag against floor inside (`floor-flag-vs-engine.md`)

The same cell as a flag on the fills of the pass and as a run with the gate inside the engine:

| cell | fills flag / run | ex-UAI money % flag / run | largest dd % flag / run | different (flag / run) |
|---|---|---|---|---|
| event RUN W60-f3-a0.33@20/120 | 1 490 / 2 108 | 106 / 89 | 16.7 / 37.2 | not different / not different |
| event RUN W20-f3-a0.33@20/120 | 1 571 / 2 249 | 101 / 82 | 16.7 / 38.9 | not different / not different |
| event RUN W30-f3-a0.33@20/120 | 1 529 / 2 177 | 111 / 93 | 17.0 / 32.7 | not different / not different |
| grid RUN W10-f1-a0.33@20/120 | 3 711 / 4 002 | 128 / 146 | 16.9 / 25.3 | not different (direction fails ex-UAI / ex-six) |
| grid RUN W60-f2-a0.33@5/30 | 1 401 / 1 472 | 96 / 107 | 17.6 / 17.6 | not different / not different |
| grid RUN W10-f1-a0.33@10/60 | 3 455 / 3 826 | 123 / 137 | 17.6 / 28.0 | not different / not different |

On the grid clock the flag and the run agree for the winner (17.6 % / 17.6 %) and disagree for the cells that traded the most; on the event clock the engine contradicts the flag in all three: the gate that refuses a fill in a flag is a different order flow from the gate that never places the rung (one reason, not tested: a flagged fill is gone with its rung's single entry, while a gate inside the engine leaves the rung free for the next window). The floor as a flag on the no-floor pass understates the fills (grid W10 f3: 740 flag / 1 538 engine) and overstates the tail cut (grid W10 f3: dd 43.1 / 54.4; event W60 f3: 17.3 / 29.3): this is why the floor sits inside the engine in the ranked grid (the first look with the floor as a flag: no cell of 144 on the event clock kept 90 %).

## 4. The best run per coin (grid RUN W60-f2-a0.33@5/30; layer wk-r2)

51 coins, 1 472 fills; 12 coins have ≥ 30 trades (the others in `best-cell-per-coin.md`, all 51 coins, % of the capital, $ last). «vs base» = outside the coin's own band above / below / inside against the base net on the same capital. `base net %` = the E1 base on the same capital; coins the base did not trade have no base value.

| coin | trades | episodes | net % | gross profit % | gross loss % | max dd % | Sharpe | best trade % | worst trade % | max losses in a row | win % | MFE median % | MAE median % | MAE worst % | base net % | band pp | vs base | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 253 | 145 | 29.71 | 53.79 | -24.08 | 9.54 | 0.40 | 6.68 | -9.78 | 7 | 76.28 | 1.67 | -1.40 | -29.32 | 37.25 | 9.43 | inside | 891 |
| Q | 180 | 97 | 9.37 | 31.80 | -22.43 | 6.12 | 0.28 | 6.70 | -19.05 | 5 | 72.78 | 1.85 | -1.79 | -26.08 | -7.41 | 9.25 | above | 375 |
| AIN | 159 | 88 | 9.61 | 24.32 | -14.71 | 6.62 | 0.19 | 12.08 | -11.98 | 7 | 71.07 | 1.39 | -1.66 | -13.79 | 15.79 | 2.18 | below | 384 |
| IDOL | 110 | 65 | 5.12 | 12.54 | -7.41 | 2.74 | 0.24 | 5.11 | -6.41 | 6 | 66.36 | 1.46 | -1.70 | -11.50 | 0.92 | 6.42 | inside | 231 |
| BULLA | 77 | 44 | 13.17 | 18.67 | -5.50 | 3.31 | 0.39 | 7.95 | -8.84 | 4 | 83.12 | 1.72 | -0.96 | -11.22 | 17.29 | 11.20 | inside | 461 |
| AKE | 62 | 44 | 5.20 | 12.21 | -7.01 | 1.85 | 0.30 | 5.10 | -10.36 | 4 | 72.58 | 1.45 | -1.45 | -12.44 | 8.42 | 2.99 | below | 156 |
| UAI | 55 | 33 | -4.20 | 6.80 | -11.00 | 9.69 | -0.09 | 8.91 | -24.87 | 6 | 67.27 | 1.28 | -1.84 | -30.39 | -51.21 | 19.31 | above | -210 |
| BR | 47 | 29 | 27.06 | 32.37 | -5.31 | 2.34 | 0.35 | 4.16 | -2.45 | 3 | 82.98 | 1.48 | -0.67 | -4.09 | 8.40 | 3.20 | above | 271 |
| IRYS | 45 | 26 | -3.78 | 22.42 | -26.19 | 15.98 | -0.06 | 13.37 | -22.20 | 3 | 71.11 | 1.80 | -2.07 | -34.01 | -0.33 | 13.67 | inside | -76 |
| JCT | 40 | 33 | 3.98 | 9.39 | -5.41 | 3.33 | 0.15 | 2.59 | -5.92 | 3 | 67.50 | 1.19 | -1.04 | -7.16 | 1.40 | 1.38 | above | 80 |
| PARTI | 40 | 26 | 2.29 | 7.48 | -5.19 | 3.27 | 0.08 | 4.58 | -10.91 | 5 | 65.00 | 1.48 | -1.38 | -14.18 | 8.07 | 0.96 | below | 80 |
| PTB | 39 | 21 | -10.63 | 10.84 | -21.47 | 17.60 | -0.10 | 11.05 | -14.80 | 10 | 46.15 | 0.84 | -2.10 | -20.80 | -10.85 | 7.15 | inside | -266 |

Coins net > 0: 34, net < 0: 17; drawdown lower than the base on 15 coins, higher on 14 (the other 22: equal or no base fill). Outside the band: 12 above, 11 below, 28 inside (all 51 coins); ≥ 30 trades: 4 above (Q, UAI, BR, JCT), 3 below (AIN, AKE, PARTI). AGT +29.7 % (base +37.2 %). Net $ pooled over 51 coins: +2 815.04 $ (the layer total; dollars only last).

## 5. The four episodes of the record (`four-episodes.md`; by coin and UTC entry date; net % of the coin's capital)

| episode | base fills | base net % | run fills | run net % |
|---|---|---|---|---|
| UAI 08.11 (base: 10 fills, one stack) | 16 | −29.1 | 8 | +0.3 |
| SIREN 16.10 | 24 | −11.7 | 11 | −4.0 |
| Q 27.10 | 44 | −8.0 | 41 | +1.8 |
| IRYS 23.10 | 8 | 0.0 | 26 | +5.0 |

## 6. Marginals over the 144 ranked flag cells per clock (`marginals.md`; the other axes free)

Grid clock: by W the median largest drawdown falls 30.4 → 27.9 → 27.8 → 22.3 % (W 10 → 60) with the cells keeping ≥ 90 % 27 / 32 / 27 / 33 of 36; by floor none 30.5 (15 of 36 keep ≥ 90 %), 1 % 27.9 (36), 2 % 25.9 (36), 3 % 25.0 (32); by gate none 41.6, d10 27.5, a0.2 34.0 / 27.4 / 30.2 (windows 5/30, 10/60, 20/120), a0.33 22.9 / 22.4 / 21.1. Event clock: only 59 of 144 flag cells keep ≥ 90 % (none of the 36 with no floor); by gate the same order (a0.33@20/120: 12 of 16 keep ≥ 90 %, median 23.7 %).

## 7. Algorithm (for the card gate)

Each rung j = 1…10 a side stands at j × V beyond the W-s extreme of the leg (V = the largest 1-s range in the last W s), a maker entry of 500 $; the exit is a limit at the live Kalman centre; no stop, no timeout; one order per price across windows; no re-entry; the entry is refused if the target is already passed. **R2 adds:** (a) the floor in % of the price: the first rung is not nearer than f % of the price (`dfloor = 1`, `gs = f / 100 × centre` on the grid; `f × centre` on the event clock), replacing the coin's own p15 floor in σ; (b) the depth gate: a rung stands only if its distance from the live centre ≤ dmax × V (10 or 15); (c) the approach share gate: R_short / R_long (the range over the last 5 / 10 / 20 s over the last 30 / 60 / 120 s) ≥ 0.2 or 0.33; on the grid a per-second mask, on the event clock the ladder is not placed. Code: `wick_r2_kernel.py` (numba, both clocks), `wick_r2.py` (driver), `wick_r2_agg.py` (tables, rule, ranking), `run_wick_r2.sh`; 7 tests pass (`test_wick_r2.py`: event kernel with everything off = R1 `place_pass` / `machines_r1`; grid with everything off = E1 `gen_candidates`; floor and depth gate; share gate and row shares; grid floor %, depth gate, share mask).

## 8. Weak points / not checked

- ONE month, seen data; the best of 144 cells per clock chosen by the rule on that month (look-elsewhere); no second month; nothing registered, no critic record.
- The flags are a biased approximation of the engine (section 3); the ranking of 288 cells is by flags, only the 3 best per clock were run; cells not run (the 4 half-the-fills grid flag cells W60 f3 …) are unconfirmed.
- The ex-UAI money is a pooled share (a cost column); the drawdown of the winner sits on PTB (39 trades).
- The orders column is a rung-seconds upper bound on the grid (not comparable with the event clock's placed orders); the event runs' median messages per coin are 332–362 against 77.5 for the event reference (not explained); messages were not measured on the grid, only the upper bound.
- The layer's band on the chart is drawn for the base ladder (window 10 s, own p15 floor, no gate), not for the best run.
- The event reference here is 8 522 fills (entry cut), R1's 8 532 includes 10 entries outside the month.
- Floor and depth gate as % of the price: the price used is the live Kalman centre at the placement; the order's price tick rounding as in E1.
- Not checked: depth gate in V on the event clock beyond d10 / d15; share windows other than 5/30, 10/60, 20/120; floor beyond 3 %; two gates together; the winner on a second month / on a different phase of the grid (the band bounds it only).

## 9. Development (a direction, not a closure)

What works: floors in % (1 / 2 %) keep the money on the grid clock in every cell; the approach share ≥ 0.33 cuts the tail without the money; the best run is a readable cell (W60, 2 %, share on 5 / 30 s) with a 74 % fills count and the bad episodes cut. What does not carry over: the event clock's flags; the drawdown 17–21 % with half the fills. To try next: (1) the 4 half-the-fills grid flag cells (W60 f3 …) as RUNS with the gate inside; (2) the winner on the second month (R7); (3) R3 cap × re-entry on the winner's gate (a later executor, the chain of the plan); (4) the share gate on the event clock as a placement rule with its own memory instead of a window ratio.

## 10. Files, commands, wall

Data dir: this directory. `cells-summary-final.md|csv` (every cell), `ranking-final.json`, `tallies.txt`, `notes-final.txt`, `cell-counts.txt`, `flag-vs-run.md|csv`, `floor-flag-vs-engine.md`, `marginals.md`, `best-cell-per-coin.md|csv`, `best.json`, `four-episodes.md`, `windows-status.txt`, `band-grid-one-capital.csv`, `per-coin-all-cells-final.csv.gz`, `v1-floor-as-flag/` (the first look: 288 cells, not ranked), `layer-run/` (`fills.csv.gz`, `per-coin-last-2-months.csv` for the page), `logs/`.

Code (`tools/p42/tk1125/`): `wick_r2_kernel.py`, `wick_r2.py`, `wick_r2_agg.py`, `run_wick_r2.sh`, `test_wick_r2.py`; layer registration edits: `wick_page_runs.py`, `wick_trades_export.py`, `wick_page_layers.json`, `tools/p42/trades-app/src/App.tsx`.

Commands (srv, `/data/tk1125/code-r2`, 8 processes, `systemd-run --property=Nice=19 --property=MemoryMax=40G`): `R2_CLOCK=<grid|event> R2_TAG=<tag> R2_CELLS="W:floor:gate,…" NPROC=8 bash run_wick_r2.sh`; `python wick_r2_agg.py flags <dir> <out>`; `python wick_r2_agg.py final <dir with flags + runs> <out>`.

Wall (measured, srv, 8 processes): first look grid 5 passes 118 s, event 5 passes 128 s; ranked grid flags 17 passes 218 s, event flags 17 passes 339 s; grid runs 3 cells 93 s, event runs 3 cells 98 s; tests 39 s; engine in all ≈ 1 175 s for 60 cell-runs = 19.6 s per cell-run against the R1 base 13.7 s per cell-run (1.4×; probably the six share deques and the 120-s reach back, not profiled); aggregation 60–90 s per run.

## 11. Layer wk-r2 (page `#trades/wk-r2/0`)

Data = the best run (grid RUN W60-f2-a0.33@5/30): 1 472 fills (756 long / 716 short), 51 coins, Σ +2 815.04 $ (pooled; dollars last), period of the page's layers 14.09–13.11.2026 by entry (the run's fills lie in 14.10–13.11). Export (`wick_trades_export.py --layers r2`, srv, 8 processes, WALL 99 s, `logs/export.log`): the per-coin $ reconcile to `r2_usd` max |page $ − csv $| = 0.000000000; 1 472 of 1 472 fills return the stored $ to the cent; the tape print at the entry and at the exit found for 1 472 of 1 472; the centre at the fill equals the stored one for 1 472 of 1 472.

**The band drawn on the chart is the base ladder (W 10 s, the coin's own p15 floor, no gate), not this run's:** only 383 of the 1 472 resting fills have a level equal to a drawn rung (388 within one tick); the layer's note on the page says so. The rungs of this run stand from the 60-s extreme, not nearer than 2 % of the price to the centre, and only while the 5/30-s approach share ≥ 0.33.

**Publish (measured):** `publish.sh --no-restart` from `907dda282` (HEAD contains master, tools/p42 clean), one run, no concurrent publish (checked: no `publish.sh` / `build.sh` process before the start); the live registry holds 29 `wk-` names in the served `trades.js` (the 28 of R1 + `wk-r2`); `md5: all 20 files = 907dda282` (`logs/publish.log`); `wk-r2/trades/index.json` served with HTTP 200, 1 474 files in `wk-r2/trades`.

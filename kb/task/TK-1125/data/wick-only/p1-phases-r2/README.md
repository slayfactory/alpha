# TK-1125 round 2, row P1 — the R2 base and R0's gate cell at the four grid phases (executor, 18.12.2026)

**Result (label: измерено — a count on one month, 14.10–13.11.2026 by UTC entry date, seen data, nothing registered, no critic record; my reading, a direction, not a closure; % of the coin's one capital, the E1 base's; ex-UAI money in $ is the cost column only).**
**(1) The R2 base's 17.6 % / 107 % is the best of its four phases on both numbers.** Largest drawdown at phase +0 / +250 / +500 / +750 ms: **17.6 / 32.4 / 39.9 / 24.9 %** (range 22.3 pp; the leader at the three new phases is IRYS, +0 PTB); ex-UAI money against the ungated reference of the same phase: **106.7 / 74.1 / 70.2 / 62.9 %** (range 43.7 pp). With the six heaviest coins out the money is 83.7 / 27.9 / 4.0 / 38.0 %.
**(2) R0's gate cell is the steadier one:** largest drawdown **13.7 / 15.7 / 14.5 / 14.0 %** (range 2.0 pp), money **90.9 / 79.8 / 119.6 / 87.4 %** of the same phase (107.3 / 117.2 / 111.1 % of the E1 base at phase 0 for the three new phases; range 39.8 pp on the same-phase denominator). Its drawdown is lower than the R2 base's at 4 of 4 phases (by 3.9 / 16.7 / 25.3 / 10.9 pp); its money is higher at 3 of 4.
**(3) Are 17.6 / 13.7 % and 107 / 90.9 % apart? No by the rule I wrote before the numbers were read** (same sign at all four phases and the smallest paired gap larger than the larger of the two cells' own phase ranges): the drawdown gap is 3.9 pp at its smallest against the R2 base's own range of 22.3 pp; the money gap changes sign (+15.8 / −5.7 / −49.4 / −24.5 pp). The thesis's yardstick (the reference's own range, 5.0 pp ex-UAI drawdown and 36 pp of money) gives the same answer. The reading beyond the rule is one-sided: the 3.9 pp at phase 0 is the smallest gap of four, and R0's gate cell is the lower tail at every phase.
**(4) The critic's §1.2 tail rule with its null** (episode-level random refusal of the same phase's reference at the cell's own fill share, 1 000 draws, seed 7): R0's gate cell is «lower» (ten worst episodes without UAI below the null's p5) at **4 of 4 phases** (44.6 / 37.1 / 43.8 / 42.9 pp against p5 46.8 / 40.2 / 57.7 / 49.6; episodes < −2 % without UAI below p5 at 1 of 4; the book's drawdown below p5 at 4 of 4: 9.0 / 9.4 / 9.6 / 8.4 % against 10.6 / 12.0 / 15.6 / 12.4); the R2 base is «lower» at **0 of 4** and has MORE episodes worse than −2 % without UAI than the null's p95 at all four (29 / 21 / 30 / 29 against p95 25 / 18 / 26 / 25). The money against the null's p95 (episode-level): the R2 base 0 of 4 (phase 0: 3 025 $ against 3 097 $), R0's gate cell 1 of 4 (phase +500: 3 325 $ against 2 902 $); at the fill-level null the R2 base is above p95 at phase 0 and R0's cell at three phases.
**(5) What this does to spec v3:** the base of record «R2 W60 / floor 2 % / share ≥ 0.33 on 5 / 30 s: 17.6 % at 107 %» is one draw of four; its tail at the other phases is the R2 ladder's own (IRYS 24.10 01:25: −16.0 / −25.9 / −23.3 / −10.8 % of the coin's capital in 3 / 5 / 4 / 2 fills; PTB 22.10 08:35 −13.4 / −15.1 / −18.1 / −10.5 %). R0's gate cell (W10 / own p15 floor / share ≥ 0.33 on 10 / 60 s) keeps 13.7–15.7 % at all four. This run names no base of record: the sample of the tail is still one coin-week (critic §3) and the fill model is not measured (P2).

Owner words (brief): «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»

## What was run (algorithm)

- Month 14.10–13.11.2026, 1 835 armed windows, h6c ladder, the 1-s grid clock; the grid origin of every window is shifted by +0 / +250 / +500 / +750 ms (`w0 + phase`, as P1a). One order per price across windows, no re-entry, the cap across windows, maker 0.014 %, taker 0.035 %, 4 ms, 500 $ a position, one capital per coin (the E1 base's, 56 coins; the coins outside it keep their own capital, marked `*`).
- **R2 base** = `wick_r2.py` (R2_PHASE) cell `60:2:a0.33@0` (W 60 s, floor 2 % of the price, approach share ≥ 0.33 on 5 / 30 s, the gate inside the engine as a per-second mask).
- **R0's gate cell** = `wick_r3.py` (R3_PHASE) cell `0.33:0:1:0` (the E1 ladder W10 with the coin's own p15 floor, approach share R10 / R60 ≥ 0.33 as a gate on the fill, no cap, no re-entry) — the engine run that reproduced the flag cell on 56 of 56 coins.
- **Reference** = the ungated E1 base at the same phase, run by both drivers (cell `10:p15:none` and `0:0:1:0`), the null's pool and the money denominator. 8 passes (4 phases × 2 drivers) of two cells each = 16 cell-runs: the 6 asked (R2 base and R0's gate cell at +250 / +500 / +750) + the two cells at +0 (reproduction of the stored runs) + the reference at every phase in both drivers (the null's pool, the money denominator and a cross-check). Deviation: 10 cell-runs beyond the six asked, all for checks and the denominators.
- Tables, the tail rule, the null and the «apart» rule: `tools/p42/tk1125/wick_p1r2_agg.py` (definitions in its docstring, fixed before the numbers were read); the engine commands: `tools/p42/tk1125/run_p1_phases_r2.sh`.

## Checks (blind, before reading the cells)

| check | result |
|---|---|
| phase +0 reproduces the stored runs, counts by entry date | 1 998 / 1 472 / 1 357 fills (reference / R2 base / R0 gate cell) = the stored runs; smoke on PTB + LYN: 57 of 57 and 80 of 80 and 46 of 46 fills equal by (coin, entry, exit, net) |
| the reference at every phase against the stored P1a phases of the E1 base (R0 one-capital file), per coin | see below: 56 of 56 coins equal at all four phases (trades and net $ to the stored rounding of 0.1 $); the one coin outside the stored table (BUSDT, no base capital) adds 3 / 4 / 1 fills at +250 / +500 / +750 |
| the reference of the two drivers equal at every phase | yes, 4 of 4 (fill by fill) |
| the critic's phase-0 counts | episodes < −2 % 33 (29 without UAI) / 30 (29) / book drawdown 33.0 / 11.1 % = the record's §1.1 and §1.3 |
| tests of the touched modules | `test_wick_r2.py` + `test_wick_r3.py` on srv: 12 passed |

| phase ms | coins in the stored table | coins equal (trades and net $) | fills stored / mine | ex-UAI money $ stored / mine | coin only in mine | both drivers equal |
|---|---|---|---|---|---|---|
| 0 | 56 | 56 | 1998 / 1998 | 2836.3 / 2836.3 | - (0 fills, 0.0 $) | True |
| 250 | 56 | 56 | 2070 / 2070 | 3808.7 / 3808.8 | BUSDT (3 fills, 7.1 $) | True |
| 500 | 56 | 56 | 2101 / 2101 | 2770.6 / 2770.6 | BUSDT (4 fills, 9.1 $) | True |
| 750 | 56 | 56 | 2041 / 2041 | 3605.8 / 3605.8 | BUSDT (1 fills, -0.5 $) | True |

## A. Per phase and cell

| phase ms | cellname | fills | coins | largest dd % | largest dd % ex-UAI | book dd % of book capital (all / ex-UAI) | episodes: all / < -2 % / < -2 % ex-UAI / < -5 % | ten worst episodes, loss pp (all / ex-UAI) | coins with a lower / higher dd than the reference | ex-UAI money $ | ex-UAI money % of the same-phase reference | % of the E1 base at phase 0 | money % with the six heaviest out |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | ungated reference (E1 base) | 1998 | 56 | 53.6 (UAI) | 22.6 (Q) | 33.0 / 10.6 | 971 / 33 / 29 / 9 | 117.0 / 76.9 |  /  (big  / ) | 2836 | 100.0 | 100.0 | 100.0 |
| 0 | R2 base | 1472 | 51 | 17.6 (PTB) | 17.6 (PTB) | 11.1 / 8.1 | 881 / 30 / 29 / 6 | 73.2 / 69.6 | 26 / 21 (big 12 / 5) | 3025 | 106.7 | 106.7 | 83.7 |
| 0 | R0 gate cell | 1357 | 54 | 13.7 (LYN) | 13.7 (LYN) | 9.0 / 9.0 | 757 / 17 / 16 / 4 | 48.2 / 44.6 | 23 / 3 (big 14 / 2) | 2578 | 90.9 | 90.9 | 79.6 |
| 250 | ungated reference (E1 base) | 2073 | 54 | 55.3 (UAI) | 20.6 (Q) | 35.3 / 14.1 | 974 / 26 / 21 / 7 | 110.9 / 67.1 |  /  (big  / ) | 3816 | 100.0 | 134.5 | 100.0 |
| 250 | R2 base | 1508 | 52 | 32.4 (IRYS) | 32.4 (IRYS) | 22.8 / 22.8 | 891 / 22 / 21 / 5 | 85.2 / 78.8 | 26 / 23 (big 12 / 5) | 2826 | 74.1 | 99.6 | 27.9 |
| 250 | R0 gate cell | 1438 | 52 | 15.7 (PTB) | 15.7 (PTB) | 9.4 / 6.8 | 772 / 14 / 13 / 2 | 41.3 / 37.1 | 25 / 3 (big 13 / 3) | 3044 | 79.8 | 107.3 | 65.1 |
| 500 | ungated reference (E1 base) | 2105 | 54 | 56.6 (UAI) | 25.6 (Q) | 36.3 / 15.7 | 958 / 35 / 30 / 14 | 124.2 / 88.4 |  /  (big  / ) | 2780 | 100.0 | 98.0 | 100.0 |
| 500 | R2 base | 1571 | 53 | 39.9 (IRYS) | 39.9 (IRYS) | 32.1 / 32.1 | 897 / 32 / 30 / 8 | 96.4 / 92.6 | 27 / 19 (big 13 / 4) | 1951 | 70.2 | 68.8 | 4.0 |
| 500 | R0 gate cell | 1448 | 54 | 14.5 (Q) | 14.5 (Q) | 9.6 / 9.6 | 764 / 16 / 15 / 3 | 45.2 / 43.8 | 22 / 2 (big 14 / 2) | 3325 | 119.6 | 117.2 | 82.1 |
| 750 | ungated reference (E1 base) | 2042 | 53 | 42.5 (UAI) | 24.3 (Q) | 29.4 / 17.2 | 968 / 32 / 29 / 10 | 104.5 / 74.6 |  /  (big  / ) | 3605 | 100.0 | 127.1 | 100.0 |
| 750 | R2 base | 1503 | 52 | 24.9 (IRYS) | 24.9 (IRYS) | 15.6 / 15.6 | 877 / 30 / 29 / 9 | 67.9 / 65.6 | 25 / 21 (big 12 / 5) | 2268 | 62.9 | 80.0 | 38.0 |
| 750 | R0 gate cell | 1428 | 53 | 14.0 (PTB) | 14.0 (PTB) | 8.4 / 8.4 | 767 / 19 / 18 / 4 | 45.3 / 42.9 | 22 / 2 (big 12 / 2) | 3151 | 87.4 | 111.1 | 67.2 |

Money is the cost column; the denominator is the ungated reference of the SAME phase («same-phase») or the E1 base at phase +0 (2 836 $, the spec's). The spec's 107 % counted two fills entered outside the month (13 $): by entry date 14.10–13.11 it is 106.7 %. Reference rows: its own ex-UAI money is 2 836 / 3 816 / 2 780 / 3 605 $ (100 / 134.5 / 98.0 / 127.1 % of phase +0) and its largest drawdown without UAI 22.6 / 20.6 / 25.6 / 24.3 % (range 5.0 pp), = the critic's §1.5 numbers.

## B. Are they apart? (paired by phase)

| stat | r2_by_phase | r0_by_phase | ref_by_phase | diff_by_phase | r2_range | r0_range | ref_range | same_sign | min_abs_diff | apart | apart_vs_ref_range |
|---|---|---|---|---|---|---|---|---|---|---|---|
| largest dd % | 17.6 / 32.4 / 39.9 / 24.9 | 13.7 / 15.7 / 14.5 / 14.0 | 53.6 / 55.3 / 56.6 / 42.5 | +3.9 / +16.7 / +25.3 / +10.9 | 22.3 | 2.0 | 14.1 | True | 3.9 | False | False |
| largest dd % ex-UAI | 17.6 / 32.4 / 39.9 / 24.9 | 13.7 / 15.7 / 14.5 / 14.0 | 22.6 / 20.6 / 25.6 / 24.3 | +3.9 / +16.7 / +25.3 / +10.9 | 22.3 | 2.0 | 5.0 | True | 3.9 | False | False |
| ex-UAI money, % of the same-phase reference | 106.7 / 74.1 / 70.2 / 62.9 | 90.9 / 79.8 / 119.6 / 87.4 | 100.0 / 100.0 / 100.0 / 100.0 | +15.8 / -5.7 / -49.4 / -24.5 | 43.7 | 39.8 | 0.0 | False | 5.7 | False | False |
| ex-UAI money, % of the E1 base at phase 0 | 106.7 / 99.6 / 68.8 / 80.0 | 90.9 / 107.3 / 117.2 / 111.1 | 100.0 / 134.5 / 98.0 / 127.1 | +15.8 / -7.7 / -48.4 / -31.1 | 37.9 | 26.3 | 36.5 | False | 7.7 | False | False |
| episodes < -2 % ex-UAI | 29.0 / 21.0 / 30.0 / 29.0 | 16.0 / 13.0 / 15.0 / 18.0 | 29.0 / 21.0 / 30.0 / 29.0 | +13.0 / +8.0 / +15.0 / +11.0 | 9.0 | 5.0 | 9.0 | True | 8.0 | False | False |
| ten worst episodes loss pp ex-UAI | 69.6 / 78.8 / 92.6 / 65.6 | 44.6 / 37.1 / 43.8 / 42.9 | 76.9 / 67.1 / 88.4 / 74.6 | +25.0 / +41.8 / +48.8 / +22.7 | 27.0 | 7.5 | 21.3 | True | 22.7 | False | True |
| book dd % of book capital | 11.1 / 22.8 / 32.1 / 15.6 | 9.0 / 9.4 / 9.6 / 8.4 | 33.0 / 35.3 / 36.3 / 29.4 | +2.1 / +13.4 / +22.5 / +7.2 | 20.9 | 1.1 | 6.9 | True | 2.1 | False | False |

## C. The tail rule of the record's §1.2 read per phase and cell

«Lower» = below the null's p5 on (i) or (ii) without UAI (UAI = the reference's worst coin, named in advance; the R2 base's own tail coin at three phases is IRYS and is NOT removed: it is the ladder's own tail). The null at the cell's own fill share q; both readings (episode-level = the rule, fill-level = the looser).

| phase ms | cell | null | refused | (i) episodes < -2 % ex-UAI: obs / null p5 / p50 | (i) below p5 | (ii) ten worst ex-UAI, pp: obs / p5 / p50 | (ii) below p5 | LOWER by the rule | (iii) book dd %: obs / p5 / p50 | money ex-UAI $: obs / p95 | money above p95 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | R2 base | episode | 26.3 % | 29 / 17 / 21 | no | 69.6 / 49.5 / 67.7 | no | no | 11.1 / 10.8 / 30.5 | 3025 / 3097 | no |
| 0 | R2 base | fill | 26.3 % | 29 / 16 / 20 | no | 69.6 / 51.4 / 60.3 | no | no | 11.1 / 23.1 / 32.8 | 3025 / 2576 | yes |
| 0 | R0 gate cell | episode | 32.1 % | 16 / 16 / 20 | no | 44.6 / 46.8 / 64.3 | yes | yes | 9.0 / 10.6 / 29.6 | 2578 / 3001 | no |
| 0 | R0 gate cell | fill | 32.1 % | 16 / 14 / 18 | no | 44.6 / 47.0 / 56.3 | yes | yes | 9.0 / 21.6 / 32.3 | 2578 / 2435 | yes |
| 250 | R2 base | episode | 27.3 % | 21 / 12 / 15 | no | 78.8 / 42.0 / 58.1 | no | no | 22.8 / 14.1 / 33.3 | 2826 / 3712 | no |
| 250 | R2 base | fill | 27.3 % | 21 / 11 / 15 | no | 78.8 / 44.3 / 52.3 | no | no | 22.8 / 23.5 / 33.5 | 2826 / 3244 | no |
| 250 | R0 gate cell | episode | 30.6 % | 13 / 11 / 15 | no | 37.1 / 40.2 / 56.9 | yes | yes | 9.4 / 12.0 / 32.3 | 3044 / 3652 | no |
| 250 | R0 gate cell | fill | 30.6 % | 13 / 11 / 14 | no | 37.1 / 42.0 / 50.3 | yes | yes | 9.4 / 22.4 / 33.2 | 3044 / 3132 | no |
| 500 | R2 base | episode | 25.4 % | 30 / 19 / 22 | no | 92.6 / 61.5 / 76.9 | no | no | 32.1 / 15.7 / 36.3 | 1951 / 3068 | no |
| 500 | R2 base | fill | 25.4 % | 30 / 19 / 23 | no | 92.6 / 59.4 / 68.3 | no | no | 32.1 / 25.8 / 35.5 | 1951 / 2522 | no |
| 500 | R0 gate cell | episode | 31.2 % | 15 / 16 / 21 | yes | 43.8 / 57.7 / 73.9 | yes | yes | 9.6 / 15.6 / 35.0 | 3325 / 2902 | yes |
| 500 | R0 gate cell | fill | 31.2 % | 15 / 18 / 21 | yes | 43.8 / 54.3 / 63.8 | yes | yes | 9.6 / 24.1 / 35.1 | 3325 / 2418 | yes |
| 750 | R2 base | episode | 26.4 % | 29 / 17 / 21 | no | 65.6 / 51.3 / 66.2 | no | no | 15.6 / 12.5 / 29.1 | 2268 / 3606 | no |
| 750 | R2 base | fill | 26.4 % | 29 / 17 / 21 | no | 65.6 / 49.7 / 58.0 | no | no | 15.6 / 18.4 / 27.9 | 2268 / 3161 | no |
| 750 | R0 gate cell | episode | 30.1 % | 18 / 16 / 20 | no | 42.9 / 49.6 / 64.7 | yes | yes | 8.4 / 12.4 / 28.5 | 3151 / 3495 | no |
| 750 | R0 gate cell | fill | 30.1 % | 18 / 16 / 20 | no | 42.9 / 47.3 / 55.7 | yes | yes | 8.4 / 18.4 / 27.5 | 3151 / 3043 | yes |

Full null rows (all eight statistics, both readings): `null-phase-cell.csv`; the observed values per phase and cell: `summary-phase-cell.csv`.

## D. Per coin — the coins that lead the tail (all columns, % of the coin's capital, $ last)

`*` = the coin has no E1 base capital (its own capital is used). All 56 coins, every phase and cell: `per-coin-tables.md`; the same as csv: `per-coin-phase-cell.csv`.

| coin | phase ms | cell | trades | net % | gross profit % / loss % | max dd % | Sharpe | best / worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| PTB | 0 | R2 base | 39 | -10.63 | 10.84 / -21.47 | 17.60 | -0.10 | 11.05 / -14.80 | 10 | 46.2 | 0.84 / 0.00 | -2.10 / -20.80 | 2500 | -265.7 |
| PTB | 250 | R2 base | 37 | -19.50 | 7.04 / -26.54 | 22.95 | -0.15 | 11.04 / -14.69 | 11 | 40.5 | 0.91 / 0.00 | -2.82 / -19.39 | 2500 | -487.4 |
| PTB | 500 | R2 base | 43 | -18.45 | 10.08 / -28.53 | 25.06 | -0.13 | 11.05 / -15.27 | 10 | 37.2 | 0.39 / 0.00 | -2.62 / -19.87 | 2500 | -461.3 |
| PTB | 750 | R2 base | 36 | -7.06 | 12.98 / -20.04 | 16.72 | -0.07 | 11.92 / -14.31 | 9 | 47.2 | 1.24 / 0.00 | -2.36 / -18.90 | 2500 | -176.5 |
| PTB | 0 | R0 gate | 20 | -12.77 | 1.70 / -14.47 | 13.62 | -0.20 | 3.33 / -13.37 | 7 | 40.0 | 0.48 / 0.00 | -2.91 / -18.03 | 2500 | -319.2 |
| PTB | 250 | R0 gate | 25 | -14.06 | 2.63 / -16.69 | 15.73 | -0.19 | 3.33 / -12.78 | 6 | 44.0 | 0.49 / 0.00 | -2.84 / -17.90 | 2500 | -351.5 |
| PTB | 500 | R0 gate | 19 | -11.19 | 2.20 / -13.38 | 13.08 | -0.19 | 3.64 / -12.70 | 7 | 31.6 | 0.15 / 0.00 | -3.01 / -17.44 | 2500 | -279.7 |
| PTB | 750 | R0 gate | 19 | -11.16 | 2.82 / -13.98 | 13.98 | -0.18 | 4.07 / -13.39 | 12 | 36.8 | 0.31 / 0.00 | -3.06 / -18.03 | 2500 | -279.0 |
| IRYS | 0 | R2 base | 45 | -3.78 | 22.42 / -26.19 | 15.98 | -0.06 | 13.37 / -22.20 | 3 | 71.1 | 1.80 / 0.04 | -2.07 / -34.01 | 2000 | -75.5 |
| IRYS | 250 | R2 base | 49 | -18.71 | 21.08 / -39.79 | 32.39 | -0.16 | 11.76 / -25.41 | 5 | 69.4 | 1.73 / 0.16 | -2.07 / -59.33 | 2000 | -374.2 |
| IRYS | 500 | R2 base | 46 | -28.41 | 16.70 / -45.11 | 39.87 | -0.24 | 7.96 / -27.56 | 4 | 67.4 | 1.65 / 0.24 | -1.75 / -61.55 | 2000 | -568.3 |
| IRYS | 750 | R2 base | 51 | -15.60 | 18.03 / -33.63 | 24.93 | -0.23 | 11.86 / -26.68 | 3 | 68.6 | 1.59 / 0.41 | -2.06 / -60.32 | 2000 | -312.0 |
| IRYS | 0 | R0 gate | 14 | -0.68 | 7.25 / -7.93 | 4.48 | -0.05 | 13.15 / -8.26 | 3 | 50.0 | 2.74 / 0.71 | -4.19 / -37.33 | 2000 | -13.7 |
| IRYS | 250 | R0 gate | 15 | 9.67 | 11.13 / -1.46 | 0.90 | 0.25 | 18.87 / -3.60 | 2 | 73.3 | 3.22 / 0.76 | -2.43 / -9.46 | 2000 | 193.4 |
| IRYS | 500 | R0 gate | 13 | 8.41 | 9.80 / -1.39 | 0.89 | 0.27 | 18.61 / -3.54 | 2 | 69.2 | 2.68 / 0.84 | -1.80 / -9.38 | 2000 | 168.3 |
| IRYS | 750 | R0 gate | 13 | 0.44 | 6.87 / -6.43 | 3.46 | 0.04 | 13.54 / -10.17 | 3 | 53.8 | 2.44 / 0.67 | -2.87 / -15.36 | 2000 | 8.7 |
| LYN | 0 | R2 base | 18 | -2.66 | 2.73 / -5.39 | 2.66 | -0.20 | 5.08 / -6.66 | 4 | 44.4 | 1.32 / 0.00 | -2.80 / -14.08 | 2500 | -66.4 |
| LYN | 250 | R2 base | 12 | -2.92 | 0.51 / -3.42 | 3.07 | -0.24 | 2.50 / -6.66 | 4 | 16.7 | 1.06 / 0.10 | -2.40 / -14.08 | 2500 | -72.9 |
| LYN | 500 | R2 base | 10 | -0.43 | 2.75 / -3.18 | 1.52 | -0.04 | 6.33 / -6.62 | 2 | 40.0 | 1.30 / 0.10 | -3.12 / -14.04 | 2500 | -10.7 |
| LYN | 750 | R2 base | 11 | -4.46 | 1.04 / -5.50 | 4.46 | -0.28 | 5.19 / -6.66 | 5 | 9.1 | 1.02 / 0.00 | -3.32 / -14.08 | 2500 | -111.6 |
| LYN | 0 | R0 gate | 26 | -13.72 | 1.60 / -15.32 | 13.72 | -0.32 | 2.51 / -9.30 | 7 | 30.8 | 0.58 / 0.00 | -3.82 / -16.51 | 2500 | -343.0 |
| LYN | 250 | R0 gate | 23 | -7.24 | 1.37 / -8.61 | 7.24 | -0.29 | 2.02 / -9.30 | 5 | 34.8 | 0.82 / 0.00 | -1.08 / -16.51 | 2500 | -181.0 |
| LYN | 500 | R0 gate | 24 | -6.40 | 3.22 / -9.63 | 6.70 | -0.26 | 6.28 / -9.30 | 4 | 50.0 | 0.71 / 0.00 | -0.86 / -16.51 | 2500 | -160.1 |
| LYN | 750 | R0 gate | 27 | -11.14 | 2.51 / -13.65 | 11.14 | -0.32 | 5.53 / -9.30 | 5 | 37.0 | 0.75 / 0.00 | -1.84 / -16.51 | 2500 | -278.5 |
| Q | 0 | R2 base | 180 | 9.37 | 31.80 / -22.43 | 6.12 | 0.28 | 6.70 / -19.05 | 5 | 72.8 | 1.85 / 0.11 | -1.79 / -26.08 | 4000 | 374.6 |
| Q | 250 | R2 base | 191 | 18.13 | 36.94 / -18.80 | 3.68 | 0.41 | 6.93 / -17.73 | 4 | 74.3 | 1.80 / 0.00 | -2.09 / -23.35 | 4000 | 725.4 |
| Q | 500 | R2 base | 203 | 12.65 | 37.72 / -25.07 | 9.39 | 0.21 | 7.68 / -19.32 | 5 | 71.9 | 1.71 / 0.00 | -1.77 / -23.36 | 4000 | 506.1 |
| Q | 750 | R2 base | 163 | -0.04 | 27.98 / -28.02 | 9.66 | -0.00 | 7.60 / -28.38 | 6 | 69.3 | 1.56 / 0.00 | -1.69 / -33.09 | 4000 | -1.5 |
| Q | 0 | R0 gate | 177 | 5.47 | 28.60 / -23.12 | 12.90 | 0.06 | 7.23 / -19.05 | 6 | 68.4 | 1.42 / 0.00 | -1.62 / -26.22 | 4000 | 219.0 |
| Q | 250 | R0 gate | 173 | 12.74 | 32.16 / -19.42 | 14.22 | 0.14 | 7.05 / -16.53 | 7 | 72.3 | 1.50 / 0.00 | -1.84 / -25.59 | 4000 | 509.8 |
| Q | 500 | R0 gate | 196 | 10.09 | 32.71 / -22.62 | 14.54 | 0.11 | 7.42 / -19.32 | 6 | 70.4 | 1.30 / 0.00 | -1.51 / -22.12 | 4000 | 403.6 |
| Q | 750 | R0 gate | 184 | 6.34 | 29.79 / -23.44 | 13.82 | 0.07 | 7.40 / -19.03 | 8 | 69.0 | 1.29 / 0.00 | -1.55 / -26.18 | 4000 | 253.8 |
| UAI | 0 | R2 base | 55 | -4.20 | 6.80 / -11.00 | 9.69 | -0.09 | 8.91 / -24.87 | 6 | 67.3 | 1.28 / 0.00 | -1.84 / -30.39 | 5000 | -210.2 |
| UAI | 250 | R2 base | 71 | -1.93 | 10.93 / -12.86 | 10.71 | -0.03 | 8.76 / -24.87 | 7 | 76.1 | 1.75 / 0.00 | -1.20 / -30.39 | 5000 | -96.5 |
| UAI | 500 | R2 base | 68 | -4.55 | 10.43 / -14.98 | 13.61 | -0.06 | 8.91 / -24.68 | 7 | 69.1 | 1.84 / 0.00 | -2.15 / -30.06 | 5000 | -227.7 |
| UAI | 750 | R2 base | 62 | -0.27 | 10.09 / -10.36 | 9.13 | -0.01 | 8.91 / -24.56 | 3 | 79.0 | 1.79 / 0.00 | -1.49 / -30.06 | 5000 | -13.4 |
| UAI | 0 | R0 gate | 35 | -1.21 | 6.23 / -7.44 | 6.63 | -0.03 | 7.18 / -23.78 | 4 | 68.6 | 2.30 / 0.03 | -1.67 / -29.25 | 5000 | -60.4 |
| UAI | 250 | R0 gate | 33 | 0.36 | 7.68 / -7.32 | 6.94 | 0.01 | 9.97 / -23.78 | 4 | 75.8 | 2.39 / 0.19 | -1.75 / -29.25 | 5000 | 18.0 |
| UAI | 500 | R0 gate | 38 | 1.06 | 7.61 / -6.55 | 5.04 | 0.04 | 7.82 / -23.90 | 3 | 84.2 | 2.11 / 0.72 | -1.94 / -29.25 | 5000 | 52.8 |
| UAI | 750 | R0 gate | 35 | 2.07 | 8.32 / -6.25 | 5.61 | 0.05 | 10.55 / -23.78 | 3 | 80.0 | 2.56 / 0.03 | -1.67 / -29.25 | 5000 | 103.7 |
| AGT | 0 | R2 base | 253 | 29.71 | 53.79 / -24.08 | 9.54 | 0.40 | 6.68 / -9.78 | 7 | 76.3 | 1.67 / 0.00 | -1.40 / -29.32 | 3000 | 891.2 |
| AGT | 250 | R2 base | 254 | 27.87 | 54.07 / -26.20 | 5.94 | 0.37 | 8.98 / -8.31 | 7 | 70.9 | 1.62 / 0.00 | -1.41 / -29.33 | 3000 | 836.1 |
| AGT | 500 | R2 base | 247 | 27.99 | 53.26 / -25.27 | 5.67 | 0.41 | 9.02 / -6.37 | 9 | 73.7 | 1.61 / 0.00 | -1.31 / -29.43 | 3000 | 839.7 |
| AGT | 750 | R2 base | 248 | 29.52 | 54.02 / -24.49 | 4.37 | 0.41 | 8.70 / -8.04 | 8 | 72.2 | 1.67 / 0.00 | -1.43 / -29.30 | 3000 | 885.7 |
| AGT | 0 | R0 gate | 51 | 19.85 | 21.95 / -2.10 | 1.68 | 0.42 | 9.08 / -3.26 | 5 | 82.4 | 2.74 / 0.00 | -2.75 / -27.52 | 3000 | 595.4 |
| AGT | 250 | R0 gate | 47 | 20.16 | 21.76 / -1.60 | 1.19 | 0.42 | 8.97 / -3.30 | 3 | 87.2 | 2.57 / 0.15 | -2.73 / -27.56 | 3000 | 604.7 |
| AGT | 500 | R0 gate | 50 | 20.40 | 23.74 / -3.33 | 2.90 | 0.42 | 8.97 / -4.84 | 5 | 84.0 | 3.06 / 0.14 | -2.89 / -27.92 | 3000 | 612.1 |
| AGT | 750 | R0 gate | 55 | 22.25 | 24.63 / -2.38 | 1.92 | 0.48 | 9.02 / -3.58 | 5 | 85.5 | 3.12 / 0.15 | -2.06 / -28.06 | 3000 | 667.4 |

## E. The worst episodes and per-coin drawdown by phase

| phase ms | cell | five worst episodes: coin, start UTC, net % (fills) |
|---|---|---|
| 0 | ungated reference (E1 base) | UAI 08.11 01:20 -31.4 % (10); Q 27.10 06:28 -16.8 % (6); UAI 05.11 02:40 -12.0 % (8); LIGHT 25.10 08:44 -12.0 % (4); SIREN 16.10 08:10 -11.6 % (10) |
| 0 | R2 base | IRYS 24.10 01:25 -16.0 % (3); PTB 22.10 08:35 -13.4 % (5); TAG 25.10 08:42 -8.6 % (4); UAI 05.11 02:40 -7.1 % (3); AIN 31.10 13:03 -5.7 % (4) |
| 0 | R0 gate cell | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 250 | ungated reference (E1 base) | UAI 08.11 01:20 -29.4 % (10); UAI 05.11 02:40 -15.9 % (10); Q 27.10 06:28 -14.6 % (7); SIREN 16.10 08:09 -12.0 % (10); BULLA 27.10 06:21 -10.0 % (5) |
| 250 | R2 base | IRYS 24.10 01:25 -25.9 % (5); PTB 22.10 08:35 -15.1 % (6); UAI 05.11 02:40 -10.1 % (6); TAG 25.10 08:42 -6.5 % (3); IRYS 23.10 19:10 -6.4 % (1) |
| 250 | R0 gate cell | PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 500 | ungated reference (E1 base) | UAI 08.11 01:20 -30.8 % (10); Q 27.10 06:28 -15.6 % (7); LIGHT 25.10 08:44 -13.7 % (4); UAI 05.11 02:40 -13.6 % (9); BULLA 27.10 06:21 -11.3 % (5) |
| 500 | R2 base | IRYS 24.10 01:24 -23.3 % (4); PTB 22.10 08:35 -18.1 % (7); IRYS 23.10 19:10 -13.6 % (2); UAI 05.11 02:40 -8.5 % (5); TAG 25.10 08:42 -6.6 % (3) |
| 500 | R0 gate cell | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 750 | ungated reference (E1 base) | UAI 08.11 01:20 -25.9 % (8); Q 27.10 06:28 -17.1 % (7); UAI 05.11 02:40 -13.4 % (9); BULLA 27.10 06:21 -10.7 % (5); LIGHT 25.10 08:44 -7.2 % (3) |
| 750 | R2 base | IRYS 24.10 01:25 -10.8 % (2); PTB 22.10 08:35 -10.5 % (4); UAI 05.11 02:40 -7.0 % (3); IRYS 23.10 19:10 -6.7 % (1); TAG 25.10 08:42 -6.4 % (3) |
| 750 | R0 gate cell | PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |

The per-coin drawdown, net and episode counts of the 17 coins with ≥ 30 E1 trades and of every coin that leads a cell: `tables.md` section F (and the episode list of every cell: `episodes.csv.gz`).

## Reading (mine, a direction)

1. **The phase moves the R2 base far more than it moves R0's gate cell.** The ladder with a 2 % floor and a 60-s leg places few, deep rungs; where a crash passes through them the number of rungs filled depends on where the 1-s decision grid falls (IRYS 24.10: 3 / 5 / 4 / 2 fills, −16.0 / −25.9 / −23.3 / −10.8 %). R1's event clock (the clock without a phase) was set aside in the spec (20 of 22 cells worse), so this band stays in every R2 number.
2. **The tail cut of the R2 base at phase 0 was the best of four draws; it was never shown to be a reducer outside UAI** (record §1.1 said so at phase 0: without UAI the cut is a random refusal's median; at the other phases it is above the null's p95 in the number of bad episodes).
3. **R0's gate cell is lower by the rule at four phases** and keeps its money inside 80–120 % of the same-phase reference. The money bar of 90 % does not hold at 250 (79.8 %) and 750 (87.4 %) on the same-phase denominator; on the phase-0 denominator it holds at all four (90.9 / 107.3 / 117.2 / 111.1 %). The bar's reference has a 36-pp range: no reading of ±10 pp is made.
4. **The six heaviest coins carry the R2 base's money at the new phases** (27.9 / 4.0 / 38.0 % with them out); R0's cell keeps 65–82 %.

## Weak points (what was not checked, what could break this)

- One month; one coin-week of tail; the phases are the three of P1a, not a sample of phases. «Apart» is my rule, written before the numbers; with a looser rule (same sign at all four phases) the drawdown would read «apart, R0 lower» — both are in table B.
- The null refuses the REFERENCE's fills; the R2 ladder is another ladder (record §9). It answers «what a random refusal of this size does», not «is the cell luck».
- UAI as «the worst coin» is the reference's. The R2 base without IRYS would read lower at the new phases; IRYS is not removed because the ladder makes it.
- The gate of R0's cell (a gate on the fill) is checked against the stored run at phase 0 only (1 357 fills, PTB + LYN fill by fill); at the other phases it shares the code the reference proves (56 of 56 coins against P1a), nothing independent.
- Realised drawdown only (no mark to market: row P3); the fill model is not applied (row P2: 35 % of the 2–5 % depth fills had a printed size under 500 $ on the older layer); latency 4 ms only.
- The coins outside the E1 base's 56 (BUSDT among them) have their own capital; they move no headline number (ex-UAI money includes them; BUSDT at +250 / +500 / +750: 3 / 4 / 1 fills, 7.1 / 9.1 / −0.5 $).

## Development paths (no closure)

- What works: R0's gate cell at four phases (13.7–15.7 %; lower by the §1.2 rule at 4 of 4; money 80–120 % of the same-phase reference); the 60-s / 2 %-floor ladder of the R2 base is not steady across phases (17.6–39.9 %).
- Why (догадка, not tested here): the share gate keeps the ladder out of the approach to a wick, and the 2 % floor with a 60-s window puts the rungs at the depth where a crash fills several of them within one decision step, so the number filled moves with the grid.
- Next: the crossing p15 × W × share gate (row P4) judged at four phases with this driver (a pass is about 200 s at 3 workers); the stop cells of R5 on the phase fills of this run (row P5; `fills-by-phase-cell.csv.gz`, `runs/`); R7, a second month, remains the only source of new tail events.

## Files

`tables.md` (A–F) · `per-coin-tables.md` (all coins, 12 sections) · `per-coin-phase-cell.csv` · `summary-phase-cell.csv` · `null-phase-cell.csv` · `apart.csv` · `episodes.csv.gz` · `fills-by-phase-cell.csv.gz` (every fill of the 12 cells) · `reference-cross-check.csv` · `runs/` (the eight engine outputs, npz) · `logs/` (wall, run logs, aggregation log, tests).
Code: `tools/p42/tk1125/wick_r2.py` and `wick_r3.py` (new env `R2_PHASE` / `R3_PHASE`, default 0 = the old runs exactly), `run_p1_phases_r2.sh`, `wick_p1r2_agg.py`.
Commands (srv, `/data/tk1125/code-p1r2`, two chains of four phases at 3 workers each = 8 processes, `systemd-run --property=Nice=19 --property=MemoryMax=40G`): `KIND=r2|r3 PHASE=<ms> NPROC=3 bash run_p1_phases_r2.sh`; tables: `python wick_p1r2_agg.py <run dir> <wick-only dir with e1-exit-grid/ and r0-one-capital/> <out dir>`.
Wall (измерено, srv): R2 driver 233 / 189 / 206 / 199 s and R3 driver 215 / 168 / 188 / 177 s for the phases 0 / 250 / 500 / 750 (two chains in parallel, 827 s and 748 s); aggregation about 50 s.

# TK-1125 R6 — the selector as a run: «top N by the H-h NATR, no wick memory» on the E1 composed base (executor, 18.12.2026)

**Result (label: измерено on the stored month 14.10–13.11.2026 UTC, seen data, a description, nothing registered, no critic record; my reading, a direction, not a verdict).** **No for the asked cell.** «Top 20 by the 3-h NATR, no wick memory» (A3 and A5 removed) puts **5 of the 17 coins with ≥ 30 trades above the coin's band and 4 below** against the E1 base: a difference of **1**, the critic's rule needs 3 → *not different*. It does change the list: **280 selector coins against E1's 71 (209 new, 0 dropped); 171 coins traded against 56 (115 new, 0 dropped)**; 6 565 fills against 1 998. The same coins move the same way in all five cells: **EVAA +35…+40 pp, IDOL +15…+21, ARIA +7…+12 above the band; AIN −18…−35, Q −17…−27 below** (AKE below in four of the five, +10 pp above in top 10) — the signs cancel, the sizes do not. **Why (the mechanism, counted):** the fills that the old arm would not have allowed are 4 451 of 6 565; on AGT / AIN / Q / AKE they lose (−47.2 / −28.7 / −25.2 / −6.5 % of the coin's capital) and on EVAA / IDOL / ARIA they win (+38.0 / +20.8 / +10.6 %); the armed fills alone reproduce the E1 coin (AGT +37.1 against +37.3 %). **Of the other four cells one is «better» by the rule: top 10 by 3 h — 5 above / 2 below = exactly 3 — at 88 % of the ex-UAI money and a larger drawdown (59.4 % against 53.6 %); it is the only one of five.** No cell has a largest drawdown below the base's 53.6 % (59.4 – 67.8 %).

Owner words (brief): «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «мы можем вычислять такие монеты» · the owner questioned the 24-h vs 3-h selector windows (spec v2 §4 review table; not a verbatim quote) · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): the selector «top 20 by NATR only, no wick memory» (A3 arm and A5 ≥ 5 known wicks removed) changes the coin list, and its per-coin results differ from the E1 base by the critic's rule (record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R6; ceiling unknown). **Answer: the list — yes (280 against 71); the per-coin results by the rule — no (diff 1 of 3 needed); one of the four sensitivity cells — yes, at the threshold.**

## 1. What was run (every cell counted: 5 cells + 1 control, nothing else)

Same engine as E1 / R3 (`wick_r3_kernel.gen_r3`, the cell «no gate, no cap, re-armed, no re-entry»): month 14.10–13.11, 1-s grid clock, ten rungs a side, one order per price across the coin's windows, no re-entry, no cap, centre exit, maker 0.014 %, taker 0.035 %, 4 ms, 500 $ a fill. Only the selector changes (`wick_r6.py`):
- **A1** the list = rank 1..N of the hour by the H-h NATR (60 / 180 / 360 one-minute candles before the minute) among coins with a trailing 24-h quote volume ≥ 1 M$ (A2 stays), re-ranked every hour. The 3-h rank table recomputed from the minute bars is **equal to the stored `watch.npz`** (checked, `run-c2.log`: «3 h vs watch.npz equal: True»); the 1-h and 6-h tables are the same code with another candle count.
- **A3 gone**: no «≥ 1 known wick in 24 h». **A5 gone**: no «≥ 5 earlier known wicks». The coin's own floor (I1) needs ≥ 2 depths of earlier known wicks: with fewer the coin takes the pooled floor (15 σ, the number the own floor replaced). Windows: list stretches cut into pieces of ≤ 2 h from the stretch start (the E1 rule), kept when they overlap the month.

| cell | selector coins (new vs E1's 71) | windows (E1: 1 835) | windows with no E1 window of the coin | windows decoded from the tick store (not in the tape cache) | fills in the month | coins traded: both / new / dropped | wall of the cell |
|---|---|---|---|---|---|---|---|
| top 20, 3 h (asked) | 280 (209) | 7 929 | 6 175 | 4 872 | 6 565 | 56 / 115 / 0 | 316 s measured |
| top 10, 3 h | 195 (125; 1 E1 coin off) | 4 014 | 2 899 | 2 179 | 4 119 | 50 / 65 / 6 | ≈ 96 s модель |
| top 40, 3 h | 367 (296) | 15 840 | 13 842 | 12 335 | 9 616 | 56 / 189 / 0 | ≈ 379 s модель |
| top 20, 1 h | 337 (266) | 8 544 | 6 864 | 5 652 | 6 440 | 54 / 133 / 2 | ≈ 204 s модель |
| top 20, 6 h | 237 (166) | 7 741 | 5 984 | 4 783 | 6 662 | 56 / 104 / 0 | ≈ 185 s модель |

The first cell ran alone (316 s < 15 min), so the four others followed, as one pass of 36 139 windows (996 s with the rank tables, 4 processes, `run-c2.log`); the per-cell wall of that pass is the model «pro rata by windows». Cells looked at on this month by this task: **5** (the critic's running count was above 700, so above 705); the control is a check, not a cell. Control, `reconcile.txt`: the old selector through this code = `wick_r3.py` cell nogate-capnone-reoff, 2 000 fills against 2 000, 0 only here, 0 only there, max net difference 0.000000 bps; cut to the month = E1 `fills-base.csv.gz`, 1 998 against 1 998, 0 / 0, 0.0005 bps.

**New coins and windows, and the cost (cell 1; the count stage ran in 7 s before any engine pass, `count-all-cells.json`).** E1 trades the selector on 71 coins in 1 835 windows; the list of 20 changes every hour, so **280 coins** stood on it at some hour in the month (all 71 of E1's among them): **209 new coins**, **7 929 windows (4.3×), of which 6 175 touch no E1 window of their coin**, 14 883 coin-hours (20 × 744). The tape cache covered only the E1 stretches: **4 872 windows (61 %) were decoded from the tick store**. Cost: **316 s on 4 processes (measured, 0.040 s per window)**; the control over E1's own 1 835 windows (one cell, all in the tape cache) took 130 s (0.071 s per window, numba compile and the UAI tail included); all five cells 1 312 s. The cost grows with the windows (4.3× here, 8.6× for top 40), not with the decode alone.

## 2. The asked cell on the rule — 17 coins, in % of the coin's capital

Rule for «different» (verbatim, critic record §4): «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the ≥ 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to ≥ 90 % of the ex-UAI money. Every cell looked at is counted.» Reference = the E1 composed base; one capital per coin (the E1 base capital for a coin the base trades; the band = R0's, pp on that capital).

| coin | trades E1 → R6 | net % E1 → R6 | change pp | band pp | call | max dd % E1 → R6 | capital $ |
|---|---|---|---|---|---|---|---|
| AGTUSDT | 109 → 202 | 37.25 → -10.12 | -47.37 | 9.43 | below | 2.35 → 65.89 | 3000 |
| AINUSDT | 168 → 249 | 15.79 → -13.63 | -29.42 | 2.18 | below | 4.18 → 42.90 | 4000 |
| AKEUSDT | 65 → 283 | 8.42 → 0.37 | -8.05 | 2.99 | below | 4.11 → 20.13 | 3000 |
| ARIAUSDT | 90 → 723 | 2.22 → 13.20 | +10.98 | 6.00 | above | 2.80 → 14.84 | 3000 |
| BTRUSDT | 66 → 81 | 1.44 → 3.83 | +2.39 | 5.54 | inside | 4.01 → 3.88 | 2000 |
| BULLAUSDT | 115 → 161 | 17.29 → 23.31 | +6.02 | 11.20 | inside | 3.94 → 3.94 | 3500 |
| CYBERUSDT | 34 → 181 | -0.14 → 1.22 | +1.36 | 0.62 | above | 0.65 → 1.29 | 3000 |
| EVAAUSDT | 44 → 137 | 9.91 → 47.66 | +37.75 | 3.59 | above | 1.30 → 8.07 | 1500 |
| IDOLUSDT | 359 → 836 | 0.92 → 17.93 | +17.01 | 6.42 | above | 5.58 → 6.84 | 4500 |
| LYNUSDT | 42 → 138 | -16.94 → -25.62 | -8.68 | 13.79 | inside | 16.94 → 25.69 | 2500 |
| PARTIUSDT | 47 → 72 | 8.07 → 10.63 | +2.56 | 0.96 | above | 0.98 → 0.98 | 3500 |
| PTBUSDT | 38 → 39 | -10.85 → -11.28 | -0.43 | 7.16 | inside | 15.41 → 15.22 | 2500 |
| QUSDT | 233 → 486 | -7.41 → -29.27 | -21.86 | 9.25 | below | 22.64 → 52.81 | 4000 |
| SIRENUSDT | 57 → 149 | -9.26 → -10.97 | -1.71 | 7.23 | inside | 12.21 → 12.66 | 5000 |
| TAUSDT | 35 → 74 | 3.12 → 5.29 | +2.17 | 2.55 | inside | 0.47 → 0.56 | 3000 |
| THEUSDT | 39 → 61 | 3.02 → 3.85 | +0.83 | 8.90 | inside | 0.55 → 0.21 | 2000 |
| UAIUSDT | 83 → 129 | -51.21 → -63.27 | -12.06 | 19.31 | inside | 53.60 → 65.11 | 5000 |

Counts of the rule over all five cells (`different-rule.md`; «all» = the base's 56 coins, a coin the cell never trades is 0 on its capital; «both» = only coins traded in both lists; the ≥ 30 columns are identical in both readings because no dropped coin has ≥ 30 base trades):

| cell | outside the band, all 56 coins: above / below | ≥ 30-trade coins (17): above / below | difference | without UAI | without the six heaviest | label |
|---|---|---|---|---|---|---|
| top 20, 3 h (asked) | 20 / 11 | 5 / 4 | 1 | 1 | 4 | not different |
| top 10, 3 h | 12 / 13 (both lists: 12 / 9) | 5 / 2 | 3 | 3 | 5 | **better** (at the threshold) |
| top 40, 3 h | 24 / 14 | 5 / 6 | −1 | −1 | 1 | not different |
| top 20, 1 h | 19 / 11 (both: 19 / 10) | 5 / 4 | 1 | 1 | 4 | not different |
| top 20, 6 h | 20 / 13 | 4 / 5 | −1 | −1 | 2 | not different |

The ≥ 30-trade coins and each coin's call in every cell: `ge30-coins.md` (+ csv per cell). Per-coin tables in the owner's metric set (trades, net %, gross profit % / loss %, max drawdown %, Sharpe, best / worst trade %, max losses in a row, win rate %, MFE / MAE median and worst, capital, **$ last**), three groups per cell — **coins in both lists (E1 row above the cell row), coins new to the list, coins dropped**: `per-coin-tables.md`; every coin of every cell as csv: `per-coin-all-cells.csv.gz`. The nine named coins, cell 1 (E1 row, then R6 row):

| coin | row | trades | net % | gross profit % | gross loss % | max dd % | Sharpe | best % | worst % | max losses in a row | win % | MFE med / worst % | MAE med / worst % | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| UAIUSDT | E1 base | 83 | -51.21 | 8.74 | -59.96 | 53.60 | -0.28 | 7.18 | -33.52 | 19 | 42.17 | 2.18 / 0.00 | -6.30 / -37.42 | 5000 | -2561 |
| UAIUSDT | R6 | 129 | -63.27 | 14.22 | -77.48 | 65.11 | -0.34 | 7.69 | -33.52 | 14 | 48.06 | 2.35 / 0.00 | -3.81 / -37.42 | 5000 | -3163 |
| SIRENUSDT | E1 base | 57 | -9.26 | 3.70 | -12.95 | 12.21 | -0.14 | 3.02 | -13.47 | 10 | 54.39 | 1.11 / 0.00 | -2.36 / -15.10 | 5000 | -463 |
| SIRENUSDT | R6 | 149 | -10.97 | 8.06 | -19.03 | 12.66 | -0.17 | 3.58 | -13.47 | 10 | 59.73 | 0.68 / 0.00 | -1.38 / -15.10 | 5000 | -548 |
| QUSDT | E1 base | 233 | -7.41 | 40.87 | -48.28 | 22.64 | -0.10 | 7.98 | -27.77 | 9 | 68.24 | 1.40 / 0.00 | -1.66 / -32.45 | 4000 | -296 |
| QUSDT | R6 | 486 | -29.27 | 75.60 | -104.87 | 52.81 | -0.17 | 7.98 | -27.77 | 10 | 68.72 | 1.47 / 0.00 | -1.57 / -32.45 | 4000 | -1171 |
| IRYSUSDT | E1 base | 17 | -0.33 | 7.75 | -8.08 | 4.48 | -0.02 | 13.15 | -8.26 | 3 | 52.94 | 3.22 / 0.71 | -3.80 / -37.33 | 2000 | -7 |
| IRYSUSDT | R6 | 29 | 8.60 | 16.07 | -7.47 | 4.48 | 0.41 | 13.15 | -8.26 | 3 | 72.41 | 2.52 / 0.19 | -2.44 / -37.33 | 2000 | 172 |
| AGTUSDT | E1 base | 109 | 37.25 | 43.35 | -6.10 | 2.35 | 0.55 | 9.75 | -5.65 | 5 | 82.57 | 2.69 / 0.00 | -2.67 / -27.52 | 3000 | 1117 |
| AGTUSDT | R6 | 202 | -10.12 | 77.75 | -87.87 | 65.89 | -0.04 | 12.52 | -28.07 | 10 | 74.26 | 2.49 / 0.00 | -3.30 / -32.36 | 3000 | -304 |
| AINUSDT | E1 base | 168 | 15.79 | 27.40 | -11.61 | 4.18 | 0.32 | 12.08 | -7.46 | 6 | 67.26 | 1.53 / 0.00 | -2.16 / -14.26 | 4000 | 632 |
| AINUSDT | R6 | 249 | -13.63 | 40.48 | -54.11 | 42.90 | -0.07 | 12.08 | -24.51 | 11 | 63.05 | 1.69 / 0.00 | -2.39 / -27.14 | 4000 | -545 |
| BULLAUSDT | E1 base | 115 | 17.29 | 25.17 | -7.89 | 3.94 | 0.37 | 10.56 | -12.83 | 4 | 76.52 | 1.56 / 0.00 | -1.57 / -15.11 | 3500 | 605 |
| BULLAUSDT | R6 | 161 | 23.31 | 33.10 | -9.79 | 3.94 | 0.45 | 10.56 | -12.83 | 4 | 77.02 | 1.56 / 0.00 | -1.20 / -15.11 | 3500 | 816 |
| LYNUSDT | E1 base | 42 | -16.94 | 3.69 | -20.62 | 16.94 | -0.29 | 3.15 | -9.30 | 12 | 33.33 | 0.60 / 0.00 | -2.79 / -16.51 | 2500 | -423 |
| LYNUSDT | R6 | 138 | -25.62 | 14.17 | -39.79 | 25.69 | -0.40 | 4.22 | -9.30 | 12 | 41.30 | 0.66 / 0.00 | -2.43 / -16.51 | 2500 | -641 |
| PTBUSDT | E1 base | 38 | -10.85 | 7.61 | -18.47 | 15.41 | -0.16 | 5.96 | -13.37 | 6 | 57.89 | 0.68 / 0.00 | -1.65 / -18.03 | 2500 | -271 |
| PTBUSDT | R6 | 39 | -11.28 | 7.06 | -18.34 | 15.22 | -0.19 | 5.96 | -13.37 | 5 | 58.97 | 0.66 / 0.00 | -1.63 / -18.03 | 2500 | -282 |

## 3. The two lists, separated (cell 1; the other cells in `per-coin-tables.md`, `coin-lists.csv`)

- **In both lists (56 coins traded by both):** the table above and the 17-coin table; 41 net positive / 15 negative (E1: 41 / 14); largest drawdown 65.9 % (AGT) against 53.6 % (UAI); 8 coins above 20 % drawdown against 2; drawdown higher than E1's on 26 coins, lower on 1 (±0.5 pp). A coin's own-run capital is above the fixed base capital on **29 of the 56** (e.g. AGT 3 000 → 5 000 $): the % here are on the base capital, the own-run % are smaller by that ratio (`capital_own` in `per-coin-all-cells.csv.gz`).
- **New to the list (115 coins traded, 1 127 fills; no band exists for them, so the rule cannot judge them):** 78 net positive / 34 negative, 11 coins with ≥ 30 trades (6 positive), **82 of the 115 with fewer than 10 trades**; largest drawdown 17.5 % (ORDER); their capital is the coin's own run (500 – 5 000 $), so a one-trade coin shows −9.67 % (GOAT) on 500 $. Net of the new coins +464 $ (a cost column, not a result). Best: AIOT +9.18 %, B2 +7.40 %; worst: GOAT −9.67 % (1 trade), ORDER −9.47 %.
- **Dropped (in the E1 base, no fill here): none in cell 1.** Top 10 drops 6 (CROSS, G, MITO, MOVR, TOWNS, TST; 19 base fills, +65 $), top 20 by 1 h drops 2 (4, MITO; 2 fills).

## 4. Why the base coins move (counted, a flag on the new fills; nothing re-run)

- **154 of the 157 base fills missing from cell 1 are the same rung already filled earlier in the same window** (`reconcile.txt`; 3 other). The base lets a rung fill once per window (F2); with A3 gone the coin is armed in more seconds, so the rung fires earlier, in seconds the old arm excluded, and the later armed fill is not made. 1 841 of the base's 1 998 fills are reproduced exactly.
- **Split of the cell-1 fills by the old arm (≥ 1 known catalogue wick in the 24 h before the entry), `armed-split.md`, `armed-split-coins.md`:** armed 2 114 fills on 76 coins, 53 net positive / 23 negative, median coin +0.99 %; unarmed 4 451 fills on 160 coins, 113 / 47, median +0.90 %. Per coin (% of the coin's capital): AGT armed +37.06 / unarmed −47.18, AIN +15.08 / −28.70, Q −4.09 / −25.18, AKE +6.84 / −6.48, UAI −50.65 / −12.62; EVAA +9.63 / +38.04, IDOL −2.91 / +20.84, ARIA +2.58 / +10.62. So the wick memory protects four coins and costs three; it does not separate good coins from bad ones in one direction.
- **A5 (known wicks at the window start), `window-classes.md`:** nk ≥ 5 (E1's class) 5 893 fills on 102 coins, median coin +1.18 %; 2 ≤ nk < 5 (own floor from 2 – 4 depths) 434 fills on 43 coins, +0.39 %; below 2 depths (pooled floor) 238 fills on 34 coins, +0.41 %. 10 % of the fills are in the removed class (672 of 6 565); positive in 50 of 77 coin-class pairs, with lower medians than the rest. The A5 effect alone was **not run** (no cell with A3 removed and A5 kept).

## 5. Money and drawdown (cost columns, not results; `cells-summary.md`)

| cell | largest dd % (coin) | coins with dd > 20 % | ex-UAI money, % of E1's | UAI net % | AGT net % | base coins net + / − |
|---|---|---|---|---|---|---|
| E1 base | 53.6 (UAI) | 2 | 100 | −51.21 | +37.25 | 41 / 14 |
| top 20, 3 h | 65.9 (AGT) | 8 | 62 | −63.27 | −10.12 | 41 / 15 |
| top 10, 3 h | 59.4 (UAI) | 6 | 88 | −59.26 | +30.68 | 38 / 12 |
| top 40, 3 h | 64.9 (UAI) | 8 | 83 | −61.93 | −13.99 | 41 / 15 |
| top 20, 1 h | 67.8 (AGT) | 6 | 85 | −64.15 | −0.61 | 38 / 15 |
| top 20, 6 h | 66.4 (UAI) | 8 | 93 | −63.89 | +23.54 | 39 / 16 |

By the critic's ranking (largest drawdown subject to ≥ 90 % of the ex-UAI money) one cell qualifies: top 20 by 6 h (93 %, 66.4 %), and it is *not different* from the base. Net of the new coins in the five cells (cost column): +464 / +432 / +1 730 / +288 / +325 $; E1's own coins in the cell, summed, are lower than E1's (cell 1: −1 412 $ against +276 $; UAI is −3 163 $ of it).

## 6. Algorithm

`wick_r6.py` per coin: the rank row (hour × coin) for the cell's H → list stretches (rank ≤ N) → windows of ≤ 2 h → per window the E1 steps (Kalman centre and σ from the tape before D, 1-s grid, the coin's floor from earlier known wicks, rungs, gate 1.5 σ, `gen_r3` with the coin's ledger carried across its windows) → fills. A worker takes all cells of a coin in time order, one ledger per cell. `wick_r6_agg.py`: month cut by entry instant, `coin_table` on one capital per coin, `diff_vs` = the critic's rule (`wick_r3_agg.py`), the lists, the control, the splits. Run: `run_wick_r6.sh` (`R6_STAGE=count|run`, `R6_CELLS`, `R6_MODE=old` is the control). Tests: `test_wick_r6.py` (windows cut and month filter, cells parsing, control = E1 base fill by fill, every fill of a list run entered while its coin was on the list; 4 passed on the cell-1 run and on the four-cell run).

## 7. Weak points, and what was not checked

- One month, seen data, already looked at in more than 700 cells (the critic's count): a count, not a test; nothing registered; no critic record yet. The rule's counts are small (17 coins): cell 1's difference of 1 sits next to the threshold, three coins are within ±3 pp of their band (CYBER +1.36 vs 0.62, PARTI +2.56 vs 0.96, AKE −8.05 vs 2.99), and top 10's «better» is **exactly 3** and the only one of five; the chance that one of five passes by luck is **не посчитано**. Its drawdown is higher than E1's on 24 coins and lower on 6; its money is 88 % (below the 90 % bar).
- «Different» is a count of signs of the change of the net %, it says nothing about risk: the largest drawdown is worse in all five cells.
- New coins have no band (the band needs the four phase runs), 82 of the 115 have under 10 trades; 29 of the 56 base coins are on a capital below their own run's — the % shown are on the base capital by the one-capital rule (critic §1.1).
- A5 was removed with a fallback of mine (the p15 from 2 – 4 depths, the pooled 15 σ below 2): 672 of 6 565 fills; their effect alone was not run. A3-only (list + 24-h arm, A5 removed) was not run either — the flag split above is the stand-in.
- The window pieces start at the list stretch, not at the arm; 157 base fills are not reproduced (154 explained above), 4 724 are new. The band is the old base's phase noise on old windows and was not recomputed for the new windows.
- The selector is the hourly NATR rank of 592 coins with minute bars; the 3-h table is bit-equal to the stored one, the 1-h / 6-h tables have no second source.
- Fills outside the month by entry instant (kept in the engine state, left out of the tables): the same cut as R3 / E1.

## 8. Development paths (a direction, not a closure)

- What works: the list is cheap to compute (the rank tables 34 – 48 s each), the engine runs it as is, and in cell 1 the armed fills alone reproduce the old coins (AGT armed +37.1 % against +37.3 %); the new coins are mostly small samples that lean positive (78 / 34).
- Why it does not separate: the arm and the list do different jobs — the arm removes the AGT / AIN / Q losses and also the EVAA / IDOL / ARIA wins.
- To try next: (1) the arm as a gate on the list (A3 kept, A5 removed) as one run, to put the A5 effect and the A3 effect apart; (2) a per-coin selector inside the list (the coin's own recent result, as in the K1 stand-aside) instead of one rule for 280 coins; (3) the second month for the chosen cell only (R7 — the owner's decision); (4) the band for the new coins (four phase runs) before any statement about them.

## 9. Files (this directory; code in `tools/p42/tk1125/`)

`cells-summary.md/.csv` · `different-rule.md` · `ge30-coins.md` + `ge30-coins-<cell>.csv` · `per-coin-tables.md` · `per-coin-all-cells.csv.gz` · `coin-lists.csv` · `armed-split*.md/.csv` · `window-classes.md/.csv` · `reconcile.txt` · `windows-status.txt` · `count-all-cells.json` · `best.json` · `fills-all-cells.csv.gz` (every fill in the month) · `windows-all-cells.csv.gz` · `run-c1.log`, `run-c2.log`, `run-ctrl2.log`, `run-count5.log`, `agg.log`, `pytest.log`. srv: `/data/tk1125/wick-r6/` (run npz, rank tables), code `/data/tk1125/code-r6/`.

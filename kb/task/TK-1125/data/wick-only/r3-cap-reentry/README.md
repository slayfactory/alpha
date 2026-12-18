# TK-1125 R3 — the stack cap × re-entry (a) on the E1 composed base, 1-s grid clock, one capital per coin (executor, 18.12.2026)

**Result (label: измерено on the stored month 14.10–13.11.2026 UTC, seen data, a description, nothing registered, no critic record; my reading, a direction, not a verdict).** **Partly.** On the ungated base, cap 4 + re-entry (a) cuts the largest drawdown **53.6 % → 25.7 % (UAI) at 125.8 % of the ex-UAI money**; the best cap alone with ≥ 90 % of the money (cap 6) gives 37.2 % at 98.8 %, re-entry alone 53.5 % at 141.2 %. **The tail is the cap's, not the re-entry's:** cap 4 alone is 25.8 % but at 87.8 % (re-armed) / 89.9 % (dropped) of the money, under the bar by 2.2 / 0.1 pp; re-entry only pays the 38 pp that let it clear 90 %. **On R0's best gate (approach share ≥ 0.33: 13.7 % largest drawdown, LYN, 90.9 % of the money) no cell with ≥ 90 % money goes lower:** gate + re-entry 13.7 % at 125.9 %, gate + cap 6 + re-entry 13.7 % at 120.0 %, gate + cap 4 + re-entry 14.1 % at 108.1 %; only cap 2 moves the gated tail (10.6 % without / 10.8 % with re-entry, PTB) at 57.9 % / 72.8 % of the money. The gated tail coins LYN / PTB / Q are 12 / 12 / 81 episodes of about 2 fills, not stacks, so a cap above 2 cannot reach them. Re-entry (a) adds money (+35 pp gated, +41 pp ungated), never tail; it stays a measured option, not a default.
Owner words (brief): «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «1 - повторный вход - не знаю» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): stack size (the cap) and re-entry titrated JOINTLY on a gated base give a smaller largest drawdown at ≥ 90 % of the ex-UAI money than either alone (critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R3). **Ungated: yes by the count (25.7 % against 37.2 % and 53.5 %), and equal to cap 4 alone, which misses the money bar. Gated: no (13.7 % in the best cells that pass).**
Source: the same record §1.1 (one capital per coin), §4 (the rule for «different», run plan R3); R0 `r0-one-capital/README.md` (the best gate), E1 `e1-exit-grid/README.md` §6 (the re-entry readings).

## The one caveat that changes the decision
The ≥ 90 % bar sits between the two cap models: cap 4 alone is 87.8 % with the refused rung re-armed and 89.9 % with the fill dropped (the critic's «25.8 % at 90 %» is the dropped model, rounded). Whether «cap alone passes» is therefore a 0.1 pp question; the joint cell passes it at 125.8 % only because re-entry (a) adds 38 pp of money to the same 25.7 % tail. For the owner's «не денег добавил а идиотизма сократил»: the cap and the gate cut the tail (UAI month −51.2 % → −34.8 % cap 6, −24.1 % cap 4, −13.0 % cap 2, −1.2 % gate); re-entry cuts none of it (UAI −51.1 %, largest drawdown 53.5 %) and is concentrated: the top three coins carry 51 % (ungated: AIN, BULLA, BTR) / 62 % (gated: Q, AIN, BTR) of the coins' positive re-entry money; 23 coins up / 3 down ungated, 18 up / 4 down gated.

## What was done
- **Engine, not flags** (`wick_r3_kernel.gen_r3` = `wick_e1_kernel.gen_candidates` with the engine state; the cap and the re-entry change which fills exist, so they are inside the pass). Refusals of one fill at its entry ms, in this order: target guard → **gate** (approach share R10 / R60 of the decision second < threshold: the fill is dropped and the rung freed, as R0's flag; an undefined share is kept) → **one order per price** (the coin's open positions across windows; the rung re-armed at the next decision second) → **cap** (N same-side positions of the coin already open at the entry ms, counted over the open ledger ACROSS windows, earlier accepted positions only). Centre exit only (`walk_rule` with every parameter 0), maker 1.4 bps = 0.014 %, taker 3.5 bps = 0.035 %, 4 ms; the windows, selector, floor, ladder and tape are E1's (1 835 armed windows).
- **Re-entry (a)** = after a CENTRE exit the same rung is re-armed at the next print (a new spike) and its next fill passes the SAME refusals as a first fill (gate, one price, cap), unlike E1's chain model, which skipped the ledger and the cap. Reading (b) (after a take / stop) does not exist here: the exit is the centre exit only. Re-entry is off in every cell but its own column (owner: forbidden until a grounded hypothesis; «1 - повторный вход - не знаю»).
- **22 cells.** 16 = cap none / 6 / 4 / 2 × re-entry (a) on / off × two gates (none; approach share ≥ 0.33 = R0's best: the lowest largest drawdown with ≥ 90 % money among the gates on the centre exit), the cap's refused rung RE-ARMED at the next decision second (the engine: a standing order waits for a free slot); **plus 6 side cells** with the refused fill DROPPED (the flag model of E1 and of the critic's cap 4 line), re-entry off.
- **One capital per coin** = the coin's capital of the E1 base (`e1-exit-grid/base-per-coin.csv`), the same in every cell and reference; the band = R0's `band-one-capital.csv` (`band_pp_one_cap`). Fills are cut by the UTC entry instant of the month (as E1); the 44 fills outside it (2 per cell) stay in the engine state and leave every table.
- **The critic's rule for «different», verbatim:** «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the ≥ 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to ≥ 90 % of the ex-UAI money. Every cell looked at is counted. The headline count stays over all coins, with the ≥ 30-trade count beside it and the episode count per coin.» My reading of «the direction holds» (R0's): the sign of (above − below) over the ≥ 30-trade coins is unchanged and non-zero after UAI is out and after the six heaviest (AGT, AIN, BULLA, UAI, Q, SIREN) are out. Three references: the E1 base; the same gate's cell with no cap and no re-entry; the same cell without re-entry. «Ex-UAI money» = the ex-UAI sum of net $ as a share of the E1 base's 2 836 $ (a pooled cost column of the trade-off, never a result).
- **Cells looked at in this task: 22** (the control cell included) on the same month, plus the E1 base as the reference row; a 3-coin smoke pass of the same 22 cells came first. The running count on this month before this task was above 700 (the critic), with R0's 670-cell recount and R1's cells on top: not re-summed here.

## Reconcile (exact; `reconcile.txt`)
- Control cell (no gate, no cap, no re-entry): **1 998 fills = the E1 `fills-base.csv.gz` fill by fill** (coin, entry ms, rung, side; max |net difference| 0.0005 bps). Without the month cut it has 2 more fills (1000RATS, before 14.10 00:00 UTC).
- Gate cell: **1 357 fills = R0's flag `approach share ≥ 0.33` on 56 of 56 coins**. Cap dropped, re-entry off: **1 860 / 1 458 / 1 958 fills = E1's cap 4 / 2 / 6 flag**. Re-entry (a): 715 re-entry fills on 27 coins = E1's chain count (the one-price ledger and the cap removed none; the K1 file has 719).
- **The one-price and the target-guard refusals fired 0 times in all 22 cells** (`windows-status.txt`, `cells-summary.csv`): the ledger did not bind this month, so «одна заявка на цену» is untested here. Cap refusal events (a re-armed rung can be refused more than once): ungated, re-entry off, cap 6 / 4 / 2 = 48 / 212 / 848; dropped = 40 / 138 / 540.
- Invariant (`stack-check.txt`, `test_wick_r3.py`): under a cap of N no coin ever has more than N same-side positions open at one instant, in every cap cell, across windows. One of the 715 re-entries enters at the very ms of its previous exit (the next print); the median gap is 549 s ungated, 672 s gated.

## Cells on one capital (% of the coin's capital; every column in `cells-summary.csv` / `.md`; ranking `ranking.md`; thesis `thesis.md`)
Ex-UAI money 100 % = the E1 base's 2 836 $. «outside band above / below» = coins whose net % differs from the reference by more than their band, among the 17 coins with ≥ 30 trades (the all-coin counts are in the csv). Largest drawdown = the largest over the 56 coins, in % of that coin's capital.

| cell | fills | re-entry fills | max stack | ex-UAI money % of base | largest dd % (coin) | coins dd > 20 % | UAI month % | worst coin % | vs base: outside band above / below (≥ 30 trades) → label | vs same-gate neutral → label |
|---|---|---|---|---|---|---|---|---|---|---|
| E1 base (reference, no gate / cap / re-entry) | 1998 | 0 | 10 | 100.0 | 53.6 (UAI) | 2 | -51.2 | -51.2 | — | — |
| nogate-capnone-reoff | 1998 | 0 | 10 | 100.0 | 53.6 (UAI) | 2 | -51.2 | -51.2 | 0 / 0 → not different | — |
| nogate-capnone-reon | 2713 | 715 | 10 | 141.2 | 53.5 (UAI) | 2 | -51.1 | -51.1 | 3 / 0 → better | 3 / 0 → better |
| nogate-cap6-reoff | 1959 | 0 | 6 | 98.8 | 37.2 (UAI) | 2 | -34.8 | -34.8 | 0 / 0 → not different | 0 / 0 → not different |
| nogate-cap6-reon | 2657 | 711 | 6 | 144.2 | 37.1 (UAI) | 2 | -34.7 | -34.7 | 2 / 0 → not different | 2 / 0 → not different |
| nogate-cap4-reoff | 1869 | 0 | 4 | 87.8 | 25.8 (UAI) | 2 | -24.1 | -24.1 | 1 / 1 → not different | 1 / 1 → not different |
| nogate-cap4-reon | 2525 | 693 | 4 | 125.8 | 25.7 (UAI) | 2 | -23.9 | -23.9 | 2 / 3 → not different | 2 / 3 → not different |
| nogate-cap2-reoff | 1510 | 0 | 2 | 54.7 | 16.1 (Q) | 0 | -13.0 | -13.0 | 2 / 4 → not different | 2 / 4 → not different |
| nogate-cap2-reon | 1973 | 575 | 2 | 80.2 | 13.7 (Q) | 0 | -13.0 | -13.0 | 2 / 4 → not different | 2 / 4 → not different |
| gate0.33-capnone-reoff | 1357 | 0 | 8 | 90.9 | 13.7 (LYN) | 0 | -1.2 | -13.7 | 3 / 3 → not different | — |
| gate0.33-capnone-reon | 1726 | 369 | 8 | 125.9 | 13.7 (LYN) | 0 | -1.2 | -13.7 | 4 / 3 → not different | 1 / 0 → not different |
| gate0.33-cap6-reoff | 1350 | 0 | 6 | 86.4 | 14.1 (Q) | 0 | -1.2 | -13.7 | 3 / 3 → not different | 0 / 0 → not different |
| gate0.33-cap6-reon | 1716 | 369 | 6 | 120.0 | 13.7 (LYN) | 0 | -1.2 | -13.7 | 4 / 3 → not different | 1 / 0 → not different |
| gate0.33-cap4-reoff | 1313 | 0 | 4 | 77.1 | 14.0 (PTB) | 0 | -1.9 | -13.7 | 3 / 4 → not different | 0 / 1 → not different |
| gate0.33-cap4-reon | 1665 | 366 | 4 | 108.1 | 14.1 (PTB) | 0 | -1.9 | -13.7 | 4 / 3 → not different | 1 / 0 → not different |
| gate0.33-cap2-reoff | 1097 | 0 | 2 | 57.9 | 10.6 (PTB) | 0 | -0.7 | -9.9 | 3 / 6 → worse | 0 / 3 → worse |
| gate0.33-cap2-reon | 1370 | 320 | 2 | 72.8 | 10.8 (PTB) | 0 | -0.7 | -10.0 | 3 / 5 → not different | 0 / 2 → not different |
| nogate-cap6-reoff-capdrop | 1958 | 0 | 6 | 98.6 | 37.2 (UAI) | 2 | -34.8 | -34.8 | 0 / 0 → not different | 0 / 0 → not different |
| nogate-cap4-reoff-capdrop | 1860 | 0 | 4 | 89.9 | 25.8 (UAI) | 2 | -24.1 | -24.1 | 1 / 2 → not different | 1 / 2 → not different |
| nogate-cap2-reoff-capdrop | 1458 | 0 | 2 | 56.5 | 14.8 (Q) | 0 | -13.0 | -13.0 | 2 / 4 → not different | 2 / 4 → not different |
| gate0.33-cap6-reoff-capdrop | 1350 | 0 | 6 | 86.4 | 14.1 (Q) | 0 | -1.2 | -13.7 | 3 / 3 → not different | 0 / 0 → not different |
| gate0.33-cap4-reoff-capdrop | 1311 | 0 | 4 | 76.3 | 14.1 (Q) | 0 | -1.9 | -13.7 | 3 / 4 → not different | 0 / 1 → not different |
| gate0.33-cap2-reoff-capdrop | 1082 | 0 | 2 | 55.1 | 10.6 (PTB) | 0 | -0.7 | -9.9 | 3 / 6 → worse | 0 / 3 → worse |

## The thesis, by gate (`thesis.md`; the rows are the cells that pass ≥ 90 % where the role says so)
| gate | role | cell | largest dd % (coin) | ex-UAI money % | UAI month % | fills | re-entry fills |
|---|---|---|---|---|---|---|---|
| none | neutral (no cap, no re-entry) = the E1 base | nogate-capnone-reoff | 53.6 (UAI) | 100.0 | −51.2 | 1 998 | 0 |
| none | best cap alone with ≥ 90 % | nogate-cap6-reoff | 37.2 (UAI) | 98.8 | −34.8 | 1 959 | 0 |
| none | re-entry alone | nogate-capnone-reon | 53.5 (UAI) | 141.2 | −51.1 | 2 713 | 715 |
| none | best joint with ≥ 90 % | nogate-cap4-reon | 25.7 (UAI) | 125.8 | −23.9 | 2 525 | 693 |
| ≥ 0.33 | neutral = R0's gate cell | gate0.33-capnone-reoff | 13.7 (LYN) | 90.9 | −1.2 | 1 357 | 0 |
| ≥ 0.33 | best cap alone with ≥ 90 % | none passes (cap 6 86.4 %, cap 4 77.1 %, cap 2 57.9 % of the money) | — | — | — | — | — |
| ≥ 0.33 | re-entry alone | gate0.33-capnone-reon | 13.7 (LYN) | 125.9 | −1.2 | 1 726 | 369 |
| ≥ 0.33 | best joint with ≥ 90 % | gate0.33-cap6-reon | 13.7 (LYN) | 120.0 | −1.2 | 1 716 | 369 |

Ranking by the rule (the largest drawdown with ≥ 90 % money; 10 of the 22 cells pass; `ranking.md`): **three cells tie at 13.7 % (LYN)** — gate + re-entry (125.9 %), gate + cap 6 + re-entry (120.0 %), the gate alone (90.9 %); the order among them is the money tie-break only, `best.json` names the first. Then gate + cap 4 + re-entry 14.1 %, no-gate cap 4 + re-entry 25.7 %, cap 6 ± re-entry 37.1 / 37.2 %. By the critic's «different» rule (net % outside the band on ≥ 3 more ≥ 30-trade coins, direction kept ex-UAI and ex-six): **re-entry (a) on the ungated base is «better» than the base (3 above / 0 below), on the gated base «not different» from the gate alone (1 / 0)**; every cap cell is «not different» from its reference, except gate + cap 2 without re-entry (3 / 6 against the base and 0 / 3 against the gate: «worse», money 57.9 %). Over all 56 coins cap 6 moves 0 outside the band, cap 4 one above / one below, cap 2 two above / ten below (ungated). So the cap 6 / 4 cut the tail without moving any coin's net % outside its band; cap 2 does, at 55–57 % of the money.

## Per coin, the named coins (% of the coin's fixed capital, $ last; all 56 coins × 22 cells: `per-coin-all-cells.csv.gz`, key cells `per-coin-key-cells.md`)

**nogate-capnone-reoff** (capital = the E1 base capital of the coin):

| coin | trades | episodes | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| UAI | 83 | 26 | -51.21 | 8.74 | -59.96 | 53.60 | -0.28 | 7.18 | -33.52 | 19 | 42.2 | 2.18 / 0.00 | -6.30 / -37.42 | 5000 | -2561 |
| SIREN | 57 | 24 | -9.26 | 3.70 | -12.95 | 12.21 | -0.14 | 3.02 | -13.47 | 10 | 54.4 | 1.11 / 0.00 | -2.36 / -15.10 | 5000 | -463 |
| Q | 233 | 97 | -7.41 | 40.87 | -48.28 | 22.64 | -0.10 | 7.98 | -27.77 | 9 | 68.2 | 1.40 / 0.00 | -1.66 / -32.45 | 4000 | -296 |
| IRYS | 17 | 9 | -0.33 | 7.75 | -8.08 | 4.48 | -0.02 | 13.15 | -8.26 | 3 | 52.9 | 3.22 / 0.71 | -3.80 / -37.33 | 2000 | -7 |
| AGT | 109 | 46 | 37.25 | 43.35 | -6.10 | 2.35 | 0.55 | 9.75 | -5.65 | 5 | 82.6 | 2.69 / 0.00 | -2.67 / -27.52 | 3000 | 1117 |
| AIN | 168 | 76 | 15.79 | 27.40 | -11.61 | 4.18 | 0.32 | 12.08 | -7.46 | 6 | 67.3 | 1.53 / 0.00 | -2.16 / -14.26 | 4000 | 632 |
| BULLA | 115 | 52 | 17.29 | 25.17 | -7.89 | 3.94 | 0.37 | 10.56 | -12.83 | 4 | 76.5 | 1.56 / 0.00 | -1.57 / -15.11 | 3500 | 605 |
| LYN | 42 | 16 | -16.94 | 3.69 | -20.62 | 16.94 | -0.29 | 3.15 | -9.30 | 12 | 33.3 | 0.60 / 0.00 | -2.79 / -16.51 | 2500 | -423 |
| PTB | 38 | 20 | -10.85 | 7.61 | -18.47 | 15.41 | -0.16 | 5.96 | -13.37 | 6 | 57.9 | 0.68 / 0.00 | -1.65 / -18.03 | 2500 | -271 |

**nogate-cap4-reon** (capital = the E1 base capital of the coin):

| coin | trades | episodes | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| UAI | 66 | 27 | -23.93 | 8.20 | -32.13 | 25.66 | -0.28 | 7.18 | -33.52 | 9 | 54.5 | 2.12 / 0.00 | -2.09 / -37.42 | 5000 | -1197 |
| SIREN | 55 | 27 | -2.37 | 4.41 | -6.78 | 5.82 | -0.08 | 3.02 | -13.47 | 4 | 61.8 | 1.31 / 0.00 | -1.47 / -15.10 | 5000 | -118 |
| Q | 287 | 131 | -0.77 | 49.57 | -50.34 | 20.75 | -0.01 | 7.23 | -28.08 | 8 | 72.5 | 1.29 / 0.00 | -1.43 / -32.75 | 4000 | -31 |
| IRYS | 23 | 11 | 2.23 | 14.76 | -12.53 | 8.11 | 0.11 | 17.74 | -8.26 | 4 | 47.8 | 3.63 / 0.71 | -5.50 / -37.33 | 2000 | 45 |
| AGT | 118 | 50 | 32.09 | 43.49 | -11.40 | 4.51 | 0.48 | 9.08 | -7.07 | 4 | 78.0 | 2.70 / 0.00 | -3.02 / -27.52 | 3000 | 963 |
| AIN | 198 | 95 | 21.75 | 33.64 | -11.89 | 4.01 | 0.35 | 12.08 | -7.46 | 7 | 71.2 | 1.62 / 0.00 | -1.66 / -15.29 | 4000 | 870 |
| BULLA | 123 | 59 | 17.73 | 25.88 | -8.15 | 3.94 | 0.41 | 10.56 | -12.83 | 4 | 76.4 | 1.50 / 0.00 | -1.38 / -15.11 | 3500 | 621 |
| LYN | 44 | 17 | -15.34 | 5.01 | -20.35 | 15.34 | -0.26 | 3.15 | -9.30 | 11 | 38.6 | 0.66 / 0.00 | -2.68 / -16.51 | 2500 | -383 |
| PTB | 44 | 23 | -12.40 | 7.52 | -19.92 | 17.32 | -0.18 | 5.96 | -13.37 | 6 | 59.1 | 0.68 / 0.00 | -1.78 / -18.03 | 2500 | -310 |

**gate0.33-capnone-reoff** (capital = the E1 base capital of the coin):

| coin | trades | episodes | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| UAI | 35 | 17 | -1.21 | 6.23 | -7.44 | 6.63 | -0.03 | 7.18 | -23.78 | 4 | 68.6 | 2.30 / 0.03 | -1.67 / -29.25 | 5000 | -60 |
| SIREN | 25 | 16 | 0.94 | 1.80 | -0.86 | 0.69 | 0.23 | 2.52 | -1.99 | 5 | 68.0 | 1.29 / 0.00 | -1.47 / -7.20 | 5000 | 47 |
| Q | 177 | 81 | 5.47 | 28.60 | -23.12 | 12.90 | 0.06 | 7.23 | -19.05 | 6 | 68.4 | 1.42 / 0.00 | -1.62 / -26.22 | 4000 | 219 |
| IRYS | 14 | 8 | -0.68 | 7.25 | -7.93 | 4.48 | -0.05 | 13.15 | -8.26 | 3 | 50.0 | 2.74 / 0.71 | -4.19 / -37.33 | 2000 | -14 |
| AGT | 51 | 25 | 19.85 | 21.95 | -2.10 | 1.68 | 0.42 | 9.08 | -3.26 | 5 | 82.4 | 2.74 / 0.00 | -2.75 / -27.52 | 3000 | 595 |
| AIN | 98 | 55 | 8.00 | 15.18 | -7.18 | 3.18 | 0.23 | 12.08 | -7.46 | 7 | 68.4 | 1.50 / 0.00 | -1.75 / -12.23 | 4000 | 320 |
| BULLA | 79 | 38 | 11.69 | 16.64 | -4.95 | 2.10 | 0.27 | 6.80 | -7.74 | 4 | 74.7 | 1.63 / 0.00 | -2.08 / -10.15 | 3500 | 409 |
| LYN | 26 | 12 | -13.72 | 1.60 | -15.32 | 13.72 | -0.32 | 2.51 | -9.30 | 7 | 30.8 | 0.58 / 0.00 | -3.82 / -16.51 | 2500 | -343 |
| PTB | 20 | 12 | -12.77 | 1.70 | -14.47 | 13.62 | -0.20 | 3.33 | -13.37 | 7 | 40.0 | 0.48 / 0.00 | -2.91 / -18.03 | 2500 | -319 |

**gate0.33-capnone-reon** (capital = the E1 base capital of the coin):

| coin | trades | episodes | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| UAI | 35 | 17 | -1.21 | 6.23 | -7.44 | 6.63 | -0.03 | 7.18 | -23.78 | 4 | 68.6 | 2.30 / 0.03 | -1.67 / -29.25 | 5000 | -60 |
| SIREN | 28 | 17 | 0.93 | 2.03 | -1.10 | 0.93 | 0.16 | 2.52 | -2.40 | 6 | 67.9 | 1.36 / 0.00 | -1.44 / -7.20 | 5000 | 46 |
| Q | 217 | 98 | 14.01 | 37.68 | -23.67 | 11.87 | 0.14 | 7.23 | -19.05 | 6 | 71.9 | 1.42 / 0.00 | -1.55 / -26.22 | 4000 | 560 |
| IRYS | 20 | 10 | 1.87 | 14.26 | -12.39 | 8.11 | 0.09 | 17.74 | -8.26 | 4 | 45.0 | 3.43 / 0.71 | -8.96 / -37.33 | 2000 | 37 |
| AGT | 55 | 27 | 19.71 | 23.17 | -3.46 | 1.68 | 0.38 | 9.08 | -7.07 | 5 | 80.0 | 2.87 / 0.00 | -2.79 / -27.52 | 3000 | 591 |
| AIN | 120 | 68 | 12.51 | 20.30 | -7.79 | 2.54 | 0.31 | 12.08 | -7.46 | 8 | 71.7 | 1.61 / 0.00 | -1.63 / -15.29 | 4000 | 500 |
| BULLA | 88 | 41 | 14.39 | 19.45 | -5.06 | 2.10 | 0.30 | 6.80 | -7.74 | 4 | 76.1 | 1.66 / 0.00 | -1.72 / -10.15 | 3500 | 504 |
| LYN | 26 | 12 | -13.72 | 1.60 | -15.32 | 13.72 | -0.32 | 2.51 | -9.30 | 7 | 30.8 | 0.58 / 0.00 | -3.82 / -16.51 | 2500 | -343 |
| PTB | 22 | 14 | -12.87 | 1.86 | -14.73 | 13.69 | -0.20 | 3.33 | -13.37 | 7 | 40.9 | 0.58 / 0.00 | -2.91 / -18.03 | 2500 | -322 |

The four episodes of the record (fills and net % of the coin's capital, by UTC entry date; `four-episodes.md`): UAI 08.11 −29.1 % (16 fills) in the base → −11.7 % (9 fills) at cap 4, +2.3 % (6) gated; SIREN 16.10 −11.7 → −5.3 % at cap 4, −0.2 % gated; Q 27.10 −8.0 % → −8.5 % at cap 4 (40 fills), +6.7 % gated; IRYS 23.10 0.0 % → 0.0 % at cap 4, +2.6 % with re-entry.

## Algorithm (for the card gate)
Per armed window of a coin (E1's tape slice D − 2 h … wend + 11 min, the coin's floor, ladder of 20 rungs, gate 1-s ≥ 1.5 σ), per cell: the first entry of each rung by `next_entry_b`; the earliest entry among the rungs is taken (time order, so the coin's ledger of open positions is read in non-decreasing time); refusals as above; an accepted fill is walked once with the centre exit and enters the ledger with its exit time; with re-entry on and the exit being the centre exit the rung is re-armed at the next print, otherwise freed. The ledger of a coin is one per cell and is carried across the coin's windows. Output: per cell the fills with entry / exit instants, net bps, MFE / MAE, the share of the decision second and the number of same-side positions open at the entry. Aggregation: `coin_metrics` (E1's, the owner's percent set) on the E1 base capital per coin, the band of R0, the critic's rule against three references.

## Weak points / not checked
- **One month, seen data;** the thresholds (cap 6 / 4 / 2, the gate 0.33) come from the brief and from R0, none is fitted here; the largest drawdown is one coin's number (UAI ungated, LYN / PTB / Q gated), so another month sets it by other coins.
- **The cap refusal model matters at the bar:** re-armed 87.8 % / dropped 89.9 % for cap 4 alone, against the 90 % bar; both are reported, the ranking uses the re-armed (engine) cells and the dropped cells are listed beside them (same largest drawdown in every pair).
- The gate is the approach share only; **R2's chosen gate (depth in V, windows) is not used and R3 has to be rerun on it** (`R3_CELLS="share:cap:mode:re,…"` takes a share threshold; another gate needs a kernel change).
- Re-entry only in reading (a) after a centre exit; no reading (b), no «grounded hypothesis» of why a price that returned is a new entry; the +35 / +41 pp is three to five coins and one month.
- The one-price ledger and the target guard never fired, so the refusals that bind here are the gate and the cap only. Maker fills are the touch model of the base (no queue position, no printed size, no message limit).
- Per-coin choice of the cap, a cap on both sides together, a cap in $ or on the open loss of the stack, and a second month are not run. The stack cap counts same-side positions of one coin; positions across coins are not capped.
- A pooled ex-UAI money share is used only as the cost column of the trade-off; no pooled average is a result here. The «ranking» is a rule (critic), not a verdict; the study goes to the critic.

## Development (a direction, not a closure)
- **What works and why:** the stack cap is the part that touches the idiocy the owner named: a 10-fill stack on UAI becomes 6 / 4 / 2, the UAI month −51.2 % → −34.8 / −24.1 / −13.0 % with 0 of 56 coins outside their band at cap 6 and 1 above / 1 below at cap 4 (money 98.8 % / 87.8–89.9 %); the drawdown falls on 2 coins and rises on 1 under cap 6 and cap 4 (12 and 2 under cap 2). On the gated base the tail has already moved to coins that lose steadily (LYN 12 episodes, PTB 12, Q 81), where a stack cap has nothing to cap.
- **What does not:** re-entry (a) adds money, not tail (+41 / +35 pp at an unchanged 53.5 % / 13.7 %), concentrated in 3–5 coins; it cannot pay for the cap on the gated base because there the cap does not buy tail until cap 2 (10.8 % at 72.8 %).
- **To try next (outsiders included):** (1) R3 again on R2's gate; (2) a coin-level lever for LYN / PTB / Q (a pause after a lost stack or after N small losses in a row — a coin guard, H2b-style, on the engine state of this pass); (3) a cap measured on the open loss of the stack in % of the coin's capital instead of on the count; (4) cap 3 and cap 5 beside 2 / 4 / 6 (the bar sits between 4 and 6).

## Files, commands, wall
`tools/p42/tk1125/`: `wick_r3_kernel.py` (the engine pass), `wick_r3.py` (driver), `wick_r3_agg.py` (tables, rule, reconcile), `run_wick_r3.sh`, `test_wick_r3.py` (5 tests). srv: code `/data/tk1125/code-r3`, raw run `/data/tk1125/wick-r3/run-main.npz` (copy here: `run-main.npz`, 0.6 MB, md5 725a7d2cec9f0c57a2757887c4b42ff4). Run: `OUT=/data/tk1125/wick-r3 NPROC=6 systemd-run --unit=tk1125-r3-main --property=Nice=19 --property=MemoryMax=40G bash run_wick_r3.sh`, then `python wick_r3_agg.py /data/tk1125/wick-r3 <out> <E1 ref dir> <R0 band csv>`; logs here: `main.log`, `agg.log`, `pytest.log`.
**Wall (srv, 6 processes, a pool over 71 coins, all 22 cells of a window on one tape decode): the run 144 s = 6.5 s a cell, against the base of 13.7 s a cell in R1 (410 s for 30 cell-runs); the aggregation is seconds.** The 3-coin smoke pass took 76 s. R2 ran beside on srv (Nice 19, load 2.8 → 7.4 of 8). Tests: 5 passed on the full run (control = E1 base, cap held, gate held, re-entry after a centre exit, the cell list). No trades-app layer is published (other executors publish).

# Stop combinations: a wide insurance stop + an exit on the stalled trade (+ far take) — TK-998, 11.12.2026

Owner 11.12 (verbatim): «ну вот я думаю что мы в комбинаторике стопов еще найдём что то» · «что если до него дайдёт 3 раза в месяц? а 5?» · «ну и нахуй мне такой стоп у меня будет ликвидация позиции по марже в любом случае» → «если так уебет». Pre-registration: Chronicle PS-1367 (`kb/task/TK-998/prereg.md`). Stored engine cells + stored 1-s tape, no engine run (`tools/p42/tk998/`, data `kb/task/TK-998/data/`). Money: % of the deposit, position = deposit, pp a month; K0N + e / K5N + e, 2025 (5 months) / 2026 (11 months), 1 bp a market leg. Seen data: 18 cells + 21 twins, found on these data.

## Owner table

| question | answer (numbers) |
|---|---|
| Does the exit on a stalled trade add money on top of a wide stop? | **No.** 0 of 18 cells beat the same stop without the exit in 4 of 4 periods. At 10 % stop + far take: −0,63 / −0,79 / +0,14 / −1,07 pp a month (K0N 2025 / 2026, K5N 2025 / 2026). The exit cuts the tail but the cut wins and small minuses cost more: K0N 2025: stops +20,3 %, small −12,9, wins −10,6 → −3,2 % in 5 months. |
| What does pay (the ledger, recounted) | Far take + 10 % stop vs the 2,5 % base: **+2,30 / +1,46 / +1,36 / +1,49 pp** (4 of 4); 4 % + far take +2,06 / +1,17 / +0,97 / +0,81. The exit is not in it. |
| The price of removing the tail («пересидка») | 10 % + far take + exit at 300 s still beats the base in 4 of 4 (**+1,67 / +0,66 / +1,50 / +0,42**) and the tail is gone: trades worse than −2,5 %: 4 · −25,4 → 1 · −5,1 (K0N 2025), 5 · −24,8 → 0 (2026), 3 · −20,3 → 1 · −5,1, 3 · −14,7 → 0. It costs 0,6 … 1,1 pp against the same stop without the exit in 3 of 4 periods. The exit catches 13 of the 15 tail trades, 7–10 of 100 firings (break-even 10–13 of 100: the break-even fell from ≈ 24 to 10–13, the hit rate stays just under it). |
| How often does a 10 % / 6 % / 4 % / 2,5 % stop get reached (D1) | per period, K0N / K5N: 10 %: 4 / 3 (2025), 5 / 3 (2026); 6 %: 6 / 5, 7 / 5; 4 %: 13 / 11, 11 / 8; 2,5 %: 20 / 17, 22 / 15. Worst month: 10 % — 1–2 (never 3); 6 % — 2; 4 % — 4 (Oct 2025); 2,5 % — 7 (Oct 2025). Longest run in a row 1–2; the most inside any 30 days at 10 % — 2. «3 a month, 5 a month» did not occur at 10 % in 15 months; if it did, arithmetic (модель): each hit −4,8 … −5,1 % of the deposit (once −10,25), so 3 ≈ −15 %, 5 ≈ −25 % in a month. |
| Account rule «after the 2nd hard stop in a month no new trades» (D2) | costs the 2,5 % base −0,86 / −1,30 / −1,44 / −0,97 pp (3,05 → 2,19 …); costs 4 % + far −1,9 / −0,6 / −1,9 / 0; costs 10 % + far 0 / −0,35 / 0 / 0 — a wide stop makes the rule nearly free (full grid in `data/tables.md`). |
| Stop slippage in the fastest moves (D3) | engine stop fills: median 0,02 % beyond the stop price; worst 3,45 % at the 2,5 % level (GUAUSDT 20.06.2026; price 5,9 % beyond the level inside 30 s), 1,96 % at 4 %, 0,19 % at 10 % (10 fills). Tape, 2,5 % level (42 crossings): +1 s / +5 s / +30 s median +0,003 / −0,025 / −0,074 %, worst +1,37 / +1,06 / +1,05 %. 10 % level: past the stored tape (engine fills only). Largest rise on the stored tape: 1 s +23,65 % (NEIROUSDT 22.08.2026), 5 s +23,71 % (QUSDT 28.03.2026) — below the +30,8 % liquidation at leverage 3 (brackets 09.12), above leverage 5. |

Best working cell (rule 1: > 0 against the base in 4 of 4, ≥ 2 neighbours also): **10 % stop + far take + exit at 300 s** — beats its twin (price alone) in 4 of 4, does not beat the same stop without the exit (the plus is the stop and the far take). One caveat: the exit's value is a tail insurance paid with 0,6 … 1,1 pp, not a gain.

## Grid: Δ pp a month against the engine base | against the same stop and take without the exit

(K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026; exit: 300 s = A, 600 s = B, +50 bps = C; twin Δ = cell minus its price-alone twin)

| stop | take | exit | vs base 4 periods | vs off 4 periods | twin Δ | works (4 of 4) | neighbours also | exit adds | beats twin |
|---|---|---|---|---|---|---|---|---|---|
| 2,5 % | base | off | +0.00 / +0.00 / +0.00 / +0.00 | — | — | — | | | |
| 2,5 % | base | 300 s | -0.90 / -0.09 / -0.10 / -0.46 | -0.90 / -0.09 / -0.10 / -0.46 | +0.97 / +0.30 / +0.90 / +0.35 | — | 1 | — | yes |
| 2,5 % | base | 600 s | -0.84 / +0.19 / +0.01 / -0.12 | -0.84 / +0.19 / +0.01 / -0.12 | +0.65 / -0.03 / +0.52 / -0.00 | — | 1 | — | — |
| 2,5 % | base | 300 s+50bp | -1.62 / -0.10 / -0.72 / -0.52 | -1.62 / -0.10 / -0.72 / -0.52 | +0.77 / +1.07 / +1.74 / +1.09 | — | 0 | — | yes |
| 2,5 % | far | off | +1.38 / +0.28 / +0.65 / +0.50 | — | — | yes | | | |
| 2,5 % | far | 300 s | +0.24 / +0.30 / +0.67 / +0.14 | -1.14 / +0.02 / +0.02 / -0.35 | +0.89 / +0.26 / +0.83 / +0.32 | yes | 2 | — | yes |
| 2,5 % | far | 600 s | +0.33 / +0.54 / +0.82 / +0.45 | -1.05 / +0.26 / +0.17 / -0.05 | +0.57 / -0.02 / +0.45 / +0.01 | yes | 2 | — | — |
| 2,5 % | far | 300 s+50bp | -0.36 / +0.30 / +0.14 / +0.10 | -1.74 / +0.02 / -0.51 / -0.40 | +1.09 / +0.93 / +2.07 / +0.99 | — | 2 | — | yes |
| 4 % | base | off | +0.68 / +0.81 / +0.37 / +0.28 | — | — | yes | | | |
| 4 % | base | 300 s | -0.62 / +0.27 / -0.38 / -0.18 | -1.30 / -0.54 / -0.76 / -0.46 | +1.07 / +0.79 / +0.74 / +0.70 | — | 1 | — | yes |
| 4 % | base | 600 s | -0.91 / +0.74 / -0.57 / +0.33 | -1.59 / -0.06 / -0.94 / +0.05 | +0.32 / +0.46 / -0.05 / +0.34 | — | 1 | — | — |
| 4 % | base | 300 s+50bp | -1.42 / -0.23 / -0.85 / -0.58 | -2.10 / -1.04 / -1.23 / -0.86 | +0.77 / +0.94 / +1.61 / +1.02 | — | 0 | — | yes |
| 4 % | far | off | +2.06 / +1.17 / +0.97 / +0.81 | — | — | yes | | | |
| 4 % | far | 300 s | +0.57 / +0.64 / +0.38 / +0.41 | -1.48 / -0.53 / -0.59 / -0.40 | +1.04 / +0.74 / +0.67 / +0.65 | yes | 3 | — | yes |
| 4 % | far | 600 s | +0.31 / +1.08 / +0.23 / +0.89 | -1.75 / -0.09 / -0.74 / +0.08 | +0.29 / +0.46 / -0.12 / +0.34 | yes | 2 | — | — |
| 4 % | far | 300 s+50bp | -0.17 / +0.17 / +0.02 / +0.03 | -2.22 / -1.01 / -0.96 / -0.78 | +1.10 / +0.80 / +1.94 / +0.92 | — | 3 | — | yes |
| 10 % | base | off | +0.97 / +1.09 / +0.77 / +0.97 | — | — | yes | | | |
| 10 % | base | 300 s | +0.47 / +0.28 / +0.72 / -0.17 | -0.50 / -0.81 / -0.05 / -1.14 | +1.62 / +0.79 / +1.29 / +0.70 | — | 1 | — | yes |
| 10 % | base | 600 s | -1.39 / +0.65 / -1.02 / +0.21 | -2.36 / -0.44 / -1.79 / -0.77 | -0.33 / +0.46 / -0.71 / +0.34 | — | 0 | — | — |
| 10 % | base | 300 s+50bp | -0.85 / -0.22 / -0.26 / -0.57 | -1.82 / -1.31 / -1.03 / -1.54 | +1.36 / +0.97 / +2.20 / +1.05 | — | 1 | — | yes |
| 10 % | far | off | +2.30 / +1.46 / +1.36 / +1.49 | — | — | yes | | | |
| 10 % | far | 300 s | +1.67 / +0.66 / +1.50 / +0.42 | -0.63 / -0.79 / +0.14 / -1.07 | +1.58 / +0.74 / +1.21 / +0.65 | yes | 2 | — | yes |
| 10 % | far | 600 s | -0.15 / +1.00 / -0.20 / +0.77 | -2.45 / -0.46 / -1.57 / -0.73 | -0.38 / +0.46 / -0.78 / +0.34 | — | 3 | — | — |
| 10 % | far | 300 s+50bp | +0.43 / +0.18 / +0.63 / +0.05 | -1.87 / -1.27 / -0.73 / -1.45 | +1.69 / +0.83 / +2.53 / +0.95 | yes | 1 | — | yes |

Works vs base 6 of 18, exit adds 0 of 18, works + 2 neighbours + exit adds: none. B (600 s) loses 2025 hard (−1,4 … −2,4 under 10 % stop); C (+50 bps against) is the worst of the three. Twins (price alone) lose 1,0 … 2,5 pp more than their state cells: the stalled state is a better signal than price, still not enough. Slot refill (freed slots given to later setups; after the first read, descriptive): +0,0 … +0,5 pp, no cell crosses its off-cell (`data/tables.md` last column).

## Three lines, key cells (all 28 rows and by-month tables: `kb/task/TK-998/data/tables.md`)

Columns: stops n · Σ %, small minuses n · Σ %, wins n · Σ %, tail n · Σ %, перехай (days), stops / minuses in a row, R:R, Sharpe. K0N 2025: base 20 · −29,6, 99 · −12,5, 128 · +57,4, 3 · −7,7, 40, 1 / 9, 1,27, 2,35; 10 % + far, no exit 4 · −25,4, 133 · −16,9, 100 · +69,1, 4 · −25,4, 67, 1 / 7, 2,24, 2,40; + 300 s exit 1 · −5,1, 151 · −29,8, 85 · +58,5, 1 · −5,1, 38, 1 / 9, 3,00, 3,03. K0N 2026: base 22 · −35,7, 140 · −17,0, 206 · +87,9, 5 · −14,0, 49, 2 / 5, 1,31, 2,98; 10 % + far 5 · −24,8, 197 · −25,8, 164 · +101,9, 5 · −24,8, 32, 1 / 8, 2,48, 3,41; + exit 0, 219 · −50,2, 147 · +92,7, 0, 53, 0 / 8, 2,75, 3,55. K5N rows in the data file.

## Weak points and what was not checked (В-264 false-negative attack)

Untested: later ages (900 / 1200 s), MFE thresholds other than 10 bps, «move the stop to 4 %» instead of exit, order-book condition (TK-994 § 4.4 count), engine run. Tape model (1-s lows, first trade after boundary), cell exits decide «alive», 18 first-come trades per cell have no tape; D1 6 % is a lower bound (8–13 trades past the tape), 4 % cross-checks the 4 % cell within 1; reconciliation: off-cells reproduce part3 within 0,02 pp (2025) / 0,05 pp (2026). Not a verdict on the idea of local capitulation: a verdict on this exit state at ages 300 / 600 s under these stops.

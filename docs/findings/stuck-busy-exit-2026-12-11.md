# The stuck-short exit on a busy coin — one engine run, 48 cells (TK-999, 11.12.2026)

Owner 11.12 (verbatim): «нахуй нам большой стоп. или нахуй нам вообще любой маломальсктй стоп если мы можем быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа. с перезаходом например если сетап не кололся» · «такие стопы - по отмене локального сценария нужно расставлять с учетом дребезга» · «в общем мой поинт там был такой - страховка не нужна потому что мы туда не собираемся идти».

Basis: the П-42 breakout engine on the proven tick store, lines K0N + e and K5N + e, 16 windows (Aug 2025 – 13 Nov 2026; 2025 = 5 months, 2026 = 11 months), one position = the whole deposit (first-come, as `part3.md`), engine fills as-is (the TK-989 fill-line correction ≈ −0,7 pp a month sits beside every absolute level; deltas are unaffected). Pre-registered before the run: Chronicle PS-1368 + L-926 (text `kb/task/TK-999/prereg.md`), binary md5 `65dcbf12e91cbe5ec988eabd7a69cd90`, 48 cells (8 reruns of stored cells, 24 verdict cells, 16 description cells); gate G-off PASS in all 16 windows (the 8 rerun cells byte-equal to the stored ones). Full output: `kb/task/TK-999/data/report.txt` / `report.json`, run log `run.log`.

## 1. Answer — two questions, two answers

The owner asked whether the fast exit can replace the stop. The registered verdict (rule 1) answers another question: does the rule add money to the same stop and take. Both answers follow. Numbers: the 16 months (Aug 2025 – 13 Nov 2026), K0N / K5N, % of the deposit, one position at a time; **found on these data** — the state and the busy flag were picked on these very trades by the TK-996 critic among 6 flags and 15 cells (sizes, not proofs). Independent critic read: `docs/research/reviews/tk999-critic-2026-12-11.md` (verdict FIX, text only; every number of this finding reproduces).

**A. Against today's base (2,5 % stop): the 10 % stop + the rule, no re-entry — no hard stop in 16 months, the same money.** Hard stops 42 / 32 → 0 / 0 (the base: up to 7 a month); worst trade −3,05 → −2,12 % (the 10 % stop alone: −10,25 %); month % 3,49 against 3,15 (K0N), 3,77 against 3,85 (K5N): 16 months +0,34 [−0,63; +1,35] / −0,08 [−0,98; +0,85] pp a month (2025 +1,25 / +0,86, 2026 −0,08 / −0,51) — **a true plus as the shape of the months, zero in money**; drawdown 8,0 → 4,2 % and 5,5 → 2,5 %; longest wait for a new high 49 → 34 and 41 → 35 days; minus months 4 → 1 and 2 → 2; months ≥ 3 %: 8 = 8 and 11 = 11; Sharpe by day 2,75 → 3,89 and 3,61 → 4,49. The price: win rate 54 → 46 % and 56 → 48 %, small minuses 239 → 331, wins 334 → 287; against the 10 % stop without the rule it gives up 0,7 / 1,0 pp a month (the 9 trades of −5 … −10 %). With the far take: month % 4,20 against 3,15 and 4,38 against 3,85 (+2,43 · +0,42 · +1,33 · +0,16 over the base), no stop, drawdown 5,3 / 3,2 %, months ≥ 3 % 8 → 7 and 11 → 9 — the stop and the take pay, the rule subtracts (−1,04 / −1,34 in 2026). This is «нахуй нам стоп» answered yes on seen data. Caveat: all 9 tail trades were caught on the data the rule was picked on; one missed trade = −5 … −10 % = 0,3–0,6 pp a month; forward months decide.

### The 16 months, K0N: net % of the deposit (hard stops in the month)

| month | base, 2,5 % stop | 2,5 % stop + rule + re-entry | 10 % stop + rule, no re-entry | 10 % stop + far take + rule |
|---|---|---|---|---|
| 2025-08 | −2,14 (5) | −0,91 (1) | +0,97 (0) | +1,25 (0) |
| 2025-09 | −0,22 (4) | +0,05 (1) | +0,16 (0) | +1,26 (0) |
| 2025-10 | −0,01 (7) | −0,89 (4) | +2,41 (0) | +1,95 (0) |
| 2025-11 | +10,46 (2) | +10,01 (1) | +10,81 (0) | +15,99 (0) |
| 2025-12 | +7,16 (2) | +6,66 (1) | +7,18 (0) | +6,93 (0) |
| 2026-01 | +5,22 (4) | +5,27 (2) | +6,16 (0) | +9,18 (0) |
| 2026-02 | +4,28 (1) | +2,48 (1) | +4,13 (0) | +5,28 (0) |
| 2026-03 | +1,36 (2) | +0,23 (2) | +1,48 (0) | +1,19 (0) |
| 2026-04 | +3,58 (3) | +5,26 (0) | +3,18 (0) | +1,97 (0) |
| 2026-05 | +8,48 (2) | +7,75 (0) | +4,67 (0) | +8,12 (0) |
| 2026-06 | −0,12 (4) | +4,67 (0) | +3,45 (0) | +4,57 (0) |
| 2026-07 | +1,87 (2) | +2,50 (1) | +4,11 (0) | +2,58 (0) |
| 2026-08 | +1,90 (2) | +0,59 (1) | +2,18 (0) | +4,47 (0) |
| 2026-09 | +5,30 (1) | +3,93 (0) | +2,57 (0) | +1,60 (0) |
| 2026-10 | +0,04 (1) | −0,12 (0) | −0,44 (0) | −1,09 (0) |
| 2026-11 (13 days) | +3,30 (0) | +3,05 (0) | +2,87 (0) | +1,92 (0) |
| Σ K0N | +50,47 (42) | +50,52 (15) | +55,89 (0) | +67,19 (0) |
| Σ K5N | +61,60 (32) | +59,33 (11) | +60,35 (0) | +70,00 (0) |

Column 3 against the base: better in 9 months, worse in 7; the two big give-backs are May and September 2026 (−3,81, −2,73: 1–2 stops in the month, 5–6 wins cut). Source: critic's `docs/research/reviews/tk999-critic-2026-12-11/critic-read.txt` `cr:141-161` (K5N `cr:163-183`). Key lines of column 3 against the base, 16 months (K0N / K5N): stops 42 → 0 / 32 → 0; trades losing ≥ 1 %: 42 → 5 / 32 → 2; small minuses in a row 9 → 9 / 8 → 8, stops in a row 2 → 0 / 2 → 0; R:R 1,29 → 2,08 / 1,42 → 2,28; month Sharpe 0,90 → 1,25 / 1,16 → 1,35 (table in section 3).

**B. Against the same stop and take (the registered verdict, rule 1): the rule adds no money — «не работает» is right for THIS question only.** None of the 24 cells beats its own no-rule cell in 4 of 4 periods (best: 2,5 % stop + far take + one re-entry, −0,12 / +0,23 / −0,24 / +0,07 = −0,05 summed, plus in 2 of 4 periods, 90 % interval of every period straddles zero); also 0 of 24 with a plus in both years on either line. «4 of 4» is two years counted on two lines: K5N is inside K0N (527 of its 528 trades are K0N trades), so it is «2 of 2 years». At the 2,5 % stop with the owner's immediate re-entry: 0,00 [−0,66; +0,72] (K0N) / −0,14 [−0,74; +0,50] (K5N) pp a month over 16 months — not distinguishable from zero; the stop line moves into the small minuses one to one. The number «−3,0 % in 16 months (−0,19 pp a month)» below is the cell **without the re-entry** (2,5 % stop + base take, rule, no re-entry).

- **It removes the big stops (found on these data).** 81 % of the 2,5 % stops (34 of 42, K0N) and all stops of the 10 % stop are cut; the 9 tail trades of the 10 % stop (−5 … −10 % each) become small exits (all 9 exit at 60 s at −0,05 … −1,39 %; 7 of the 9 are base stops the rule was fitted on); tail trades (worse than −2,5 %) 4 / 5 → 0 in K0N 2025 / 2026 with no re-entry.
- **It pays for them with the small minuses and the wins it cuts.** The rule fires on 128 of 619 trades (21 %, K0N 2,5 % base, no re-entry): 34 stops (−55,1 % → −16,5 %, **+38,6 % saved**), 42 small minuses (−4,5 → −10,7, −6,2 %), 51 wins (+21,1 → −14,3, **−35,4 %**); net −3,0 % over 16 months = −0,19 pp a month (**no re-entry**). The tape model of the critic predicted +38,5 / −6,3 / −35,6 — the engine reproduces it within 0,2 %.
- **A wide stop does not make the rule pay against the same cell.** 10 % stop + far take + rule against the same cell without the rule: −0,7 … −1,0 pp a month over 16 months (K0N / K5N: −0,68 [−2,41; +1,18] / −0,93 [−2,43; +0,73], the interval holds zero), because the rule's price (small minuses and cut wins) is bigger than the tail it removes. That is the comparison with its own cell; the owner's question is answered in A (against the base the same cell has no hard stop and the same money).
- Cells that beat the 2,5 % base in 4 of 4 exist (2,5 % + far take × 3 rule variants, 10 % + far take, no re-entry): **the stop and the take pay, not the rule** (their own cell without the rule beats the base in 4 of 4 too; verdict rule 3).

## 2. Owner table — pp a month, Δ against the same cell without the rule and against the 2,5 % base

| stop + take | rule | Δ vs the same cell without the rule (K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026) | plus in | Δ vs the 2,5 % base | plus in | without the 5 best setups (vs same cell; **by construction**) | without the 5 worst setups (the mirror) |
|---|---|---|---|---|---|---|---|
| 2,5 % stop + base take | rule, no re-entry | +0.09 · -0.34 · +0.06 · -0.62 | 2 of 4 | +0.09 · -0.34 · +0.06 · -0.62 | 2 of 4 | -1.61 · -1.24 · -1.64 · -1.46 | +1.47 · +0.28 · +1.44 · -0.00 |
| 2,5 % stop + base take | rule + one re-entry | -0.07 · +0.04 · -0.18 · -0.13 | 1 of 4 | -0.07 · +0.04 · -0.18 · -0.13 | 1 of 4 | -1.19 · -0.71 · -1.28 · -0.76 | +0.59 · +0.36 · +0.48 · +0.18 |
| 2,5 % stop + base take | rule + re-entry + rule once more | +0.09 · -0.07 · -0.02 · -0.28 | 1 of 4 | +0.09 · -0.07 · -0.02 · -0.28 | 1 of 4 | -1.27 · -0.82 · -1.37 · -0.91 | +0.83 · +0.35 · +0.73 · +0.14 |
| 2,5 % stop + far take | rule, no re-entry | -0.06 · -0.13 · -0.10 · -0.45 | 0 of 4 | +1.32 · +0.16 · +0.55 · +0.05 | 4 of 4 | -1.76 · -1.03 · -1.80 · -1.29 | +1.59 · +0.50 · +1.55 · +0.17 |
| 2,5 % stop + far take | rule + one re-entry | -0.12 · +0.23 · -0.24 · +0.07 | 2 of 4 | +1.26 · +0.51 · +0.41 · +0.57 | 4 of 4 | -1.21 · -0.48 · -1.31 · -0.56 | +0.55 · +0.51 · +0.43 · +0.34 |
| 2,5 % stop + far take | rule + re-entry + rule once more | -0.09 · +0.14 · -0.21 · -0.05 | 1 of 4 | +1.29 · +0.43 · +0.44 · +0.44 | 4 of 4 | -1.45 · -0.57 · -1.56 · -0.69 | +0.84 · +0.56 · +0.73 · +0.35 |
| 10 % stop + base take | rule, no re-entry | +0.29 · -1.17 · +0.09 · -1.48 | 2 of 4 | +1.25 · -0.08 · +0.86 · -0.51 | 2 of 4 | -4.76 · -3.05 · -4.05 · -2.60 | +2.05 · -0.56 · +1.59 · -0.86 |
| 10 % stop + base take | rule + one re-entry | -1.64 · -0.24 · -1.89 · -0.52 | 0 of 4 | -0.67 · +0.86 · -1.11 · +0.45 | 2 of 4 | -3.61 · -2.12 · -2.92 · -1.63 | -0.12 · +0.23 · -0.75 · -0.10 |
| 10 % stop + base take | rule + re-entry + rule once more | -1.97 · -0.57 · -2.21 · -0.80 | 0 of 4 | -1.00 · +0.53 · -1.44 · +0.17 | 2 of 4 | -3.94 · -2.45 · -3.25 · -1.92 | -0.43 · -0.01 · -1.01 · -0.28 |
| 10 % stop + far take | rule, no re-entry | +0.13 · -1.04 · -0.03 · -1.34 | 1 of 4 | +2.43 · +0.42 · +1.33 · +0.16 | 4 of 4 | -4.92 · -2.92 · -4.16 · -2.47 | +2.06 · -0.37 · +1.68 · -0.72 |
| 10 % stop + far take | rule + one re-entry | -1.67 · -0.09 · -1.88 · -0.30 | 0 of 4 | +0.63 · +1.37 · -0.52 · +1.19 | 3 of 4 | -3.63 · -1.97 · -2.89 · -1.43 | -0.19 · +0.46 · -0.74 · +0.10 |
| 10 % stop + far take | rule + re-entry + rule once more | -2.13 · -0.43 · -2.34 · -0.61 | 0 of 4 | +0.17 · +1.02 · -0.98 · +0.89 | 3 of 4 | -4.09 · -2.31 · -3.36 · -1.73 | -0.45 · +0.18 · -0.97 · -0.08 |

Reading the table: «plus in» counts periods with Δ > 0; the verdict needs 4 of 4 against the same cell (rule 1) and separately against the base (rule 2). **«4 of 4» = two years: K5N is inside K0N (527 of its 528 trades are K0N trades), so the two lines are one sample counted twice.** **Best of 24 cells (flag: 24 looked at):** 2,5 % stop + far take + one re-entry, by the sum of the 4 periods −0,05 (not a plus). The «without the 5 best setups» column removes the 5 setups (window, coin, level; re-entries included) with the largest gain of the rule: what is left is −0,5 … −4,9 pp in every row. **That concentration is by construction:** a rule that swaps a few big stops for many small exits always reads so (their gain: +0,6 … +5,1 pp a month). The mirror column removes the 5 setups with the largest LOSS of the rule instead, and the rows turn plus (the owner's cell +0,59 · +0,36 · +0,48 · +0,18) — neither column is a result, both are the shape of a trade-off. Found on these data, as everything here.

## 3. The best cell first, and the cells the owner asked for

**Against today's 2,5 % base, key metrics, 16 months (K0N / K5N)** — the owner's cell and the three 10 % cells (critic's own read of the engine rows, `docs/research/reviews/tk999-critic-2026-12-11/critic-read.txt` `cr:38,44,62,65,74,77,90,96,114,117,126,129`; found on these data); the monthly table is in section 1.

| metric | base, 2,5 % stop | 2,5 % stop + rule + one re-entry | 10 % stop alone | 10 % stop + rule, no re-entry | 10 % + far take alone | 10 % + far take + rule, no re-entry |
|---|---|---|---|---|---|---|
| pp a month (month mean %) | 3,15 / 3,85 | 3,16 / 3,71 | 4,21 / 4,76 | 3,49 / 3,77 | 4,87 / 5,30 | 4,20 / 4,38 |
| Δ vs the base, pp a month, 16 months (90 % day-block interval where the critic printed it) | — | 0,00 [−0,66; +0,72] / −0,14 [−0,74; +0,50] vs the same cell without the rule | +1,06 / +0,91 | +0,34 [−0,63; +1,35] / −0,08 [−0,98; +0,85] | +1,72 / +1,45 | +1,05 / +0,53 |
| hard stops n (max in a month) | 42 (7) / 32 (7) | 15 (4) / 11 (4) | 9 (2) / 6 (1) | 0 (0) / 0 (0) | 9 (2) / 6 (1) | 0 (0) / 0 (0) |
| trades losing ≥ 1 % n | 42 / 32 | 18 / 12 | 9 / 6 | 5 / 2 | 9 / 6 | 5 / 2 |
| worst trade % | −3,05 / −3,05 | −3,00 / −3,00 | −10,25 / −10,25 | −2,12 / −1,39 | −10,25 / −10,25 | −2,12 / −1,39 |
| worst month % | −2,14 / −1,96 | −0,91 / −1,42 | −1,19 / −1,38 | −0,44 / −1,74 | −1,74 / −0,94 | −1,09 / −2,15 |
| minus months | 4 / 2 | 3 / 3 | 2 / 2 | 1 / 2 | 1 / 2 | 1 / 1 |
| months ≥ 3 % | 8 / 11 | 8 / 11 | 9 / 12 | 8 / 11 | 10 / 12 | 7 / 9 |
| max drawdown % | 7,98 / 5,49 | 6,89 / 4,67 | 10,27 / 10,27 | 4,23 / 2,52 | 10,46 / 10,46 | 5,30 / 3,18 |
| days to a new high | 49 / 41 | 71 / 36 | 69 / 50 | 34 / 35 | 67 / 47 | 37 / 37 |
| stops / minuses in a row | 2 / 9 · 2 / 8 | 1 / 13 · 1 / 12 | 1 / 7 · 1 / 8 | 0 / 9 · 0 / 8 | 1 / 8 · 1 / 9 | 0 / 11 · 0 / 9 |
| win rate % | 54 / 56 | 47 / 49 | 57 / 59 | 46 / 48 | 44 / 45 | 35 / 37 |
| R:R | 1,29 / 1,42 | 1,75 / 1,90 | 1,36 / 1,56 | 2,08 / 2,28 | 2,36 / 2,65 | 3,41 / 3,66 |
| Sharpe, month / day | 0,90 / 2,75 · 1,16 / 3,61 | 0,96 / 3,07 · 1,21 / 3,85 | 1,07 / 2,82 · 1,45 / 3,44 | 1,25 / 3,89 · 1,35 / 4,49 | 1,12 / 2,92 · 1,38 / 3,41 | 1,00 / 3,67 · 1,17 / 4,12 |
| trades | 615 / 528 | 711 / 612 | 603 / 521 | 618 / 531 | 603 / 521 | 618 / 531 |

Three lines per cell (stops, small minuses, wins) and the rule exits as a fourth line; tail = trades worse than −2,5 %; key metrics per year; «days to a new high» = longest stretch without a new equity high. K0N / K5N with the rule against the same cell without it.

**2,5 % stop + far take**

| line | rule | year | trades | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | rule exits n · Σ % | tail (worse than −2,5 %) n · Σ % | pp a month | win rate % | R:R | days to a new high | Sharpe | stops / minuses in a row | worst month % | months ≥ 3 % (which) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N | without the rule | 2025 | 247 | 20 · -29.6 | 130 · -16.3 | 97 · +68.1 | 0 · +0.0 | 3 · -7.7 | **+4.43** | 39 | 2.29 | 40 | 2.81 | 1 / 11 | -1.7 | 2 of 5 (11, 12) |
| K0N | without the rule | 2026 | 368 | 22 · -35.7 | 189 · -24.8 | 157 · +98.8 | 0 · +0.0 | 5 · -14.0 | **+3.48** | 43 | 2.20 | 54 | 2.77 | 2 / 8 | -0.7 | 5 of 11 (01, 02, 05, 08, 09) |
| K0N | rule + one re-entry | 2025 | 287 | 8 · -12.9 | 182 · -33.1 | 97 · +67.6 | 52 · -16.8 | 2 · -5.2 | **+4.31** | 34 | 2.88 | 47 | 2.88 | 1 / 15 | -0.7 | 2 of 5 (11, 12) |
| K0N | rule + one re-entry | 2026 | 424 | 7 · -10.6 | 259 · -49.3 | 158 · +100.8 | 75 · -24.7 | 1 · -3.0 | **+3.71** | 37 | 2.83 | 65 | 3.20 | 1 / 10 | -0.5 | 5 of 11 (01, 02, 04, 05, 06) |
| K5N | without the rule | 2025 | 220 | 17 · -24.5 | 116 · -14.9 | 87 · +61.9 | 0 · +0.0 | 2 · -5.2 | **+4.49** | 40 | 2.40 | 37 | 3.10 | 1 / 9 | -1.4 | 3 of 5 (09, 11, 12) |
| K5N | without the rule | 2026 | 308 | 15 · -24.1 | 151 · -19.7 | 142 · +91.6 | 0 · +0.0 | 3 · -8.7 | **+4.35** | 46 | 2.45 | 54 | 3.69 | 2 / 6 | -1.8 | 5 of 11 (01, 02, 05, 08, 09) |
| K5N | rule + one re-entry | 2025 | 258 | 7 · -11.6 | 164 · -28.5 | 87 · +61.4 | 47 · -13.5 | 2 · -5.2 | **+4.26** | 34 | 3.01 | 37 | 3.08 | 1 / 13 | -0.4 | 3 of 5 (09, 11, 12) |
| K5N | rule + one re-entry | 2026 | 354 | 4 · -6.9 | 206 · -37.7 | 144 · +93.3 | 61 · -18.4 | 1 · -3.0 | **+4.42** | 41 | 3.05 | 41 | 4.08 | 1 / 8 | -1.5 | 7 of 11 (01, 02, 04, 05, 06, 08, 09) |

**2,5 % stop + base take**

| line | rule | year | trades | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | rule exits n · Σ % | tail (worse than −2,5 %) n · Σ % | pp a month | win rate % | R:R | days to a new high | Sharpe | stops / minuses in a row | worst month % | months ≥ 3 % (which) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N | without the rule | 2025 | 247 | 20 · -29.6 | 99 · -12.5 | 128 · +57.4 | 0 · +0.0 | 3 · -7.7 | **+3.05** | 52 | 1.27 | 40 | 2.35 | 1 / 9 | -2.1 | 2 of 5 (11, 12) |
| K0N | without the rule | 2026 | 368 | 22 · -35.7 | 140 · -17.0 | 206 · +87.9 | 0 · +0.0 | 5 · -14.0 | **+3.20** | 56 | 1.31 | 49 | 2.98 | 2 / 5 | -0.1 | 6 of 11 (01, 02, 04, 05, 09, 11) |
| K0N | rule + one re-entry | 2025 | 287 | 8 · -12.9 | 152 · -29.3 | 127 · +57.2 | 52 · -16.8 | 2 · -5.2 | **+2.98** | 44 | 1.70 | 47 | 2.50 | 1 / 13 | -0.9 | 2 of 5 (11, 12) |
| K0N | rule + one re-entry | 2026 | 424 | 7 · -10.6 | 212 · -41.4 | 205 · +87.6 | 75 · -24.7 | 1 · -3.0 | **+3.24** | 48 | 1.80 | 71 | 3.41 | 1 / 6 | -0.1 | 6 of 11 (01, 04, 05, 06, 09, 11) |
| K5N | without the rule | 2025 | 220 | 17 · -24.5 | 88 · -11.2 | 115 · +55.0 | 0 · +0.0 | 2 · -5.2 | **+3.85** | 52 | 1.40 | 41 | 3.15 | 1 / 8 | -2.0 | 3 of 5 (09, 11, 12) |
| K5N | without the rule | 2026 | 308 | 15 · -24.1 | 110 · -13.1 | 183 · +79.6 | 0 · +0.0 | 3 · -8.7 | **+3.85** | 59 | 1.46 | 35 | 3.88 | 2 / 5 | -1.3 | 8 of 11 (01, 02, 04, 05, 07, 08, 09, 11) |
| K5N | rule + one re-entry | 2025 | 258 | 7 · -11.6 | 137 · -24.8 | 114 · +54.8 | 47 · -13.5 | 2 · -5.2 | **+3.67** | 44 | 1.90 | 34 | 3.23 | 1 / 12 | -0.6 | 3 of 5 (09, 11, 12) |
| K5N | rule + one re-entry | 2026 | 354 | 4 · -6.9 | 167 · -31.3 | 183 · +79.2 | 61 · -18.4 | 1 · -3.0 | **+3.73** | 52 | 1.94 | 36 | 4.24 | 1 / 6 | -1.4 | 8 of 11 (01, 04, 05, 06, 07, 08, 09, 11) |

**10 % stop + far take**

| line | rule | year | trades | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | rule exits n · Σ % | tail (worse than −2,5 %) n · Σ % | pp a month | win rate % | R:R | days to a new high | Sharpe | stops / minuses in a row | worst month % | months ≥ 3 % (which) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N | without the rule | 2025 | 237 | 4 · -25.4 | 133 · -16.9 | 100 · +69.1 | 0 · +0.0 | 4 · -25.4 | **+5.35** | 42 | 2.24 | 67 | 2.40 | 1 / 7 | +0.4 | 3 of 5 (10, 11, 12) |
| K0N | without the rule | 2026 | 366 | 5 · -24.8 | 197 · -25.8 | 164 · +101.9 | 0 · +0.0 | 5 · -24.8 | **+4.66** | 45 | 2.48 | 32 | 3.41 | 1 / 8 | -1.7 | 7 of 11 (01, 02, 04, 05, 06, 07, 09) |
| K0N | rule, no re-entry | 2025 | 250 | 0 · +0.0 | 169 · -32.0 | 81 · +59.4 | 53 · -16.8 | 0 · +0.0 | **+5.48** | 32 | 3.87 | 37 | 4.18 | 0 / 11 | +1.3 | 2 of 5 (11, 12) |
| K0N | rule, no re-entry | 2026 | 368 | 0 · +0.0 | 232 · -47.6 | 136 · +87.4 | 77 · -27.3 | 0 · +0.0 | **+3.62** | 37 | 3.13 | 36 | 3.40 | 0 / 11 | -1.1 | 5 of 11 (01, 02, 05, 06, 08) |
| K5N | without the rule | 2025 | 214 | 3 · -20.3 | 122 · -16.0 | 89 · +62.4 | 0 · +0.0 | 3 · -20.3 | **+5.21** | 42 | 2.41 | 31 | 2.46 | 1 / 9 | -0.9 | 4 of 5 (09, 10, 11, 12) |
| K5N | without the rule | 2026 | 307 | 3 · -14.7 | 157 · -20.2 | 147 · +93.6 | 0 · +0.0 | 3 · -14.7 | **+5.35** | 48 | 2.93 | 37 | 4.33 | 1 / 6 | -0.6 | 8 of 11 (01, 02, 03, 04, 05, 06, 07, 09) |
| K5N | rule, no re-entry | 2025 | 223 | 0 · +0.0 | 151 · -27.3 | 72 · +53.2 | 48 · -13.6 | 0 · +0.0 | **+5.18** | 32 | 4.09 | 33 | 4.34 | 0 / 9 | +0.4 | 3 of 5 (09, 11, 12) |
| K5N | rule, no re-entry | 2026 | 308 | 0 · +0.0 | 186 · -35.9 | 122 · +80.0 | 62 · -19.8 | 0 · +0.0 | **+4.01** | 40 | 3.40 | 37 | 4.02 | 0 / 9 | -2.1 | 6 of 11 (01, 02, 05, 06, 08, 09) |


What the tables say, in trading words:

- **Best cell — 2,5 % stop + far take + one re-entry** (+4,31 / +3,71 K0N, +4,26 / +4,42 K5N; without the rule +4,43 / +3,48, +4,49 / +4,35): the rule gives back −0,12 / −0,24 in 2025, takes +0,23 / +0,07 in 2026. Stops 20 → 8 and 22 → 7 (K0N), wins stay (97 · +68,1 → 97 · +67,6), the small minuses grow 130 · −16,3 → 182 · −33,1 (the rule exits plus the re-entries). Worst month −1,7 → −0,7 (K0N 2025); stops in a row 1 / 2 → 1 / 1; minuses in a row grow 11 → 15 and 8 → 10; days to a new high 40 → 47 (2025), 54 → 65 (2026).
- **The owner's cell — 2,5 % stop + base take + one immediate re-entry** (`x_e25_cn` + rule): K0N +2,98 / +3,24 against +3,05 / +3,20 without it (−0,07 / +0,04); K5N +3,67 / +3,73 against +3,85 / +3,85. Stops 20 · −29,6 → 8 · −12,9 (2025), 22 · −35,7 → 7 · −10,6 (2026); small minuses 99 · −12,5 → 152 · −29,3 and 140 · −17,0 → 212 · −41,4; wins 128 · +57,4 → 127 · +57,2 (2025), 206 · +87,9 → 205 · +87,6 (2026) — the re-entry brings the wins back, the rule exits and the re-entries are the extra small minuses. Months ≥ 3 %: 2 of 5 / 6 of 11 both with and without (2025 Nov, Dec; 2026: Jun instead of Feb in the rule cell).
- **10 % stop + far take, rule, no re-entry** (the tail line): tail 4 · −25,4 → 0 and 5 · −24,8 → 0 (K0N), 3 · −20,3 → 0 and 3 · −14,7 → 0 (K5N), «stops in a row» 1 → 0, worst month +0,4 → +1,3 (K0N 2025); but pp a month +5,35 → +5,48 (2025) and +4,66 → +3,62 (2026), K5N +5,21 → +5,18 and +5,35 → +4,01; 2026 in money: the 5 tail trades saved +24,8 %, the cut wins cost −14,5 % (101,9 → 87,4) and the new small minuses −21,8 % (−25,8 → −47,6), net −11,5 % = −1,04 pp a month; 2025: +25,4 − 9,7 − 15,1 = +0,6 % = +0,13 pp.
- All 48 cell-years (3 rules × 4 stop/take × 2 lines × 2 years) against their no-rule cell: months ≥ 3 % fewer in 20, equal in 21, more in 7; worst month better in 31; days to a new high shorter in 19, longer in 25, equal in 4. Against its own no-rule cell the rule smooths the worst month and does not shorten the wait for a new high; **against the 2,5 % base the no-re-entry 10 % cells shorten it: 49 → 34 / 37 and 41 → 35 / 37 days** (K0N / K5N, 10 % + base take / + far take; critic). Example: 10 % + far take loses a month ≥ 3 % in K0N 2025 (3 of 5 → 2 of 5, October) and in K5N 2026 (8 of 11 → 6 of 11).

## 4. What the rule hits (stop enrichment in money, not in counts)

Matched to the same setup in the no-rule cell (window, coin, level, signal). K0N / K5N, 2,5 % stop, no re-entry:

| | fires on | of them stops · small minuses · wins in the no-rule cell | stops cut % of all stops | trades cut % of all trades | no-rule result of those trades, Σ % (stops · small · wins) | at the rule exit, Σ % (stops · small · wins · all) |
|---|---|---|---|---|---|---|
| K0N 2,5 % + base take | 128 | 34 · 42 · 51 | 81 | 21 | −55,1 · −4,5 · +21,1 | −16,5 · −10,7 · −14,3 · −41,4 |
| K5N 2,5 % + base take | 109 | 27 · 36 · 45 | 84 | 20 | −42,2 · −3,9 · +20,4 | −10,6 · −9,3 · −12,0 · −31,9 |

Enrichment is real (×3,9: 81 % of the stops for 21 % of the trades; **found on these data** — the flag was chosen to catch the stops) — and still not enough: the 93 non-stop trades the rule cuts were worth +16,6 % and the exit turns them into −25,0 %, the 34 stops were worth −55,1 % and the exit saves 38,6 %. **Net −3,0 % (K0N) and −6,2 % (K5N) over 16 months, without the re-entry** (2,5 % stop + base take) = −0,19 / −0,39 pp a month; with the owner's re-entry the same cell is 0,00 / −0,14 pp (section 1, B). The four-cell count (K0N 2,5 %, 615 trades): the rule fires on a stop 34 times (true +), on a non-stop 93 times (false +), misses 8 stops (false −, 19 %), stays quiet on 480 non-stops (true −); precision 27 % against the stop base rate 6,8 %. The 34 caught stops are the +38,6 %; a wrongly cut trade costs 0,45 % on average (41,6 % over 93 trades).

## 5. Engine against the critic's tape model

2,5 % stop + base take, Δ pp a month against the same cell without the rule, 16 months (5 × 2025 + 11 × 2026): K0N no re-entry engine −0,20 against tape −0,22; one re-entry +0,00 against −0,07; re-entry + rule once more −0,02 against +0,02. K5N: −0,41 against −0,43; −0,14 against −0,23; −0,20 against −0,16. **Within 0,09 pp a month in all six numbers, the sign of the no-re-entry cell and of the one-re-entry cell the same.** **Trade by trade (critic): every engine exit of the no-re-entry cell is a tape fire and the reverse — 127 of 127 (K0N), 108 of 108 (K5N); nothing was dropped by missing quantity data (0 trades, 0 stops; no warning in the 16 window logs).** The one extra engine exit (the 128th, RAVE 27.12.2025) is a trade of a freed slot, absent in the no-rule cell. The three money lines of the first rule row agree to 0,2 % (section 1). Per period the agreement is looser for the re-entry cells: K0N one re-entry 2025 / 2026 engine −0,07 / +0,04 against tape +0,16 / −0,18; re-entry + rule once more +0,09 / −0,07 against +0,54 / −0,24 (no re-entry: +0,09 / −0,34 against +0,05 / −0,35). In 2025 the engine's re-entry cell has 2 tail trades (−5,2 %) where the no-re-entry cell has none. So the tape model is a good predictor of the engine's 16-month money and of its sign; it over-states the 2025 half of the re-entry cells.

## 6. The re-entry

Engine counters over the 16 windows (K0N cells / K5N cells): 155 / 134 re-entry signals at the entry line = 132 / 115 entered + 23 / 19 without a fill + 0 rejected by the portfolio; the 22 / 17 «no fresh approach» are rule exits that produced no signal; the first-come view (one position at a time) shows +92 / +80 trades against the no-re-entry cell. Counters of the 2,5 % cells (the 10 % cells: 24 / 18 without a fresh approach). **The re-entries under the wide stop (critic):** of the 93 re-entries of the 10 % cells (K0N) 2 ride to the 10 % stop — TURBO 13.10.2025 −5,06 and SQD 29.11.2025 −10,25 (= −15,3 %) — and the other 91 earn +15,9 % (2025 −9,6 %, 2026 +10,3 %); **the whole 2025 minus of the 10 % re-entry cells (−1,64 / −1,89 pp a month, K0N / K5N) is these two trades**, and «the rule once more» does not exit them. The re-entry brings back the wins the rule cut (2,5 % + base: wins 107 → 127, 177 → 205) and puts part of the tail back (K0N 2,5 % tail 0 → 2 and 0 → 1 trades). The cooldown version (the engine's own later signals after 5 minutes, description cells, not in the verdict): K0N 2,5 % + base take +3,18 / +3,23 against +2,98 / +3,24 at the entry line; K0N 10 % + base take +2,83 / +3,49 against +2,38 / +4,06; no consistent order (no cooldown is not better).

## 7. Weak points (Слабые места) — the attack in both directions

- **false + attack (the best cell = a plus?)** No plus: the best cell is −0,05 summed, a plus in 2 of 4 periods, interval of each period straddles zero (K0N 2026 [−0,52; +1,08], K5N 2026 [−0,57; +0,83]). Seen data: the rule and the busy flag were picked by the TK-996 critic among 6 flags and 15 cells on these trades (not TK-998), best of 24 new cells flagged; 2025 is 5 months; the engine run is the first real-engine look, not a forward test. The «beats the base in 4 of 4» cells are the far take / 10 % stop effect of TK-998, not the rule.
- **false − attack (a «no» as hard as a «yes»)** — what was **not** checked: the age (60 s only; the critic's 63 tape cells with 120 … 1200 s: 0 of 63 above their own cell in 4 of 4, `docs/research/reviews/tk998-critic-2026-12-11.md:56`); the 10 bps and the median busy threshold (one flag); the state alone `skf = 0` (not in the 48 cells; critic's tape count −1,70 pp); the quiet side (critic's tape −1,48); a limit exit instead of the market exit (engine fills as-is, 4 ms; no maker exit modelled); the book flag (second arm, skipped: the engine reads no order book; critic's tape lead +0,33 pp, 2025 +0,79 / 2026 +0,11, one year, p 0,20 inside line 5 — stays a lead); a rule per coin class or per time of day; a size cut instead of an exit; the re-entry with its own stop. The check is **blind per period** to an effect of ±0,2 pp (the day-block 90 % interval of one period's Δ is ±1 … ±4 pp a month); what it does see is the money accounting of section 4 and the same sign in 16 months for both lines, so «не работает» is about this rule at this size (−0,2 … −0,4 pp a month for the 2,5 % stop), not about local capitulation as an idea.
- **Σ-only and one-line-story attack:** both cost lines are printed per cell (section 3, report.txt for the other 21 cells) next to wins; months and key metrics beside; the one-line story «the rule saves the stops and pays them back in cut wins» is checked in money (section 4), not in counts.
- **Engine ≠ tape:** first-come slot model on the stored rows (engine p = 3 places); the 60-s state is read at 1-s closes, exit latency 4 ms; the re-entry is the engine's entry path at the trigger trade (a taker fill after it), not a fill at the entry line; lot 2 follows lot 1.
- **Counters** of section 6 add up: 155 signals = 132 entered + 23 without a fill + 0 rejected (K5N 134 = 115 + 19 + 0); the 22 / 17 «no fresh approach» are rule exits that produced no signal (critic, claim 5; the first print of `report.py` read the counters from the wrong key and showed zeros — fixed, the printed table is the re-read one).

## 8. Дальше (Next)

Nothing is ordered on this rule. The verdict is split (section 1): the rule adds no money to the same stop and take; against today's base the 10 % stop + rule (no re-entry) has no hard stop in 16 months at the same month % — seen data, forward months decide. Open leads outside TK-999: the book flag (second arm, the engine reads no book), an age sweep on the engine; critic's candidate (his model on the engine's rows, seen data, not a result): the re-entry keeps the 2,5 % stop → +1,10 · +0,30 · +0,63 · −0,02 over the base, with far take +2,37 · +0,77 · +1,20 · +0,68 (16 months +1,27 [+0,25; +2,35] / +0,85 [−0,08; +1,82]) — one engine cell, needs a key «the re-entry's own stop». The 10 % stop + far take (TK-998) remains the line whose tail is the rule's job.

Owner's whole-period equity and trades on the site (:8090, 16 windows, 100 % reinvest, % axis, lev 5, one position at a time; card `kb/task/TK-999.md`, «Pages»):

- base, 2,5 % stop, 615 trades: http://5.231.25.224:8090/#trades/tk999-base
- 2,5 % stop + rule + one re-entry, 711 trades: http://5.231.25.224:8090/#trades/tk999-sk1
- 10 % stop + rule, no re-entry, 618 trades: http://5.231.25.224:8090/#trades/tk999-s10-sk
- 10 % stop + far take + rule, no re-entry, 618 trades: http://5.231.25.224:8090/#trades/tk999-s10f-sk
- equity of all four: http://5.231.25.224:8090/#equity/tk999-base.tk999-s10-sk.tk999-s10f-sk.tk999-sk1

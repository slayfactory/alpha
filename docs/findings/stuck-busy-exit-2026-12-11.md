# The stuck-short exit on a busy coin — one engine run, 48 cells (TK-999, 11.12.2026)

Owner 11.12 (verbatim): «нахуй нам большой стоп. или нахуй нам вообще любой маломальсктй стоп если мы можем быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа. с перезаходом например если сетап не кололся» · «такие стопы - по отмене локального сценария нужно расставлять с учетом дребезга» · «в общем мой поинт там был такой - страховка не нужна потому что мы туда не собираемся идти».

Basis: the П-42 breakout engine on the proven tick store, lines K0N + e and K5N + e, 16 windows (Aug 2025 – 13 Nov 2026; 2025 = 5 months, 2026 = 11 months), one position = the whole deposit (first-come, as `part3.md`), engine fills as-is (the TK-989 fill-line correction ≈ −0,7 pp a month sits beside every absolute level; deltas are unaffected). Pre-registered before the run: Chronicle PS-1368 + L-926 (text `kb/task/TK-999/prereg.md`), binary md5 `65dcbf12e91cbe5ec988eabd7a69cd90`, 48 cells (8 reruns of stored cells, 24 verdict cells, 16 description cells); gate G-off PASS in all 16 windows (the 8 rerun cells byte-equal to the stored ones). Full output: `kb/task/TK-999/data/report.txt` / `report.json`, run log `run.log`.

## 1. Answer

**The rule does not work against its own cell without it — «не работает» for this exact rule (60 s, busy coin, market exit, one re-entry) — but it does what it was built for.** None of the 24 cells beats its own no-rule cell in 4 of 4 periods (best: 2,5 % stop + far take + one re-entry, +0,05 pp a month over 16 months, plus in 2 of 4 periods, 90 % interval of every period straddles zero).

- **It removes the big stops.** 81 % of the 2,5 % stops (34 of 42, K0N) and all stops of the 10 % stop are cut; the 9 tail trades of the 10 % stop (−5 … −10 % each) become small exits; tail trades (worse than −2,5 %) 4 / 5 → 0 in K0N 2025 / 2026 with no re-entry.
- **It pays for them with the small minuses and the wins it cuts.** The rule fires on 128 of 619 trades (21 %, K0N 2,5 % base): 34 stops (−55,1 % → −16,5 %, **+38,6 % saved**), 42 small minuses (−4,5 → −10,7, −6,2 %), 51 wins (+21,1 → −14,3, **−35,4 %**); net −3,0 % over 16 months = −0,19 pp a month. The tape model of the critic predicted +38,5 / −6,3 / −35,6 — the engine reproduces it within 0,2 %.
- **A wide stop does not make the rule pay.** 10 % stop + far take + rule against the same cell without the rule: −0,7 … −1,0 pp a month over 16 months (K0N / K5N), because the rule's price (small minuses and cut wins) is bigger than the tail it removes.
- Cells that beat the 2,5 % base in 4 of 4 exist (2,5 % + far take × 3 rule variants, 10 % + far take, no re-entry): **the stop and the take pay, not the rule** (their own cell without the rule beats the base in 4 of 4 too; verdict rule 3).

## 2. Owner table — pp a month, Δ against the same cell without the rule and against the 2,5 % base

| stop + take | rule | Δ vs the same cell without the rule (K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026) | plus in | Δ vs the 2,5 % base | plus in | without the 5 best setups (vs same cell) |
|---|---|---|---|---|---|---|
| 2,5 % stop + base take | rule, no re-entry | +0.09 · -0.34 · +0.06 · -0.62 | 2 of 4 | +0.09 · -0.34 · +0.06 · -0.62 | 2 of 4 | -1.61 · -1.24 · -1.64 · -1.46 |
| 2,5 % stop + base take | rule + one re-entry | -0.07 · +0.04 · -0.18 · -0.13 | 1 of 4 | -0.07 · +0.04 · -0.18 · -0.13 | 1 of 4 | -1.19 · -0.71 · -1.28 · -0.76 |
| 2,5 % stop + base take | rule + re-entry + rule once more | +0.09 · -0.07 · -0.02 · -0.28 | 1 of 4 | +0.09 · -0.07 · -0.02 · -0.28 | 1 of 4 | -1.27 · -0.82 · -1.37 · -0.91 |
| 2,5 % stop + far take | rule, no re-entry | -0.06 · -0.13 · -0.10 · -0.45 | 0 of 4 | +1.32 · +0.16 · +0.55 · +0.05 | 4 of 4 | -1.76 · -1.03 · -1.80 · -1.29 |
| 2,5 % stop + far take | rule + one re-entry | -0.12 · +0.23 · -0.24 · +0.07 | 2 of 4 | +1.26 · +0.51 · +0.41 · +0.57 | 4 of 4 | -1.21 · -0.48 · -1.31 · -0.56 |
| 2,5 % stop + far take | rule + re-entry + rule once more | -0.09 · +0.14 · -0.21 · -0.05 | 1 of 4 | +1.29 · +0.43 · +0.44 · +0.44 | 4 of 4 | -1.45 · -0.57 · -1.56 · -0.69 |
| 10 % stop + base take | rule, no re-entry | +0.29 · -1.17 · +0.09 · -1.48 | 2 of 4 | +1.25 · -0.08 · +0.86 · -0.51 | 2 of 4 | -4.76 · -3.05 · -4.05 · -2.60 |
| 10 % stop + base take | rule + one re-entry | -1.64 · -0.24 · -1.89 · -0.52 | 0 of 4 | -0.67 · +0.86 · -1.11 · +0.45 | 2 of 4 | -3.61 · -2.12 · -2.92 · -1.63 |
| 10 % stop + base take | rule + re-entry + rule once more | -1.97 · -0.57 · -2.21 · -0.80 | 0 of 4 | -1.00 · +0.53 · -1.44 · +0.17 | 2 of 4 | -3.94 · -2.45 · -3.25 · -1.92 |
| 10 % stop + far take | rule, no re-entry | +0.13 · -1.04 · -0.03 · -1.34 | 1 of 4 | +2.43 · +0.42 · +1.33 · +0.16 | 4 of 4 | -4.92 · -2.92 · -4.16 · -2.47 |
| 10 % stop + far take | rule + one re-entry | -1.67 · -0.09 · -1.88 · -0.30 | 0 of 4 | +0.63 · +1.37 · -0.52 · +1.19 | 3 of 4 | -3.63 · -1.97 · -2.89 · -1.43 |
| 10 % stop + far take | rule + re-entry + rule once more | -2.13 · -0.43 · -2.34 · -0.61 | 0 of 4 | +0.17 · +1.02 · -0.98 · +0.89 | 3 of 4 | -4.09 · -2.31 · -3.36 · -1.73 |

Reading the table: «plus in» counts periods with Δ > 0; the verdict needs 4 of 4 against the same cell (rule 1) and separately against the base (rule 2). **Best of 24 cells (flag: 24 looked at):** 2,5 % stop + far take + one re-entry, by the sum of the 4 periods −0,05 (not a plus). The last column removes the 5 setups (window, coin, level; re-entries included) with the largest gain of the rule: what is left is −0,5 … −4,9 pp in every row: **the rule's gain is concentrated in 5 setups per period** (their gain: +0,6 … +5,1 pp a month), the other trades lose.

## 3. The best cell first, and the cells the owner asked for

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
- All 48 cell-years (3 rules × 4 stop/take × 2 lines × 2 years) against their no-rule cell: months ≥ 3 % fewer in 20, equal in 21, more in 7; worst month better in 31; days to a new high shorter in 19, longer in 25, equal in 4. The rule smooths the worst month and does not shorten the wait for a new high. Example: 10 % + far take loses a month ≥ 3 % in K0N 2025 (3 of 5 → 2 of 5, October) and in K5N 2026 (8 of 11 → 6 of 11).

## 4. What the rule hits (stop enrichment in money, not in counts)

Matched to the same setup in the no-rule cell (window, coin, level, signal). K0N / K5N, 2,5 % stop, no re-entry:

| | fires on | of them stops · small minuses · wins in the no-rule cell | stops cut % of all stops | trades cut % of all trades | no-rule result of those trades, Σ % (stops · small · wins) | at the rule exit, Σ % (stops · small · wins · all) |
|---|---|---|---|---|---|---|
| K0N 2,5 % + base take | 128 | 34 · 42 · 51 | 81 | 21 | −55,1 · −4,5 · +21,1 | −16,5 · −10,7 · −14,3 · −41,4 |
| K5N 2,5 % + base take | 109 | 27 · 36 · 45 | 84 | 20 | −42,2 · −3,9 · +20,4 | −10,6 · −9,3 · −12,0 · −31,9 |

Enrichment is real (×3,9: 81 % of the stops for 21 % of the trades) — and still not enough: the 93 non-stop trades the rule cuts were worth +16,6 % and the exit turns them into −25,0 %, the 34 stops were worth −55,1 % and the exit saves 38,6 %. **Net −3,0 % (K0N) and −6,2 % (K5N) over 16 months** = −0,19 / −0,39 pp a month. The four-cell count (K0N 2,5 %, 615 trades): the rule fires on a stop 34 times (true +), on a non-stop 93 times (false +), misses 8 stops (false −, 19 %), stays quiet on 480 non-stops (true −); precision 27 % against the stop base rate 6,8 %. The 34 caught stops are the +38,6 %; a wrongly cut trade costs 0,45 % on average (41,6 % over 93 trades).

## 5. Engine against the critic's tape model

2,5 % stop + base take, Δ pp a month against the same cell without the rule, 16 months (5 × 2025 + 11 × 2026): K0N no re-entry engine −0,20 against tape −0,22; one re-entry +0,00 against −0,07; re-entry + rule once more −0,02 against +0,02. K5N: −0,41 against −0,43; −0,14 against −0,23; −0,20 against −0,16. **Within 0,09 pp a month in all six numbers, the sign of the no-re-entry cell and of the one-re-entry cell the same.** The three money lines of the first rule row agree to 0,2 % (section 1). Per period the agreement is looser for the re-entry cells: K0N one re-entry 2025 / 2026 engine −0,07 / +0,04 against tape +0,16 / −0,18; re-entry + rule once more +0,09 / −0,07 against +0,54 / −0,24 (no re-entry: +0,09 / −0,34 against +0,05 / −0,35). In 2025 the engine's re-entry cell has 2 tail trades (−5,2 %) where the no-re-entry cell has none. So the tape model is a good predictor of the engine's 16-month money and of its sign; it over-states the 2025 half of the re-entry cells.

## 6. The re-entry

Engine counters over the 16 windows (K0N cells / K5N cells): 155 / 134 re-entry signals at the entry line, 22 / 17 without a fresh approach, 0 rejected by the portfolio, 23 / 19 without an outcome (no fill), 132 / 115 entered; the first-come view (one position at a time) shows +92 / +80 trades against the no-re-entry cell. Counters of the 2,5 % cells (the 10 % cells: 24 / 18 without a fresh approach). The re-entry brings back the wins the rule cut (2,5 % + base: wins 107 → 127, 177 → 205) and puts part of the tail back (K0N 2,5 % tail 0 → 2 and 0 → 1 trades). The cooldown version (the engine's own later signals after 5 minutes, description cells, not in the verdict): K0N 2,5 % + base take +3,18 / +3,23 against +2,98 / +3,24 at the entry line; K0N 10 % + base take +2,83 / +3,49 against +2,38 / +4,06; no consistent order (no cooldown is not better).

## 7. Weak points (Слабые места) — the attack in both directions

- **false + attack (the best cell = a plus?)** No plus: the best cell is −0,05 summed, a plus in 2 of 4 periods, interval of each period straddles zero (K0N 2026 [−0,52; +1,08], K5N 2026 [−0,57; +0,83]). Seen data: the rule and the busy flag were picked by the critic among 6 flags and 15 cells on these trades (TK-998), best of 24 new cells flagged; 2025 is 5 months; the engine run is the first real-engine look, not a forward test. The «beats the base in 4 of 4» cells are the far take / 10 % stop effect of TK-998, not the rule.
- **false − attack (a «no» as hard as a «yes»)** — what was **not** checked: the age (60 s only; the critic's 63 tape cells with 120 … 1200 s: 0 of 63 above their own cell in 4 of 4, `docs/research/reviews/tk998-critic-2026-12-11.md:56`); the 10 bps and the median busy threshold (one flag); the state alone `skf = 0` (not in the 48 cells; critic's tape count −1,70 pp); the quiet side (critic's tape −1,48); a limit exit instead of the market exit (engine fills as-is, 4 ms; no maker exit modelled); the book flag (second arm, skipped: the engine reads no order book; critic's tape lead +0,33 pp, 2025 +0,79 / 2026 +0,11, one year, p 0,20 inside line 5 — stays a lead); a rule per coin class or per time of day; a size cut instead of an exit; the re-entry with its own stop. The check is **blind per period** to an effect of ±0,2 pp (the day-block 90 % interval of one period's Δ is ±1 … ±4 pp a month); what it does see is the money accounting of section 4 and the same sign in 16 months for both lines, so «не работает» is about this rule at this size (−0,2 … −0,4 pp a month for the 2,5 % stop), not about local capitulation as an idea.
- **Σ-only and one-line-story attack:** both cost lines are printed per cell (section 3, report.txt for the other 21 cells) next to wins; months and key metrics beside; the one-line story «the rule saves the stops and pays them back in cut wins» is checked in money (section 4), not in counts.
- **Engine ≠ tape:** first-come slot model on the stored rows (engine p = 3 places); the 60-s state is read at 1-s closes, exit latency 4 ms; the re-entry is the engine's entry path at the trigger trade (a taker fill after it), not a fill at the entry line; lot 2 follows lot 1.
- **Counters** of section 6 do not add up (155 − 22 − 0 − 23 ≠ 132): `no outcome` is counted in the pipeline's rejection path and `entered` per settled trade of the re-entry; they are printed as the engine reports them. (The first print of `report.py` read them from the wrong key and showed zeros; fixed in this commit, the printed table is the re-read one.)

## 8. Дальше (Next)

Nothing is ordered on this rule: the verdict is «не работает» for the exact rule; it stays a lead only through the book flag (second arm) and an age sweep on the engine, both outside TK-999. The wide stop + far take (TK-998) remains the line whose tail is the unresolved price; the owner's whole-period equity and trades of the rule cell and the base are published on the site: trades http://5.231.25.224:8090/#trades/tk999-base (base, 615) and http://5.231.25.224:8090/#trades/tk999-sk1 (rule cell, 711); equity of both with the % axis and 100 % reinvest http://5.231.25.224:8090/#equity/tk999-base.tk999-sk1 (card `kb/task/TK-999.md`, «Pages»).

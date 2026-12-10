### 1a. Primitives and identities (one position = deposit, first-come, L1; % of deposit)

| line · year | N / month | wins share · avg % | small share · avg % | stops share · avg % | per-trade μ % · σ % | month % simple = N·μ · compounded (obs) | R:R | WR · break-even WR · edge pp | expectancy R | Sharpe model / measured | identity max err |
|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N + e 2025 | 42,2 | 49,5 · +0,48 | 43,4 · −0,14 | 7,1 · −1,55 | +0,070 · 0,73 | +2,96 · +2,97 | 1,44 | 49,5 · 40,9 · +8,6 | +0,045 | 2,17 / 2,28 | 4e-16 |
| K0N + e 2026 | 34,5 | 55,7 · +0,42 | 38,5 · −0,12 | 5,8 · −1,62 | +0,094 · 0,66 | +3,25 · +3,25 | 1,33 | 55,7 · 43,0 · +12,7 | +0,058 | 2,93 / 2,94 | 1e-16 |
| K5N + e 2025 | 34,8 | 50,0 · +0,46 | 42,8 · −0,14 | 7,2 · −1,56 | +0,061 · 0,71 | +2,12 · +2,12 | 1,36 | 50,0 · 42,4 · +7,6 | +0,039 | 1,76 / 1,87 | 1e-17 |
| K5N + e 2026 | 28,9 | 59,1 · +0,43 | 36,2 · −0,12 | 4,7 · −1,61 | +0,135 · 0,64 | +3,90 · +3,95 | 1,47 | 59,1 · 40,5 · +18,7 | +0,084 | 3,95 / 3,82 | 1e-16 |

### 1a′. Closed-form predictions vs observed

| line · year | months < 0 model / obs | months ≥ 3 % model / obs | sd month % model / obs | max stops in a row model / obs | max minuses in a row model / obs |
|---|---|---|---|---|---|
| K0N + e 2025 | 3,2 / 4 | 6,0 / 6 | 4,74 / 4,25 | 2,3 / 2 | 8,1 / 9 |
| K0N + e 2026 | 2,2 / 1 | 5,8 / 6 | 3,89 / 2,66 | 2,1 / 2 | 6,6 / 5 |
| K5N + e 2025 | 3,7 / 5 | 5,0 / 4 | 4,19 / 3,77 | 2,3 / 1 | 7,7 / 8 |
| K5N + e 2026 | 1,5 / 1 | 6,6 / 9 | 3,50 / 2,74 | 1,9 / 2 | 5,9 / 5 |

### 1b. Observed vs the independent-trades model M1 (2000 permutations of returns over the observed trade times; [5 %; 95 %])

| line · year | months < 0 | months ≥ 3 % | max stops in a row | max minuses in a row | max days to a new high | max DD % | sd of month % |
|---|---|---|---|---|---|---|---|
| K0N + e 2025 | 4 [2; 5] | 6 [4; 7] | 2 [1; 3] | 9 [6; 12] | 103 [50; 187] | 11,2 [6,2; 14,0] | 4,2 [3,2; 6,8] |
| K0N + e 2026 | 1 [1; 4] | 6 [4; 7] | 2 [1; 3] | 5 [5; 10] | 52 [37; 120] | 4,7 [4,5; 10,2] | 2,7 [2,5; 5,5] |
| K5N + e 2025 | 5 [2; 5] | 4 [3; 6] | 1 [1; 3] | 8 [6; 11] | 100 [57; 215] | 7,4 [6,1; 13,4] | 3,8 [2,7; 5,9] |
| K5N + e 2026 | 1 [0; 3] | 9 [5; 8] **↑** | 2 [1; 2] | 5 [4; 9] | 39 [28; 89] | 4,2 [3,4; 7,7] | 2,7 [2,3; 4,9] |

Rule (PS-1333 item 1): dependence = outside the band on the same side in both years of a line.

- K0N + e: none — consistent with independent trades
- K5N + e: none — consistent with independent trades

Diagnostics: stops per day var ÷ mean (1 = no clustering), lag-1 autocorrelation of trade returns, between-month variance ÷ independent (1 = no regime).

| line · year | stops / day var ÷ mean | lag-1 autocorr | month regime F |
|---|---|---|---|
| K0N + e 2025 | 0,96 | −0,038 | 0,68 |
| K0N + e 2026 | 1,03 | +0,025 | 0,40 |
| K5N + e 2025 | 0,92 | −0,088 | 0,60 |
| K5N + e 2026 | 1,09 | +0,102 | 0,60 |

### 1c′. Lot-2 fill (size on good trades now)

| line · year | full-size share % | WR full / half % | stops share full / half % | mean x full / half % of deposit | mean per deposit unit full / half % |
|---|---|---|---|---|---|
| K0N + e 2025 | 63,3 | 48,6 / 51,1 | 1,6 / 16,7 | +0,188 / −0,133 | +0,188 / −0,267 |
| K0N + e 2026 | 57,8 | 48,9 / 65,0 | 1,8 / 11,2 | +0,173 / −0,014 | +0,173 / −0,028 |
| K5N + e 2025 | 62,7 | 48,5 / 52,6 | 1,5 / 16,7 | +0,175 / −0,130 | +0,175 / −0,261 |
| K5N + e 2026 | 56,9 | 51,4 / 69,3 | 1,1 / 9,5 | +0,221 / +0,021 | +0,221 / +0,043 |

### 1c. Exchange rates — the price the arithmetic asks, not a lever (one vessel alone; model = M1 on the altered pool, 1 000 draws a point)


**K0N + e 2025** — model base: P(month < 0) 26,9 %, mean max days to a new high 99, compounded mean month +2,99 %, worst month −4,51 %, max DD 9,3 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 20,92 | 2,07 wins a month more (+3,87 %) | 67 % of that class (14,0 a month) | 42 % of that class (8,8 a month) | |
| stops n | 3,00 | 0,65 stops a month fewer (+4,09 %) | 75 % of that class (2,3 a month) | 57 % of that class (1,7 a month) | |
| small n | 18,33 | 7,37 small losses a month fewer (+4,12 %) | not reachable in grid | not reachable in grid | |
| avg win | 0,48 | 9,92 % bigger average win (+4,04 %) | not reachable in grid | +55 % | |
| avg stop | 1,55 | 21,57 % smaller average stop (+4,04 %) | +72 % | +50 % | |
| avg small | 0,14 | 40,18 % smaller average small loss (+4,04 %) | not reachable in grid | not reachable in grid | |
| N same mix | 42,25 | 33,79 % more trades (+4,82 %) | not reachable in grid | not reachable in grid | |
| size | 81,66 | 33,79 % bigger position (leverage 1,34×) (+4,03 %) | not reachable in grid | not reachable in grid | |
| win rate | 49,51 | 2,90 pp win rate (losses → wins) (+4,47 %) | 31 % of losses → wins | 23 % of losses → wins | |
| lot-2 fill share | 63,31 | — | not reachable in grid | not reachable in grid | |

**K0N + e 2026** — model base: P(month < 0) 19,5 %, mean max days to a new high 72, compounded mean month +3,30 %, worst month −3,01 %, max DD 6,9 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 19,18 | 2,36 wins a month more (+4,40 %) | 58 % of that class (11,1 a month) | 47 % of that class (9,0 a month) | |
| stops n | 2,00 | 0,62 stops a month fewer (+4,26 %) | 71 % of that class (1,4 a month) | 59 % of that class (1,2 a month) | |
| small n | 13,27 | 8,20 small losses a month fewer (+4,24 %) | not reachable in grid | not reachable in grid | |
| avg win | 0,42 | 12,32 % bigger average win (+4,33 %) | +71 % | +61 % | |
| avg stop | 1,62 | 30,81 % smaller average stop (+4,34 %) | +55 % | +50 % | |
| avg small | 0,12 | 61,75 % smaller average small loss (+4,33 %) | not reachable in grid | not reachable in grid | |
| N same mix | 34,45 | 30,78 % more trades (+4,62 %) | not reachable in grid | not reachable in grid | |
| size | 78,89 | 30,78 % bigger position (leverage 1,31×) (+4,33 %) | not reachable in grid | not reachable in grid | |
| win rate | 55,67 | 3,91 pp win rate (losses → wins) (+4,15 %) | 30 % of losses → wins | 28 % of losses → wins | |
| lot-2 fill share | 57,78 | — | not reachable in grid | not reachable in grid | |

**K5N + e 2025** — model base: P(month < 0) 31,0 %, mean max days to a new high 118, compounded mean month +2,14 %, worst month −4,62 %, max DD 9,2 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 17,42 | 2,16 wins a month more (+2,94 %) | 95 % of that class (16,6 a month) | 41 % of that class (7,2 a month) | |
| stops n | 2,50 | 0,64 stops a month fewer (+3,40 %) | 93 % of that class (2,3 a month) | 60 % of that class (1,5 a month) | |
| small n | 14,92 | 7,31 small losses a month fewer (+3,21 %) | not reachable in grid | not reachable in grid | |
| avg win | 0,46 | 12,42 % bigger average win (+3,17 %) | not reachable in grid | +50 % | |
| avg stop | 1,56 | 25,69 % smaller average stop (+3,17 %) | +86 % | +47 % | |
| avg small | 0,14 | 49,00 % smaller average small loss (+3,17 %) | not reachable in grid | not reachable in grid | |
| N same mix | 34,83 | 47,15 % more trades (+2,63 %) | not reachable in grid | not reachable in grid | |
| size | 81,34 | 47,15 % bigger position (leverage 1,47×) (+3,16 %) | not reachable in grid | not reachable in grid | |
| win rate | 50,00 | 3,57 pp win rate (losses → wins) (+3,29 %) | 42 % of losses → wins | 19 % of losses → wins | |
| lot-2 fill share | 62,68 | — | not reachable in grid | not reachable in grid | |

**K5N + e 2026** — model base: P(month < 0) 12,4 %, mean max days to a new high 53, compounded mean month +3,97 %, worst month −1,72 %, max DD 5,3 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 17,09 | 2,32 wins a month more (+5,01 %) | 36 % of that class (6,2 a month) | 55 % of that class (9,4 a month) | |
| stops n | 1,36 | 0,62 stops a month fewer (+5,29 %) | 43 % of that class (0,6 a month) | 60 % of that class (0,8 a month) | |
| small n | 10,45 | 8,26 small losses a month fewer (+5,01 %) | not reachable in grid | not reachable in grid | |
| avg win | 0,43 | 13,59 % bigger average win (+5,02 %) | +47 % | +88 % | |
| avg stop | 1,61 | 45,61 % smaller average stop (+5,02 %) | +44 % | +65 % | |
| avg small | 0,12 | 78,97 % smaller average small loss (+5,02 %) | not reachable in grid | not reachable in grid | |
| N same mix | 28,91 | 25,63 % more trades (+5,41 %) | +171 % | +256 % | |
| size | 78,46 | 25,63 % bigger position (leverage 1,26×) (+5,02 %) | not reachable in grid | not reachable in grid | |
| win rate | 59,12 | 4,78 pp win rate (losses → wins) (+4,81 %) | 25 % of losses → wins | 28 % of losses → wins | |
| lot-2 fill share | 56,92 | 46,94 half-size trades a month → full size | not reachable in grid | not reachable in grid | |

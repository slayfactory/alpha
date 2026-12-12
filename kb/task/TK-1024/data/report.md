# TK-1024 — report (stage 2; PS-1373 + amendment 1 PS-1374)

## 0. Data sheet (RULEBOOK §2)

- Source: engine `alpha-tk999.65dcbf12` (md5 65dcbf12e91cbe5ec988eabd7a69cd90) on the proven tick store; 16 windows y08 … fwd, entries 01.08.2025–13.11.2026; symbols per window as `/data/tk957/code/windows.sh`; 2025 = 5 months, 2026 = 11 months (10,4 divided by 11). Run log: 16 of 16 windows with G-off PASS (18 stored cells byte-equal; `fwd` as a byte prefix); run lines 2026-12-12T01:06:33 → 2026-12-12T01:11:03.
- First-come trades of the K0N base per window: y08 30, y09 41, y10 76, y11 60, y12 40, m01 33, m02 38, m03 30, m04 38, m05 46, m06 44, wa 55, wb 38, wc 46, n1 0, fwd 0; total 615 (K5N 528).
- Raw series looked at: first three trades of three far-take cells (take prices at ×M NATR below the entry, exit kinds) — `kb/task/TK-1024/data/raw-look.txt`.

The frozen graph carries `mng.breakeven {be 1, bm 1}` = breakeven OFF in the base: the sentence «breakeven after a take» of PS-1373 §3 / the card was wrong; the E1 cells `bm 1` are the base itself.

## 1. The lead in the one reader (4 periods: K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026; pp a month; base level +3,05 · +3,20 · +3,85 · +3,85)

| cell | Δ vs base | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | 90 % interval of Δ per period (7-day block) | Δ 16 months K0N [90 %] | K5N [90 %] | Δ without top 5 setups (mirror: without 5 worst) |
|---|---|---|---|---|---|---|
| far take alone (2,5 %; ×2) | +1,38 · +0,28 · +0,65 · +0,50 | 4 | [+0,27; +2,91] [-0,49; +1,14] [-0,15; +1,67] [-0,25; +1,33] | +0,63 [+0,01; +1,39] | +0,54 [-0,02; +1,22] | -0,09 · -0,54 · -0,54 · -0,33 (mirror +1,72 · +0,54 · +0,99 · +0,75) |
| stop 10 % alone (×1) | +0,97 · +1,09 · +0,77 · +0,97 | 4 | [-3,43; +4,44] [-0,24; +2,73] [-3,47; +3,92] [+0,06; +2,27] | +1,06 [-0,60; +2,66] | +0,91 [-0,52; +2,26] | -1,39 · -0,22 · -1,27 · -0,21 (mirror +4,93 · +2,77 · +4,16 · +1,98) |
| both (10 %; ×2) | +2,30 · +1,46 · +1,36 · +1,49 | 4 | [-2,08; +6,09] [+0,01; +3,26] [-2,91; +4,85] [+0,42; +3,04] | +1,72 [+0,01; +3,53] | +1,45 [-0,03; +3,06] | -0,06 · +0,10 · -0,68 · +0,30 (mirror +6,26 · +3,14 · +4,75 · +2,60) |
| both (4 %; ×2) | +2,06 · +1,17 · +0,97 · +0,81 | 4 | [-0,33; +4,65] [-0,11; +2,49] [-0,95; +2,93] [-0,31; +1,95] | +1,45 [+0,26; +2,61] | +0,86 [-0,16; +1,87] | -0,22 · -0,03 · -0,93 · -0,23 (mirror +2,99 · +1,61 · +1,90 · +1,24) |
| stop 4 % alone | +0,68 · +0,81 · +0,37 · +0,28 | 4 | [-1,47; +2,76] [-0,20; +1,82] [-1,38; +1,91] [-0,48; +1,06] | +0,77 [-0,28; +1,69] | +0,31 [-0,51; +1,00] | -1,52 · -0,26 · -1,52 · -0,53 (mirror +1,61 · +1,24 · +1,31 · +0,71) |
| both (6 %; ×2) | +3,42 · +1,48 · +2,08 · +1,14 | 4 | [+0,65; +6,15] [+0,18; +2,96] [-0,45; +4,30] [+0,01; +2,46] | +2,08 [+0,78; +3,39] | +1,44 [+0,28; +2,56] | +1,06 · +0,21 · +0,03 · +0,03 (mirror +5,53 · +2,32 · +4,17 · +1,98) |
| both (8 %; ×2) | +3,50 · +1,15 · +2,36 · +1,02 | 4 | [+0,01; +6,71] [-0,38; +2,88] [-1,04; +5,31] [-0,23; +2,53] | +1,88 [+0,35; +3,46] | +1,44 [+0,07; +2,83] | +1,14 · -0,11 · +0,31 · -0,09 (mirror +6,44 · +2,43 · +4,82 · +2,10) |
| stop 6 % alone | +2,11 · +1,11 · +1,51 · +0,61 | 4 | [-0,71; +4,42] [-0,02; +2,41] [-1,04; +3,44] [-0,28; +1,67] | +1,42 [+0,23; +2,53] | +0,89 [-0,14; +1,83] | -0,25 · -0,11 · -0,53 · -0,40 (mirror +4,22 · +1,95 · +3,59 · +1,45) |

## 2. Axis lines (Δ pp a month vs base; «by construction» for the S axis: cells differing in S differ only on trades whose adverse move lies between two S values, count of differing setups K0N 2025 / 2026 printed)

### far take alone, S 2,5: M

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 2.5 × M 0.5 | -2,59 · -1,50 · -2,71 · -1,67 | 0 | -1,84 [-2,55; -1,12] | — | 0 / 0 |
| S 2.5 × M 0.75 | -1,27 · -0,35 · -1,33 · -0,42 | 0 | -0,63 [-1,16; -0,21] | 186 / 278 | 0 / 0 |
| S 2.5 × M 1 | +0,00 · +0,00 · +0,00 · +0,00 | 0 | +0,00 [+0,00; +0,00] | 151 / 224 | 0 / 0 |
| S 2.5 × M 1.5 | +0,98 · -0,15 · +0,53 · -0,02 | 2 | +0,20 [-0,16; +0,72] | 129 / 195 | 0 / 0 |
| S 2.5 × M 2 | +1,38 · +0,28 · +0,65 · +0,50 | 4 | +0,63 [+0,01; +1,39] | 101 / 142 | 0 / 0 |
| S 2.5 × M 2.5 | +1,55 · +0,27 · +0,57 · +0,48 | 4 | +0,67 [-0,02; +1,54] | 89 / 113 | 0 / 0 |
| S 2.5 × M 3 | +1,48 · +0,22 · +0,47 · +0,44 | 4 | +0,61 [-0,10; +1,51] | 72 / 103 | 0 / 0 |
| S 2.5 × M 4 | +1,47 · +0,15 · +0,46 · +0,40 | 4 | +0,56 [-0,16; +1,49] | 53 / 84 | 0 / 0 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: plateau (last 3 steps within 0,3); K0N 2026: plateau (last 3 steps within 0,3); K5N 2025: plateau (last 3 steps within 0,3); K5N 2026: plateau (last 3 steps within 0,3)

### stop alone, M 1: S

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 1 × M 1 | -2,04 · -0,95 · -1,65 · -1,11 | 0 | -1,29 [-2,25; -0,49] | — | 0 / 0 |
| S 1.5 × M 1 | -0,76 · -0,39 · -0,23 · -0,42 | 0 | -0,51 [-1,27; +0,27] | 53 / 65 | 0 / 0 |
| S 2 × M 1 | -1,42 · +0,09 · -1,30 · +0,15 | 2 | -0,38 [-1,07; +0,30] | 35 / 41 | 0 / 0 |
| S 2.5 × M 1 | +0,00 · +0,00 · +0,00 · +0,00 | 0 | +0,00 [+0,00; +0,00] | 33 / 28 | 0 / 0 |
| S 4 × M 1 | +0,68 · +0,81 · +0,37 · +0,28 | 4 | +0,77 [-0,28; +1,69] | 23 / 21 | 0 / 0 |
| S 5 × M 1 | +1,23 · +0,52 · +1,12 · -0,07 | 3 | +0,74 [-0,49; +1,80] | 15 / 12 | 1 / 0 |
| S 6 × M 1 | +2,11 · +1,11 · +1,51 · +0,61 | 4 | +1,42 [+0,23; +2,53] | 10 / 11 | 1 / 0 |
| S 8 × M 1 | +2,17 · +0,77 · +1,77 · +0,48 | 4 | +1,21 [-0,24; +2,59] | 9 / 8 | 1 / 0 |
| S 10 × M 1 | +0,97 · +1,09 · +0,77 · +0,97 | 4 | +1,06 [-0,60; +2,66] | 5 / 8 | 4 / 2 |
| S 15 × M 1 | -0,23 · +0,60 · -1,22 · +0,92 | 2 | +0,34 [-2,23; +2,28] | 9 / 5 | 3 / 4 |
| S 25 × M 1 | -1,72 · +1,84 · -2,71 · +1,13 | 2 | +0,73 [-2,74; +3,31] | 4 / 12 | 2 / 1 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: peak at step 8 of 11; K0N 2026: non-monotone; K5N 2025: peak at step 8 of 11; K5N 2026: non-monotone

### both, M 2: S

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 1 × M 2 | -0,80 · -0,53 · -0,85 · -0,51 | 0 | -0,62 [-1,70; +0,43] | — | 0 / 0 |
| S 1.5 × M 2 | +0,33 · -0,05 · +0,42 · +0,13 | 3 | +0,07 [-0,81; +1,09] | 53 / 65 | 0 / 0 |
| S 2 × M 2 | -0,06 · +0,40 · -0,67 · +0,67 | 2 | +0,25 [-0,65; +1,28] | 35 / 41 | 0 / 0 |
| S 2.5 × M 2 | +1,38 · +0,28 · +0,65 · +0,50 | 4 | +0,63 [+0,01; +1,39] | 33 / 28 | 0 / 0 |
| S 3 × M 2 | +0,91 · +0,16 · +0,38 · +0,56 | 4 | +0,39 [-0,40; +1,26] | 20 / 21 | 0 / 0 |
| S 4 × M 2 | +2,06 · +1,17 · +0,97 · +0,81 | 4 | +1,45 [+0,26; +2,61] | 21 / 19 | 0 / 0 |
| S 5 × M 2 | +2,58 · +0,88 · +1,69 · +0,46 | 4 | +1,41 [+0,06; +2,70] | 15 / 12 | 1 / 0 |
| S 6 × M 2 | +3,42 · +1,48 · +2,08 · +1,14 | 4 | +2,08 [+0,78; +3,39] | 10 / 11 | 1 / 0 |
| S 8 × M 2 | +3,50 · +1,15 · +2,36 · +1,02 | 4 | +1,88 [+0,35; +3,46] | 9 / 8 | 1 / 0 |
| S 10 × M 2 | +2,30 · +1,46 · +1,36 · +1,49 | 4 | +1,72 [+0,01; +3,53] | 5 / 8 | 4 / 2 |
| S 15 × M 2 | +1,14 · +0,96 · -0,63 · +1,44 | 3 | +1,01 [-1,65; +3,15] | 9 / 5 | 3 / 4 |
| S 25 × M 2 | -0,35 · +2,24 · -2,12 · +1,67 | 2 | +1,43 [-2,00; +4,11] | 4 / 12 | 2 / 1 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: peak at step 9 of 12; K0N 2026: non-monotone; K5N 2025: peak at step 9 of 12; K5N 2026: non-monotone

### both, S 10: M

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 10 × M 0.5 | -1,35 · -0,36 · -1,63 · -0,67 | 0 | -0,67 [-2,55; +1,19] | — | 4 / 2 |
| S 10 × M 0.75 | -0,28 · +0,75 · -0,55 · +0,55 | 2 | +0,43 [-1,35; +2,18] | 192 / 292 | 4 / 2 |
| S 10 × M 1 | +0,97 · +1,09 · +0,77 · +0,97 | 4 | +1,06 [-0,60; +2,66] | 157 / 232 | 4 / 2 |
| S 10 × M 1.5 | +1,89 · +0,96 · +1,23 · +0,98 | 4 | +1,25 [-0,41; +2,98] | 134 / 202 | 4 / 2 |
| S 10 × M 2 | +2,30 · +1,46 · +1,36 · +1,49 | 4 | +1,72 [+0,01; +3,53] | 105 / 147 | 4 / 2 |
| S 10 × M 3 | +2,35 · +1,39 · +1,18 · +1,44 | 4 | +1,69 [-0,07; +3,54] | 93 / 118 | 4 / 2 |
| S 10 × M 4 | +2,33 · +1,30 · +1,16 · +1,38 | 4 | +1,62 [-0,14; +3,49] | 53 / 89 | 4 / 2 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: plateau (last 3 steps within 0,3); K0N 2026: plateau (last 3 steps within 0,3); K5N 2025: plateau (last 3 steps within 0,3); K5N 2026: plateau (last 3 steps within 0,3)

### both, S 6: M

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 6 × M 1 | +2,11 · +1,11 · +1,51 · +0,61 | 4 | +1,42 [+0,23; +2,53] | — | 1 / 0 |
| S 6 × M 1.5 | +3,02 · +0,99 · +1,96 · +0,63 | 4 | +1,62 [+0,43; +2,84] | 136 / 200 | 1 / 0 |
| S 6 × M 2 | +3,42 · +1,48 · +2,08 · +1,14 | 4 | +2,08 [+0,78; +3,39] | 107 / 146 | 1 / 0 |
| S 6 × M 3 | +3,46 · +1,41 · +1,88 · +1,09 | 4 | +2,05 [+0,71; +3,47] | 95 / 117 | 1 / 0 |
| S 6 × M 4 | +3,45 · +1,33 · +1,87 · +1,04 | 4 | +1,99 [+0,64; +3,43] | 54 / 88 | 1 / 0 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: plateau (last 3 steps within 0,3); K0N 2026: non-monotone; K5N 2025: plateau (last 3 steps within 0,3); K5N 2026: plateau (last 3 steps within 0,3)

### both, S 4: M

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 4 × M 1 | +0,68 · +0,81 · +0,37 · +0,28 | 4 | +0,77 [-0,28; +1,69] | — | 0 / 0 |
| S 4 × M 1.5 | +1,65 · +0,68 · +0,86 · +0,30 | 4 | +0,99 [-0,08; +2,04] | 133 / 200 | 0 / 0 |
| S 4 × M 2 | +2,06 · +1,17 · +0,97 · +0,81 | 4 | +1,45 [+0,26; +2,61] | 105 / 146 | 0 / 0 |
| S 4 × M 3 | +2,12 · +1,10 · +0,78 · +0,76 | 4 | +1,42 [+0,20; +2,68] | 93 / 117 | 0 / 0 |
| S 4 × M 4 | +2,10 · +1,03 · +0,77 · +0,71 | 4 | +1,36 [+0,13; +2,63] | 55 / 87 | 0 / 0 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: plateau (last 3 steps within 0,3); K0N 2026: non-monotone; K5N 2025: plateau (last 3 steps within 0,3); K5N 2026: plateau (last 3 steps within 0,3)

### both, S 15: M

| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |
|---|---|---|---|---|---|
| S 15 × M 1 | -0,23 · +0,60 · -1,22 · +0,92 | 2 | +0,34 [-2,23; +2,28] | — | 3 / 4 |
| S 15 × M 1.5 | +0,72 · +0,46 · -0,76 · +0,93 | 3 | +0,54 [-2,09; +2,61] | 131 / 202 | 3 / 4 |
| S 15 × M 2 | +1,14 · +0,96 · -0,63 · +1,44 | 3 | +1,01 [-1,65; +3,15] | 103 / 147 | 3 / 4 |
| S 15 × M 3 | +1,19 · +0,89 · -0,81 · +1,39 | 3 | +0,98 [-1,72; +3,20] | 91 / 118 | 3 / 4 |
| S 15 × M 4 | +1,17 · +0,81 · -0,83 · +1,33 | 3 | +0,92 [-1,79; +3,15] | 52 / 89 | 3 / 4 |

Shape (descriptive, tolerance 0,3 pp — OURS): K0N 2025: plateau (last 3 steps within 0,3); K0N 2026: non-monotone; K5N 2025: plateau (last 3 steps within 0,3); K5N 2026: plateau (last 3 steps within 0,3)

## 3. Block B — which part of the take carries it (F1 / F2 of amendment 1)

| cell (S 2,5) | Δ vs base K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ without top 5 setups | Δ ≥ 0,8 × Δ(×2) in periods |
|---|---|---|---|---|
| ×2 ladder (2; 10) | +1,38 · +0,28 · +0,65 · +0,50 | 4 | -0,09 · -0,54 · -0,54 · -0,33 | 4 of 4 |
| near end moved (2; 5) | +1,21 · +0,57 · +0,56 · +0,73 | 4 | -0,10 · -0,15 · -0,49 · +0,01 | 4 of 4 |
| far end only (1; 10) | +0,21 · -0,21 · +0,22 · -0,16 | 2 | -0,27 · -0,31 · -0,26 · -0,26 | 0 of 4 |
| far end only (1; 15) | +0,07 · -0,25 · +0,08 · -0,20 | 2 | -0,48 · -0,37 · -0,48 · -0,32 | 0 of 4 |
| near end (3; 10) | +1,56 · +0,33 · +0,57 · +0,54 | 4 | -0,28 · -0,54 · -0,68 · -0,32 | 4 of 4 |
| ×2, share in takes 25 % | +1,28 · +0,16 · +0,54 · +0,39 | 4 | -0,25 · -0,71 · -0,73 · -0,48 | 2 of 4 |
| ×2, share in takes 75 % | +1,49 · +0,41 · +0,75 · +0,60 | 4 | +0,06 · -0,38 · -0,38 · -0,18 | 4 of 4 |
| ×2, trail 4 / 4 | +0,74 · +0,83 · -0,44 · +0,97 | 3 | -1,88 · -0,71 · -2,73 · -0,56 | 2 of 4 |

F1 reading: far-end-only Δ ≤ 0 in 2 of 4, near-end-only ≥ 0,8 × Δ(×2) in 4 of 4 → neither label fires: mixed.
F2 on the far-take-alone cell: Δ without top 5 ≤ 0 in 4 of 4 → «rests on ≤ 5 setups» (by construction a lead of large gains always shrinks; the mirror without the 5 worst is printed in § 1).

F2 over all 147 cell readings: «rests on ≤ 5 setups» (Δ w/o top 5 ≤ 0 in ≥ 2 of 2 periods of a line, with Δ > 0 somewhere): 79 cells (list in `report.json`).

## 4. D0 — changed trades (K0N; class of the base trade → class of the cell trade; n · Σ Δ % of the deposit; tail = ≤ −5 %; absent = the setup has no trade)

**far take alone · K0N · 2025** — win→win: 87 · +13,9; win→small: 31 · -5,8; small→small: 11 · -1,2  (changed setups 129, Σ Δ +6.9 %)
**far take alone · K0N · 2026** — win→win: 132 · +16,8; win→small: 49 · -12,3; small→small: 14 · -1,4  (changed setups 195, Σ Δ +3.1 %)

Top 12 changed trades by |Δ| (K0N, both periods): QUSDT 2026-05-15 rt +0.1 → trail +2.1; LUNA2USDT 2026-08-12 rt +0.2 → trail +2.2; BULLAUSDT 2026-02-05 trail +1.4 → trail +3.4; AIAUSDT 2026-06-01 rt +0.9 → trail +2.8; APRUSDT 2025-11-08 rt +0.0 → trail +1.9; MYXUSDT 2025-08-09 trail +1.4 → trail +2.9; ALTUSDT 2025-11-03 rt +0.2 → trail +1.6; RVVUSDT 2025-10-27 rt +0.6 → trail +1.9; MYXUSDT 2026-01-04 rt +0.3 → trail +1.6; KGENUSDT 2025-11-27 rt +0.1 → trail +1.3; CUDISUSDT 2025-09-16 trail +0.9 → trail +1.9; PIPPINUSDT 2026-01-28 rt +0.2 → trail +1.2

**stop 10 % alone · K0N · 2025** — stop→tail: 4 · -18,8; stop→win: 10 · +18,1; stop→small: 6 · +7,7; win→absent: 6 · -2,8; small→absent: 4 · +0,6  (changed setups 30, Σ Δ +4.8 %)
**stop 10 % alone · K0N · 2026** — stop→win: 9 · +18,8; stop→small: 8 · +12,0; stop→stop: 3 · -10,8; stop→tail: 2 · -7,6; win→absent: 1 · -0,2; small→absent: 1 · +0,0  (changed setups 24, Σ Δ +12.0 %)

Top 12 changed trades by |Δ| (K0N, both periods): SQDUSDT 2025-11-29 stop -2.6 → stop -10.2; HUSDT 2026-01-15 stop -1.3 → stop -5.1; SPACEUSDT 2026-03-07 stop -1.2 → stop -5.0; TURBOUSDT 2025-10-13 stop -1.3 → stop -5.1; SIRENUSDT 2026-02-27 stop -3.0 → trail +0.7; HOLOUSDT 2025-09-13 stop -1.3 → stop -5.1; VELVETUSDT 2026-06-20 stop -1.2 → stop -4.9; CYSUSDT 2026-01-02 stop -1.4 → stop -5.0; XNYUSDT 2025-08-22 stop -1.4 → stop -5.0; TUTUSDT 2026-08-16 stop -1.3 → stop -4.8; GUAUSDT 2026-06-20 stop -3.1 → rt +0.1; SUNUSDT 2025-09-28 stop -2.5 → trail +0.4

**both (10 %; ×2) · K0N · 2025** — stop→tail: 4 · -18,8; stop→win: 8 · +14,8; win→win: 83 · +14,1; stop→small: 8 · +10,2; win→small: 30 · -5,4; win→absent: 6 · -2,8; small→small: 11 · -1,2; small→absent: 4 · +0,6  (changed setups 154, Σ Δ +11.5 %)
**both (10 %; ×2) · K0N · 2026** — stop→win: 8 · +18,1; win→win: 131 · +16,9; stop→small: 9 · +13,5; win→small: 49 · -12,3; stop→stop: 3 · -10,8; stop→tail: 2 · -7,6; small→small: 14 · -1,4; win→absent: 1 · -0,2; small→absent: 1 · +0,0  (changed setups 218, Σ Δ +16.0 %)

Top 12 changed trades by |Δ| (K0N, both periods): SQDUSDT 2025-11-29 stop -2.6 → stop -10.2; HUSDT 2026-01-15 stop -1.3 → stop -5.1; SPACEUSDT 2026-03-07 stop -1.2 → stop -5.0; TURBOUSDT 2025-10-13 stop -1.3 → stop -5.1; HOLOUSDT 2025-09-13 stop -1.3 → stop -5.1; VELVETUSDT 2026-06-20 stop -1.2 → stop -4.9; SIRENUSDT 2026-02-27 stop -3.0 → trail +0.6; CYSUSDT 2026-01-02 stop -1.4 → stop -5.0; XNYUSDT 2025-08-22 stop -1.4 → stop -5.0; TUTUSDT 2026-08-16 stop -1.3 → stop -4.8; NEIROUSDT 2026-04-14 stop -2.7 → trail +0.7; GUAUSDT 2026-06-20 stop -3.1 → rt -0.1

**both (4 %; ×2) · K0N · 2025** — win→win: 87 · +13,9; stop→stop: 13 · -10,3; stop→win: 4 · +8,4; win→small: 30 · -5,4; stop→small: 3 · +4,8; small→small: 11 · -1,2; small→absent: 2 · +0,3; win→absent: 1 · -0,2  (changed setups 151, Σ Δ +10.3 %)
**both (4 %; ×2) · K0N · 2026** — win→win: 132 · +16,8; win→small: 49 · -12,3; stop→win: 5 · +11,9; stop→stop: 11 · -9,2; stop→small: 5 · +7,0; small→small: 14 · -1,4  (changed setups 216, Σ Δ +12.9 %)

Top 12 changed trades by |Δ| (K0N, both periods): SIRENUSDT 2026-02-27 stop -3.0 → trail +0.6; NEIROUSDT 2026-04-14 stop -2.7 → trail +0.7; SUNUSDT 2025-09-28 stop -2.5 → trail +0.3; USELESSUSDT 2025-10-10 stop -1.3 → trail +1.4; ZECUSDT 2025-10-03 stop -2.5 → rt -0.2; ARXUSDT 2026-06-28 stop -2.5 → rt -0.3; QUSDT 2026-05-15 rt +0.1 → trail +2.1; LUNA2USDT 2026-08-12 rt +0.2 → trail +2.2; BULLAUSDT 2026-02-05 trail +1.4 → trail +3.4; AIAUSDT 2026-06-01 rt +0.9 → trail +2.8; PIPPINUSDT 2026-01-30 stop -1.3 → trail +0.6; APRUSDT 2025-11-08 rt +0.0 → trail +1.9

**both (6 %; ×2) · K0N · 2025** — stop→win: 8 · +14,8; win→win: 85 · +14,0; stop→stop: 5 · -8,6; stop→small: 6 · +8,3; win→small: 30 · -5,4; stop→tail: 1 · -3,5; win→absent: 4 · -1,5; small→small: 11 · -1,2; small→absent: 2 · +0,3  (changed setups 152, Σ Δ +17.1 %)
**both (6 %; ×2) · K0N · 2026** — win→win: 131 · +16,9; stop→win: 7 · +16,5; stop→stop: 8 · -12,5; win→small: 49 · -12,3; stop→small: 7 · +9,3; small→small: 14 · -1,4; win→absent: 1 · -0,2  (changed setups 217, Σ Δ +16.3 %)

Top 12 changed trades by |Δ| (K0N, both periods): SIRENUSDT 2026-02-27 stop -3.0 → trail +0.6; SQDUSDT 2025-11-29 stop -2.6 → stop -6.2; NEIROUSDT 2026-04-14 stop -2.7 → trail +0.7; SUNUSDT 2025-09-28 stop -2.5 → trail +0.3; USELESSUSDT 2025-10-10 stop -1.3 → trail +1.4; AKEUSDT 2026-07-31 stop -2.6 → rt +0.0; ZECUSDT 2025-10-03 stop -2.5 → rt -0.2; ARXUSDT 2026-06-28 stop -2.5 → rt -0.3; BLESSUSDT 2025-10-16 stop -1.3 → rt +0.8; AIOTUSDT 2026-05-01 stop -1.3 → stop -3.3; QUSDT 2026-05-15 rt +0.1 → trail +2.1; GWEIUSDT 2026-04-28 stop -1.3 → trail +0.7

## 5. The 2026 question — is the gap there, and why (descriptive: every interval of the year gap covers 0 on stored rows, amendment A5)

| cell | Δ2025 − Δ2026 K0N [90 %] | K5N [90 %] | covers 0 |
|---|---|---|---|
| far take alone | +1,10 [-0,29; +2,80] | +0,15 [-0,98; +1,44] | K0N yes · K5N yes |
| stop 10 % alone | -0,12 [-5,04; +3,64] | -0,20 [-4,76; +3,08] | K0N yes · K5N yes |
| both (10 %; ×2) | +0,85 [-4,20; +4,98] | -0,13 [-4,86; +3,49] | K0N yes · K5N yes |
| both (4 %; ×2) | +0,88 [-1,82; +3,77] | +0,16 [-2,16; +2,46] | K0N yes · K5N yes |
| both (6 %; ×2) | +1,94 [-1,46; +4,93] | +0,94 [-2,12; +3,38] | K0N yes · K5N yes |

**M2 concentration (K0N; Δ pp a month without the best month / best coin / top 5 setups per period):**

| cell | period | Δ | without best month | without best coin | without top 5 | without Nov 2025 |
|---|---|---|---|---|---|---|
| far take alone | 2025 | +1,38 | +0,26 (2025-11 +5.9 %) | +1,00 (APRUSDT +1.9 %) | -0,09 | +0,26 |
| far take alone | 2026 | +0,28 | -0,06 (2026-05 +3.7 %) | +0,10 (QUSDT +2.0 %) | -0,54 | — |
| stop 10 % alone | 2025 | +0,97 | -0,05 (2025-10 +5.1 %) | +0,39 (SUNUSDT +2.9 %) | -1,39 | +2,83 |
| stop 10 % alone | 2026 | +1,09 | +0,62 (2026-04 +5.8 %) | +0,75 (SIRENUSDT +3.8 %) | -0,22 | — |
| both (10 %; ×2) | 2025 | +2,30 | +1,64 (2025-10 +5.0 %) | +1,71 (MYXUSDT +3.0 %) | -0,06 | +3,03 |
| both (10 %; ×2) | 2026 | +1,46 | +0,99 (2026-05 +6.1 %) | +1,11 (SIRENUSDT +3.8 %) | +0,10 | — |
| both (4 %; ×2) | 2025 | +2,06 | +1,63 (2025-11 +3.7 %) | +1,50 (SUNUSDT +2.8 %) | -0,22 | +1,63 |
| both (4 %; ×2) | 2026 | +1,17 | +0,80 (2026-02 +4.9 %) | +0,83 (SIRENUSDT +3.8 %) | -0,03 | — |
| both (6 %; ×2) | 2025 | +3,42 | +3,05 (2025-10 +4.9 %) | +2,83 (MYXUSDT +3.0 %) | +1,06 | +3,41 |
| both (6 %; ×2) | 2026 | +1,48 | +1,10 (2026-04 +5.3 %) | +1,14 (SIRENUSDT +3.8 %) | +0,21 | — |
| both (8 %; ×2) | 2025 | +3,50 | +2,63 (2025-10 +7.0 %) | +2,90 (MYXUSDT +3.0 %) | +1,14 | +4,04 |
| both (8 %; ×2) | 2026 | +1,15 | +0,74 (2026-04 +5.3 %) | +0,81 (SIRENUSDT +3.8 %) | -0,11 | — |

**M1 regime (descriptive; the alt-market month return = the chained median-contract index `P42_ALT`, TK-929; K0N Δ pp of the month, % of the deposit):**

| month | alt market % | base month % | far take alone | stop 10 % alone | both (10 %; ×2) |
|---|---|---|---|---|---|
| 2025-08 | -18.5 | -2.14 | +0.46 | +2.38 | +2.51 |
| 2025-09 | -23.0 | -0.22 | +0.86 | +1.36 | +2.46 |
| 2025-10 | -49.3 | -0.01 | -0.06 | +5.06 | +4.95 |
| 2025-11 | -43.1 | +10.46 | +5.86 | -6.46 | -0.60 |
| 2025-12 | -38.2 | +7.16 | -0.21 | +2.51 | +2.19 |
| 2026-01 | -40.4 | +5.22 | +2.79 | -4.94 | -1.66 |
| 2026-02 | -31.8 | +4.28 | +1.24 | +3.78 | +4.87 |
| 2026-03 | -29.3 | +1.36 | -0.56 | -2.54 | -3.10 |
| 2026-04 | -24.1 | +3.58 | -1.29 | +5.84 | +5.26 |
| 2026-05 | -27.3 | +8.48 | +3.67 | +2.43 | +6.09 |
| 2026-06 | -45.9 | -0.12 | +1.18 | +3.06 | +4.17 |
| 2026-07 | -31.4 | +1.87 | -2.09 | +4.27 | +2.17 |
| 2026-08 | -20.5 | +1.90 | +1.88 | -2.47 | -0.59 |
| 2026-09 | -24.6 | +5.30 | -1.99 | +1.41 | -0.71 |
| 2026-10 | -40.5 | +0.04 | -0.78 | +1.23 | +0.45 |
| 2026-11 | — | +3.30 | -0.95 | +0.00 | -0.95 |

Terciles of months by the alt-market return (down / mid / up), mean Δ per month: down: far take +1.80, stop -0.41, both +1.46 (n 5); mid: far take +0.41, stop +2.09, both +2.45 (n 5); up: far take -0.01, stop +1.70, both +1.79 (n 5). 16 months, a month is one observation: described, not tested.

**M4 the insurance side (K0N, M 1): the base's stops under each S — where do they end (n of the base stops; ≥ 0 and > −2,5 % = «пересидка» in his two readings):**

| S | base stops | still a stop | ≥ 0 (exit not a stop, pnl > 0) | better than −2,5 % (not a stop) | tail ≤ −5 % | Σ of these trades in the cell % | in the base % |
|---|---|---|---|---|---|---|---|
| 3 | 42 (matched 42) | 38 | 3 | 4 | 0 | -69.3 | -65.3 |
| 4 | 42 (matched 42) | 25 | 10 | 17 | 0 | -53.2 | -65.3 |
| 5 | 42 (matched 42) | 20 | 13 | 22 | 1 | -52.4 | -65.3 |
| 6 | 42 (matched 42) | 14 | 17 | 28 | 1 | -41.2 | -65.3 |
| 8 | 42 (matched 42) | 11 | 18 | 31 | 1 | -44.6 | -65.3 |
| 10 | 42 (matched 42) | 9 | 19 | 33 | 6 | -46.0 | -65.3 |
| 15 | 42 (matched 42) | 7 | 20 | 35 | 7 | -56.3 | -65.3 |
| 25 | 42 (matched 41) | 3 | 20 | 38 | 3 | -46.3 | -62.3 |

**M5 take reach (K0N, S 2,5; first-come trades; share reaching take k of 8 and the mean takes filled; `takes` column of the engine rows):**

| M | period | trades | ≥ 1 | ≥ 2 | ≥ 4 | ≥ 6 | 8 | mean takes |
|---|---|---|---|---|---|---|---|---|
| 1 | 2025 | 247 | 52 % | 38 % | 28 % | 20 % | 13 % | 2.75 |
| 1 | 2026 | 368 | 53 % | 38 % | 23 % | 16 % | 13 % | 2.41 |
| 1.5 | 2025 | 247 | 41 % | 34 % | 20 % | 11 % | 7 % | 1.92 |
| 1.5 | 2026 | 368 | 39 % | 29 % | 16 % | 10 % | 5 % | 1.49 |
| 2 | 2025 | 247 | 36 % | 27 % | 12 % | 7 % | 6 % | 1.32 |
| 2 | 2026 | 368 | 31 % | 25 % | 12 % | 5 % | 2 % | 1.04 |
| 2.5 | 2025 | 247 | 29 % | 20 % | 9 % | 6 % | 3 % | 0.92 |
| 2.5 | 2026 | 368 | 28 % | 19 % | 7 % | 2 % | 1 % | 0.71 |
| 3 | 2025 | 247 | 21 % | 15 % | 7 % | 4 % | 2 % | 0.63 |
| 3 | 2026 | 368 | 23 % | 15 % | 4 % | 1 % | 0 % | 0.48 |
| 4 | 2025 | 247 | 12 % | 9 % | 4 % | 2 % | 0 % | 0.32 |
| 4 | 2026 | 368 | 13 % | 8 % | 1 % | 0 % | 0 % | 0.23 |

M3: the base has NO breakeven (graph `be 1 bm 1`); the first-take / far-end split is block B above; E1 `bm` cells: see § 6.
M6: the stuck-exit rule's price is TK-999's count (against its own no-rule cell −1,04 / −1,34 pp in 2026), not repeated.

## 6. E1 (breakeven timing, deterministic) — against its base cells

- x_e25_cn_bm1: byte-equal to x_e25_cn in all 16 windows: yes (inert)
- x_e25_cn_bm2: byte-equal to x_e25_cn in all 16 windows: NO (differs)
- cn_s4p0_m2_bm1: byte-equal to cn_s4p0_m2 in all 16 windows: yes (inert)
- cn_s4p0_m2_bm2: byte-equal to cn_s4p0_m2 in all 16 windows: yes (inert)
- cn_s10p0_m2_bm1: byte-equal to cn_s10p0_m2 in all 16 windows: yes (inert)
- cn_s10p0_m2_bm2: byte-equal to cn_s10p0_m2 in all 16 windows: yes (inert)
- k5n_e25_bm1: byte-equal to k5n_e25 in all 16 windows: yes (inert)
- k5n_e25_bm2: byte-equal to k5n_e25 in all 16 windows: NO (differs)
- k5_s4p0_m2_bm1: byte-equal to k5_s4p0_m2 in all 16 windows: yes (inert)
- k5_s4p0_m2_bm2: byte-equal to k5_s4p0_m2 in all 16 windows: yes (inert)
- k5_s10p0_m2_bm1: byte-equal to k5_s10p0_m2 in all 16 windows: yes (inert)
- k5_s10p0_m2_bm2: byte-equal to k5_s10p0_m2 in all 16 windows: yes (inert)

## 7. Liquidation and how often the wide stop is reached (cells with S ≥ 8; highest tick between entry and exit, lot-1 entry price; D3 = 32 %, D5 = 19 % OURS)

| cell | stop S % | trades | path missing | max adverse % (worst trade) | trades ≥ D5 (lev 5) | trades ≥ D3 (lev 3) | own stops n (2025 / 2026) | stops per month 25 / 26 | max stops in any 30 days | worst trade % of deposit | at lev 3: worst % of 500 $ margin | label |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cn_s10p0_m05 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -9.92 | -29.8 | stop reachable at both |
| cn_s10p0_m075 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -10.25 | -30.7 | stop reachable at both |
| cn_s10p0_m1 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -10.25 | -30.7 | stop reachable at both |
| cn_s10p0_m15 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -10.25 | -30.7 | stop reachable at both |
| cn_s10p0_m2 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -10.25 | -30.7 | stop reachable at both |
| cn_s10p0_m3 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -10.25 | -30.7 | stop reachable at both |
| cn_s10p0_m4 | 10 | 603 | 0 | 10.4 | 0 | 0 | 4 / 5 | 0.80 / 0.45 | 2 | -10.25 | -30.7 | stop reachable at both |
| cn_s15p0_m1 | 15 | 598 | 0 | 15.2 | 0 | 0 | 3 / 4 | 0.60 / 0.36 | 1 | -15.17 | -45.5 | stop reachable at both |
| cn_s15p0_m15 | 15 | 598 | 0 | 15.2 | 0 | 0 | 3 / 4 | 0.60 / 0.36 | 1 | -15.17 | -45.5 | stop reachable at both |
| cn_s15p0_m2 | 15 | 598 | 0 | 15.2 | 0 | 0 | 3 / 4 | 0.60 / 0.36 | 1 | -15.17 | -45.5 | stop reachable at both |
| cn_s15p0_m3 | 15 | 598 | 0 | 15.2 | 0 | 0 | 3 / 4 | 0.60 / 0.36 | 1 | -15.17 | -45.5 | stop reachable at both |
| cn_s15p0_m4 | 15 | 598 | 0 | 15.2 | 0 | 0 | 3 / 4 | 0.60 / 0.36 | 1 | -15.17 | -45.5 | stop reachable at both |
| cn_s25p0_m1 | 25 | 589 | 0 | 25.1 | 5 | 0 | 2 / 1 | 0.40 / 0.09 | 1 | -25.12 | -75.4 | stop unreachable at lev 5 |
| cn_s25p0_m2 | 25 | 589 | 0 | 25.1 | 5 | 0 | 2 / 1 | 0.40 / 0.09 | 1 | -25.12 | -75.4 | stop unreachable at lev 5 |
| cn_s8p0_m1 | 8 | 605 | 0 | 8.7 | 0 | 0 | 4 / 7 | 0.80 / 0.64 | 2 | -8.31 | -24.9 | stop reachable at both |
| cn_s8p0_m2 | 8 | 605 | 0 | 8.7 | 0 | 0 | 4 / 7 | 0.80 / 0.64 | 2 | -8.31 | -24.9 | stop reachable at both |
| k5_s10p0_m05 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -9.92 | -29.8 | stop reachable at both |
| k5_s10p0_m075 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -10.25 | -30.7 | stop reachable at both |
| k5_s10p0_m1 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -10.25 | -30.7 | stop reachable at both |
| k5_s10p0_m15 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -10.25 | -30.7 | stop reachable at both |
| k5_s10p0_m2 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -10.25 | -30.7 | stop reachable at both |
| k5_s10p0_m3 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -10.25 | -30.7 | stop reachable at both |
| k5_s10p0_m4 | 10 | 521 | 0 | 10.1 | 0 | 0 | 3 / 3 | 0.60 / 0.27 | 1 | -10.25 | -30.7 | stop reachable at both |
| k5_s15p0_m1 | 15 | 521 | 0 | 15.1 | 0 | 0 | 3 / 2 | 0.60 / 0.18 | 1 | -15.17 | -45.5 | stop reachable at both |
| k5_s15p0_m15 | 15 | 521 | 0 | 15.1 | 0 | 0 | 3 / 2 | 0.60 / 0.18 | 1 | -15.17 | -45.5 | stop reachable at both |
| k5_s15p0_m2 | 15 | 521 | 0 | 15.1 | 0 | 0 | 3 / 2 | 0.60 / 0.18 | 1 | -15.17 | -45.5 | stop reachable at both |
| k5_s15p0_m3 | 15 | 521 | 0 | 15.1 | 0 | 0 | 3 / 2 | 0.60 / 0.18 | 1 | -15.17 | -45.5 | stop reachable at both |
| k5_s15p0_m4 | 15 | 521 | 0 | 15.1 | 0 | 0 | 3 / 2 | 0.60 / 0.18 | 1 | -15.17 | -45.5 | stop reachable at both |
| k5_s25p0_m1 | 25 | 517 | 0 | 25.1 | 4 | 0 | 2 / 1 | 0.40 / 0.09 | 1 | -25.12 | -75.4 | stop unreachable at lev 5 |
| k5_s25p0_m2 | 25 | 517 | 0 | 25.1 | 4 | 0 | 2 / 1 | 0.40 / 0.09 | 1 | -25.12 | -75.4 | stop unreachable at lev 5 |
| k5_s8p0_m1 | 8 | 522 | 0 | 8.5 | 0 | 0 | 3 / 5 | 0.60 / 0.45 | 2 | -8.31 | -24.9 | stop reachable at both |
| k5_s8p0_m2 | 8 | 522 | 0 | 8.5 | 0 | 0 | 3 / 5 | 0.60 / 0.45 | 2 | -8.31 | -24.9 | stop reachable at both |

## 8. Counters

- Cuts looked at: cells read: 147 (both lines); D0 pairs: 5 pairs × 2 lines × 2 periods; M1 months 16; M2 6 cells × 2 periods; M4 8 stops; M5 6 ladders; liquidation table: 32 cells. Trial counter at the start ≤ 162; this batch 78 new cells → ≤ 240; Holm / DSR not printed as a reason for anything (info only).

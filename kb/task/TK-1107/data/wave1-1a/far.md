# TK-1107 Wave 1A — the far part on stored rows (W-05, W-04, W-06, W-17)

Seen data: 16 monthly buckets 01.08.2025–13.11.2026 (615 first-come K0N keys), one place, whole deposit $500, no leverage, VIP 3, engine fills of the TK-1055 cells; pp a month = Σ / 16 (2025 Σ / 5, 2026 Σ / 11); each row prints pooled / 2025 / 2026. Seen, not pre-registered: a direction, never a verdict. Labels: **m** measured on stored rows, **mod** model on counted inputs.

## 0. Gates: the model extension against the stored engine cells (m)

| engine cell | engine Δ pooled | model Δ pooled | keys within 0.01 pp of the engine | within 0.05 pp | over 0.05 pp | over 0.5 pp | largest dev pp | engine 2025 / 2026 | model 2025 / 2026 |
|---|---|---|---|---|---|---|---|---|---|
| p10k4 | +2.22 | +2.30 | 565 of 615 | 598 of 615 | 17 of 615 | 4 of 615 | 1.17 | +0.88 / +2.83 | +0.64 / +3.05 |
| p10k6 | +1.11 | +1.17 | 603 of 615 | 609 of 615 | 6 of 615 | 3 of 615 | 1.09 | +0.19 / +1.53 | +0.26 / +1.58 |
| p10k8 | +1.08 | +1.12 | 608 of 615 | 609 of 615 | 6 of 615 | 1 of 615 | 0.55 | -0.26 / +1.69 | -0.23 / +1.73 |
| p10k10 | +0.91 | +0.93 | 611 of 615 | 613 of 615 | 2 of 615 | 0 of 615 | 0.36 | -0.13 / +1.38 | -0.05 / +1.38 |

Absolute anchor (for the 27 unseen days only): the deviation of the engine Δ(p10h0) from far share × (aph0 return − return at the base exit), per key, 615 keys: within ±0.01 pp 394, ±0.01 … 0.05 pp 148, above +0.05 pp 33, below −0.05 pp 40; above zero 482 keys, below zero 133, at zero 0; Σ over the keys +1.44 pp (2025 247 keys -0.61, 2026 368 keys +2.05) (m). The unseen numbers below are this absolute model without any offset: they are **mod**, not engine rows.

## 1. W-05 — the far part's MFE before the far stop; the cap k; p05k4

Far-stop pools (model labels, S 6 %): A-pre without a take 250 keys (engine p10h0: 264 stop rows, p10k6 259), with the +4R take 223 keys (engine p10k4: 240). MFE = the deepest fall (% of the fill) before the far part ends.

### 1.1 MFE before the far stop, A-pre no take (p10h0 pool): count that touched a fall of X % before the stop (m)

| period | far stops n | touched 5 % first | 7.5 % | 10 % | 12.5 % | 15 % | stops with MFE before the stop ≥ 1 % / 2.5 % / 5 % / 10 % (n) |
|---|---|---|---|---|---|---|---|
| 2025 | 104 | 23 (22 %) | 15 (14 %) | 10 (10 %) | 6 (6 %) | 3 (3 %) | 82 / 47 / 23 / 10 of 104 |
| 2026 | 146 | 41 (28 %) | 21 (14 %) | 17 (12 %) | 10 (7 %) | 2 (1 %) | 115 / 77 / 41 / 17 of 146 |
| pooled | 250 | 64 (26 %) | 36 (14 %) | 27 (11 %) | 16 (6 %) | 5 (2 %) | 197 / 124 / 64 / 27 of 250 |

### 1.1 MFE before the far stop, +4R take (p10k4 pool): count that touched a fall of X % before the stop (m)

| period | far stops n | touched 5 % first | 7.5 % | 10 % | 12.5 % | 15 % | stops with MFE before the stop ≥ 1 % / 2.5 % / 5 % / 10 % (n) |
|---|---|---|---|---|---|---|---|
| 2025 | 94 | 13 (14 %) | 5 (5 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 72 / 37 / 13 / 0 of 94 |
| 2026 | 129 | 24 (19 %) | 4 (3 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 98 / 60 / 24 / 0 of 129 |
| pooled | 223 | 37 (17 %) | 9 (4 %) | 0 (0 %) | 0 (0 %) | 0 (0 %) | 170 / 97 / 37 / 0 of 223 |

### 1.2 Transition table: what each cap does to the keys of the no-take A-pre line (model labels; pp a month = Σ / 16; Δ vs the base, anchored on the engine p10h0) (m / mod)

| cap | far stop / take / pre-empted / cap n | Δ vs base pooled / 2025 / 2026 | increment over no-take pooled | months < 0 · worst month | keys that become a take: from which end, n · pp a month |
|---|---|---|---|---|---|
| cap 5 % (2R) | 186 / 289 / 132 / 8 | +1.43 / +0.33 / +1.93 | +0.31 | 5 · -2.31 (2025-11) | take from cap 66 · -1.20; take from pre 159 · -1.95; take from stop 64 · +3.45 |
| cap 7.5 % (3R) | 214 / 195 / 184 / 22 | +1.70 / +1.15 / +1.95 | +0.58 | 4 · -1.91 (2025-08) | take from cap 52 · -0.61; take from pre 107 · -1.07; take from stop 36 · +2.26 |
| cap 10 % (4R) = p10k4 | 223 / 140 / 217 / 35 | +2.30 / +0.64 / +3.05 | +1.18 | 3 · -3.51 (2025-08) | take from cap 39 · -0.33; take from pre 74 · -0.50; take from stop 27 · +2.00 |
| cap 12.5 % (5R) | 234 / 94 / 244 / 43 | +1.94 / +0.69 / +2.51 | +0.82 | 7 · -3.39 (2025-08) | take from cap 31 · -0.14; take from pre 47 · -0.36; take from stop 16 · +1.32 |
| cap 15 % (6R) = p10k6 | 245 / 51 / 265 / 54 | +1.17 / +0.26 / +1.58 | +0.04 | 6 · -3.26 (2025-08) | take from cap 20 · -0.13; take from pre 26 · -0.22; take from stop 5 · +0.39 |
| cap 20 % (8R) | 247 / 28 / 277 / 63 | +1.12 / -0.23 / +1.73 | -0.00 | 5 · -3.69 (2026-04) | take from cap 11 · -0.21; take from pre 14 · -0.03; take from stop 3 · +0.24 |
| cap 25 % (10R) | 249 / 11 / 287 / 68 | +0.93 / -0.05 / +1.38 | -0.19 | 6 · -3.80 (2026-04) | take from cap 6 · -0.30; take from pre 4 · +0.01; take from stop 1 · +0.10 |
| no take = p10h0 | 250 / 0 / 291 / 74 | +1.12 / +0.69 / +1.32 | +0.00 | 6 · -3.80 (2026-04) | — |

Engine rows beside (m): p10k4 +2.22 / +0.88 / +2.83; p10k6 +1.11 / +0.19 / +1.53; p10k8 +1.08 / -0.26 / +1.69; p10k10 +0.91 / -0.13 / +1.38; p10h0 +1.12 / +0.69 / +1.32.

### 1.3 p05k4 (fp 5 % with the +4R cap; no stored cell, the share dial is linear: engine p05k6 / p10k6 and p05h0 / p10h0 below) (mod)

Dial check (m): p05k6 +0.50 / +0.16 / +0.66 against 0.5 × p10k6 +0.56; p20k6 +2.34 / +0.25 / +3.28 against 2 × p10k6 +2.23. p05k4 = 0.5 × p10k4 (engine cell +2.22 / +0.88 / +2.83): **+1.11** pooled, worst month -1.75 (mod: arithmetic on the dial).

### 1.4 By month: the cap lines (Δ vs the base, pp of the deposit in the month) (m / mod); the last row = the 27 unseen days (mod, absolute model)

| month | keys | p10k4 engine | cap 5 % | cap 7.5 % | cap 12.5 % | p10h0 engine | p05k4 = ½ p10k4 |
|---|---|---|---|---|---|---|---|
| 2025-08 | 30 | -3.51 | -1.12 | -1.91 | -3.39 | -3.41 | -1.75 |
| 2025-09 | 41 | +3.40 | +2.07 | +3.69 | +2.65 | +1.52 | +1.70 |
| 2025-10 | 76 | +4.56 | +2.74 | +4.48 | +5.86 | +10.86 | +2.28 |
| 2025-11 | 60 | +0.26 | -2.31 | -1.64 | -0.02 | -3.22 | +0.13 |
| 2025-12 | 40 | -0.33 | +0.27 | +1.14 | -1.64 | -2.29 | -0.16 |
| 2026-01 | 33 | +8.21 | +5.65 | +5.58 | +10.34 | +5.92 | +4.10 |
| 2026-02 | 38 | +4.95 | +4.07 | +4.92 | +0.84 | -1.78 | +2.47 |
| 2026-03 | 30 | +0.75 | -0.40 | +0.29 | -0.11 | +2.35 | +0.38 |
| 2026-04 | 38 | +0.63 | +0.40 | -0.68 | -0.49 | -3.80 | +0.32 |
| 2026-05 | 46 | +3.42 | +4.64 | +3.67 | +4.10 | +3.81 | +1.71 |
| 2026-06 | 44 | +2.19 | -0.63 | -0.11 | +3.18 | +0.05 | +1.09 |
| 2026-07 | 31 | -0.22 | -0.04 | +0.87 | -0.24 | +0.53 | -0.11 |
| 2026-08 | 36 | +1.99 | +2.40 | +0.97 | +2.72 | +2.31 | +1.00 |
| 2026-09 | 31 | +2.90 | +2.50 | +0.79 | -0.25 | -0.14 | +1.45 |
| 2026-10 | 31 | +4.51 | +1.59 | +3.56 | +4.21 | +3.92 | +2.26 |
| 2026-11 | 10 | +1.78 | +1.04 | +1.56 | +3.27 | +1.36 | +0.89 |

27 unseen days (24 keys, mod): p10k4 -1.68, cap 5 % -2.56, cap 7.5 % -1.39, cap 12.5 % -3.04, no take -3.13 pp over the 27 days (far labels p10k4: {'stop': 12, 'take': 6, 'cap': 1, 'pre': 5}); no cut may be chosen on these days.

## 2. W-04 — the split exit of the far part (stored-row model on the engine cells)

The take's own increment (p10k4 − p10h0): +1.10 / +0.19 / +1.51 pp a month; its 10 largest keys hold 91 % of it (m; the TK-1055 record says 91 %). The rows below are **fixed rules** (halves at fixed rungs) except the last, which is a hindsight pick.

| rule | Δ vs base pooled / 2025 / 2026 | months < 0 · worst | without the 10 keys of the take's increment (pooled) | without its own 10 largest keys (pooled) |
|---|---|---|---|---|
| p10k4 (take all at +4R) | +2.22 / +0.88 / +2.83 | 3 · -3.51 (2025-08) | +1.63 | +1.52 |
| p10h0 (hold all) | +1.12 / +0.69 / +1.32 | 6 · -3.80 (2026-04) | +1.53 | -0.62 |
| S1 ½ at +4R, ½ hold | +1.67 / +0.78 / +2.07 | 4 · -3.46 (2025-08) | +1.58 | +0.49 |
| S2 ½ at +4R, ½ at +6R | +1.67 / +0.53 / +2.18 | 3 · -3.38 (2025-08) | +1.51 | +0.84 |
| S3 ½ at +4R, ½ at +8R | +1.65 / +0.31 / +2.26 | 4 · -3.46 (2025-08) | +1.56 | +0.69 |
| S4 ½ at +4R, ½ at +10R | +1.56 / +0.37 / +2.10 | 4 · -3.46 (2025-08) | +1.47 | +0.54 |
| S5 ¼ at +4R, ¾ hold | +1.40 / +0.74 / +1.70 | 5 · -3.44 (2025-08) | +1.55 | -0.06 |
| S6 ¾ at +4R, ¼ hold | +1.94 / +0.83 / +2.45 | 5 · -3.49 (2025-08) | +1.60 | +1.02 |
| oracle: per key the better of take / hold (never errs) | +4.26 / +3.85 / +4.44 | 1 · -3.41 (2025-08) | +3.67 | +2.52 |

Hindsight bound above p10k4: oracle − p10k4 = **+2.04** pp a month (the plan's +1.39 is this pick, counted on the card); the plain fixed split S1 gives -0.55 above p10k4 and +0.55 above p10h0 (m: linear in the two engine cells).

### 2.0 Where the oracle comes from: keys whose +4R end is a take (model) against the others, increment = engine p10k4 − p10h0 per key (m)

| group | keys | of them Δ > 0 | Σ Δ > 0 pp a month | of them Δ < 0 | Σ Δ < 0 pp a month | net pp a month |
|---|---|---|---|---|---|---|
| take keys (the +4R touch happens after the base exit) | 140 | 79 | +3.06 | 61 | -2.03 | +1.03 |
| other keys with a non-zero difference (engine path differences, no take) | 4 | 3 | +0.07 | 1 | -0.01 | +0.07 |

The continuations the take gives up (take keys with the hold better): 61 keys, -2.03 pp a month (the card's 76 · −1.39 is this count on the 610 keys of its own pass; here the engine rows give 61 · -2.03). The full oracle above also takes the 1 non-take keys where the hold cell happens to be higher (+0.01 pp): an artefact of the two engine cells, not a continuation. **Oracle on the take keys only: +2.03 above p10k4.**

### 2.1 Far-part mechanism of S1 (the vessel each key's far part sits in; model labels of the +4R and no-take ends; Σ in pp a month = Σ / 16 of the S1 Δ) (mod)

| +4R end → no-take end | n keys | S1 Σ pp a month |
|---|---|---|
| cap → cap | 35 | +0.46 |
| pre → pre | 217 | +1.84 |
| stop → stop | 223 | -6.64 |
| take → cap | 39 | +2.08 |
| take → pre | 74 | +3.69 |
| take → stop | 27 | +0.24 |

### 2.2 By month (Δ vs the base, pp of the deposit in the month) (m)

| month | keys | p10k4 | p10h0 | S1 | S2 | oracle |
|---|---|---|---|---|---|---|
| 2025-08 | 30 | -3.51 | -3.41 | -3.46 | -3.38 | -3.41 |
| 2025-09 | 41 | +3.40 | +1.52 | +2.46 | +2.26 | +5.08 |
| 2025-10 | 76 | +4.56 | +10.86 | +7.71 | +4.60 | +15.48 |
| 2025-11 | 60 | +0.26 | -3.22 | -1.48 | +0.23 | +0.63 |
| 2025-12 | 40 | -0.33 | -2.29 | -1.31 | -1.04 | +1.50 |
| 2026-01 | 33 | +8.21 | +5.92 | +7.06 | +7.31 | +11.07 |
| 2026-02 | 38 | +4.95 | -1.78 | +1.58 | +1.57 | +5.29 |
| 2026-03 | 30 | +0.75 | +2.35 | +1.55 | +0.33 | +4.02 |
| 2026-04 | 38 | +0.63 | -3.80 | -1.58 | +0.02 | +1.18 |
| 2026-05 | 46 | +3.42 | +3.81 | +3.61 | +3.17 | +6.92 |
| 2026-06 | 44 | +2.19 | +0.05 | +1.12 | +0.90 | +4.03 |
| 2026-07 | 31 | -0.22 | +0.53 | +0.15 | -0.06 | +0.68 |
| 2026-08 | 36 | +1.99 | +2.31 | +2.15 | +2.61 | +3.57 |
| 2026-09 | 31 | +2.90 | -0.14 | +1.38 | +1.46 | +3.58 |
| 2026-10 | 31 | +4.51 | +3.92 | +4.22 | +4.57 | +6.33 |
| 2026-11 | 10 | +1.78 | +1.36 | +1.57 | +2.11 | +2.19 |

27 unseen days (24 keys, mod): p10k4 -1.68, p10h0 -3.13, S1 -2.40, S2 -2.18, oracle -1.38 pp over the 27 days.

## 3. W-06 — hold the far part only after a trail win (the k4 table; k6 and no-take beside)

Base exit kinds: {'stop': 42, 'trail': 132, 'rt': 441}.

| base exit kind | keys | far stops n (+4R model) | Δ p10k4 pooled / 2025 / 2026 | Δ p10k6 | Δ p10h0 |
|---|---|---|---|---|---|
| trail win | 132 | 34 | +0.99 / +1.22 / +0.88 | +0.80 / +1.68 / +0.40 | +0.62 / +1.28 / +0.33 |
| rt exit with >= 1 take | 192 | 75 | +0.17 / -0.95 / +0.68 | -0.21 / -1.66 / +0.46 | -0.25 / -1.79 / +0.45 |
| rt exit with no take | 249 | 90 | +1.06 / +0.53 / +1.29 | +0.44 / -0.01 / +0.64 | +0.51 / +0.59 / +0.47 |
| base stop | 42 | 24 | +0.01 / +0.08 / -0.03 | +0.08 / +0.19 / +0.03 | +0.24 / +0.61 / +0.07 |

| rule (in the moment: known at the base exit) | keys held | far stops n | Δ p10k4 pooled / 2025 / 2026 | months < 0 · worst | same rule on p10k6 (the plan's +0.80) |
|---|---|---|---|---|---|
| always (plain p10k4) | 615 | 223 | +2.22 / +0.88 / +2.83 | 3 · -3.51 (2025-08) | +1.11 / +0.19 / +1.53 |
| R-trail: only after a trail win | 132 | 34 | +0.99 / +1.22 / +0.88 | 4 · -2.02 (2025-12) | +0.80 / +1.68 / +0.40 |
| R-take: after >= 1 take leg (trail win or rt with take) | 324 | 109 | +1.16 / +0.26 / +1.56 | 4 · -2.92 (2025-12) | +0.60 / +0.02 / +0.86 |
| price twin: base trade net >= +1.0 % of the deposit | 44 | 12 | +0.13 / +0.11 / +0.13 | 5 · -1.47 (2025-08) | -0.04 / +0.08 / -0.10 |
| price twin: base trade net >= +0.5 % | 93 | 20 | +0.98 / +1.04 / +0.95 | 3 · -1.25 (2025-08) | +0.66 / +1.24 / +0.39 |
| opposite: only after non-wins (rt no take + base stop) | 291 | 114 | +1.06 / +0.61 / +1.27 | 5 · -2.36 (2025-08) | +0.52 / +0.17 / +0.67 |
| hindsight bound: hold only the keys with Δ > 0 (never errs) | 330 | — | +9.31 / +10.32 / +8.85 | 0 · +3.73 (2025-08) | — |

### 3.1 By month, trail-win keys and the price twin (k4 engine Δ, pp of the deposit in the month; n = keys held) (m)

| month | trail-win keys | far stops | R-trail Δ | net ≥ 1 % keys | far stops | twin Δ | all keys (plain p10k4) Δ |
|---|---|---|---|---|---|---|---|
| 2025-08 | 7 | 2 | -0.25 | 2 | 2 | -1.47 | -3.51 |
| 2025-09 | 10 | 0 | +3.77 | 3 | 0 | +0.81 | +3.40 |
| 2025-10 | 15 | 4 | +1.68 | 4 | 1 | +1.01 | +4.56 |
| 2025-11 | 18 | 4 | +2.91 | 4 | 0 | +0.83 | +0.26 |
| 2025-12 | 12 | 5 | -2.02 | 4 | 1 | -0.64 | -0.33 |
| 2026-01 | 8 | 1 | +2.46 | 4 | 1 | +0.45 | +8.21 |
| 2026-02 | 10 | 4 | +2.42 | 3 | 1 | +0.37 | +4.95 |
| 2026-03 | 5 | 1 | +0.36 | 2 | 1 | -0.65 | +0.75 |
| 2026-04 | 9 | 2 | -0.26 | 4 | 1 | -0.69 | +0.63 |
| 2026-05 | 10 | 3 | +0.81 | 5 | 1 | +0.85 | +3.42 |
| 2026-06 | 10 | 3 | +0.97 | 2 | 1 | +0.19 | +2.19 |
| 2026-07 | 5 | 1 | +0.98 | 1 | 0 | +0.64 | -0.22 |
| 2026-08 | 5 | 2 | -0.12 | 2 | 1 | -0.47 | +1.99 |
| 2026-09 | 4 | 1 | +1.06 | 2 | 0 | +0.64 | +2.90 |
| 2026-10 | 2 | 0 | +0.88 | 0 | 0 | +0.00 | +4.51 |
| 2026-11 | 2 | 1 | +0.15 | 2 | 1 | +0.15 | +1.78 |

27 unseen days (mod): trail-win keys 3 · -0.12; other keys 21 · -1.56; all 24 · -1.68 pp over the 27 days.

## 4. W-17 — BTC bounce (and the alt's own bounce) as an extra exit of the held far part

Fire = the first minute close at or after the base exit with BTC ≥ its low since our entry × (1 + X bps) after a drop of D bps from the running max (`ceiling.bounce_fire` machine, decision at the minute close, market exit 4 ms later). Δ = the engine p10k4 Δ + far share × (return with the fire − return of the +4R end), anchored model (mod). The twin by price alone = the alt coin's own minute closes, Y bps off its own low. «Always fires» = the far part is closed at the base exit (no far part): Δ vs the base = 0, i.e. −p10k4 against p10k4.

Reference: p10k4 +2.22 / +0.88 / +2.83; no-take p10h0 +1.12 / +0.69 / +1.32.

| cell | fires that cut the far part n | Δ vs base pooled / 2025 / 2026 | Δ vs p10k4 | months < 0 · worst | what the cut replaced: n · pp a month | hindsight bound (cut only where it helps) pp |
|---|---|---|---|---|---|---|
| BTC D 0 X 10 on p10k4 | 578 | -0.07 / -0.80 / +0.25 | -2.29 | 10 · -3.40 (2025-12) | cap→cut 35 · -0.46; pre→cut 208 · -1.99; stop→cut 207 · +5.83; take→cut 128 · -5.68 | +6.26 |
| BTC D 0 X 30 on p10k4 | 502 | -0.03 / -0.24 / +0.07 | -2.24 | 10 · -3.27 (2026-08) | cap→cut 35 · -0.55; pre→cut 183 · -1.82; stop→cut 176 · +4.72; take→cut 108 · -4.60 | +5.14 |
| BTC D 0 X 50 on p10k4 | 408 | +0.76 / +0.56 / +0.85 | -1.46 | 8 · -4.48 (2025-08) | cap→cut 35 · -0.49; pre→cut 147 · -1.32; stop→cut 141 · +3.70; take→cut 85 · -3.35 | +4.09 |
| BTC D 0 X 100 on p10k4 | 234 | +1.32 / +0.08 / +1.88 | -0.90 | 5 · -4.46 (2025-08) | cap→cut 33 · -0.24; pre→cut 92 · -0.99; stop→cut 72 · +1.73; take→cut 37 · -1.39 | +2.03 |
| BTC D 0 X 200 on p10k4 | 85 | +2.17 / +0.99 / +2.71 | -0.05 | 3 · -3.49 (2025-08) | cap→cut 12 · -0.08; pre→cut 34 · -0.41; stop→cut 30 · +0.77; take→cut 9 · -0.33 | +0.87 |
| BTC D 100 X 10 on p10k4 | 200 | +1.71 / +0.66 / +2.19 | -0.50 | 4 · -3.24 (2025-08) | cap→cut 25 · -0.22; pre→cut 73 · -0.35; stop→cut 53 · +1.57; take→cut 49 · -1.50 | +1.93 |
| BTC D 100 X 30 on p10k4 | 190 | +1.82 / +0.80 / +2.28 | -0.40 | 4 · -2.78 (2025-08) | cap→cut 25 · -0.20; pre→cut 68 · -0.34; stop→cut 52 · +1.54; take→cut 45 · -1.40 | +1.91 |
| BTC D 100 X 50 on p10k4 | 164 | +1.82 / +0.95 / +2.22 | -0.40 | 5 · -3.43 (2025-08) | cap→cut 24 · -0.21; pre→cut 54 · -0.34; stop→cut 48 · +1.35; take→cut 38 · -1.19 | +1.61 |
| BTC D 100 X 100 on p10k4 | 106 | +2.01 / +1.13 / +2.40 | -0.21 | 4 · -3.33 (2025-08) | cap→cut 21 · -0.07; pre→cut 33 · -0.31; stop→cut 34 · +0.86; take→cut 18 · -0.69 | +1.03 |
| BTC D 100 X 200 on p10k4 | 40 | +2.26 / +0.90 / +2.87 | +0.04 | 3 · -3.14 (2025-08) | cap→cut 8 · -0.01; pre→cut 12 · -0.16; stop→cut 14 · +0.45; take→cut 6 · -0.24 | +0.50 |
| BTC D 200 X 10 on p10k4 | 80 | +1.96 / +0.90 / +2.44 | -0.26 | 2 · -3.87 (2025-08) | cap→cut 14 · -0.09; pre→cut 25 · -0.09; stop→cut 16 · +0.51; take→cut 25 · -0.58 | +0.65 |
| BTC D 200 X 30 on p10k4 | 71 | +1.97 / +0.99 / +2.42 | -0.25 | 2 · -3.89 (2025-08) | cap→cut 14 · -0.10; pre→cut 20 · -0.09; stop→cut 15 · +0.46; take→cut 22 · -0.53 | +0.59 |
| BTC D 200 X 50 on p10k4 | 63 | +1.98 / +1.15 / +2.36 | -0.23 | 2 · -3.69 (2025-08) | cap→cut 13 · -0.08; pre→cut 17 · -0.12; stop→cut 15 · +0.44; take→cut 18 · -0.48 | +0.53 |
| BTC D 200 X 100 on p10k4 | 41 | +2.16 / +1.16 / +2.61 | -0.06 | 3 · -3.52 (2025-08) | cap→cut 11 · -0.03; pre→cut 11 · -0.08; stop→cut 11 · +0.33; take→cut 8 · -0.28 | +0.41 |
| BTC D 200 X 200 on p10k4 | 20 | +2.15 / +0.91 / +2.71 | -0.07 | 3 · -3.51 (2025-08) | cap→cut 5 · -0.01; pre→cut 6 · -0.10; stop→cut 6 · +0.18; take→cut 3 · -0.14 | +0.21 |
| own price Y 100 bps on p10k4 (twin) | 588 | -0.01 / -0.05 / +0.01 | -2.23 | 10 · -2.35 (2025-12) | cap→cut 35 · -0.53; pre→cut 202 · -2.03; stop→cut 221 · +6.20; take→cut 130 · -5.87 | +6.64 |
| own price Y 300 bps on p10k4 (twin) | 497 | +0.15 / -0.37 / +0.38 | -2.07 | 9 · -4.48 (2025-12) | cap→cut 34 · -0.51; pre→cut 151 · -1.92; stop→cut 216 · +4.74; take→cut 96 · -4.37 | +5.03 |
| own price Y 1000 bps on p10k4 (twin) | 44 | +1.90 / +0.25 / +2.65 | -0.32 | 4 · -3.38 (2025-08) | cap→cut 5 · -0.14; pre→cut 6 · -0.14; stop→cut 28 · +0.31; take→cut 5 · -0.36 | +0.31 |

Same rule on the no-take far part (the take replaced by the fire):

| cell | fires that cut n | Δ vs base pooled / 2025 / 2026 | Δ vs p10h0 | months < 0 · worst | what the cut replaced: n · pp a month | hindsight bound pp |
|---|---|---|---|---|---|---|
| BTC D 0 X 30 on p10h0 | 528 | +0.33 / +0.75 / +0.14 | -0.79 | 10 · -3.16 (2025-08) | cap→cut 74 · -1.78; pre→cut 255 · -4.75; stop→cut 199 · +5.75 | +6.49 |
| BTC D 0 X 100 on p10h0 | 288 | +1.62 / +0.90 / +1.95 | +0.50 | 6 · -4.72 (2025-11) | cap→cut 69 · -0.63; pre→cut 129 · -1.55; stop→cut 90 · +2.68 | +3.55 |
| BTC D 0 X 200 on p10h0 | 116 | +1.77 / +1.89 / +1.71 | +0.64 | 6 · -3.39 (2025-08) | cap→cut 32 · +0.01; pre→cut 48 · -0.50; stop→cut 36 · +1.14 | +1.64 |
| BTC D 100 X 30 on p10h0 | 226 | +1.24 / +1.01 / +1.34 | +0.12 | 7 · -2.78 (2025-08) | cap→cut 54 · -0.74; pre→cut 108 · -1.36; stop→cut 64 · +2.21 | +2.92 |
| BTC D 100 X 100 on p10h0 | 143 | +1.76 / +1.81 / +1.73 | +0.64 | 6 · -3.77 (2025-11) | cap→cut 46 · -0.12; pre→cut 53 · -0.63; stop→cut 44 · +1.39 | +1.93 |
| BTC D 100 X 200 on p10h0 | 58 | +1.58 / +1.48 / +1.62 | +0.45 | 6 · -3.05 (2025-08) | cap→cut 21 · +0.01; pre→cut 20 · -0.20; stop→cut 17 · +0.64 | +0.97 |
| BTC D 200 X 30 on p10h0 | 100 | +1.28 / +1.20 / +1.31 | +0.15 | 6 · -3.79 (2025-08) | cap→cut 38 · -0.44; pre→cut 42 · -0.18; stop→cut 20 · +0.77 | +1.18 |
| BTC D 200 X 100 on p10h0 | 67 | +1.62 / +1.88 / +1.49 | +0.49 | 7 · -3.43 (2025-08) | cap→cut 32 · +0.02; pre→cut 19 · -0.12; stop→cut 16 · +0.59 | +0.99 |
| BTC D 200 X 200 on p10h0 | 33 | +1.36 / +1.47 / +1.31 | +0.24 | 7 · -3.80 (2026-04) | cap→cut 16 · +0.09; pre→cut 10 · -0.12; stop→cut 7 · +0.28 | +0.58 |
| own price Y 300 bps on p10h0 (twin) | 540 | +0.52 / +0.60 / +0.49 | -0.60 | 8 · -4.59 (2025-12) | cap→cut 73 · -1.82; pre→cut 224 · -4.73; stop→cut 243 · +5.96 | +6.57 |
| own price Y 1000 bps on p10h0 (twin) | 111 | +1.67 / +1.15 / +1.90 | +0.55 | 5 · -3.29 (2025-08) | cap→cut 26 · -0.28; pre→cut 30 · -0.57; stop→cut 55 · +1.39 | +1.74 |

### 4.1 By month for the cells with the most fires (Δ vs p10k4, pp in the month) (mod)

| month | keys | D0 X100 | D0 X200 | D100 X100 | D100 X200 | D200 X100 | D200 X200 |
|---|---|---|---|---|---|---|---|
| 2025-08 | 30 | -0.95 | +0.02 | +0.18 | +0.36 | -0.01 | +0.00 |
| 2025-09 | 41 | -0.02 | -0.68 | +1.28 | +0.00 | +0.00 | +0.00 |
| 2025-10 | 76 | +1.00 | +0.78 | +1.36 | +0.32 | +0.50 | +0.00 |
| 2025-11 | 60 | -3.43 | +0.35 | -0.18 | +0.36 | +1.05 | +0.41 |
| 2025-12 | 40 | -0.59 | +0.08 | -1.38 | -0.93 | -0.13 | -0.26 |
| 2026-01 | 33 | +0.52 | +1.35 | +0.74 | +1.34 | -0.24 | +0.08 |
| 2026-02 | 38 | -4.91 | -1.67 | -4.56 | -0.93 | -1.74 | -0.45 |
| 2026-03 | 30 | -1.82 | -0.43 | -1.06 | +0.04 | +0.80 | +0.16 |
| 2026-04 | 38 | +0.66 | +0.68 | +1.04 | +0.90 | -0.07 | +0.00 |
| 2026-05 | 46 | +0.88 | +0.06 | +0.37 | -0.22 | +0.00 | +0.00 |
| 2026-06 | 44 | -0.51 | -0.86 | +0.12 | -0.73 | -0.95 | -1.47 |
| 2026-07 | 31 | -0.74 | -0.76 | +0.07 | +0.00 | +0.03 | +0.00 |
| 2026-08 | 36 | -1.15 | +0.42 | -0.37 | +0.00 | +0.00 | +0.00 |
| 2026-09 | 31 | -1.69 | +0.25 | +0.21 | -0.06 | -0.68 | +0.00 |
| 2026-10 | 31 | -1.82 | -0.38 | -1.22 | +0.16 | +0.47 | +0.38 |
| 2026-11 | 10 | +0.15 | +0.00 | +0.00 | +0.00 | +0.00 | +0.00 |

27 unseen days (mod): BTC fires that cut the far part (of 24 keys): {'apb4_0_100': 19, 'apb4_0_200': 9, 'apb4_100_100': 14, 'apb4_100_200': 8, 'apb4_200_100': 9, 'apb4_200_200': 5}.


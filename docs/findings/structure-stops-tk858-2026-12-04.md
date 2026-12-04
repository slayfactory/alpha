# P-42: stops not near the level, big МПУ, structure stops ≤ 3 %, dissection a / b / c — TK-858 (04.12.2026)

Card `kb/task/TK-858.md`. Base В-254 (R2 L-567 + nc24 = 190000, graph 0221, s = 4 % per lot), Binance, «Сделки» · «База (бот)»: 429 of 431 trades 01.01–02.12 (the 2 live trades of 03.12 have no order log yet). Money: lev 3 = 1 500 $ position, % of the 500 $ margin. **Found on these data.** Scripts `tools/p42/tk858/` (prep, lib858, model, audit, eval, dissect, ckpt, sep); srv `/data/p42-tk858/` (`prep/`, `model*.md/json/csv`, `audit.csv`, `tables-s3.md`, `tables-base.md`, `dis/`).

## 1. Audit (descriptive, tick store)

- **All 18 base stops are «not near the level»: none touched L** (closest approach median 0,22 % above L; AKEUSDT came within 0,005 %). 17 are lot 1 only: −30,0…−31,4 $ = **−6,1 % margin** each; **one (AKEUSDT 31.07) had both lots: −61,63 $ = −12,3 %**. After the stop the price went on up: median +13,4 % within 24 h — real up-moves, not wicks.
- **AKEUSDT 31.07 14:27:10 (GMT+4):** the coin had fallen 16,8 % in 6 h; the last 5 min before the entry were a selling climax into the level (heaviest taker sells of the hour). Lot 1 (L + 0,25 %) and lot 2 (cond order at L + 0,10 %) filled in the same second; the low was L + 0,005 % — the level was missed by one tick-ish, so the return exit never armed. +1 % in 13 s (largest taker-buy minute of the hour), +2 % at 14:41, +3 % 14:54, lot 2 stopped 15:11 (4 % from its entry), lot 1 15:20. Both lots × 4 % = 12 %.
- **Worst 3 stops in a row:** −24,6 % margin (engine base), not 36 %: 17 of 18 stops are one lot (6 %).
- **Page defect:** «Сделки» МПУ / МПП read the window aggTrades zips, which are zero-filled on srv; the page understates МПУ for 170 of 429 trades by > 0,5 pp (e.g. NEIROUSDT 14.04: page −0,2 %, tape −10,6 %). The tables below use the tick store. Coordinator told.
- **Big МПУ without a stop:** 38 trades went ≤ −3 % margin on the tape (33 rt, 5 trail); 19 of them ended in profit, Σ +35,98 $. Lot 1 went up to 3,66 % against and came back.

| # | trade (GMT+4) | $ lev 3 | % margin | МПУ % margin tape / page | lots | lot-1 max against % (min) | after the stop, 24 h: max up % / low vs L % | stop at 5m entry high % | 2×5m % | cw15 % |
|---|---|---|---|---|---|---|---|---|---|---|
| 291 | AKEUSDT 31.07 14:27 | -61.63 | -12.3 | -12.3 / -12.3 | 2 | 4.06 (53) | +13.4 / -3.4 | 1.99* | 2.46* | 3.00* |
| 211 | STGUSDT 02.06 05:10 | -31.36 | -6.3 | -6.4 / -6.3 | 1 | 4.20 (10) | +19.9 / -8.5 | 2.83* | 3.00* | 3.00* |
| 361 | ZROUSDT 24.09 02:32 | -31.04 | -6.2 | -6.5 / -6.2 | 1 | 4.29 (164) | +5.6 / -3.9 | 0.89* | 1.53* | 2.74* |
| 424 | BLESSUSDT 25.11 07:17 | -30.93 | -6.2 | -6.5 / -6.4 | 1 | 4.26 (40) | +3.2 / -14.0 | 1.50* | 1.56* | 1.68* |
| 13 | LITUSDT 14.01 00:44 | -30.89 | -6.2 | -6.4 / -6.2 | 1 | 4.19 (66) | +8.4 / +3.2 | 1.44* | 1.88* | 2.47* |
| 245 | VELVETUSDT 20.06 08:27 | -30.76 | -6.2 | -6.1 / -6.2 | 1 | 4.03 (43) | +16.5 / +1.0 | 1.47* | 1.47* | 1.54* |
| 314 | TUTUSDT 16.08 21:14 | -30.73 | -6.1 | -6.2 / -6.1 | 1 | 4.05 (212) | +82.6 / +2.5 | 0.61* | 1.08* | 2.24* |
| 15 | HUSDT 15.01 10:40 | -30.71 | -6.1 | -6.2 / -6.1 | 1 | 4.10 (37) | +13.8 / +2.5 | 2.09* | 3.00* | 3.00* |
| 234 | EDGEUSDT 13.06 20:03 | -30.71 | -6.1 | -6.2 / -6.1 | 1 | 4.07 (123) | +2.5 / -13.2 | 1.87* | 2.12* | 2.62* |
| 279 | ONUSDT 21.07 12:11 | -30.71 | -6.1 | -6.1 / -6.1 | 1 | 4.02 (17) | +20.9 / -24.1 | 3.00* | 3.00* | 3.00* |
| 161 | AIOTUSDT 01.05 08:11 | -30.68 | -6.1 | -6.4 / -6.1 | 1 | 4.18 (16) | +13.5 / -9.7 | 2.00* | 2.00* | 2.39* |
| 93 | SPACEUSDT 07.03 20:30 | -30.66 | -6.1 | -6.2 / -6.1 | 1 | 4.04 (2) | +10.8 / +3.1 | 3.00* | 3.00* | 3.00* |
| 156 | GWEIUSDT 28.04 12:08 | -30.61 | -6.1 | -6.4 / -6.1 | 1 | 4.18 (94) | +1.1 / -9.0 | 1.29* | 1.61* | 1.61* |
| 102 | BEATUSDT 20.03 13:03 | -30.58 | -6.1 | -6.2 / -6.1 | 1 | 4.06 (83) | +15.1 / -7.0 | 1.06* | 1.82* | 2.22* |
| 198 | RIFUSDT 25.05 01:44 | -30.50 | -6.1 | -6.1 / -6.1 | 1 | 4.03 (77) | +17.9 / +3.5 | 2.51* | 2.83* | 3.00* |
| 271 | TUSDT 14.07 04:40 | -30.25 | -6.1 | -6.1 / -6.1 | 1 | 4.00 (26) | +4.3 / -11.3 | 1.13* | 2.25* | 3.00* |
| 120 | ARIAUSDT 04.04 11:30 | -30.03 | -6.0 | -6.1 / -6.0 | 1 | 4.01 (81) | +23.8 / -0.0 | 1.23* | 1.91* | 2.68* |
| 320 | ETHFIUSDT 24.08 17:49 | -29.38 | -5.9 | -6.2 / -5.9 | 1 | 4.05 (81) | +0.7 / -4.6 | 1.71* | 1.76* | 2.88* |

| # | trade (GMT+4) | exit | $ lev 3 | МПУ % margin tape / page | lots | lot-1 max against % (min) | touched L, min | stop at 5m entry high % | 2×5m % | cw15 % |
|---|---|---|---|---|---|---|---|---|---|---|
| 132 | NEIROUSDT 14.04 19:27 | rt | -0.04 | -10.6 / -0.2 | 2 | 3.48 (64) | 198.8 | 2.91* | 3.00* | 3.00* |
| 79 | SIRENUSDT 27.02 04:13 | trail | +10.91 | -10.4 / -0.2 | 2 | 3.39 (15) | 27.3 | 2.07* | 3.00* | 3.00* |
| 254 | ARXUSDT 28.06 04:34 | rt | -4.95 | -10.3 / -1.0 | 2 | 3.36 (16) | 49.5 | 2.58* | 2.75* | 3.00* |
| 47 | AVAXUSDT 05.02 22:32 | rt | -1.33 | -6.8 / -0.3 | 2 | 2.08 (26) | 74.2 | 1.06* | 1.38* | 1.48* |
| 48 | MYXUSDT 06.02 03:56 | rt | +0.16 | -6.1 / -0.2 | 2 | 1.85 (12) | 20.3 | 1.07* | 2.24 | 2.24 |
| 193 | BSBUSDT 20.05 15:32 | rt | -0.38 | -5.7 / -0.2 | 2 | 3.66 (2) | 40.8 | 3.00* | 3.00* | 3.00* |
| 126 | REDUSDT 08.04 12:04 | rt | +0.16 | -5.4 / -0.1 | 1 | 3.51 (28) | 39.5 | 3.00* | 3.00* | 3.00* |
| 129 | ENJUSDT 12.04 11:24 | trail | +5.41 | -5.3 / -0.2 | 2 | 1.58 (7) | 27.7 | 2.00 | 3.00 | 3.00 |
| 175 | SAHARAUSDT 10.05 03:02 | rt | +2.58 | -5.3 / -0.2 | 2 | 1.57 (24) | 36.7 | 0.98* | 2.04 | 2.28 |
| 399 | BMTUSDT 29.10 04:20 | rt | -0.08 | -5.3 / -0.1 | 1 | 3.47 (6) | 11.9 | 1.23* | 2.74* | 2.74* |
| 372 | PROMUSDT 07.10 04:32 | rt | -0.95 | -5.0 / -0.2 | 2 | 1.48 (82) | 89.1 | 0.47* | 0.81* | 1.46* |
| 208 | TAUSDT 31.05 20:11 | rt | -0.69 | -4.9 / -0.2 | 2 | 1.49 (1) | 3.6 | 1.59 | 3.00 | 3.00 |
| 268 | UBUSDT 06.07 12:18 | trail | +5.19 | -4.8 / -0.2 | 2 | 3.10 (48) | 80.0 | 1.98* | 3.00* | 3.00* |
| 341 | MAGMAUSDT 06.09 13:01 | rt | +1.41 | -4.8 / -0.1 | 1 | 3.14 (8) | 28.2 | 2.94* | 3.00* | 3.00* |
| 105 | APTUSDT 24.03 10:20 | rt | -2.98 | -4.6 / -0.6 | 2 | 1.40 (10) | 21.0 | 1.13* | 3.00 | 3.00 |
| 26 | GUSDT 26.01 03:12 | rt | +1.23 | -4.4 / -0.2 | 2 | 2.84 (20) | 48.3 | 1.17* | 2.42* | 2.90 |
| 1 | CYBERUSDT 01.01 04:21 | rt | -2.25 | -4.3 / -0.4 | 2 | 2.76 (16) | 26.7 | 0.88* | 1.80* | 2.95 |
| 305 | ACEUSDT 10.08 04:35 | rt | +0.15 | -4.3 / -0.2 | 2 | 1.25 (16) | 19.5 | 1.03* | 1.24* | 2.24 |
| 345 | PUMPUSDT 10.09 18:18 | rt | -0.59 | -4.2 / -0.2 | 2 | 2.70 (12) | 65.7 | 0.84* | 1.44* | 2.25* |
| 379 | GTCUSDT 13.10 04:32 | rt | -9.58 | -4.2 / -1.9 | 2 | 1.33 (0) | 0.0 | 3.00 | 3.00 | 3.00 |
| 278 | EVAAUSDT 21.07 03:40 | rt | +2.28 | -4.1 / -0.1 | 1 | 2.64 (57) | 74.0 | 0.82* | 1.01* | 1.20* |
| 196 | PLAYUSDT 23.05 18:43 | rt | +1.46 | -4.0 / -0.3 | 2 | 1.29 (1) | 2.8 | 1.88 | 1.88 | 2.15 |
| 141 | SOONUSDT 19.04 00:01 | rt | +1.98 | -4.0 / -0.1 | 1 | 2.59 (206) | 238.7 | 1.24* | 1.45* | 1.45* |
| 233 | ALLOUSDT 13.06 09:28 | trail | +7.73 | -3.9 / -0.1 | 1 | 2.56 (33) | 341.5 | 0.98* | 2.50* | 2.80 |
| 35 | PIPPINUSDT 30.01 04:06 | rt | +2.15 | -3.9 / -0.1 | 1 | 2.52 (11) | 24.5 | 1.63* | 2.10* | 2.66 |
| 34 | KITEUSDT 29.01 19:20 | rt | -1.82 | -3.8 / -0.4 | 2 | 2.39 (18) | 37.0 | 1.75* | 1.75* | 2.74 |
| 259 | VELVETUSDT 01.07 12:01 | rt | -1.22 | -3.6 / -0.3 | 2 | 2.24 (15) | 43.8 | 1.35* | 1.59* | 1.92* |
| 143 | GWEIUSDT 20.04 01:16 | rt | -0.48 | -3.6 / -0.1 | 1 | 2.32 (8) | 26.4 | 2.15* | 2.15* | 1.74* |
| 331 | 4USDT 30.08 18:02 | rt | -3.74 | -3.6 / -1.7 | 2 | 2.27 (0) | 1.5 | 3.00 | 3.00 | 3.00 |
| 284 | GWEIUSDT 25.07 19:15 | rt | -1.25 | -3.6 / -0.6 | 2 | 2.25 (5) | 7.7 | 2.22* | 3.00 | 3.00 |
| 274 | SKLUSDT 16.07 09:27 | rt | +1.60 | -3.5 / -0.1 | 1 | 2.26 (18) | 50.1 | 2.36 | 2.97 | 3.00 |
| 392 | AKEUSDT 21.10 20:22 | rt | +5.55 | -3.4 / -0.1 | 1 | 2.20 (23) | 24.5 | 2.04* | 2.04* | 2.25 |
| 125 | MUSDT 07.04 15:35 | rt | -1.04 | -3.2 / -0.2 | 1 | 2.05 (0) | 3.1 | 3.00 | 3.00 | 3.00 |
| 411 | ARIAUSDT 13.11 14:47 | rt | +7.92 | -3.2 / -0.2 | 2 | 2.02 (2) | 5.4 | 3.00 | 3.00 | 3.00 |
| 334 | PROMUSDT 31.08 08:30 | rt | -0.88 | -3.2 / -0.2 | 2 | 1.98 (5) | 14.4 | 1.79* | 2.11 | 2.78 |
| 100 | COLLECTUSDT 18.03 14:14 | rt | +0.01 | -3.2 / -0.2 | 2 | 0.88 (1) | 3.1 | 1.06 | 1.85 | 2.17 |
| 2 | RIVERUSDT 03.01 10:34 | trail | +14.38 | -3.0 / -0.2 | 2 | 1.89 (2) | 6.7 | 1.44* | 2.92 | 3.00 |
| 18 | DOLOUSDT 17.01 10:14 | rt | -2.03 | -3.0 / -0.4 | 2 | 1.88 (3) | 47.2 | 2.61 | 3.00 | 3.00 |

big-МПУ non-stops (tape МПУ ≤ −3 % margin): 38; winners 19, Σ +35.98 $; rt 33, trail 5. Page МПУ understated by > 0,5 pp: 170 of 429. Stops: median further rise within 24 h after the stop 13.4 %.

Columns: stop at 5m entry high / 2×5m / cw15 — where that structure stop would sit, % above lot-1 entry (capped 3 %); `*` = the model stop would have fired.

## 2. Structure stops — MODEL (what-if on the tape) and engine

Model (`lib858.simulate`): the base path is cut at the first tape trade ≥ the stop, base fills after it dropped, lot 2 cancelled if lot 1 is out first; fees per п. 12. Reconciliation: cap 4 % = base +1,25 $ (A+B), cap 3 % = engine `s=3` −13 $, cw5 / cw10 / cw15 / cw30 / cw60 = engine −2…+4 $. 31 rules / variants (trial counter). Δ columns vs base 4 % and vs flat 3 %; F = forward 25.11–02.12.

| rule | A+B Σ $ (% margin) | Δ A / Δ B vs base 4 % | Δ A+B vs flat 3 % | F Σ $ | stops n / $ / avg | max loss % margin | worst 3 stops in a row % margin | winners cut n / $ | losers cut n / $ | Δ on base stops / other losers / winners $ | median stop dist % | dd $ (%) | re-high d |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base4 | +688.71 (+137.7 %) | +1.28 / -0.04 | +130.60 | -35.38 | 18 / -580.12 / -32.23 | -12.2 | -24.4 | 0 / +0.00 | 18 / +2.06 | +2.06 / +0.04 / -0.42 | 4.00 | 64.87 (13.0) | 42 |
| flat3 | +558.11 (+111.6 %) | -106.17 / -23.19 | +0.00 | -27.88 | 26 / -691.01 / -26.58 | -9.2 | -18.4 | 4 / -132.93 | 22 / +11.88 | +144.65 / -132.73 / -133.34 | 3.00 | 88.58 (17.7) | 68 |
| flat2 | +464.31 (+92.9 %) | -163.08 / -60.08 | -93.79 | -20.38 | 44 / -760.43 / -17.28 | -6.2 | -15.2 | 13 / -264.49 | 31 / +57.14 | +286.76 / -229.58 / -264.90 | 2.00 | 56.47 (11.3) | 34 |
| flat2.5 | +519.25 (+103.9 %) | -148.80 / -19.41 | -38.85 | -24.13 | 33 / -713.59 / -21.62 | -7.7 | -15.5 | 9 / -225.81 | 24 / +69.65 | +215.79 / -146.10 / -226.23 | 2.50 | 60.00 (12.0) | 65 |
| o1_c5 | +280.99 (+56.2 %) | -314.23 / -92.24 | -277.11 | -16.63 | 67 / -889.94 / -13.28 | -9.0 | -15.6 | 23 / -405.86 | 44 / +18.93 | +318.08 / -299.12 / -406.25 | 1.51 | 104.80 (21.0) | 77 |
| o2_c5x2 | +388.85 (+77.8 %) | -242.04 / -56.58 | -169.26 | -17.07 | 45 / -835.79 / -18.57 | -9.2 | -18.5 | 13 / -292.71 | 32 / +13.21 | +264.79 / -251.54 / -293.12 | 2.12 | 81.91 (16.4) | 68 |
| o2e_c5x2 | +399.06 (+79.8 %) | -235.79 / -52.62 | -159.05 | -17.07 | 45 / -825.58 / -18.35 | -9.2 | -18.5 | 13 / -288.75 | 32 / +19.46 | +264.79 / -245.29 / -289.16 | 2.10 | 81.91 (16.4) | 68 |
| p5_prev | +399.83 (+80.0 %) | -235.01 / -52.62 | -158.28 | -17.07 | 45 / -824.81 / -18.33 | -9.2 | -18.5 | 13 / -288.75 | 32 / +20.23 | +265.56 / -245.29 / -289.16 | 2.10 | 81.91 (16.4) | 68 |
| c1x3 | +375.87 (+75.2 %) | -251.29 / -60.31 | -182.24 | -35.86 | 64 / -806.72 / -12.60 | -9.0 | -17.0 | 24 / -395.33 | 40 / +84.03 | +322.05 / -237.98 / -395.71 | 1.50 | 105.06 (21.0) | 77 |
| c15 | +415.95 (+83.2 %) | -222.14 / -49.38 | -142.16 | -16.63 | 42 / -800.28 / -19.05 | -9.2 | -17.5 | 12 / -282.76 | 30 / +30.79 | +243.53 / -212.70 / -283.17 | 2.14 | 69.33 (13.9) | 61 |
| cw5 | +343.08 (+68.6 %) | -276.96 / -67.43 | -215.03 | -17.07 | 51 / -829.54 / -16.27 | -9.2 | -16.8 | 18 / -388.44 | 33 / +63.16 | +289.56 / -226.36 / -388.84 | 1.88 | 82.08 (16.4) | 77 |
| cw10 | +362.59 (+72.5 %) | -266.56 / -58.32 | -195.52 | -17.98 | 44 / -863.11 / -19.62 | -9.2 | -18.8 | 12 / -270.98 | 32 / -35.70 | +231.74 / -267.40 / -271.39 | 2.45 | 89.32 (17.9) | 68 |
| cw15 | +482.11 (+96.4 %) | -160.29 / -45.06 | -75.99 | -17.98 | 34 / -755.84 / -22.23 | -9.2 | -18.8 | 7 / -168.61 | 27 / -18.54 | +203.45 / -221.95 / -169.02 | 2.88 | 90.81 (18.2) | 71 |
| cw30 | +506.70 (+101.3 %) | -157.57 / -23.19 | -51.41 | -19.86 | 29 / -734.04 / -25.31 | -9.2 | -20.2 | 5 / -148.94 | 24 / -15.50 | +164.86 / -180.31 / -149.36 | 3.00 | 88.58 (17.7) | 66 |
| cw60 | +541.11 (+108.2 %) | -123.16 / -23.19 | -16.99 | -27.88 | 27 / -708.59 / -26.24 | -9.2 | -18.4 | 4 / -132.93 | 23 / -5.12 | +144.65 / -149.72 / -133.34 | 3.00 | 88.58 (17.7) | 68 |
| cw15_atr | +482.23 (+96.4 %) | -182.04 / -23.19 | -75.87 | -21.25 | 31 / -758.40 / -24.46 | -9.2 | -20.0 | 6 / -163.95 | 25 / -26.35 | +171.46 / -197.76 / -164.37 | 3.00 | 86.07 (17.2) | 73 |
| pv1 | +374.79 (+75.0 %) | -267.61 / -45.06 | -183.32 | -17.98 | 42 / -854.21 / -20.34 | -9.2 | -18.8 | 11 / -251.87 | 31 / -42.60 | +212.45 / -255.02 / -252.29 | 2.74 | 90.69 (18.1) | 71 |
| pv5 | +541.31 (+108.3 %) | -122.96 / -23.19 | -16.80 | -27.88 | 27 / -708.39 / -26.24 | -9.2 | -18.4 | 4 / -132.93 | 23 / -4.92 | +144.65 / -149.53 / -133.34 | 3.00 | 88.58 (17.7) | 68 |
| leg | +538.76 (+107.8 %) | -125.51 / -23.19 | -19.34 | -27.88 | 27 / -710.94 / -26.33 | -9.2 | -18.4 | 4 / -132.93 | 23 / -7.47 | +144.65 / -152.07 / -133.34 | 3.00 | 88.58 (17.7) | 68 |
| touch_hi | +537.05 (+107.4 %) | -129.10 / -21.31 | -21.06 | -27.88 | 36 / -723.96 / -20.11 | -9.2 | -18.4 | 8 / -155.24 | 28 / +13.14 | +144.65 / -131.47 / -155.66 | 0.41 | 90.85 (18.2) | 68 |
| ratchet5 | +369.69 (+73.9 %) | -268.15 / -49.62 | -188.42 | -16.33 | 57 / -836.12 / -14.67 | -7.9 | -14.0 | 19 / -354.68 | 38 / +56.75 | +303.45 / -246.66 / -355.08 | 2.12 | 97.30 (19.5) | 77 |
| o1_perlot | +279.70 (+55.9 %) | -315.52 / -92.24 | -278.40 | -16.63 | 67 / -891.23 / -13.30 | -9.0 | -15.6 | 23 / -407.15 | 44 / +18.93 | +318.08 / -299.12 / -407.54 | 1.51 | 104.80 (21.0) | 77 |
| o2_touch | +367.79 (+73.6 %) | -264.97 / -54.70 | -190.32 | -17.07 | 55 / -868.74 / -15.80 | -9.2 | -16.8 | 17 / -315.03 | 38 / +14.48 | +264.79 / -250.28 / -315.44 | 0.46 | 84.18 (16.8) | 68 |
| o2_pretouch | +388.85 (+77.8 %) | -242.04 / -56.58 | -169.26 | -17.07 | 45 / -835.79 / -18.57 | -9.2 | -18.5 | 13 / -292.71 | 32 / +13.21 | +264.79 / -251.54 / -293.12 | 3.00 | 81.91 (16.4) | 68 |
| t15_c5x2 | +454.32 (+90.9 %) | -201.09 / -32.05 | -103.79 | -16.33 | 45 / -760.96 / -16.91 | -9.2 | -14.4 | 13 / -260.99 | 32 / +47.70 | +260.75 / -213.01 / -261.40 | 3.00 | 62.53 (12.5) | 35 |
| t15_hi | +418.39 (+83.7 %) | -227.95 / -41.12 | -139.71 | -17.85 | 44 / -795.48 / -18.08 | -9.2 | -14.7 | 13 / -269.23 | 31 / +18.49 | +234.87 / -216.35 / -269.64 | 3.00 | 63.07 (12.6) | 35 |
| t30_c5x2 | +548.87 (+109.8 %) | -100.33 / -38.27 | -9.24 | -23.82 | 31 / -686.38 / -22.14 | -9.2 | -18.4 | 7 / -177.38 | 24 / +51.15 | +200.63 / -149.44 / -177.80 | 3.00 | 78.28 (15.7) | 66 |
| t30_hi | +545.98 (+109.2 %) | -103.22 / -38.27 | -12.13 | -25.87 | 30 / -690.10 / -23.00 | -9.2 | -18.4 | 7 / -181.00 | 23 / +49.83 | +187.37 / -137.50 / -181.42 | 3.00 | 78.28 (15.7) | 68 |
| t60_c5x2 | +526.30 (+105.3 %) | -125.28 / -35.88 | -31.80 | -27.88 | 30 / -715.38 / -23.85 | -9.2 | -18.4 | 6 / -173.46 | 24 / +20.60 | +166.59 / -145.94 / -173.87 | 3.00 | 75.16 (15.0) | 66 |
| t60_hi | +540.78 (+108.2 %) | -104.54 / -42.15 | -17.33 | -27.88 | 28 / -707.31 / -25.26 | -9.2 | -18.4 | 5 / -150.37 | 23 / +11.99 | +154.86 / -142.82 / -150.79 | 3.00 | 79.71 (15.9) | 68 |
| o1_c5_re | +329.75 (+65.9 %) | -280.45 / -77.27 | -228.36 | -16.63 | 67 / -841.18 / -12.55 | -8.9 | -15.4 | 23 / -292.48 | 44 / -45.70 | +295.10 / -340.77 / -292.87 | 1.51 | 83.55 (16.7) | 68 |
| o2_c5x2_re | +396.42 (+79.3 %) | -239.54 / -51.50 | -161.68 | -17.07 | 45 / -828.21 / -18.40 | -9.4 | -16.7 | 13 / -246.57 | 32 / -25.35 | +241.81 / -267.12 / -246.98 | 2.12 | 68.46 (13.7) | 66 |
| c15_re | +423.65 (+84.7 %) | -211.95 / -51.87 | -134.46 | -16.63 | 42 / -792.57 / -18.87 | -9.1 | -16.2 | 12 / -229.70 | 30 / -14.56 | +220.55 / -235.07 / -230.11 | 2.14 | 74.16 (14.8) | 35 |
| t30_c5x2_re | +550.32 (+110.1 %) | -98.27 / -38.87 | -7.78 | -23.82 | 31 / -684.93 / -22.09 | -10.1 | -21.6 | 7 / -146.61 | 24 / +21.83 | +177.66 / -155.78 / -147.02 | 3.00 | 66.55 (13.3) | 61 |

Rule glossary: `o1_c5` high of the clock 5m candle of the entry (armed at its close); `o2_c5x2` higher high of that and the previous 5m candle; `o2e` = previous 5m high from the entry, then o2; `p5_prev` previous closed 5m high; `c1x3` 3 1m candles; `c15` 15m candle; `cwW` W closed 1m bars before the signal; `cw15_atr` + 0,5 ATR5; `pv1` / `pv5` last 1m / 5m pivot high above the entry; `leg` high since the price was last at L; `touch_hi` after the touch, above the pre-touch high; `ratchet5` lower-high trail on 5m; `o1_perlot` own 5m candle per lot; `o2_touch` o2 then touch_hi; `o2_pretouch` o2 removed after the touch; `tT_c5x2` / `tT_hi` stop moves to the structure only if L is untouched after T min; `_re` one re-entry at the lot's own entry price. Buffer 0,1 % of price; cap 3 % per lot.

Engine batch (PS-1153, binary alpha-t3 d6d24b75, 10 windows 01.01–24.11, gate: base 10 / 10 = TK-847, s3 10 / 10 = TK-857 s3; the coordinator's stop came after the batch had finished). Δ vs s = 3:


Δ vs base (s = 4), Holm over 6:


Lev 3, A+B (01.01–24.11):

| cell | period | n | Σ $ | % margin | win rate | win n / avg $ | loss n / avg $ | stops n / Σ $ / avg | stops lot-1-only n / $ · both lots n / $ | all losses incl. stops n / avg $ | R:R (avg win / avg loss incl. stops) | worst trade % margin | worst 3 stops in a row % margin | drawdown $ (% margin) | re-high longest / mean / tail d | Sharpe | Δ vs s3 $ [95 % CI] |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | A+B | 422 | +687.46 | +137.5 | 59.7 % | 252 / +5.93 | 153 / -1.68 | 17 / -551.25 / -32.43 | 16 / -489.61 · 1 / -61.63 | 170 / -4.75 | 1.25 | -12.3 | -24.6 | 65.14 (13.0) | 43 / 4.2 / 0 | 3.61 | +116.25 [-67.95; +330.24] |
| s3 (base) | A+B | 422 | +571.21 | +114.2 | 58.8 % | 248 / +5.96 | 149 / -1.69 | 25 / -655.28 / -26.21 | 21 / -480.78 · 4 / -174.50 | 174 / -5.21 | 1.14 | -9.2 | -18.6 | 77.93 (15.6) | 67 / 4.8 / 0 | 3.03 | — |
| cw5 | A+B | 422 | +354.34 | +70.9 | 55.7 % | 235 / +5.95 | 138 / -1.72 | 49 / -806.59 / -16.46 | 42 / -586.49 · 7 / -220.10 | 187 / -5.58 | 1.07 | -8.7 | -16.3 | 81.99 (16.4) | 78 / 7.1 / 0 | 1.92 | -216.87 [-412.27; -40.68] |
| cw10 | A+B | 422 | +371.16 | +74.2 | 56.9 % | 240 / +6.05 | 139 / -1.72 | 43 / -841.80 / -19.58 | 37 / -628.04 · 6 / -213.76 | 182 / -5.94 | 1.02 | -8.7 | -17.5 | 79.58 (15.9) | 69 / 7.1 / 0 | 1.94 | -200.05 [-361.67; -57.62] |
| cw15 | A+B | 422 | +497.45 | +99.5 | 58.1 % | 245 / +6.01 | 144 / -1.71 | 33 / -727.77 / -22.05 | 27 / -505.30 · 6 / -222.48 | 177 / -5.51 | 1.09 | -9.2 | -17.6 | 79.83 (16.0) | 69 / 5.6 / 0 | 2.68 | -73.76 [-182.03; +22.57] |
| cw30 | A+B | 422 | +519.13 | +103.8 | 58.5 % | 247 / +5.97 | 147 / -1.70 | 28 / -707.01 / -25.25 | 23 / -500.40 · 5 / -206.60 | 175 / -5.46 | 1.09 | -9.2 | -19.0 | 77.93 (15.6) | 62 / 5.0 / 0 | 2.75 | -52.08 [-137.80; +10.27] |
| cw60 | A+B | 422 | +554.73 | +110.9 | 58.8 % | 248 / +5.96 | 148 / -1.69 | 26 / -672.35 / -25.86 | 22 / -497.86 · 4 / -174.50 | 174 / -5.30 | 1.12 | -9.2 | -18.6 | 77.93 (15.6) | 67 / 4.9 / 0 | 2.93 | -16.49 [-49.46; +0.00] |

## One position at a time (p=1, reference, п. 44), leverage 3

| line | A Σ $ | B Σ $ | A+B Σ $ (% margin) | stops A+B | drawdown A+B $ |
|---|---|---|---|---|---|
| base_p1 | +550.67 | +108.61 | +659.28 (+131.9 %) | 17 | 65.14 |
| s3_p1 | +457.65 | +85.38 | +543.03 (+108.6 %) | 25 | 77.93 |
| cw5_p1 | +286.67 | +39.49 | +326.16 (+65.2 %) | 49 | 81.99 |
| cw10_p1 | +294.03 | +48.95 | +342.98 (+68.6 %) | 43 | 79.58 |
| cw15_p1 | +404.34 | +64.92 | +469.27 (+93.9 %) | 33 | 79.83 |
| cw30_p1 | +405.57 | +85.38 | +490.94 (+98.2 %) | 28 | 77.93 |
| cw60_p1 | +441.17 | +85.38 | +526.54 (+105.3 %) | 26 | 77.93 |

## Per month, leverage 3: Σ $ (% of margin) · win rate · Δ vs base $ (% margin, win rate pp)

| month | base | s3 | cw5 | cw10 | cw15 | cw30 | cw60 |
|---|---|---|---|---|---|---|---|
| 2026-01 | +64.0 (+12.8 %) · 58 % · Δ -15.3 (-3.1 %, +0.0 pp) | +79.3 (+15.9 %) · 58 % | -10.4 (-2.1 %) · 47 % · Δ -89.7 (-17.9 %, -10.5 pp) | -3.2 (-0.6 %) · 50 % · Δ -82.5 (-16.5 %, -7.9 pp) | +82.2 (+16.4 %) · 58 % · Δ +3.0 (+0.6 %, +0.0 pp) | +79.3 (+15.9 %) · 58 % · Δ +0.0 (+0.0 %, +0.0 pp) | +79.3 (+15.9 %) · 58 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-02 | +120.5 (+24.1 %) · 67 % · Δ +50.4 (+10.1 %, +2.2 pp) | +70.0 (+14.0 %) · 64 % | +47.1 (+9.4 %) · 64 % · Δ -22.9 (-4.6 %, +0.0 pp) | +46.1 (+9.2 %) · 64 % · Δ -23.9 (-4.8 %, +0.0 pp) | +46.1 (+9.2 %) · 64 % · Δ -23.9 (-4.8 %, +0.0 pp) | +39.3 (+7.9 %) · 64 % · Δ -30.8 (-6.2 %, +0.0 pp) | +70.0 (+14.0 %) · 64 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-03 | -15.1 (-3.0 %) · 48 % · Δ -16.3 (-3.3 %, +0.0 pp) | +1.3 (+0.3 %) · 48 % | -10.6 (-2.1 %) · 42 % · Δ -11.9 (-2.4 %, -6.1 pp) | -4.0 (-0.8 %) · 45 % · Δ -5.3 (-1.1 %, -3.0 pp) | -4.0 (-0.8 %) · 45 % · Δ -5.3 (-1.1 %, -3.0 pp) | +1.3 (+0.3 %) · 48 % · Δ +0.0 (+0.0 %, +0.0 pp) | +1.3 (+0.3 %) · 48 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-04 | +87.6 (+17.5 %) · 59 % · Δ +50.9 (+10.2 %, +2.3 pp) | +36.7 (+7.3 %) · 57 % | +28.3 (+5.7 %) · 55 % · Δ -8.4 (-1.7 %, -2.3 pp) | +24.1 (+4.8 %) · 55 % · Δ -12.6 (-2.5 %, -2.3 pp) | +23.9 (+4.8 %) · 55 % · Δ -12.8 (-2.6 %, -2.3 pp) | +47.0 (+9.4 %) · 57 % · Δ +10.3 (+2.1 %, +0.0 pp) | +36.7 (+7.3 %) · 57 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-05 | +111.1 (+22.2 %) · 63 % · Δ +4.4 (+0.9 %, +0.0 pp) | +106.7 (+21.3 %) · 63 % | +54.1 (+10.8 %) · 59 % · Δ -52.5 (-10.5 %, -4.1 pp) | +103.0 (+20.6 %) · 63 % · Δ -3.7 (-0.7 %, +0.0 pp) | +112.5 (+22.5 %) · 63 % · Δ +5.8 (+1.2 %, +0.0 pp) | +106.7 (+21.3 %) · 63 % · Δ +0.0 (+0.0 %, +0.0 pp) | +106.7 (+21.3 %) · 63 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-06 | +47.7 (+9.5 %) · 58 % · Δ +19.2 (+3.8 %, +0.0 pp) | +28.5 (+5.7 %) · 58 % | +27.8 (+5.6 %) · 56 % · Δ -0.7 (-0.1 %, -2.1 pp) | +20.1 (+4.0 %) · 56 % · Δ -8.4 (-1.7 %, -2.1 pp) | +44.0 (+8.8 %) · 58 % · Δ +15.5 (+3.1 %, +0.0 pp) | +28.5 (+5.7 %) · 58 % · Δ +0.0 (+0.0 %, +0.0 pp) | +28.5 (+5.7 %) · 58 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-07 | +27.5 (+5.5 %) · 66 % · Δ -1.6 (-0.3 %, +2.9 pp) | +29.1 (+5.8 %) · 63 % | +31.9 (+6.4 %) · 60 % · Δ +2.8 (+0.6 %, -2.9 pp) | +6.4 (+1.3 %) · 60 % · Δ -22.7 (-4.5 %, -2.9 pp) | +3.4 (+0.7 %) · 60 % · Δ -25.7 (-5.1 %, -2.9 pp) | +14.4 (+2.9 %) · 60 % · Δ -14.7 (-2.9 %, -2.9 pp) | +29.1 (+5.8 %) · 63 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-08 | +35.5 (+7.1 %) · 57 % · Δ -13.9 (-2.8 %, +0.0 pp) | +49.4 (+9.9 %) · 57 % | +61.2 (+12.2 %) · 57 % · Δ +11.7 (+2.3 %, +0.0 pp) | +47.2 (+9.4 %) · 57 % · Δ -2.2 (-0.4 %, +0.0 pp) | +55.8 (+11.2 %) · 57 % · Δ +6.4 (+1.3 %, +0.0 pp) | +49.4 (+9.9 %) · 57 % · Δ +0.0 (+0.0 %, +0.0 pp) | +49.4 (+9.9 %) · 57 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-09 | +103.2 (+20.6 %) · 62 % · Δ +15.1 (+3.0 %, +2.9 pp) | +88.1 (+17.6 %) · 59 % | +88.6 (+17.7 %) · 59 % · Δ +0.6 (+0.1 %, +0.0 pp) | +85.6 (+17.1 %) · 59 % · Δ -2.5 (-0.5 %, +0.0 pp) | +71.7 (+14.3 %) · 59 % · Δ -16.3 (-3.3 %, +0.0 pp) | +71.2 (+14.2 %) · 59 % · Δ -16.9 (-3.4 %, +0.0 pp) | +71.6 (+14.3 %) · 59 % · Δ -16.5 (-3.3 %, +0.0 pp) |
| 2026-10 | +34.9 (+7.0 %) · 55 % · Δ +23.2 (+4.6 %, +0.0 pp) | +11.6 (+2.3 %) · 55 % | -11.0 (-2.2 %) · 52 % · Δ -22.7 (-4.5 %, -3.0 pp) | -24.8 (-5.0 %) · 52 % · Δ -36.4 (-7.3 %, -3.0 pp) | -8.8 (-1.8 %) · 55 % · Δ -20.5 (-4.1 %, +0.0 pp) | +11.6 (+2.3 %) · 55 % · Δ +0.0 (+0.0 %, +0.0 pp) | +11.6 (+2.3 %) · 55 % · Δ +0.0 (+0.0 %, +0.0 pp) |
| 2026-11 | +70.6 (+14.1 %) · 62 % · Δ +0.0 (+0.0 %, +0.0 pp) | +70.6 (+14.1 %) · 62 % | +47.3 (+9.5 %) · 57 % · Δ -23.2 (-4.6 %, -4.8 pp) | +70.6 (+14.1 %) · 62 % · Δ +0.0 (+0.0 %, +0.0 pp) | +70.6 (+14.1 %) · 62 % · Δ +0.0 (+0.0 %, +0.0 pp) | +70.6 (+14.1 %) · 62 % · Δ +0.0 (+0.0 %, +0.0 pp) | +70.6 (+14.1 %) · 62 % · Δ +0.0 (+0.0 %, +0.0 pp) |
## Mechanism: which trades change, per signal base vs variant, leverage 3

| cell | group | period | n | base Σ $ | variant Σ $ | Δ $ | base win / loss | variant win / loss |
|---|---|---|---|---|---|---|---|---|
| cw5 | base non-stop -> stop | A | 21 | +41.46 | -270.39 | -311.85 | 11 / 10 | 0 / 21 |
| cw5 | base non-stop -> stop | B | 3 | +24.09 | -23.15 | -47.24 | 2 / 1 | 0 / 3 |
| cw5 | stop -> stop | A | 24 | -631.96 | -491.09 | +140.87 | 0 / 24 | 0 / 24 |
| cw5 | stop -> stop | B | 1 | -23.32 | -21.97 | +1.35 | 0 / 1 | 0 / 1 |
| cw10 | base non-stop -> stop | A | 16 | +8.92 | -234.08 | -243.01 | 7 / 9 | 0 / 16 |
| cw10 | base non-stop -> stop | B | 2 | +4.60 | -33.17 | -37.78 | 1 / 1 | 0 / 2 |
| cw10 | stop -> stop | A | 24 | -631.96 | -552.57 | +79.38 | 0 / 24 | 0 / 24 |
| cw10 | stop -> stop | B | 1 | -23.32 | -21.97 | +1.35 | 0 / 1 | 0 / 1 |
| cw15 | base non-stop -> stop | A | 7 | +2.21 | -100.83 | -103.04 | 3 / 4 | 0 / 7 |
| cw15 | base non-stop -> stop | B | 1 | -0.95 | -22.75 | -21.80 | 0 / 1 | 0 / 1 |
| cw15 | stop -> stop | A | 24 | -631.96 | -582.22 | +49.73 | 0 / 24 | 0 / 24 |
| cw15 | stop -> stop | B | 1 | -23.32 | -21.97 | +1.35 | 0 / 1 | 0 / 1 |
| cw30 | base non-stop -> stop | A | 3 | +0.35 | -62.00 | -62.36 | 1 / 2 | 0 / 3 |
| cw30 | stop -> stop | A | 24 | -631.96 | -621.68 | +10.27 | 0 / 24 | 0 / 24 |
| cw30 | stop -> stop | B | 1 | -23.32 | -23.32 | +0.00 | 0 / 1 | 0 / 1 |
| cw60 | base non-stop -> stop | A | 1 | -0.59 | -17.07 | -16.49 | 0 / 1 | 0 / 1 |
| cw60 | stop -> stop | A | 24 | -631.96 | -631.96 | +0.00 | 0 / 24 | 0 / 24 |
| cw60 | stop -> stop | B | 1 | -23.32 | -23.32 | +0.00 | 0 / 1 | 0 / 1 |


**Why every structure stop loses (п. 43):** a tighter stop saves (4 − d) % on each of the 18 real losers but stops every trade that goes d % against and comes back; on the tape 42 trades went ≥ 1,5 % against and did not stop (38 reached ≤ −3 % margin, 19 of them won). The 5m / 2×5m high sits median 1,5 / 2,1 % above the entry — inside the zone the survivors visit. cw5: base stops → stopped earlier +142 $, non-stops → stopped −359 $.

## 3. Dissection: what separates a (18 stops) from b (42 survivors ≥ 1,5 % against) — causal, at D

D = the first tape trade ≥ lot-1 entry × 1,015 (both groups reach it; for c — the 136 other losers — their peak against, descriptive). Every feature uses only data ≤ D (`dissect.py`); AUC = P(feature of an a-trade > feature of a b-trade), 0,5 = no separation. With 18 vs 42 and 26 features, AUC within 0,35–0,65 is noise.

| feature (at D = first trade ≥ lot-1 entry +1,5 %; c: at its peak) | a median (mean) n=18 | b median (mean) n=42 | c median n=136 | AUC a>b | a range [min; max] | b range [min; max] |
|---|---|---|---|---|---|---|
| tD_min | 4.88 (9.17) | 3.36 (7.32) | 0.055 | 0.55 | [0.03; 31.3] | [0.01; 35.5] |
| t_peak_min | 59.3 (68.1) | 11.6 (19.4) | 0.05 | 0.84 | [2.5; 212] | [0; 206] |
| against_max | 4.06 (4.1) | 2.22 (2.31) | 0.25 | 1.00 | [4; 4.29] | [1.57; 3.66] |
| e1_L | 0.262 (0.245) | 0.264 (0.228) | 0.248 | 0.49 | [0.082; 0.286] | [0.025; 0.288] |
| lot2_by_D | 0 (0.0556) | 0 (0.167) | 0 | 0.44 | [0; 1] | [0; 1] |
| near_L | 0.222 (0.214) | 0.168 (0.171) | 0.207 | 0.65 | [0.005; 0.367] | [0.017; 0.414] |
| touched_L | 0 (0) | 0 (0) | 0 | 0.50 | [0; 0] | [0; 0] |
| in_profit_share | 0 (0.00589) | 0 (0.0183) | 0 | 0.45 | [0; 0.028] | [0; 0.157] |
| base_min | 3.5 (3.78) | 2.5 (3.36) | 0 | 0.55 | [0; 11] | [0; 17] |
| rise60_share | 0.741 (0.746) | 0.754 (0.766) | 0.977 | 0.46 | [0.464; 1.16] | [0.411; 1.07] |
| pull_max | 0.617 (0.681) | 0.593 (0.66) | 0.205 | 0.52 | [0.295; 1.32] | [0.268; 1.38] |
| higher_lows | 0 (0.889) | 0 (0.643) | 0 | 0.57 | [0; 4] | [0; 6] |
| buy_appr | 0.454 (0.441) | 0.448 (0.45) | 0.439 | 0.47 | [0.356; 0.502] | [0.267; 0.579] |
| buy_leg | 0.601 (0.6) | 0.585 (0.593) | 0.571 | 0.51 | [0.495; 0.765] | [0.427; 0.771] |
| buy_60 | 0.685 (0.673) | 0.637 (0.644) | 0.631 | 0.57 | [0.444; 0.869] | [0.41; 0.842] |
| vol_ratio | 0.932 (3.27) | 1.06 (6.16) | 1.17 | 0.43 | [0.37; 30.5] | [0.456; 103] |
| rate_ratio | 0.997 (2.53) | 1.11 (4.12) | 1.38 | 0.42 | [0.381; 22.5] | [0.51; 60] |
| vol60_ratio | 1.03 (1.07) | 1.05 (1.13) | 1.04 | 0.47 | [0.405; 2.21] | [0.318; 2.94] |
| absorb | 0.916 (0.736) | 0.739 (0.736) | 1 | 0.52 | [0.167; 1] | [0.125; 1] |
| btc_D | 0.0195 (0.0707) | -0.0014 (-0.0284) | -0.00411 | 0.63 | [-0.286; 1.03] | [-2.76; 0.529] |
| mkt_D | 0 (0.0478) | -0.00543 (0.0192) | 0 | 0.63 | [-0.356; 0.573] | [-1.25; 1.03] |
| btc_60pre | 0.114 (0.0565) | -0.0349 (-0.172) | -0.115 | 0.64 | [-0.812; 0.654] | [-2.8; 0.568] |
| mkt_60pre | -0.104 (-0.164) | -0.0118 (-0.23) | -0.135 | 0.52 | [-1.43; 0.571] | [-4.4; 0.425] |
| coin_60pre | -2.54 (-2.8) | -2.83 (-3.23) | -2.79 | 0.57 | [-8.04; -0.19] | [-7.63; -0.61] |
| coin_6h | nan (nan) | nan (nan) | nan | nan | [nan; nan] | [nan; nan] |
| below_6h_hi | 7.31 (8.56) | 7.75 (10.3) | 8.14 | 0.46 | [4.03; 16.8] | [3.18; 40.4] |
| atr5 | 1.21 (1.46) | 1.18 (1.48) | 1.19 | 0.51 | [0.89; 2.81] | [0.769; 5.5] |
| hour4 | 10.5 (10.3) | 12 (11) | 11 | 0.47 | [0; 21] | [0; 22] |

`coin_6h` is empty (the tape window starts 6 h before the entry; `below_6h_hi` covers it). `touched_L` = 0 for all a and b at D: no trade of either group touched the level before going 1,5 % against.

**At D nothing on the tape separates them** — shape (one impulse vs staircase, pullbacks), flow (taker-buy share on the approach / adverse leg / last 60 s, volume and trade rate, absorption), market (BTC, median of the cache contracts), context (fall before the entry, distance below the 6 h high, ATR, hour): all AUC 0,42–0,65. The only clear difference is **after** D: a keeps going (peak against median 59 min after the entry), b peaks median 12 min.

Time-in-trade checkpoints (`ckpt.py`; open = lot 1 not yet exited; above-D share = share of time since D at or above the D price; buy5 = taker-buy share of the last 5 min):

| checkpoint | a open n / 18 | b open n / 42 | a: now ≥ 1,5 % n | b: now ≥ 1,5 % n | a: new high in last 5 min n | b: new high in last 5 min n | a: now ≥ 1,5 % AND new high ≤ 5 min | b: same | a med above-D share | b med above-D share | a med buy5 | b med buy5 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| D+5 min | 17 | 33 | 9 | 12 | 17 | 33 | 9 | 12 | 0.42 | 0.42 | 0.55 | 0.51 |
| D+10 min | 16 | 28 | 13 | 12 | 11 | 12 | 11 | 8 | 0.67 | 0.37 | 0.57 | 0.52 |
| D+15 min | 14 | 25 | 11 | 12 | 7 | 8 | 6 | 7 | 0.71 | 0.49 | 0.48 | 0.52 |
| D+20 min | 12 | 23 | 10 | 8 | 5 | 1 | 5 | 1 | 0.68 | 0.41 | 0.49 | 0.49 |
| D+30 min | 11 | 16 | 7 | 5 | 3 | 3 | 3 | 3 | 0.72 | 0.43 | 0.45 | 0.46 |
| D+45 min | 10 | 8 | 8 | 3 | 3 | 2 | 3 | 2 | 0.76 | 0.53 | 0.51 | 0.52 |
| D+60 min | 9 | 4 | 9 | 3 | 1 | 1 | 1 | 1 | 0.82 | 0.52 | 0.52 | 0.50 |
| D+90 min | 4 | 3 | 3 | 1 | 1 | 0 | 1 | 0 | 0.62 | 0.52 | 0.56 | 0.47 |
| E+5 min | 17 | 38 | 3 | 7 | 17 | 38 | 3 | 7 | 0.30 | 0.25 | 0.59 | 0.54 |
| E+10 min | 17 | 32 | 7 | 9 | 11 | 21 | 7 | 9 | 0.57 | 0.39 | 0.56 | 0.50 |
| E+15 min | 16 | 27 | 7 | 13 | 8 | 13 | 4 | 7 | 0.62 | 0.44 | 0.51 | 0.52 |
| E+20 min | 14 | 27 | 7 | 9 | 8 | 13 | 5 | 6 | 0.44 | 0.45 | 0.52 | 0.53 |
| E+30 min | 13 | 19 | 9 | 6 | 8 | 7 | 6 | 4 | 0.67 | 0.43 | 0.52 | 0.52 |
| E+45 min | 10 | 12 | 7 | 7 | 4 | 1 | 4 | 1 | 0.78 | 0.46 | 0.44 | 0.56 |
| E+60 min | 9 | 7 | 8 | 4 | 2 | 2 | 2 | 2 | 0.80 | 0.50 | 0.48 | 0.49 |
| E+90 min | 4 | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 0.61 | 0.49 | 0.55 | 0.41 |

Extra counts (open trades): D + 20 min «now ≥ 2,5 % against»: a 5 / 12, b 1 / 23; D + 10 min: a 5 / 16, b 1 / 28; D + 10 min above-D share ≥ 0,5: a 11 / 16, b 13 / 28.

Charts (6 per group; price, L, lot 1 / lot 2, D, 4 % stop, fills; taker buy / sell $ per minute): `kb/task/TK-858/{a,b,c}-<#>-<coin>.png`. a: AKE, LIT, STG, VELVET, ZRO, BLESS; b: the 6 deepest (BSB, RED, NEIRO, BMT, SIREN, ARX); c: the 6 largest other losses.

## 4. Mechanism hypotheses (≥ 25) — for the critic, no P&L run

Support = counts from §3 (a = 18 stops, b = 42 survivors, c = 136 other losers); «no support» kept and flagged. All causal; cap 3 % per lot stays; «cut» = what it should remove, «keep» = what it must not hit.

| # | mechanism (what says the breakout above L is real / the thesis is broken) | support | causal definition | cut / keep |
|---|---|---|---|---|
| **Acceptance / time in trade** |||||
| H1 | Price that stays extended 20 min after the adverse impulse is accepted above L — false breakouts fade within ~12 min | D+20 «now ≥ 2,5 %»: a 5 / 12 open, b 1 / 23; peak time a 59 vs b 12 min (AUC 0,84, after the fact) | at D + 20 min, if lot 1 open and last trade ≥ e1 × 1,025 → close all lots | cut a that grind; keep b that already fade |
| H2 | Same at D + 10 min | a 5 / 16, b 1 / 28 | at D + 10 min, last ≥ e1 × 1,025 → close | as H1, earlier, fewer a |
| H3 | Holding above the impulse level = acceptance | D+10 above-D share ≥ 0,5: a 11 / 16, b 13 / 28 (weak) | share of time since D with trades ≥ e1 × 1,015 ≥ 0,7 over D … D + 10 min → close | cut a; risk: half of b also hold |
| H4 | A late new adverse high (after the first 20 min) = trend, not a squeeze | D+20 new high ≤ 5 min ago & ≥ 1,5 %: a 5 / 12, b 1 / 23 | first new max of the trade after entry + 20 min while ≥ e1 × 1,015 → close | cut late grinders; keep early spikes |
| H5 | A post-D base above D and its upward break = accepted range | not measured post-D (flag) | after D: ≥ 10 consecutive 1m closes within 0,4 % band above e1 × 1,015; trade > band high → close | cut a with a base; keep b that never base |
| H6 | Staircase of higher lows above the entry = buyers in control | at D higher_lows a 0 / b 0 median, AUC 0,57 — no support at D | ≥ 2 successive higher 1m swing lows above e1 × 1,01 → close | flagged |
| H7 | Untouched level + time = the market has left the level | a 0 / 18 touched (before stop), b 0 / 42 touched before D; TK-854 `tu` 90 +26 $ on s 4 | L untouched at entry + T (T 45 / 60) AND last ≥ e1 × 1,01 → close | cut a; keep b that touched late (b touch median ~40 min — risk) |
| H8 | Scratch: after a ≥ 1,5 % excursion the first return to the entry is a gift — leave flat | not measured (flag) | after D, first trade ≤ e1 with L untouched and trade age ≥ 20 min → close at e1 (limit) | cut a that revisit e1 before grinding; costs b that return to e1 and then reach L |
| H9 | Partial: halve exposure when H1 fires, keep half for the return | as H1 | at D + 20 min ≥ e1 × 1,025 → close 50 % of lot 1 (and lot 2) | halves a loss; keeps half of b |
| **Retest of L from above** |||||
| H10 | A near-miss of L (≤ 0,05 %) followed by a fast +1 % = rejection at the level by buyers | a: 1 / 18 within 0,05 % (AKE), near_L median a 0,22 vs b 0,17 % — no support | min price ≥ L and ≤ L × 1,0005, then +1 % against within 60 s → close | flagged; would cut AKE only |
| H11 | A second approach to L that fails (lower high in distance to L) then new adverse high | not measured (flag) | after D: price comes within 0,3 % of L without touching, then a trade > max since D → close | cut double-rejection; keep b that touch on the second approach |
| H12 | Touch, bounce, new adverse high above the pre-touch high = level reclaimed | `touch_hi` model: 36 stops, −21 $ vs flat 3 % | after the first touch: trade > max(entry … touch) + 0,1 % → close | model negative — flagged |
| **Order flow / absorption** |||||
| H13 | Taker buyers dominate the adverse leg = real demand | buy_leg a 0,60 vs b 0,585 (AUC 0,51) — no support | taker-buy quote share entry → D ≥ 0,65 → close at D | flagged |
| H14 | Accelerating buy flow into D = breakout, decelerating = squeeze | buy_60 a 0,685 vs b 0,637 (AUC 0,57); vol60_ratio 1,03 vs 1,05 — no support | last 60 s buy share ≥ 0,7 AND 60 s volume ≥ 1,5 × leg rate → close | flagged |
| H15 | Absorption at highs (new high on falling buy volume) = exhaustion → hold | absorb a 0,92 vs b 0,74 median (AUC 0,52) — no support | buy $ of the last minute ≤ 0,5 × max 1m buy $ of the leg at a new high → keep (no stop tightening) | flagged |
| H16 | A selling climax into the level before the entry (AKE) exhausts sellers → reversal up | AKE chart; not measured across trades (flag) | 5 min before entry taker-sell $ ≥ 3 × 60-min mean per 5 min → skip lot 2 / tighter exit 1,5 % | to measure first |
| H17 | Trade-rate collapse on the adverse leg = thin squeeze, rate surge = participation | rate_ratio a 1,00 vs b 1,11 (AUC 0,42) — no support | — | flagged |
| **Market / sector** |||||
| H18 | BTC rising into the entry makes shorts fight the tape | btc_60pre a +0,11 vs b −0,03 % (AUC 0,64) — weak | BTC 60-min return before entry ≥ +0,1 % → lot 2 off / exit at D | weak; needs a check |
| H19 | Market median up during the adverse leg = whole-market pump, not a coin squeeze | mkt_D a 0,00 vs b −0,005 (AUC 0,63) — weak | median of cache contracts entry → D ≥ +0,2 % → close at D | weak |
| H20 | BTC up ≥ 0,3 % since entry while ≥ 1 % against → close | btc_D a +0,02 vs b −0,00 median — no support | as stated | flagged |
| **Volatility regime** |||||
| H21 | Volatility expansion after entry (5m range ≥ 2 × pre-entry ATR5) = regime change | pre-entry atr5 a 1,21 vs b 1,18 (AUC 0,51); post-entry not measured (flag) | first closed 5m candle after entry with range ≥ 2 × ATR5 and close ≥ e1 × 1,01 → close | to measure |
| H22 | Dead-cat zone: entry far below the 6 h high bounces | below_6h_hi a 7,3 vs b 7,8 % — no support | — | flagged |
| H23 | Hard fall into the level (≤ −5 % in 60 min) mean-reverts up | coin_60pre a −2,5 vs b −2,8 % — no support | — | flagged |
| **Lot 2** |||||
| H24 | Lot 2 filled without a touch of L doubles the loss when the level is rejected | the only both-lot stop (AKE, −12,3 %) had lot 2 filled before a touch; lot2_by_D a 1 / 18, b 7 / 42 | lot-2 order armed only after a trade ≤ L (touch first) | cut AKE-type −6 % extra; check what it costs b |
| H25 | Lot 2 has its own, closer invalidation | no support (lot2_by_D) | lot 2 closes at L × 1,015 (≈ 1,45 % from its entry) | flagged |
| H26 | One common stop for both lots at 3 % from lot 1 (`s2`) | AKE: lot 2 stopped 9 min before lot 1 | `s2=1 s=3` | lowers the both-lot loss to ≈ 2 × 3 − 0,15 % |
| **Re-entry** |||||
| H27 | After a stop the thesis can come back — re-enter when price returns to the entry | model `_re` variants −8…−228 $ vs flat 3 % — no support | one re-entry, limit at lot entry, cap 3 % | flagged |
| H28 | Re-enter only after a fresh touch of L after the stop | not measured (flag) | after a stop, a trade ≤ L within 60 min → new entry by the base rule | to measure |
| **Liquidity / book** |||||
| H29 | Thin book above = squeeze, thick asks absorbing = short works | no book data in the tick store (aggTrades only) — not measurable now | — | flagged |

## 5. Critic shortlist S1–S8 under the 3 % cap — MODEL, prereg PS-1154 (verdict L-700)

MODEL (lib858 what-if on the tick store, `tools/p42/tk858/s_model.py`, srv `/data/p42-tk858/s/s_model.md`, `s_summary.json`, `s_trades.csv`), 429 trades, lev 3. Baseline flat 3 % per lot: A +472,68 · B +85,42 · **A+B +558,11 $** (= model.py, reconciled exactly) · F −27,88 $. Paired block bootstrap by days (10 000, seed 858), Holm over 10 cells, CI at the Holm α. **No cell passes the PS-1154 rule → no engine batch** (the rule sends only a model pass to the engine).

| cell | rule | Δ A $ | Δ B $ | Δ A+B $ | paired CI at Holm α $ | p | worst trade % | worst 3 stops % | winners cut n / $ | Δ on a (18 stops) $ | drawdown $ | events | pass |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| S1a | re-entry at e1 × 1,01 ≤ 60 min after a lot-1 stop | −75,44 | +7,48 | −67,96 | [−232,71; +68,54] | 0,228 | −13,8 | −32,2 | 0 / 0 | −136,63 | 82,34 | 14 re-entries | no |
| S1b | re-entry at e1 | +9,20 | +0,06 | +9,26 | [−5,81; +32,42] | 0,146 | −9,7 | −18,9 | 0 / 0 | 0,00 | 82,51 | 7 re-entries | no |
| S2 | S1a, only stops ≤ 15 min after entry | −23,02 | +7,48 | −15,54 | [−111,28; +53,26] | 0,690 | −9,2 | −23,0 | 0 / 0 | −45,69 | 88,58 | 6 re-entries | no |
| S3a | lot-1 stop 3 % → 2 % after 20 min | −58,38 | −21,03 | −79,40 | [−244,04; +72,40] | 0,173 | −9,2 | −17,2 | 6 / −120,28 | +78,00 | 67,57 | 35 stops | no |
| S3b | 3 % → 2 % after 30 min | −28,32 | 0,00 | −28,32 | [−141,16; +66,79] | 0,506 | −9,2 | −18,4 | 4 / −76,38 | +47,39 | 81,15 | 30 stops | no |
| S4 | 10-min base ≥ e1 × 1,01 (band 0,4 %), break of its high → close | −5,75 | 0,00 | −5,75 | [−59,00; +43,38] | 0,858 | −9,2 | −18,4 | 1 / −13,82 | +19,78 | 88,58 | 27 stops | no |
| S5 | 15 min after max against, retrace < 40 %, ≥ e1 × 1,015 → close | 0,00 | 0,00 | 0,00 | [0; 0] | 1,000 | −9,2 | −18,4 | 0 / 0 | 0,00 | 88,58 | 0 exits | no |
| S6 | skip top tercile of breakout strength (cut on A) | −130,21 | −46,76 | −176,96 | [−494,23; +163,24] | 0,142 | −9,2 | −18,4 | 82 / −481,21 | +115,20 | 76,57 | skipped 134: Σ +176,96, 82 winners, 8 base stops | no |
| S7 | skip coin ≥ +15 % from the UTC-day open | −62,18 | 0,00 | −62,18 | [−155,91; −4,50] | 0,001 | −9,2 | −18,4 | 13 / −66,94 | 0,00 | 90,77 | skipped 15: Σ +62,18, 13 winners, 0 base stops | no (worse) |
| S8 | OI +2 % since entry and ≥ e1 × 1,015 → close lot 1 | +5,87 | 0,00 | +5,87 | [0,00; +23,48] | 0,731 | −9,2 | −18,4 | 0 / 0 | 0,00 | 82,71 | 1 exit | no |

Flat 3 % reference: worst trade −9,2 %, worst 3 stops −18,4 %, 25 stops, drawdown 88,58 $ (model). Δ F 25.11–02.12: all cells within ±7,5 $.

**Why (mechanism, checked by hand — `s_diag.py`, `s_diag2.py`):**
- **S1 (re-entry):** S1a re-entered 6 of the 18 real stops (ARIA, RIF, EDGE, ON, TUT, AKE), each stopped again: −23 $ more each (AKE −68,82 $ vs −45,98). The 8 return / trail trades gain +5…+13 $ each. The double stops eat the pool. S1b (re-entry at e1) fires on 7 trades only, −2,3…+5,8 $ each: the price that comes back to e1 then exits near e1.
- **S3 (time decay):** saves +47…+78 $ on the real stops, but cuts 4–6 winners for −76…−120 $. Same trade-off as the cw stops of §2.
- **S5 never fires while the position is open.** 60 trades reach ≥ 1,5 % against, 30 have a 15-min window without a new max, only 2 pass the retrace and price test: GWEI (+90 min) and ARX (+30 min), both after the flat-3 % stop had closed the position.
- **S8:** the OI metric moves little inside a trade. Only 167 of 429 trades have a 5-min OI record while open; the median max OI change is 0,0 %; 2 trades reach +2 %, 1 while lot 1 is open (+5,87 $). Data complete: 827 files, 237 669 rows, 0 empty.
- **S6 / S7 (filters):** they remove winners, not stops. S6 skipped 134 trades: 82 winners vs 8 base stops, Σ +176,96 $. S7 skipped 15 trades: 13 winners vs 0 base stops, Σ +62,18 $, CI below zero. Breakouts of coins already up strongly are the good shorts here.

**Reading (PS-1154):** null across the board. Under the 3 % cap, stop / exit design is worth < 50 $ (best S1b +9,26 $, S8 +5,87 $, both inside noise). The cap itself costs 116 $ (engine) vs base 4 %. The lever is entry selection, not the stop. Found on these data; trial counter TK-858 = 31 + 5 + 42 + 10 = 88.

## Weak points

- n = 18 losers; 26 features × 2 groups — single AUCs of 0,6 are noise; the time-in-trade lead (H1 / H2 / H4) is found on these data and the counts are tiny (5 vs 1).
- The decision point D = +1,5 % is one choice; features at +1 % or at the peak were not tabulated causally.
- Group b mixes winners (19 of 38 big-МПУ) and small rt losses; «worked» = did not stop.
- Model fills a stop at the first crossing trade (engine within −13…+4 $); no portfolio cascade in the model (engine: same 422 signals in every line).
- Market median uses the engine 1m cache of the window (≈ 530 contracts), not the 539-contract list of В-175.
- Not checked: book / liquidity (no data), post-D range features (H5, H11, H21), selling-climax feature (H16), stop buffers other than 0,1 % of price (model) / 0,2 NATR (engine).

# TK-1125 P1a — grid phase and grid step on h6c, per coin, one month (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered, no critic record). Every number is one coin; counts of coins and of trades are counts, no $ is pooled.**
**(1) The phase of the 1-s grid is a noise of its own: shifting the grid by +250 / +500 / +750 ms moves the net of a coin by a median 2.2 pp (the band, max − min of net % over 4 phases, 57 coins), 6.5 pp on the 17 coins with ≥ 30 trades; the sign of the net changes between phases on 12 of 57 coins (3 of 17); the band is at least the mean net on 27 of 57 (7 of 17).** AGT +37 / +45 / +24 / +25 %, UAI −51 / −55 / −54 / −39 %, Q −7 / +2 / −7 / −8 %. A difference between two variants of a coin smaller than its band is not a difference.
**(2) The step is NOT invisible in the fills: trades of the base (1 s, one price, no re-entry) 1 998; gain rescaled to the 1-s time constant: 250 ms 1 085 (−46 %), 500 ms 1 479 (−26 %), 2 s 2 423 (+21 %); gain unscaled (0.05 a step): 250 ms 3 291 (+65 %), 500 ms 2 537 (+27 %), 2 s 1 592 (−20 %).** The «fills vanish as the step shrinks» claim of the critic holds with the gain rescaled (monotone: 1 085 → 1 479 → 1 998 → 2 423).
**(3) The net of a coin stays inside its band on 37 / 38 / 47 of 57 coins at 250 ms / 500 ms / 2 s (rescaled gain; 65 / 67 / 82 %), on 34 / 36 / 36 with the gain unscaled (60 / 63 / 63 %).** The null measured here — how often a pure shift of the phase falls inside the band made of the other three phases — is 120 of 171 coin × phase cases (70 %); the model of iid noise gives 81 %. So 250 / 500 ms are inside the band about as often as a phase shift is (65–67 % against 70 %), 2 s rescaled a little more (82 %), the unscaled steps less (60–63 %): the net per coin is not separated from the phase noise on most coins, and on the 17 big coins the sign of the net equals the base's on 14 / 13 / 15 (rescaled) and 9 / 13 / 14 (unscaled) of 17.
**(4) The two owner episodes** (UAI 08.11 05:20: 10 fills, −1 569 $ in the base; IRYS 23.10 23:10: 2 fills, +24 $): UAI is a loss under every phase (−1 295 … −1 569 $) and at 500 ms / 2 s (−1 350 / −1 430 $); it falls to −260 $ (3 fills) at 250 ms rescaled, to −145 $ (10 fills, a quicker centre) at 250 ms unscaled and −620 $ at 500 ms unscaled: the phase does not remove the UAI loss, a finer grid or a faster centre cuts it, by an unmeasured mechanism (not decomposed). IRYS +24 … +156 $ across phases (band 13.7 pp on 16–19 trades). Table 4.
**What this does NOT show:** that a finer step is better or worse (the net is inside the phase noise on two thirds of the coins and the fills change by half: the step is part of the entry rule — the gate is the range of the last step and the rung depth is V of the same step, so a 250-ms grid is a different entry, not the same strategy seen finer); the mechanism of the lost fills is not decomposed. The band is the range of 4 draws, it under-states the true spread of a coin (the expected range of 4 normal draws is about 2.1 σ).

Owner words: «по калману и шагу сказать нечего кроме того что не великоват ли шаг» · «от секунды до секунды это что значит? почему не по ивентам?» · «супер быстро?» · «причем тут 9 месяцев если я говорил вообще про один?»
Thesis (brief): the grid phase sets the per-coin noise band, and the 1-s grid step is not on an edge: 250 ms / 500 ms / 2 s stay inside that band on most coins. Reading (my reasoning, not a verdict, the critic has not seen it): the first half holds by count; the second half holds as a share of coins (65–82 %) but not as «nothing changes»: the fills change by −46 % … +21 % and the share is no higher than a phase shift's own 70 %.
Spec: the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md` (d29824acf), section 7, runs 2 and 7; section 2.2.

## 1. What was run

- **Base = h6c** (`wick_h6.S13`: rung j × V₁₀ beyond the 10-s extreme, j = 0.5 … 16, 10 rungs a side, the coin's OWN floor, gate = range of the last step ≥ 1.5 σ, exit = a maker limit at the live Kalman centre re-pegged every step, 500 $, 4 ms, maker entries only) on **every armed window of the month** (71 coins, 1 835 windows: the 5 713 stored + the 5 976 the base rule did not keep, as K1 / E1, those overlapping 14.10 00:00 – 14.11 00:00 UTC; a fill belongs to the month by its entry instant). **One order per price** (a rung is not filled on the entry price of a same-side position still open, the coin's earlier windows included) and **no re-entry** (a rung fills at most once per window; after its exit it is not armed again). No cap, no stand-aside, no target guard (h6c has the own floor, so the guard refused 0 fills in N1).
- **Phase:** the origin of the grid shifted, w0 + 0 / 250 / 500 / 750 ms, step 1 s, gain 0.05.
- **Step:** 250 / 500 / 1 000 / 2 000 ms. Per-step quantities are measured on the step: the gate range (range of the last step), V₁₀ (the largest one-step range in the last 10 s), the centre and the level re-decided every step, the live-centre target re-pegged every step. Kept in seconds: the 10-s window of the extreme, σ's history 1 800 s, its 300-s warm-up, its 10-s recomputation, the 4-σ clip, the 2-bps σ floor, the latency 4 ms.
- **Gain:** *rescaled* = 1 − 0.95^(step / 1 000 ms): 0.0127 (250), 0.0253 (500), 0.05 (1 000), 0.0975 (2 000), i.e. the same ≈ 20-s memory; *unscaled* = 0.05 a step (memory 5 s at 250 ms, 40 s at 2 s). At 1 s the two are one number.
- **References at 1 s / phase +0:** `ref-h6c-all-machines4` = `wick_burst_kernel.machines4` as K1 (re-entry, no guard) and `ref-one-price-reentry` (one price, re-entry allowed). **Reconcile: 2 717 of 2 717 fills of h6c-all (K1) identical in price, exit time and net** (`reconcile.csv`). The one-price guard removes 0 of the 2 717 (maker entries only); the no-re-entry rule removes 719 (26 %): 2 717 → 1 998.
- Metric set of the owner's rule of 18.12 (`wick_p1a_metrics.py`): capital = the coin's max concurrent positions (both sides, across windows) × 500 $; net %, gross profit % / gross loss %, max drawdown % (realised equity in the order of exits, peak to trough), Sharpe (daily returns of the equity per UTC day of the exit, zero days included, mean / std × √365), best / worst trade % (of one 500-$ position), max losses in a row, win rate %, MFE / MAE % (median, and worst = the lowest MFE / the most negative MAE; from the exit order's arrival to the exit), `$` last. Full set per coin and per variant: `tables-by-variant.md`, `metrics-by-coin-variant.csv`.
- **Band** = max − min of net % over the four phases (`noise-band.csv`, columns `band_pp`, `band_usd`, `net_pct_*`, `trades_*`). **Inside** = |net % of the variant − net % of the base (1 s, +0)| ≤ the band of the coin (`band-marks.csv`, also `in_phase_range` = between the lowest and the highest phase). A variant with no trade on a coin has net 0.

## 2. The noise band per coin (the 17 coins with ≥ 30 base trades and a band > 0; all 57 coins: `tables.md` section 1, `noise-band.csv`)

Trades and net % of the capital (max concurrent × 500 $ of that run) per phase; band = max − min of net %, in percentage points; band $ = max − min of net $ (the last two columns are the $ of the band and the capital).

| coin | trades +0 | +250 | +500 | +750 | net % +0 | +250 | +500 | +750 | band pp | band $ | capital $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | 109 | 96 | 99 | 102 | +37.25 | +45.40 | +24.35 | +25.06 | 21.05 | 283 | 3500 |
| UAIUSDT | 83 | 87 | 89 | 73 | -51.21 | -54.78 | -54.40 | -39.41 | 15.37 | 966 | 5000 |
| LYNUSDT | 42 | 38 | 49 | 50 | -16.94 | -2.62 | -11.57 | -9.50 | 14.32 | 345 | 3500 |
| BULLAUSDT | 115 | 140 | 130 | 133 | +17.29 | +9.90 | +7.11 | +17.03 | 10.18 | 392 | 3500 |
| QUSDT | 233 | 228 | 246 | 238 | -7.41 | +1.75 | -6.94 | -7.50 | 9.25 | 370 | 4000 |
| THEUSDT | 39 | 45 | 48 | 38 | +3.02 | +1.10 | +7.40 | +10.00 | 8.90 | 178 | 2000 |
| IDOLUSDT | 359 | 384 | 381 | 370 | +0.92 | +2.38 | +8.26 | +6.79 | 7.34 | 289 | 4500 |
| PTBUSDT | 38 | 36 | 42 | 41 | -10.85 | -15.47 | -9.86 | -8.32 | 7.15 | 179 | 2500 |
| SIRENUSDT | 57 | 69 | 59 | 63 | -9.26 | -10.10 | -6.13 | -3.60 | 6.51 | 361 | 5000 |
| EVAAUSDT | 44 | 41 | 45 | 46 | +9.91 | +5.98 | +3.92 | +4.74 | 5.99 | 54 | 2500 |
| BTRUSDT | 66 | 62 | 56 | 52 | +1.44 | +6.97 | +2.84 | +4.67 | 5.54 | 111 | 2000 |
| ARIAUSDT | 90 | 93 | 100 | 98 | +2.22 | +2.40 | -0.52 | +4.48 | 5.00 | 180 | 4500 |
| AKEUSDT | 65 | 66 | 68 | 66 | +8.42 | +7.29 | +9.62 | +4.97 | 4.64 | 90 | 4000 |
| AINUSDT | 168 | 159 | 178 | 167 | +15.79 | +14.92 | +14.60 | +13.17 | 2.62 | 87 | 4500 |
| TAUSDT | 35 | 27 | 36 | 48 | +3.12 | +5.12 | +5.54 | +4.86 | 2.42 | 77 | 3500 |
| PARTIUSDT | 47 | 47 | 50 | 49 | +8.07 | +6.54 | +6.21 | +7.80 | 1.85 | 34 | 4000 |
| CYBERUSDT | 34 | 37 | 43 | 26 | -0.14 | +0.41 | +0.01 | -0.02 | 0.55 | 19 | 3500 |

## 3. Every variant against the band

Coins = the 57 coins that traded in at least one phase; «big» = 17 coins with ≥ 30 base trades and band > 0. Inside = |net % − base net %| ≤ the coin's band (the three other phases are inside by construction: the band is their range). The leave-one-out row is the null measured on this data: how often a phase that is only a shift of the grid falls inside the band made of the other three phases (120 of 171 cases = 70 %; the same on the big coins 35 of 51 = 69 %). MODEL: one more draw of iid noise falls inside the range of four draws in 81 % of the cases. Net % above / below the base: coin counts. Last column: the median of trades / base trades over the coins with ≥ 10 base trades. Trades total is a count, not money.

| variant | gain a step | coins with trades | trades (count) | inside | outside | inside (big) | outside (big) | net % above base | below | median trades / base |
|---|---|---|---|---|---|---|---|---|---|---|
| step1000-phase+0 | 0.0500 | 56 | 1998 | 57 | 0 | 17 | 0 | 0 | 0 | 1.00 |
| step1000-phase+250 | 0.0500 | 54 | 2073 | 57 | 0 | 17 | 0 | 24 | 31 | 1.01 |
| step1000-phase+500 | 0.0500 | 54 | 2105 | 57 | 0 | 17 | 0 | 29 | 27 | 1.06 |
| step1000-phase+750 | 0.0500 | 53 | 2042 | 57 | 0 | 17 | 0 | 29 | 28 | 1.04 |
| step250-scaled | 0.0127 | 49 | 1085 | 37 | 20 | 11 | 6 | 25 | 32 | 0.57 |
| step500-scaled | 0.0253 | 55 | 1479 | 38 | 19 | 11 | 6 | 23 | 30 | 0.76 |
| step2000-scaled | 0.0975 | 55 | 2423 | 47 | 10 | 14 | 3 | 39 | 18 | 1.20 |
| step250-unscaled | 0.0500 | 62 | 3291 | 34 | 23 | 10 | 7 | 22 | 35 | 1.59 |
| step500-unscaled | 0.0500 | 58 | 2537 | 36 | 21 | 9 | 8 | 23 | 33 | 1.32 |
| step2000-unscaled | 0.0500 | 52 | 1592 | 36 | 21 | 11 | 6 | 34 | 23 | 0.75 |
| ref-one-price-reentry | 0.0500 | 56 | 2717 | 54 | 3 | 15 | 2 | 21 | 6 | 1.13 |
| ref-h6c-all-machines4 | – | 56 | 2717 | 54 | 3 | 15 | 2 | 21 | 6 | 1.13 |
| phase leave-one-out (null: a phase against the band of the other three; coin × phase cases) | 0.0500 | – | – | 120 | 51 | 35 | 16 | 82 | 86 | – |

## 4. Per coin, the step variants in / out of the band (the same 17 coins; all coins: `tables.md` section 3, `band-marks.csv`)

| coin | band pp | base net % | step250-scaled | step500-scaled | step2000-scaled | step250-unscaled | step500-unscaled | step2000-unscaled |
|---|---|---|---|---|---|---|---|---|
| AGTUSDT | 21.05 | +37.25 | +23.22 in (72) | +30.26 in (82) | +41.72 in (118) | +22.96 in (197) | +31.07 in (144) | +29.95 in (77) |
| UAIUSDT | 15.37 | -51.21 | -24.99 **out** (55) | -42.49 in (73) | -50.43 in (87) | -22.97 **out** (121) | -32.05 **out** (98) | -49.89 in (74) |
| LYNUSDT | 14.32 | -16.94 | -5.95 in (23) | +0.06 **out** (35) | -11.26 in (52) | +1.32 **out** (69) | -3.55 in (63) | -7.57 in (31) |
| BULLAUSDT | 10.18 | +17.29 | +9.14 in (69) | +13.93 in (99) | +22.77 in (135) | +8.89 in (174) | +7.23 in (145) | +28.15 **out** (101) |
| QUSDT | 9.25 | -7.41 | -1.81 in (145) | +4.26 **out** (172) | -6.99 in (247) | +1.11 in (323) | +4.81 **out** (260) | +5.07 **out** (180) |
| THEUSDT | 8.90 | +3.02 | +0.67 in (16) | +4.95 in (36) | +1.60 in (43) | +1.86 in (63) | +4.31 in (55) | +2.81 in (22) |
| IDOLUSDT | 7.34 | +0.92 | +1.09 in (149) | +6.59 in (205) | +5.05 in (477) | +3.60 in (509) | +7.32 in (415) | +1.03 in (332) |
| PTBUSDT | 7.15 | -10.85 | -6.96 in (15) | -8.79 in (22) | -6.01 in (46) | +3.43 **out** (53) | -3.82 in (43) | -11.47 in (21) |
| SIRENUSDT | 6.51 | -9.26 | +1.45 **out** (35) | -5.12 in (44) | -7.93 in (66) | +0.99 **out** (96) | -1.43 **out** (68) | +2.80 **out** (41) |
| EVAAUSDT | 5.99 | +9.91 | +1.28 **out** (17) | +0.27 **out** (25) | +9.26 in (57) | +7.93 in (90) | +0.42 **out** (59) | +3.96 in (24) |
| BTRUSDT | 5.54 | +1.44 | +2.74 in (34) | -0.57 in (45) | +3.53 in (94) | +1.66 in (86) | -0.82 in (74) | +7.34 **out** (53) |
| ARIAUSDT | 5.00 | +2.22 | +0.17 in (55) | -1.47 in (79) | -1.44 in (126) | -0.66 in (125) | -3.51 **out** (111) | +2.28 in (78) |
| AKEUSDT | 4.64 | +8.42 | +2.36 **out** (35) | +9.67 in (57) | +10.13 in (72) | +8.30 in (121) | +10.97 in (76) | +3.35 **out** (49) |
| AINUSDT | 2.62 | +15.79 | +13.09 **out** (92) | +7.22 **out** (145) | +20.50 **out** (180) | +13.05 **out** (267) | +5.29 **out** (231) | +17.04 in (128) |
| TAUSDT | 2.42 | +3.12 | -3.20 **out** (18) | +0.43 **out** (14) | +0.13 **out** (47) | -1.65 **out** (66) | -1.47 **out** (46) | +2.99 in (26) |
| PARTIUSDT | 1.85 | +8.07 | +7.40 in (29) | +5.26 **out** (41) | +6.57 in (56) | -1.51 **out** (90) | +2.31 **out** (60) | +9.74 in (34) |
| CYBERUSDT | 0.55 | -0.14 | +0.27 in (30) | -0.39 in (30) | +1.03 **out** (60) | +0.03 in (52) | -0.46 in (37) | +1.26 **out** (41) |

## 5. The two owner episodes under every variant

| variant | IRYS 23.10 23:10 fills | net % | worst trade % | $ | UAI 08.11 05:20 fills | net % | worst trade % | $ |
|---|---|---|---|---|---|---|---|---|
| step1000-phase+0 | 2 | +4.89 | -8.26 | +24 | 10 | -31.38 | -33.52 | -1569 |
| step1000-phase+250 | 2 | +15.10 | +11.34 | +151 | 10 | -29.35 | -34.34 | -1468 |
| step1000-phase+500 | 2 | +14.84 | +11.08 | +148 | 10 | -30.81 | -33.44 | -1540 |
| step1000-phase+750 | 2 | +15.55 | +13.54 | +156 | 8 | -32.38 | -33.52 | -1295 |
| step250-scaled | 2 | +15.17 | +12.98 | +152 | 3 | -17.34 | -17.87 | -260 |
| step500-scaled | 2 | +15.37 | +13.15 | +154 | 10 | -27.00 | -28.29 | -1350 |
| step2000-scaled | 2 | +13.49 | +12.05 | +135 | 9 | -31.78 | -33.72 | -1430 |
| step250-unscaled | 3 | +11.72 | +1.53 | +59 | 10 | -2.90 | -6.40 | -145 |
| step500-unscaled | 3 | +26.46 | +0.93 | +132 | 10 | -12.40 | -13.94 | -620 |
| step2000-unscaled | 2 | +19.32 | +17.65 | +193 | 8 | -32.93 | -33.86 | -1317 |
| ref-one-price-reentry | 5 | +14.83 | -8.26 | +148 | 10 | -31.38 | -33.52 | -1569 |
| ref-h6c-all-machines4 | 5 | +14.83 | -8.26 | +148 | 10 | -31.38 | -33.52 | -1569 |

The IRYS 23.10 23:10 picture the owner pointed at is the no-floor layer h6n (N1 README), not h6c: with the own floor the episode has 5 fills +148 $ under machines4 and 2 fills under no re-entry.

## 6. Checks, deviations, what was not checked

- Reconcile 2 717 / 2 717 identical (above). Tests `test_wick_p1a.py`: 8 passed on srv (grid filter = `coin_fit.grid_filter` at 1 s; kernel with the guard off and re-entry on = `machines_n1` gm 0, with the guard = gm 8, fill by fill; no re-entry = the first fill of each rung; no two same-side positions share a price; the ledger of an earlier window blocks its price; rescaled gain keeps the 1-s time constant; burst features at 10 steps; the metric set against a hand count).
- Month = entries 14.10 00:00 – 14.11 00:00 UTC as every K8 / N1 / E1 table; times shown GMT+4. The brief's «Month 14.10–13.11; times in GMT+4» was read as the display clock; with the month cut in GMT+4 it would move 4 h at each end. Sharpe days are UTC days.
- STEP is a compile-time constant of every kernel: one process per step, one numba cache dir per step (`/data/tk1125/numba-p1a-<step>`), every module's STEP asserted at the start of every coin job. Step 1 000 is proven by the reconcile; the other steps are not reconciled to anything (no reference exists), only the code path is the same.
- The totals 1 479 + 2 537 and 2 423 + 1 592 are both 4 016: the fill sets differ (1 479 ≠ 1 592 …), the equality of the sums is a coincidence.
- NOT checked: the band is made of 4 phases (more phases, e.g. every 125 ms, would tighten it); the gate on the 1-s range kept at a fine step (to split «finer grid» from «different entry gate»); an event-driven grid («по ивентам»); a registered protocol; the critic. The P1b executor and E1 were not touched.
- Run: `run_wick_p1a.sh` on srv, 2 processes (a quarter of the cores), nice 19, one step after the other: wall 549 + 514 + 398 + 284 = 1 745 s (+ agg 12 s) for 10 variants and 2 references, srv load 4–10 from E1 / P1b. Base for comparison 490 s for 23 variants on 6 shards = 128 core-s a variant; here 349 core-s a variant. Slow: each variant has its own grid (filter, features, kernel per window; N1 shared one grid), the numba compile of every step ×2 workers, a loaded srv.

## State and Next

State: code, tests, run and tables done; the card `kb/task/TK-1125.md` is NOT edited (another executor holds it); run dir on srv `/data/tk1125/wick-p1a` (`run-step{250,500,1000,2000}.npz`, fills of every variant), code `/data/tk1125/code-p1a`.
Next: (1) P1b reads `noise-band.csv` (per coin `band_pp` in pp of net %, `band_usd`; 57 coins; below ~10 trades a band is lumpy — `trades_*` columns). (2) The critic reads this record. (3) Offers, one line each: the band from 8 phases (every 125 ms); the 250-ms grid with the gate kept on the 1-s range; the event-driven grid. (4) E1 can take `step1000-phase+0` fills as the base reconciliation (identical to its recon by construction).

Files: `noise-band.csv`, `band-marks.csv`, `band-leave-one-out.csv`, `metrics-by-coin-variant.csv`, `trades-by-variant.csv`, `episodes.csv`, `reconcile.csv`, `tables.md`, `tables-by-variant.md`; code `tools/p42/tk1125/wick_p1a.py`, `wick_p1a_kernel.py`, `wick_p1a_metrics.py`, `wick_p1a_agg.py`, `run_wick_p1a.sh`, `test_wick_p1a.py`.

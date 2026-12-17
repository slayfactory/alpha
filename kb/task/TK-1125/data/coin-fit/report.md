# TK-1125 per-coin walk-forward fit on the wick bursts (seen data 12.12.2025 – 13.11.2026, Binance futures, descriptive, nothing registered)

Money in $ of 500 $ positions, fees included (maker 1.4 / taker 3.5 bps a leg), latency 4 ms, no queue (a print at the level is not a fill). Labels: измерено on the tape of srv. The windows are chosen by the outcome (a burst happens in them) — an upper bound; the controls are the same clock hours on days without an event.

## 1. Scope

- Bursts in the catalogue: 3574 on 377 coins; windows simulated: 5195 (kind 0 = burst windows 2980, kind 1 = controls 2215), 6 variants each, trades 131937.
- Traded burst windows (≥ 5 earlier bursts known, ≥ 3 evaluation windows, tape complete): **2192** on **145** coins. Not traded: no ladder (< 2 earlier) 325, < 5 earlier known 440, tape gap / short 0, < 3 evaluation windows 23.
- Overlapping windows of one coin: entries of a window start at the end of the coin's previous window (no position counted twice): 192 of 2655 simulated burst windows were trimmed, on average 74 % of their span; 7 lay wholly inside the previous window (zero new entries).
- Controls (the same fit, the same clock hours on another day without an event): 2172 windows on 143 coins.

## 2. The headline sums (not a pooled per-fill average; the per-coin table is section 3)

- Fit by the last 8 earlier windows  burst windows: **-7 155 $** on 6 856 fills  1175 windows traded and 1017 stood aside (best earlier sum ≤ 0); 2 594 fills ended by the 600-s time-out. By traded window (turbo-critic count, `critic-reading.txt` D): 766 won +35 564 $ · 240 small −2 603 $ · 169 tails −40 115 $, all 169 with a time-out. The coin count (46 up / 56 down) is not a selection (owner: «46 монет не могут быть выборкой»).
- Shared ladder  the same bursts (resting  f = 1  one ladder for all coins): -38 834 $ on 13 115 fills. Class rule (A → resting  C → virtual f .5  B aside): -30 340 $. The best variant forced even when its earlier sum is ≤ 0: -30 000 $.
- Controls with the same fit: 501 $ on 807 fills in 2172 windows (977 stood aside); per window 0.2 $ against -3.3 $ in the burst windows.
- Queue-free diagnostic (a print AT the level counts as a fill  v5): 13 467 fills / -30 933 $ against 13 148 fills / -31 407 $ for the strict print-through rule (v0) on the same windows.

- Position level of the fit (burst windows): 6856 positions; wins 5056 · 46 864 $; minuses 1800 · -54 018 $  of them 600-s time-outs 2594 · -47 203 $; NET -7 155 $; the three best positions 395 $  the three worst -876 $; the three best coins 4 331 $  the three worst -5 266 $.

By rung, by side, by exit (fit, burst windows):

| rung | fills | usd | timeouts |
|---|---|---|---|
| 1 of 5 (quantile 15 %) | 2579 | -5 249 | 889 |
| 2 of 5 (quantile 30 %) | 1703 | -2 114 | 640 |
| 3 of 5 (quantile 50 %) | 1191 | -1 069 | 477 |
| 4 of 5 (quantile 70 %) | 828 | 520 | 351 |
| 5 of 5 (quantile 85 %) | 555 | 757 | 237 |

| side | fills | usd |
|---|---|---|
| long (buy under) | 3153 | 833 |
| short (sell over) | 3703 | -7 988 |

| exit | fills | usd |
|---|---|---|
| maker at the target | 3997 | 37 733 |
| taker at arming | 265 | 2 315 |
| time-out 600 s | 2594 | -47 203 |
| end of tape | 0 | 0 |

By month (fit, burst windows):

| month | bursts | fills | usd | shared |
|---|---|---|---|---|
| 2025-12 | 4 | 8 | 27 | 210 |
| 2026-01 | 51 | 190 | 297 | -441 |
| 2026-02 | 50 | 184 | -287 | -78 |
| 2026-03 | 139 | 441 | -717 | -2 017 |
| 2026-04 | 239 | 940 | 630 | -5 829 |
| 2026-05 | 238 | 740 | -3 810 | -6 955 |
| 2026-06 | 271 | 849 | 1 262 | -178 |
| 2026-07 | 248 | 854 | 39 | -6 636 |
| 2026-08 | 261 | 972 | 243 | -4 795 |
| 2026-09 | 287 | 649 | -2 576 | -14 724 |
| 2026-10 | 284 | 760 | -1 695 | 4 923 |
| 2026-11 | 120 | 269 | -568 | -2 315 |

## 3. Per coin (145 coins; up 46, down 56, flat 43; the fit above the shared ladder on 91, below on 54)

| coin | bursts | aside | resting | virtual | fills | $ fit | $ burst side | $ shared | $ class rule | ctl n | $ ctl | A % | B % | C % | class hits | of | t½ med s | depth % med |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| HUSDT | 30 | 0 | 26 | 4 | 164.0 | 1 960.1 | 1 889.2 | 1 649.7 | 1 414.8 | 30 | -12.4 | 41.2 | 0.0 | 58.8 | 17 | 30 | 0.0 | 4.4 |
| LABUSDT | 41 | 10 | 21 | 10 | 201.0 | 1 333.2 | 1 361.2 | -480.5 | 436.8 | 41 | 66.7 | 15.9 | 2.3 | 81.8 | 34 | 40 | 3.2 | 6.1 |
| FHEUSDT | 21 | 0 | 21 | 0 | 130.0 | 1 037.3 | 909.8 | 995.9 | 543.6 | 21 | 16.4 | 41.7 | 4.2 | 54.2 | 5 | 20 | 0.0 | 4.5 |
| ZEREBROUSDT | 32 | 7 | 18 | 7 | 91.0 | 886.0 | 729.4 | 869.5 | 978.2 | 32 | 11.8 | 41.7 | 5.6 | 52.8 | 17 | 32 | 0.0 | 4.3 |
| SIRENUSDT | 46 | 11 | 33 | 2 | 257.0 | 791.2 | 803.0 | 177.3 | 111.5 | 46 | -60.4 | 6.1 | 2.0 | 91.8 | 40 | 44 | 2.1 | 4.1 |
| PTBUSDT | 32 | 15 | 11 | 6 | 84.0 | 725.3 | 714.4 | -704.6 | 62.6 | 27 | 7.4 | 21.9 | 6.2 | 71.9 | 19 | 30 | 1.9 | 4.2 |
| SKYAIUSDT | 32 | 0 | 18 | 14 | 306.0 | 693.6 | 397.0 | 333.1 | 677.7 | 32 | -266.9 | 18.9 | 2.7 | 78.4 | 24 | 32 | 2.1 | 4.3 |
| VANRYUSDT | 3 | 0 | 0 | 3 | 39.0 | 512.3 | 514.3 | 567.4 | 602.2 | 1 | -2.3 | 16.7 | 0.0 | 83.3 | 0 | 2 | 0.0 | 8.8 |
| NFPUSDT | 14 | 0 | 11 | 3 | 78.0 | 489.3 | 280.2 | 131.9 | 299.2 | 9 | 20.2 | 31.2 | 0.0 | 68.8 | 8 | 12 | 0.1 | 3.5 |
| BRUSDT | 50 | 8 | 36 | 6 | 198.0 | 460.0 | 740.0 | 436.0 | 52.6 | 50 | 27.7 | 23.6 | 5.5 | 70.9 | 36 | 50 | 0.1 | 4.8 |
| TRADOORUSDT | 31 | 3 | 19 | 9 | 204.0 | 393.2 | 345.7 | -122.6 | 651.9 | 28 | 79.0 | 14.3 | 2.9 | 82.9 | 27 | 31 | 1.5 | 4.5 |
| MYXUSDT | 27 | 8 | 13 | 6 | 98.0 | 315.9 | 453.1 | 165.9 | 296.0 | 27 | 43.3 | 48.4 | 6.5 | 45.2 | 12 | 26 | 0.0 | 3.4 |
| COAIUSDT | 11 | 0 | 11 | 0 | 51.0 | 313.6 | 302.0 | 184.5 | 128.7 | 11 | 1.5 | 35.7 | 0.0 | 64.3 | 6 | 11 | 0.0 | 3.5 |
| IRYSUSDT | 17 | 0 | 17 | 0 | 42.0 | 306.4 | 293.7 | 402.1 | 418.5 | 15 | 0.0 | 47.6 | 0.0 | 52.4 | 8 | 17 | 0.0 | 3.5 |
| HMSTRUSDT | 3 | 0 | 3 | 0 | 25.0 | 304.7 | 246.9 | 377.5 | 164.0 | 3 | 0.0 | 33.3 | 0.0 | 66.7 | 2 | 3 | 3.2 | 3.6 |
| 币安人生USDT | 22 | 11 | 11 | 0 | 61.0 | 299.9 | 262.5 | 26.6 | -64.3 | 22 | 7.6 | 42.3 | 7.7 | 50.0 | 9 | 22 | 0.0 | 4.7 |
| JCTUSDT | 33 | 9 | 20 | 4 | 91.0 | 289.0 | 183.2 | 84.8 | -3.8 | 33 | 32.4 | 25.7 | 8.6 | 65.7 | 21 | 31 | 0.1 | 3.9 |
| DEXEUSDT | 12 | 8 | 3 | 1 | 33.0 | 277.5 | 301.1 | 462.4 | 221.4 | 12 | 24.5 | 0.0 | 13.3 | 86.7 | 11 | 11 | 6.0 | 5.2 |
| PIPPINUSDT | 25 | 12 | 12 | 1 | 89.0 | 276.5 | 170.2 | -97.0 | -122.4 | 25 | 52.5 | 11.1 | 0.0 | 88.9 | 19 | 23 | 0.6 | 3.9 |
| BANKUSDT | 9 | 0 | 3 | 6 | 35.0 | 243.0 | 240.2 | 216.9 | 141.4 | 9 | 79.9 | 7.7 | 0.0 | 92.3 | 8 | 9 | 0.3 | 3.3 |
| TRUTHUSDT | 11 | 0 | 3 | 8 | 66.0 | 212.9 | 312.6 | 155.4 | 244.7 | 11 | 0.6 | 80.0 | 0.0 | 20.0 | 9 | 11 | 0.0 | 3.1 |
| ONEUSDT | 6 | 1 | 5 | 0 | 38.0 | 197.7 | 196.7 | 514.3 | 457.7 | 6 | 0.0 | 33.3 | 0.0 | 66.7 | 4 | 6 | 1.7 | 5.8 |
| SCRTUSDT | 1 | 0 | 1 | 0 | 10.0 | 190.2 | 190.2 | -69.1 | 160.3 | 0 | 0.0 | 0.0 | 0.0 | 100.0 | 0 | 1 | 0.0 | 14.9 |
| SYNUSDT | 17 | 10 | 7 | 0 | 60.0 | 189.9 | 178.0 | -210.1 | -33.7 | 17 | -23.0 | 31.8 | 4.5 | 63.6 | 10 | 17 | 0.0 | 4.7 |
| ESPORTSUSDT | 54 | 7 | 28 | 19 | 202.0 | 155.6 | -19.1 | 341.7 | 488.9 | 54 | -65.4 | 19.0 | 3.4 | 77.6 | 42 | 54 | 0.2 | 4.5 |
| UBUSDT | 10 | 6 | 4 | 0 | 27.0 | 136.2 | 123.0 | 160.7 | 85.1 | 10 | -10.5 | 23.1 | 0.0 | 76.9 | 8 | 10 | 2.5 | 3.4 |
| RESOLVUSDT | 6 | 0 | 2 | 4 | 28.0 | 125.2 | 122.1 | 144.9 | 156.2 | 6 | 6.4 | 30.0 | 0.0 | 70.0 | 4 | 6 | 1.1 | 4.1 |
| BARDUSDT | 7 | 4 | 3 | 0 | 23.0 | 108.9 | 100.8 | 101.5 | 123.4 | 7 | -2.8 | 18.2 | 9.1 | 72.7 | 5 | 7 | 0.0 | 7.2 |
| 4USDT | 28 | 7 | 21 | 0 | 99.0 | 99.3 | -69.4 | -198.7 | 42.4 | 28 | 9.1 | 37.5 | 0.0 | 62.5 | 18 | 28 | 0.2 | 3.7 |
| USELESSUSDT | 6 | 0 | 6 | 0 | 17.0 | 94.3 | 94.3 | 74.0 | 63.9 | 6 | 0.0 | 10.0 | 0.0 | 90.0 | 5 | 6 | 0.0 | 3.8 |
| DUSKUSDT | 3 | 0 | 3 | 0 | 19.0 | 84.2 | 86.3 | -65.5 | 22.9 | 3 | 0.0 | 57.1 | 14.3 | 28.6 | 0 | 3 | 43.3 | 6.3 |
| TOWNSUSDT | 9 | 7 | 2 | 0 | 17.0 | 74.9 | -22.1 | 270.7 | 63.6 | 9 | -3.4 | 16.7 | 0.0 | 83.3 | 8 | 9 | 4.6 | 4.8 |
| BLESSUSDT | 14 | 6 | 6 | 2 | 37.0 | 65.5 | 57.8 | 30.5 | 49.9 | 14 | 5.2 | 29.4 | 0.0 | 70.6 | 9 | 14 | 2.7 | 3.2 |
| ZILUSDT | 2 | 0 | 2 | 0 | 12.0 | 60.3 | 40.2 | 75.7 | 53.8 | 2 | -3.1 | 50.0 | 0.0 | 50.0 | 1 | 2 | 7.2 | 4.3 |
| ICNTUSDT | 4 | 1 | 1 | 2 | 25.0 | 58.3 | 131.1 | 59.2 | 69.2 | 4 | 12.0 | 50.0 | 0.0 | 50.0 | 2 | 4 | 0.4 | 3.9 |
| ACTUSDT | 1 | 0 | 1 | 0 | 7.0 | 50.3 | 22.4 | 14.0 | 16.7 | 1 | 0.0 | 20.0 | 0.0 | 80.0 | 0 | 1 | 0.0 | 4.1 |
| AVAAIUSDT | 13 | 9 | 4 | 0 | 12.0 | 43.9 | 36.8 | 36.7 | -19.5 | 12 | 0.3 | 17.6 | 5.9 | 76.5 | 11 | 13 | 0.1 | 3.6 |
| LSKUSDT | 2 | 0 | 0 | 2 | 7.0 | 41.1 | 41.1 | 56.1 | 22.2 | 2 | 0.0 | 33.3 | 0.0 | 66.7 | 0 | 2 | 0.0 | 2.3 |
| GIGGLEUSDT | 1 | 0 | 1 | 0 | 3.0 | 32.4 | 32.4 | 38.3 | 23.1 | 1 | 0.0 | 40.0 | 0.0 | 60.0 | 1 | 1 | 0.0 | 4.9 |
| TLMUSDT | 5 | 0 | 5 | 0 | 37.0 | 28.8 | -48.7 | 107.1 | 54.5 | 5 | 3.1 | 22.2 | 11.1 | 66.7 | 2 | 5 | 0.0 | 3.2 |
| LIGHTUSDT | 11 | 9 | 1 | 1 | 7.0 | 19.6 | 19.6 | -1 377.0 | -339.3 | 11 | 0.0 | 14.3 | 7.1 | 78.6 | 6 | 10 | 12.0 | 10.0 |
| AERGOUSDT | 1 | 0 | 0 | 1 | 1.0 | 10.3 | 10.3 | 15.5 | 5.4 | 1 | 0.0 | 0.0 | 0.0 | 100.0 | 1 | 1 | 5.3 | 3.0 |
| RIFUSDT | 3 | 0 | 3 | 0 | 1.0 | 9.3 | 9.3 | 40.3 | 1.5 | 3 | 6.7 | 28.6 | 0.0 | 71.4 | 3 | 3 | 1.4 | 1.9 |
| JELLYJELLYUSDT | 11 | 0 | 8 | 3 | 54.0 | 8.1 | -43.9 | -60.7 | -45.0 | 11 | 17.3 | 40.0 | 6.7 | 53.3 | 4 | 11 | 0.0 | 3.4 |
| GRASSUSDT | 2 | 0 | 0 | 2 | 4.0 | 6.3 | 6.3 | 32.5 | 1.1 | 2 | 0.0 | 16.7 | 0.0 | 83.3 | 1 | 2 | 0.3 | 2.9 |
| SCRUSDT | 1 | 0 | 0 | 1 | 1.0 | 0.4 | 0.4 | 0.0 | 8.3 | 1 | -2.7 | 60.0 | 0.0 | 40.0 | 0 | 1 | 0.3 | 1.8 |
| AGLDUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | 18.8 | 5.8 | 0 | 0.0 | 0.0 | 20.0 | 80.0 | 1 | 1 | 11.5 | 4.4 |
| ACEUSDT | 4 | 4 | 0 | 0 | 0.0 | 0.0 | 0.0 | 77.8 | -213.1 | 4 | 0.0 | 12.5 | 0.0 | 87.5 | 3 | 4 | 0.0 | 5.7 |
| ALCHUSDT | 9 | 9 | 0 | 0 | 0.0 | 0.0 | 0.0 | -1 382.8 | -1 462.0 | 9 | 0.0 | 41.7 | 25.0 | 33.3 | 2 | 8 | 49.7 | 8.8 |
| YBUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | -38.3 | -15.6 | 1 | 0.0 | 60.0 | 0.0 | 40.0 | 0 | 1 | 0.2 | 3.3 |
| XANUSDT | 7 | 7 | 0 | 0 | 0.0 | 0.0 | 0.0 | -58.1 | -35.9 | 8 | 0.0 | 22.2 | 0.0 | 77.8 | 4 | 7 | 0.0 | 2.7 |
| VTHOUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | 107.4 | 55.4 | 3 | 0.0 | 0.0 | 0.0 | 100.0 | 2 | 2 | 9.3 | 4.4 |
| SOLVUSDT | 6 | 6 | 0 | 0 | 0.0 | 0.0 | 0.0 | -237.6 | -270.9 | 6 | 0.0 | 20.0 | 0.0 | 80.0 | 3 | 6 | 0.0 | 3.0 |
| SAHARAUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | 51.8 | 42.4 | 1 | 0.0 | 0.0 | 0.0 | 100.0 | 1 | 1 | 3.7 | 7.8 |
| TAGUSDT | 10 | 10 | 0 | 0 | 0.0 | 0.0 | 0.0 | -886.0 | -680.1 | 10 | 0.0 | 25.0 | 8.3 | 66.7 | 6 | 8 | 0.0 | 2.7 |
| THEUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | 18.6 | -38.9 | 3 | 0.0 | 50.0 | 0.0 | 50.0 | 0 | 2 | 2.6 | 3.8 |
| RIVERUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | -64.6 | -169.5 | 5 | 0.0 | 22.2 | 11.1 | 66.7 | 2 | 5 | 0.7 | 3.1 |
| SAGAUSDT | 4 | 4 | 0 | 0 | 0.0 | 0.0 | 0.0 | 30.4 | 58.4 | 4 | 0.0 | 25.0 | 0.0 | 75.0 | 4 | 4 | 8.2 | 3.9 |
| ONUSDT | 8 | 8 | 0 | 0 | 0.0 | 0.0 | 0.0 | -151.7 | -176.5 | 8 | 0.0 | 9.1 | 9.1 | 81.8 | 7 | 7 | 2.9 | 3.8 |
| PROMPTUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | -150.4 | -77.1 | 0 | 0.0 | 20.0 | 0.0 | 80.0 | 0 | 0 |  |  |
| INITUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | -475.4 | -472.5 | 5 | 0.0 | 0.0 | 0.0 | 100.0 | 4 | 4 | 2.3 | 6.2 |
| IOTXUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | 133.9 | 75.0 | 2 | 0.0 | 40.0 | 0.0 | 60.0 | 1 | 2 | 12.8 | 3.6 |
| GTCUSDT | 13 | 13 | 0 | 0 | 0.0 | 0.0 | 0.0 | -1 629.5 | -1 657.6 | 13 | 0.0 | 56.2 | 6.2 | 37.5 | 7 | 12 | 0.0 | 4.2 |
| GRIFFAINUSDT | 10 | 10 | 0 | 0 | 0.0 | 0.0 | 0.0 | -509.3 | -655.0 | 10 | 0.0 | 25.0 | 0.0 | 75.0 | 6 | 9 | 0.0 | 3.0 |
| GUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | 41.9 | 3.9 | 5 | 0.0 | 0.0 | 22.2 | 77.8 | 5 | 5 | 6.1 | 3.4 |
| FFUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | 8.3 | -226.8 | 5 | 0.0 | 11.1 | 0.0 | 88.9 | 5 | 5 | 2.4 | 2.6 |
| HOTUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | -24.3 | -37.3 | 2 | 0.0 | 0.0 | 0.0 | 100.0 | 2 | 2 | 3.0 | 2.5 |
| IDOLUSDT | 22 | 22 | 0 | 0 | 0.0 | 0.0 | 0.0 | -1 636.7 | -1 515.9 | 22 | 0.0 | 8.0 | 4.0 | 88.0 | 20 | 21 | 3.9 | 4.9 |
| HAEDALUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | -12.3 | -74.3 | 2 | 0.0 | 16.7 | 16.7 | 66.7 | 1 | 2 | 0.0 | 2.6 |
| GUNUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | -45.7 | -29.1 | 2 | 0.0 | 0.0 | 33.3 | 66.7 | 1 | 1 | 2.3 | 6.5 |
| ERAUSDT | 4 | 4 | 0 | 0 | 0.0 | 0.0 | 0.0 | -556.9 | -621.2 | 4 | 0.0 | 14.3 | 0.0 | 85.7 | 4 | 4 | 0.3 | 3.5 |
| FOLKSUSDT | 9 | 9 | 0 | 0 | 0.0 | 0.0 | 0.0 | -831.0 | -581.1 | 9 | 0.0 | 7.7 | 15.4 | 76.9 | 8 | 9 | 10.6 | 6.0 |
| FORMUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | 54.4 | 30.9 | 2 | 0.0 | 25.0 | 0.0 | 75.0 | 1 | 1 | 0.0 | 3.5 |
| DODOXUSDT | 10 | 10 | 0 | 0 | 0.0 | 0.0 | 0.0 | -1 257.0 | -1 316.5 | 10 | 0.0 | 15.4 | 0.0 | 84.6 | 9 | 10 | 1.6 | 2.9 |
| BELUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | 22.2 | 32.9 | 2 | 0.0 | 16.7 | 16.7 | 66.7 | 1 | 2 | 1.2 | 3.2 |
| CROSSUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | -21.8 | -75.5 | 6 | 0.0 | 10.0 | 0.0 | 90.0 | 3 | 5 | 0.0 | 3.1 |
| CYBERUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | -504.0 | -421.7 | 2 | 0.0 | 20.0 | 20.0 | 60.0 | 0 | 0 |  |  |
| BICOUSDT | 3 | 3 | 0 | 0 | 0.0 | 0.0 | 0.0 | 49.2 | 88.0 | 3 | 0.0 | 14.3 | 0.0 | 85.7 | 2 | 3 | 0.0 | 3.8 |
| B2USDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | -1 763.7 | -1 791.7 | 5 | 0.0 | 50.0 | 0.0 | 50.0 | 2 | 4 | 0.0 | 3.4 |
| BANANAS31USDT | 3 | 3 | 0 | 0 | 0.0 | 0.0 | 0.0 | -223.9 | -284.4 | 3 | 0.0 | 20.0 | 20.0 | 60.0 | 1 | 2 | 91.6 | 13.5 |
| AVAUSDT | 2 | 2 | 0 | 0 | 0.0 | 0.0 | 0.0 | 27.3 | 60.3 | 2 | 0.0 | 33.3 | 0.0 | 66.7 | 1 | 2 | 1.1 | 3.1 |
| FLOCKUSDT | 12 | 12 | 0 | 0 | 0.0 | 0.0 | 0.0 | -392.7 | -582.5 | 12 | 0.0 | 23.1 | 0.0 | 76.9 | 7 | 9 | 3.8 | 3.2 |
| GPSUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | -67.5 | 29.5 | 1 | 0.0 | 20.0 | 0.0 | 80.0 | 0 | 1 | 176.4 | 8.7 |
| PUMPBTCUSDT | 8 | 8 | 0 | 0 | 0.0 | 0.0 | 0.0 | -353.3 | -295.9 | 8 | 0.0 | 36.4 | 9.1 | 54.5 | 5 | 7 | 0.0 | 4.0 |
| PARTIUSDT | 6 | 6 | 0 | 0 | 0.0 | 0.0 | 0.0 | -392.8 | -138.0 | 6 | 0.0 | 20.0 | 20.0 | 60.0 | 4 | 6 | 4.2 | 3.8 |
| NOMUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | -79.7 | -88.9 | 6 | 0.0 | 22.2 | 0.0 | 77.8 | 2 | 4 | 0.0 | 3.2 |
| ONTUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | -100.5 | -156.6 | 2 | 0.0 | 16.7 | 0.0 | 83.3 | 1 | 1 | 2.6 | 2.8 |
| MOVRUSDT | 5 | 5 | 0 | 0 | 0.0 | 0.0 | 0.0 | 116.9 | -44.0 | 5 | 0.0 | 11.1 | 0.0 | 88.9 | 3 | 5 | 0.0 | 2.9 |
| MMTUSDT | 1 | 1 | 0 | 0 | 0.0 | 0.0 | 0.0 | 24.4 | 2.7 | 1 | 0.0 | 0.0 | 0.0 | 100.0 | 0 | 1 | 0.0 | 3.2 |
| PIXELUSDT | 1 | 0 | 1 | 0 | 6.0 | -9.0 | 0.0 | -2.4 | -33.1 | 1 | -0.1 | 0.0 | 0.0 | 100.0 | 0 | 1 | 0.1 | 0.0 |
| EPICUSDT | 9 | 2 | 4 | 3 | 39.0 | -12.4 | 135.5 | 105.6 | -20.7 | 9 | -20.8 | 23.1 | 0.0 | 76.9 | 7 | 9 | 5.0 | 2.7 |
| CTSIUSDT | 1 | 0 | 1 | 0 | 7.0 | -15.4 | 0.0 | -4.0 | 60.5 | 1 | 0.0 | 0.0 | 0.0 | 100.0 | 0 | 1 | 0.6 | 2.1 |
| BANUSDT | 11 | 8 | 0 | 3 | 12.0 | -15.6 | -21.3 | -376.7 | -146.9 | 11 | 0.0 | 26.7 | 26.7 | 46.7 | 3 | 11 | 0.0 | 3.1 |
| HEMIUSDT | 6 | 0 | 0 | 6 | 81.0 | -17.8 | 103.5 | 28.6 | -48.4 | 6 | 3.5 | 20.0 | 0.0 | 80.0 | 5 | 5 | 4.8 | 3.8 |
| ASRUSDT | 2 | 0 | 2 | 0 | 13.0 | -24.4 | -33.3 | -21.9 | -6.2 | 2 | 0.0 | 66.7 | 0.0 | 33.3 | 1 | 2 | 5.4 | 4.6 |
| STORJUSDT | 1 | 0 | 0 | 1 | 5.0 | -33.1 | -33.1 | -13.5 | 18.9 | 0 | 0.0 | 20.0 | 0.0 | 80.0 | 1 | 1 | 0.3 | 5.1 |
| LYNUSDT | 16 | 8 | 8 | 0 | 35.0 | -35.1 | -35.1 | -556.9 | -262.7 | 16 | 0.0 | 20.0 | 0.0 | 80.0 | 14 | 16 | 10.1 | 5.4 |
| PROMUSDT | 9 | 2 | 0 | 7 | 26.0 | -58.7 | 97.8 | -152.4 | -180.0 | 9 | 11.9 | 8.3 | 8.3 | 83.3 | 5 | 7 | 8.3 | 4.8 |
| LUMIAUSDT | 7 | 4 | 2 | 1 | 19.0 | -69.0 | 62.1 | -244.1 | -293.9 | 7 | -2.8 | 27.3 | 0.0 | 72.7 | 6 | 7 | 1.6 | 3.6 |
| ALLOUSDT | 1 | 0 | 0 | 1 | 5.0 | -84.7 | -71.4 | -1.3 | -63.1 | 1 | -2.9 | 40.0 | 0.0 | 60.0 | 1 | 1 | 1.6 | 2.8 |
| TSTUSDT | 13 | 7 | 6 | 0 | 47.0 | -98.9 | -223.4 | 21.4 | -95.1 | 13 | -7.1 | 11.8 | 5.9 | 82.4 | 9 | 13 | 0.1 | 3.5 |
| BROCCOLIF3BUSDT | 24 | 8 | 11 | 5 | 105.0 | -103.9 | -151.5 | -957.1 | -451.4 | 22 | 3.0 | 32.1 | 7.1 | 60.7 | 13 | 24 | 0.0 | 4.9 |
| SWARMSUSDT | 12 | 4 | 0 | 8 | 120.0 | -117.8 | -261.2 | -176.1 | -326.6 | 12 | -38.2 | 18.8 | 6.2 | 75.0 | 8 | 12 | 5.0 | 4.8 |
| MUSDT | 16 | 0 | 11 | 5 | 118.0 | -118.6 | -258.6 | -130.4 | 30.9 | 16 | 27.6 | 25.0 | 0.0 | 75.0 | 12 | 16 | 1.7 | 4.6 |
| UAIUSDT | 59 | 20 | 26 | 13 | 145.0 | -130.4 | 161.1 | 25.0 | -45.4 | 59 | 43.9 | 23.0 | 6.6 | 70.5 | 41 | 57 | 0.0 | 4.7 |
| HANAUSDT | 25 | 12 | 9 | 4 | 58.0 | -144.3 | -160.9 | -387.5 | -204.2 | 25 | -30.4 | 48.3 | 3.4 | 48.3 | 7 | 25 | 0.0 | 3.7 |
| NILUSDT | 7 | 6 | 1 | 0 | 5.0 | -153.7 | -153.7 | -73.2 | -173.3 | 7 | 0.0 | 30.0 | 0.0 | 70.0 | 4 | 7 | 5.6 | 3.2 |
| TACUSDT | 28 | 18 | 5 | 5 | 37.0 | -169.1 | 437.5 | -2 795.7 | -2 571.0 | 28 | 32.6 | 20.7 | 6.9 | 72.4 | 18 | 25 | 0.6 | 4.8 |
| BEATUSDT | 29 | 11 | 9 | 9 | 63.0 | -179.5 | -188.2 | -139.0 | -12.7 | 29 | 21.7 | 6.1 | 3.0 | 90.9 | 25 | 29 | 0.7 | 4.4 |
| PORTALUSDT | 13 | 12 | 0 | 1 | 9.0 | -240.8 | 0.0 | -696.4 | -714.0 | 13 | -0.7 | 14.3 | 7.1 | 78.6 | 7 | 10 | 1.8 | 5.0 |
| CHILLGUYUSDT | 7 | 1 | 1 | 5 | 33.0 | -243.1 | -21.8 | -299.3 | -109.3 | 7 | 0.0 | 30.0 | 10.0 | 60.0 | 3 | 6 | 4.2 | 10.3 |
| APRUSDT | 19 | 16 | 2 | 1 | 12.0 | -250.2 | -99.4 | -776.2 | -674.9 | 18 | -160.6 | 17.4 | 4.3 | 78.3 | 14 | 19 | 3.4 | 3.7 |
| BASUSDT | 25 | 6 | 19 | 0 | 76.0 | -255.4 | 117.2 | -123.1 | -113.8 | 25 | 48.0 | 35.7 | 7.1 | 57.1 | 12 | 24 | 0.0 | 4.2 |
| NAORISUSDT | 33 | 9 | 21 | 3 | 170.0 | -259.8 | -191.7 | -1 015.3 | -632.3 | 33 | 19.3 | 52.8 | 2.8 | 44.4 | 16 | 32 | 0.0 | 4.1 |
| 1000RATSUSDT | 9 | 4 | 0 | 5 | 21.0 | -271.0 | -184.5 | -1 588.2 | -955.7 | 9 | 3.9 | 25.0 | 8.3 | 66.7 | 6 | 8 | 4.8 | 4.6 |
| MITOUSDT | 15 | 3 | 4 | 8 | 55.0 | -273.6 | -245.5 | 13 928.6 | 13 023.4 | 13 | 33.9 | 52.9 | 0.0 | 47.1 | 3 | 14 | 0.0 | 4.7 |
| VICUSDT | 16 | 15 | 0 | 1 | 9.0 | -286.9 | 0.0 | -492.9 | -262.6 | 13 | -13.9 | 17.6 | 0.0 | 82.4 | 10 | 14 | 0.3 | 4.1 |
| HEIUSDT | 21 | 8 | 12 | 1 | 44.0 | -297.5 | -244.2 | -110.9 | -168.2 | 21 | 5.5 | 24.0 | 4.0 | 72.0 | 14 | 21 | 0.0 | 4.4 |
| ARCUSDT | 13 | 9 | 4 | 0 | 24.0 | -301.7 | -219.2 | 43.1 | -272.7 | 14 | 0.0 | 38.9 | 16.7 | 44.4 | 5 | 12 | 1.0 | 3.6 |
| EVAAUSDT | 39 | 12 | 14 | 13 | 157.0 | -350.2 | 541.6 | -1 278.5 | -781.0 | 40 | -7.5 | 22.0 | 2.4 | 75.6 | 28 | 36 | 1.2 | 5.1 |
| ARIAUSDT | 13 | 6 | 7 | 0 | 77.0 | -353.9 | 90.8 | 472.2 | 73.4 | 13 | 6.7 | 11.8 | 0.0 | 88.2 | 11 | 13 | 2.9 | 4.5 |
| VELVETUSDT | 39 | 37 | 1 | 1 | 8.0 | -359.2 | -359.2 | -3 078.1 | -3 442.6 | 39 | 0.0 | 25.0 | 5.0 | 70.0 | 24 | 36 | 0.4 | 4.9 |
| SOPHUSDT | 3 | 1 | 0 | 2 | 16.0 | -359.7 | -162.2 | -422.9 | -292.7 | 4 | 0.0 | 16.7 | 0.0 | 83.3 | 2 | 2 | 6.2 | 9.0 |
| QUSDT | 42 | 34 | 8 | 0 | 53.0 | -366.1 | -310.1 | -3 618.9 | -3 628.2 | 42 | 16.8 | 20.9 | 9.3 | 69.8 | 26 | 39 | 1.1 | 4.1 |
| 1000000BOBUSDT | 8 | 4 | 3 | 1 | 27.0 | -370.2 | 40.9 | -276.8 | 190.5 | 6 | -4.0 | 18.2 | 0.0 | 81.8 | 5 | 7 | 0.0 | 2.7 |
| AIOTUSDT | 30 | 19 | 1 | 10 | 65.0 | -386.8 | -164.0 | -395.7 | -30.4 | 30 | 0.0 | 23.5 | 8.8 | 67.6 | 20 | 30 | 0.0 | 3.8 |
| TAKEUSDT | 27 | 12 | 14 | 1 | 74.0 | -387.4 | -278.2 | -548.8 | -475.7 | 27 | 10.5 | 22.6 | 12.9 | 64.5 | 17 | 27 | 0.9 | 3.5 |
| BULLAUSDT | 68 | 38 | 24 | 6 | 189.0 | -391.9 | 609.5 | -2 760.5 | -2 402.6 | 68 | 179.4 | 25.7 | 1.4 | 72.9 | 48 | 66 | 0.4 | 5.0 |
| AINUSDT | 60 | 17 | 34 | 9 | 322.0 | -404.3 | -149.4 | -765.1 | -211.1 | 58 | 125.9 | 18.8 | 7.8 | 73.4 | 44 | 59 | 1.5 | 5.2 |
| CUSDT | 1 | 0 | 1 | 0 | 22.0 | -417.6 | 3.2 | -257.5 | -441.7 | 1 | 0.0 | 40.0 | 0.0 | 60.0 | 1 | 1 | 3.0 | 3.4 |
| XPINUSDT | 8 | 4 | 2 | 2 | 36.0 | -429.1 | -446.7 | -472.4 | -389.3 | 8 | 0.3 | 30.0 | 10.0 | 60.0 | 3 | 6 | 0.2 | 3.7 |
| TAUSDT | 29 | 17 | 12 | 0 | 61.0 | -455.6 | -148.3 | -650.3 | -1 035.0 | 29 | 88.6 | 32.3 | 3.2 | 64.5 | 18 | 27 | 0.1 | 4.1 |
| XNYUSDT | 27 | 4 | 6 | 17 | 119.0 | -490.4 | -473.1 | -447.4 | -130.4 | 27 | 41.3 | 26.7 | 6.7 | 66.7 | 18 | 27 | 0.1 | 4.0 |
| POWERUSDT | 16 | 9 | 7 | 0 | 37.0 | -491.0 | -305.0 | -501.6 | -230.7 | 16 | 7.1 | 10.0 | 0.0 | 90.0 | 15 | 16 | 0.3 | 3.9 |
| ONGUSDT | 3 | 2 | 0 | 1 | 8.0 | -528.6 | -528.6 | -477.1 | -520.7 | 3 | -0.7 | 0.0 | 14.3 | 85.7 | 3 | 3 | 52.1 | 15.1 |
| BLUAIUSDT | 45 | 25 | 3 | 17 | 170.0 | -537.5 | -617.9 | -1 869.4 | -1 358.8 | 45 | -52.4 | 19.1 | 6.4 | 74.5 | 33 | 43 | 0.5 | 4.1 |
| KOMAUSDT | 22 | 12 | 2 | 8 | 58.0 | -598.1 | -38.5 | -830.1 | -623.0 | 22 | 0.0 | 62.5 | 4.2 | 33.3 | 12 | 21 | 0.0 | 4.2 |
| CLOUSDT | 33 | 15 | 11 | 7 | 51.0 | -619.3 | -438.2 | -924.1 | -962.7 | 33 | 21.2 | 22.2 | 11.1 | 66.7 | 22 | 33 | 0.2 | 4.4 |
| AIOUSDT | 8 | 5 | 3 | 0 | 20.0 | -660.6 | -660.6 | -284.1 | -261.7 | 8 | 0.0 | 16.7 | 8.3 | 75.0 | 5 | 7 | 1.5 | 4.9 |
| AKEUSDT | 62 | 32 | 21 | 9 | 273.0 | -722.8 | -156.3 | -2 189.4 | -2 377.6 | 62 | 7.5 | 9.5 | 1.6 | 88.9 | 51 | 58 | 3.0 | 5.3 |
| TUTUSDT | 7 | 4 | 1 | 2 | 39.0 | -732.3 | -661.8 | 288.7 | -511.1 | 7 | 1.7 | 9.1 | 9.1 | 81.8 | 6 | 7 | 0.0 | 8.2 |
| AGTUSDT | 103 | 55 | 40 | 8 | 196.0 | -1 216.4 | -1 006.0 | -5 031.1 | -3 564.8 | 103 | -19.4 | 46.7 | 10.5 | 42.9 | 45 | 101 | 0.0 | 4.6 |
| BUSDT | 27 | 25 | 2 | 0 | 13.0 | -1 362.0 | -1 363.1 | -4 327.8 | -2 115.2 | 27 | 21.0 | 36.7 | 16.7 | 46.7 | 11 | 27 | 0.0 | 3.9 |
| BTRUSDT | 36 | 20 | 11 | 5 | 171.0 | -1 473.5 | -1 101.0 | -1 525.2 | -1 873.7 | 36 | -6.8 | 17.9 | 0.0 | 82.1 | 29 | 35 | 1.2 | 3.4 |
| PLAYUSDT | 56 | 34 | 19 | 3 | 104.0 | -2 430.8 | -1 437.0 | -2 580.7 | -2 305.3 | 56 | 7.1 | 17.5 | 10.5 | 71.9 | 39 | 54 | 0.6 | 3.9 |

Columns: resting / virtual = the number of bursts for which the fit chose that mode; A / B / C % = the class shares among the coin's earlier bursts at its last traded burst; class hits = the majority class of the earlier bursts equals the actual class of the burst.

## 4. Best and worst 5 coins, one example each (time GMT+4)

| set | coin | usd_coin | bursts | example_time_gmt4 | side | depth_pct | cls | mode | example_usd |
|---|---|---|---|---|---|---|---|---|---|
| best | HUSDT | 1 960.1 | 30 | 22.08.2026 09:15:04 | up wick (sell) | 20.0 | C | resting f.5 | 1 103.5 |

Note (turbo-critic): HUSDT and FHEUSDT are the market-wide minute 22.08.2026 09:11 - 09:18 GMT+4 (19 bursts in 20 minutes, +3 455 $ of the fit), not coin-specific cases.
| best | LABUSDT | 1 333.2 | 41 | 04.06.2026 13:38:14 | down wick (buy) | 18.7 | C | resting f.5 | 429.9 |
| best | FHEUSDT | 1 037.3 | 21 | 22.08.2026 09:13:48 | up wick (sell) |  | ? | resting f.5 | 335.6 |
| best | ZEREBROUSDT | 886.0 | 32 | 20.06.2026 09:57:24 | up wick (sell) | 34.4 | C | resting f.5 | 167.2 |
| best | SIRENUSDT | 791.2 | 46 | 22.03.2026 21:24:01 | up wick (sell) | 31.5 | C | resting f.5 | 448.1 |
| worst | PLAYUSDT | -2 430.8 | 56 | 31.05.2026 13:02:33 | down wick (buy) |  | ? | resting f.5 | -1 161.1 |
| worst | BTRUSDT | -1 473.5 | 36 | 11.08.2026 08:53:18 | up wick (sell) | 4.3 | C | virtual f.5 | -870.4 |
| worst | BUSDT | -1 362.0 | 27 | 05.09.2026 10:18:44 | up wick (sell) | 59.1 | B | resting f1 | -1 365.5 |
| worst | AGTUSDT | -1 216.4 | 103 | 08.05.2026 05:49:06 | up wick (sell) | 34.5 | B | virtual f1 | -773.4 |
| worst | TUTUSDT | -732.3 | 7 | 09.08.2026 11:16:45 | down wick (buy) | 30.0 | C | virtual f1 | -827.5 |

## 5. Classes A / B / C (thresholds in coin_fit.py: A back ≥ 80 % within 1 s; B settled < 50 % back at 30–60 s and 240–300 s, within 25 % of each other, a 60–300 s range < 50 % of the depth; C the rest)

- All 3391 classified bursts: A 819, B 171, C 2401.
- Does the coin's earlier class predict its next? (traded bursts with a class, 2109): majority of earlier bursts = actual class on **1424** (67.5 %); the all-coin majority at that date on 1441 (68.3 %); shuffle of the predictions: mean 1342.2, p(≥ observed) 0.000.
- Share of A among earlier bursts → actual A: AUC 0.580 (shuffle mean 0.500, p 0.000, 564 A bursts). Share of B → actual B: AUC 0.497 (shuffle mean 0.499, p 0.538, 104 B bursts).
- Confusion (rows = predicted, columns = actual A / B / C):

|  | act A | act B | act C |
|---|---|---|---|
| pred A | 101 | 14 | 115 |
| pred B | 0 | 1 | 4 |
| pred C | 463 | 89 | 1322 |

- Within-month label shuffle (the market-wide months kept): the A-share AUC 0.580 against a shuffle mean 0.506, p 0.000. Predicted A (majority of earlier bursts) was A on 43.9 % of its bursts, the others on 24.6 %. The bursts of one coin are not independent: the p-values above are optimistic.
Was the wick's own extreme filled? Bursts with a fill on the burst's side at the extreme itself (±2 s; virtual: the entry within 10 s after it), by actual class:

| reading | A (564 bursts) | B (104 bursts) | C (1441 bursts) |
|---|---|---|---|
| v0 resting: a fill within 2 s of the extreme | 441 | 20 | 751 |
| v5 touch-fill: a fill within 2 s of the extreme | 441 | 19 | 754 |
| v2 virtual: the entry 0 - 10 s after the extreme | 389 | 20 | 567 |

- Does the money of the last 8 earlier windows predict the next window of the same variant? (the selection signal; windows with a defined fit):

| variant | spearman_earlier8_vs_next | p_next_positive_after_positive | n_after_positive | p_next_positive_after_nonpositive | n_after_nonpositive | usd_after_positive | usd_after_nonpositive |
|---|---|---|---|---|---|---|---|
| resting f1 | 0.074 | 0.631 | 995 | 0.575 | 1197 | -6 647.882 | -24 758.880 |
| resting f.5 | 0.083 | 0.673 | 1065 | 0.636 | 1127 | -5 153.174 | -23 274.399 |
| virtual f1 | 0.049 | 0.600 | 958 | 0.566 | 1234 | -8 379.664 | -28 899.785 |
| virtual f.5 | 0.063 | 0.663 | 979 | 0.626 | 1213 | -11 103.815 | -23 781.161 |

- The fit against its own timing broken (within each coin the chosen variants and the stand-asides permuted over its windows  2000 draws): real -7 155 $  draws p5 -2 645 · p50 7 605 · p95 15 310 $  share of draws ≥ real 0.998. The draws keep every coin's own mix of variants and stand-asides  so they carry the coin-level information of the whole period (a look-ahead in the mix): they test the timing  not a random choice.

Money by the ACTUAL class of the burst (ex post: the class is read from the burst's own future, so A pays the resting trade and B loses it by construction). Every position of the traded windows is attributed to the burst of its side whose span holds its entry (5 min before the first event .. 10 min after the last); a position of the other side inside a burst span and a position outside every span are separate rows; v0 resting f 1, v1 resting f .5, v2 virtual f 1, v3 virtual f .5:

| attributed_to | bursts | v0 fills | v0 $ | v1 fills | v1 $ | v2 fills | v2 $ | v3 fills | v3 $ |
|---|---|---|---|---|---|---|---|---|---|
| A | 529 | 1696 | 14 218 | 2359 | 14 740 | 1582 | 9 058 | 1748 | 8 992 |
| B | 101 | 391 | -8 219 | 438 | -7 793 | 370 | -7 791 | 395 | -7 231 |
| C | 1283 | 4379 | 28 942 | 5834 | 24 648 | 4249 | 22 214 | 5150 | 18 363 |
| unclassified | 22 | 52 | -82 | 69 | -203 | 54 | -196 | 57 | -314 |
| other side inside a burst span | 0 | 1512 | -6 177 | 2014 | -6 183 | 1487 | -5 719 | 1857 | -6 197 |
| outside every burst span | 0 | 5118 | -60 089 | 6180 | -53 637 | 5098 | -54 845 | 5796 | -48 498 |

Money by the PREDICTED class (ex ante, from the coin's earlier bursts; both sides and the burst's side):

| cls | bursts | v0 fills | v0 $ both sides | v0 $ burst side | v1 fills | v1 $ both sides | v1 $ burst side | v2 fills | v2 $ both sides | v2 $ burst side | v3 fills | v3 $ both sides | v3 $ burst side | fit $ both sides | fit $ burst side |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A | 237 | 1 225 | 5 537 | 11 270 | 1 604 | 2 157 | 7 211 | 1 090 | 2 138 | 5 730 | 1 228 | 2 100 | 5 200 | -1 452 | -550 |
| B | 5 | 20 | -1 081 | -1 081 | 21 | -1 087 | -1 087 | 20 | -1 107 | -1 107 | 21 | -1 108 | -1 108 | 32 | 32 |
| C | 1950 | 11 903 | -35 863 | -7 416 | 15 269 | -29 498 | -2 449 | 11 730 | -38 311 | -11 123 | 13 754 | -35 877 | -9 707 | -5 735 | 2 061 |

The same fit on the CONTROL windows (the same clock hours, no event), by the class predicted at that date:

| cls | bursts | v0 fills | v0 $ both sides | v0 $ burst side | v1 fills | v1 $ both sides | v1 $ burst side | v2 fills | v2 $ both sides | v2 $ burst side | v3 fills | v3 $ both sides | v3 $ burst side | fit $ both sides | fit $ burst side |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A | 235 | 91 | 161 | 26 | 119 | 181 | 18 | 105 | 66 | -14 | 115 | 37 | -26 | 77 | 27 |
| B | 7 | 4 | 4 | 0 | 5 | 11 | 0 | 5 | -0 | 1 | 6 | 4 | 0 | 0 | 0 |
| C | 1930 | 2 411 | -527 | -846 | 2 836 | -122 | -517 | 2 702 | -919 | -1 244 | 2 910 | -675 | -948 | 423 | 430 |

Label shuffle (the class labels drawn at random among the traded bursts, 4000 draws): observed $ of the class against the draws:

| cls | variant | n | observed | null_p5 | null_p50 | null_p95 | p_ge |
|---|---|---|---|---|---|---|---|
| A | resting f1 | 564 | 12 885 | -6 503 | -1 684 | 12 438 | 0 |
| A | resting f.5 | 564 | 14 066 | -4 908 | -66 | 8 689 | 0 |
| A | virtual f1 | 564 | 8 526 | -7 648 | -2 855 | 5 845 | 0 |
| A | virtual f.5 | 564 | 8 893 | -6 594 | -2 195 | 5 119 | 0 |
| B | resting f1 | 104 | -20 347 | -2 559 | -367 | 2 364 | 1 |
| B | resting f.5 | 104 | -19 698 | -2 343 | -46 | 6 113 | 1 |
| B | virtual f1 | 104 | -18 458 | -2 667 | -558 | 1 802 | 1 |
| B | virtual f.5 | 104 | -17 662 | -2 513 | -435 | 3 610 | 1 |
| C | resting f1 | 1441 | 9 936 | -9 880 | 4 154 | 9 561 | 0 |
| C | resting f.5 | 1441 | 9 193 | -5 286 | 3 310 | 8 634 | 0 |
| C | virtual f1 | 1441 | 2 943 | -12 380 | -3 852 | 1 382 | 0 |
| C | virtual f.5 | 1441 | 2 849 | -10 816 | -3 503 | 1 387 | 0 |

The A leg of the class rule (the coin's earlier bursts mostly A -> resting  f 1  both sides; written before the money was seen): 237 bursts on 27 coins  1 225 fills  5 537 $; coins up 13 / down 14; the three best coins 13 485 $  without them -7 948 $; months positive 4 of 11.

| month | bursts | fills | usd |
|---|---|---|---|
| 2026-01 | 5 | 12 | 164 |
| 2026-02 | 9 | 30 | -136 |
| 2026-03 | 8 | 21 | -281 |
| 2026-04 | 18 | 91 | 618 |
| 2026-05 | 37 | 133 | -602 |
| 2026-06 | 22 | 105 | -1 006 |
| 2026-07 | 26 | 111 | 403 |
| 2026-08 | 14 | 89 | -539 |
| 2026-09 | 35 | 178 | -3 009 |
| 2026-10 | 50 | 355 | 11 192 |
| 2026-11 | 13 | 100 | -1 266 |

| sym | bursts | fills | usd | usd_burst_side | actual_A |
|---|---|---|---|---|---|
| MITOUSDT | 9 | 207 | 12 853 | 12 847 | 3 |
| IRYSUSDT | 14 | 31 | 388 | 362 | 6 |
| TRUTHUSDT | 11 | 67 | 245 | 321 | 9 |
| HANAUSDT | 14 | 59 | 214 | 326 | 4 |
| BASUSDT | 2 | 10 | 119 | 119 | 0 |
| FHEUSDT | 6 | 18 | 53 | 39 | 0 |
| PUMPBTCUSDT | 2 | 7 | 48 | 48 | 1 |
| ZILUSDT | 1 | 10 | 46 | 33 | 0 |
| ICNTUSDT | 3 | 27 | 45 | 111 | 1 |
| DUSKUSDT | 3 | 18 | 23 | 81 | 0 |
| SCRUSDT | 1 | 1 | 8 | 8 | 0 |
| ALCHUSDT | 2 | 6 | 7 | 7 | 1 |
| HUSDT | 1 | 1 | 4 | 4 | 0 |
| ASRUSDT | 2 | 12 | -6 | -18 | 1 |
| YBUSDT | 1 | 1 | -16 | 0 | 0 |

«The other way» (descriptive, every classified burst, not walk-forward): from +60 s with the price still < 50 % back, enter with the break (taker), exit at +300 s / +600 s (taker), 7 bps of fees, $ at 500 $:

| set | at_60s | bursts | usd_300 | usd_600 | positive_300 |
|---|---|---|---|---|---|
| class B (the rule at 300 s) | settled < 50 % back at +60 s | 171 | 85.0 | -160.6 | 0.5 |
| class B (the rule at 300 s) | back >= 50 % at +60 s | 0 | 0.0 | 0.0 |  |
| class A | settled < 50 % back at +60 s | 6 | 13.2 | -24.1 | 0.2 |
| class A | back >= 50 % at +60 s | 813 | -189.3 | -18.8 | 0.4 |
| class C | settled < 50 % back at +60 s | 211 | -439.5 | -838.3 | 0.3 |
| class C | back >= 50 % at +60 s | 2190 | -1 944.4 | -2 556.9 | 0.4 |

## 6. How many variants were tried

- Per window 6 simulations (v0 – v3 selectable, v4 shared, v5 diagnostic) on 4837 windows = 29022 window-variant runs; per burst the fit chooses among 4 variants + stand aside (last 8 earlier windows), plus the class rule and the shared contrast = 6 readings of the same windows. The constants (gain 0.05, clip 4 sigma, sigma window 1800 s, 5 rungs at 15/30/50/70/85 %, turn 25 %, time-out 600 s, window −60 / +10 min, 8 evaluation windows, class thresholds) were fixed before any money was seen and each tried once.

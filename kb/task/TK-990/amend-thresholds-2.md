# TK-990 amendment 2 (to PS-1362 / PS-1361) — population correction, thresholds unchanged, critic round 2 items

Written 11.12.2026 before § 4 (the real top-30 read) and § 5 are read. Supersedes the counts of amendment 1 (PS-1362), not its rule.

**Correction.** Amendment 1 was computed on a population in which the levels seen only by the other stored cells (P_O) were listed once PER CELL (1126 records for 655 distinct levels). Prereg § 1 «Dedupe» (one breakout = window, coin, level; the first signal) was not applied; found when the first top-30 print showed the same THEUSDT / BASUSDT break four times. `pop.py` now keeps one P_O record per (window, coin, level price) = the earliest signal, with the list of cells that traded it; population 2044 → 1573 (P_L 918 unchanged, G-pop unchanged, P_O 655). Paths, gates, quantiles rerun. Nothing was chosen: the same rule on the corrected pool.

| quantity (pool = confirmed breaks of block T, n = 981: P_L 622, P_O 359; readable 1087, D never broke 106, NATR-undefined 10) | P50 | P75 | P90 | P95 | P99 | rule | value |
|---|---|---|---|---|---|---|---|
| `MFE_b60` bps | 220,5 | 410,2 | **666,1** | 925,7 | 2200,8 | P90 → 10 bps | **T_bps = 670** (unchanged; fat n = 96) |
| `MFE_b60` NATR | 3,96 | 7,25 | **11,98** | 15,37 | 26,1 | P90 → integer | **T_natr = 12** (unchanged; fat n = 97) |
| `MFE_k` bps | 175,8 | 356,9 | **592,5** | 857,3 | 2051 | P90 → 10 bps | **fat_K = 590** (unchanged; fat n = 101) |

Counts quoted in PS-1362 (n 1275, fat 127 / 123 / 134) are void; the values 670 / 12 / 590 stand.

**Critic round 2 (thr_ze86mztkv6), items taken verbatim:**
- (a) Classes are driven by the barriers (fail = 0,15 NATR back, far = 2 NATR on): a driftless path from +c reaches far first in ≈ 0,30 / 2,15 = **14 of 100**. Printed beside every class table: A + B = 29,3 of 100 confirmed breaks (287 of 981) against 14; C = 70,7 of 100 is NOT «70 of 100 breakouts fail». No definition changes. Labels `C+` (far reached later: 473 of 694) and fat by class (A 16, B 19, C 61 of 96) are printed.
- (b) E is empty **in the data** (n = 0 of 1087): the classifier can return E (plant case), no path stayed inside (−c, +F) for 60 min.
- (c) § 5 denominator: fat is defined on confirmed breaks only. Primary read = fat (96) against the other confirmed breaks (885). Class D (106, never broke) is its own row, not inside «not fat».
- (d) Printed with the thresholds, before any feature: fat set = 96 breaks on 87 distinct days and 78 coins; top-3-day share 9,4 % (03.11.2025 = 5, 06.10.2025 = 2, 15.12.2025 = 2); top-3-coin share 11,5 % (BSB 4, MYX 4, AIA 3); every one of the 17 months has ≥ 1 (Oct 2025 13, Nov 2025 12 at most). Spread over many days and coins, not a few flush days. P_L 70 / P_O 26.
- Gate wording: G-tape deviation = «engine entry = print − 1 bp» (all 533 outside are below the tape by 1,00–1,003 bps); G-touch exact-ms 94,0 %, within 15 ms 100 %.

Source: `/data/tk990/out/{quantiles,fatset,gates}.json`, `tools/p42/tk990/{quant,fatset}.py`.

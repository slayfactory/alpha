# TK-990 amendment 1 to PS-1361 — the fat thresholds (prereg § 2, § 10 items 2 and 8)

Written 11.12.2026 after step 1 of the order of reads (gates, hindsight ceiling, pooled quantiles — nothing else was looked at: no top-30, no feature, no class table) and BEFORE § 4 and § 5.
The values are the ones the pre-registered rule gives; nothing is chosen.

Pool = P_L ∪ P_O of block T (entries 01.07.2025 – 13.11.2026), readable, confirmed break (`tc` exists), n = 1275 (P_L 622, P_O 653); 166 D (never broke) and 13 NATR-undefined are not in it.

| quantity | P50 | P75 | P90 | P95 | P99 | rule | value |
|---|---|---|---|---|---|---|---|
| `MFE_b60` bps | 215,8 | 413,7 | **667,2** | 891,4 | 2205 | P90 rounded to 10 bps | **T_bps = 670** (fat n = 127) |
| `MFE_b60` NATR | 3,95 | 7,23 | **11,91** | 15,35 | 24,2 | P90 rounded to the integer | **T_natr = 12** (fat n = 123) |
| `MFE_k` bps (continuation from `tc + 10 s`) | 178,9 | 357,5 | **593,1** | 825,8 | 2056 | P90 rounded to 10 bps | **fat_K = 590** (fat n = 134) |

Primary label = `MFE_b60 ≥ 670 bps`; second line = `MFE_b60 ≥ 12 NATR`; K label = `MFE_k ≥ 590 bps`. Never re-chosen after § 5. Source: `/data/tk990/out/quantiles.json` (`tools/p42/tk990/quant.py`).

Gates read before this amendment (`/data/tk990/out/gates.json`): G-natr PASS; G-touch exact-ms 93,2 % (< 95 %, ≤ 15 ms 100 %) and G-tape 50,2 % inside the tape range (the rest all 1,00 bp below it, the engine's fill line) are recorded deviations, definitions not changed. Class counts (T, readable): A 198, B 160, C 917, D 166, E 0.

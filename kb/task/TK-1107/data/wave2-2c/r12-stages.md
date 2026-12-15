# R12 (P-SIG): where the signals go, by year and month — counts, K0N base (tools/p42/tk1107/p2c_read.py)

Every number: «seen, not pre-registered» (измерено, engine fills, 16 monthly buckets 01.08.2025-13.11.2026 + the 17th bucket «seen, used up»); a direction, not a verdict. Counts and sums only.
A signal = one phase-1 candidate row of the pivot levels (a level can signal again after its first signal: the repeat is refused later as «level used up»). Stages: raw (nc24 = 0, no filter) -> nc24 gate (a coin with fewer than 190 000 prints in the 24 h before is not a candidate) -> night (hour GMT+4 00-03, `fu = 1`: the dropped candidate stays in the stream and uses its level up) -> engine portfolio (level used up, coin busy, coin / global pause, 3 places, no outcome, entry refused) -> engine trades -> deposit busy (the one deposit: first-come) -> traded.

### R12-a · stages by bucket (signal day)

| bucket | raw signals (nc24 = 0) | removed by nc24 gate | K0 stage (nc24 = 190 000) | removed by night 00-03 | after night | of them H3 hot (K5N drops) | refused by engine portfolio | of them entry refused (beyond / stale / zone) | of them repeat signal on a used level | of them other (engine «no outcome», not classified) | engine trades K0N | of them deposit busy (refused) | traded K0N (first-come) | engine trades K5N | traded K5N (first-come) | distinct levels at K0 stage | distinct levels after night |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | 106 | 32 | 74 | 4 | 70 | 13 | 39 | 8 | 31 | 0 | 31 | 1 | 30 | 27 | 26 | 39 | 36 |
| 2025-09 | 138 | 25 | 113 | 12 | 101 | 12 | 59 | 13 | 46 | 0 | 42 | 1 | 41 | 36 | 36 | 57 | 50 |
| 2025-10 | 250 | 44 | 206 | 13 | 193 | 12 | 112 | 21 | 91 | 0 | 81 | 5 | 76 | 75 | 71 | 110 | 100 |
| 2025-11 | 260 | 101 | 159 | 25 | 134 | 26 | 73 | 19 | 54 | 0 | 61 | 1 | 60 | 51 | 51 | 92 | 76 |
| 2025-12 | 110 | 23 | 87 | 3 | 84 | 10 | 42 | 12 | 30 | 0 | 42 | 2 | 40 | 37 | 36 | 56 | 54 |
| **2025 sum (5 buckets)** | **864** | **225** | **639** | **57** | **582** | **73** | **325** | **73** | **252** | **0** | **257** | **10** | **247** | **226** | **220** | **354** | **316** |
| 2026-01 | 117 | 32 | 85 | 8 | 77 | 22 | 44 | 16 | 28 | 0 | 33 | 0 | 33 | 25 | 25 | 47 | 44 |
| 2026-02 | 170 | 57 | 113 | 5 | 108 | 24 | 70 | 14 | 56 | 0 | 38 | 0 | 38 | 32 | 32 | 48 | 47 |
| 2026-03 | 114 | 40 | 74 | 4 | 70 | 8 | 40 | 5 | 35 | 0 | 30 | 0 | 30 | 25 | 25 | 36 | 32 |
| 2026-04 | 105 | 20 | 85 | 9 | 76 | 12 | 38 | 18 | 20 | 0 | 38 | 0 | 38 | 31 | 31 | 56 | 51 |
| 2026-05 | 123 | 20 | 103 | 5 | 98 | 16 | 52 | 15 | 37 | 0 | 46 | 0 | 46 | 40 | 40 | 59 | 54 |
| 2026-06 | 124 | 34 | 90 | 6 | 84 | 10 | 40 | 12 | 28 | 0 | 44 | 0 | 44 | 39 | 39 | 55 | 52 |
| 2026-07 | 78 | 15 | 63 | 4 | 59 | 7 | 28 | 16 | 12 | 0 | 31 | 0 | 31 | 26 | 26 | 48 | 44 |
| 2026-08 | 101 | 21 | 80 | 9 | 71 | 16 | 35 | 15 | 20 | 0 | 36 | 0 | 36 | 27 | 27 | 53 | 46 |
| 2026-09 | 98 | 16 | 82 | 1 | 81 | 13 | 49 | 15 | 34 | 0 | 32 | 1 | 31 | 27 | 26 | 45 | 44 |
| 2026-10 | 65 | 7 | 58 | 6 | 52 | 8 | 21 | 12 | 9 | 0 | 31 | 0 | 31 | 27 | 27 | 42 | 39 |
| 2026-11 | 39 | 1 | 38 | 0 | 38 | 4 | 28 | 12 | 16 | 0 | 10 | 0 | 10 | 10 | 10 | 17 | 17 |
| **2026 sum (11 buckets)** | **1 134** | **263** | **871** | **57** | **814** | **140** | **445** | **150** | **295** | **0** | **369** | **1** | **368** | **309** | **308** | **506** | **470** |
| **16 buckets sum** | **1 998** | **488** | **1 510** | **114** | **1 396** | **213** | **770** | **223** | **547** | **0** | **626** | **11** | **615** | **535** | **528** | **860** | **786** |
| 17th, 14.11-10.12 (seen, used up) | 77 | 17 | 60 | 5 | 55 | 14 | 34 | 7 | 27 | 0 | 21 | 0 | 21 | 17 | 17 | 31 | 26 |

H3 is the K5N line's extra filter (a hot last hour); it is counted on the rows that pass night, K0N does not use it (K5N trades are counted in their own columns). «Refused by engine portfolio» = after-night rows that are not engine trades of K0N; split by row, reconstructed (not the engine's reason code): the row is in `short-entryrej.csv` (entry refused), else an earlier signal of the same level is in the stream (repeat), else other. «Deposit busy» = engine trades that the first-come rule refuses (K0N: 626 -> 615 here; the plan's 727 -> 615 is not reproduced).

### R12-b · trades per 100 listed coins by bucket (listed = the symbol list of the window that owns most days of the bucket)

The plan prints 7.7 -> 4.0 on a list 390 -> 537: those are 30 / 390 (2025-08) and 21 / 522 (2026-11, calendar month to 30.11) of `kb/task/TK-1001/data/month.csv`, whose `coins` column is the count of coins with a month return from daily prices (a price on the first and the last day and >= 90 % of the days; `tools/p42/tk1001/tk1001.py`, `period()` and the month.csv writer). It is a different object from the window symbol list used here (482 -> 539), so the two rates are not comparable; the 2026-11 calendar month is split here into the 2026-11 bucket (13 days, 10 trades) and the 17th bucket (27 days, 21 trades).

| bucket | owning windows: days | listed coins (window list) | coins with a raw signal | coins with a traded K0N | engine trades K0N | traded K0N | engine trades per 100 listed | traded per 100 listed |
|---|---|---|---|---|---|---|---|---|
| 2025-08 | y08:31 | 482 | 44 | 24 | 31 | 30 | 6.43 | 6.22 |
| 2025-09 | y09:30 | 512 | 53 | 29 | 42 | 41 | 8.20 | 8.01 |
| 2025-10 | y10:31 | 534 | 86 | 49 | 81 | 76 | 15.17 | 14.23 |
| 2025-11 | y11:30 | 544 | 101 | 52 | 61 | 60 | 11.21 | 11.03 |
| 2025-12 | y12:31 | 549 | 45 | 26 | 42 | 40 | 7.65 | 7.29 |
| 2026-01 | m01:31 | 553 | 44 | 26 | 33 | 33 | 5.97 | 5.97 |
| 2026-02 | m02:28 | 549 | 58 | 29 | 38 | 38 | 6.92 | 6.92 |
| 2026-03 | m03:31 | 550 | 42 | 24 | 30 | 30 | 5.45 | 5.45 |
| 2026-04 | m04:30 | 546 | 49 | 32 | 38 | 38 | 6.96 | 6.96 |
| 2026-05 | m05:31 | 532 | 52 | 35 | 46 | 46 | 8.65 | 8.65 |
| 2026-06 | m06:30 | 535 | 50 | 32 | 44 | 44 | 8.22 | 8.22 |
| 2026-07 | wa:31 | 533 | 47 | 30 | 31 | 31 | 5.82 | 5.82 |
| 2026-08 | wa:25 + wb:6 | 533 | 49 | 32 | 36 | 36 | 6.75 | 6.75 |
| 2026-09 | wb:24 + wc:6 | 537 | 47 | 29 | 32 | 31 | 5.96 | 5.77 |
| 2026-10 | wc:31 | 539 | 37 | 27 | 31 | 31 | 5.75 | 5.75 |
| 2026-11 | wc:13 | 539 | 18 | 10 | 10 | 10 | 1.86 | 1.86 |
| 17th, 14.11-10.12 (seen, used up) | fwd:16 + n1:11 | 522 | 38 | 19 | 21 | 21 | 4.02 | 4.02 |

### R12-d · the traded K0N (first-come) by bucket: n, and stops / small minuses / wins as n · Σ % of the deposit (engine fills, VIP 3 fee, delay 4 ms, one place, no leverage); the parts of the base, no pooled monthly figure

| bucket | traded n | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | net Σ % |
|---|---|---|---|---|---|
| 2025-08 | 30 | 5 · -6.42 | 12 · -1.12 | 13 · +5.40 | -2.14 |
| 2025-09 | 41 | 4 · -6.35 | 18 · -2.48 | 19 · +8.61 | -0.22 |
| 2025-10 | 76 | 7 · -10.30 | 31 · -4.26 | 38 · +14.55 | -0.01 |
| 2025-11 | 60 | 2 · -3.95 | 21 · -2.90 | 37 · +17.30 | +10.46 |
| 2025-12 | 40 | 2 · -2.59 | 17 · -1.78 | 21 · +11.52 | +7.16 |
| **2025 sum (5 buckets)** | **247** | **20 · -29.60** | **99 · -12.53** | **128 · +57.39** | **+15.26** |
| 2026-01 | 33 | 4 · -5.22 | 11 · -0.97 | 18 · +11.42 | +5.22 |
| 2026-02 | 38 | 1 · -3.05 | 13 · -1.86 | 24 · +9.19 | +4.28 |
| 2026-03 | 30 | 2 · -2.51 | 15 · -1.26 | 13 · +5.13 | +1.36 |
| 2026-04 | 38 | 3 · -5.32 | 13 · -1.86 | 22 · +10.76 | +3.58 |
| 2026-05 | 46 | 2 · -2.57 | 17 · -1.57 | 27 · +12.61 | +8.48 |
| 2026-06 | 44 | 4 · -8.04 | 18 · -2.13 | 22 · +10.05 | -0.12 |
| 2026-07 | 31 | 2 · -3.91 | 11 · -1.42 | 18 · +7.21 | +1.87 |
| 2026-08 | 36 | 2 · -2.46 | 15 · -1.90 | 19 · +6.26 | +1.90 |
| 2026-09 | 31 | 1 · -1.31 | 10 · -1.24 | 20 · +7.86 | +5.30 |
| 2026-10 | 31 | 1 · -1.30 | 13 · -2.22 | 17 · +3.57 | +0.04 |
| 2026-11 | 10 | 0 · +0.00 | 4 · -0.54 | 6 · +3.85 | +3.30 |
| **2026 sum (11 buckets)** | **368** | **22 · -35.70** | **140 · -16.98** | **206 · +87.90** | **+35.21** |
| **16 buckets sum** | **615** | **42 · -65.31** | **239 · -29.51** | **334 · +145.29** | **+50.47** |
| 17th, 14.11-10.12 (seen, used up) | 21 | 2 · -2.47 | 12 · -1.36 | 7 · +1.57 | -2.26 |

### Checks

- dump rows outside the owned days of their window (the engine run goes past the owned days; not counted), per cell: k5n_e25 374, lxD 1228, lxP 1014, lxW 143, raw 468, x_e25_cn 374
- K0N engine trades / first-come to 13.11: entry-day rule 626 / 615 (the plan's 727 is a different object: TK-1040 engine candidates incl. its warm-up windows, `kb/task/TK-1040/data/report40.md:31`; the 615 is reproduced); signal-day rule 626 / 615
- K5N engine trades / first-come to 13.11: entry-day rule 535 / 528 (plan 528 first-come); signal-day rule 535 / 528
- night-removed K0 rows, 16 buckets: 76 first signals of their level + 38 repeats; K0N: 626 engine trades, 11 refused by the deposit (first-come), 615 traded; the plan's 727 - 615 = 112 is not any of these stages; it is TK-1040's count of engine candidates over extra windows and periods (TK-1056 `protocol-draft.md:89` -> TK-1040 `report40.md:31`, 686 without the warm-up windows y06 / y07, line 33; `TK-1040.md:20`: the candidates are its trades)
- overlap of the two refusal classes (16 buckets): 13 rows are repeat signals AND refused at entry; they are counted under entry refusal first, so repeats in R12-a are exclusive (547 = 560 repeats - 13); entry refused + exclusive repeats = 770 refused rows; psig.csv columns `entry_refusal`, `repeat`, `left_at` recount them
- entry refused (K0N, after night, 16 buckets) by reason: beyond 76, stale 3, zone 144
- phase-1 sets: raw rows not in the K0 dump 505 (= the activity gate), K0 dump rows not in raw 0
- activity gate re-read from ftab-live nc24 count (>= 190000) agrees with membership of the K0 dump on 2075 of 2075 raw rows with a count

- `nxt` (the next level beyond the broken one, from the signal cache `.sg` records) attached to 1570 of 1570 K0 dump rows; `.sg` files matched: k5n_e25: 16, lxD: 16, lxP: 16, lxW: 16, raw: 16, x_e25_cn: 16; not matched: none

### R12-c · the engine's own refusal counters of the K0N cell by window (meta.json of the dump run; counts of the whole window run, not cut to the owned days)

These counters are per engine window, not per month (wa / wb / wc span months); the per-month split above is by row.

| window | signals | night dropped | level used up | coin busy | coin pause | global pause | no place (3) | no outcome | entry beyond | entry stale | engine trades |
|---|---|---|---|---|---|---|---|---|---|---|---|
| y08 | 86 | 6 | 35 | 0 | 0 | 0 | 0 | 9 | 2 | 0 | 36 |
| y09 | 115 | 12 | 46 | 0 | 0 | 0 | 0 | 13 | 3 | 1 | 44 |
| y10 | 238 | 16 | 104 | 0 | 0 | 0 | 0 | 26 | 16 | 3 | 92 |
| y11 | 196 | 26 | 70 | 0 | 0 | 0 | 0 | 22 | 8 | 0 | 78 |
| y12 | 113 | 3 | 43 | 0 | 0 | 0 | 0 | 15 | 8 | 0 | 52 |
| m01 | 97 | 8 | 32 | 0 | 0 | 0 | 0 | 17 | 5 | 0 | 40 |
| m02 | 137 | 5 | 63 | 0 | 0 | 0 | 0 | 21 | 4 | 0 | 48 |
| m03 | 98 | 4 | 47 | 0 | 0 | 0 | 0 | 9 | 1 | 0 | 38 |
| m04 | 102 | 10 | 25 | 0 | 0 | 0 | 0 | 19 | 9 | 0 | 48 |
| m05 | 119 | 5 | 40 | 0 | 0 | 0 | 0 | 18 | 3 | 0 | 56 |
| m06 | 124 | 6 | 49 | 0 | 0 | 0 | 0 | 16 | 1 | 0 | 53 |
| wa | 130 | 10 | 29 | 0 | 0 | 0 | 0 | 29 | 7 | 0 | 62 |
| wb | 156 | 8 | 52 | 0 | 0 | 0 | 0 | 32 | 15 | 0 | 64 |
| wc | 149 | 7 | 51 | 0 | 0 | 0 | 0 | 32 | 17 | 0 | 59 |
| n1 | 30 | 2 | 6 | 0 | 0 | 0 | 0 | 11 | 4 | 0 | 11 |
| fwd | 54 | 3 | 26 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 19 |
| **sum** | **1944** | **131** | **718** | **0** | **0** | **0** | **0** | **295** | **103** | **4** | **800** |

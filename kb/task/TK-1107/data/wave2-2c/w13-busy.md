# W-13 (P-SIG): the signals refused while a position is open — a count of what they were, K0N base

«Refused while busy» = engine trades of the K0N cell that the one-deposit first-come rule does not take (their entry falls inside the open first-come trade). **The deposit gate refuses 11 of 626 engine trades to 13.11 (K0N; K5N 535 -> 528 = 7). The plan's 112 (= 727 - 615, +18 % setups) is a different object: 727 is TK-1040's count of engine candidates incl. its warm-up windows y06 / y07 (686 without them), which TK-1040 says are its trades (TK-1056 `protocol-draft.md:89` -> `kb/task/TK-1040/data/report40.md:31, 33`, `TK-1040.md:20`).** The R12 check lines list the stage counts of this dump. **Only counts of what the refused rows were are printed; their outcome (net, kind, win / stop) is not read and not printed** (no outcome as a lever until the owner's word on leverage, O15). The class of the OPEN trade is the traded trade's own (stop / small minus / win by its net).

### W-13-a · by bucket (signal day)

| bucket | refused | same coin as the open trade | other coin | open trade is a stop | open trade is a small minus | open trade is a win | same level (same coin) |
|---|---|---|---|---|---|---|---|
| 2025-08 | 1 | 0 | 1 | 0 | 0 | 1 | 0 |
| 2025-09 | 1 | 0 | 1 | 0 | 1 | 0 | 0 |
| 2025-10 | 5 | 0 | 5 | 2 | 2 | 1 | 0 |
| 2025-11 | 1 | 0 | 1 | 0 | 1 | 0 | 0 |
| 2025-12 | 2 | 0 | 2 | 1 | 0 | 1 | 0 |
| **2025 sum (5 buckets)** | **10** | **0** | **10** | **3** | **4** | **3** | **0** |
| 2026-01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-09 | 1 | 0 | 1 | 0 | 0 | 1 | 0 |
| 2026-10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2026-11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| **2026 sum (11 buckets)** | **1** | **0** | **1** | **0** | **0** | **1** | **0** |
| **16 buckets sum** | **11** | **0** | **11** | **3** | **4** | **4** | **0** |
| 17th, 14.11-10.12 (seen, used up) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### W-13-b · by hour GMT+4 (signal hour): refused, and the traded K0N of the same hour beside it

| hour GMT+4 | refused 16 b. | traded 16 b. | refused 17th | traded 17th |
|---|---|---|---|---|
| 00 | 0 | 0 | 0 | 0 |
| 01 | 0 | 0 | 0 | 0 |
| 02 | 0 | 0 | 0 | 0 |
| 03 | 0 | 0 | 0 | 0 |
| 04 | 2 | 50 | 0 | 0 |
| 05 | 0 | 35 | 0 | 1 |
| 06 | 1 | 29 | 0 | 1 |
| 07 | 0 | 28 | 0 | 2 |
| 08 | 0 | 35 | 0 | 1 |
| 09 | 1 | 24 | 0 | 3 |
| 10 | 0 | 43 | 0 | 0 |
| 11 | 0 | 27 | 0 | 1 |
| 12 | 0 | 36 | 0 | 0 |
| 13 | 1 | 29 | 0 | 1 |
| 14 | 2 | 34 | 0 | 2 |
| 15 | 0 | 24 | 0 | 0 |
| 16 | 0 | 26 | 0 | 1 |
| 17 | 0 | 31 | 0 | 0 |
| 18 | 1 | 39 | 0 | 2 |
| 19 | 1 | 32 | 0 | 3 |
| 20 | 2 | 42 | 0 | 0 |
| 21 | 0 | 27 | 0 | 2 |
| 22 | 0 | 27 | 0 | 1 |
| 23 | 0 | 8 | 0 | 0 |
| **sum** | **11** | **626** | **0** | **21** |

### W-13-c · when in the open trade: minutes since the open trade's entry (age) and minutes until its exit (left), counts

| bin | age 16 b. | age 17th | left 16 b. | left 17th |
|---|---|---|---|---|
| < 1 min | 1 | 0 | 1 | 0 |
| 1-5 min | 2 | 0 | 4 | 0 |
| 5-15 min | 4 | 0 | 2 | 0 |
| 15-60 min | 2 | 0 | 4 | 0 |
| 1-4 h | 2 | 0 | 0 | 0 |
| 4-24 h | 0 | 0 | 0 | 0 |
| >= 24 h | 0 | 0 | 0 | 0 |
| **sum** | **11** | **0** | **11** | **0** |

### W-13-d · coins with 2 or more refused rows (16 buckets), and the count of distinct coins

| coin | refused rows |
|---|---|
| **distinct coins with a refused row** | **11** |
| **rows** | **11** |

### W-13-e · the open trade's exit kind (the traded trade's own `kind`), counts

| exit kind of the open trade | refused 16 b. | refused 17th |
|---|---|---|
| rt | 5 | 0 |
| stop | 3 | 0 |
| trail | 3 | 0 |

Check: refused 16 buckets 11 (the plan's 112 = 727 - 615 is TK-1040's engine-candidate count, not this gate), first-come traded 16 buckets 615; refused 17th 0; refused in the K0N cell that are K5N first-come trades: 1.

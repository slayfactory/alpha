# R10 (P-SIG): level families in the dump — events per month of each level kind, counts

Engine level sources present in the base build: pivot levels (the K0N base), `lx = 1` D (yesterday's high / low of the day UTC), `lx = 2` W (the last calendar UTC week), `lx = 3` P (centre of yesterday's highest-turnover volume-profile bin); round numbers and session extremes have no engine key: **not counted here** (the plan's route is the minute bars `/data/bars/m42`). Each family cell keeps the base signal filters (nc24 = 190 000, night skip with `fu = 1`) and the base exit keys; its engine trades are its OWN stand-alone portfolio (3 places). The merged columns pool the engine trades of the K0N base cell and of the family cell and apply the one-deposit first-come rule (entry >= the exit of the last kept; ties: base first) to the pool: «family kept» = family trades the deposit takes next to the base, «base kept» = base trades that survive (stand-alone base first-come: 615 in 16 buckets), the last column = the difference (negative = base trades displaced by a family trade that enters earlier). Counts only: no money is read, no per-trade value assumed, the family cells are not tuned. Plan reference: +1.0 pp needs +9 ... +14 trades a month at +0.07 ... +0.11 % a trade (модель).

### R10-a · pivot levels of the base by the number of pivot members at the signal (2 = pair, >= 3 = cascade): K0 stage / after night / traded K0N

| bucket | pair: K0 | pair: after night | pair: traded | cascade: K0 | cascade: after night | cascade: traded |
|---|---|---|---|---|---|---|
| 2025-08 | 73 | 69 | 30 | 1 | 1 | 0 |
| 2025-09 | 111 | 99 | 41 | 2 | 2 | 0 |
| 2025-10 | 205 | 192 | 76 | 1 | 1 | 0 |
| 2025-11 | 152 | 127 | 58 | 7 | 7 | 2 |
| 2025-12 | 84 | 81 | 38 | 3 | 3 | 2 |
| **2025 sum (5 buckets)** | **625** | **568** | **243** | **14** | **14** | **4** |
| 2026-01 | 84 | 76 | 32 | 1 | 1 | 1 |
| 2026-02 | 111 | 106 | 38 | 2 | 2 | 0 |
| 2026-03 | 73 | 69 | 29 | 1 | 1 | 1 |
| 2026-04 | 83 | 74 | 36 | 2 | 2 | 2 |
| 2026-05 | 103 | 98 | 46 | 0 | 0 | 0 |
| 2026-06 | 90 | 84 | 44 | 0 | 0 | 0 |
| 2026-07 | 61 | 57 | 30 | 2 | 2 | 1 |
| 2026-08 | 74 | 65 | 35 | 6 | 6 | 1 |
| 2026-09 | 81 | 80 | 31 | 1 | 1 | 0 |
| 2026-10 | 53 | 51 | 31 | 5 | 1 | 0 |
| 2026-11 | 36 | 36 | 10 | 2 | 2 | 0 |
| **2026 sum (11 buckets)** | **849** | **796** | **362** | **22** | **18** | **6** |
| **16 buckets sum** | **1 474** | **1 364** | **605** | **36** | **32** | **10** |
| 17th, 14.11-10.12 (seen, used up) | 58 | 53 | 20 | 2 | 2 | 1 |

### R10-b · family D (yesterday high / low): signals at the K0 stage / after night, own engine trades, merged with the base: family kept, base kept, base kept minus stand-alone base

| bucket | signals K0 stage | after night | engine trades (own portfolio) | merged: family kept | merged: base kept | merged: base kept minus stand-alone base (negative = displaced) |
|---|---|---|---|---|---|---|
| 2025-08 | 169 | 160 | 76 | 73 | 29 | -1 |
| 2025-09 | 339 | 331 | 155 | 143 | 39 | -2 |
| 2025-10 | 624 | 589 | 256 | 220 | 71 | -5 |
| 2025-11 | 551 | 540 | 257 | 208 | 53 | -7 |
| 2025-12 | 293 | 285 | 141 | 133 | 40 | 0 |
| **2025 sum (5 buckets)** | **1 976** | **1 905** | **885** | **777** | **232** | **-15** |
| 2026-01 | 231 | 215 | 119 | 103 | 29 | -4 |
| 2026-02 | 328 | 318 | 142 | 111 | 35 | -3 |
| 2026-03 | 255 | 245 | 114 | 110 | 30 | 0 |
| 2026-04 | 313 | 309 | 129 | 121 | 36 | -2 |
| 2026-05 | 249 | 232 | 104 | 99 | 45 | -1 |
| 2026-06 | 427 | 414 | 190 | 166 | 41 | -3 |
| 2026-07 | 309 | 305 | 137 | 130 | 31 | 0 |
| 2026-08 | 293 | 285 | 120 | 116 | 35 | -1 |
| 2026-09 | 316 | 311 | 122 | 118 | 30 | -1 |
| 2026-10 | 330 | 316 | 115 | 99 | 30 | -1 |
| 2026-11 | 136 | 134 | 48 | 46 | 10 | 0 |
| **2026 sum (11 buckets)** | **3 187** | **3 084** | **1 340** | **1 219** | **352** | **-16** |
| **16 buckets sum** | **5 163** | **4 989** | **2 225** | **1 996** | **584** | **-31** |
| 17th, 14.11-10.12 (seen, used up) | 263 | 253 | 111 | 98 | 19 | -2 |

### R10-c · family W (last UTC week): signals at the K0 stage / after night, own engine trades, merged with the base: family kept, base kept, base kept minus stand-alone base

| bucket | signals K0 stage | after night | engine trades (own portfolio) | merged: family kept | merged: base kept | merged: base kept minus stand-alone base (negative = displaced) |
|---|---|---|---|---|---|---|
| 2025-08 | 13 | 10 | 6 | 5 | 30 | 0 |
| 2025-09 | 36 | 36 | 14 | 14 | 41 | 0 |
| 2025-10 | 69 | 42 | 26 | 23 | 76 | 0 |
| 2025-11 | 52 | 49 | 19 | 19 | 58 | -2 |
| 2025-12 | 42 | 39 | 16 | 15 | 40 | 0 |
| **2025 sum (5 buckets)** | **212** | **176** | **81** | **76** | **245** | **-2** |
| 2026-01 | 24 | 24 | 17 | 17 | 33 | 0 |
| 2026-02 | 50 | 47 | 22 | 15 | 37 | -1 |
| 2026-03 | 31 | 28 | 17 | 16 | 30 | 0 |
| 2026-04 | 34 | 33 | 13 | 13 | 38 | 0 |
| 2026-05 | 26 | 26 | 12 | 12 | 46 | 0 |
| 2026-06 | 51 | 41 | 20 | 19 | 44 | 0 |
| 2026-07 | 24 | 24 | 12 | 12 | 31 | 0 |
| 2026-08 | 38 | 36 | 16 | 14 | 36 | 0 |
| 2026-09 | 26 | 23 | 8 | 7 | 30 | -1 |
| 2026-10 | 43 | 36 | 21 | 20 | 31 | 0 |
| 2026-11 | 19 | 19 | 7 | 7 | 10 | 0 |
| **2026 sum (11 buckets)** | **366** | **337** | **165** | **152** | **366** | **-2** |
| **16 buckets sum** | **578** | **513** | **246** | **228** | **611** | **-4** |
| 17th, 14.11-10.12 (seen, used up) | 50 | 41 | 16 | 16 | 21 | 0 |

### R10-d · family P (volume-profile centre): signals at the K0 stage / after night, own engine trades, merged with the base: family kept, base kept, base kept minus stand-alone base

| bucket | signals K0 stage | after night | engine trades (own portfolio) | merged: family kept | merged: base kept | merged: base kept minus stand-alone base (negative = displaced) |
|---|---|---|---|---|---|---|
| 2025-08 | 156 | 148 | 71 | 66 | 30 | 0 |
| 2025-09 | 310 | 305 | 131 | 115 | 41 | 0 |
| 2025-10 | 472 | 463 | 211 | 165 | 72 | -4 |
| 2025-11 | 377 | 374 | 163 | 136 | 60 | 0 |
| 2025-12 | 312 | 311 | 133 | 113 | 38 | -2 |
| **2025 sum (5 buckets)** | **1 627** | **1 601** | **709** | **595** | **241** | **-6** |
| 2026-01 | 237 | 236 | 115 | 102 | 31 | -2 |
| 2026-02 | 212 | 211 | 100 | 82 | 38 | 0 |
| 2026-03 | 182 | 179 | 78 | 75 | 29 | -1 |
| 2026-04 | 310 | 309 | 147 | 129 | 37 | -1 |
| 2026-05 | 248 | 246 | 111 | 103 | 46 | 0 |
| 2026-06 | 332 | 326 | 147 | 131 | 44 | 0 |
| 2026-07 | 207 | 206 | 107 | 102 | 31 | 0 |
| 2026-08 | 276 | 274 | 119 | 114 | 35 | -1 |
| 2026-09 | 267 | 267 | 119 | 109 | 30 | -1 |
| 2026-10 | 228 | 221 | 88 | 84 | 31 | 0 |
| 2026-11 | 70 | 70 | 29 | 25 | 10 | 0 |
| **2026 sum (11 buckets)** | **2 569** | **2 545** | **1 160** | **1 056** | **362** | **-6** |
| **16 buckets sum** | **4 196** | **4 146** | **1 869** | **1 651** | **603** | **-12** |
| 17th, 14.11-10.12 (seen, used up) | 199 | 195 | 78 | 74 | 21 | 0 |

### R10-e · the base's traded K0N per bucket, beside the need line

| bucket | traded K0N | need for +1.0 pp (plan, модель) |
|---|---|---|
| 2025-08 | 30 | +9 ... +14 a month |
| 2025-09 | 41 | +9 ... +14 a month |
| 2025-10 | 76 | +9 ... +14 a month |
| 2025-11 | 60 | +9 ... +14 a month |
| 2025-12 | 40 | +9 ... +14 a month |
| 2026-01 | 33 | +9 ... +14 a month |
| 2026-02 | 38 | +9 ... +14 a month |
| 2026-03 | 30 | +9 ... +14 a month |
| 2026-04 | 38 | +9 ... +14 a month |
| 2026-05 | 46 | +9 ... +14 a month |
| 2026-06 | 44 | +9 ... +14 a month |
| 2026-07 | 31 | +9 ... +14 a month |
| 2026-08 | 36 | +9 ... +14 a month |
| 2026-09 | 31 | +9 ... +14 a month |
| 2026-10 | 31 | +9 ... +14 a month |
| 2026-11 | 10 | +9 ... +14 a month |
| 17th (seen, used up) | 21 | +9 ... +14 a month |

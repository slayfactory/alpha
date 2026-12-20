# TK-1125 retune run F — the edge levels around the three centres (tune months only, Feb – Jul unread)

Cells 51 = 3 centres x (1 re-run of the centre + 16 edge cells). Units in words; S = the reducer's score, % of D0 = 10 000 $ per 30 days (Dec 1-18: its own 18 days, % of D0 for the block); month cell = positions · % of D0 · dd % of D0 · win rate % · longest loss run (median over the 4 phases).

## 0. Equality: the re-run centre cell against the stored stage-2 rows (all book columns except the cell id)

| edge cell | stored cell | book rows (part x block) | byte-equal rows | differing columns | S edge | S stored |
|---|---|---|---|---|---|---|
| edge:0 | s2:3916 | 12 | 10 | net_bps_fill: 2 rows, max abs diff 2.84e-14 | 7.2814 | 7.2814 |
| edge:30 | s2:3917 | 12 | 10 | net_bps_fill: 2 rows, max abs diff 1.42e-14 | 3.8898 | 3.8898 |
| edge:60 | s2:3941 | 12 | 8 | net_bps_fill: 4 rows, max abs diff 2.84e-14 | 6.9845 | 6.9845 |

## E1 — burst window W, seconds

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 75 s | stage-1 list 5…120 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 150 s | beyond the list | 8.11 | +0.83 | November 2026 | 517 | 4651 | 156 | 244 · 24.15 · 3.69 · 80.6 · 3 | 166 · 10.18 · 2.55 · 74.3 · 4 | 108 · 10.43 · 2.82 · 72.2 · 2 | none | none |
| s2:3916 | 180 s | beyond the list | 8.84 | +1.56 | November 2026 | 496 | 4587 | 153 | 232 · 23.64 · 3.69 · 81.1 · 3 | 158 · 10.17 · 2.56 · 74.4 · 4 | 105 · 10.53 · 2.82 · 72.0 · 2 | none | none |
| s2:3916 | 240 s | beyond the list | 9.56 | +2.28 | November 2026 | 465 | 4736 | 149 | 216 · 23.72 · 3.33 · 81.9 · 2 | 152 · 10.67 · 3.75 · 76.1 · 4 | 98 · 11.31 · 1.52 · 75.0 · 2 | none | none |
| s2:3917 (centre) | 75 s | stage-1 list 5…120 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 150 s | beyond the list | 5.29 | +1.40 | November 2026 | 454 | 4199 | 135 | 213 · 24.38 · 3.35 · 80.3 · 2 | 143 · 8.02 · 2.31 · 73.1 · 4 | 100 · 10.84 · 2.54 · 72.6 · 2 | none | none |
| s2:3917 | 180 s | beyond the list | 5.61 | +1.72 | November 2026 | 437 | 4217 | 131 | 204 · 24.52 · 3.24 · 80.7 · 2 | 138 · 7.95 · 2.31 · 73.8 · 4 | 96 · 10.82 · 2.54 · 72.6 · 2 | none | none |
| s2:3917 | 240 s | beyond the list | 6.53 | +2.64 | November 2026 | 411 | 4268 | 127 | 189 · 24.53 · 3.15 · 81.8 · 2 | 134 · 8.10 · 3.51 · 75.0 · 4 | 90 · 10.55 · 1.59 · 74.7 · 2 | none | none |
| s2:3941 (centre) | 75 s | stage-1 list 5…120 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 150 s | beyond the list | 7.81 | +0.82 | November 2026 | 508 | 4609 | 154 | 242 · 23.80 · 3.69 · 80.4 · 3 | 162 · 9.95 · 2.55 · 74.8 · 4 | 106 · 10.96 · 2.53 · 72.7 · 2 | none | none |
| s2:3941 | 180 s | beyond the list | 8.59 | +1.60 | November 2026 | 489 | 4544 | 151 | 230 · 23.29 · 3.69 · 80.9 · 3 | 156 · 9.99 · 2.56 · 74.8 · 4 | 103 · 11.48 · 1.82 · 72.7 · 2 | none | none |
| s2:3941 | 240 s | beyond the list | 9.40 | +2.41 | November 2026 | 457 | 4691 | 147 | 212 · 23.42 · 3.33 · 81.7 · 2 | 150 · 10.53 · 3.75 · 76.7 · 4 | 96 · 12.50 · 0.85 · 76.1 · 2 | none | none |

## E11 — known wicks needed to arm (count)

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 2 wicks | stage-1 list 1…3 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 0 wicks | beyond the list | 18.91 | +11.63 | November 2026 | 1024 | 8504 | 344 | 446 · 39.32 · 4.59 · 77.5 · 6 | 348 · 22.45 · 5.44 · 75.4 · 4 | 226 · 19.82 · 4.68 · 73.1 · 3 | none | none |
| s2:3917 (centre) | 2 wicks | stage-1 list 1…3 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 0 wicks | beyond the list | 16.01 | +12.12 | November 2026 | 874 | 7481 | 292 | 382 · 37.26 · 5.08 · 77.7 · 5 | 296 · 18.00 · 5.46 · 74.8 · 4 | 198 · 18.94 · 3.85 · 73.5 · 4 | none | none |
| s2:3941 (centre) | 2 wicks | stage-1 list 1…3 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 0 wicks | beyond the list | 19.41 | +12.43 | November 2026 | 1009 | 8385 | 341 | 440 · 38.83 · 4.61 · 77.4 · 6 | 341 · 22.15 · 5.43 · 75.4 · 4 | 224 · 20.42 · 4.31 · 73.4 · 3 | none | none |

## E12 — arming window, minutes

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 2880 min | stage-1 list 360…2880 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 4320 min | beyond the list | 15.10 | +7.81 | November 2026 | 702 | 6658 | 222 | 322 · 29.18 · 4.07 · 80.0 · 3 | 233 · 17.13 · 3.77 · 73.8 · 4 | 146 · 17.13 · 2.67 · 72.8 · 2 | none | none |
| s2:3916 | 5760 min | beyond the list | 11.95 | +4.67 | November 2026 | 736 | 6461 | 237 | 326 · 31.32 · 4.07 · 80.2 · 3 | 256 · 14.74 · 5.44 · 72.9 · 5 | 154 · 15.28 · 4.26 · 72.7 · 2 | none | none |
| s2:3917 (centre) | 2880 min | stage-1 list 360…2880 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 4320 min | beyond the list | 11.76 | +7.87 | November 2026 | 607 | 5995 | 188 | 275 · 29.40 · 3.68 · 79.4 · 3 | 200 · 13.64 · 3.52 · 73.6 · 4 | 130 · 17.66 · 2.00 · 74.1 · 2 | none | none |
| s2:3917 | 5760 min | beyond the list | 10.22 | +6.33 | November 2026 | 636 | 5828 | 202 | 279 · 31.52 · 3.68 · 79.6 · 3 | 218 · 11.17 · 5.46 · 72.9 · 4 | 136 · 15.46 · 3.40 · 73.4 · 2 | none | none |
| s2:3941 (centre) | 2880 min | stage-1 list 360…2880 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 4320 min | beyond the list | 14.57 | +7.58 | November 2026 | 690 | 6546 | 217 | 320 · 28.85 · 4.19 · 79.5 · 3 | 229 · 16.57 · 3.77 · 73.7 · 4 | 144 · 17.73 · 2.33 · 73.1 · 2 | none | none |
| s2:3941 | 5760 min | beyond the list | 11.89 | +4.91 | November 2026 | 724 | 6348 | 232 | 324 · 30.77 · 4.19 · 79.7 · 3 | 250 · 14.43 · 5.43 · 72.6 · 5 | 151 · 15.88 · 3.74 · 73.0 · 2 | none | none |

## K2 — factor f on the exit-centre gain (memory 1/(f·kg) seconds, f = 1 is the base's own centre)

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | f = 1 | stage-1 list 0.5…2 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | f = 0.25 | beyond the list | 13.71 | +6.43 | November 2026 | 574 | 7070 | 170 | 268 · 31.52 · 5.72 · 79.8 · 4 | 179 · 19.37 · 5.29 · 73.2 · 4 | 126 · 20.20 · 3.89 · 78.3 · 2 | none | (d) |
| s2:3917 (centre) | f = 1 | stage-1 list 0.5…2 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | f = 0.25 | beyond the list | 11.47 | +7.58 | November 2026 | 500 | 6417 | 152 | 229 · 30.58 · 5.79 · 80.8 · 4 | 156 · 16.88 · 4.31 · 73.7 · 4 | 112 · 20.64 · 3.56 · 80.1 · 3 | none | (d) |
| s2:3941 (centre) | f = 1 | stage-1 list 0.5…2 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | f = 0.25 | beyond the list | 12.82 | +5.83 | November 2026 | 566 | 7330 | 170 | 266 · 32.46 · 5.72 · 80.4 · 4 | 175 · 19.47 · 5.29 · 73.5 · 4 | 122 · 21.11 · 2.96 · 78.2 · 2 | none | (d) |

## K3 — innovation clip, in sigma

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 5 sigma | stage-1 list 2.5…6 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 2 sigma | beyond the list | 10.41 | +3.12 | November 2026 | 552 | 6010 | 167 | 260 · 28.92 · 3.97 · 80.0 · 4 | 172 · 15.87 · 3.47 · 76.3 · 3 | 124 · 17.59 · 2.98 · 75.3 · 2 | none | none |
| s2:3917 (centre) | 5 sigma | stage-1 list 2.5…6 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 2 sigma | beyond the list | 8.66 | +4.77 | November 2026 | 478 | 5802 | 138 | 224 · 29.65 · 3.55 · 80.0 · 3 | 148 · 14.64 · 3.46 · 75.7 · 3 | 105 · 18.23 · 2.69 · 77.2 · 3 | none | none |
| s2:3941 (centre) | 5 sigma | stage-1 list 2.5…6 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 2 sigma | beyond the list | 9.71 | +2.73 | November 2026 | 544 | 6229 | 164 | 260 · 29.47 · 3.74 · 80.5 · 4 | 170 · 15.35 · 3.47 · 76.6 · 3 | 122 · 18.19 · 2.07 · 74.9 · 2 | none | none |

## K4 — sigma window NW, seconds

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 1800 s | stage-1 list 600…3600 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 5400 s | beyond the list | 7.76 | +0.48 | November 2026 | 754 | 5486 | 228 | 352 · 33.01 · 7.73 · 78.6 · 4 | 241 · 12.01 · 4.26 · 75.6 · 4 | 167 · 9.36 · 5.54 · 72.4 · 4 | none | none |
| s2:3916 | 7200 s | beyond the list | 9.23 | +1.95 | November 2026 | 809 | 5801 | 252 | 382 · 35.52 · 6.58 · 78.8 · 3 | 257 · 11.84 · 4.97 · 74.8 · 4 | 170 · 10.34 · 6.76 · 73.6 · 4 | none | none |
| s2:3917 (centre) | 1800 s | stage-1 list 600…3600 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 5400 s | beyond the list | 2.32 | -1.57 | November 2026 | 662 | 4730 | 208 | 303 · 29.27 · 7.85 · 78.9 · 4 | 209 · 9.98 · 3.86 · 75.4 · 4 | 147 · 8.70 · 5.65 · 71.7 · 4 | none | none |
| s2:3917 | 7200 s | beyond the list | 2.67 | -1.22 | November 2026 | 702 | 4699 | 219 | 323 · 29.98 · 6.41 · 78.6 · 3 | 228 · 9.79 · 4.03 · 74.5 · 4 | 146 · 8.93 · 7.35 · 71.7 · 4 | none | none |
| s2:3941 (centre) | 1800 s | stage-1 list 600…3600 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 5400 s | beyond the list | 7.32 | +0.34 | November 2026 | 739 | 5654 | 225 | 345 · 36.55 · 3.09 · 78.4 · 4 | 236 · 11.13 · 4.29 · 75.4 · 4 | 164 · 9.17 · 5.42 · 72.3 · 4 | none | none |
| s2:3941 | 7200 s | beyond the list | 8.41 | +1.43 | November 2026 | 794 | 6049 | 248 | 377 · 39.95 · 3.64 · 78.5 · 3 | 250 · 11.26 · 4.75 · 74.7 · 4 | 166 · 10.31 · 6.39 · 73.5 · 4 | none | none |

## K5 — sigma floor, share of the price

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 0.0004 (0.04 % of the price) | stage-1 list 0.0001…0.0004 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 0.00005 (0.005 % of the price) | beyond the list | 7.32 | +0.03 | November 2026 | 608 | 5312 | 180 | 289 · 24.97 · 4.07 · 79.2 · 3 | 188 · 9.04 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | none | none |
| s2:3916 | 0.0008 (0.08 % of the price) | beyond the list | 6.87 | -0.41 | November 2026 | 606 | 5173 | 180 | 286 · 23.81 · 4.13 · 79.1 · 3 | 189 · 8.74 · 3.65 · 72.9 · 4 | 130 · 15.58 · 2.67 · 72.7 · 2 | none | none |
| s2:3917 (centre) | 0.0004 (0.04 % of the price) | stage-1 list 0.0001…0.0004 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 0.00005 (0.005 % of the price) | beyond the list | 3.92 | +0.03 | November 2026 | 526 | 4572 | 158 | 246 · 25.30 · 3.71 · 78.2 · 3 | 161 · 7.48 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | none | none |
| s2:3917 | 0.0008 (0.08 % of the price) | beyond the list | 3.60 | -0.29 | November 2026 | 522 | 4422 | 158 | 244 · 23.97 · 3.85 · 78.1 · 3 | 162 · 7.29 · 3.40 · 72.1 · 4 | 116 · 16.18 · 2.00 · 74.3 · 2 | none | none |
| s2:3941 (centre) | 0.0004 (0.04 % of the price) | stage-1 list 0.0001…0.0004 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 0.00005 (0.005 % of the price) | beyond the list | 7.02 | +0.03 | November 2026 | 598 | 5229 | 179 | 286 · 24.42 · 4.19 · 78.7 · 3 | 185 · 8.79 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | none | none |
| s2:3941 | 0.0008 (0.08 % of the price) | beyond the list | 6.58 | -0.41 | November 2026 | 596 | 5091 | 179 | 283 · 23.26 · 4.33 · 78.6 · 3 | 186 · 8.48 · 3.65 · 73.0 · 4 | 128 · 16.18 · 2.37 · 73.1 · 2 | none | none |

## E6 — ladder scale (a factor on every rung multiple)

| centre | value | where the value sits | S | dS vs centre | lowest block | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | (b) (c) (h) would remove | (a) (d) (e) reject |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | 0.5 x | stage-1 list 0.5…2 | 7.28 | — | November 2026 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | — | — |
| s2:3916 | 0.25 x | beyond the list | 5.24 | -2.04 | November 2026 | 1100 | 7694 | 329 | 516 · 50.28 · 6.46 · 79.6 · 4 | 334 · 7.34 · 6.74 · 70.3 · 8 | 241 · 18.53 · 7.02 · 71.2 · 4 | none | none |
| s2:3917 (centre) | 0.5 x | stage-1 list 0.5…2 | 3.89 | — | November 2026 | 524 | 4471 | 158 | 245 · 24.19 · 3.71 · 78.2 · 3 | 161 · 7.45 · 3.40 · 72.1 · 4 | 116 · 16.21 · 2.00 · 74.8 · 2 | — | — |
| s2:3917 | 0.25 x | beyond the list | 2.31 | -1.58 | November 2026 | 958 | 7190 | 288 | 446 · 47.16 · 6.40 · 78.9 · 4 | 299 · 6.30 · 6.31 · 69.7 · 6 | 210 · 17.42 · 6.07 · 71.9 · 4 | none | none |
| s2:3941 (centre) | 0.5 x | stage-1 list 0.5…2 | 6.98 | — | November 2026 | 597 | 5131 | 179 | 285 · 23.46 · 4.19 · 78.6 · 3 | 185 · 8.76 · 3.65 · 72.9 · 4 | 128 · 16.20 · 2.37 · 73.1 · 2 | — | — |
| s2:3941 | 0.25 x | beyond the list | 4.79 | -2.19 | November 2026 | 1084 | 7514 | 324 | 509 · 49.32 · 6.61 · 79.6 · 4 | 330 · 7.37 · 6.74 · 69.9 · 8 | 237 · 18.32 · 7.03 · 71.2 · 4 | none | none |

## Does the best value move past the old end (label, not a verdict)

Rule (ours, written before the numbers): per centre the best new level of the axis by S. «beats» = its S is above the centre's own S; «clears the band» = the gain is above the centre's phase band of its lowest block (band hi − lo of the month % over the 4 phases), the only noise yardstick the book has for one cell. Word: «yes» = beats in 3 of 3 AND clears in 3 of 3; «inside the band» = beats in 3 of 3, clears in fewer; «partly» = beats in 1 – 2 of 3; «no» = 0 of 3. The three centres are one lattice cluster (L-1043), so 3 of 3 is one finding with three names. «top of the new range» = the best level is the largest (or smallest) tested, so the new end may be an edge again.

| axis | unit | beats the centre | clears the band | moves past the old end | best level at the top of the new range | best new level: centre : value : dS | centre's band, % |
|---|---|---|---|---|---|---|---|
| E1 | burst window W, seconds | 3 of 3 | 0 of 3 | inside the band | yes | s2:3916:240:+2.28 · s2:3917:240:+2.64 · s2:3941:240:+2.41 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| E11 | known wicks needed to arm (count) | 3 of 3 | 3 of 3 | yes | one level | s2:3916:0:+11.63 · s2:3917:0:+12.12 · s2:3941:0:+12.43 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| E12 | arming window, minutes | 3 of 3 | 3 of 3 | yes | yes | s2:3916:4320:+7.81 · s2:3917:4320:+7.87 · s2:3941:4320:+7.58 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| K2 | factor f on the exit-centre gain (memory 1/(f·kg) seconds, f = 1 is the base's own centre) | 3 of 3 | 3 of 3 | yes | one level | s2:3916:0.25:+6.43 · s2:3917:0.25:+7.58 · s2:3941:0.25:+5.83 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| K3 | innovation clip, in sigma | 3 of 3 | 0 of 3 | inside the band | one level | s2:3916:2:+3.12 · s2:3917:2:+4.77 · s2:3941:2:+2.73 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| K4 | sigma window NW, seconds | 2 of 3 | 0 of 3 | partly | yes | s2:3916:7200:+1.95 · s2:3917:7200:-1.22 · s2:3941:7200:+1.43 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| K5 | sigma floor, share of the price | 3 of 3 | 0 of 3 | inside the band | yes | s2:3916:0.00005:+0.03 · s2:3917:0.00005:+0.03 · s2:3941:0.00005:+0.03 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |
| E6 | ladder scale (a factor on every rung multiple) | 0 of 3 | 0 of 3 | no | one level | s2:3916:0.25:-2.04 · s2:3917:0.25:-1.58 · s2:3941:0.25:-2.19 | s2:3916:3.46 · s2:3917:7.12 · s2:3941:3.55 |

## Pair E1 (burst window, seconds) x E11 (known wicks needed to arm = 0), at the new ends

| centre | E1 (s) | E11 (wicks) | S | dS vs centre | lowest block | positions | net $ (tune) | October | November | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|---|
| s2:3916 | 150 | 0 | 17.71 | +10.43 | November 2026 | 894 | 7779 | 388 · 36.38 · 4.63 · 77.7 · 6 | 306 · 23.66 · 4.13 · 77.8 · 4 | 201 · 16.43 · 3.60 · 74.6 · 3 |
| s2:3916 | 180 | 0 | 18.54 | +11.25 | November 2026 | 862 | 7461 | 370 · 34.05 · 5.47 · 77.9 · 6 | 297 · 22.78 · 4.13 · 77.1 · 5 | 194 · 16.59 · 3.34 · 74.8 · 3 |
| s2:3916 | 240 | 0 | 17.04 | +9.76 | November 2026 | 814 | 7374 | 349 · 35.13 · 5.12 · 78.5 · 5 | 283 · 21.24 · 4.08 · 78.3 · 4 | 182 · 17.66 · 2.15 · 76.1 · 3 |
| s2:3917 | 150 | 0 | 14.14 | +10.25 | November 2026 | 778 | 6821 | 340 · 34.89 · 4.34 · 78.2 · 6 | 262 · 18.81 · 4.13 · 76.5 · 4 | 180 · 15.69 · 2.50 · 74.7 · 4 |
| s2:3917 | 180 | 0 | 13.30 | +9.41 | November 2026 | 750 | 6500 | 324 · 33.79 · 5.71 · 78.1 · 6 | 254 · 17.58 · 4.13 · 76.1 · 5 | 174 · 15.79 · 2.39 · 75.2 · 3 |
| s2:3917 | 240 | 0 | 11.27 | +7.38 | November 2026 | 710 | 6354 | 305 · 34.18 · 5.54 · 79.0 · 4 | 244 · 15.85 · 3.93 · 76.8 · 4 | 163 · 15.50 · 2.20 · 76.2 · 3 |
| s2:3941 | 150 | 0 | 18.58 | +11.59 | November 2026 | 882 | 7685 | 383 · 36.05 · 4.67 · 77.5 · 6 | 302 · 23.35 · 4.13 · 77.6 · 4 | 199 · 17.03 · 3.41 · 74.9 · 3 |
| s2:3941 | 180 | 0 | 18.38 | +11.39 | November 2026 | 852 | 7377 | 366 · 33.56 · 5.51 · 77.6 · 6 | 292 · 22.46 · 4.13 · 76.9 · 5 | 192 · 17.20 · 3.08 · 75.1 · 3 |
| s2:3941 | 240 | 0 | 16.39 | +9.41 | November 2026 | 802 | 7285 | 343 · 34.65 · 5.21 · 78.4 · 5 | 278 · 20.68 · 4.08 · 78.4 · 4 | 180 · 18.83 · 1.95 · 76.8 · 3 |

## What the labels (b), (c), (h) would have removed (registered reading of the bars; a cell is removed whole; positions = the 3 tune months, median phase; net $ = the reducer's tune net, the cells are alternatives, so the sum is a size indicator only)

| bar | cells failing | positions in those cells | net $ in those cells | edge cell ids |
|---|---|---|---|---|
| (b) positions per 30 days in every tune block of every phase < 100 (ours; a label under В-350) | 0 of 48 | 0 of 32850 | 0 of 290,817 | — |
| (c) net $ without the 3 best coins < 0 (ours; a label under В-350) | 0 of 48 | 0 of 32850 | 0 of 290,817 | — |
| (h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's (ours; a label under В-350) | 0 of 48 | 0 of 32850 | 0 of 290,817 | — |
| (a) net $ < 0 in a tune block of some phase (rejects as registered) | 0 of 48 | 0 of 32850 | 0 of 290,817 | — |
| (d) end-of-tape exits too many (ours F10 levels; rejects as registered) | 3 of 48 | 1640 of 32850 | 20,816 of 290,817 | 7, 37, 67 |
| (e) peak open notional above D0 = 10 000 $ (his «без плеча» rule, our value; rejects as registered) | 0 of 48 | 0 of 32850 | 0 of 290,817 | — |

### The cells that fail at least one bar (registered reading)

| centre | moved | failing bars | S | positions | pos/30d min | net $ (tune) | edge cell |
|---|---|---|---|---|---|---|---|
| s2:3916 | K2=0.25 | d | 13.71 | 574 | 170 | 7070 | 7 |
| s2:3917 | K2=0.25 | d | 11.47 | 500 | 152 | 6417 | 37 |
| s2:3941 | K2=0.25 | d | 12.82 | 566 | 170 | 7330 | 67 |

### The cells refused by (d) (rejects as registered): end-of-tape exits in them (3 tune months, median phase)

| centre | moved | edge cell | fills | end-of-tape exits | % of fills | net $ | net $ of end-of-tape exits | % of |net| |
|---|---|---|---|---|---|---|---|---|
| s2:3916 | K2=0.25 | 7 | 1141 | 21 | 1.8 | 7,070 | -962 | 13.6 |
| s2:3917 | K2=0.25 | 37 | 984 | 21 | 2.1 | 6,417 | -926 | 14.4 |
| s2:3941 | K2=0.25 | 67 | 1123 | 20 | 1.8 | 7,330 | -967 | 13.2 |

## Where the gain sits: the centre's lowest block, cells with S above their centre's (3 best coins of the block taken out; median phase)

| centre | moved | block | positions | net $ | net $ without the 3 best coins | share of net held by the 3 best coins, % | d positions | d net $ | d net $ without the 3 best coins |
|---|---|---|---|---|---|---|---|---|---|
| s2:3916 (centre) | — | 2026-11 | 188 | 901 | 307 | 66 | — | — | — |
| s2:3916 | E1=150 | 2026-11 | 166 | 1,018 | 419 | 59 | -23 | +117 | +111 |
| s2:3916 | E1=180 | 2026-11 | 158 | 1,017 | 422 | 59 | -30 | +116 | +115 |
| s2:3916 | E1=240 | 2026-11 | 152 | 1,067 | 328 | 69 | -36 | +166 | +21 |
| s2:3916 | E11=0 | 2026-11 | 348 | 2,245 | 1,145 | 49 | +159 | +1,343 | +838 |
| s2:3916 | E12=4320 | 2026-11 | 233 | 1,713 | 744 | 57 | +44 | +812 | +437 |
| s2:3916 | E12=5760 | 2026-11 | 256 | 1,474 | 578 | 61 | +68 | +573 | +271 |
| s2:3916 | K2=0.25 | 2026-11 | 179 | 1,937 | 496 | 74 | -10 | +1,035 | +188 |
| s2:3916 | K3=2 | 2026-11 | 172 | 1,587 | 398 | 75 | -17 | +686 | +91 |
| s2:3916 | K4=5400 | 2026-11 | 241 | 1,201 | 322 | 73 | +52 | +300 | +15 |
| s2:3916 | K4=7200 | 2026-11 | 257 | 1,184 | 150 | 87 | +68 | +283 | -158 |
| s2:3916 | K5=0.00005 | 2026-11 | 188 | 904 | 310 | 66 | +0 | +3 | +3 |
| s2:3916 | E1=150+E11=0 | 2026-11 | 306 | 2,366 | 1,241 | 48 | +118 | +1,465 | +934 |
| s2:3916 | E1=180+E11=0 | 2026-11 | 297 | 2,278 | 1,179 | 48 | +108 | +1,377 | +872 |
| s2:3916 | E1=240+E11=0 | 2026-11 | 283 | 2,124 | 1,139 | 46 | +94 | +1,223 | +832 |
| s2:3917 (centre) | — | 2026-11 | 161 | 745 | 115 | 85 | — | — | — |
| s2:3917 | E1=150 | 2026-11 | 143 | 802 | 223 | 72 | -18 | +57 | +108 |
| s2:3917 | E1=180 | 2026-11 | 138 | 795 | 233 | 71 | -24 | +50 | +118 |
| s2:3917 | E1=240 | 2026-11 | 134 | 810 | 153 | 81 | -28 | +65 | +38 |
| s2:3917 | E11=0 | 2026-11 | 296 | 1,800 | 837 | 53 | +134 | +1,055 | +722 |
| s2:3917 | E12=4320 | 2026-11 | 200 | 1,364 | 545 | 60 | +39 | +619 | +430 |
| s2:3917 | E12=5760 | 2026-11 | 218 | 1,117 | 380 | 66 | +56 | +372 | +265 |
| s2:3917 | K2=0.25 | 2026-11 | 156 | 1,688 | 371 | 78 | -5 | +942 | +256 |
| s2:3917 | K3=2 | 2026-11 | 148 | 1,464 | 405 | 72 | -13 | +719 | +290 |
| s2:3917 | K5=0.00005 | 2026-11 | 161 | 748 | 116 | 84 | +0 | +3 | +1 |
| s2:3917 | E1=150+E11=0 | 2026-11 | 262 | 1,881 | 942 | 50 | +101 | +1,136 | +827 |
| s2:3917 | E1=180+E11=0 | 2026-11 | 254 | 1,758 | 888 | 49 | +93 | +1,013 | +773 |
| s2:3917 | E1=240+E11=0 | 2026-11 | 244 | 1,585 | 853 | 46 | +83 | +840 | +738 |
| s2:3941 (centre) | — | 2026-11 | 185 | 876 | 297 | 66 | — | — | — |
| s2:3941 | E1=150 | 2026-11 | 162 | 995 | 425 | 57 | -24 | +119 | +128 |
| s2:3941 | E1=180 | 2026-11 | 156 | 999 | 433 | 57 | -29 | +123 | +136 |
| s2:3941 | E1=240 | 2026-11 | 150 | 1,053 | 343 | 67 | -34 | +177 | +46 |
| s2:3941 | E11=0 | 2026-11 | 341 | 2,215 | 1,136 | 49 | +156 | +1,339 | +839 |
| s2:3941 | E12=4320 | 2026-11 | 229 | 1,657 | 684 | 59 | +44 | +781 | +387 |
| s2:3941 | E12=5760 | 2026-11 | 250 | 1,443 | 532 | 63 | +64 | +567 | +235 |
| s2:3941 | K2=0.25 | 2026-11 | 175 | 1,947 | 388 | 80 | -10 | +1,071 | +91 |
| s2:3941 | K3=2 | 2026-11 | 170 | 1,535 | 374 | 76 | -14 | +659 | +77 |
| s2:3941 | K4=5400 | 2026-11 | 236 | 1,113 | 265 | 76 | +50 | +237 | -32 |
| s2:3941 | K4=7200 | 2026-11 | 250 | 1,126 | 85 | 92 | +64 | +250 | -212 |
| s2:3941 | K5=0.00005 | 2026-11 | 185 | 879 | 301 | 66 | +0 | +3 | +3 |
| s2:3941 | E1=150+E11=0 | 2026-11 | 302 | 2,335 | 1,234 | 47 | +116 | +1,459 | +937 |
| s2:3941 | E1=180+E11=0 | 2026-11 | 292 | 2,246 | 1,177 | 48 | +106 | +1,370 | +880 |
| s2:3941 | E1=240+E11=0 | 2026-11 | 278 | 2,068 | 1,119 | 46 | +94 | +1,192 | +822 |

Admitted: registered reading 45 of 48 new cells, label reading 45 of 48.


# TK-964 step 3 — rules picked on one year, checked on the other (prereg PS-1244)

126 single-property rules + model M, × 2 bases × 2 directions. Key metrics: max d · WR % · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R. Removed: stops (exp.) · small (exp.) · wins (exp.), expected = random removal of the same count. enr = stop enrichment (share of stops removed / share of trades removed); senr = the same for small minuses.

## K0: pick on 2025 → check on 2026

Base 2025: 236 · 52 · 1.24 · 2 · 9 · 296 · 62·-2248 · 234·-680 · 1.10; base 2026: 44 · 56 · 2.10 · 2 · 8 · 198 · 36·-1353 · 162·-454 · 1.10.

Eligible on 2025: 3 of 126 rules; stop-enriched on 2026: 2 of 3.

| rule | 2025: cut % · enr · senr · Sharpe · max d | 2026: cut % · enr · senr · Sharpe · max d | 2026 removed stops · small · wins (exp.) | cell on 2026 |
|---|---|---|---|---|
| M logistic top 10 % (AUC 2025 0.75, 2026 0.50) | 10 · 2.88 · 0.85 · 2.64 · 57 | 10 · 0.83 · 0.61 · 1.19 · 95 | 3 (3.6) · 10 (16.3) · 32 (25.1) | false+ |
| setup age min < 180 | 25 · 1.66 · 0.88 · 2.15 · 107 | 24 · 1.03 · 0.96 · 1.05 · 84 | 9 (8.8) · 38 (39.4) · 62 (60.8) | stops true+, money false+ |
| hour GMT+4 00–04 | 8 · 1.53 · 1.16 · 1.77 · 98 | 8 · 1.96 · 1.16 · 2.38 · 68 | 6 (3.1) · 16 (13.7) · 16 (21.2) | stops true+, money false+ |
| hour GMT+4 08–12 | 12 · 1.63 · 0.94 · 1.29 · 227 | 23 · 0.73 · 0.89 · 1.11 · 108 | 6 (8.2) · 33 (36.9) · 63 (56.9) | false+ |

### K0 picks on 2025: key metrics both years, ΔΣ day-block 90 % on 2026

| rule | year | key metrics | removed stops · small · wins (exp.) | ΔΣ $ [90 %] |
|---|---|---|---|---|
| base | 2025 | 236 · 52 · 1.24 · 2 · 9 · 296 · 62·-2248 · 234·-680 · 1.10 | — | — |
| base | 2026 | 44 · 56 · 2.10 · 2 · 8 · 198 · 36·-1353 · 162·-454 · 1.10 | — | — |
| setup age min < 180 | 2025 | 107 · 53 · 2.15 · 2 · 8 · 218 · 36·-1316 · 182·-532 · 1.26 | 26 (15.6) · 52 (59.0) · 77 (80.4) | +201 [-217; +625] |
| setup age min < 180 | 2026 | 84 · 55 · 1.05 · 1 · 6 · 151 · 27·-1022 · 124·-344 · 0.97 | 9 (8.8) · 38 (39.4) · 62 (60.8) | -414 [-734; -84] |
| hour GMT+4 00–04 | 2025 | 98 · 53 · 1.77 · 2 · 8 · 265 · 54·-1965 · 211·-612 · 1.15 | 8 (5.2) · 23 (19.8) · 21 (27.0) | +205 [+19; +420] |
| hour GMT+4 00–04 | 2026 | 68 · 57 · 2.38 · 2 · 6 · 176 · 30·-1156 · 146·-408 · 1.11 | 6 (3.1) · 16 (13.7) · 16 (21.2) | +53 [-125; +226] |
| hour GMT+4 08–12 | 2025 | 227 · 52 · 1.29 · 2 · 8 · 258 · 50·-1840 · 208·-604 · 1.11 | 12 (7.4) · 26 (27.8) · 35 (37.9) | -0 [-270; +267] |
| hour GMT+4 08–12 | 2026 | 108 · 54 · 1.11 · 2 · 7 · 159 · 30·-1164 · 129·-351 · 1.04 | 6 (8.2) · 33 (36.9) · 63 (56.9) | -367 [-574; -165] |
| M logistic top 10 % (AUC 2025 0.75, 2026 0.50) | 2025 | 57 · 53 · 2.64 · 2 · 8 · 258 · 44·-1635 · 214·-627 · 1.29 | 18 (6.3) · 20 (23.6) · 24 (32.2) | +545 [+289; +844] |
| M logistic top 10 % (AUC 2025 0.75, 2026 0.50) | 2026 | 95 · 54 · 1.19 · 2 · 8 · 185 · 33·-1257 · 152·-429 · 1.03 | 3 (3.6) · 10 (16.3) · 32 (25.1) | -335 [-542; -161] |

## K0: pick on 2026 → check on 2025

Base 2026: 44 · 56 · 2.10 · 2 · 8 · 198 · 36·-1353 · 162·-454 · 1.10; base 2025: 236 · 52 · 1.24 · 2 · 9 · 296 · 62·-2248 · 234·-680 · 1.10.

Eligible on 2026: 2 of 126 rules; stop-enriched on 2025: 2 of 2.

| rule | 2026: cut % · enr · senr · Sharpe · max d | 2025: cut % · enr · senr · Sharpe · max d | 2025 removed stops · small · wins (exp.) | cell on 2025 |
|---|---|---|---|---|
| M logistic top 10 % (AUC 2026 0.77, 2025 0.51) | 10 · 3.04 · 1.04 · 3.44 · 35 | 35 · 0.92 · 1.06 · 1.09 · 115 | 20 (21.8) · 87 (82.2) · 109 (112.0) | false+ |
| coin 240 h ret ≥ -0.88 | 22 · 1.89 · 1.12 · 3.11 · 37 | 27 · 1.02 · 1.08 · 1.18 · 110 | 17 (16.7) · 68 (63.2) · 81 (86.1) | stops true+, money false+ |
| hour GMT+4 00–04 | 8 · 1.96 · 1.16 · 2.38 · 68 | 8 · 1.53 · 1.16 · 1.77 · 98 | 8 (5.2) · 23 (19.8) · 21 (27.0) | **true+** |

### K0 picks on 2026: key metrics both years, ΔΣ day-block 90 % on 2025

| rule | year | key metrics | removed stops · small · wins (exp.) | ΔΣ $ [90 %] |
|---|---|---|---|---|
| base | 2025 | 236 · 52 · 1.24 · 2 · 9 · 296 · 62·-2248 · 234·-680 · 1.10 | — | — |
| base | 2026 | 44 · 56 · 2.10 · 2 · 8 · 198 · 36·-1353 · 162·-454 · 1.10 | — | — |
| coin 240 h ret ≥ -0.88 | 2025 | 110 · 53 · 1.18 · 2 · 8 · 211 · 45·-1678 · 166·-501 · 1.07 | 17 (16.7) · 68 (63.2) · 81 (86.1) | -96 [-447; +242] |
| coin 240 h ret ≥ -0.88 | 2026 | 37 · 59 · 3.11 · 2 · 6 · 143 · 21·-828 · 122·-352 · 1.24 | 15 (8.0) · 40 (35.8) · 44 (55.2) | +229 [-68; +489] |
| hour GMT+4 00–04 | 2025 | 98 · 53 · 1.77 · 2 · 8 · 265 · 54·-1965 · 211·-612 · 1.15 | 8 (5.2) · 23 (19.8) · 21 (27.0) | +205 [+24; +415] |
| hour GMT+4 00–04 | 2026 | 68 · 57 · 2.38 · 2 · 6 · 176 · 30·-1156 · 146·-408 · 1.11 | 6 (3.1) · 16 (13.7) · 16 (21.2) | +53 [-121; +226] |
| M logistic top 10 % (AUC 2026 0.77, 2025 0.51) | 2025 | 115 · 53 · 1.09 · 2 · 7 · 189 · 42·-1552 · 147·-411 · 1.08 | 20 (21.8) · 87 (82.2) · 109 (112.0) | -155 [-630; +285] |
| M logistic top 10 % (AUC 2026 0.77, 2025 0.51) | 2026 | 35 · 58 · 3.44 · 2 · 6 · 170 · 25·-929 · 145·-408 · 1.31 | 11 (3.6) · 17 (16.3) · 17 (25.1) | +357 [+140; +607] |

## K5N: pick on 2025 → check on 2026

Base 2025: 100 · 53 · 0.98 · 2 · 8 · 211 · 44·-1643 · 167·-489 · 1.03; base 2026: 39 · 60 · 3.53 · 2 · 6 · 134 · 20·-765 · 114·-307 · 1.30.

Eligible on 2025: 4 of 126 rules; stop-enriched on 2026: 3 of 4.

| rule | 2025: cut % · enr · senr · Sharpe · max d | 2026: cut % · enr · senr · Sharpe · max d | 2026 removed stops · small · wins (exp.) | cell on 2026 |
|---|---|---|---|---|
| setup age min < 180 | 26 · 1.87 · 0.91 · 2.29 · 88 | 25 · 1.43 · 0.93 · 2.87 · 71 | 7 (4.9) · 26 (28.0) · 50 (50.1) | stops true+, money false+ |
| M logistic top 10 % (AUC 2025 0.75, 2026 0.53) | 10 · 2.95 · 0.72 · 1.99 · 84 | 22 · 0.93 · 0.81 · 2.66 · 55 | 4 (4.3) · 20 (24.6) · 49 (44.1) | false+ |
| BTC / MA30 < -0.053 | 23 · 1.50 · 0.90 · 1.32 · 97 | 28 · 1.42 · 1.00 · 3.90 · 35 | 8 (5.6) · 32 (32.0) · 55 (57.3) | **true+** |
| coin 7-d return < -0.0865 | 20 · 1.51 · 0.95 · 1.22 · 160 | 21 · 1.17 · 0.86 · 2.80 · 68 | 5 (4.3) · 21 (24.3) · 46 (43.5) | stops true+, money false+ |
| hour GMT+4 08–12 | 14 · 1.76 · 0.93 · 1.11 · 115 | 26 · 0.78 · 0.89 · 2.47 · 64 | 4 (5.1) · 26 (29.3) · 57 (52.5) | false+ |

### K5N picks on 2025: key metrics both years, ΔΣ day-block 90 % on 2026

| rule | year | key metrics | removed stops · small · wins (exp.) | ΔΣ $ [90 %] |
|---|---|---|---|---|
| base | 2025 | 100 · 53 · 0.98 · 2 · 8 · 211 · 44·-1643 · 167·-489 · 1.03 | — | — |
| base | 2026 | 39 · 60 · 3.53 · 2 · 6 · 134 · 20·-765 · 114·-307 · 1.30 | — | — |
| setup age min < 180 | 2025 | 88 · 55 · 2.29 · 1 · 6 · 151 · 23·-870 · 128·-381 · 1.24 | 21 (11.2) · 39 (42.7) · 55 (61.1) | +287 [-45; +637] |
| setup age min < 180 | 2026 | 71 · 60 · 2.87 · 1 · 4 · 101 · 13·-498 · 88·-236 · 1.24 | 7 (4.9) · 26 (28.0) · 50 (50.1) | -385 [-692; -72] |
| BTC / MA30 < -0.053 | 2025 | 97 · 53 · 1.32 · 2 · 7 · 162 · 29·-1101 · 133·-397 · 1.11 | 15 (10.0) · 34 (37.9) · 53 (54.2) | +60 [-253; +420] |
| BTC / MA30 < -0.053 | 2026 | 35 · 61 · 3.90 · 1 · 6 · 94 · 12·-420 · 82·-215 · 1.57 | 8 (5.6) · 32 (32.0) · 55 (57.3) | -101 [-420; +198] |
| coin 7-d return < -0.0865 | 2025 | 160 · 54 · 1.22 · 2 · 7 · 167 · 31·-1157 · 136·-393 · 1.07 | 13 (8.6) · 31 (32.7) · 44 (46.7) | +44 [-293; +379] |
| coin 7-d return < -0.0865 | 2026 | 68 · 59 · 2.80 · 2 · 5 · 108 · 15·-602 · 93·-268 · 1.25 | 5 (4.3) · 21 (24.3) · 46 (43.5) | -321 [-582; -98] |
| M logistic top 10 % (AUC 2025 0.75, 2026 0.53) | 2025 | 84 · 54 · 1.99 · 2 · 7 · 186 · 31·-1191 · 155·-449 · 1.19 | 13 (4.4) · 12 (16.7) · 20 (23.9) | +315 [+86; +582] |
| M logistic top 10 % (AUC 2025 0.75, 2026 0.53) | 2026 | 55 · 58 · 2.66 · 2 · 6 · 110 · 16·-637 · 94·-263 · 1.27 | 4 (4.3) · 20 (24.6) · 49 (44.1) | -332 [-507; -141] |

## K5N: pick on 2026 → check on 2025

Base 2026: 39 · 60 · 3.53 · 2 · 6 · 134 · 20·-765 · 114·-307 · 1.30; base 2025: 100 · 53 · 0.98 · 2 · 8 · 211 · 44·-1643 · 167·-489 · 1.03.

Eligible on 2026: 5 of 126 rules; stop-enriched on 2025: 0 of 5.

| rule | 2026: cut % · enr · senr · Sharpe · max d | 2025: cut % · enr · senr · Sharpe · max d | 2025 removed stops · small · wins (exp.) | cell on 2025 |
|---|---|---|---|---|
| coin OI down | 22 · 1.80 · 1.38 · 4.65 · 19 | 26 · 0.96 · 0.90 · 0.15 · 165 | 11 (11.4) · 39 (43.4) · 67 (62.1) | false+ |
| M logistic top 10 % (AUC 2026 0.84, 2025 0.48) | 10 · 2.98 · 0.96 · 4.40 · 18 | 9 · 0.52 · 0.83 · 0.93 · 100 | 2 (3.8) · 12 (14.5) · 25 (20.7) | false+ |
| coin 7-d return ≥ 0.47 | 29 · 1.57 · 1.04 · 4.32 · 36 | 21 · 0.75 · 1.15 · 0.73 · 171 | 7 (9.4) · 41 (35.6) · 48 (51.0) | false+ |
| signal dist / zone ≥ 0.99 | 23 · 1.73 · 1.06 · 4.10 · 57 | 26 · 0.70 · 0.99 · 0.70 · 171 | 8 (11.4) · 43 (43.4) · 66 (62.1) | false+ |
| trades 60 min ≥ 30634 | 21 · 1.69 · 0.80 · 3.79 · 55 | 22 · 0.72 · 0.81 · 0.52 · 186 | 7 (9.8) · 30 (37.1) · 63 (53.1) | false+ |
| coin 240 h ret ≥ -0.88 | 19 · 1.82 · 1.14 · 3.79 · 39 | 21 · 0.87 · 1.12 · 1.01 · 115 | 8 (9.2) · 39 (34.9) · 47 (49.9) | false+ |

### K5N picks on 2026: key metrics both years, ΔΣ day-block 90 % on 2025

| rule | year | key metrics | removed stops · small · wins (exp.) | ΔΣ $ [90 %] |
|---|---|---|---|---|
| base | 2025 | 100 · 53 · 0.98 · 2 · 8 · 211 · 44·-1643 · 167·-489 · 1.03 | — | — |
| base | 2026 | 39 · 60 · 3.53 · 2 · 6 · 134 · 20·-765 · 114·-307 · 1.30 | — | — |
| coin OI down | 2025 | 165 · 52 · 0.15 · 2 · 7 · 161 · 33·-1263 · 128·-383 · 0.96 | 11 (11.4) · 39 (43.4) · 67 (62.1) | -300 [-608; -33] |
| coin OI down | 2026 | 19 · 65 · 4.65 · 1 · 6 · 91 · 12·-434 · 79·-206 · 1.48 | 8 (4.4) · 35 (25.3) · 32 (45.3) | +111 [-156; +352] |
| coin 7-d return ≥ 0.47 | 2025 | 171 · 54 · 0.73 · 2 · 6 · 163 · 37·-1389 · 126·-375 · 0.96 | 7 (9.4) · 41 (35.6) · 48 (51.0) | -117 [-435; +155] |
| coin 7-d return ≥ 0.47 | 2026 | 36 · 62 · 4.32 · 2 · 5 · 91 · 11·-398 · 80·-197 · 1.62 | 9 (5.7) · 34 (32.7) · 54 (58.5) | -47 [-318; +262] |
| signal dist / zone ≥ 0.99 | 2025 | 171 · 52 · 0.70 · 2 · 8 · 160 · 36·-1280 · 124·-358 · 1.04 | 8 (11.4) · 43 (43.4) · 66 (62.1) | -138 [-418; +164] |
| signal dist / zone ≥ 0.99 | 2026 | 57 · 62 · 4.10 · 2 · 6 · 98 · 12·-431 · 86·-238 · 1.54 | 8 (4.6) · 28 (26.3) · 42 (47.1) | -8 [-261; +201] |
| M logistic top 10 % (AUC 2026 0.84, 2025 0.48) | 2025 | 100 · 52 · 0.93 · 2 · 7 · 197 · 42·-1579 · 155·-461 · 1.06 | 2 (3.8) · 12 (14.5) · 25 (20.7) | -28 [-123; +81] |
| M logistic top 10 % (AUC 2026 0.84, 2025 0.48) | 2026 | 18 · 62 · 4.40 · 2 · 6 · 117 · 14·-494 · 103·-288 · 1.58 | 6 (2.0) · 11 (11.5) · 17 (20.5) | +150 [-66; +356] |

## Aggregate — do 2025-eligible rules carry their stop cut to the other year?

| base | pick → check | eligible | stop-enriched on check year | share |
|---|---|---|---|---|
| K0 | 2025 → 2026 | 3 | 2 | 67 % |
| K0 | 2026 → 2025 | 2 | 2 | 100 % |
| K5N | 2025 → 2026 | 4 | 3 | 75 % |
| K5N | 2026 → 2025 | 5 | 0 | 0 % |

## Months of the picks (key metrics per month: n · max d · WR · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R)

### K0 · pick on 2025 · setup age min < 180 · check cell stops true+, money false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 40·2st·22sm·Sh -1.2 | 38·5st·13sm·Sh 1.6 → 27·3st·11sm·Sh -1.5 |
| 02 | 59·6st·22sm·Sh 4.5 → 42·3st·16sm·Sh 7.6 | 45·1st·15sm·Sh 3.6 → 30·1st·9sm·Sh 0.7 |
| 03 | 48·2st·20sm·Sh 5.1 → 35·2st·14sm·Sh 4.3 | 36·2st·15sm·Sh 2.3 → 31·2st·13sm·Sh -0.4 |
| 04 | 42·2st·18sm·Sh 4.7 → 28·1st·13sm·Sh 5.3 | 45·5st·16sm·Sh 1.3 → 36·5st·13sm·Sh -1.9 |
| 05 | 57·9st·16sm·Sh 0.9 → 44·6st·12sm·Sh 0.3 | 50·3st·15sm·Sh 5.8 → 40·2st·13sm·Sh 4.3 |
| 06 | 13·0st·7sm·Sh 2.6 → 10·0st·6sm·Sh -1.2 | 51·6st·18sm·Sh -1.2 → 39·3st·14sm·Sh 3.1 |
| 07 | 42·5st·16sm·Sh 0.8 → 36·3st·15sm·Sh 0.2 | 39·5st·13sm·Sh 0.7 → 28·4st·8sm·Sh 1.1 |
| 08 | 33·5st·12sm·Sh -2.0 → 24·3st·10sm·Sh -2.1 | 42·2st·16sm·Sh 3.5 → 31·1st·13sm·Sh 2.8 |
| 09 | 49·5st·18sm·Sh 1.3 → 37·3st·15sm·Sh 1.8 | 34·3st·11sm·Sh 4.5 → 26·2st·9sm·Sh 4.1 |
| 10 | 87·11st·31sm·Sh -2.6 → 64·5st·26sm·Sh -0.3 | 33·1st·14sm·Sh 1.4 → 27·1st·12sm·Sh -1.4 |
| 11 | 86·11st·31sm·Sh -0.7 → 63·5st·23sm·Sh 4.5 | 26·1st·11sm·Sh 4.5 → 17·1st·5sm·Sh 3.8 |
| 12 | 47·3st·13sm·Sh 6.7 → 37·3st·10sm·Sh 4.3 | 9·2st·5sm·Sh -14.2 → 7·2st·4sm·Sh -19.5 |

### K0 · pick on 2025 · hour GMT+4 00–04 · check cell stops true+, money false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 49·2st·29sm·Sh -4.4 | 38·5st·13sm·Sh 1.6 → 33·3st·12sm·Sh 3.4 |
| 02 | 59·6st·22sm·Sh 4.5 → 51·5st·17sm·Sh 5.3 | 45·1st·15sm·Sh 3.6 → 43·1st·15sm·Sh 3.5 |
| 03 | 48·2st·20sm·Sh 5.1 → 45·2st·19sm·Sh 4.9 | 36·2st·15sm·Sh 2.3 → 32·2st·13sm·Sh 1.9 |
| 04 | 42·2st·18sm·Sh 4.7 → 40·2st·17sm·Sh 4.7 | 45·5st·16sm·Sh 1.3 → 40·4st·13sm·Sh 2.0 |
| 05 | 57·9st·16sm·Sh 0.9 → 55·8st·16sm·Sh 1.6 | 50·3st·15sm·Sh 5.8 → 46·2st·14sm·Sh 7.3 |
| 06 | 13·0st·7sm·Sh 2.6 → 12·0st·7sm·Sh 2.5 | 51·6st·18sm·Sh -1.2 → 48·6st·16sm·Sh -1.1 |
| 07 | 42·5st·16sm·Sh 0.8 → 38·4st·14sm·Sh 1.3 | 39·5st·13sm·Sh 0.7 → 35·4st·12sm·Sh -0.7 |
| 08 | 33·5st·12sm·Sh -2.0 → 31·5st·11sm·Sh -2.4 | 42·2st·16sm·Sh 3.5 → 38·2st·14sm·Sh 3.3 |
| 09 | 49·5st·18sm·Sh 1.3 → 43·4st·17sm·Sh 2.2 | 34·3st·11sm·Sh 4.5 → 33·2st·11sm·Sh 5.7 |
| 10 | 87·11st·31sm·Sh -2.6 → 82·9st·28sm·Sh 0.0 | 33·1st·14sm·Sh 1.4 → 31·1st·13sm·Sh 0.2 |
| 11 | 86·11st·31sm·Sh -0.7 → 71·10st·23sm·Sh -0.9 | 26·1st·11sm·Sh 4.5 → 23·1st·9sm·Sh 4.8 |
| 12 | 47·3st·13sm·Sh 6.7 → 46·3st·13sm·Sh 6.3 | 9·2st·5sm·Sh -14.2 → 8·2st·4sm·Sh -14.0 |

### K0 · pick on 2025 · hour GMT+4 08–12 · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 48·3st·29sm·Sh -4.5 | 38·5st·13sm·Sh 1.6 → 29·4st·11sm·Sh -1.8 |
| 02 | 59·6st·22sm·Sh 4.5 → 50·5st·19sm·Sh 2.1 | 45·1st·15sm·Sh 3.6 → 37·1st·12sm·Sh 1.9 |
| 03 | 48·2st·20sm·Sh 5.1 → 45·1st·18sm·Sh 7.2 | 36·2st·15sm·Sh 2.3 → 28·2st·10sm·Sh 2.3 |
| 04 | 42·2st·18sm·Sh 4.7 → 37·1st·17sm·Sh 5.3 | 45·5st·16sm·Sh 1.3 → 34·4st·12sm·Sh 0.4 |
| 05 | 57·9st·16sm·Sh 0.9 → 53·8st·14sm·Sh 1.2 | 50·3st·15sm·Sh 5.8 → 38·2st·13sm·Sh 5.4 |
| 06 | 13·0st·7sm·Sh 2.6 → 11·0st·6sm·Sh 2.4 | 51·6st·18sm·Sh -1.2 → 36·4st·13sm·Sh -1.6 |
| 07 | 42·5st·16sm·Sh 0.8 → 40·5st·15sm·Sh 0.8 | 39·5st·13sm·Sh 0.7 → 29·5st·10sm·Sh -1.9 |
| 08 | 33·5st·12sm·Sh -2.0 → 30·4st·11sm·Sh -2.5 | 42·2st·16sm·Sh 3.5 → 36·2st·14sm·Sh 2.7 |
| 09 | 49·5st·18sm·Sh 1.3 → 40·5st·13sm·Sh -0.1 | 34·3st·11sm·Sh 4.5 → 28·3st·9sm·Sh 3.8 |
| 10 | 87·11st·31sm·Sh -2.6 → 74·9st·27sm·Sh -1.6 | 33·1st·14sm·Sh 1.4 → 24·1st·12sm·Sh 0.2 |
| 11 | 86·11st·31sm·Sh -0.7 → 74·8st·29sm·Sh -0.7 | 26·1st·11sm·Sh 4.5 → 21·1st·9sm·Sh 3.6 |
| 12 | 47·3st·13sm·Sh 6.7 → 40·1st·10sm·Sh 8.9 | 9·2st·5sm·Sh -14.2 → 6·1st·4sm·Sh -11.0 |

### K0 · pick on 2025 · M logistic top 10 % (AUC 2025 0.75, 2026 0.50) · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 46·2st·28sm·Sh -2.3 | 38·5st·13sm·Sh 1.6 → 35·5st·12sm·Sh 1.4 |
| 02 | 59·6st·22sm·Sh 4.5 → 54·4st·20sm·Sh 6.9 | 45·1st·15sm·Sh 3.6 → 41·1st·14sm·Sh 2.1 |
| 03 | 48·2st·20sm·Sh 5.1 → 47·2st·20sm·Sh 5.1 | 36·2st·15sm·Sh 2.3 → 35·2st·14sm·Sh 2.3 |
| 04 | 42·2st·18sm·Sh 4.7 → 41·2st·17sm·Sh 5.0 | 45·5st·16sm·Sh 1.3 → 42·5st·16sm·Sh -0.7 |
| 05 | 57·9st·16sm·Sh 0.9 → 49·5st·15sm·Sh 3.8 | 50·3st·15sm·Sh 5.8 → 44·3st·14sm·Sh 4.9 |
| 06 | 13·0st·7sm·Sh 2.6 → 13·0st·7sm·Sh 2.6 | 51·6st·18sm·Sh -1.2 → 45·5st·17sm·Sh -1.7 |
| 07 | 42·5st·16sm·Sh 0.8 → 39·4st·15sm·Sh 1.5 | 39·5st·13sm·Sh 0.7 → 36·5st·12sm·Sh -1.6 |
| 08 | 33·5st·12sm·Sh -2.0 → 28·3st·10sm·Sh 0.3 | 42·2st·16sm·Sh 3.5 → 41·2st·16sm·Sh 2.5 |
| 09 | 49·5st·18sm·Sh 1.3 → 38·4st·15sm·Sh 0.9 | 34·3st·11sm·Sh 4.5 → 25·2st·8sm·Sh 4.7 |
| 10 | 87·11st·31sm·Sh -2.6 → 77·8st·26sm·Sh 0.2 | 33·1st·14sm·Sh 1.4 → 28·1st·14sm·Sh -1.0 |
| 11 | 86·11st·31sm·Sh -0.7 → 75·8st·28sm·Sh 0.9 | 26·1st·11sm·Sh 4.5 → 24·1st·10sm·Sh 3.9 |
| 12 | 47·3st·13sm·Sh 6.7 → 46·2st·13sm·Sh 7.1 | 9·2st·5sm·Sh -14.2 → 7·1st·5sm·Sh -12.2 |

### K0 · pick on 2026 · coin 240 h ret ≥ -0.88 · check cell stops true+, money false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 37·3st·21sm·Sh -6.3 | 38·5st·13sm·Sh 1.6 → 29·3st·9sm·Sh 3.0 |
| 02 | 59·6st·22sm·Sh 4.5 → 36·4st·12sm·Sh 3.6 | 45·1st·15sm·Sh 3.6 → 36·1st·10sm·Sh 3.6 |
| 03 | 48·2st·20sm·Sh 5.1 → 33·2st·14sm·Sh 4.0 | 36·2st·15sm·Sh 2.3 → 28·1st·11sm·Sh 4.3 |
| 04 | 42·2st·18sm·Sh 4.7 → 32·2st·10sm·Sh 4.0 | 45·5st·16sm·Sh 1.3 → 36·1st·13sm·Sh 6.8 |
| 05 | 57·9st·16sm·Sh 0.9 → 40·6st·11sm·Sh 0.2 | 50·3st·15sm·Sh 5.8 → 37·1st·12sm·Sh 8.3 |
| 06 | 13·0st·7sm·Sh 2.6 → 9·0st·6sm·Sh -2.3 | 51·6st·18sm·Sh -1.2 → 43·5st·15sm·Sh -1.0 |
| 07 | 42·5st·16sm·Sh 0.8 → 32·4st·12sm·Sh 0.3 | 39·5st·13sm·Sh 0.7 → 29·3st·8sm·Sh 2.3 |
| 08 | 33·5st·12sm·Sh -2.0 → 27·3st·11sm·Sh -0.3 | 42·2st·16sm·Sh 3.5 → 32·1st·13sm·Sh 1.7 |
| 09 | 49·5st·18sm·Sh 1.3 → 38·4st·13sm·Sh 1.6 | 34·3st·11sm·Sh 4.5 → 25·2st·9sm·Sh 3.8 |
| 10 | 87·11st·31sm·Sh -2.6 → 65·8st·22sm·Sh -1.6 | 33·1st·14sm·Sh 1.4 → 26·0st·11sm·Sh 3.7 |
| 11 | 86·11st·31sm·Sh -0.7 → 61·6st·24sm·Sh 2.4 | 26·1st·11sm·Sh 4.5 → 20·1st·7sm·Sh 4.9 |
| 12 | 47·3st·13sm·Sh 6.7 → 39·3st·10sm·Sh 5.0 | 9·2st·5sm·Sh -14.2 → 8·2st·4sm·Sh -12.9 |

### K0 · pick on 2026 · hour GMT+4 00–04 · check cell **true+**

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 49·2st·29sm·Sh -4.4 | 38·5st·13sm·Sh 1.6 → 33·3st·12sm·Sh 3.4 |
| 02 | 59·6st·22sm·Sh 4.5 → 51·5st·17sm·Sh 5.3 | 45·1st·15sm·Sh 3.6 → 43·1st·15sm·Sh 3.5 |
| 03 | 48·2st·20sm·Sh 5.1 → 45·2st·19sm·Sh 4.9 | 36·2st·15sm·Sh 2.3 → 32·2st·13sm·Sh 1.9 |
| 04 | 42·2st·18sm·Sh 4.7 → 40·2st·17sm·Sh 4.7 | 45·5st·16sm·Sh 1.3 → 40·4st·13sm·Sh 2.0 |
| 05 | 57·9st·16sm·Sh 0.9 → 55·8st·16sm·Sh 1.6 | 50·3st·15sm·Sh 5.8 → 46·2st·14sm·Sh 7.3 |
| 06 | 13·0st·7sm·Sh 2.6 → 12·0st·7sm·Sh 2.5 | 51·6st·18sm·Sh -1.2 → 48·6st·16sm·Sh -1.1 |
| 07 | 42·5st·16sm·Sh 0.8 → 38·4st·14sm·Sh 1.3 | 39·5st·13sm·Sh 0.7 → 35·4st·12sm·Sh -0.7 |
| 08 | 33·5st·12sm·Sh -2.0 → 31·5st·11sm·Sh -2.4 | 42·2st·16sm·Sh 3.5 → 38·2st·14sm·Sh 3.3 |
| 09 | 49·5st·18sm·Sh 1.3 → 43·4st·17sm·Sh 2.2 | 34·3st·11sm·Sh 4.5 → 33·2st·11sm·Sh 5.7 |
| 10 | 87·11st·31sm·Sh -2.6 → 82·9st·28sm·Sh 0.0 | 33·1st·14sm·Sh 1.4 → 31·1st·13sm·Sh 0.2 |
| 11 | 86·11st·31sm·Sh -0.7 → 71·10st·23sm·Sh -0.9 | 26·1st·11sm·Sh 4.5 → 23·1st·9sm·Sh 4.8 |
| 12 | 47·3st·13sm·Sh 6.7 → 46·3st·13sm·Sh 6.3 | 9·2st·5sm·Sh -14.2 → 8·2st·4sm·Sh -14.0 |

### K0 · pick on 2026 · M logistic top 10 % (AUC 2026 0.77, 2025 0.51) · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 52·3st·30sm·Sh -4.2 → 25·2st·14sm·Sh -4.4 | 38·5st·13sm·Sh 1.6 → 29·3st·10sm·Sh 2.5 |
| 02 | 59·6st·22sm·Sh 4.5 → 34·6st·11sm·Sh 1.4 | 45·1st·15sm·Sh 3.6 → 42·1st·14sm·Sh 3.4 |
| 03 | 48·2st·20sm·Sh 5.1 → 38·2st·14sm·Sh 5.7 | 36·2st·15sm·Sh 2.3 → 31·1st·14sm·Sh 3.9 |
| 04 | 42·2st·18sm·Sh 4.7 → 21·1st·5sm·Sh 7.5 | 45·5st·16sm·Sh 1.3 → 41·3st·15sm·Sh 4.4 |
| 05 | 57·9st·16sm·Sh 0.9 → 28·3st·9sm·Sh 0.3 | 50·3st·15sm·Sh 5.8 → 47·2st·15sm·Sh 6.6 |
| 06 | 13·0st·7sm·Sh 2.6 → 8·0st·5sm·Sh 3.3 | 51·6st·18sm·Sh -1.2 → 48·5st·17sm·Sh -0.2 |
| 07 | 42·5st·16sm·Sh 0.8 → 31·3st·13sm·Sh 1.2 | 39·5st·13sm·Sh 0.7 → 35·3st·13sm·Sh 3.3 |
| 08 | 33·5st·12sm·Sh -2.0 → 30·4st·12sm·Sh -1.1 | 42·2st·16sm·Sh 3.5 → 37·1st·14sm·Sh 4.9 |
| 09 | 49·5st·18sm·Sh 1.3 → 37·4st·13sm·Sh 2.5 | 34·3st·11sm·Sh 4.5 → 31·2st·9sm·Sh 5.9 |
| 10 | 87·11st·31sm·Sh -2.6 → 49·7st·18sm·Sh -1.9 | 33·1st·14sm·Sh 1.4 → 32·1st·13sm·Sh 1.8 |
| 11 | 86·11st·31sm·Sh -0.7 → 68·8st·24sm·Sh -0.3 | 26·1st·11sm·Sh 4.5 → 24·1st·9sm·Sh 4.9 |
| 12 | 47·3st·13sm·Sh 6.7 → 30·2st·9sm·Sh 4.6 | 9·2st·5sm·Sh -14.2 → 6·2st·2sm·Sh -11.9 |

### K5N · pick on 2025 · setup age min < 180 · check cell stops true+, money false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 19·0st·9sm·Sh 4.1 | 23·2st·8sm·Sh 4.1 → 15·0st·7sm·Sh 4.2 |
| 02 | 35·5st·10sm·Sh 0.7 → 25·2st·8sm·Sh 5.3 | 34·1st·9sm·Sh 3.6 → 22·1st·5sm·Sh 0.6 |
| 03 | 33·1st·15sm·Sh 6.4 → 25·1st·12sm·Sh 5.7 | 26·1st·10sm·Sh 4.5 → 22·1st·9sm·Sh 1.5 |
| 04 | 29·2st·12sm·Sh -1.3 → 20·1st·9sm·Sh -2.7 | 33·3st·9sm·Sh 2.9 → 28·3st·9sm·Sh 0.3 |
| 05 | 45·4st·15sm·Sh 2.3 → 35·2st·12sm·Sh 3.2 | 41·2st·12sm·Sh 7.3 → 31·1st·10sm·Sh 6.6 |
| 06 | 9·0st·6sm·Sh -1.7 → 9·0st·6sm·Sh -1.7 | 42·5st·14sm·Sh -0.3 → 33·2st·11sm·Sh 4.7 |
| 07 | 27·3st·10sm·Sh -0.2 → 24·2st·10sm·Sh -1.1 | 27·1st·9sm·Sh 2.3 → 21·1st·6sm·Sh 2.1 |
| 08 | 27·4st·10sm·Sh -1.6 → 19·3st·8sm·Sh -3.1 | 29·1st·11sm·Sh 5.1 → 21·0st·9sm·Sh 6.8 |
| 09 | 38·3st·15sm·Sh 3.5 → 30·1st·12sm·Sh 5.3 | 29·1st·8sm·Sh 7.7 → 22·1st·6sm·Sh 5.9 |
| 10 | 75·8st·25sm·Sh 0.4 → 54·3st·20sm·Sh 5.1 | 28·1st·13sm·Sh -2.2 → 24·1st·11sm·Sh -2.1 |
| 11 | 61·10st·20sm·Sh -1.1 → 44·5st·13sm·Sh 3.8 | 21·1st·8sm·Sh 4.8 → 13·1st·3sm·Sh 3.9 |
| 12 | 41·3st·12sm·Sh 5.0 → 31·3st·9sm·Sh 1.7 | 5·1st·3sm·Sh -15.6 → 3·1st·2sm·Sh -10.5 |

### K5N · pick on 2025 · BTC / MA30 < -0.053 · check cell **true+**

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 29·1st·16sm·Sh -0.8 | 23·2st·8sm·Sh 4.1 → 21·1st·8sm·Sh 5.6 |
| 02 | 35·5st·10sm·Sh 0.7 → 22·3st·6sm·Sh -0.1 | 34·1st·9sm·Sh 3.6 → 1·0st·0sm·Sh 3.6 |
| 03 | 33·1st·15sm·Sh 6.4 → 14·0st·7sm·Sh 2.5 | 26·1st·10sm·Sh 4.5 → 26·1st·10sm·Sh 4.5 |
| 04 | 29·2st·12sm·Sh -1.3 → 28·2st·12sm·Sh -1.4 | 33·3st·9sm·Sh 2.9 → 33·3st·9sm·Sh 2.9 |
| 05 | 45·4st·15sm·Sh 2.3 → 45·4st·15sm·Sh 2.3 | 41·2st·12sm·Sh 7.3 → 36·2st·8sm·Sh 7.6 |
| 06 | 9·0st·6sm·Sh -1.7 → 9·0st·6sm·Sh -1.7 | 42·5st·14sm·Sh -0.3 → 4·0st·2sm·Sh 2.6 |
| 07 | 27·3st·10sm·Sh -0.2 → 27·3st·10sm·Sh -0.2 | 27·1st·9sm·Sh 2.3 → 26·1st·8sm·Sh 2.4 |
| 08 | 27·4st·10sm·Sh -1.6 → 26·4st·9sm·Sh -1.6 | 29·1st·11sm·Sh 5.1 → 29·1st·11sm·Sh 5.1 |
| 09 | 38·3st·15sm·Sh 3.5 → 36·3st·14sm·Sh 3.4 | 29·1st·8sm·Sh 7.7 → 29·1st·8sm·Sh 7.7 |
| 10 | 75·8st·25sm·Sh 0.4 → 58·5st·19sm·Sh 2.5 | 28·1st·13sm·Sh -2.2 → 27·1st·12sm·Sh -1.7 |
| 11 | 61·10st·20sm·Sh -1.1 → 17·1st·7sm·Sh 3.7 | 21·1st·8sm·Sh 4.8 → 6·0st·3sm·Sh 3.3 |
| 12 | 41·3st·12sm·Sh 5.0 → 37·3st·12sm·Sh 4.3 | 5·1st·3sm·Sh -15.6 → 5·1st·3sm·Sh -15.6 |

### K5N · pick on 2025 · coin 7-d return < -0.0865 · check cell stops true+, money false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 22·1st·11sm·Sh -1.3 | 23·2st·8sm·Sh 4.1 → 20·1st·7sm·Sh 5.7 |
| 02 | 35·5st·10sm·Sh 0.7 → 21·0st·6sm·Sh 9.0 | 34·1st·9sm·Sh 3.6 → 26·1st·6sm·Sh 3.6 |
| 03 | 33·1st·15sm·Sh 6.4 → 22·0st·10sm·Sh 6.7 | 26·1st·10sm·Sh 4.5 → 18·1st·7sm·Sh 2.5 |
| 04 | 29·2st·12sm·Sh -1.3 → 27·2st·11sm·Sh -1.6 | 33·3st·9sm·Sh 2.9 → 28·2st·9sm·Sh 2.6 |
| 05 | 45·4st·15sm·Sh 2.3 → 41·3st·15sm·Sh 5.1 | 41·2st·12sm·Sh 7.3 → 33·2st·10sm·Sh 4.7 |
| 06 | 9·0st·6sm·Sh -1.7 → 8·0st·5sm·Sh -0.7 | 42·5st·14sm·Sh -0.3 → 33·4st·14sm·Sh -1.7 |
| 07 | 27·3st·10sm·Sh -0.2 → 27·3st·10sm·Sh -0.2 | 27·1st·9sm·Sh 2.3 → 18·1st·4sm·Sh -0.0 |
| 08 | 27·4st·10sm·Sh -1.6 → 21·3st·9sm·Sh -2.4 | 29·1st·11sm·Sh 5.1 → 23·0st·8sm·Sh 6.5 |
| 09 | 38·3st·15sm·Sh 3.5 → 34·3st·12sm·Sh 3.5 | 29·1st·8sm·Sh 7.7 → 23·0st·7sm·Sh 8.2 |
| 10 | 75·8st·25sm·Sh 0.4 → 53·5st·19sm·Sh -0.1 | 28·1st·13sm·Sh -2.2 → 22·1st·11sm·Sh -2.8 |
| 11 | 61·10st·20sm·Sh -1.1 → 51·9st·16sm·Sh -4.3 | 21·1st·8sm·Sh 4.8 → 17·1st·7sm·Sh 2.2 |
| 12 | 41·3st·12sm·Sh 5.0 → 35·2st·12sm·Sh 4.7 | 5·1st·3sm·Sh -15.6 → 5·1st·3sm·Sh -15.6 |

### K5N · pick on 2025 · M logistic top 10 % (AUC 2025 0.75, 2026 0.53) · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 25·1st·15sm·Sh -1.9 | 23·2st·8sm·Sh 4.1 → 19·1st·7sm·Sh 5.5 |
| 02 | 35·5st·10sm·Sh 0.7 → 30·3st·10sm·Sh 2.3 | 34·1st·9sm·Sh 3.6 → 27·1st·6sm·Sh 2.2 |
| 03 | 33·1st·15sm·Sh 6.4 → 32·1st·15sm·Sh 5.4 | 26·1st·10sm·Sh 4.5 → 23·1st·9sm·Sh 4.4 |
| 04 | 29·2st·12sm·Sh -1.3 → 28·2st·11sm·Sh -1.1 | 33·3st·9sm·Sh 2.9 → 24·2st·6sm·Sh 2.2 |
| 05 | 45·4st·15sm·Sh 2.3 → 43·2st·15sm·Sh 4.4 | 41·2st·12sm·Sh 7.3 → 34·1st·11sm·Sh 7.6 |
| 06 | 9·0st·6sm·Sh -1.7 → 9·0st·6sm·Sh -1.7 | 42·5st·14sm·Sh -0.3 → 27·4st·9sm·Sh -1.8 |
| 07 | 27·3st·10sm·Sh -0.2 → 27·3st·10sm·Sh -0.2 | 27·1st·9sm·Sh 2.3 → 21·1st·7sm·Sh 1.8 |
| 08 | 27·4st·10sm·Sh -1.6 → 26·4st·10sm·Sh -1.7 | 29·1st·11sm·Sh 5.1 → 27·1st·11sm·Sh 3.9 |
| 09 | 38·3st·15sm·Sh 3.5 → 31·1st·14sm·Sh 5.4 | 29·1st·8sm·Sh 7.7 → 23·1st·8sm·Sh 6.0 |
| 10 | 75·8st·25sm·Sh 0.4 → 66·6st·22sm·Sh 1.6 | 28·1st·13sm·Sh -2.2 → 22·1st·11sm·Sh -2.8 |
| 11 | 61·10st·20sm·Sh -1.1 → 52·7st·16sm·Sh 1.3 | 21·1st·8sm·Sh 4.8 → 14·1st·6sm·Sh 2.4 |
| 12 | 41·3st·12sm·Sh 5.0 → 36·1st·11sm·Sh 7.0 | 5·1st·3sm·Sh -15.6 → 4·1st·3sm·Sh -10.9 |

### K5N · pick on 2026 · coin OI down · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 26·1st·15sm·Sh -1.3 | 23·2st·8sm·Sh 4.1 → 20·2st·7sm·Sh 2.9 |
| 02 | 35·5st·10sm·Sh 0.7 → 29·4st·8sm·Sh 0.8 | 34·1st·9sm·Sh 3.6 → 28·0st·7sm·Sh 8.7 |
| 03 | 33·1st·15sm·Sh 6.4 → 26·1st·11sm·Sh 2.5 | 26·1st·10sm·Sh 4.5 → 21·0st·9sm·Sh 6.6 |
| 04 | 29·2st·12sm·Sh -1.3 → 23·2st·8sm·Sh -2.8 | 33·3st·9sm·Sh 2.9 → 26·3st·6sm·Sh 2.5 |
| 05 | 45·4st·15sm·Sh 2.3 → 25·3st·8sm·Sh 0.7 | 41·2st·12sm·Sh 7.3 → 32·2st·8sm·Sh 6.7 |
| 06 | 9·0st·6sm·Sh -1.7 → 8·0st·5sm·Sh -0.5 | 42·5st·14sm·Sh -0.3 → 28·3st·7sm·Sh 0.9 |
| 07 | 27·3st·10sm·Sh -0.2 → 19·1st·9sm·Sh 0.2 | 27·1st·9sm·Sh 2.3 → 23·0st·7sm·Sh 6.0 |
| 08 | 27·4st·10sm·Sh -1.6 → 23·4st·9sm·Sh -4.2 | 29·1st·11sm·Sh 5.1 → 19·1st·4sm·Sh 4.7 |
| 09 | 38·3st·15sm·Sh 3.5 → 28·2st·12sm·Sh 3.6 | 29·1st·8sm·Sh 7.7 → 26·0st·7sm·Sh 9.1 |
| 10 | 75·8st·25sm·Sh 0.4 → 54·8st·19sm·Sh -2.7 | 28·1st·13sm·Sh -2.2 → 21·0st·9sm·Sh 1.8 |
| 11 | 61·10st·20sm·Sh -1.1 → 45·5st·16sm·Sh -0.2 | 21·1st·8sm·Sh 4.8 → 15·1st·5sm·Sh 2.8 |
| 12 | 41·3st·12sm·Sh 5.0 → 27·2st·8sm·Sh 3.4 | 5·1st·3sm·Sh -15.6 → 4·0st·3sm·Sh 7.7 |

### K5N · pick on 2026 · coin 7-d return ≥ 0.47 · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 30·1st·17sm·Sh -1.3 | 23·2st·8sm·Sh 4.1 → 17·2st·6sm·Sh -0.1 |
| 02 | 35·5st·10sm·Sh 0.7 → 31·5st·7sm·Sh 0.8 | 34·1st·9sm·Sh 3.6 → 25·0st·7sm·Sh 8.5 |
| 03 | 33·1st·15sm·Sh 6.4 → 30·1st·13sm·Sh 5.5 | 26·1st·10sm·Sh 4.5 → 23·1st·8sm·Sh 4.5 |
| 04 | 29·2st·12sm·Sh -1.3 → 19·2st·7sm·Sh -3.0 | 33·3st·9sm·Sh 2.9 → 20·1st·8sm·Sh 3.4 |
| 05 | 45·4st·15sm·Sh 2.3 → 28·4st·9sm·Sh -3.2 | 41·2st·12sm·Sh 7.3 → 31·0st·9sm·Sh 9.9 |
| 06 | 9·0st·6sm·Sh -1.7 → 9·0st·6sm·Sh -1.7 | 42·5st·14sm·Sh -0.3 → 32·3st·11sm·Sh 1.0 |
| 07 | 27·3st·10sm·Sh -0.2 → 17·1st·6sm·Sh 0.4 | 27·1st·9sm·Sh 2.3 → 21·0st·6sm·Sh 5.6 |
| 08 | 27·4st·10sm·Sh -1.6 → 19·3st·6sm·Sh -2.2 | 29·1st·11sm·Sh 5.1 → 15·1st·6sm·Sh 2.5 |
| 09 | 38·3st·15sm·Sh 3.5 → 27·2st·10sm·Sh 4.3 | 29·1st·8sm·Sh 7.7 → 22·1st·5sm·Sh 7.3 |
| 10 | 75·8st·25sm·Sh 0.4 → 64·6st·21sm·Sh 3.6 | 28·1st·13sm·Sh -2.2 → 18·1st·7sm·Sh -2.1 |
| 11 | 61·10st·20sm·Sh -1.1 → 50·9st·16sm·Sh -0.5 | 21·1st·8sm·Sh 4.8 → 12·0st·4sm·Sh 7.3 |
| 12 | 41·3st·12sm·Sh 5.0 → 30·3st·8sm·Sh 3.8 | 5·1st·3sm·Sh -15.6 → 5·1st·3sm·Sh -15.6 |

### K5N · pick on 2026 · signal dist / zone ≥ 0.99 · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 23·1st·13sm·Sh 0.6 | 23·2st·8sm·Sh 4.1 → 17·1st·5sm·Sh 6.0 |
| 02 | 35·5st·10sm·Sh 0.7 → 25·4st·7sm·Sh 0.4 | 34·1st·9sm·Sh 3.6 → 29·0st·8sm·Sh 9.4 |
| 03 | 33·1st·15sm·Sh 6.4 → 28·1st·12sm·Sh 6.2 | 26·1st·10sm·Sh 4.5 → 17·0st·5sm·Sh 5.7 |
| 04 | 29·2st·12sm·Sh -1.3 → 23·2st·10sm·Sh -3.7 | 33·3st·9sm·Sh 2.9 → 22·1st·6sm·Sh 4.1 |
| 05 | 45·4st·15sm·Sh 2.3 → 33·4st·9sm·Sh 1.8 | 41·2st·12sm·Sh 7.3 → 32·2st·9sm·Sh 4.8 |
| 06 | 9·0st·6sm·Sh -1.7 → 8·0st·6sm·Sh -1.9 | 42·5st·14sm·Sh -0.3 → 35·4st·11sm·Sh -0.2 |
| 07 | 27·3st·10sm·Sh -0.2 → 21·2st·7sm·Sh 3.2 | 27·1st·9sm·Sh 2.3 → 19·0st·6sm·Sh 5.3 |
| 08 | 27·4st·10sm·Sh -1.6 → 21·3st·9sm·Sh -3.1 | 29·1st·11sm·Sh 5.1 → 25·1st·11sm·Sh 4.3 |
| 09 | 38·3st·15sm·Sh 3.5 → 28·3st·12sm·Sh 1.7 | 29·1st·8sm·Sh 7.7 → 23·1st·6sm·Sh 6.1 |
| 10 | 75·8st·25sm·Sh 0.4 → 48·5st·15sm·Sh 1.2 | 28·1st·13sm·Sh -2.2 → 21·1st·11sm·Sh -3.9 |
| 11 | 61·10st·20sm·Sh -1.1 → 46·8st·16sm·Sh -1.4 | 21·1st·8sm·Sh 4.8 → 17·1st·6sm·Sh 3.1 |
| 12 | 41·3st·12sm·Sh 5.0 → 29·3st·8sm·Sh -0.0 | 5·1st·3sm·Sh -15.6 → 3·0st·2sm·Sh 7.9 |

### K5N · pick on 2026 · M logistic top 10 % (AUC 2026 0.84, 2025 0.48) · check cell false+

| month | 2025 base → rule | 2026 base → rule |
|---|---|---|
| 01 | 30·1st·17sm·Sh -1.3 → 30·1st·17sm·Sh -1.3 | 23·2st·8sm·Sh 4.1 → 19·2st·8sm·Sh 2.4 |
| 02 | 35·5st·10sm·Sh 0.7 → 35·5st·10sm·Sh 0.7 | 34·1st·9sm·Sh 3.6 → 29·0st·7sm·Sh 9.7 |
| 03 | 33·1st·15sm·Sh 6.4 → 30·1st·13sm·Sh 6.5 | 26·1st·10sm·Sh 4.5 → 22·1st·9sm·Sh 2.8 |
| 04 | 29·2st·12sm·Sh -1.3 → 26·2st·10sm·Sh -1.0 | 33·3st·9sm·Sh 2.9 → 31·3st·9sm·Sh 2.7 |
| 05 | 45·4st·15sm·Sh 2.3 → 42·4st·15sm·Sh 2.0 | 41·2st·12sm·Sh 7.3 → 38·1st·10sm·Sh 9.3 |
| 06 | 9·0st·6sm·Sh -1.7 → 8·0st·6sm·Sh -5.8 | 42·5st·14sm·Sh -0.3 → 37·4st·13sm·Sh -0.1 |
| 07 | 27·3st·10sm·Sh -0.2 → 26·3st·10sm·Sh -0.3 | 27·1st·9sm·Sh 2.3 → 25·0st·9sm·Sh 5.7 |
| 08 | 27·4st·10sm·Sh -1.6 → 26·4st·9sm·Sh -1.5 | 29·1st·11sm·Sh 5.1 → 26·1st·8sm·Sh 5.2 |
| 09 | 38·3st·15sm·Sh 3.5 → 37·3st·15sm·Sh 3.5 | 29·1st·8sm·Sh 7.7 → 29·1st·8sm·Sh 7.7 |
| 10 | 75·8st·25sm·Sh 0.4 → 68·8st·21sm·Sh 0.4 | 28·1st·13sm·Sh -2.2 → 27·1st·13sm·Sh -2.3 |
| 11 | 61·10st·20sm·Sh -1.1 → 53·8st·20sm·Sh -0.5 | 21·1st·8sm·Sh 4.8 → 17·0st·6sm·Sh 8.2 |
| 12 | 41·3st·12sm·Sh 5.0 → 30·3st·9sm·Sh 3.3 | 5·1st·3sm·Sh -15.6 → 4·0st·3sm·Sh 7.7 |

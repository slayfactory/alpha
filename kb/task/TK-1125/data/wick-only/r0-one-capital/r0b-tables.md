## R0b-1. Fills of the base by depth in % of the price (|entry - centre| / centre); 1 998 fills, 56 coins — parts as counts of coins, each coin's part in % of ITS capital

A coin's part = its net $ in the depth bin / its one capital. No pooled average of bps or %; the pooled $ is the last column only. Per coin: `r0b-depth-per-coin.csv` (net %, gross profit / loss %, win %, best / worst trade %, $ last) and `r0b-per-coin-tables.md`.

| depth | fills | share of fills % | coins with fills | coins part > 0 | coins part < 0 | coins part = 0 (|$| <= 0.5) | of the 17 coins >= 30 trades: with fills | up | down | worst coin part % of its capital (coin) | best coin part % of its capital (coin) | net $ (last; sum of the coins) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| < 1 % | 320 | 16 | 24 | 12 | 9 | 3 | 13 | 5 | 6 | -2.83 (LYN) | 1.96 (DODOX) | -147 |
| 1 - 2 % | 499 | 25 | 37 | 31 | 6 | 0 | 16 | 11 | 5 | -5.80 (LYN) | 2.65 (EVAA) | 252 |
| 2 - 3 % | 340 | 17 | 36 | 27 | 9 | 0 | 16 | 12 | 4 | -9.96 (Q) | 2.91 (EVAA) | -37 |
| 3 - 5 % | 434 | 22 | 39 | 32 | 7 | 0 | 16 | 11 | 5 | -3.10 (LYN) | 9.51 (AGT) | 1271 |
| 5 - 10 % | 312 | 16 | 34 | 24 | 9 | 1 | 16 | 11 | 4 | -36.14 (UAI) | 16.42 (AGT) | -540 |
| >= 10 % | 93 | 5 | 12 | 5 | 7 | 0 | 9 | 3 | 6 | -13.61 (UAI) | 10.67 (AGT) | -523 |

Under 3 % of the price: 1159 of 1998 fills (58 %), 48 of 56 coins; the coin's shallow part is below zero on 13 coins and above zero on 34 (per coin in %: the table below). Pooled $, last: net 68 of 276; ex-UAI 64 of 2836.

### By rung index (0 = the shallowest of the 10 of a side), same form; «own median depth under 3 %» = coins whose own fills at that rung have a median depth under 3 % of the price

| rung | fills | share of fills % | coins with fills | coins part > 0 | coins part < 0 | coins part = 0 (|$| <= 0.5) | of the 17 coins >= 30 trades: with fills | up | down | worst coin part % of its capital (coin) | best coin part % of its capital (coin) | net $ (last; sum of the coins) | coins with own median depth < 3 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0.0 | 646 | 32 | 53 | 33 | 20 | 0 | 17 | 7 | 10 | -5.81 (UAI) | 10.84 (AGT) | -22 | 28 |
| 1.0 | 475 | 24 | 47 | 35 | 12 | 0 | 17 | 10 | 7 | -6.93 (UAI) | 6.41 (AGT) | 222 | 25 |
| 2.0 | 327 | 16 | 44 | 30 | 10 | 4 | 17 | 12 | 5 | -5.57 (UAI) | 8.50 (AGT) | 286 | 25 |
| 3.0 | 227 | 11 | 38 | 27 | 10 | 1 | 17 | 11 | 5 | -5.31 (UAI) | 4.58 (BULLA) | 67 | 21 |
| 4.0 | 126 | 6 | 33 | 25 | 4 | 4 | 17 | 12 | 4 | -5.36 (UAI) | 4.37 (AGT) | 160 | 21 |
| 5.0 | 93 | 5 | 27 | 22 | 5 | 0 | 15 | 11 | 4 | -5.07 (UAI) | 3.17 (Q) | 73 | 16 |
| 6.0 | 44 | 2 | 18 | 15 | 3 | 0 | 13 | 10 | 3 | -6.15 (UAI) | 1.90 (Q) | -148 | 8 |
| 7.0 | 35 | 2 | 17 | 14 | 3 | 0 | 12 | 10 | 2 | -5.48 (UAI) | 3.03 (BR) | -106 | 7 |
| 8.0 | 15 | 1 | 9 | 5 | 4 | 0 | 6 | 2 | 4 | -3.40 (UAI) | 3.33 (BR) | -129 | 2 |
| 9.0 | 10 | 1 | 5 | 2 | 3 | 0 | 5 | 2 | 3 | -2.13 (UAI) | 0.63 (AIN) | -127 | 1 |

### Per coin: the shallow rungs (< 3 % of the price) as a share of fills and of the coin's net, in % of the coin's one capital

net % = the coin's whole result; shallow % + deeper % = net %. «sign flip» = the sign of the net $ changes when the shallow rungs are removed.

| coin | fills | shallow fills | shallow share of fills % | net % | of it: shallow rungs % | of it: deeper rungs % | max dd % base | max dd % deeper only | sign flip | capital $ | net $ (last) | shallow net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| IDOL | 359 | 311 | 87 | 0.92 | -0.36 | 1.28 | 5.58 | 2.76 |  | 4500 | 41 | -16 |
| Q | 233 | 121 | 52 | -7.41 | -11.28 | 3.87 | 22.64 | 13.68 | yes | 4000 | -296 | -451 |
| AIN | 168 | 65 | 39 | 15.79 | 2.05 | 13.74 | 4.18 | 3.12 |  | 4000 | 632 | 82 |
| BULLA | 115 | 51 | 44 | 17.29 | 3.16 | 14.12 | 3.94 | 3.94 |  | 3500 | 605 | 111 |
| AGT | 109 | 4 | 4 | 37.25 | 0.65 | 36.60 | 2.35 | 2.58 |  | 3000 | 1117 | 19 |
| ARIA | 90 | 82 | 91 | 2.22 | 2.14 | 0.08 | 2.80 | 1.63 |  | 3000 | 67 | 64 |
| UAI | 83 | 8 | 10 | -51.21 | 0.07 | -51.29 | 53.60 | 53.47 |  | 5000 | -2561 | 4 |
| BTR | 66 | 61 | 92 | 1.44 | -2.51 | 3.94 | 4.01 | 0.00 |  | 2000 | 29 | -50 |
| AKE | 65 | 29 | 45 | 8.42 | 2.94 | 5.48 | 4.11 | 3.26 |  | 3000 | 253 | 88 |
| SIREN | 57 | 18 | 32 | -9.26 | 0.95 | -10.20 | 12.21 | 12.05 |  | 5000 | -463 | 47 |
| PARTI | 47 | 15 | 32 | 8.07 | -0.15 | 8.22 | 0.98 | 0.98 |  | 3500 | 282 | -5 |
| EVAA | 44 | 33 | 75 | 9.91 | 5.84 | 4.07 | 1.30 | 1.30 |  | 1500 | 149 | 88 |
| LYN | 42 | 27 | 64 | -16.94 | -11.98 | -4.96 | 16.94 | 5.51 |  | 2500 | -423 | -300 |
| THE | 39 | 37 | 95 | 3.02 | 1.71 | 1.31 | 0.55 | 0.00 |  | 2000 | 60 | 34 |
| PTB | 38 | 15 | 39 | -10.85 | -3.45 | -7.41 | 15.41 | 13.40 |  | 2500 | -271 | -86 |
| TA | 35 | 28 | 80 | 3.12 | 1.72 | 1.40 | 0.47 | 0.11 |  | 3000 | 94 | 52 |
| CYBER | 34 | 34 | 100 | -0.14 | -0.14 | 0.00 | 0.65 | 0.00 |  | 3000 | -4 | -4 |
| DODOX | 28 | 28 | 100 | 4.28 | 4.28 | 0.00 | 0.16 | 0.00 |  | 1500 | 64 | 64 |
| KOMA | 25 | 8 | 32 | 2.44 | 0.15 | 2.29 | 0.28 | 0.18 |  | 4500 | 110 | 7 |
| HOT | 23 | 16 | 70 | 2.49 | 1.33 | 1.15 | 0.01 | 0.01 |  | 2500 | 62 | 33 |
| TRUTH | 22 | 16 | 73 | 1.93 | 1.53 | 0.40 | 0.86 | 0.72 |  | 2500 | 48 | 38 |
| EPIC | 22 | 22 | 100 | 2.42 | 2.42 | 0.00 | 0.66 | 0.00 |  | 2000 | 48 | 48 |
| GTC | 20 | 18 | 90 | 2.49 | 1.38 | 1.12 | 0.56 | 0.00 |  | 1500 | 37 | 21 |
| ON | 20 | 3 | 15 | 4.23 | 0.33 | 3.91 | 0.37 | 0.37 |  | 3500 | 148 | 11 |
| XAN | 18 | 7 | 39 | 2.92 | -0.39 | 3.31 | 4.42 | 3.28 |  | 2000 | 58 | -8 |
| JCT | 17 | 5 | 29 | 1.40 | 0.51 | 0.89 | 0.35 | 0.35 |  | 2000 | 28 | 10 |
| IRYS | 17 | 3 | 18 | -0.33 | 0.25 | -0.58 | 4.48 | 4.48 |  | 2000 | -7 | 5 |
| INIT | 17 | 13 | 76 | 4.49 | 3.37 | 1.12 | 0.91 | 0.91 |  | 1500 | 67 | 50 |
| ARC | 15 | 11 | 73 | 5.47 | 3.05 | 2.42 | 0.00 | 0.00 |  | 2000 | 109 | 61 |
| ICNT | 15 | 10 | 67 | -0.07 | -1.57 | 1.50 | 3.47 | 1.29 | yes | 3000 | -2 | -47 |
| BLUAI | 12 | 12 | 100 | 0.50 | 0.50 | 0.00 | 0.07 | 0.00 |  | 3000 | 15 | 15 |
| FOLKS | 12 | 9 | 75 | 1.52 | 0.54 | 0.98 | 0.08 | 0.00 |  | 3000 | 46 | 16 |
| PROM | 9 | 0 | 0 | 1.11 | 0.00 | 1.11 | 0.10 | 0.10 |  | 2500 | 28 | 0 |
| 1000RATS | 8 | 0 | 0 | 4.50 | 0.00 | 4.50 | 0.00 | 0.00 |  | 2000 | 90 | 0 |
| XNY | 8 | 4 | 50 | 4.13 | 1.13 | 3.00 | 0.00 | 0.00 |  | 1500 | 62 | 17 |
| ESPORTS | 7 | 4 | 57 | 0.40 | -0.16 | 0.55 | 1.16 | 0.45 |  | 1000 | 4 | -2 |
| TAG | 7 | 4 | 57 | -0.27 | 0.42 | -0.69 | 0.85 | 0.85 |  | 2000 | -5 | 8 |
| BR | 7 | 1 | 14 | 8.40 | 1.00 | 7.40 | 0.00 | 0.00 |  | 1000 | 84 | 10 |
| CROSS | 6 | 6 | 100 | 0.45 | 0.45 | 0.00 | 0.15 | 0.00 |  | 1000 | 5 | 5 |
| MOVR | 5 | 5 | 100 | 0.67 | 0.67 | 0.00 | 0.00 | 0.00 |  | 2500 | 17 | 17 |
| TOWNS | 4 | 2 | 50 | 2.96 | 0.78 | 2.17 | 0.00 | 0.00 |  | 1000 | 30 | 8 |
| XPIN | 4 | 4 | 100 | -0.84 | -0.84 | 0.00 | 0.84 | 0.00 |  | 2000 | -17 | -17 |
| LIGHT | 4 | 0 | 0 | -11.98 | 0.00 | -11.98 | 11.98 | 11.98 |  | 2000 | -240 | 0 |
| HANA | 3 | 1 | 33 | 1.81 | 0.80 | 1.01 | 0.00 | 0.00 |  | 1000 | 18 | 8 |
| ONE | 3 | 0 | 0 | 2.19 | 0.00 | 2.19 | 0.00 | 0.00 |  | 1500 | 33 | 0 |
| BLESS | 3 | 0 | 0 | -1.65 | 0.00 | -1.65 | 1.65 | 1.65 |  | 1500 | -25 | 0 |
| APR | 2 | 1 | 50 | 3.46 | 1.20 | 2.26 | 0.00 | 0.00 |  | 500 | 17 | 6 |
| HAEDAL | 2 | 2 | 100 | -0.03 | -0.03 | 0.00 | 0.10 | 0.00 |  | 500 | -0 | -0 |
| TST | 2 | 1 | 50 | 0.64 | -0.15 | 0.79 | 0.15 | 0.00 |  | 1000 | 6 | -2 |
| G | 1 | 1 | 100 | 0.47 | 0.47 | 0.00 | 0.00 | 0.00 |  | 500 | 2 | 2 |
| 4 | 1 | 1 | 100 | -0.29 | -0.29 | 0.00 | 0.29 | 0.00 |  | 500 | -1 | -1 |
| ERA | 1 | 0 | 0 | 2.86 | 0.00 | 2.86 | 0.00 | 0.00 |  | 500 | 14 | 0 |
| NIL | 1 | 0 | 0 | -0.73 | 0.00 | -0.73 | 0.73 | 0.73 |  | 500 | -4 | 0 |
| MITO | 1 | 1 | 100 | 1.10 | 1.10 | 0.00 | 0.00 | 0.00 |  | 500 | 5 | 5 |
| TLM | 1 | 1 | 100 | 0.14 | 0.14 | 0.00 | 0.00 | 0.00 |  | 500 | 1 | 1 |
| ZEREBRO | 1 | 0 | 0 | 1.65 | 0.00 | 1.65 | 0.00 | 0.00 |  | 500 | 8 | 0 |

Coins whose net $ changes sign without the shallow rungs: 2 of 56 (ICNT, Q); coins with no shallow fill: 8; coins whose shallow part is below zero: 13, above zero: 34. Of the 17 coins with >= 30 trades the shallow rungs are at least half of the fills on 9, under a tenth on 2.

### The base without the rungs under 3 %, judged by the critic's rule (one more cell on this month)

- trades 839 of 1 998; coins above / equal / below the base by net $: 13 / 9 / 34.
- outside the P1a band (one capital) above / below: all coins 2 / 9; >= 30-trade coins 1 / 1; UAI out 1 / 1; six out 0 / 1.
- largest drawdown 53.5 % (UAI) against the base's 53.6 %; ex-UAI 13.7 %; worst coin -51.3 % (UAI); dd lower on 27 coins, higher on 1.
- ex-UAI money 98 % of the base's, ex-six 79 %. Rule: **no: < 3** (alt six: no: < 3).

## R0b-2. Printed size at the level against the 500 $ of a rung — ONLY the older v2 headline ladder (H7, 830 fills, 66 coins), NOT the 1 998 fills of the base

P = notional printed at or through the level within 1 s of the touch; counted size = min(500 $, 10 % x P), under 50 $ it does not count (H7 rule, fixed before its run). 25 % share as the sensitivity. Parts as counts of fills and of coins; no pooled median or mean of P or of the size. Per coin and depth: `r0b-printed-size-h7-per-coin.csv` (fills, fills counted under 500 $, not counted at all).

| set | depth in % of the price | fills | coins with fills | fills counted under 500 $ | of them: not counted at all (< 50 $) | fills under 500 $ at a 25 % share | coins with >= 5 fills here | of them: half or more of the coin's fills under 500 $ | of them: none under 500 $ |
|---|---|---|---|---|---|---|---|---|---|
| all 830 fills (two months) | < 1 % | 8 | 4 | 2 | 1 | 2 | 1 | 0 | 0 |
| all 830 fills (two months) | 1 - 2 % | 82 | 19 | 23 | 6 | 13 | 4 | 1 | 0 |
| all 830 fills (two months) | 2 - 3 % | 97 | 35 | 29 | 11 | 24 | 6 | 0 | 1 |
| all 830 fills (two months) | 3 - 5 % | 233 | 52 | 86 | 25 | 55 | 16 | 3 | 2 |
| all 830 fills (two months) | 5 - 10 % | 297 | 53 | 51 | 19 | 40 | 18 | 0 | 5 |
| all 830 fills (two months) | >= 10 % | 113 | 30 | 10 | 1 | 3 | 8 | 0 | 4 |
| month 14.10 - 13.11 | < 1 % | 6 | 2 | 1 | 0 | 1 | 1 | 0 | 0 |
| month 14.10 - 13.11 | 1 - 2 % | 14 | 4 | 4 | 2 | 3 | 1 | 0 | 0 |
| month 14.10 - 13.11 | 2 - 3 % | 17 | 8 | 6 | 3 | 5 | 1 | 0 | 1 |
| month 14.10 - 13.11 | 3 - 5 % | 32 | 12 | 11 | 5 | 8 | 2 | 0 | 1 |
| month 14.10 - 13.11 | 5 - 10 % | 54 | 10 | 9 | 3 | 8 | 4 | 0 | 1 |
| month 14.10 - 13.11 | >= 10 % | 33 | 8 | 2 | 0 | 0 | 2 | 0 | 1 |

H7 fills with depth under 3 % of the price: 187 of 830; the base's shallow fills are 58 % of 1 998, so the 830 fills of the older ladder do not stand for them. The printed size for the base's 1 998 fills is NOT measured (no stored P; the tape is on srv).

## R0b-3. Messages a minute with the rungs under 3 % removed — a MODEL, not a count

A9 counted messages per coin and class, never per rung (A9 README: «Messages per rung were not counted»). Model: the 10 rungs of a side carry equal message loads (placed and cancelled together with the gate; amends ignored); rung r is shallow for a coin when (pooled median depth in V of the fills of rung r) x (the coin's median V in % of the price) < 3 %. keep share = rungs kept / 10. Label: модель / догадка.

- the 35 coins of A9 (cell `1tick` = the base ladder as it runs): 1290370 messages in the month; keep share per coin 0.2 - 1.0 (26 of the 35 coins lose at least one rung); modelled total 870141 = 67 % of the measured.
- the account's peak minute (all coins at once, as counted): 1373 messages against the 1 200 limit. The composition of that minute by coin is not stored, so the modelled peak is a range: 275 (every coin at the lowest keep share) - 1373; at the month's message-weighted ratio 926.
- NOT measured: whether the shallow rungs are most of the messages; the model says 33 % of them under uniform load per rung. A9's own numbers: 97.8 - 99.7 % of the cancels are the gate going off, so the load follows the gate, not the rung depth.

| coin (top 15 by messages) | messages (A9, measured) | place | amend | cancel | V % of price (median) | keep share (model) | messages kept (model) | own peak 60 s (A9) |
|---|---|---|---|---|---|---|---|---|
| AIN | 186021 | 69716 | 28561 | 69614 | 0.74 | 0.8 | 148817 | 756 |
| AGT | 157884 | 65490 | 17172 | 65443 | 0.99 | 0.9 | 142096 | 619 |
| ARIA | 149617 | 66149 | 11076 | 66006 | 0.43 | 0.4 | 59847 | 770 |
| UAI | 130040 | 58115 | 6902 | 58084 | 0.60 | 0.6 | 78024 | 604 |
| Q | 122261 | 40712 | 26261 | 40614 | 0.68 | 0.7 | 85583 | 771 |
| BR | 99435 | 44974 | 9075 | 44967 | 0.51 | 0.5 | 49718 | 490 |
| IRYS | 58600 | 20342 | 14701 | 20319 | 1.54 | 1.0 | 58600 | 645 |
| ARC | 55341 | 25606 | 3949 | 25602 | 0.52 | 0.5 | 27670 | 536 |
| BULLA | 45792 | 17953 | 5107 | 17928 | 0.66 | 0.6 | 27475 | 694 |
| ICNT | 39974 | 17650 | 3116 | 17638 | 0.39 | 0.4 | 15990 | 690 |
| TRUTH | 39737 | 16047 | 5705 | 16026 | 0.62 | 0.6 | 23842 | 692 |
| BLESS | 31334 | 13787 | 3283 | 13784 | 1.57 | 1.0 | 31334 | 557 |
| PTB | 30586 | 12360 | 2683 | 12348 | 0.58 | 0.6 | 18352 | 555 |
| ONE | 25226 | 11670 | 1745 | 11667 | 0.66 | 0.6 | 15136 | 534 |
| ZEREBRO | 15069 | 6776 | 1394 | 6775 | 1.21 | 1.0 | 15069 | 373 |

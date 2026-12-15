# TK-1107 gate, part 2 — the TK-989 statistic «raw book top at tb vs the last same-side print before t» by group

Set = TK-989 round 3 item 5 (groups t ≥ A, readable book, t − tb ≤ L_B, no E filter). Sign: + = the book top is worse for us than the print, bps. n = groups.

Every cell is a count of groups (k of n) or a median; the one mean is TK-989's printed number, the number under test, with the counts beside it (owner: «в среднем вообще нахуй забудь слово»).

| class | S | groups | TK-989's printed mean (the number under test) | median | groups with dev > +20 bps | groups with dev < −20 bps | groups with dev ≤ 0 |
|---|---|---|---|---|---|---|---|
| e1 | 500 | 804 | -37.0 | -26.9 | 2 of 804 | 482 of 804 | 790 of 804 |
| e1 | 2500 | 528 | -47.0 | -37.2 | 0 of 528 | 382 of 528 | 522 of 528 |
| e2 | 500 | 548 | -23.0 | -17.5 | 2 of 548 | 240 of 548 | 533 of 548 |
| e2 | 2500 | 392 | -30.7 | -22.8 | 0 of 392 | 211 of 392 | 385 of 392 |
| e12 | 500 | 116 | -73.6 | -65.0 | 0 of 116 | 108 of 116 | 116 of 116 |
| e12 | 2500 | 91 | -88.7 | -80.3 | 0 of 91 | 85 of 91 | 91 of 91 |
| rt | 500 | 884 | +36.9 | +31.0 | 518 of 884 | 36 of 884 | 247 of 884 |
| rt | 2500 | 489 | +66.0 | +58.6 | 363 of 489 | 15 of 489 | 85 of 489 |
| trail | 500 | 254 | +56.1 | +55.6 | 148 of 254 | 12 of 254 | 91 of 254 |
| trail | 2500 | 97 | +71.1 | +81.7 | 63 of 97 | 3 of 97 | 29 of 97 |
| stop | 500 | 52 | -62.7 | -22.6 | 0 of 52 | 29 of 52 | 50 of 52 |
| stop | 2500 | 12 | -70.9 | -19.3 | 0 of 12 | 6 of 12 | 12 of 12 |

## rt, S 500: the counts and the median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms

| age of the last print (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 0.0] | 225 (25 % of 884) | 194 of 225 | 3 of 225 | +61.7 |
| (0.0, 10.0] | 576 (65 % of 884) | 316 of 576 | 30 of 576 | +24.5 |
| (10.0, 100.0] | 48 (5 % of 884) | 8 of 48 | 2 of 48 | +0.0 |
| (100.0, 1000.0] | 28 (3 % of 884) | 0 of 28 | 1 of 28 | -0.2 |
| (1000.0, 10000.0] | 7 (1 % of 884) | 0 of 7 | 0 of 7 | -2.9 |

| t − tb (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 10.0] | 165 | 69 of 165 | 7 of 165 | +11.9 |
| (10.0, 25.0] | 329 | 222 of 329 | 9 of 329 | +39.7 |
| (25.0, 50.0] | 293 | 182 of 293 | 14 of 293 | +35.0 |
| (50.0, 100.0] | 97 | 45 of 97 | 6 of 97 | +14.6 |

| t − A (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 0.0] | 204 | 69 of 204 | 11 of 204 | +0.0 |
| (0.0, 5.0] | 340 | 243 of 340 | 11 of 340 | +39.5 |
| (5.0, 25.0] | 269 | 183 of 269 | 10 of 269 | +38.7 |
| (25.0, 100.0] | 71 | 23 of 71 | 4 of 71 | +6.3 |

## trail, S 500: the counts and the median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms

| age of the last print (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 0.0] | 53 (21 % of 254) | 48 of 53 | 1 of 53 | +93.8 |
| (0.0, 10.0] | 156 (61 % of 254) | 98 of 156 | 11 of 156 | +61.4 |
| (10.0, 100.0] | 26 (10 % of 254) | 2 of 26 | 0 of 26 | +0.0 |
| (100.0, 1000.0] | 15 (6 % of 254) | 0 of 15 | 0 of 15 | -0.8 |
| (1000.0, 10000.0] | 4 (2 % of 254) | 0 of 4 | 0 of 4 | -2.3 |

| t − tb (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 10.0] | 34 | 20 of 34 | 1 of 34 | +31.1 |
| (10.0, 25.0] | 104 | 77 of 104 | 4 of 104 | +91.3 |
| (25.0, 50.0] | 96 | 42 of 96 | 7 of 96 | +0.0 |
| (50.0, 100.0] | 20 | 9 of 20 | 0 of 20 | +8.1 |

| t − A (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 0.0] | 66 | 17 of 66 | 5 of 66 | +0.0 |
| (0.0, 5.0] | 98 | 71 of 98 | 5 of 98 | +87.9 |
| (5.0, 25.0] | 75 | 55 of 75 | 2 of 75 | +84.5 |
| (25.0, 100.0] | 15 | 5 of 15 | 0 of 15 | +5.4 |

## e1, S 500: the counts and the median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms

| age of the last print (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 0.0] | 138 (17 % of 804) | 0 of 138 | 109 of 138 | -43.4 |
| (0.0, 10.0] | 621 (77 % of 804) | 1 of 621 | 367 of 621 | -25.4 |
| (10.0, 100.0] | 45 (6 % of 804) | 1 of 45 | 6 of 45 | -6.9 |

| t − tb (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 10.0] | 109 | 0 of 109 | 56 of 109 | -22.2 |
| (10.0, 25.0] | 211 | 0 of 211 | 135 of 211 | -27.9 |
| (25.0, 50.0] | 304 | 0 of 304 | 189 of 304 | -28.3 |
| (50.0, 100.0] | 179 | 2 of 179 | 102 of 179 | -23.4 |
| (100.0, 200.0] | 1 | 0 of 1 | 0 of 1 | -18.5 |

| t − A (ms) | groups | dev > +20 bps | dev < −20 bps | median dev bps |
|---|---|---|---|---|
| (-1.0, 0.0] | 104 | 0 of 104 | 60 of 104 | -24.5 |
| (0.0, 5.0] | 361 | 0 of 361 | 232 of 361 | -31.6 |
| (5.0, 25.0] | 268 | 0 of 268 | 162 of 268 | -26.2 |
| (25.0, 100.0] | 71 | 2 of 71 | 28 of 71 | -14.0 |

rt S 500, per leg (the median of the leg's groups): legs 262, legs whose median dev is > +20 bps 102 of 262, < −20 bps 11 of 262, median over legs of the leg median +1.8

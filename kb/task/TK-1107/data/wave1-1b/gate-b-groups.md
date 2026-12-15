# TK-1107 gate, part 2 — the TK-989 statistic «raw book top at tb vs the last same-side print before t» by group

Set = TK-989 round 3 item 5 (groups t ≥ A, readable book, t − tb ≤ L_B, no E filter). Sign: + = the book top is worse for us than the print, bps. n = groups.

| class | S | groups | mean (TK-989 prints this) | median | mean after dropping the top 5 % by |dev| | share |dev| > 20 bps | share dev ≤ 0 |
|---|---|---|---|---|---|---|---|
| e1 | 500 | 804 | -37.0 | -26.9 | -31.3 | 60 % | 98 % |
| e1 | 2500 | 528 | -47.0 | -37.2 | -41.2 | 72 % | 99 % |
| e2 | 500 | 548 | -23.0 | -17.5 | -19.0 | 44 % | 97 % |
| e2 | 2500 | 392 | -30.7 | -22.8 | -25.2 | 54 % | 98 % |
| e12 | 500 | 116 | -73.6 | -65.0 | -67.6 | 93 % | 100 % |
| e12 | 2500 | 91 | -88.7 | -80.3 | -81.8 | 93 % | 100 % |
| rt | 500 | 884 | +36.9 | +31.0 | +30.6 | 63 % | 28 % |
| rt | 2500 | 489 | +66.0 | +58.6 | +56.7 | 77 % | 17 % |
| trail | 500 | 254 | +56.1 | +55.6 | +48.1 | 63 % | 36 % |
| trail | 2500 | 97 | +71.1 | +81.7 | +64.0 | 68 % | 30 % |
| stop | 500 | 52 | -62.7 | -22.6 | -36.3 | 56 % | 96 % |
| stop | 2500 | 12 | -70.9 | -19.3 | -44.1 | 50 % | 100 % |

## rt, S 500: the mean and median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms

| age of the last print (ms) | groups | share | mean dev bps | median dev bps | share > 20 bps |
|---|---|---|---|---|---|
| (-1.0, 0.0] | 225 | 25 % | +65.0 | +61.7 | 88 % |
| (0.0, 10.0] | 576 | 65 % | +31.0 | +24.5 | 60 % |
| (10.0, 100.0] | 48 | 5 % | +6.0 | +0.0 | 21 % |
| (100.0, 1000.0] | 28 | 3 % | -2.3 | -0.2 | 4 % |
| (1000.0, 10000.0] | 7 | 1 % | -3.5 | -2.9 | 0 % |

| t − tb (ms) | groups | mean dev bps | median dev bps |
|---|---|---|---|
| (-1.0, 10.0] | 165 | +19.8 | +11.9 |
| (10.0, 25.0] | 329 | +41.1 | +39.7 |
| (25.0, 50.0] | 293 | +44.4 | +35.0 |
| (50.0, 100.0] | 97 | +29.6 | +14.6 |

| t − A (ms) | groups | mean dev bps | median dev bps |
|---|---|---|---|
| (-1.0, 0.0] | 204 | +15.3 | +0.0 |
| (0.0, 5.0] | 340 | +44.4 | +39.5 |
| (5.0, 25.0] | 269 | +48.6 | +38.7 |
| (25.0, 100.0] | 71 | +19.3 | +6.3 |

## trail, S 500: the mean and median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms

| age of the last print (ms) | groups | share | mean dev bps | median dev bps | share > 20 bps |
|---|---|---|---|---|---|
| (-1.0, 0.0] | 53 | 21 % | +97.1 | +93.8 | 92 % |
| (0.0, 10.0] | 156 | 61 % | +57.7 | +61.4 | 70 % |
| (10.0, 100.0] | 26 | 10 % | +6.1 | +0.0 | 8 % |
| (100.0, 1000.0] | 15 | 6 % | -2.3 | -0.8 | 0 % |
| (1000.0, 10000.0] | 4 | 2 % | -3.8 | -2.3 | 0 % |

| t − tb (ms) | groups | mean dev bps | median dev bps |
|---|---|---|---|
| (-1.0, 10.0] | 34 | +41.2 | +31.1 |
| (10.0, 25.0] | 104 | +74.9 | +91.3 |
| (25.0, 50.0] | 96 | +47.0 | +0.0 |
| (50.0, 100.0] | 20 | +27.4 | +8.1 |

| t − A (ms) | groups | mean dev bps | median dev bps |
|---|---|---|---|
| (-1.0, 0.0] | 66 | +20.2 | +0.0 |
| (0.0, 5.0] | 98 | +73.8 | +87.9 |
| (5.0, 25.0] | 75 | +64.7 | +84.5 |
| (25.0, 100.0] | 15 | +56.0 | +5.4 |

## e1, S 500: the mean and median of the offset by the age of the print the book is compared with (t − time of the last same-side print), ms

| age of the last print (ms) | groups | share | mean dev bps | median dev bps | share > 20 bps |
|---|---|---|---|---|---|
| (-1.0, 0.0] | 138 | 17 % | -53.2 | -43.4 | 79 % |
| (0.0, 10.0] | 621 | 77 % | -35.4 | -25.4 | 59 % |
| (10.0, 100.0] | 45 | 6 % | -8.9 | -6.9 | 16 % |

| t − tb (ms) | groups | mean dev bps | median dev bps |
|---|---|---|---|
| (-1.0, 10.0] | 109 | -30.0 | -22.2 |
| (10.0, 25.0] | 211 | -40.8 | -27.9 |
| (25.0, 50.0] | 304 | -39.1 | -28.3 |
| (50.0, 100.0] | 179 | -33.2 | -23.4 |
| (100.0, 200.0] | 1 | -18.5 | -18.5 |

| t − A (ms) | groups | mean dev bps | median dev bps |
|---|---|---|---|
| (-1.0, 0.0] | 104 | -38.2 | -24.5 |
| (0.0, 5.0] | 361 | -41.9 | -31.6 |
| (5.0, 25.0] | 268 | -34.8 | -26.2 |
| (25.0, 100.0] | 71 | -18.8 | -14.0 |

rt S 500, per leg (groups averaged within the leg): legs 262, mean of leg means +20.3, median of leg means +1.6, share of legs with leg mean > 20 bps 39 %

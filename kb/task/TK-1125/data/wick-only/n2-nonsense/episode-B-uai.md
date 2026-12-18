# Episode B: UAI 08.11 05:20 (GMT+4): every fill entered 05:15-05:45 GMT+4, under every N2 variant

how: 0 = maker limit at the live centre, 1 = taker at arrival (the target was already through when the exit order reached the book), 2 = time-out taker, 8 = stop (taker), 9 = the stack leaves with a stopped position, 10 = maker at break-even after the clock. $ after fees, 500 $ a fill.

| variant | fills | $ | worst fill $ | held < 1 s | how 1 | first / last exit |
|---|---|---|---|---|---|---|
| h6c | 10 | -1569 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| h6c+Gd | 10 | -1569 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| nr | 10 | -1569 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| nr+Gd | 10 | -1569 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| nr+Gd+cap2 | 2 | -335 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| c: cap1 | 1 | -168 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| a: gate10 | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| a: gate8 | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| a: gate12 | 3 | -227 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| a: gate15 | 6 | -491 | -168 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| b: gate10+cap1 | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| d: gate10+BE60 | 1 | +0 | 0 | 0 | 0 | 08.11 05:22:21 / 08.11 05:22:21 |
| d: gate10+BE120 | 1 | +0 | 0 | 0 | 0 | 08.11 05:23:09 / 08.11 05:23:09 |
| d: gate10+BE300 | 1 | -138 | -138 | 0 | 0 | 08.11 06:08:59 / 08.11 06:08:59 |
| d2: gate10+tout60 | 1 | -3 | -3 | 0 | 0 | 08.11 05:22:09 / 08.11 05:22:09 |
| d2: gate10+tout120 | 1 | +10 | 10 | 0 | 0 | 08.11 05:23:09 / 08.11 05:23:09 |
| d2: gate10+tout300 | 1 | -82 | -82 | 0 | 0 | 08.11 05:26:09 / 08.11 05:26:09 |
| e: gate10+stop10V | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| e: gate10+stop15V | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| e: gate10+stop20V | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| f: gate10+leg1V | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| f: gate10+leg0.5V | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| f: gate10+leg2V | 1 | -136 | -136 | 0 | 0 | 08.11 05:34:03 / 08.11 05:34:03 |
| g: gate10+stop15V+tout120 | 1 | +10 | 10 | 0 | 0 | 08.11 05:23:09 / 08.11 05:23:09 |

## h6c: 10 fills, -1569 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |
| 2 | 1 | long | 08.11 05:20:35.746 | 0.12220 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.1 |
| 3 | 2 | long | 08.11 05:20:35.746 | 0.12190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -166.3 |
| 4 | 3 | long | 08.11 05:20:35.746 | 0.12170 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -165.7 |
| 5 | 4 | long | 08.11 05:21:00.387 | 0.12060 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -162.7 |
| 6 | 5 | long | 08.11 05:21:00.387 | 0.12020 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -161.5 |
| 7 | 6 | long | 08.11 05:21:00.387 | 0.11940 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -159.3 |
| 8 | 7 | long | 08.11 05:21:00.387 | 0.11860 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -157.0 |
| 9 | 8 | long | 08.11 05:21:00.390 | 0.11700 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.321 | -152.3 |
| 10 | 9 | long | 08.11 05:23:13.810 | 0.10420 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 649.901 | -109.5 |

## h6c+Gd: 10 fills, -1569 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |
| 2 | 1 | long | 08.11 05:20:35.746 | 0.12220 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.1 |
| 3 | 2 | long | 08.11 05:20:35.746 | 0.12190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -166.3 |
| 4 | 3 | long | 08.11 05:20:35.746 | 0.12170 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -165.7 |
| 5 | 4 | long | 08.11 05:21:00.387 | 0.12060 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -162.7 |
| 6 | 5 | long | 08.11 05:21:00.387 | 0.12020 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -161.5 |
| 7 | 6 | long | 08.11 05:21:00.387 | 0.11940 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -159.3 |
| 8 | 7 | long | 08.11 05:21:00.387 | 0.11860 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -157.0 |
| 9 | 8 | long | 08.11 05:21:00.390 | 0.11700 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.321 | -152.3 |
| 10 | 9 | long | 08.11 05:23:13.810 | 0.10420 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 649.901 | -109.5 |

## nr: 10 fills, -1569 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |
| 2 | 1 | long | 08.11 05:20:35.746 | 0.12220 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.1 |
| 3 | 2 | long | 08.11 05:20:35.746 | 0.12190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -166.3 |
| 4 | 3 | long | 08.11 05:20:35.746 | 0.12170 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -165.7 |
| 5 | 4 | long | 08.11 05:21:00.387 | 0.12060 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -162.7 |
| 6 | 5 | long | 08.11 05:21:00.387 | 0.12020 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -161.5 |
| 7 | 6 | long | 08.11 05:21:00.387 | 0.11940 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -159.3 |
| 8 | 7 | long | 08.11 05:21:00.387 | 0.11860 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -157.0 |
| 9 | 8 | long | 08.11 05:21:00.390 | 0.11700 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.321 | -152.3 |
| 10 | 9 | long | 08.11 05:23:13.810 | 0.10420 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 649.901 | -109.5 |

## nr+Gd: 10 fills, -1569 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |
| 2 | 1 | long | 08.11 05:20:35.746 | 0.12220 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.1 |
| 3 | 2 | long | 08.11 05:20:35.746 | 0.12190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -166.3 |
| 4 | 3 | long | 08.11 05:20:35.746 | 0.12170 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -165.7 |
| 5 | 4 | long | 08.11 05:21:00.387 | 0.12060 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -162.7 |
| 6 | 5 | long | 08.11 05:21:00.387 | 0.12020 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -161.5 |
| 7 | 6 | long | 08.11 05:21:00.387 | 0.11940 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -159.3 |
| 8 | 7 | long | 08.11 05:21:00.387 | 0.11860 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.324 | -157.0 |
| 9 | 8 | long | 08.11 05:21:00.390 | 0.11700 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 783.321 | -152.3 |
| 10 | 9 | long | 08.11 05:23:13.810 | 0.10420 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 649.901 | -109.5 |

## nr+Gd+cap2: 2 fills, -335 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |
| 2 | 1 | long | 08.11 05:20:35.746 | 0.12220 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.1 |

## c: cap1: 1 fills, -168 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |

## a: gate10: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## a: gate8: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## a: gate12: 3 fills, -227 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |
| 2 | 1 | long | 08.11 05:29:23.249 | 0.08980 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 280.462 | -46.9 |
| 3 | 2 | long | 08.11 05:29:23.249 | 0.08910 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 280.462 | -43.3 |

## a: gate15: 6 fills, -491 $ (worst -168 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:20:35.746 | 0.12240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.6 |
| 2 | 1 | long | 08.11 05:20:35.746 | 0.12220 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 807.965 | -167.1 |
| 3 | 2 | long | 08.11 05:25:43.765 | 0.09240 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 499.946 | -59.7 |
| 4 | 3 | long | 08.11 05:29:23.249 | 0.08840 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 280.462 | -39.7 |
| 5 | 4 | long | 08.11 05:29:23.250 | 0.08700 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 280.461 | -32.3 |
| 6 | 5 | long | 08.11 05:29:23.250 | 0.08560 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 280.461 | -24.7 |

## b: gate10+cap1: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## d: gate10+BE60: 1 fills, +0 $ (worst 0 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:22:21.944 | 0.11200 | 10 maker at break-even after the clock | 72.874 | +0.3 |

## d: gate10+BE120: 1 fills, +0 $ (worst 0 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:23:09.662 | 0.11200 | 10 maker at break-even after the clock | 120.592 | +0.3 |

## d: gate10+BE300: 1 fills, -138 $ (worst -138 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 06:08:59.944 | 0.08110 | 3 end-of-tape taker | 2870.874 | -137.9 |

## d2: gate10+tout60: 1 fills, -3 $ (worst -3 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:22:09.097 | 0.11130 | 2 time-out taker | 60.027 | -2.9 |

## d2: gate10+tout120: 1 fills, +10 $ (worst 10 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:23:09.662 | 0.11430 | 2 time-out taker | 120.592 | +10.5 |

## d2: gate10+tout300: 1 fills, -82 $ (worst -82 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:26:09.077 | 0.09350 | 2 time-out taker | 300.007 | -82.5 |

## e: gate10+stop10V: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## e: gate10+stop15V: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## e: gate10+stop20V: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## f: gate10+leg1V: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## f: gate10+leg0.5V: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## f: gate10+leg2V: 1 fills, -136 $ (worst -136 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:34:03.711 | 0.08140 | 0 maker at the live centre | 774.641 | -136.4 |

## g: gate10+stop15V+tout120: 1 fills, +10 $ (worst 10 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | long | 08.11 05:21:09.070 | 0.11190 | 08.11 05:23:09.662 | 0.11430 | 2 time-out taker | 120.592 | +10.5 |


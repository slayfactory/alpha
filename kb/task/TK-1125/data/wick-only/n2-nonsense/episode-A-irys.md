# Episode A: IRYS 23.10 23:10 (GMT+4): every fill entered 23:00-23:30 GMT+4, under every N2 variant

how: 0 = maker limit at the live centre, 1 = taker at arrival (the target was already through when the exit order reached the book), 2 = time-out taker, 8 = stop (taker), 9 = the stack leaves with a stopped position, 10 = maker at break-even after the clock. $ after fees, 500 $ a fill.

| variant | fills | $ | worst fill $ | held < 1 s | how 1 | first / last exit |
|---|---|---|---|---|---|---|
| h6c | 5 | +148 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:22:11 |
| h6c+Gd | 5 | +148 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:22:11 |
| nr | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| nr+Gd | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| nr+Gd+cap2 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| c: cap1 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| a: gate10 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| a: gate8 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| a: gate12 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| a: gate15 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| b: gate10+cap1 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| d: gate10+BE60 | 2 | +66 | 0 | 0 | 0 | 23.10 23:11:30 / 23.10 23:17:05 |
| d: gate10+BE120 | 1 | +0 | 0 | 0 | 0 | 23.10 23:35:45 / 23.10 23:35:45 |
| d: gate10+BE300 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| d2: gate10+tout60 | 2 | +34 | -32 | 0 | 0 | 23.10 23:11:23 / 23.10 23:17:05 |
| d2: gate10+tout120 | 2 | +9 | -57 | 0 | 0 | 23.10 23:12:23 / 23.10 23:17:05 |
| d2: gate10+tout300 | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| e: gate10+stop10V | 1 | -165 | -165 | 0 | 0 | 23.10 23:13:17 / 23.10 23:13:17 |
| e: gate10+stop15V | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| e: gate10+stop20V | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| f: gate10+leg1V | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| f: gate10+leg0.5V | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| f: gate10+leg2V | 2 | +24 | -41 | 0 | 0 | 23.10 23:13:39 / 23.10 23:17:05 |
| g: gate10+stop15V+tout120 | 2 | +9 | -57 | 0 | 0 | 23.10 23:12:23 / 23.10 23:17:05 |

## h6c: 5 fills, +148 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |
| 3 | 0 | short | 23.10 23:16:56.031 | 0.27769 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 9.214 | +88.7 |
| 4 | 0 | short | 23.10 23:19:39.439 | 0.31663 | 23.10 23:22:11.104 | 0.32691 | 0 maker at the live centre | 151.665 | -16.4 |
| 5 | 1 | short | 23.10 23:20:33.584 | 0.36459 | 23.10 23:22:11.104 | 0.32691 | 0 maker at the live centre | 97.520 | +51.5 |

## h6c+Gd: 5 fills, +148 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |
| 3 | 0 | short | 23.10 23:16:56.031 | 0.27769 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 9.214 | +88.7 |
| 4 | 0 | short | 23.10 23:19:39.439 | 0.31663 | 23.10 23:22:11.104 | 0.32691 | 0 maker at the live centre | 151.665 | -16.4 |
| 5 | 1 | short | 23.10 23:20:33.584 | 0.36459 | 23.10 23:22:11.104 | 0.32691 | 0 maker at the live centre | 97.520 | +51.5 |

## nr: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## nr+Gd: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## nr+Gd+cap2: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## c: cap1: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## a: gate10: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## a: gate8: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## a: gate12: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## a: gate15: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## b: gate10+cap1: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## d: gate10+BE60: 2 fills, +66 $ (worst 0 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:11:30.482 | 0.18522 | 10 maker at break-even after the clock | 66.687 | +0.0 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## d: gate10+BE120: 1 fills, +0 $ (worst 0 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:35:45.583 | 0.18522 | 10 maker at break-even after the clock | 1521.788 | +0.0 |

## d: gate10+BE300: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## d2: gate10+tout60: 2 fills, +34 $ (worst -32 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:11:23.799 | 0.19705 | 2 time-out taker | 60.004 | -32.0 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## d2: gate10+tout120: 2 fills, +9 $ (worst -57 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:12:23.802 | 0.20624 | 2 time-out taker | 120.007 | -56.8 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## d2: gate10+tout300: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## e: gate10+stop10V: 1 fills, -165 $ (worst -165 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:17.999 | 0.24624 | 8 stop taker | 174.204 | -164.8 |

## e: gate10+stop15V: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## e: gate10+stop20V: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## f: gate10+leg1V: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## f: gate10+leg0.5V: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## f: gate10+leg2V: 2 fills, +24 $ (worst -41 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:13:39.246 | 0.20054 | 0 maker at the live centre | 195.451 | -41.3 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |

## g: gate10+stop15V+tout120: 2 fills, +9 $ (worst -57 $)

| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | short | 23.10 23:10:23.795 | 0.18528 | 23.10 23:12:23.802 | 0.20624 | 2 time-out taker | 120.007 | -56.8 |
| 2 | 1 | short | 23.10 23:16:36.137 | 0.26300 | 23.10 23:17:05.245 | 0.22834 | 0 maker at the live centre | 29.108 | +65.8 |


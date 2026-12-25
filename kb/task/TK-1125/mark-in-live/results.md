# H-571: results (page: `../mark-in-live.md`)

Seen days, 1 October - 18 December 2026, four grids (sum / 4), 500 $ deposit, LYNUSDT out. No verdict: a label at most.
**A earns less than live: 888 $ against 954 (-67 [-257; +99]), 296 lots against 406. Its drawdown is 34 $ against 52, but live's 52 is one evening (23.10 19:55 - 24.10 01:30, nine lots, eight out in A). Without it: 34 against 41, and at an equal drawdown 1 064 against 997 $. A label, not a filter.** Records of 25.12: critic (`docs/research/reviews/tk1125-critic-2026-12-25-mark-in-live.md`, nine texts, in), verifier (`docs/research/reviews/tk1125-verifier-2026-12-25-mark-in-live.md`, LAND, four texts, in).
Cells: **live** 3404; **A** skip after a big mark row; **B** wait for a calm row; **C** A on the futures' own prints (control).

## Headline, fine step (`hold-rows.tsv`; reader `book hold`)
| cell | $ | % | drawdown $ / % | Sharpe | trades | won of 100 | plus / minus | worst lot $ | MFE / MAE, R | $ at live's drawdown |
|---|---|---|---|---|---|---|---|---|---|---|
| live | 954.2 | 190.8 | 52.4 / 10.5 | 9.91 | 406.25 | 56.1 | 1.53 | -17.4 | 2.09 / -0.87 | 954 |
| A | 887.6 | 177.5 | 34.0 / 6.8 | 10.91 | 296 | 63.2 | 1.42 | -16.8 | 2.14 / -0.81 | 1368 |
| B | 896.0 | 179.2 | 46.3 / 9.3 | 9.82 | 387.5 | 56.2 | 1.51 | -17.4 | 2.07 / -0.87 | 1015 |
| C | 730.4 | 146.1 | 32.5 / 6.5 | 10.19 | 234.5 | 64.9 | 1.34 | -16.8 | 2.22 / -0.80 | 1178 |

- «$ at live's drawdown»: live's largest fall is the same nine lots in all four grids: one observation. Read it with the row without that evening.
- Fine = the price step of the day before. By the step of the day itself (AGTUSDT's was five times coarser from 23 October) live is 993 $ at a fall of 42.5, A 894 $ at 34.0: 1 119 $ at live's fall against 993, + 13 % and not + 43 % (verifier).

| cell | Oct / Nov / Dec $ | long / short $ |
|---|---|---|
| live | 569 / 271 / 114 | 525 / 429 |
| A | 507 / 249 / 132 | 415 / 473 |
| B | 527 / 263 / 107 | 515 / 381 |
| C | 446 / 180 / 104 | 354 / 377 |

## Every contract
| cell | $ | % | drawdown $ / % | Sharpe | trades | won | plus / minus | worst $ | Oct / Nov / Dec $ | long / short $ | $ at live's drawdown |
|---|---|---|---|---|---|---|---|---|---|---|---|
| live | 1261.9 | 252.4 | 143.2 / 28.6 | 8.39 | 1142 | 48.8 | 1.48 | -26.2 | 704 / 379 / 179 | 849 / 413 | 1262 |
| A | 998.1 | 199.6 | 92.7 / 18.5 | 9.32 | 796.75 | 51.6 | 1.38 | -26.2 | 561 / 342 / 95 | 602 / 396 | 1541 |
| B | 1186.4 | 237.3 | 130.7 / 26.1 | 8.48 | 1082.75 | 49.1 | 1.46 | -26.2 | 625 / 361 / 200 | 824 / 362 | 1300 |
| C | 743.6 | 148.7 | 94.6 / 18.9 | 7.61 | 612.5 | 53.0 | 1.30 | -26.2 | 455 / 263 / 26 | 506 / 238 | 1125 |

## Reinvested (`money.tsv`; site reader, own exit price)
| cell | fine: end deposit $ / gain % / drawdown % | every contract |
|---|---|---|
| live | 2739 / 448 / 9.6 | 2446 / 389 / 35.8 |
| A | 2555 / 411 / 7.1 | 2419 / 384 / 20.2 |
| B | 2433 / 387 / 9.2 | 2337 / 367 / 33.0 |
| C | 1936 / 287 / 6.4 | 1645 / 229 / 16.1 |

Its fixed-deposit $ differ a little from the headline: fine 949 / 882 / 890 / 724, every contract 1259 / 996 / 1183 / 738.

## Difference from live, $ (`news-diff.tsv`; wider of 3-day-block and coin-day 95 % bands)
| cell | fine | without the largest coin | without the largest day | every contract |
|---|---|---|---|---|
| A | -67 [-257 .. +99] | -12 [-159 .. +106] | -12 [-183 .. +126] | -264 [-614 .. +71] |
| B | -58 [-126 .. -3] | -39 [-88 .. +5] | -39 [-87 .. +6] | -76 [-212 .. +49] |
| C | -224 [-478 .. +10] | -151 [-348 .. +51] | -145 [-394 .. +68] | -518 [-964 .. -80] |

Share of resamples where the cell beats live at an equal drawdown (`news-equal.tsv`), A / B / C: fine 0.94 / 0.39 / 0.82; every contract 0.39 / 0.51 / 0.06. 0.94 is before the choice: the best of 150 random cuts of the same size shows 0.84 - 0.86 typically and 0.94 or more in 18 of 100 tries.

## Lots that stay, move, go, are new (`gate-moves.tsv`, a grid)
| cell | fine: stay / moved / gone (R, $) / new | every contract: gone (R, $) / moved / new |
|---|---|---|
| A | 296 / 0 / 110.25 (+13.3, +67) / 0 | 361 (+54.7, +273) / 0 / 15.75 |
| B | 380.25 / 7.25 / 18.75 (+12.1, +60) / 0 | 60.5 / 16.25 / 1.25 |
| C | 233.5 / 0 / 172.75 (+46.3, +232) / 1 | 542.5 (+99.4, +497) / 0 / 13 |

R a lot, fine: all live 0.47; A keeps 0.60 and takes out 0.12; C keeps 0.62 and takes out 0.27.

## Random control (`gate-random.tsv`: as many lots a grid, day and side removed at random, 4 000 draws)
| cell | fine: $ (random median, 95 %) / share of draws with more $ | drawdown $ (random median) / share with less | every contract: share more $ / less drawdown |
|---|---|---|---|
| A | 888 (782, 722-839) / 0.000 | 34.0 (42.4) / 0.004 | 0.34 / 0.21 |
| B | 894 (899, 861-935) / 0.61 | 46.5 / 0.47 | 0.96 / 0.46 |
| C | 723 (638, 574-700) / 0.004 | 32.5 / 0.014 | 0.34 / 0.001 |

Drawn in each grid by itself; A takes out the same lots in all four. With whole blows drawn once for all grids the drawdown share is 0.01 for one cut, 0.10 for as many blows in each day and side, 0.80 for the best of 150.

## Scoreboard 1: fills in a flying stick (`gate-board.tsv`, a grid)
| cell | stopped within 1 s: lots / R | within 0.1 s: lots / $ | of live's 0.1-s dead taken out (their $) | share <= 0.1 / > 0.25 | sticks live took whole and the cell lost ($) |
|---|---|---|---|---|---|
| live | 109.75 / -102.1 | 77 / -337 | - | 80.75 / 204.25 | - |
| A | 70.25 / -64.8 | 53.25 / -234 | 23.75 (-103) | 68.25 / 129.25 | 12.5 (104) |
| B | 106.75 / -99.7 | 75 / -330 | 1.5 (-4) | 75.75 / 192.25 | 5 (41) |
| C | 52.25 / -48.5 | 39.25 / -172 | 37.75 (-165) | 58.25 / 96.25 | 22.5 (195) |

Every contract: stopped within 1 s live 331 / A 228.5 / B 313.75 / C 176.25; within 0.1 s 198.25 / 149.75 / 191.25 / 119.75; taken out of live's: - / 51.25 / 6.5 / 81.
A is not «not in where the stick still flies»: 31 of 100 of the lots stopped within 0.1 s go, and 27 of 100 of all lots.
(The R of live's 109.75 is -102.1 here; `still-flying.md` has -91.1 on its own basis.)

## Scoreboard 2: share of the stick left beyond the fill (`gate-third.tsv`, all / long / short)
Tip `half`: the stick ends when half of the way has come back; `whole`: the whole way (the critic's second tip). A gain is said only where both show it.
Last third against live, points, half / whole: fine A +3.5 / +1.4, B +0.4 / +0.8, C +7.8 / +4.9; every contract A +1.3 / +0.4, B +0.6 / +0.5, C +2.3 / +0.8. No band was computed for these; C, the control, gains more than A.
Gate on live, fine, tip half: 64.9 / 71.5 / 77.2 of 100, last third +281.1 R, rest 92.75 lots -91.3 R = the reference.
Fine step (all sides):
| cell | tip | last fifth / quarter / third, of 100 | R inside the third / the rest (lots) | stopped within 1 s, of 100 (a grid) | live filled further out after (lots a grid) |
|---|---|---|---|---|---|
| live | half | 64.9 / 71.5 / 77.2 | 281.1 / -91.3 (93) | 27.0 (109.8) | 1.00 |
| live | whole | 47.1 / 55.8 / 63.0 | 291.1 / -101.3 (150) | 27.0 (109.8) | 1.00 |
| A | half | 69.0 / 76.4 / 80.7 | 235.0 / -58.6 (57) | 23.7 (70.2) | 0.00 |
| A | whole | 47.7 / 57.9 / 64.4 | 240.4 / -63.9 (105) | 23.7 (70.2) | 0.00 |
| B | half | 65.0 / 71.9 / 77.6 | 269.0 / -90.9 (87) | 27.5 (106.8) | 1.00 |
| B | whole | 47.0 / 55.9 / 63.8 | 274.4 / -96.3 (140) | 27.5 (106.8) | 1.00 |
| C | half | 73.0 / 80.3 / 85.0 | 184.5 / -39.7 (35) | 22.3 (52.2) | 0.00 |
| C | whole | 49.6 / 60.7 / 67.9 | 195.8 / -51.0 (75) | 22.3 (52.2) | 0.00 |

| cell | long: third, of 100, half / whole | short: third, of 100, half / whole |
|---|---|---|
| live | 79.3 / 68.9 | 75.9 / 59.4 |
| A | 81.3 / 71.9 | 80.3 / 60.2 |
| B | 79.5 / 70.6 | 76.5 / 59.7 |
| C | 84.8 / 75.4 | 85.1 / 63.7 |

Every contract (all sides):
| cell | tip | last fifth / quarter / third, of 100 | R inside the third / the rest (lots) | stopped within 1 s, of 100 (a grid) | live filled further out after (lots a grid) |
|---|---|---|---|---|---|
| live | half | 58.7 / 66.2 / 75.1 | 546.4 / -294.6 (285) | 29.0 (331.0) | 4.25 |
| live | whole | 43.6 / 52.1 / 63.1 | 589.4 / -337.6 (422) | 29.0 (331.0) | 4.25 |
| A | half | 59.6 / 67.4 / 76.4 | 406.3 / -207.0 (188) | 28.7 (228.5) | 0.25 |
| A | whole | 42.3 / 51.9 / 63.5 | 444.9 / -245.6 (291) | 28.7 (228.5) | 0.25 |
| B | half | 59.0 / 66.5 / 75.7 | 512.9 / -276.2 (264) | 29.0 (313.8) | 3.25 |
| B | whole | 43.5 / 52.1 / 63.6 | 551.6 / -314.9 (394) | 29.0 (313.8) | 3.25 |
| C | half | 60.8 / 68.0 / 77.4 | 304.2 / -156.7 (138) | 28.8 (176.2) | 0.25 |
| C | whole | 42.2 / 51.8 / 63.9 | 344.7 / -197.1 (221) | 28.8 (176.2) | 0.25 |

| cell | long: third, of 100, half / whole | short: third, of 100, half / whole |
|---|---|---|
| live | 76.0 / 66.5 | 74.2 / 59.7 |
| A | 76.1 / 67.2 | 76.8 / 60.1 |
| B | 76.4 / 67.0 | 75.0 / 60.2 |
| C | 75.7 / 66.6 | 79.1 / 61.4 |

## Gap fifths, live (`gate-gap.tsv`): how far the mark still stands from the order at the send
| fifth | gap %, fine | R a lot / $ / stopped share, fine | every contract |
|---|---|---|---|
| 1 | -7.29 .. 5.14 | 0.49 / 199 / 0.49 | 0.28 / 320 / 0.51 |
| 2 | 5.14 .. 5.72 | 0.83 / 339 / 0.41 | 0.37 / 422 / 0.47 |
| 3 | 5.72 .. 6.45 | 0.34 / 137 / 0.44 | 0.13 / 147 / 0.49 |
| 4 | 6.45 .. 7.65 | 0.06 / 24 / 0.55 | 0.195 / 223 / 0.53 |
| 5 | 7.65 .. 26.49 | 0.63 / 255 / 0.38 | 0.13 / 149 / 0.50 |

No order without stored mark rows.

## Orders (`gate-orders.tsv`, every contract, a grid)
Live sends 3312 orders (1320.75 fills); 1497 of them (240.75 fills) were in the book when a big row became known and stay.
A never sends 1060.25 (428.5 of them filled in live). B sends 299.5 later: 101.5 of them were filled in live, 54.25 in B, and never 51.75. C never sends 1636 (670.25).

## The ten largest lots A takes out, fine step, by hand (`gate-largest.tsv`)
6 are IRYSUSDT, then FIGHTUSDT, AGTUSDT twice, EVAAUSDT. Nine won (+13.9 .. +50.1 $), one lost (IRYSUSDT -17.4 $, stopped after 4.1 s).
In the mark rows after the send the move often went on in the stick's way (IRYSUSDT: 3.00, 1.00; FIGHTUSDT: 2.87, 2.12) and the lot won all the same.
By result, nine of the ten were not right to go.

## Attack
- A was picked on these very days as the best of about 150 cuts. Nothing here is new evidence for it; the engine run only shows what the queue and the re-sends leave of it.
- Dollars: A, B and C all earn less than live. What A gains is the drawdown, and no band was computed for the drawdown itself.
- The mark never speaks alone on the fine step: A's lots are all among C's. The prints at 2.13 % in a second (as many lots as A, a look after the fact) give 932 $ at a fall of 37.4, 1 305 at live's: the mark adds nothing seen here to our own tape.
- Every contract: not told from removal at random. Off the fine step, where A was not picked, it takes out the better lots: +0.17 R against +0.04 kept, 99 $ against 310, better in 0.09 of resamples.
- 250 ms from the row's stamp to our knowing it is assumed, not measured; no other delay was run.
- Power (model): the paired $ difference of A has a standard error of about 91 $ (fine); 79 new days would show a difference at 80 of 100 only from about 255 $. A's -67 $ cannot be seen that way; nor could B's -58 $ (error about 31 $, needs 88 $).

## Not checked
At a flight of 5 - 8 ms A was not run (the row's delay, from stored rows: known after 95 / 500 / 1 000 ms the decision turns on 3 / 1 / 5 lots a grid of 406, 875 - 886 $); the thresholds 1 %, 0.3 %, 60 s (fixed by design); other readings of B (here: the first calm row later than the last big one, no fresh bounce); a band for drawdowns; the older `share.rs` beyond its figures being reproduced (it reads one day file, so it cuts a tip at midnight; the gate figures are the same with the next day read).

## What to try next
- A as a forward row on new days, registered before them, judged by drawdown and by $ at live's drawdown, with C beside it.
- No engine run of A with the order's life of 1 s: 776 $ at a fall of 40.4, worse than either one.
- In the next edit of `markgate_read.rs::run` the key of `blows` / `share` needs the price beside the blow (it printed 202 for live's «> 0.25» in place of 204.25; no other figure moves).
- Losses of lots already open: H-572 (another executor).

## Deviations
- Gate 3404: `fills.tsv` rows equal to the stored ones in every column but `mfe_bps` / `mae_bps` (51-53 rows a grid): the stored rows predate the fix `34c1f32f3`; all 208 rows are lots whose exit `stop-news` moved.
- Scoreboard 2 and its second tip were added while the run and the read went on; the cells were not changed.

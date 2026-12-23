# The hold of the order after the signal (H-528 = PS-1531)

Page: `long-wait-draft.md` (branch `t3/tk1125-records-5`). Branch `t3/tk1125-long-wait`. Owner: «попробуй повводить различные задержки от сигнала до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у всех. поделай выводы сообщи результат»; made exact: the delay is from the signal to the order.

## State

- Key: `hd=<ms>` in `flight_fill` (`src/wickentry/blow.rs`; the page calls it `bh`, which the engine already uses for the side state). Tests in `blow_tests.rs`. Commit `ab17de99d`.
- Engine pass: `tools/p42/tk1125/hold/run.sh` (srv `/data/tk1125/hold/`, binary `alpha-wickentry-hd`), cells 1504, 3000 + ms (holds), 1808 - 1840 and 9060 - 9602 (network).
- Reader: `book hold` (`src/wickentry/book/hold.rs`): rows 1, 2, 3, 3b, 4, the hold-16 gate, six lots beside the tape.

## Rows 1 and 2: the hold (`hd`), fine step

Engine turn `tk1125-hold` + `tk1125-hold2` (grids 250 and 750 kept in `/dev/shm`, `/` was under 15 GB), binary `alpha-wickentry-hd` (md5 5c23a76d): `gate1504 equal` and the 8 / 12 / 20 / 40 ms network cells equal to `delay/run`, four grids. Walk with `--beyond-after`, 75 445 lots. All tables and columns: `long-wait/hold-tables.md`, `long-wait/hold-*.tsv`.

| hold ms | $ (% of 500) | dd $ | trades | won % | long / short $ | diff to 0 [band] | kept / new / lost |
|---|---|---|---|---|---|---|---|
| 0 | 1009 (202) | 52 | 406 | 57 | 545 / 464 | - | 406 / 0 / 0 |
| 16 | 283 (57) | 69 | 255 | 51 | 260 / 23 | -726 [-1063 .. -451] | 252 / 3 / 154 |
| 50 | 286 (57) | 69 | 248 | 51 | 234 / 52 | -723 [-1044 .. -458] | 246 / 2 / 160 |
| 100 | 290 (58) | 69 | 243 | 51 | 238 / 52 | -719 [-1035 .. -460] | 242 / 2 / 165 |
| 250 | 242 (48) | 64 | 229 | 51 | 202 / 40 | -768 [-1093 .. -503] | 226 / 3 / 180 |
| 500 | 104 (21) | 80 | 206 | 49 | 110 / -6 | -905 [-1350 .. -535] | 202 / 4 / 204 |
| 1000 | 76 (15) | 91 | 157 | 48 | 111 / -35 | -933 [-1383 .. -563] | 156 / 2 / 251 |
| 2000 | 96 (19) | 44 | 105 | 52 | 50 / 46 | -913 [-1298 .. -588] | 103 / 2 / 303 |
| 5000 | -29 (-6) | 50 | 24 | 41 | -12 / -18 | -1038 [-1480 .. -650] | 24 / 0 / 382 |

- No hold stands above hold 0, at its drawdown either; every band lies wholly below zero, fine step and every contract. 8 holds = 8 tries, seen days.
- Every contract: 1334 $ at 0; 418, 433, 435, 364, 111, -50, -54, -90 $ for 16 .. 5000 ms.
- Gate of hold 16 beside the stored entry-alone 20 ms (cell 1920), four grids: 3173 orders filled the same; differing: a new extreme inside the hold voids the bounce (1402), the robot learns a rejection 4 ms later in one and 20 in the other (52), the cancel is 16 ms later (2).
- Reader gate: hold 0 walked without `--beyond-after` = 1000 $ fine step (406 lots, dd 52), as in `delay-curve.md`; with it 1009 $.
- Six lots beside the tape (`long-wait/hold-hand.tsv`): no print past the extreme in the hold, the last price at arrival on our side, then a print through the order.

## The two delays side by side (item 9), fine step, $

| d ms (hold / network) | hold | network |
|---|---|---|
| 16 / 20 | 283 | 241 |
| 50 / 60 | 286 | 159 |
| 100 / 100 | 290 | 182 |
| 250 / 200 | 242 | 177 |
| 500 / 500 | 104 | 316 |

## Network delay (amendment 1): row 6

| bf = ml ms | $ fine | long / short $ | dd $ | trades | diff to 40 ms [band] fine | every contract $ | diff to 40 ms [band] | lots after a rejection |
|---|---|---|---|---|---|---|---|---|
| 4 | 1009 | 545 / 464 | 52 | 406 | 774 [479 .. 1138] | 1334 | 1095 [620 .. 1670] | 50 |
| 8 | 575 | 319 / 256 | 50 | 363 | 340 [182 .. 509] | 835 | 596 [225 .. 1104] | 34 |
| 12 | 385 | 172 / 212 | 54 | 341 | 150 [34 .. 277] | 316 | 76 [-286 .. 540] | 26 |
| 20 | 241 | 221 / 20 | 85 | 322 | 6 [-170 .. 189] | 186 | -53 [-298 .. 223] | 29 |
| 40 | 235 | 202 / 33 | 122 | 300 | - | 239 | - | 28 |
| 60 | 159 | 210 / -51 | 118 | 290 | -76 [-221 .. 40] | 294 | 55 [-155 .. 233] | 25 |
| 100 | 182 | 229 / -46 | 113 | 289 | -53 [-180 .. 58] | 335 | 96 [-102 .. 279] | 27 |
| 200 | 177 | 170 / 6 | 123 | 288 | -58 [-180 .. 53] | 338 | 99 [-98 .. 292] | 24 |
| 300 | 358 | 209 / 150 | 87 | 283 | 123 [-72 .. 342] | 607 | 368 [14 .. 747] | 27 |
| 500 | 316 | 180 / 136 | 100 | 264 | 81 [-76 .. 243] | 348 | 109 [-139 .. 357] | 26 |

- One leg late at 100 ms: entry alone 250 $ (diff to live -759 [-1118 .. -451]); exit alone 1010 $ (+1 [-121 .. 125]).
- Over 40 ms, at the drawdown of 4 ms (fine / every contract): 300 ms stands at 216 / 647 $ against 101 / 130 $ of 40 ms. The band of the difference is above zero in every contract (14 .. 747), not in the fine step (-72 .. 342). One cell between lower ones (200: 75 / 195 $; 500: 165 / 237 $).
- 7 more cells, counted as tries.

## Rows 3, 3b, 4 (hold 0; `long-wait/hold-wait.tsv`, `hold-blow.tsv`, `hold-takeback.tsv`)

Signal to fill, fine step: p10 / 25 / 50 / 75 / 90 / 95 / max = 5 / 5 / 14 / 978 / 2487 / 3655 / 13145 ms.

| signal to fill | lots | R | long lots, R | short lots, R |
|---|---|---|---|---|
| <= 20 ms | 208 | 164.6 | 66, 70.9 | 142, 93.7 |
| 21 ms - 1 s | 99.5 | 14.8 | 43.5, 19.1 | 56, -4.4 |
| > 1 s | 98.8 | 22.5 | 44.8, 19.0 | 54, 3.5 |

Blow to order arrival: p50 / 75 / 90 / 95 / max = 8 / 35 / 658 / 1277 / 11106 ms; <= 20 ms 283 lots 169.3 R, 21 ms - 1 s 98 lots 36.8 R, > 1 s 25 lots -4.3 R. These match the coordinator's counts; the R differ by the mended exits.

Order taken back when not hit within N ms of arrival (the lot is dropped, nothing replaces it; after the fact):

| N ms | lots | $ | dd $ | long $ / dd | short $ / dd |
|---|---|---|---|---|---|
| 20 | 210 | 829 | 30 | 355 / 21 | 474 / 43 |
| 50 | 222 | 814 | 33 | 358 / 21 | 456 / 43 |
| 100 | 227 | 788 | 55 | 348 / 21 | 440 / 45 |
| 250 | 248 | 849 | 59 | 379 / 21 | 469 / 45 |
| 1000 | 308 | 899 | 38 | 450 / 18 | 449 / 54 |
| never | 406 | 1009 | 52 | 545 / 34 | 464 / 67 |

The 20 ms border for shorts was seen before the page: no word here.

## The network's delay (amendment 1, `long-wait-amendment-1.md`): where a late picture is not f + o

Owner: «и еще попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться стратегия». Cells: `bf` = `ml` = d (4, 8, 12, 20, 40, 60, 100, 200, 300, 500), one leg alone at 100. Read in `blow.rs`:

- Signal, entry, cancel by the MACD's end, stop and MACD exit: a print seen f late and an order flying o reach the exchange d = f + o after the print. Same.
- MACD bars are by event time; the robot computes the same bars f later. Same.
- News of a fill: the stop is watched from the fill's own print; live the news comes by the private stream, not the late market data, and the stop fires at the later of the two, both within d. Same.
- News of a rejection is NOT the same: the engine tells the robot `bf` = d after the arrival (live: the reply is not late by the market data), and the resend reads every print up to that moment, f ms newer than a late picture shows. Not mended; the lots it touches are counted per cell (`lots_after_reject`).
- Quiet time `bq` counts from blow print to blow print: both late by the same f. Same.
- The prints cap of the second (`fc=100`) is the exchange's side, not the robot's sight. Same.

## Zone pause (amendment 2, `zone-pause-amendment-2.md`): row 7

Owner: «у нас началась зона сигнала. в зоне сигнала эмулируем какую то задержку / и внутри зоны сигнала будет какой то пик. на этот пик и ставим лиситку».

Engine turn: unit `tk1125-zone` (the coordinator's run, binary `f5bb494f`, stored `bd` form), four gates `gate1504 equal`. Walk with `--beyond-after`, then `book hold --cell zone:d:id`. Seen days 1 Oct - 18 Dec 2026, mean of four grids, one 500 $ deposit a grid. All tables: `long-wait/zone-tables.md` (fine step and every contract), `long-wait/zone-*.tsv`.

Fine step:

| d ms | $ (% of 500) | dd $ | trades | won % | long / short $ | in book / refused / filled | peak at send was the last |
|---|---|---|---|---|---|---|---|
| live 1504 (bounce 2 %) | 1009 (202) | 52 | 406 | 57 | 545 / 464 | 880 / 0 / 413 | 0.29 |
| 0 | 528 (106) | 72 | 496 | 47 | 163 / 365 | 684 / 274 / 505 | 0.09 |
| 50 | 44 (9) | 199 | 410 | 44 | 77 / -33 | 946 / 11 / 418 | 0.41 |
| 100 | 71 (14) | 168 | 393 | 45 | 133 / -62 | 947 / 10 / 400 | 0.43 |
| 250 | 68 (14) | 146 | 377 | 45 | 143 / -75 | 953 / 4 / 384 | 0.44 |
| 500 | 223 (45) | 95 | 352 | 48 | 182 / 40 | 954 / 1 / 356 | 0.46 |
| 1000 | 164 (33) | 107 | 308 | 49 | 152 / 12 | 951 / 4 / 309 | 0.49 |
| 2000 | 134 (27) | 76 | 250 | 50 | 150 / -16 | 948 / 3 / 250 | 0.52 |
| 3000 | 15 (3) | 127 | 187 | 48 | 102 / -87 | 936 / 0 / 187 | 0.55 |
| 5000 | -8 (-2) | 46 | 106 | 48 | 58 / -66 | 774 / 1 / 106 | 0.57 |
| 10000 | 23 (5) | 26 | 47 | 51 | -2 / 25 | 136 / 3 / 47 | 0.39 |
| 1000, life 30 s | 75 (15) | 176 | 441 | 47 | 33 / 43 | 952 / 4 / 443 | 0.49 |
| 3000, life 30 s | -134 (-27) | 233 | 378 | 44 | -23 / -112 | 953 / 0 / 378 | 0.55 |
| 10000, life 30 s | -235 (-47) | 304 | 292 | 42 | -151 / -84 | 949 / 3 / 292 | 0.65 |

- Paired difference against live: every zone row's band lies wholly below zero, fine step and every contract. The nearest is d = 0: -481 $ (-921 .. -77) fine, -1223 $ (-2060 .. -472) every contract.
- At the drawdown of the live rule no zone row stands above 387 $ (d = 0); live 1009 $.
- 13 zone cells = 13 tries, seen days.
- Engine's form: one try; an order whose price is already passed at arrival is refused (post-only), `rejected_sends` of the live rule are its own resends.

## Next

1. Rows 8 and 9 (amendment 3): engine turn `tk1125-zone2` (the coordinator's), then walk, `book hold`, charts.
2. Row 5 (market entry after the signal): no key of the engine gives it on our side of the blow (`bs=f` is the other side, at the blow or its break); the row is dropped.

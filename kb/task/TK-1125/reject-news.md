# TK-1125 / H-536 (PS-1546): the news of a refusal, one clock for both replies

**By one clock: from 954 to 1 132 $** a grid on the fine step (every contract: from 1 262 to 1 487 $). The stored cell is 1 009 $ (1 334 $). The lowest is under it, so by PS-1546's rule **954 $ is the headline**: the live rule itself, with the stop not sent before the news of the fill (4 / 4). Most of the -55 $ is the price of the exit, not the 4 ms: the books of these exits are about 15 ms old. The same lots at the book before the exit give -33 $, at the first book after it -2 (live 1 000, 4 / 4 998), at the tape's own-side print +13 [-45 .. 72]. On the fine step 4 / 4 stays under live at every book price (verifier). The rule does not change. No row is called better. Seen days, 1 October - 18 December 2026, four tries beside the gate, LYNUSDT out, mended exits.

Owner: «2 раза не попали в сделку, на третий идеально попали» · «и 4мс даже длинная задержка для колокации».

**What the sample can and cannot see.** Between books with other lots a difference smaller than 160 $ is not seen; 0 / 0, 1 / 1 and 2 / 2 are all smaller. 4 / 4 has live's own lots, its band is its own (-55 [-103 .. -19]) and holds the days, not the price of the exit. The network at 8 ms against live is larger (-415 $). r and f on Binance's line are not measured: only live orders show them (Test 0, which writes down for every order: sent, reply, own fill's message, and the same print in the trade stream).

## Gate and checks

- Engine turn, four grids: cell 1504 = `thin-window/run-db` and cell 1808 = `delay/run`, both equal on every grid. Binary md5 `2f06fdbd`.
- `book stop-news`: the engine's own stop fill is re-found on every stopped lot (0 not stored). At 4 ms 625 of 2 724 stop lots trigger before the news of the fill, the same count as the verifier's (delay curve, section 5); 520 of them leave at another moment. At 1 ms 380 / 268, at 2 ms 533 / 405.
- Five orders against the tape: each fill is the first print through the price after the arrival, none crossed at its arrival (below).
- Walk: 959 coin-hours, none without a file; no-book exits about 1 % in every cell.

## Blind counts (lots a grid, fine step, against live 1504: 406)

| cell (refusal / fill) | lots | stay | move | gone | new | new on coins / days |
|---|---|---|---|---|---|---|
| 0 / 0 | 421 | 377 | 27 | 2 | 17 | 10 / 13 |
| 1 / 1 | 419 | 377 | 27 | 2 | 15 | 9 / 11 |
| 2 / 2 | 411 | 380 | 23 | 3 | 8 | 5 / 6 |
| 4 / 4 | 406 | 406 | 0 | 0 | 0 | - |
| 8 ms 0 / 0 against 8 ms 8 / 0 (363) | 373 | 351 | 11 | 1 | 11 | 7 / 9 |

Orders refused twice and more (all four grids together): live 96 (60 filled, 18 coins, 20 days, at most 3 refusals), 0 / 0 132 (88 filled, 19 coins, 24 days), 2 / 2 116 (68 filled). Lots that come after a refusal, a grid: live 50, 0 / 0 65, 2 / 2 55.

## The owner's set, $ a grid on one 500 $ deposit

Fine step:

| | live, stored | 0 / 0 | 1 / 1 | 2 / 2 | **4 / 4** | 8 ms 8 / 0 | 8 ms 0 / 0 |
|---|---|---|---|---|---|---|---|
| $ | 1 009 | 1 132 | 1 100 | 1 046 | **954** | 575 | 594 |
| % of 500 $ | 202 | 226 | 220 | 209 | **191** | 115 | 119 |
| band, $ (3-day blocks) | 621 .. 1 456 | 669 .. 1 676 | 655 .. 1 614 | 632 .. 1 531 | **580 .. 1 383** | 259 .. 929 | 286 .. 956 |
| drawdown, $ | 52 | 52 | 52 | 52 | **52** | 50 | 50 |
| $ at live's drawdown | 1 009 | 1 132 | 1 100 | 1 046 | **954** | 604 | 624 |
| Sharpe (year) | 10.4 | 10.4 | 10.3 | 10.1 | **9.9** | 6.7 | 6.9 |
| trades | 406 | 421 | 419 | 411 | **406** | 363 | 373 |
| won, % | 57.1 | 57.0 | 56.6 | 56.5 | **56.1** | 52.0 | 52.7 |
| plus / minus | 1.54 | 1.61 | 1.62 | 1.58 | **1.53** | 1.48 | 1.44 |
| worst lot, $ | -17.4 | -17.4 | -17.4 | -17.4 | **-17.4** | -16.6 | -16.6 |
| МПП / МПУ, R | 2.09 / -0.87 | 2.13 / -0.86 | 2.13 / -0.87 | 2.12 / -0.88 | **2.09 / -0.87** | 1.81 / -1.00 | 1.82 / -0.99 |
| Oct / Nov / Dec | 615 / 277 / 117 | 723 / 273 / 136 | 683 / 278 / 139 | 633 / 255 / 158 | **569 / 271 / 114** | 360 / 127 / 88 | 381 / 138 / 75 |
| long / short | 545 / 464 | 599 / 533 | 572 / 528 | 538 / 509 | **525 / 429** | 319 / 256 | 321 / 273 |

МПП / МПУ of 1 / 1, 2 / 2 and 4 / 4 are read with the stop's old exit; with the later one 4 / 4 has МПУ -0.89 (every contract -0.94) (verifier).

Every contract:

| | live, stored | 0 / 0 | 1 / 1 | 2 / 2 | **4 / 4** | 8 ms 8 / 0 | 8 ms 0 / 0 |
|---|---|---|---|---|---|---|---|
| $ (% of 500 $) | 1 334 (267) | 1 487 (297) | 1 447 (289) | 1 390 (278) | **1 262 (252)** | 835 (167) | 854 (171) |
| drawdown, $ | 151 | 151 | 144 | 138 | **143** | 154 | 157 |
| $ at live's drawdown | 1 334 | 1 483 | 1 518 | 1 514 | **1 330** | 818 | 818 |
| Sharpe | 8.8 | 8.9 | 8.9 | 9.0 | **8.4** | 6.1 | 6.3 |
| trades / won, % | 1 142 / 49.0 | 1 173 / 49.3 | 1 170 / 49.0 | 1 155 / 48.8 | **1 142 / 48.8** | 1 072 / 47.2 | 1 084 / 47.5 |
| plus / minus / worst, $ | 1.50 / -31.5 | 1.52 / -31.5 | 1.53 / -26.2 | 1.52 / -26.2 | **1.48 / -26.2** | 1.42 / -61.0 | 1.41 / -61.0 |
| МПП / МПУ, R | 1.93 / -0.93 | 1.94 / -0.93 | 1.94 / -0.94 | 1.93 / -0.93 | **1.93 / -0.93** | 1.76 / -0.98 | 1.76 / -0.97 |
| long / short | 869 / 465 | 952 / 535 | 914 / 533 | 869 / 521 | **849 / 413** | 599 / 236 | 600 / 254 |

## Paired differences, $ a grid (R), the wider of the two bands (fine step)

| difference | all | without the largest coin | without the largest day |
|---|---|---|---|
| 0 / 0 − live | +123 (+24.6 R) [-6 .. 306] | +53 [-19 .. 128] (AINUSDT) | +53 [-23 .. 129] (27 Oct) |
| 1 / 1 − live | +91 (+18.2 R) [-36 .. 274] | +21 [-51 .. 94] | +21 [-52 .. 93] |
| 2 / 2 − live | +37 (+7.4 R) [-80 .. 184] | -10 [-94 .. 75] | -12 [-98 .. 77] |
| 4 / 4 − live | -55 (-11.0 R) [-103 .. -19] | -43 [-75 .. -13] (IDOLUSDT) | -42 [-74 .. -14] |
| 8 ms: 0 / 0 − 8 / 0 | +19 (+3.8 R) [-67 .. 116] | -17 [-89 .. 55] | +39 [-35 .. 127] |
| 8 ms 0 / 0 − live | -415 (-83 R) [-731 .. -129] | -293 [-550 .. -42] | -354 [-627 .. -95] |

Every contract: 0 / 0 − live +152 [-25 .. 364], 4 / 4 − live -72 [-170 .. 19].

The 4 / 4 difference is the later stop alone (the same lots as live). The verifier counted 48 - 59 $ for it on the delay curve's cell.

## New and lost lots (fine step, a grid)

| cell | new: lots, R, won, stopped ≤ 1 s | lost: lots, R | kept: R now / R in live |
|---|---|---|---|
| 0 / 0 | 17, +33.9, 88 %, 1 | 2, +1.9 | 192.5 / 199.9 (404 lots) |
| 1 / 1 | 15, +28.3, 87 %, 1 | 2, +1.9 | 191.7 / 199.9 |
| 2 / 2 | 8, +17.1, 88 %, 1 | 3, +3.9 | 192.1 / 197.9 |

The new lots earn more than the whole difference; the kept lots give back 6 - 8 R (other fills of the moved ones, and at 1 and 2 ms the later stop). Every contract: new 33 lots, +36.0 R, 73 % won, 8 stopped within 1 s (0 / 0). One of the 17 (QUSDT short, 13 October, +13.8 $) was never refused: in live the deposit is held by another coin's lot. 13 of the 17 fill within 2 ms of the arrival.

All lots stopped within 1 s, a grid: live 110 (-91 R), 0 / 0 112 (-93 R), 4 / 4 110 (-102 R).

## Five orders beside the tape (grid 0, times from the blow's first print, ms)

| order | 0 / 0 | live |
|---|---|---|
| FIGHTUSDT short, 14 Dec 18:32:06 GMT+4, refused twice | arrives +24 at 0.0442, last print 0.0421; filled +25 (print 0.044334) | arrives +28 at 0.044339, last 0.041945; filled +34 (0.04434) |
| AGTUSDT short, 1 Oct | arrives +9 at 0.026913; filled +11 (0.026961) | arrives +13 at 0.027; no print through, gone by the wave +7 465 |
| QUSDT short, 17 Oct | arrives +12 at 0.135; filled +13 (0.135022) | arrives +14 at 0.135; gone by the wave +5 111 |
| ESPORTSUSDT short, 2 Nov | arrives +11 at 0.015962; filled +2 985 | arrives +13, the same price; filled +2 985 |
| RIVERUSDT long, 1 Dec | arrives +15 at 1.1242; filled +16 (1.1235) | refused twice, arrives +1 282 at 1.1125; gone by the wave +5 200 |

The FIGHTUSDT refusals: sent at the blow's first print, arrived +4 at 0.041562; sent +15, arrived +19 at 0.043257 (the same in both cells).

## Tests

GitHub was red on 9ec4e8519: the two `nr` tests were wrong, the code was not. Their tape put a print back above the order (94.1 over 94.0) as the last one before the arrival, so nothing was refused. `blow.rs` was not changed by `stop-news` or by the master merge. The tape now has 93.95; GC and Quality are green on 83874feec.

## Not looked at

- The news of a taking back, and of the exit, keep `bf` = 4 ms (`blow.rs`: `let at = gone.saturating_add(cfg.flight_ms)`; a lot's side is free at its exit + `bf`).
- No MACD signal stands between the old and the new stop (the earliest is 2.6 s after the fill), and no order leaves within 1 s of the end of the one before, so `bf` after an exit or a taking back is worth 0 $ (verifier); a moved stop also does not move the moment the side is free.
- 4 / 4 looks back: at the news it leaves if any print since the fill stood beyond the stop, though in 24 of the 42 early lots a grid the price is back inside. A robot that looks at the present price only: -40 .. -46 $ more [-106 .. 13] (verifier, tape prices). The look back belongs into the spec.
- Five orders of one grid are a check of the mechanism, not of the money.

Tables: `reject-news/`. Code: key `nr` (`blow.rs`), `book stop-news`, `book hold --pair`; scripts `tools/p42/tk1125/reject/{run,read}.sh`. In the run `rr-lots.tsv` beside the moved exits was copied by hand (rows of 1504 repeated as 3404); `stop-news` now writes it itself (f1bc468c7).

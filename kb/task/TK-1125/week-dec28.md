# TK-1125: 26 - 28 December 2026 (card В-399)

Owner words (29.12.2026): «19-28 декабря давай» · «выясняй почему так. чего не хватало монетам…» · «меня интересует всегда просадка и риск ревард».

Thesis: version 4 pays because it sells into the end of a 5 % stick on a fine-step coin. Nothing is chosen on 26 - 28: no key, threshold, coin or size.

## Answer

- **19 - 28 December, version 4 a third, 500 $ fixed, four grids / 4:** fall **29.2 $ (5.8 %)** / risk-reward **1.74** / **+65.3 $** / 30 trades, won 55.0 %. With the launch brake: **13.8 $ (2.8 %)** / 2.01 / +57.1 $ / 31, won 56.5 %.
- **26 - 28 December alone:** fall 9.9 $ (2.0 %) / 2.01 / **+79.7 $** / 19 trades, won 71.1 %. Brake: 9.9 $ / 1.87 / +62.7 $.
- **It is one coin.** MAGMAUSDT: 34 of the 41 orders and all 18 fills of the sticks of 26 - 28; 14 of the 19 trades of grid 0 and 61.4 of its 81.6 $ (the other five trades +20.2 $). The sticks did not come back broadly.
- **The 28th is without its last half hour:** the engine drops a window that ends less than 1 860 s before the end of the last readable day (`src/wickentry/retune/driver.rs:1507`); 5 windows dropped, one MAGMA stick among them (long, blow 1798500235659, 28.12 23:23:55.659 UTC; the coordinator's check). No $ for it.

## 3. Version 4, periods (500 $ fixed, 1x, engine's fill cap alone, take a third at +2.5 %, road 4 ms; days GMT+4 by entry, orders from 1.10 dealt on one deposit)

Fall $ (% of 500) / risk-reward (mean win / mean loss) / $ / trades / won % / worst $. «4g» = mean of four starts of the bar grid, «g0» = grid 0 as on the site.

| period | brake | side | 4g | g0 |
|---|---|---|---|---|
| 26-28.12 | no | all | 9.9 (2.0 %) / 2.01 / +79.7 / 19 / 71.1 / -4.95 | 9.9 (2.0 %) / 1.80 / +81.6 / 19 / 73.7 / -4.95 |
| 26-28.12 | no | long | 5.0 (1.0 %) / 1.37 / +19.4 / 8 / 68.8 / -4.93 | 4.9 (1.0 %) / 0.98 / +19.2 / 8 / 75.0 / -4.93 |
| 26-28.12 | no | short | 4.9 (1.0 %) / 2.56 / +60.3 / 11 / 72.7 / -4.95 | 4.9 (1.0 %) / 2.63 / +62.4 / 11 / 72.7 / -4.95 |
| 26-28.12 | yes | all | 9.9 (2.0 %) / 1.87 / +62.7 / 19 / 71.1 / -4.95 | 9.9 (2.0 %) / 1.63 / +62.2 / 19 / 73.7 / -4.95 |
| 26-28.12 | yes | long | 4.9 (1.0 %) / 1.81 / +21.5 / 8 / 68.8 / -4.93 | 4.9 (1.0 %) / 1.26 / +20.4 / 8 / 75.0 / -4.93 |
| 26-28.12 | yes | short | 4.9 (1.0 %) / 1.90 / +41.2 / 11 / 72.7 / -4.95 | 4.9 (1.0 %) / 1.92 / +41.7 / 11 / 72.7 / -4.95 |
| 19-28.12 | no | all | 29.2 (5.8 %) / 1.74 / +65.3 / 30 / 55.0 / -14.72 | 29.1 (5.8 %) / 1.65 / +67.3 / 30 / 56.7 / -14.72 |
| 19-28.12 | no | long | 33.3 (6.7 %) / 1.38 / +3.3 / 17 / 44.1 / -14.72 | 31.6 (6.3 %) / 1.21 / +3.1 / 17 / 47.1 / -14.72 |
| 19-28.12 | no | short | 5.9 (1.2 %) / 2.14 / +62.0 / 13 / 69.2 / -5.87 | 5.9 (1.2 %) / 2.20 / +64.2 / 13 / 69.2 / -5.87 |
| 19-28.12 | yes | all | 13.8 (2.8 %) / 2.01 / +57.1 / 31 / 56.5 / -6.57 | 13.8 (2.8 %) / 1.87 / +56.7 / 31 / 58.1 / -6.57 |
| 19-28.12 | yes | long | 15.0 (3.0 %) / 1.87 / +15.1 / 18 / 47.2 / -6.57 | 14.2 (2.8 %) / 1.62 / +14.0 / 18 / 50.0 / -6.57 |
| 19-28.12 | yes | short | 4.9 (1.0 %) / 1.88 / +42.0 / 13 / 69.2 / -4.95 | 4.9 (1.0 %) / 1.90 / +42.6 / 13 / 69.2 / -4.95 |
| 1-28.12 | no | all | 50.8 (10.2 %) / 1.55 / +287.9 / 160 / 55.1 / -19.98 | 49.9 (10.0 %) / 1.52 / +283.8 / 161 / 55.3 / -19.98 |
| 1-28.12 | no | long | 40.1 (8.0 %) / 1.55 / +134.2 / 74 / 53.0 / -19.98 | 39.3 (7.9 %) / 1.49 / +126.6 / 75 / 53.3 / -19.98 |
| 1-28.12 | no | short | 17.5 (3.5 %) / 1.59 / +153.8 / 86 / 57.0 / -6.34 | 18.1 (3.6 %) / 1.61 / +157.2 / 86 / 57.0 / -6.34 |
| 1-28.12 | yes | all | 37.5 (7.5 %) / 1.52 / +217.3 / 162 / 55.5 / -14.42 | 37.4 (7.5 %) / 1.49 / +212.6 / 162 / 55.6 / -15.90 |
| 1-28.12 | yes | long | 29.3 (5.9 %) / 1.51 / +108.6 / 76 / 53.8 / -14.42 | 29.3 (5.9 %) / 1.42 / +97.1 / 76 / 53.9 / -15.90 |
| 1-28.12 | yes | short | 16.4 (3.3 %) / 1.58 / +108.7 / 86 / 57.0 / -6.34 | 16.4 (3.3 %) / 1.64 / +115.5 / 86 / 57.0 / -6.34 |
| 1.10-28.12 | no | all | 50.8 (10.2 %) / 2.03 / +1528.1 / 502 / 58.1 / -19.98 | 49.9 (10.0 %) / 2.04 / +1533.8 / 502 / 58.0 / -19.98 |
| 1.10-28.12 | no | long | 40.1 (8.0 %) / 2.07 / +865.9 / 247 / 59.8 / -19.98 | 39.3 (7.9 %) / 2.07 / +857.8 / 247 / 59.5 / -19.98 |
| 1.10-28.12 | no | short | 41.7 (8.3 %) / 1.96 / +662.1 / 255 / 56.5 / -10.31 | 41.9 (8.4 %) / 1.99 / +676.0 / 255 / 56.5 / -10.31 |
| 1.10-28.12 | yes | all | 37.5 (7.5 %) / 2.10 / +1414.8 / 506 / 58.0 / -14.50 | 37.4 (7.5 %) / 2.11 / +1424.6 / 506 / 57.9 / -15.90 |
| 1.10-28.12 | yes | long | 30.0 (6.0 %) / 2.21 / +826.0 / 251 / 59.6 / -14.42 | 30.0 (6.0 %) / 2.19 / +816.7 / 251 / 59.4 / -15.90 |
| 1.10-28.12 | yes | short | 33.6 (6.7 %) / 1.97 / +588.8 / 255 / 56.5 / -10.31 | 33.8 (6.8 %) / 2.02 / +607.9 / 255 / 56.5 / -10.31 |

- **Brake:** dealt from 1.10; it stood at half from 19.12 to 27.12 (column «brake» of the trades below), so most of its smaller fall on 19 - 28 is half size.
- 19 - 25 and 1 - 25 December are in `week-dec28/v4-periods.tsv` too.

### Versions 1 - 3, 19 - 28 December (half taken, as the page opens them; four grids / 4)

| version | brake | fall $ (%) | risk-reward | $ | trades | won % | worst $ |
|---|---|---|---|---|---|---|---|
| 1 | no | 19.5 (3.9) | 1.64 | +47.2 | 19 | 55.4 | -8.42 |
| 1 | yes | 19.5 (3.9) | 1.41 | +28.6 | 19 | 55.4 | -7.31 |
| 2 | no | 21.0 (4.2) | 1.62 | +44.7 | 19 | 54.5 | -8.59 |
| 2 | yes | 21.0 (4.2) | 1.35 | +24.4 | 19 | 54.5 | -7.49 |
| 3 | no | 25.1 (5.0) | 1.75 | +50.8 | 33 | 48.2 | -9.39 |
| 3 | yes | 16.3 (3.2) | 1.46 | +21.0 | 34 | 50.0 | -5.59 |

### Every trade of version 4, 19 - 28 December (grid 0; time of entry GMT+4; $ without the brake | with it)

| time | coin | side | size $ | $ | brake share | $ braked | third taken | exit |
|---|---|---|---|---|---|---|---|---|
| 19.12 19:05:25 | POWERUSDT | short | 376 | -5.87 | 0.5 | -2.93 | no | stop, limit not filled, market |
| 19.12 19:07:36 | POWERUSDT | short | 301 | +7.68 | 0.5 | +3.84 | yes | engine exit |
| 20.12 07:03:55 | SIRENUSDT | long | 350 | +13.04 | 0.5 | +6.52 | no | engine exit |
| 20.12 14:08:23 | OUSDT | long | 221 | -0.81 | 0.5 | -0.41 | no | stop at market |
| 20.12 18:00:37 | SHELLUSDT | long | 364 | -1.32 | 0.5 | -0.66 | no | stop at market |
| 20.12 19:58:34 | TAKEUSDT | long | 262 | -3.07 | 0.5 | -1.53 | no | engine exit |
| 23.12 10:50:36 | DIAUSDT | long | 282 | -4.94 | 0.5 | -2.47 | no | stop, limit in part, rest at market |
| 23.12 11:57:55 | PARTIUSDT | long | 238 | -0.94 | 0.5 | -0.47 | no | engine exit |
| 24.12 01:54:26 | PORTALUSDT | long | 375 | -14.72 | 0.5 | -6.57 | no | stop, limit in part, rest at market |
| 24.12 08:00:10 | MANTRAUSDT | long | 249 | +2.95 | 0.5 | +1.48 | no | stop at market |
| 24.12 08:00:10 | RVNUSDT | long | 331 | -6.31 | 0.5 | -3.15 | no | stop, limit not filled, market |
| 26.12 05:40:49 | RONINUSDT | long | 330 | +2.44 | 0.5 | +1.22 | no | engine exit |
| 27.12 09:01:13 | MAGMAUSDT | short | 287 | +7.97 | 0.5 | +3.99 | yes | engine exit |
| 27.12 10:48:43 | MAGMAUSDT | short | 330 | +7.09 | 0.5 | +3.55 | yes | engine exit |
| 27.12 13:39:07 | MAGMAUSDT | short | 339 | -0.49 | 0.5 | -0.25 | yes | stop, limit filled |
| 27.12 13:55:20 | MAGMAUSDT | short | 377 | +9.44 | 0.5 | +4.72 | yes | engine exit |
| 27.12 15:12:07 | MAVIAUSDT | long | 384 | -4.92 | 0.5 | -2.46 | no | stop, limit filled |
| 27.12 17:16:03 | MAGMAUSDT | short | 383 | +8.63 | 0.5 | +4.31 | yes | engine exit |
| 27.12 18:28:08 | MAGMAUSDT | short | 322 | +8.58 | 0.5 | +4.29 | yes | engine exit |
| 28.12 07:17:05 | BTWUSDT | long | 376 | +14.63 | 1 | +14.63 | no | engine exit |
| 28.12 07:32:58 | TAKEUSDT | long | 232 | +0.70 | 1 | +0.70 | no | stop at market |
| 28.12 10:59:45 | MAGMAUSDT | short | 348 | +2.64 | 1 | +2.64 | yes | stop at market |
| 28.12 11:10:11 | SIRENUSDT | long | 216 | +7.35 | 1 | +7.35 | no | engine exit |
| 28.12 12:26:26 | MAGMAUSDT | short | 348 | +9.26 | 1 | +9.26 | yes | engine exit |
| 28.12 19:24:09 | MAGMAUSDT | short | 366 | -4.92 | 1 | -4.92 | no | stop, limit filled |
| 28.12 21:42:53 | MAGMAUSDT | short | 377 | +19.11 | 1 | +19.11 | yes | engine exit |
| 28.12 21:44:53 | MAGMAUSDT | long | 327 | -4.93 | 1 | -4.93 | no | stop, limit filled |
| 28.12 21:48:03 | MAGMAUSDT | short | 258 | -4.95 | 1 | -4.95 | no | stop, limit filled |
| 28.12 21:55:05 | MAGMAUSDT | long | 289 | +0.40 | 1 | +0.40 | no | stop at market |
| 29.12 00:22:54 | MAGMAUSDT | long | 323 | +3.53 | 1 | +3.53 | yes | engine exit |

## 4. Sticks (UTC days; blows of 5 % and more; listed coin-day: the day's price step over the day's open under 0.01 %, LYNUSDT out)

An order = a row of version 4's `blow-orders.tsv`, grid 0. «Taken away» = cancelled at the end of the wave.

| period | listed coins a day | blows | blows a listed coin a week | sent | filled | taken away | not sent | coins | top coin (orders, fills) |
|---|---|---|---|---|---|---|---|---|---|
| October | 98.5 | 481 | 1.102 | 432 | 216 | 216 | 49 | 43 | AGTUSDT (93, 56) |
| November | 65.4 | 200 | 0.714 | 179 | 78 | 101 | 21 | 27 | EVAAUSDT (35, 19) |
| 1-18.12 | 49.3 | 217 | 1.713 | 205 | 118 | 87 | 12 | 31 | POWERUSDT (93, 54) |
| 19-25.12 | 47.7 | 21 | 0.440 | 16 | 3 | 13 | 5 | 9 | POWERUSDT (5, 2) |
| 26-28.12 | 51.3 | 41 | 1.864 | 36 | 18 | 18 | 5 | 7 | MAGMAUSDT (34, 18) |

Coin-days with a day range (high / low - 1) of 50 % and more, and on how many of them at least one 5 % stick came:

| period | every coin: days / with a stick | listed: days / with a stick |
|---|---|---|
| October | 189 / 131 | 76 / 54 |
| November | 160 / 108 | 56 / 32 |
| 1-18.12 | 204 / 158 | 37 / 29 |
| 19-25.12 | 29 / 14 | 10 / 4 |
| 26-28.12 | 9 / 5 | 2 / 2 |

- Against 19 - 25 (0.44 blows a listed coin a week) 26 - 28 reads 1.86, but without MAGMA it is 7 orders on 6 coins, none filled, about 0.32.
- Big days came seldom on 26 - 28: 9 coin-days of 50 % in three days (29 on 19 - 25 in seven), 5 of them with a stick, 2 of 2 listed.
- **Plain inputs** (srv, RAM disk): `/dev/shm/tk1125-dec28/plain/` - `ticks-2026-12.tsv` (`ctx-db/2026-12/ticks.tsv`), `days.tsv` (`list/days.tsv` to 28.12), `blow-orders-p0.tsv`, `daily.tsv` (day open / high / low / close per coin, 1.10 - 28.12, fapi 1d klines).

## 1 - 2. Data, engine, gate

- **Data:** 515 contracts x 26, 27, 28.12, 1 545 of 1 545 aggTrades files of the archive, checksummed, packed into a link store beside the tick store (`/dev/shm/tk1125-dec28/store`; the real store not written). No contract listed or gone since 25.12. Minute bars are not read by versions 1 - 4 (the engine takes ticks and the contexts made from them), so none were built.
- **Engine:** December as one block 1 - 28, four grids, 4 ms, `bx=4` with the crossed list (12 sends; the second pass adds none), stop news, the walk of exits. October - November = the stored lots of the live site.
- **Gate (before the new days were read):** every lot of 1 - 25.12 equals the stored one on four grids (fills 1 753 / 1 735 / 1 744 / 1 733 on grids 0 / 500 / 250 / 750; `rr-lots` too): 0 gone, 0 extra. The only extra rows are one unfilled order a grid and cell, RONINUSDT 25.12 23:54:48 UTC, which the 19 - 25 page said could not be read without 26.12. Walked exits: 11 892 stored rows, 0 gone, 0 extra.
- **7 ms, the hard side: not run.** No stored 7 ms lots of October - November and the reader has no 7 ms cells; over 15 minutes.
- **Code:** `alpha-look` day lists and `book walk`'s last tape day to 28.12 (В-399); the period and stick reader `looks/sitecount/src/bin/dec28/`; glue `tools/p42/tk1125/week-dec28/`. Full tables: `week-dec28/`.

## 5. The site: the 4 ms road, months to 28 December (live)

- **Live page** `http://5.231.25.224:8090/index.html`: versions 1 - 4 on the 4 ms road, December = the block 1 - 28, February - November = the stored 4 ms lots. The hint names the road (exchange's update 1.6 + order 0.6 at the middle, measured beside the exchange, the rest is reserve). The look is unchanged.
- **Before the publish:** the 6 ms set went to the box, `box:offload-srv-2026-12-28/tk1125-site-6ms.tar` (458 373 120 bytes, 10 500 entries, md5 `5ff9d3194dd2b70d37f98a555fd8172b`, read back).
- **Gates:** the four live feeds equal the built ones; on the months to 25.12 they are byte-equal to the stored 4 ms set, and version 4 a third there reads 7 574 $ / 49 $ / 1.99 (fixed 500 $, share 100 %); page counter = `alpha-look assembly --site` on 7 128 rows, 0 different. Click test from Sofia on the staged page: months 132 compared, 0 different; clicks 27, 0 wrong; mix 80, 0 different. The same on the live page after the publish, no console errors.
- **A page fault found by the click test and repaired:** the table ended its period at midnight GMT+4 after the last day, so a lot entered later that night (MAGMAUSDT, 28.12 20:22:54 UTC = 29.12 00:22 GMT+4) was counted by the counter and the side panel and missed by the table. The period now ends with the last UTC day (`macd_site/index.html`, two lines).
- **Way back:** `tar -xf /box/offload-srv-2026-12-28/tk1125-site-6ms.tar -C /data/pages/ml`.

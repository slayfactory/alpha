# TK-1125: site :8090 on one clock for both replies (cell 3404, H-536 = PS-1546)

**The page is on the new books (24.12.2026), on its own reader's numbers: fixed 1x 949 $ a grid over the four grids, 942 $ on screen (grid 0).** The 5 $ against `book hold`'s 954 is the charge of the 4.5 lots a grid without a book. Coordinator's choice after the stop at the reading gate; no code of the reader changed.

## On screen (grid 0)

| switches | $ | trades / won | drawdown, $ | before, $ |
|---|---|---|---|---|
| fixed, 1x | 942 | 409 / 230 | 52 | 996 |
| fixed, 2x | 1 774 | 409 / 230 | 100 | 1 882 |
| reinvested, 1x (the page's default) | 2 200 | 410 / 231 | 201 | 2 464 |
| reinvested, 2x | 5 736 | 412 / 228 | 1 728 | 6 319 |

`check step`: all / long / short of each of the four equal the reader's grid-0 row, on the staging copy and on the live page. 41 of the 409 lots of the fixed 1x book have another $ (-54.03 $ together).

## Where it parts

- 954 $ is `book hold`'s reading; the page is read by `book flight --lots`. The two walks of cell 3404 are equal row for row (5 283 rows, every column).
- They differ only in the price of a lot with **no known book** (4.5 lots a grid, all of the difference in October). `book hold`: the worst quarter of model − walk by volume band of the live cell 1504. `book flight --lots` (`site.sh`): the same rule over the run's cell pooled with cell 504, a band under 30 walked lots takes all lots' charge.
- The page reader's lots re-charged the `book hold` way give 954.1979 $ = `book hold`'s 954.1979.
- The old page had the same gap on live: its reader 1003 $, `book hold` 1009 $; on screen (grid 0) it showed 996 $.

## Gates passed

- Engine, leverage 1, grid 0 re-run = `thin-window/run-db` `fills.tsv` byte for byte; `book stop-news` over it = the stored 3404 rows byte for byte.
- `stop-news` at leverage 2: 2 724 stop lots, 625 sent later, 520 exits moved, the same counts as leverage 1.
- Reader: frozen reinvestment at leverage 1 returns the engine's sizes within 0.0144 $.
- Binary `alpha-wickentry-nr` (md5 `2f06fdbd…`) writes no `rr-lots.tsv`: the 1504 rows renamed to 3404, equal to the stored hand copy at 1x on four grids. The reader names cells by `names.tsv`: 3404 added as a copy of 1504's row.

## Old and new, mean of the four grids, the page's reader

Old = `lev2/out-site` (cell 1504, the news of a fill at once). New = `one-clock/out` (cell 3404).

| | 1x fixed old | 1x fixed new | 2x fixed old | 2x fixed new | 1x reinvested old | 1x reinvested new | 2x reinvested old | 2x reinvested new |
|---|---|---|---|---|---|---|---|---|
| $ | 1003 | 949 | 1895 | 1787 | 2507 | 2239 | 6595 | 5992 |
| % of 500 $ | 201 | 190 | 379 | 357 | 501 | 448 | 1319 | 1198 |
| drawdown, $ / % | 52 / 10.5 | 52 / 10.5 | 100 / 20.0 | 100 / 20.0 | 214 / 9.6 | 203 / 9.6 | 2041 / 24.1 | 1546 / 22.9 |
| Sharpe | 10.59 | 10.07 | 10.24 | 9.71 | 9.98 | 9.54 | 8.05 | 7.88 |
| trades / won | 406.25 / 231.50 | 406.25 / 227.50 | 406.25 / 231.00 | 406.25 / 227.00 | 407.25 / 232.00 | 407.25 / 228.00 | 409.00 / 229.00 | 409.00 / 226.25 |
| plus over minus | 1.54 | 1.53 | 1.50 | 1.49 | 1.35 | 1.37 | 1.10 | 1.14 |
| worst lot, $ | -17.4 | -17.4 | -34.7 | -34.7 | -91.1 | -72.5 | -610.4 | -394.2 |
| Oct / Nov / Dec, $ | 609 / 277 / 117 | 564 / 271 / 114 | 1157 / 535 / 204 | 1067 / 522 / 199 | 1057 / 1005 / 445 | 925 / 897 / 416 | 3225 / 4506 / -1136 | 2670 / 3825 / -503 |
| long / short, $ | 541 / 462 | 522 / 427 | 1019 / 877 | 980 / 808 | 1251 / 1256 | 1119 / 1120 | 3085 / 3510 | 2812 / 3180 |

## Five trades beside the raw tick store (grid 0, fixed 1x; `one-clock/hand.py`, srv `hand.txt`)

GMT+4; the order reaches the exchange 4 ms after the send; "after the fill" in ms. Each fill is the first print through the limit after the arrival's ms; each stop's new order takes the first print of our side from the send + 4 ms.

| trade | open (limit) | fill | exit | price: page (book) / engine | $ | old book |
|---|---|---|---|---|---|---|
| QUSDT short, the largest change | 17.10 20:03:01.922 (0.121007) | +1 ms after the arrival, print 0.122222 | stop 0.122611: beyond it at +0, sent +4 (was +0), exit +8 | 0.123331 / 0.118403 | -7.16 | +4 ms at 0.118853, +6.30 |
| AKEUSDT short | 14.11 05:42:46.934 (0.0133) | +1 ms, 0.013301 | stop 0.013479: beyond and sent +3 082, exit +3 088 | 0.013483 / 0.013482 | -5.12 | the same |
| QUSDT long | 27.10 10:32:42.198 (0.152) | +236 ms, 0.151985 | colour (MACD), +7.942 s; print 0.15534 | 0.155234 / 0.155338 | +7.05 | the same |
| EVAAUSDT short | 29.11 19:01:58.254 (4.4574) | +3 ms, 4.4599 | stop 4.580928: beyond and sent +4 948, exit +4 952 | 4.581327 / 4.5794 | -5.02 | the same |
| IRYSUSDT short | 23.10 23:17:09.852 (0.24993) | +46 ms, 0.24996 | stop 0.254393: beyond and sent +1 014, exit +1 020 | 0.254299 / 0.25418 | -4.90 | the same |

Fees of each: 4.90 bps. In the first trade the exit's ms holds 46 prints 0.117728 .. 0.123767; the page's book price is the last own-side print of that ms (0.12333), the engine's the first from the order's arrival.

## The live page and the way back

- `index.html` is unchanged (its copy `index.html.pre-one-clock`); the data dir before this is `data/runs/wk-step.pre-one-clock`, kept until the verifier's LAND. Back: swap that dir for `data/runs/wk-step`.
- 41 tick files of `data/book` were rewritten wider (none narrower than before; 46 MB replaced by 46 MB).
- The export ran at 14 GB free by `FLOOR=14` (default 15). New on `/`: about 29 MB (16 MB the kept dir, 13 MB `/data/tk1125/one-clock/`); `/` has 14 GB free.
- No picture: `shot.js` needs node and Chrome, srv has no node.

## Files

Scripts `tools/p42/tk1125/one-clock/` (`run.sh`, `tables.py`, `hand.py`), `lev2/read.sh` (takes `P`, `CELL`, `NAMES`, `S`), `macd_site/line4.sh` (`step` = the new book; `STAGE`, `FLOOR`). Srv `/data/tk1125/one-clock/` (`out/`, `x2/p0` for the export, `site/`, `runs.tgz`).

Wall: engine 47 – 61 s a grid for one cell at 8 threads (base 88 s a grid, six cells); walk and reading f1 241 s, f2 102 s, r1 297 s, r2 443 s (r1, r2 side by side); export 29 s.

## МПУ / МПП of the moved exits (25.12.2026, `t3/tk1125-site-mpu`)

**The way out on the page was right, the moves were not; `fills.tsv` and `lots.tsv` were not either.** The exporter counts a trade's worst and best move itself, from the tape, and did stop at the new way out, but it took whole milliseconds: prints of the fill's ms traded before the fill counted as the trade's, and so did prints of the way out's ms after our own. Against the lot's own moves (the mended column, costs taken out) the served page was off by over 2 cents in 71 / 76 / 76 / 78 of its 409 / 409 / 410 / 412 trades (fixed 1x / 2x, reinvested 1x / 2x); the check of the first version (`one-clock/page_moves.py`) compared with whole ms and could not see it. Mended below: «the page's moves».

- `book stop-news` now counts `mfe_bps` / `mae_bps` of a moved row again, by the engine's measure: from the fill print (the first of the fill's ms strictly beyond the price, on the filling side) to the print of the way out. Counted over the run's own exit it gives the engine's numbers on all 2 724 stop lots (`moves_not_as_stored 0`; a first version with a touch as the fill missed one BTWUSDT lot). 4 tests pass (srv).
- Before / after, four grids (`one-clock/moves_cmp.py`): 5 283 rows of 3404, 520 moved, **208 changed**, none of the unmoved (byte for byte equal); no other column differs, `rr-lots.tsv` and `blow-orders.tsv` equal, so $, fills, equity and drawdown are the same. Largest change 500 bps of the best move, 250 of the worst.
- Grid 0: 53 rows changed, 25 of them lots of the page (worst wider on 21, best on 8). The three largest, what the stale column missed (the page already shows the full move):

| trade | time, GMT+4 | stale column short by | page shows, % of 500 $ |
|---|---|---|---|
| POWERUSDT short | 11.12 14:25:24 | worst 0.74 % of 500 $ (113 bps) | -3.27 |
| BTWUSDT long | 11.10 10:16:01 | best 0.64 % (94 bps) | +7.50 |
| FIGHTUSDT short | 11.12 10:36:49 | worst 0.54 % (95 bps) | -2.98 then, -2.71 since the moves run from the fill print |

- A re-export into `/dev/shm` with the stored exporter code equals the live data: 1 640 of 1 640 rows of the four countings, 412 trade rows, 414 files; only the version stamp differs. Nothing was published by this step.
- Not touched: `rr-lots.tsv`'s `mfe_r` / `mae_r` (read by `book hold`) still end at the old exit.
- `out/*/lots.tsv` in `/data/tk1125/one-clock/` carry the old columns: no walk or reader was run again. The binary: `one-clock/alpha-wickentry-mpu` (md5 `e6462cb8…`).

### The page's moves (25.12.2026)

- `wick_trades_export.py` counts a trade's best and worst move from the fill print to the print of the way out (`life_span`, the rule of `life_moves`), from 0 at the entry price; test `tools/tests/test_wick_moves.py`.
- `wk-step` exported again into `/dev/shm` and put on the page. Against the served run: 415 files each, all but `trades/index.json` byte for byte equal; in the index only `mfe` / `mae` (78 trade rows) and the version stamp differ (`one-clock/moves_diff.py`), so trades, $, equity and drawdown are the same.
- Off the lot's own moves by over 2 cents: **0 of 409 / 409 / 410 / 412** (`one-clock/moves_check.py` against `book stop-news`'s mended rows; before: 71 / 76 / 76 / 78).
- The old copy: `/data/pages/ml/data/runs/wk-step.pre-moves`.
- The other runs of the page use the same block and are **not** exported again (their exports took 32 s for `wk-line4`, 236 s for `wk-macd-p`, 214 s for `wk-macd-n` + `wk-macd-s`, over 5 minutes together). Trades off by over 2 cents from the fill-to-way-out count (`one-clock/moves_books.py`; on every trade it first reproduces the served value by whole ms): `wk-line4` 62 of 367, `wk-macd-p` 544 of 4 767, `wk-macd-n` 483 of 3 908, `wk-macd-s` 438 of 3 908.

**The four older runs, the same day (`t3/tk1125-site-old-books`).** `wk-line4`, `wk-macd-p`, `wk-macd-n`, `wk-macd-s` were not exported again: `one-clock/moves_books.py --out` writes the new moves into the served `trades/index.json` (a row moves by the change of its extreme alone) through a staging copy. Rows off by over 2 cents before: 62 of 367, 544 of 4 767, 483 of 3 908, 438 of 3 908; after: 0 in each (`one-clock/moves_check.py … tape`, its own count from the raw ticks; `wk-line4` also against its `lots.tsv`). Only `mfe`, `mae` and `v` differ, byte for byte; no other file of a run is written. The macd runs' engine columns `mfe_bps` / `mae_bps` are not this measure: they start 4 ms after the fill (150 of 150 sampled lots of `wk-macd-p`). The old files: `trades/index.json.pre-moves` beside each.

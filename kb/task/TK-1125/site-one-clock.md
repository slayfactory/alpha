# TK-1125: site :8090 on one clock for both replies (cell 3404, H-536 = PS-1546)

**Stopped at the reading gate (24.12.2026): the page is not changed.** The page's reader gives fixed 1x **949 $** a grid on the 4 / 4 books, not 954 $. Drawdown 52 $, 406.25 trades, October / November / December 564 / 271 / 114 $ (expected 569 / 271 / 114).

## Where it parts

- 954 $ is `book hold`'s reading; the page is read by `book flight --lots`. The two walks of cell 3404 are equal row for row (5 283 rows, every column).
- They differ only in the price of a lot with **no known book** (4.5 lots a grid, all of the difference in October). `book hold`: the worst quarter of model − walk by volume band of the live cell 1504. `book flight --lots` (`site.sh`): the same rule over the run's cell pooled with cell 504, a band under 30 walked lots takes all lots' charge.
- The page reader's lots re-charged the `book hold` way give 954.1979 $ = `book hold`'s 954.1979.
- The old page has the same gap on live: its reader 1003 $, `book hold` 1009 $. The page draws grid 0, so it shows **996 $** today, not 1 009; on the new books grid 0 is **942 $**.

## Choice for the coordinator

1. Put the page on its own reader's numbers (949 $ mean, 942 $ on screen), the convention the page already had. No code change.
2. Make the page's reader charge as `book hold` does (a Rust change in `flight.rs`, then CI); the old page would move by +6 $ too.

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

Grid 0 (what the page draws), $: 1x fixed 996 → 942 (409 trades), 2x fixed 1 882 → 1 774, 1x reinvested 2 464 → 2 200, 2x reinvested 6 319 → 5 736.

## Not done

- Staging page, live page, `check step`, the five trades by hand, the picture: after the choice above. Nothing under `/data/pages/ml` was written.
- `line4.sh step` and `wick_trades_export.py` (layer `w5`: cell 3404, the header line names the news of the fill) are pointed at the new book and **not run**. `export` refuses under 15 GB free on `/data`; 14 GB are free.

## Files

Scripts `tools/p42/tk1125/one-clock/` (`run.sh`, `tables.py`) and `lev2/read.sh` (now takes `P`, `CELL`, `NAMES`, `S`). Srv `/data/tk1125/one-clock/` (6.4 MB: `out/`, `x2/p0` for the export, `runs.tgz`); `/dev/shm` cleared; `/` has 14 GB free.

Wall: engine 47 – 61 s a grid for one cell at 8 threads (base 88 s a grid, six cells); walk and reading f1 241 s, f2 102 s, r1 297 s, r2 443 s (r1, r2 side by side).

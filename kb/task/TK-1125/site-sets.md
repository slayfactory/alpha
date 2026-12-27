# TK-1125: the site's books by setting (В-386, В-387, В-388)

Owner: «на сайт это выкладывай. делай каждый месяц отдельно и все вместе. реинвест и без. выбор плеча от 1 до 2 с шагом 0.1» · «так досчитывай 4 вариант и делай валидацию всего что есть потому что это выглядит супер подозрительно».

## State (27.12)

- **Every number below follows the old post-only rule** (`bounce-grid.md`, «The quote at the arrival»); the page says so on its top line. All versions are counted again on `t3/tk1125-post-only` (H-621).
- Live on http://5.231.25.224:8090/: versions «2», «3», «4» and the older books; February - July, October, November, December to the 18th. The page opens without reinvestment. Way back: `/data/pages/ml/index.html.pre-sets`.
- Held by order: the upload of 19 - 25 December and any further pass on the old rule. Version «1» as a counted book (`wk-v1`) is counted and not uploaded; the menu's «1 · база» is the older «Мелкий шаг» book.
- With reinvestment on, the side table gives the $ of orders over 5 000 $ and over 10 000 $: version 4 at 1x, all months, +52 857 $, of it +34 696 (66 %) over 5 000 $ and +15 261 (29 %) over 10 000 $; the largest order is 54 041 $.

- **The fee** is a constant, his own tariff; the site names no other (В-391).

## The countings, all months in one 500 $ deposit (grid 0, as the page shows; $ / largest fall of closed $)

| version | fixed, 1x | fixed, 2x | reinvest, 1x | reinvest, 2x | trades (fixed 1x) |
|---|---|---|---|---|---|
| 1 | 3 130 / 68 | 5 959 / 137 | 24 574 / 7 384 | 15 527 / 16 366 | 1 511 |
| 2 | 4 177 / 69 | 7 913 / 151 | 32 270 / 11 287 | 16 112 / 16 350 | 1 650 |
| 3 | 6 006 / 71 | 11 349 / 157 | 34 097 / 18 658 | 14 350 / 19 888 | 2 119 |
| 4, take a third | 5 884 / 46 | 11 201 / 101 | 52 857 / 19 309 | 26 377 / 24 677 | 1 818 |

Every month, leverage 1.0 to 2.0 by 0.1, take none / third / half: `sets/` of each book (summary: srv `/data/tk1125/assembly/site/<book>/summary.tsv`, mean of four grids beside).

## What was checked

- The walk that prices an exit at any size gives the assembly's own rows for cells 3404 and 7101 (48 694 and 21 733 quote rows).
- At 1x with a fixed deposit every lot's size is the engine's within 0.01 $ and every exit's net is the walk's (0 differ).
- Mean of four grids, fixed 500 $, February - July | October - 18 December, risk / reward and fall in % of the deposit: 1: 1.57, 13.6 | 1.53, 10.5; 2: 1.62, 13.5 | 1.56, 10.3; 3: 1.62, 14.4 | 1.58, 10.8 (4 559 and 1 349 $, equal to `assembly/rows.tsv`); 4 third: 1.83, 9.4 | 1.91, 5.3 (4 407 and 1 388 $).
- A headless look at the staged page: each book, a trade's chart, both reinvest settings, leverage 2.0, December, the three take settings, the equity table; no page error (the only failed requests are the tick files asked plain before `.gz`).
- Not checked: the order rule itself (wrong, see State); the fill against a queue.

## Ten trades of version 4 (take a third) against the tape, old rule

The first print strictly beyond the limit is in the fill's millisecond in all ten; no exit comes before the fill + 8 ms.

| coin | side | limit | filled after arrival, ms | exit after fill, ms | $ | why it left |
|---|---|---|---|---|---|---|
| AKE | long | 0.0049639 | 105 | 9 576 | +62.33 | third at +2.5 %, colour |
| SKYAI | short | 0.10763 | 402 | 35 124 | +51.08 | third, colour |
| BOB (still coin) | long | 0.005618 | 4 | 12 005 | +36.45 | colour |
| IRYS | long | 0.18159 | 259 | 7 193 | +35.65 | third, colour |
| KOMA | long | 0.010984 | 1 | 8 | -23.85 | stop: price at the order (the tape jumped 2.3 % past the limit) |
| HEI (still coin) | long | 0.07242 | 1 | 13 | -21.75 | stop at the order |
| FIO (still coin) | long | 0.005892 | 65 | 113 | -20.56 | market 100 ms after the stop |
| IRYS | short | 0.24229 | 43 | 4 163 | -17.55 | stop at the order |
| MYX, March (still coin) | long | 0.39 | 1 | 12 471 | +10.42 | colour |
| FHE, March (still coin) | long | 0.02632 | 2 | 14 650 | +10.93 | colour |

## December to the 25th (held)

`tools/p42/tk1125/site-sets/week.sh engine | merge | walk`. Engine and merge ran: on every grid the lots of 1 - 18 December equal the stored ones (the new run has 3 more unfilled orders, cut by the old end of data). The walk's first gate failed on 308 of 10 834 rows: my overlay let the week's books shadow the assembly's on seen days; the order is fixed in `week.sh`, the rerun was stopped by the hold. No number of 19 - 25 December was counted or read.

## How the site is fed from new lots

On srv, one command: `P=<assembly root> W=<range work dirs> bash /data/tk1125/assembly/site/srv.sh feed`.

- In: `$P/ranges.txt`, `$P/alpha-wickentry-q`, `$P/alpha-look-site`; `$W/{fj,oct}/{in,sn,store,walk.tsv}` as the assembly's own stages leave them.
- Out: `$P/site/<book>/`, `/data/pages/ml/data/runs/wk-v<book>/` (live at once; the other books' files are hashed before and after).
- Wall time about 26 min: walk 700 s, counting of four books 644 s, export of 4, 3, 2 232 s (measured apart; `feed` itself not run end to end).
- After it, by hand: take the warning line `#warn` out of `tools/p42/tk1125/macd_site/index.html` and copy the page to `/data/pages/ml/`.

## The next feed: the market's share and the sizes (plan, 27.12)

Owner: «глянь цифры. если брать реинвест на 3 и 4 то добивает аж до 70к долларов. я не говорю что это неправда просто это выглядит подозрительно. надо доебаться».

What the coordinator found in the stored sets (version 4, a third, grid 0): a reinvested order is granted up to 100 % of the $ that traded against it for a whole second; orders over 5 000 $ want at the median 57 % of what traded strictly beyond our price within 100 ms; the 371 orders over 20 000 $ lose 11 072 $ (won 42 %); with at most 10 % of that 100 ms volume the period gives about +18 800 $, not +52 857 (his count, not the counter's).

- **Share of the market** (every counting, fixed 500 $ at 1x too, item 11): the entry gets at most s x the $ printed strictly beyond our price within 100 ms of the fill, and each print its take waits for gives at most s of itself. s = 10 % (shown first), 25 %, 100 % («верхний край» = the old rule, the whole second, no 100 ms bound). The limit at the stop is not cut. Page setting «Доля рынка», always shown.
- **Fixed 500 $ at 1x** is cut too: by the coordinator's rough count 10 % takes version 4 from 5 793 to about 4 750 $ (the thin sticks earn best). The counter prints both (`share10` lines). Not yet counted.
- **The money setting** (items 11 - 13, В-390), three values: «фикса 500 $» · «частичный компаунд» (default; the page opens on it with share 10 %) · «полный компаунд». Частичный компаунд: every order is sized by the risk rule from the grown deposit from the first trade, none above 1 000 $; the start deposit (500 $ today) is a setting, not part of the rule. Owner: «наверн давай компаундить до косаря. дальше фикса кес» · «не с 500 до 1000 а со старта до 1000» · «со старта поза где то 300+» · «эту настройску с компаундом до косаря так и назовём частичный компаунд». The coordinator's count for the check (old rule, version 4, a third, share 10 %, grid 0): +11 817 $, largest fall 220 $, risk / reward 1.54, won 62 %, worst -76 $; months Feb 240, Mar 484, Apr 1 955, May 1 996, Jun 2 432, Jul 1 734, Oct 1 704, Nov 914, Dec to 18th 307; share 25 %: +14 978 $, fall 195 $, 1.66. Comparisons of the versions stay on the fixed 500 $.
- **The counter's own check** (27.12, the same old lots, version 4, a third, grid 0, частичный компаунд; written to `/dev/shm`, then removed, nothing uploaded): share 10 %: +11 663 $, fall 211 $, risk / reward 1.51, won 62 % (1 151 of 1 863), worst -77 $; months Feb 247, Mar 460, Apr 1 862, May 1 733, Jun 2 371, Jul 1 734, Oct 1 879, Nov 1 041, Dec 335. Share 25 %: +14 851 $, fall 201, 1.67. The totals are within 1.3 % of the coordinator's rough count, some months differ by up to 270 $; the cause is not checked (the counter also cuts the take's prints).
- The fixed 500 $ at 1x, version 4, a third, at 10 %: the `share10` line of take `t` was cut from the kept output; of takes `w` (check only) February - July 3 580 against 4 383 $ and October - 18 December 1 092 against 1 380 $.
- **Trades by order size** beside the reinvest table: up to 500, 1 000, 2 000, 5 000, 10 000, 20 000 $, over: $, trades, won %.
- Code: `looks/src/assembly/site.rs` (`MARKET`; set names end in ``, `-25`, `-100`; a `market` column in `summary.tsv`), `macd_site/index.html`. Sets are written gzipped (`.json.gz`) and moved into the page's data by `srv.sh export`. Not uploaded: the page must go up with the new sets, never over the old ones (their files without a suffix are the 100 % rule).
- Disk: the live sets are 10, 12, 34 MB (versions 2, 3, 4). With the next feed version 4's sets are 134 MB gzipped (measured, the check run), versions 2 and 3 about 40 MB each (estimate); `/data` had 267 MB free on 27.12 after the old counter builds were removed; look at `df` before the export.

## Disk

`/data` has 277 MB free for non-root (27.12), `/dev/shm` 3.5 GB.

# TK-1125: the site's books by setting (В-386, В-387, В-388)

Owner: «на сайт это выкладывай. делай каждый месяц отдельно и все вместе. реинвест и без. выбор плеча от 1 до 2 с шагом 0.1» · «так досчитывай 4 вариант и делай валидацию всего что есть потому что это выглядит супер подозрительно».

## State (27.12)

- **Every number below follows the old post-only rule** (`bounce-grid.md`, «The quote at the arrival»); the page says so on its top line. All versions are counted again on `t3/tk1125-post-only` (H-621).
- Live on http://5.231.25.224:8090/: versions «2», «3», «4» and the older books; February - July, October, November, December to the 18th. The page opens without reinvestment. Way back: `/data/pages/ml/index.html.pre-sets`.
- Held by order: the upload of 19 - 25 December and any further pass on the old rule. Version «1» as a counted book (`wk-v1`) is counted and not uploaded; the menu's «1 · база» is the older «Мелкий шаг» book.
- With reinvestment on, the side table gives the $ of orders over 5 000 $ and over 10 000 $: version 4 at 1x, all months, +52 857 $, of it +34 696 (66 %) over 5 000 $ and +15 261 (29 %) over 10 000 $; the largest order is 54 041 $.

- **The fee** is a constant, his own tariff; the site names no other (В-391).

- **The page is fed** (28.12): 1 February - 25 December on the final order rule, versions 1 - 4, the section «The eleven months on the page» below.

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

- **Share of the market** (every counting, fixed 500 $ at 1x too, item 11): the entry gets at most s x the $ printed strictly beyond our price within 100 ms of the fill, and each print its take waits for gives at most s of itself. s = 10 % (shown first), 25 %, 100 % («верхний край» = the old rule, the whole second, no 100 ms bound). Each print the limit at the stop waits for gives at most s of itself too (TK-1125 H-624; a feed of the version before is refused). Page setting «Доля рынка», always shown.
- **Fixed 500 $ at 1x** is cut too: by the coordinator's rough count 10 % takes version 4 from 5 793 to about 4 750 $ (the thin sticks earn best). The counter prints both (`share10` lines). Not yet counted.
- **The money setting** (items 11 - 13, В-390), three values: «фикса 500 $» · «частичный компаунд» (default; the page opens on it with share 10 %) · «полный компаунд». Частичный компаунд: every order is sized by the risk rule from the grown deposit from the first trade, none above 1 000 $; the start deposit (500 $ today) is a setting, not part of the rule. Owner: «наверн давай компаундить до косаря. дальше фикса кес» · «не с 500 до 1000 а со старта до 1000» · «со старта поза где то 300+» · «эту настройску с компаундом до косаря так и назовём частичный компаунд». The coordinator's count for the check (old rule, version 4, a third, share 10 %, grid 0): +11 817 $, largest fall 220 $, risk / reward 1.54, won 62 %, worst -76 $; months Feb 240, Mar 484, Apr 1 955, May 1 996, Jun 2 432, Jul 1 734, Oct 1 704, Nov 914, Dec to 18th 307; share 25 %: +14 978 $, fall 195 $, 1.66. Comparisons of the versions stay on the fixed 500 $.
- **The counter's own check** (27.12, the same old lots, version 4, a third, grid 0, частичный компаунд; written to `/dev/shm`, then removed, nothing uploaded): share 10 %: +11 663 $, fall 211 $, risk / reward 1.51, won 62 % (1 151 of 1 863), worst -77 $; months Feb 247, Mar 460, Apr 1 862, May 1 733, Jun 2 371, Jul 1 734, Oct 1 879, Nov 1 041, Dec 335. Share 25 %: +14 851 $, fall 201, 1.67. The totals are within 1.3 % of the coordinator's rough count, some months differ by up to 270 $; the cause is not checked (the counter also cuts the take's prints).
- The fixed 500 $ at 1x, version 4, a third, at 10 %: the `share10` line of take `t` was cut from the kept output; of takes `w` (check only) February - July 3 580 against 4 383 $ and October - 18 December 1 092 against 1 380 $.
- **Trades by order size** beside the reinvest table: up to 500, 1 000, 2 000, 5 000, 10 000, 20 000 $, over: $, trades, won %.
- Code: `looks/src/assembly/site.rs` (`MARKET`; set names end in ``, `-25`, `-100`; a `market` column in `summary.tsv`), `macd_site/index.html`. Sets are written gzipped (`.json.gz`) and moved into the page's data by `srv.sh export`. Not uploaded: the page must go up with the new sets, never over the old ones (their files without a suffix are the 100 % rule).
- Disk: the live sets are 10, 12, 34 MB (versions 2, 3, 4). With the next feed version 4's sets are 134 MB gzipped (measured, the check run), versions 2 and 3 about 40 MB each (estimate); `/data` had 267 MB free on 27.12 after the old counter builds were removed; look at `df` before the export.

## Disk

`/data` has 277 MB free for non-root (27.12), `/dev/shm` 3.5 GB.

## The eleven months on the page (28.12)

Live: http://5.231.25.224:8090/, no way back to the page before the feed (its sets were replaced); `index.html.pre-final` is the page of this feed before its text mends, and reads the same data. Feed: `site-sets/srv.sh walk | count | export` into a scratch page, then `site-sets/publish.py <scratch> /data/pages/ml <index.html>`.

**Gate** (version 4, a third, fixed 500 $, 4 ms, four grids; $ / largest fall / risk - reward, trades a grid):

| range | counter, page months (GMT+4) | engine, UTC days | difference |
|---|---|---|---|
| February - July | 4 393.97 / 50 $ / 1.78, 1 482.5 | 4 403.57 / 51 $ / 1.78, 1 483.5 | KOMAUSDT of 31.07 22:56 UTC is August on the page |
| August - September | 1 336.21 / 35 $ / 1.73, 589.5 | 1 339.64 / 35 $ / 1.72, 589.5 | that lot in, BTWUSDT of 30.09 21:44 UTC out; the limit at the stop (below) |
| October - 25 December | 1 381.01 / 48 $ / 1.88, 485.75 | 1 365.86 / 48 $ / 1.87, 484.75 | that BTWUSDT lot |

The 2.12 $ of August - September: with the two boundary lots as the engine has them (KOMAUSDT +11.85 $, BTWUSDT -15.13 $) its figure by the page's months is 1 336.36 $ against the counter's 1 336.21 $; the February - July difference (9.60 $) holds +2.25 $ of another thing: the counter fills the limit at the stop for the order's real, thinned size, the engine's table for the full size (TACUSDT, thinned to 0.281: share filled at the limit 0.206 in the table, 0.735 on the page). The counter's way is the right one (the verifier's count).

Version 1: 599.02 on August - September = 603.03 by UTC days after the two boundary lots (fall 106 $, 1.47).

**The page's own numbers (grid 0).** Fixed 500 $, market 100 %, version 4: all 7 201 $ (February - July 4 470, August - September 1 347, October - December 1 385); version 1: 3 658 $. The opening view («частичный компаунд», share 10 %): version 4 +13 544 $, largest fall 369 $ (28.08 - 12.09), risk / reward 1.42, 2 716 trades; version 1 +6 477 $.

**ROBOUSDT long, 4 September 12:30:11 UTC (the page shows 16:30:11, GMT+4).** With the fixed 500 $ another position held the deposit and it is not a trade of the book; the page has no place for a turned-away trade, so it is not shown there. With «частичный компаунд» it is taken: 1 000 $, -151 $, the worst trade.

**The month differences up to 270 $** to the hand count of the first section: two rules of the counter (the market's share also cuts the take's prints; the 1 000 $ ceiling is applied before the fill-cap ledger). With both switched off March, April and June agree within 10 $; May (-139), October (+127) and November (+121) stay unexplained: the hand count's script is not kept. No bug found in the counter. The verifier counted the old lots again in 24 ways: none gives the hand count's October 1 704 or November 914, so those three months are a difference to a lost hand count only.

**Disk.** The upload adds 555 MB; `/data` had 132 MB. 179 plain tick files of `data/book` were gzipped in place (lossless; the page reads `<name>.json.gz` when `<name>.json` is absent; `tk780_review.py` reads the plain name only). 433 MB free after. The older books' page (`old.html`) asks for the plain name alone: the page server answers it from the `.json.gz` (`ml_page_server.py`).

**Exits outside the tape** (version 4, a third; a lot whose exit price lies past every print within 500 ms before and after the exit, on the losing side; the price comes from the walk down the book; a stopped lot's price is the blend of its limit and market parts). $ against the nearest print:

| counting | lots | worse than the tape | $ | by month Feb … Dec (lots / $) | largest |
|---|---|---|---|---|---|
| fixed 500 $, market 100 % | 2 564 | 348 (13.6 %) | -93 | 14/-2 · 24/-4 · 84/-38 · 44/-8 · 52/-5 · 23/-6 · 53/-19 · 22/-2 · 14/-4 · 5/-0 · 13/-4 | TAUSDT -5.3 $ |
| the opening view, share 10 % | 2 716 | 443 (16.3 %) | -282 | 14/-2 · 26/-11 · 96/-88 · 50/-27 · 62/-19 · 32/-10 · 80/-39 · 36/-56 · 24/-20 · 7/-1 · 16/-9 | ROBOUSDT -48.6 $ |

None lies past the tape on the winning side. The engine and the lots are unchanged; such a trade on the page says «выход по стакану, хуже ленты».

**Older books after the gzip** (checked over HTTP, 28.12): 75 books, 78 240 trades, 19 832 tick file names: 76 051 trades open, 2 189 have no tick file at all (none was removed), 0 have a file and no answer.


## One number for a month (28.12, В-392)

- **Why the months differed.** With a compounding deposit a month chosen alone was counted anew from 500 $ (`sets/<month>-…`), while its rows under «все месяцы» go on from the grown deposit. Version 4, a third, partial compounding, share 10 %, December: +93 $ / fall 63 $ / 1.15 alone against +112 / 205 / 1.01 inside; 10 of 11 months differed (February is the start in both), 0 of 11 with the fixed 500 $.
- **Now** the page reads `sets/0-…` only and cuts the month out by the close time (GMT+4); % is of the deposit at the month's start. The files `sets/2-…` to `sets/12-…` are not read any more.
- **Check** `tools/p42/tk1125/site-sets/months.js` (Sofia, Chrome): each of 11 months chosen by hand against its rows under «все месяцы» and against the side panel, in the three deposit settings: versions 1 - 4, 33 comparisons each, 0 different, no page errors; the live page again on version 4.
- Way back: `/data/pages/ml/index.html.pre-one-count`.

## The page counts any setting itself (28.12, В-393)

- **Why.** With «частичный компаунд» leverage 1.0 and 2.0 gave the same $ in every month from May to December (version 4, a third, share 10 %: 13 544 against 13 941 in all): the 1 000 $ ceiling was on the whole position and was reached by April.
- **One code.** The counting is `looks/sitecount` (no file, thread, clock or dependency): the walk of an exit, the fill cap's ledger (both moved there from `alpha`), the share of the market, the take, the limit at the stop, the money settings. `alpha-look assembly --site` calls it and writes a book's feed (`feed.tsv.gz`: every order of grid 0 with what prices its fill, take and exit at any size); the page loads the same crate as wasm (`site-sets/wasm.sh`, on Sofia) and counts on demand. No stored sets.
- **The rules that changed:** the ceiling of «частичный» is ceiling x leverage (at 1x as before); the deposit at the start, the ceiling and the reinvested share are settings; the account ends (`dead_at`) when the closed result and the open lots' worst losses eat the deposit (all open worsts at one moment - the pessimistic reading).
- **State (28.12, executor, branch `t3/tk1125-site-money`):** crate, `alpha-look`, page, scripts written; 5 crate tests pass; wasm built on Sofia (`/root/tk1125-money/`: `on.sh` = push the tree and run there). Next: `alpha-look` binary -> `count` on srv (`/tmp/tk1125-site`, the old outputs kept in `site-pre-money`) -> `gate.js` (594 stored sets; tar of all sets on `/box/offload-srv-2026-12-28/`) -> union vs trade index -> publish (`index.html.pre-money`) -> `months.js` -> the leverage table -> CI.
- **Gate (a)** (`site-sets/gate.js`, the wasm in node against the stored month-0 sets, saved first): 594 countings, 576 byte equal, 18 equal but for the last bit of a price (partial at 1.9x, where 1000 / 1.9 x 1.9 is not 1000); 0 differ. «Partial» above 1x was compared with the ceiling 1000 / leverage, i.e. the old rule.
- **Hand count, the only changed rule** (version 4, a third, share 10 %, partial, 2x): BANANAS31 short of 13.03, working deposit 1 432.78 $, stop 1.261 % away. Risk size 2 x 1 432.78 x 0.01 / (0.01261 + 0.00049) = 2 187 $, leverage x deposit 2 866 $, 10 % of the tape 10 671 $. Old: ceiling 1 000 $ on the position -> 1 000 $, +21.67 $. New: ceiling 1 000 $ x 2 -> 2 000 $ (our own money 1 000 $), +43.15 $.

### Leverage by month (version 4, a third, share 10 %, deposit 500 $, ceiling 1 000 $, reinvest 100 %)

Cell: largest fall % of the deposit · risk / reward · $. «all» = one account from 1 February; a month = that month alone from 500 $. «ends dd.mm» = the closed result and the open lots' worst losses ate the deposit. Counted by `sitecount-cli` on the feed (the fall is by the pieces' own times, the page's table by the position's close: a take can differ by a little).

| money | lev | all | Feb | Mar | Apr | May | Jun | Jul | Aug | Sep | Oct | Nov | Dec |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| partial | 1 | 8 % · 1.42 · 13 544 | 6 % · 1.75 · 282 | 6 % · 1.47 · 434 | 8 % · 1.31 · 1 455 | 10 % · 1.17 · 1 045 | 8 % · 1.65 · 1 737 | 9 % · 1.87 · 912 | 6 % · 1.44 · 1 030 | 21 % · 1.37 · 393 | 9 % · 1.92 · 1 081 | 4 % · 2.06 · 475 | 12 % · 1.15 · 93 |
| partial | 1.5 | 11 % · 1.29 · 16 459 | 8 % · 1.71 · 409 | 10 % · 1.34 · 556 | 13 % · 1.19 · 1 836 | 16 % · 1.07 · 1 517 | 12 % · 1.55 · 2 565 | 14 % · 1.63 · 1 243 | 9 % · 1.43 · 1 553 | 26 % · 1.38 · 660 | 13 % · 1.81 · 1 637 | 5 % · 1.95 · 763 | 17 % · 1.10 · 100 |
| partial | 2 | 15 % · 1.21 · 18 101 | 10 % · 1.63 · 519 | 14 % · 1.21 · 645 | 20 % · 1.11 · 1 987 | 17 % · 1.02 · 1 942 | 16 % · 1.49 · 3 169 | 18 % · 1.49 · 1 400 | 11 % · 1.35 · 1 861 | 34 % · 1.32 · 796 | 16 % · 1.68 · 2 072 | 7 % · 1.86 · 1 076 | 21 % · 1.06 · 98 |
| partial | 3 | 25 % · 1.08 · 19 331 | 13 % · 1.44 · 649 | 21 % · 1.01 · 615 | 33 % · 0.98 · 1 942 | 23 % · 0.90 · 2 318 | 28 % · 1.35 · 3 860 | 25 % · 1.32 · 1 616 | 18 % · 1.22 · 2 274 | 52 % · 1.19 · 853 | 24 % · 1.50 · 2 497 | 13 % · 1.63 · 1 594 | 29 % · 0.98 · 66 |
| partial | 5 | 52 % · 0.93 · 17 398 | 21 % · 1.31 · 821 | 35 % · 0.83 · 448 | 56 % · 0.88 · 1 644 | 37 % · 0.69 · 2 127 | 42 % · 1.17 · 4 317 | 33 % · 1.10 · 1 622 | 28 % · 1.07 · 2 557 | 76 % · 1.05 · 681 | 48 % · 1.25 · 2 622 | 24 % · 1.41 · 2 113 | 45 % · 0.88 · -41 |
| full 100 % | 1 | 34 % · 0.87 · 12 931 | 6 % · 1.75 · 282 | 6 % · 1.47 · 434 | 8 % · 1.29 · 1 462 | 10 % · 1.17 · 1 049 | 8 % · 1.67 · 1 856 | 9 % · 1.87 · 912 | 6 % · 1.43 · 1 029 | 21 % · 1.37 · 393 | 9 % · 1.91 · 1 083 | 4 % · 2.06 · 475 | 12 % · 1.15 · 93 |
| full 100 % | 1.5 | 48 % · 0.80 · 9 271 | 8 % · 1.71 · 409 | 10 % · 1.34 · 556 | 13 % · 1.15 · 1 794 | 18 % · 1.01 · 1 530 | 12 % · 1.54 · 2 866 | 14 % · 1.63 · 1 258 | 9 % · 1.33 · 1 516 | 26 % · 1.38 · 660 | 13 % · 1.78 · 1 692 | 5 % · 1.95 · 763 | 17 % · 1.10 · 100 |
| full 100 % | 2 | 59 % · 0.78 · 6 765 | 10 % · 1.63 · 519 | 14 % · 1.21 · 645 | 20 % · 1.05 · 1 886 | 24 % · 0.87 · 1 847 | 16 % · 1.41 · 3 610 | 18 % · 1.46 · 1 405 | 11 % · 1.21 · 1 786 | 34 % · 1.32 · 796 | 16 % · 1.65 · 2 168 | 7 % · 1.85 · 1 077 | 21 % · 1.06 · 98 |
| full 100 % | 3 | 76 % · 0.75 · 4 030 | 13 % · 1.44 · 649 | 21 % · 1.01 · 615 | 33 % · 0.94 · 1 808 | 34 % · 0.73 · 2 100 | 28 % · 1.25 · 4 246 | 25 % · 1.24 · 1 550 | 19 % · 1.05 · 1 990 | 52 % · 1.19 · 853 | 24 % · 1.44 · 2 658 | 13 % · 1.59 · 1 643 | 29 % · 0.98 · 66 |
| full 100 % | 5 | 91 % · 0.73 · 1 734 | 21 % · 1.31 · 821 | 35 % · 0.83 · 448 | 56 % · 0.85 · 1 463 | 54 % · 0.58 · 1 603 | 43 % · 1.04 · 3 860 | 44 % · 1.02 · 1 264 | 31 % · 0.92 · 2 043 | 76 % · 1.05 · 681 | 50 % · 1.19 · 2 640 | 27 % · 1.28 · 2 120 | 45 % · 0.88 · -41 |
| fixed | 1 | 19 % · 1.63 · 5 785 | 6 % · 1.69 · 233 | 6 % · 1.67 · 366 | 8 % · 1.45 · 872 | 9 % · 1.44 · 682 | 8 % · 1.82 · 916 | 10 % · 2.05 · 600 | 6 % · 1.70 · 695 | 19 % · 1.29 · 330 | 9 % · 1.95 · 644 | 4 % · 2.17 · 355 | 12 % · 1.17 · 92 |
| fixed | 1.5 | 28 % · 1.56 · 7 910 | 9 % · 1.65 · 316 | 9 % · 1.56 · 477 | 13 % · 1.36 · 1 162 | 14 % · 1.37 · 935 | 12 % · 1.73 · 1 283 | 15 % · 1.97 · 833 | 9 % · 1.60 · 924 | 28 % · 1.27 · 461 | 13 % · 1.90 · 912 | 5 % · 2.08 · 502 | 18 % · 1.13 · 104 |
| fixed | 2 | 37 % · 1.52 · 9 820 | 11 % · 1.62 · 398 | 13 % · 1.53 · 567 | 18 % · 1.32 · 1 395 | 19 % · 1.29 · 1 149 | 16 % · 1.68 · 1 611 | 20 % · 1.90 · 1 033 | 12 % · 1.58 · 1 160 | 37 % · 1.27 · 609 | 18 % · 1.85 · 1 148 | 7 % · 2.00 · 639 | 23 % · 1.09 · 110 |
| fixed | 3 | 58 % · 1.42 · 12 789 | 14 % · 1.52 · 527 | 20 % · 1.39 · 687 | 30 % · 1.22 · 1 745 | 31 % · 1.19 · 1 525 | 25 % · 1.62 · 2 162 | 29 % · 1.80 · 1 378 | 17 % · 1.42 · 1 449 | 58 % · 1.21 · 747 | 27 % · 1.77 · 1 581 | 11 % · 1.91 · 900 | 32 % · 1.01 · 89 |
| fixed | 5 | 135 % · 1.29 · 16 641 | 23 % · 1.33 · 666 | 37 % · 1.19 · 801 | 61 % · 1.09 · 2 042 | 62 % · 1.05 · 2 009 | 48 % · 1.46 · 2 951 | 48 % · 1.55 · 1 694 | 31 % · 1.32 · 2 009 | ends 10.09 | 42 % · 1.71 · 2 249 | 18 % · 1.81 · 1 380 | 55 % · 0.88 · -38 |

- **Where leverage works:** fixed money: $ grows with leverage in most months, the fall grows faster (all: 19 % 1x -> 58 % 3x -> 135 % 5x) and risk / reward only drops (1.63 -> 1.42 -> 1.29); the account dies at 5x in September alone, on 10.09. Full compounding: the whole period earns LESS with leverage (12 931 $ at 1x, 4 030 $ at 3x, fall 34 -> 76 %). Partial: $ rises to 3x (13 544 -> 19 331) and falls at 5x, risk / reward 1.42 -> 1.08.

- **Gate (b)** (`site-sets/months.js` on the staged page): 132 month comparisons in both positions of «месяцы», 0 differ; 80 random settings, the page's counting = `sitecount-cli`'s row by row, 0 differ; the slowest recount 388 ms in Chrome on Sofia.
- **Live** 28.12: `index.html` + `sitecount.wasm` + `data/runs/wk-v*/feed.tsv.gz`; way back `index.html.pre-money` (it reads `sets/0-*`, kept). Version 1's trades re-exported (3 more lots some setting takes). The month sets 2 ... 12 are removed from the page's disk; all sets are in `/box/offload-srv-2026-12-28/tk1125-site-sets-all.tar` (7 128 files, md5 64c7f151af5b8e36af39c894fef45aea). Sharp edges: at 5x the fixed money account ends on 10.09 (the month alone), and the fall column of the table above is by the pieces' times.

## RETURN of 28.12 (verifier, `docs/research/reviews/tk1125-verifier-2026-12-28-site-money.md`): fixed, live

- The take buttons «нет / треть / половина» had lost their handler on the page; restored. No other handler of master's page is lost (compared by list).
- `months.js` now clicks every control of the counting (27 clicks, each row against `sitecount-cli`): 0 wrong; with the take handler removed all 3 take clicks fail. A book switch now rewrites the link too.
- The minus sign of a negative month start, «Из них отложено» hidden under a filter, the hint that «отложено» is not untouchable.
- Leverage table: the 11 risk / reward cells are rounded once.

## Live since 28.12: `sitefeed 2`, one reading of the prints

The page at http://5.231.25.224:8090/ has the four feeds in `sitefeed 2`, the new `sitecount.wasm` and version 4's eight changed trades. The page file is unchanged. Stored walk, quotes and marks of master 0cec9871e; no engine run.

- **Reading (code, e24e410e1):** a waiting part's prints are no longer cut at 20 000 $ (`looks/src/assembly/read.rs`); the page and the size plan read the same way (test `the_prints_are_read_past_20_000_dollars`). The first try stopped on it: 6 of 36 full-reinvest settings differed from the size plan's table.
- **Opening view** (version 4, a third, one 500 $ deposit, share 10 %, 1x, ceiling 1 000 $): **13 064 $, largest fall 411 $, risk - reward 1.36** (before 13 544 / 369 / 1.42: the limit at the stop now takes the page's share of each print). Fixed 500 $: 5 701 $ (before 5 785).
- **All 36 settings** of `size-weight/page-before-after.txt` equal. Versions 1 - 3: 96 settings at 100 % share unchanged, the feeds differ by the header alone. Version 4 at fixed 500 $ / 100 %: unchanged.
- **Full reinvestment, version 4, what moved** ($ / fall $, before -> now; all months | February - July):

| share, lever | all months | February - July |
|---|---|---|
| 10 %, 1x | 12 931 / 4 860 -> 11 086 / 4 721 | 10 612 / 1 502 -> 9 546 / 1 759 |
| 25 %, 1x | 24 408 / 9 810 -> 21 845 / 9 703 | 19 777 / 3 075 -> 18 418 / 3 391 |
| 100 %, 1x | 36 680 / 22 244 -> 37 005 / 21 456 | 33 822 / 7 300 -> 33 841 / 7 310 |
| 100 %, 2x | 15 430 / 24 997 -> 15 767 / 24 208 | 17 147 / 13 957 -> 17 180 / 14 028 |

  At 10 and 25 % most of the move is the stop's tenth; at 100 % it is the reading alone (100 %, 2x, October - December: 8 543 / 6 365 -> 8 541 / 6 361).
- **Trades:** 7 lots of version 4 have another price of the limit at the stop (no. 711, 1770, 1805, 1929, 2264, 2269, 2296); no. 2121, the eighth changed trade, is a MACD exit moved by the order size; their files, `index.json` and `check.json` are the new export's, so a chart shows what the table counts. The tick files cover every window and are unchanged. The export needs `ev_tape.py`, `bars42.py`, `tk727_lib.py` beside the exporter: `tools/p42/bars42.py`, `tools/p42/tk727_lib.py`, `tools/p42/tk986/ev_tape.py`, all in git (`site-sets/srv.sh` copies them).
- **Size and time:** version 4's feed 4 008 760 -> 4 124 148 bytes (+2.9 %); the native count of 36 settings 0.37 -> 0.39 s; the page's slowest recount 417 ms.
- **Checked:** md5 of the wasm, the feeds and the page file = the built files, also as served; `months.js` from Sofia on the live page, four books: months 264 / 0 different, clicks 27 / 0 wrong, mixed settings 160 / 0 different, no page error.
- **Way back:** `/box/offload-srv-2026-12-28/tk1125-site-feed1.tar` (index, wasm, `data/runs/wk-v1` ... `wk-v4`), unpack in `/data/pages/ml`.

## Live since 28.12: the repaired stop charge, `sitefeed 3` (executor)

Same stored walk, quotes and marks; no engine run. The page file is unchanged.

- **The share's words:** at the limit on the stop each print gives at most the share of itself to **the lot's own dollars** (its size at this setting, not the engine's), and **the deposit is dealt again** after it.
- **The rest of a lot the limit did not fill** sells at the walk's later market sale (the feed's `Stop.net`), never at the stop's price; the first staging wrote the engine's blended outcome there. A lot whose exit took at once at the engine's size rests a limit when a larger order is priced past the stop (580 of version 4's lots of grid 0).
- **Opening view** (version 4, a third, share 10 %, 1x, ceiling 1 000 $), before -> now: **13 064 $ / largest fall 411 $ / 1.36 -> 13 894 $ / 343 $ / 1.44**. March 473 $; 2x 18 520 $; fixed 500 $ at share 10 % 6 017 $ (5 701 before). The page's March row shows fall 40 $ (closed trades in close order); the counter's own is 43 $.
- **Gate:** the four figures above = the verifier's count; the page's counter = `alpha-look assembly --site` on all 7 128 rows; versions 1 - 3: 0 rows moved; clicks from Sofia on the staged page: months 264 / 0, clicks 27 / 0, mixed 160 / 0; live page: opening view, March, a stop trade's chart (AZTECUSDT 11.02), console clean (404 only for tick files asked plain before `.gz`).
- **Fixed 500 $, share 100 %, four grids** (page months): February - July 4 598 $ / 9.8 % / 1.96; 1 October - 25 December 1 480 $ / 9.5 % / 2.12.
- **The stop's limit alone at a tenth** of each print: the counter 4 485 $ by the page's months, 4 497 $ on the tables' dates, against the verifier's 4 484 $. The verifier's trace of the first staging's 4 514 $: 4 484 + 13.7 (the deposit dealt again) - 2.9 (the engine's size) + 18.9 (the lenient line, now gone).
- **Missing quote or print, `count.rs` / `feed.rs`.** Mended, lenient to us: (1) no early and no late book quote - was the stop's price, now the walk's later sale (23 lots of version 4's grid 0); (2) a late quote only - now the worse of the two (1 lot, 1000WHYUSDT). A lot with a limit and no later sale takes the worse of the stored exit and its print, never the stop's price: 0 lots. Left: an exit with no book at all keeps the walk's stored sale price, with no added impact for a larger order (59 lots of version 4's grid 0; the impact of larger orders missing on those exits is about 11 $ of 13 894, 32 $ at 2x, 700 $ of 42 822 at full reinvestment and 100 % share - the verifier's estimate); takes fill on prints only; cut prints only lessen a fill; a quote without a tape cap is taken as is; beyond the last band the price is 12 % away; a lot with no walk row or no crossing print keeps its stored exit.
- **Way back:** `tar -xf /box/offload-srv-2026-12-28/tk1125-site-feed2.tar -C /data/pages/ml` (index, wasm, `data/runs/wk-v1..v4` as they were). `sitecount.wasm` md5 7b6c25c61ed0b0c8c84d547d1df8adf6.

## Live since 29.12: the 6 ms road (executor)

Owner: «Да под реальнуб задержку». The page at http://5.231.25.224:8090/ counts versions 1 - 4 with a road of 6 ms (the exchange's message of the print about 3.3 ms + the order's own 3 ms), sending and exits, in place of 4 ms; months 1 February - 25 December. The page says it in the book's hint: «дорога 6 мс: новость о принте ~3,3 + заявка 3» (the only place that named 4 ms). Page file otherwise unchanged; `sitecount.wasm` unchanged (md5 7b6c25c61ed0b0c8c84d547d1df8adf6). Scripts: `tools/p42/tk1125/site-6ms/`, `alpha-look assembly --site-flight 6`.

Version 4, a third (all months | March | December | fixed 500 $, all months), share 10 %, 1x, ceiling 1 000 $ — **$ / largest fall $ / risk-reward**:

| version 4 | opening view | March | December | fixed 500 $ |
|---|---|---|---|---|
| 4 ms (before) | 13 894 / 343 / 1.44 | 473 / 43 / 1.64 | 104 / 62 / 1.18 | 6 017 / 85 / 1.72 |
| 6 ms (now) | **8 954 / 612 / 1.33** | 238 / 42 / 1.43 | 35 / 74 / 1.15 | **4 267 / 164 / 1.55** |

Fixed 500 $ at share 100 %: 7 574 / 49 / 1.99 -> 5 782 / 60 / 1.83. Trades of the opening view 2 713 -> 2 531; its largest fall is 26.08 - 14.09; `ROBOUSDT` of 4 September is 151 $ of it, sold into an empty book at 12 % under the best bid (our rule); at the print of that ms the fall is 498 $.

Versions 1 - 3, a half, opening view; fixed 500 $ (before -> now, $ / fall $ / risk-reward):

- **1:** 6 477 / 400 / 1.36 -> 3 045 / 970 / 1.27; fixed 3 078 / 93 / 1.45 -> 1 923 / 215 / 1.39.
- **2:** 8 848 / 417 / 1.37 -> 4 819 / 817 / 1.28; fixed 3 932 / 99 / 1.48 -> 2 564 / 205 / 1.40.
- **3:** 12 416 / 561 / 1.29 -> 6 919 / 940 / 1.18; fixed 5 647 / 116 / 1.45 -> 3 720 / 250 / 1.33.

- **Gates:** the 4 ms cell of the same pass = the live site's lots on all four ranges, 0 different; the 6 ms version 4 of grid 0 = the stored 6 ms lots (February - July 3 382, 1 October - 18 December 1 424), 0 different; the page's counter = `alpha-look assembly --site` on 7 128 rows, 0 different; the staged page from Sofia: months 264 / 0, clicks 27 / 0, mixed 160 / 0.
- **Deviations.** (1) The pool of exits without a book is grid 0's alone (the page shows only it): at 4 ms this reads 13 885 $ against the four-grid 13 894 $. (2) `BABYUSDT`'s broken-book lot is out of the rows at 6 ms too (`fastturn/load.rs` takes 1.5 s either side). It poisoned the charge pool, which `price()` in `src/wickentry/book/recheck.rs` builds without a filter: at 6 ms cell 1504 leaves 11 ms after the fill, at the broken 0.9298 (at 4 ms after 5 ms, at 0.03625); fall 257 $ against 60 at share 100 %. Its row is dropped from the walk (`site-6ms/srv.sh`); the Rust is not changed. (3) Crossed sends the last pass did not know: February - July 6, August - September 4, October - 18 December 2, December 0. (4) With the complete crossed list the final February - July lots differ from the stored 6 ms ones by 1. (5) Decision В-396 puts the road at 7 ms; this page is at 6 ms, as ordered.
- **Disk:** `/` had 147 MB free for a 392 MB publish; 376 plain tick files of `data/book` (the oldest, over 1 MB) were gzipped in place, lossless (the page server answers the plain name from the `.gz`; list: srv `/tmp/tk1125-6ms/gzipped.txt`). 40 of the 376 have a newer plain copy beside the `.gz` (69 MB). Old staging dirs `/tmp/tk1125-site3` and `site4/{page,tgt,chk}` removed.
- **Way back:** `tar -xf /box/offload-srv-2026-12-28/tk1125-site-4ms.tar -C /data/pages/ml` (index, wasm, `data/runs/wk-v1..v4`).

## 29.12: the page back on 4 ms, months to 28.12 (live)

Steps, gates, the table fault found by the click test and the way back: `TK-1125/week-dec28.md`, section 5.

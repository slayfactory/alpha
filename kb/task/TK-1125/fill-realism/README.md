# TK-1125 fill realism: our lot against the market's traded $ that could have filled it — the four MACD books (OFF, OFF + stop 0.1 %, C2, C4)

Owner words (21.12.2026, layer http://5.231.25.224:8090/#trades/wk-macd-stop/0): «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

A MEASURE (measured, not a fix, not a trading conclusion): nothing is removed from a book. Code `src/wickentry/fillreal.rs` (`alpha-wickentry retune fill-real`), driver `tools/p42/tk1125/fill_realism.sh`, independent recount `tools/p42/tk1125/fill_realism_cross.py`.
Input: the lots of the MACD site dump `/data/tk1125/retune-site-macd/dump/fills.tsv` (cells 0 = `off`, 1001 = `stop`, 26 = `c2`, 52 = `c4`; phase 0; Oct 1 – Dec 18 2026), 17 657 lots, every lot 500 $ (net $ = 500 × net bps / 1e4 for all 17 657), 100 coins; the tick store `/data/p42-tk599/tick-store`. Every window was read (0 unread). Wall 26 s.

## Answer

- **LYNUSDT: yes for the biggest win, partly for the biggest loss.** The biggest win (+173 $ in `off`, `stop`, `c4`, 17 Dec) was entered with 500 $ when the market traded **45 $** on our side at our price or better in that second and in the whole minute around it (all prints of the minute: 715 $); its exit sold 1 323 – 1 962 $ (all our lots of the position) into **0 $** in the second and 84 $ in the minute. In `c2` (+240 $): entry 500 $ vs 27 $ in the second (375 $ in the minute), exit 1 450 $ vs 0 $ in the second and in the minute. The biggest loss in `stop` (−45 $) is borderline: entry 1 000 $ vs 853 $ in the second (117 %), 19 % of the minute; in `off` (−103 $) entry 1 000 $ vs 77 $ in the second (150 % of the minute); in `c2` / `c4` (−65 $) entry 3 500 $ (7 lots on one print) vs 484 $ in the second (171 % of the minute).
- LYNUSDT across its lots: participation in the fill second over 100 % for 70 – 92 % of its lots (maker fills alone: 24 – 71 %); in the 1-min window over 100 % for 18 – 38 %. Traded $ per minute on its 12 trade days: **median 3 713 $** (p25 1 000 $), against our lot 500 $ and our median entry burst 1 000 $.
- **AKEUSDT: partly.** Its extremes were fillable: the biggest win (+81 $) entered 500 $ against 153 k$ in the second, exited 2 752 $ against 12.9 k$ (21 %); the biggest win and loss lots of the four books are at 7 – 50 % of the fill second, 0.2 – 3.2 % of the minute. But 25 – 29 % of its lots in `off` / `stop` are over 100 % in the fill second (maker fills alone 9 – 25 %), 0 – 4 % in the minute. Median traded $ per minute on its 22 trade days: **36 088 $**.
- **All lots** (the four books are alternatives; their sum double-counts the same market): over 100 % in the fill second 8 030 of 17 657, net 17 041 $; by the maker fills alone (the hard part) **2 049 lots, net +13 508 $**; in the 1-min window 543 lots, net 4 382 $. In `stop`, the owner's layer: 1 078 of 3 797 lots over 100 % (net 3 159 $), by maker fills alone **557 lots, net +6 915 $ = 71 % of the book's 9 800 $**; 1-min window 127 lots, net 2 200 $.
- The caveat that changes the reading of `c2` / `c4`: 57 – 59 % of their lots are over 100 % in the fill second, but almost all of it is the MACD exit, a **taker**: for a taker the prints show only the depth other sellers (buyers) consumed, never the depth that rested, so that share is an upper bound; by the maker fills alone it is 3 – 4 %.

## What is measured (each reading is ours)

- **Two fills per lot.** The entry: a maker limit at the level (a buy for a long); the engine fills it at the first print at or through the level, so the limit's touch and the fill are the same print. The exit: the opposite side; a maker limit at the live centre (`how` 0), a taker for 1 (target through at arrival), 3 (end of tape), 4 (the stop), 30 (MACD); `how` 21 (224 lots) is netted by an opposite fill of the same book and has no market exit of its own.
- **Market $** of a fill in a window = `price × quantity` of the prints in the window whose aggressor could trade against our order (our maker buy: a seller hit the bid, `is_buyer_maker`; our maker sell: a buyer lifted the ask; our taker buy / sell: the other buyers' / sellers' prints) **and** whose price is ours or better for us (buy ≤, sell ≥). The convention is confirmed by the data: the fill print itself matches in 99.4 – 99.6 % of the entries (0 matching $ in its millisecond: 15 / 15 / 17 / 29 entries of 4 006 / 3 797 / 4 935 / 4 919).
- **Ours $** = our fills of the same book, coin, side and role whose time is in the window and whose price is ours or deeper (buy ≤, sell ≥), the fill itself included: they can only be filled by the same prints (Hall's condition). Several rungs filled on one print count together (e.g. LYN `c2` −65 $: 7 lots = 3 500 $).
- **Participation** = ours / market (+inf when the market is 0); a lot's = the larger of its entry's and its exit's. **Maker fills alone** = the entry and a maker exit: for those the prints are the only way to fill, and the queue ahead of us is not counted, so > 100 % means the modelled fill did not happen in full. A taker exit's depth is not in the prints (an upper bound).
- **Windows**: `fill` = `[t, t + 1 s)` (the rung and the live centre are re-placed every second: the life of the order at that price after the touch); `ms` = the fill's own millisecond (in `lots.tsv` / `coins.tsv`); `1m` = `[t − 30 s, t + 30 s)`; `5m` = `[t − 150 s, t + 150 s)`. The 1m / 5m windows also hold prints from before our order existed: generous to us.
- **Minutes** («какой там объём»): on every day that holds an entry or an exit of the coin in any of the four books, the traded $ of each of its 1 440 clock minutes (all prints, both sides; a silent minute is 0).

## Tables (from `tables.md`)

Participation per coin, the fill second unless named; `maker` = by the maker fills alone.

| book | coin | lots | net $ | max win $ | max loss $ | fill: median | fill: max | fill > 100 % | > 25 % | > 10 % | fill > 100 % by maker fills | 1m: median | 1m > 100 % | 5m: median | 5m > 100 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| off | LYNUSDT | 113 | 1399 | 173 | -103 | 633.8 % | inf | 76.1 % | 88.5 % | 93.8 % | 70.8 % | 56.9 % | 38.1 % | 13.8 % | 25.7 % |
| stop | LYNUSDT | 108 | 918 | 173 | -45 | 275.5 % | inf | 70.4 % | 86.1 % | 94.4 % | 48.1 % | 11.6 % | 27.8 % | 4.8 % | 22.2 % |
| c2 | LYNUSDT | 151 | 442 | 240 | -65 | 1027 % | inf | 92.1 % | 97.4 % | 98.0 % | 23.8 % | 4.5 % | 17.9 % | 2.3 % | 13.2 % |
| c4 | LYNUSDT | 151 | 230 | 173 | -65 | 1044 % | inf | 84.8 % | 96.0 % | 98.0 % | 28.5 % | 4.5 % | 17.9 % | 2.3 % | 13.2 % |
| off | AKEUSDT | 189 | 199 | 81 | -116 | 41.1 % | 2483 % | 28.6 % | 58.2 % | 83.1 % | 25.4 % | 5.4 % | 4.2 % | 2.1 % | 2.1 % |
| stop | AKEUSDT | 181 | 426 | 81 | -25 | 30.9 % | 1399 % | 24.9 % | 58.0 % | 79.6 % | 8.8 % | 1.9 % | 0.0 % | 0.6 % | 0.0 % |
| c2 | AKEUSDT | 259 | -129 | 32 | -61 | 80.0 % | inf | 44.8 % | 78.4 % | 96.1 % | 1.2 % | 0.9 % | 0.0 % | 0.4 % | 0.0 % |
| c4 | AKEUSDT | 260 | -469 | 33 | -70 | 81.6 % | inf | 44.2 % | 73.5 % | 85.8 % | 1.2 % | 0.8 % | 0.0 % | 0.4 % | 0.0 % |

Per book: the lots over 100 % and their net $.

| book | lots | net $ | fill > 100 %: lots | their net $ | maker: lots | their net $ | 1m > 100 %: lots | their net $ | maker: lots | their net $ | 5m > 100 %: lots | their net $ | maker: lots | their net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| off | 4006 | 15338 | 1282 | 2743 | 1115 | 4852 | 296 | 614 | 259 | 1562 | 123 | 1193 | 121 | 1214 |
| stop | 3797 | 9800 | 1078 | 3159 | 557 | 6915 | 127 | 2200 | 120 | 2184 | 57 | 1701 | 57 | 1701 |
| c2 | 4935 | 5964 | 2885 | 6064 | 167 | 852 | 59 | 894 | 50 | 1019 | 39 | 890 | 35 | 1013 |
| c4 | 4919 | 5608 | 2785 | 5075 | 210 | 889 | 61 | 674 | 52 | 799 | 41 | 673 | 37 | 797 |

In `stop` the lots over 100 % by maker fills carry +6 915 $; the further 521 lots over 100 % only through their taker exit carry −3 756 $ (447 of them the stop, −3 818 $; 53 `how` 1, +153 $; 21 end of tape, −91 $): a stop in a thin second is a loss the prints show no depth for at that price either.

The biggest win and loss lot of LYN / AKE in each book (our $ in the fill second = all our lots on the same print; market = our side, our price or better), the per-book coin tables (the 15 coins with the largest |net| after LYN and AKE) and the minutes: `tables.md`.

| coin | lots (4 books) | trade days | median $ / min | p25 | p75 | mean | minutes with no print | our lot $ | our median entry $ in the fill second |
|---|---|---|---|---|---|---|---|---|---|
| LYNUSDT | 523 | 12 | 3713 | 1000 | 11912 | 16293 | 5.7 % | 500 | 1000 |
| AKEUSDT | 889 | 22 | 36088 | 18268 | 85267 | 117498 | 0.1 % | 500 | 1000 |

## Independent recount (a second way)

`fill_realism_cross.py`: 22 lots fixed before the comparison (LYNUSDT the max-win and the max-loss lot of every book, AKEUSDT the same in `stop` and `off`, 10 lots of other coins, seed 1125; lots with an end-of-tape exit, `how` 3, left out, so `off`'s LYN loss lot is −56 $, not −103 $), every window of the entry and the exit (176 values). Market $ from the **raw Binance USD-M aggTrades** daily zips of the 14 coin-days (downloaded fresh from data.binance.vision; the srv copies under `/data/aggtrades` are hollow), summed in plain Python; ours $ recounted from `fills.tsv`, not from the Rust output. **Worst relative difference against `lots.tsv`: 4.2e-10** (the 10-digit print of the Rust tables) over all 176 values: `crosscheck.tsv`.

## Not checked

- The queue ahead of our order at the same price (it only makes the maker participation larger); the resting depth for a taker exit (not in the prints); the price impact of our own fill on the next prints.
- Whether a partial fill would change the money of the lot (no fix was asked).

## Files

`coins.tsv` (per book and coin, every window: median, max, shares over 100 / 25 / 10 %, lots and net $ over 100 %, by maker fills too), `minutes.tsv` (per coin), `tables.md`, `summary.json`, `crosscheck.tsv`, `lots-lyn-ake.tsv` (every LYN / AKE lot, every window). Every lot of the four books: `/data/tk1125/fill-realism/out/lots.tsv` on srv (9.9 MB, not in git).

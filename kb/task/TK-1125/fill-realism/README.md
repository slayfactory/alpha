# TK-1125 fill realism: our lot against the market's traded $ that could have filled it — the four MACD books (OFF, OFF + stop 0.1 %, C2, C4)

Owner words (21.12.2026, layer http://5.231.25.224:8090/#trades/wk-macd-stop/0): «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще» · «почему по ликвидности ниче не убрано? какая логика ликвидности?» · «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин».

A MEASURE (measured, not a fix, not a trading conclusion): nothing is removed from a book. Code `src/wickentry/fillreal.rs` (`alpha-wickentry retune fill-real`), driver `tools/p42/tk1125/fill_realism.sh`, independent recount `tools/p42/tk1125/fill_realism_cross.py`. This version is the FIX after the critic record `docs/research/reviews/tk1125-critic-2026-12-21-fill-realism.md` (F1 – F5); the first pass's cross-book sum and its «upper bound» wording are withdrawn.
Input: the lots of the MACD site dump `/data/tk1125/retune-site-macd/dump/fills.tsv` (cells 0 = `off`, 1001 = `stop`, 26 = `c2`, 52 = `c4`; phase 0; Oct 1 – Dec 18 2026), 17 657 lots, 35 090 fills, every lot 500 $ (net $ = 500 × net bps / 1e4 for all 17 657), 100 coins; the tick store `/data/p42-tk599/tick-store`. Every window was read (0 unread lots). Binary `alpha-wickentry.73644c22` (head code of the branch), wall 41 s.

## Answer (every number per book: the four books are alternatives, there is no sum over them)

- **LYNUSDT: the biggest win is not fillable; the biggest losses are mostly not fillable either.** The biggest win (+173 $ in `off`, `stop`, `c4`, 17 Dec) entered 500 $ against **45 $** traded on our side at our price or better in the fill second and in the whole minute (all prints of the minute: 715 $); its exit (maker) sold 1 323 – 1 962 $ (all our lots of the position) into **0 $** in the second and 84 $ in the minute. `c2` +240 $: entry 500 $ vs 27 $ in the second (375 $ in the minute); exit (MACD, taker) 1 450 $ vs 0 $ in the second and the minute. The biggest losses: `off` −103 $ is an end-of-tape mark (a mark at the last print, not a fill; its entry 1 000 $ vs 77 $ in the second); `stop` −45 $ (the stop) is borderline: entry 1 000 $ vs 853 $ in the second (117 %), 19 % of the minute; `c2` / `c4` −65 $: entry 3 500 $ (7 lots on one print) vs 484 $ in the second, exit 3 806 $ vs 30 $; over 100 % in the minute too (171 %).
- LYNUSDT across its lots: participation in the fill second over 100 % for 70 – 92 % of its lots (by maker fills alone: 24 – 71 %); in the 1-min window over 100 % for 18 – 38 %. Traded $ per minute on its 12 trade days: **median 3 713 $** (p25 1 000 $), against our lot 500 $ and our median entry burst 1 000 $.
- **AKEUSDT: fillable at the extremes, thin in part.** The biggest win (+81 $) entered 500 $ against 153 k$ in the second, exited 2 752 $ against 12.9 k$ (21 %); every biggest win and loss lot of the four books is at 7 – 50 % of the fill second and 0.2 – 3.2 % of the minute (the `off` loss −116 $ is an end-of-tape mark). 25 – 45 % of its lots are over 100 % in the fill second (`off` 28.6 %, `stop` 24.9 %, `c2` 44.8 %, `c4` 44.2 %), by maker fills alone 25 / 9 / 1 / 1 %; in the minute 0 – 4 %. Median traded $ per minute on its 22 trade days: **36 088 $**.
- **Per book, the lots over 100 % of the market $ in the fill second** (`maker` = by the entry and a maker exit alone, the part that only prints can fill; `valid` = the entry, a maker exit and a taker exit whose print could trade; `all` also counts a taker exit priced at the other side's print, whose depth at that price is 0 by construction). Share = their net / the book's net.

| book | lots | book net $ | maker: lots | their net $ | share | valid: lots | their net $ | share | all: lots | their net $ | share |
|---|---|---|---|---|---|---|---|---|---|---|---|
| off | 4006 | 15 338 | 1115 | +4 852 | 31.6 % | 1191 | 3 692 | 24.1 % | 1282 | 2 743 | 17.9 % |
| stop | 3797 | 9 800 | 557 | +6 915 | 70.6 % | 1050 | 3 086 | 31.5 % | 1078 | 3 159 | 32.2 % |
| c2 | 4935 | 5 964 | 167 | +852 | 14.3 % | 1408 | 3 034 | 50.9 % | 2885 | 6 064 | 101.7 % |
| c4 | 4919 | 5 608 | 210 | +889 | 15.9 % | 1333 | 2 816 | 50.2 % | 2785 | 5 075 | 90.5 % |

  In the 1-min window, lots over 100 % and their net $ (maker / valid / all): `off` 259 / +1 562 (10.2 %), 273 / 840, 296 / 614; `stop` 120 / +2 184 (22.3 %), 121 / 2 161, 127 / 2 200 (22.4 %); `c2` 50 / +1 019 (17.1 %), 59 / 894, 59 / 894 (15.0 %); `c4` 52 / +799 (14.2 %), 61 / 674, 61 / 674 (12.0 %). `tables.md` has the same for every book (5 min: `coins.tsv`).
- **End-of-tape marks** (`how` 3: the lot is closed at the last print of the tape, not by a fill): `off` 150 lots, −3 764 $ (the lot is booked at a mark that no order filled; LYN −103 $ is one of them); `stop` 21 lots, −91 $; `c2` / `c4` 0.
- **The net scaled to the fillable share** (model, our reading: `min(1, 1 / participation)` of the lot's larger participation, the maker fills alone — the entry and a maker exit — linear; the unfilled part is not valued; a taker exit is not scaled, it walks the book and a scaled stop would hide losses), measured net beside it, fill second / 1 min:

| book | coin | lots | measured net $ | scaled, fill s (model) | scaled, 1 min (model) |
|---|---|---|---|---|---|
| off | LYNUSDT | 113 | +1 399 | +225 | +221 |
| stop | LYNUSDT | 108 | +918 | −288 | −8 |
| c2 | LYNUSDT | 151 | +442 | −151 | −207 |
| c4 | LYNUSDT | 151 | +230 | −216 | −370 |
| off | AKEUSDT | 189 | +199 | +180 | +227 |
| stop | AKEUSDT | 181 | +426 | +300 | +426 |
| c2 | AKEUSDT | 259 | −129 | −127 | −129 |
| c4 | AKEUSDT | 260 | −469 | −465 | −469 |
| off | all coins | 4006 | +15 338 | +12 306 | +14 250 |
| stop | all coins | 3797 | +9 800 | +5 027 | +8 409 |
| c2 | all coins | 4935 | +5 964 | +5 193 | +5 206 |
| c4 | all coins | 4919 | +5 608 | +4 878 | +4 891 |

  LYN's measured plus is gone once its lots are scaled to the fillable share (in `stop`, `c2`, `c4` it turns negative); AKE's is mostly kept (its extremes were fillable). The book-wide figures lose 20 % (`off`, fill second), 49 % (`stop`, fill second), 13 % (`c2`) and 13 % (`c4`) — the `stop` book's net is the most exposed to thin maker fills (557 lots, +6 915 $).
- **By month of the entry (UTC; counts and sums; `months.tsv`, `tables.md`)** — LYN: `off` Oct 31 lots +311 $ (scaled +277), Nov 24 lots −387 (−95), Dec 58 lots +1 475 (scaled **+42**; 57 of its 58 lots are over 100 % by maker fills, +1 461 $); `stop` Oct 27 +165 (+130), Nov 24 −201 (−201), Dec 57 +954 (scaled **−217**; 48 lots over 100 %, +1 061 $); `c2` Dec 61 lots +590 (scaled −4); `c4` Dec 61 lots +335 (scaled −77). AKE has no Dec lots (Oct 18 – 23 lots, Nov 163 – 237): `off` Oct −341 / Nov +541, `stop` Oct −164 / Nov +590. LYN's whole plus is its December.

## What is measured (each reading is ours)

- **Two fills per lot.** The entry: a maker limit at the level (a buy for a long); the engine fills a resting order on the first print at or through its price. The exit: the opposite side; a maker limit at the live centre (`how` 0), a taker for 1 (target through at arrival), 3 (end of tape, a mark), 4 (the stop), 30 (MACD); `how` 21 (224 lots) is netted by an opposite fill of the same book and has no market exit of its own.
- **Market $** of a fill in a window = `price × quantity` of the prints in the window **on the side the order uses** and at our price or better for us (buy ≤, sell ≥). A **maker fill** (a resting order): the aggressor side that fills a resting order — our maker buy is filled by a sell hitting the bid (`is_buyer_maker`), our maker sell by a buy lifting the ask. A **taker exit** consumes depth: the volume on the side it consumes — our taker buy takes the asks, whose depth the other buyers' prints consumed; our taker sell takes the bids, the other sellers' prints. A taker's market $ is therefore the depth the other takers took at that price, and the depth that rested and was never hit is not in the prints.
- **The print that filled the fill (the critic's F1 – F2).** The engine fills a resting order, and the MACD exit, on a print of either aggressor side at the order's price (`macd.rs`: «a print of either side fills the exit»), so the fill print can be one that could not trade against our order. Per fill, in its own millisecond: `valid` = a print of an aggressor that could trade, at our price or through it for a resting order and at exactly our price for a taker exit; `other` = such prints are there, all of the other aggressor (a taker exit so priced sits at the other side's quote; a resting order so filled had to wait for a valid print); `none` = no such print. Measured, per book (`tables.md`, `fillprint.tsv`): taker MACD exits priced at the other side's print (`other`): `c2` 2 645 of 4 927, `c4` 2 421 of 4 491; `off` `how` 1 51 of 107; `stop` `how` 1 77 of 168; end of tape (a mark) `off` 90 of 150; stop exits (`how` 4) 0 of 2 006. Entries with 0 matching $ in their own millisecond: `off` 15, `stop` 15, `c2` 17, `c4` 29; maker exits `off` 22, `stop` 14, `c4` 6. LYN entries `other`: 5 – 6 per book; LYN maker exits `off` 6 of 105, `stop` 2 of 46, `c4` 3 of 13. `part_valid` in `liquidity-lots.tsv` = the participation by the fills whose print could trade (a taker exit priced at the other side has its depth at that price unmeasured, not counted as 0).
- **Ours $** = our fills of the same book, coin, side and role (maker / taker) whose time is in the window and whose price is ours or deeper (buy ≤, sell ≥), the fill itself included: the same prints are the only way to fill them (Hall's condition). Several rungs filled on one print count together (e.g. LYN `c2` −65 $: 7 lots = 3 500 $).
- **Participation** = ours / market (+inf when the market $ is 0); a lot's = the larger of its entry's and its exit's (the entry's alone for a netted exit). **By maker fills alone** = the entry and a maker exit: only the prints fill them, the queue ahead of us is not counted, so > 100 % means the modelled fill did not happen in full.
- **Windows**: `fill` = `[t, t + 1 s)` (the rung and the live centre are re-placed every second: the life of the order at that price after the touch); `ms` = the fill's own millisecond (`lots.tsv`, `coins.tsv`); `1m` = `[t − 30 s, t + 30 s)`; `5m` = `[t − 150 s, t + 150 s)`.
- **Minutes** («какой там объём»): on every day that holds an entry or an exit of the coin in any of the four books, the traded $ of each of its 1 440 clock minutes (all prints, both sides; a silent minute is 0).
- **The liquidity bar is the turbo-critic's job, not this pass's.** The engine's liquidity logic is labels only (`src/wickentry/liquidity.rs`, В-352: «never used to remove one»); nothing in any book was removed by it, and this pass removes nothing either. `liquidity-lots.tsv` is the input for the redesign (every lot, see Files).

## Direction of the bias that is left (stated; none removed)

«Flatters the book» = the measured participation is lower than the real one (the lot looks more fillable than it was); «hurts the book» = the measured participation is higher than the real one.

- **Flatters the book, maker fills (the part that only prints can fill):** the queue ahead of our resting order at its price is not counted; our own price impact on the next prints is not counted; the engine fills a resting order on an `other` print while the measure counts only prints that could trade (the fill shows 0 matching $ in its own millisecond: entries `off` 15, `stop` 15, `c2` 17, `c4` 29); the 1 m / 5 m windows hold prints from before our order existed (the market $ is larger than the one the order could use).
- **Hurts the book, taker exits:** the depth of a taker exit is only what other takers consumed at our price or better (the resting depth that was never hit is not in the prints, and a real taker also takes worse levels), so its participation is overstated. A taker exit whose fill print is `other` has 0 matching $ by construction: its depth at the real price is unmeasured, not 0 (`part_valid` leaves it out).
- **Flatters the book, in $:** a taker exit whose fill print is `other` is priced better than a real fill by the spread (`c2` 2 645, `c4` 2 421 exits). The money of the book is overstated by that spread; not measured in $.
- **The scaled net** values the unfilled part of a maker fill at 0: a part that a later print would fill is not counted (hurts the book); a taker exit is not scaled (neutral by choice).
- The directions are not netted: no number here is «the» fillable profit. Read the per-book shares by maker fills as the hard core, and every other figure as stated above.

## Independent recount (a second way)

`fill_realism_cross.py`: 22 lots fixed before the comparison (LYNUSDT the max-win and the max-loss lot of every book, AKEUSDT the same in `stop` and `off`, 10 lots of other coins, seed 1125; lots with an end-of-tape exit (`how` 3) left out, so `off`'s LYN loss lot is −56 $, not −103 $), every window of the entry and the exit (176 values), plus the class of the fill print and the fillable share (88 values). Market $ from the **raw Binance USD-M aggTrades** daily zips of the coin-days (downloaded from data.binance.vision; the srv copies under `/data/aggtrades` are hollow), summed in plain Python; ours $ recounted from `fills.tsv`, not from the Rust output. Result on the final binary: **worst relative difference against `lots.tsv`: 4.204e-10** over all 176 window values (the 10-digit print of the Rust tables; `crosscheck.tsv`), and the class of the fill print and the fillable share: **88 of 88 equal** (0 differ; `crosscheck-fp.tsv`).

## Not checked

- The queue ahead of our order at the same price; the resting depth for a taker exit (not in the prints); the price impact of our own fill on the next prints.
- Whether a partial fill would change the money of the lot beyond the linear model.
- The bar itself (which coin-day is thin enough to ban): not decided here, the turbo-critic's task on `liquidity-lots.tsv`.

## Files

`liquidity-lots.tsv` (every lot of every book and coin, 17 657 rows: book, coin, entry ts, side, lot $, maker / taker roles, ours / market $ and participation at entry and exit in 1 s and 1 min, the lot's participation in each window, by maker fills, by valid fills, the fillable share (model), net $, the class of the entry's and the exit's print, the prior UTC day's traded $ and $ / min); `coins.tsv` (per book and coin, every window: median, max, shares over 100 / 25 / 10 %, lots and net $ over 100 %, by maker and valid fills too, the scaled net); `fillprint.tsv` (per book, coin and kind of fill); `months.tsv` (per book, coin and month); `minutes.tsv` (per coin); `tables.md`; `summary.json`; `crosscheck.tsv`, `crosscheck-fp.tsv`; `lots-lyn-ake.tsv` (every LYN / AKE lot, every window). Every lot of the four books with every window: `/data/tk1125/fill-realism/out/lots.tsv` on srv (11 MB, not in git).

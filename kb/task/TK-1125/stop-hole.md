# The price of a stop by time: the gate (PS-1512 part A, H-506), 23.12.2026

Days 1 Oct - 18 Dec 2026 (seen), corrected base, cell 1504, every contract, LYNUSDT out, four grids (sum / 4), 4 ms. No engine run.
**The word: «no hole» for an order that arrives in 4 ms; no rule is run, the first book's row stays a row.** The protocol asks for both rows; the second row is «the own-side print from the arrival on», the print itself, and it is under zero at every delay to 100 ms (the best -151 $ [-499..164]). The first book alone clears the bar at 100 ms (+334 $ [56..715] of 681 stops a grid, 671.5 of them known).
The reading was fixed by the letter of PS-1512 and of the critic's Text 2 after the numbers were seen: the executor saw that with the book cut at that print (`cap`) in its place the word would turn (+519 $ [251..879]), and asked. That row stays a row. It does not reopen the rule either way: +150 ms was read before on these days (+297 $ [11..703], the critic's record § on the delay), and what it earns is a wait in minus (`В-363` item 2).

## What ran
- `book stophole` (`src/wickentry/book/stophole.rs`, commit `4ec3e27a4`, srv binary md5 `6654b5ec`; glue `tools/p42/tk1125/stop-hole/run.sh`).
- 5 084 lots: 2 724 stops, 2 360 MACD exits, none without a firing print (rebuilt from the tape: the engine's fill from it is the stored exit time).
- Rows: **first** (base) = first book stamped at or after arrival + d, whole size walked. **print** (second) = price of the first print of our side at or after arrival + d, no size walked (my reading of «the own-side print»). Side rows in `curve.tsv`: `before` (last book at or before), `cap` (first book, levels beyond that print gone).
- Outputs srv `/data/tk1125/stop-hole/out/` (`moments.tsv`, `prices.tsv` with the best price and the $ to 0.1 / 0.2 / 0.4 % beyond the stop); tables in `stop-hole/`.

## Gate
5 084 of 5 084 lots: at the stored walk's moment the `before` price equals the stored price before the cap (`old_px`). No difference to name.

## The word: all stops, $ against the same row's arrival, 3-day blocks, 4 000 draws, 95 %
| d, ms | first (base) | print (second row) |
|---|---|---|
| 10 | -66 [-240..56] | -369 [-682..-108] |
| 25 | -51 [-273..102] | -398 [-748..-107] |
| 50 | +30 [-132..187] | -416 [-812..-111] |
| 100 | **+334 [56..715]** | **-151 [-499..164]** |

2 686 stops known in every row and delay; unknown 38 of 2 724 (1.4 %: 11 frozen, 23 no book at the walk; 15 frozen at 5 s).

## Without a word (stops, first row unless said)
| d, ms | first $ [band] | worse than arrival % | sum of the worst 5 % of stops $ | print $ | before $ |
|---|---|---|---|---|---|
| 250 | +620 [253..1119] | 38.1 | -366 | +103 | -2 715 |
| 500 | +671 [199..1336] | 38.2 | -443 | +166 | -2 627 |
| 1 000 | +816 [126..1865] | 41.3 | -499 | +154 | -2 521 |
| 2 000 | +947 [267..1921] | 39.6 | -658 | +298 | -2 353 |
| 5 000 | +1 132 [436..1987] | 38.4 | -859 | +425 | -2 200 |

- Quartiles of one stop's $, first row: 10 ms 0 / 0 / 0, worst 5 % line -1.88; 100 ms -0.80 / +0.27 / +1.66, line -5.01; 1 s -1.74 / +0.72 / +4.30, line -10.41.
- Parts at 100 ms, first / print: long +132 / +25; short +202 / -176; fine step +108 / -109; coarse +227 / -42; within 10 ms of the fill (769) +191 / -146; later (1 917) +143 / -5. Bands in `curve.tsv`.
- At 100 ms: worse than at the arrival 40.5 % (first), 44.2 % (print).
- Against the stop level at the arrival: first -148 $, print +949 $ (the print is a price with no size).
- MACD exits (2 345), first / print: 100 ms +22 [4..41] / +26 [11..42]; 1 s -1 / -25; 5 s -129 / -152. Those in plus (2 315): +21 / +24 at 100 ms.
- Depth to the bound, stops, first book at arrival: $ within 0.1 / 0.2 / 0.4 % beyond the stop, median 140 / 545 / 2 184; at least our size in 47 / 54 / 64 % of stops; nothing in 43 / 35 / 27 % (the price is already past). At 100 ms: 564 / 1 318 / 3 194.
- The `before` row loses at every delay: its book at the arrival is older than the order (likely before the blow's last messages), no price one gets.

## Not checked
- **Why the two rows part (the verifier, `docs/research/reviews/tk1125-verifier-2026-12-23-stop-hole.md` item 3):** the first book is stamped 13 ms after the arrival at the median, and in that gap our side's price falls 298 $ more [88..535]; the book's base is already the bottom. The price runs on for about 10 ms after the arrival and gives about as much back by 100 ms. First less print at 100 ms = +485 $ [202..787].
- No size is taken out of a later book; prints at the arrival's millisecond count; the deposit's busy time is not counted.
- No run on other cells or days.

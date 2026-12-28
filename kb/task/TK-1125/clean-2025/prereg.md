One reading of 29 June - 11 December 2025, TK-1125: frozen sets and marks. Full page: `kb/task/TK-1125/clean-2025.md` @ e63a7d754; `spec-v9.md` and `post-only.md` @ the same commit. The commits and md5 of the engine and the reader, the gate (February - July 2 118 / 4 608 / 4 687 / 3 853 / 4 630 $ for sets 1 - 5) and the dry run of 1 - 7 October 2026 are pushed before the first file of the 2025 store is opened (md5: `tools/p42/tk1125/clean-2025/pins.md5`). No print, book, bar or price of these days was read before this section.

**Days.** 29 June - 11 December 2025 count (166 days); 28 June only warms books, bars and price steps. Every window is read 1 860 s past its end and no file after 11 December exists, so no blow in the last 31 minutes of 11 December is listed. One pass at 4 ms, sealed, pushed and read; the pass at 8 ms runs only if A is kept, with nothing changed.

**10 - 11 October 2025.** The market-wide liquidation of the evening of 10 October 2025 (UTC) is public knowledge and lies inside these days; nothing of it was looked up. Its lots stay in every set, column, fall and mark. Every mark is also printed with the lots filled on 10 and 11 October UTC left out and the deposit dealt again. A keep must hold both ways; a drop or a «too few to say» is read with them in. No other day, hour or coin is taken out of any number that decides.

**Health first.** Before any $, fall or risk / reward is printed, these counts are printed by month and pushed, beside February - July / August - September / October - December 2026: sticks a grid a day (44.0 / 53.9 / 46.1); share of the orders filled, live and near limit (40.6, 44.0 / 42.1, 47.1 / 38.9, 40.6 %); share of the lots that are on the list (36 - 37 / 38 - 39 / 32 - 33 %); share of the sends with no picture of the book (2.4 / 0.13 / 0.12 %); share of the exits without a book (0.5 - 0.6 / 0 - 0.06 / 0.12 %); share of list lots whose book is under the border, and the mean size factor; still-coin lots with fewer than 240 minute closes; lots on a contract's first 7 days in the store; lots refused by the full deposit; lots with no exit. A technical fault is only one of: a fill at or before its order's arrival; a price step that is not the day before's where the day before is held; a day without a stick; an exit without a print on a contract that still trades; of the sends whose own vendor hour is held, more than 5 in 100 with no picture of the book (month by month; an hour the vendor has no file of is the vendor's gap and does not count: form fixed from names and counts of hours, before the run). It is repaired and the pass repeated before the $ are opened. Any other odd count is the market: named, and the $ are opened. After the $ are opened there is no second pass for any reason.

**Common.** The rules of `spec-v9.md` with the post-only order of H-621, `bx=4` with the crossed list (the list is made from the first pass's own sends; a third pass only if the second adds more than a tenth of list 1; sends new in the last pass rest). The contracts: the 557 crypto names of the archive in these days (`new-days/coverage.sh`, its `symbols-list.txt`), the delisted ones included, as `new-days/srv.sh` does; the store's other 4 names, `LYNUSDT` among them, are not read. List: price step / our price < 0.0001 (step = the day before's; coarsest {1,2,5}x10^k, at most a tenth of the day's first print, with >= 80 % of prints on it). Blow 5 % against the last print >= 1 000 ms old, one a coin and side in 60 s. Extreme = the furthest print; 2 % back. One post-only limit, refused only if the other side's best quote crosses or equals, sent again at once if the bounce was already seen; filled by a print beyond by more than half a step with the taker against us. Size min(500, 5 / (s + 0.00049)) $, not over the takers' $ at our price or past it in [fill, fill + 1 000 ms). Stop s = a quarter of the blow, in [0.3 %, 5 %], sent no earlier than the fill's news. Exit MACD 12/104/42 on 0.25 s bars (warmed 1 040 s), book walk for our size; no book = our side's print, 2 steps worse, less the mean of the worst quarter of the walk's gaps in the coin's volume band; the gaps are those of this pass's own walked lots of cell 1504 at 4 ms, for the 8 ms sets too; a band with no walked lot takes all bands together. Order life MACD 6/52/21. 500 $ a grid, 4 grids (125 / 187 / 0 / 62 ms), $ and fall = mean of four, 10 lots a side, one a price, no reinvestment. Fees maker 0.014 %, taker 0.035 %; funding not read.

**Sets.**

| set | 1 live | 2 version 4 | 3 v4, limit 0.25 % better | 4 autumn's choice | 5 v4, third at 1.5 R |
|---|---|---|---|---|---|
| limit | at the extreme | 0.05 % short of it, rounded to the extreme | as 2 | at the extreme | as 2 |
| long on a coin off the list | no | 240 min range before the stick's minute < 10 % | as 2 | 480 min, < 15 % | as 2 |
| 1 s of life, list lots | no | yes | yes | no | yes |
| size x min(1, book $ extreme..stop / border), list lots; border 35 425 $ long, 50 067 $ short | no | yes | yes | no | yes |
| stop's sale | market | limit at the stop, 100 ms, then market | limit 0.25 % better, 100 ms | limit 1 % better, 100 ms | as 2 |
| early take, long, list lots | none | a third at 2.5 % | as 2 | none | a third at 1.5 R |
| early take, short, list lots | none | a third at 2.5 % | as 2 | the whole lot at 1.5 R | a third at 1.5 R |

The stop's limit: level = the stop's price moved by the set's offset, arrives trigger + flight, waits 100 ms, fills a whole step past on takers' coins at the maker fee, the rest to market; the limit takes at its arrival only if both the exit's own print and the price the stored sale is charged at (the book's) are at the limit or better for us, and then the stored sale stands; otherwise it rests by this fill rule. The early take: limit rounded away to the step, standing from fill + 2 flights, filled a whole step past by the other side's takers, strictly before the stored exit; R = s.

**Columns beside the sets:** 2n (set 2 without the still coin), 6 (limit 0.25 % better and third at 1.5 R), 7 (2n with the limit 0.25 % better), 8 (2n with the third at 1.5 R), 9 (2n with both), and F = set 2 with both borders doubled, for every lot, the still coin's longs included.

**Print for every set and column:** $ and % of 500 $, largest fall $ and %, risk / reward, longest losing run, lots, lots without a book, the one-in-twenty bad case (the largest fall one draw in twenty exceeds, 4 000 draws of 3-day blocks); by month, long / short, list / still.

**Empty book, applied by code to all alike.** A sale charged at more than twice or less than half the lot's own exit print (`p_out`; for the sale 100 ms later the last print of an earlier ms) is a sale into an empty book: the price is real, ours is not known. The lot STAYS in every set and column and is charged its worst: the whole lot's size (isolated margin at 1x: a lot cannot lose more than itself); a sale that would be better than the exit print by that much is charged at the exit print. Each such lot is listed. Every mark is also printed with these lots at their exit print; a mark that changes between the two is «too few to say».

**Open lots:** a lot with no exit is sold at its contract's last print before 12 December 00:00 UTC, taker fee, and frees its $ at that print's ms (a contract taken off the exchange does not hold the deposit); listed.

**No book at the send.** Such an order is not refused and, in version 4 only, is not shrunk, so absent books favour version 4 over live. Mark A is also printed with every lot whose send had no picture of the book left out of both sets; a keep must hold both ways. A - E are also printed for 1 October - 11 December alone, with no mark of their own.

**Marks** (4 ms; thresholds compared unrounded; order A, B, C, D, F, E; between keep and drop = too few to say: nothing changes and these days are not read again for it). A and F against set 2 as frozen. B, C, D are steps: M0 = set 2; B: M0 against M0 without the still coin, M1 = the kept one (M0 on too few); C: M1 with the limit 0.25 % better against M1, M2 = the kept one; D: M2 with the third at 1.5 R against M2.

| mark | keep | drop |
|---|---|---|
| A: version 4 - live | version 4's own $ >= +820, $ difference >= +450, fall not above live's, risk / reward not below | version 4's own $ <= 0, or $ difference <= 0, or fall above live's by > 4 points with risk / reward below |
| B: still coin, with - without | $ >= +390 and fall not larger by > 4 points | $ <= 0 |
| C: limit 0.25 % better | $ >= +50 and fall not larger | $ <= 0 |
| D: third at 1.5 R | risk / reward higher, fall not larger, $ not lower by > 40 | risk / reward lower and fall larger |
| F: border x 2 | largest fall and bad case not above set 2's, risk / reward not below, $ x (set 2's bad case / F's) not below set 2's $ | any one fails |
| E: autumn's choice - live | $ >= +450 | $ <= 0 |

(+820 $ = one half-width of version 4's own $ in the draws, 825.) **What follows.** A kept: the robot is written to version 4. A dropped: version 4 is a hypothesis again, live stays the ruler. A too few: nothing is built on this reading, both stay as they are. If A is not kept, B, C, D and F are printed and change nothing. If A is kept, the version the steps B, C, D lead to, with both borders doubled if F is kept, is printed as a column too (seven more: each of the other versions with F's border) and must itself meet A's four conditions against live; if it does not, the robot is written to set 2 as frozen. E adopts nothing. No set, column, month, side or part of a set is adopted by any other route.

By the widths a zero effect passes C in about 1 of 80 draws and D in 1 of 3 - 4, and a true C is missed in 4 of 10; a kept D is said as "not worse", not as "better". F has no width: a kept F is said as "two ranges of three".

Fall points are % of 500 $. At 8 ms: a lever kept at 4 ms whose $ difference is <= 0 at 8 ms is kept «at 4 ms» only.

**Said, not a mark:** $ under set 2's column; version 4's fall over 20 % of 500 $; its risk / reward under 1.6; longest losing run over 12; the ten worst lots the full deposit turned away, and version 4's fall with a deposit of 1 000 $ at the same sizes.

**Trials.** The sets and marks were chosen on February - July and October - 18 December 2026. This is their first reading on other days; the empty-book threshold and the order of marks were fixed before it. The line «a threshold is derived again only where its width moved by a tenth or more», which moves C from +60 to +50 $ and no other, was written on 28.12 after the widths under the repaired charge were known, on seen days.

## Drop basis

Left out: the store's 4 names outside the 557 crypto names (`LYNUSDT` among them); contracts with price step / our price >= 0.0001 from the list (their lots are read only as the still line's where the set has it); 28 June's lots; lots the 500 $ deposit refuses. Kept and charged: lots without a book and sales into an empty book (listed). Their counts are not known before the run and are printed by the pass.

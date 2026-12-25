Amends PS-1565, written 25.12.2026 after its first run (`t3/tk1125-mark-fade-trade` @ 74cbabd61) and the verifier's RETURN (`docs/research/reviews/tk1125-verifier-2026-12-25-mark-fade-trade.md`, `t3/tk1125-mark-fade-verify` @ 40c780773). Open half only, as before.

**Why.** The page said «by the book 4 ms after the touch». The run took the last book BEFORE the arrival. In a sweep that book is older than the sweep and prices a stop 0.52 % better than its own line; the same mistake was mended for the live strategy in PS-1488. The lots, sizes, stop lines, limits and moments of the way out are right (9 584 lots, 0 differ) and do not change.

**1. The price that carries every word of the page.** Every market order, in and out: our whole size walked through the first book whose time is at the order's arrival or later. No such book within 1 s: the mean of our size in prints of our side from the arrival on; counted, with the $ of these lots. No book is ever used that is older than the arrival.

**2. Beside it, rows without a word:** the book before with the levels the tape has passed taken away (`through_tape`); the first book after + 50 and + 100 ms (a slow exchange); the first print of our side; the old column, named «the book before, too good».

**3. Read again by that price:** the six cells with their bands and Holm; the paired choice; the stairs from step (b) on; the quiet seconds, also with the verifier's three harder controls (fine step alone; the push matched; coins with a 1 % row within 10 min, the push matched); the plain clock at the colour's middle; the rest of the coins; by month, side, largest coin and day.

**4. Beside the live strategy** one ruler for both sides: the live lots by the same price (`book walk --beyond-after`, the reading of 948.87 $), not the stored `net_usd`.

**5. The choice is not changed.** Named stays: the stop 1 push, O1. Another cell takes its place only by the page's own words. The $ of the deposit are limited as before; a limit is filled as before (first print strictly beyond, full size), and beside a row: only what printed beyond by the time the market order comes.

**6. Known while this is written, so nothing here is blind:** the named cell by this price from the verifier's own reader: +0.42 $ a lot [+0.16; +0.75], +673 $ on 1 620 lots, furthest fall -208 $; all six by the tape's cut +0.47 to +0.66 $; the daily mean over SD 0.85 for the named one and 0.91 for 2 pushes, O1. The gate of the rerun: his sum for the named cell, lot by lot, every lot off by over 0.02 % of the price listed with its cause.

**7. A test in the code:** a sweep passes the line while the book is stale; the price of the stop must not be better than the tape's last print.

**8. The number for new days:** «seen X, expected at most 0.8 X», X by this price.

Not here: a pause for a coin that keeps running (IRYSUSDT 23.10 19:18 - 24.10 01:29 UTC, 98 lots, -131 $) was seen on these lots; it gets a page of its own.

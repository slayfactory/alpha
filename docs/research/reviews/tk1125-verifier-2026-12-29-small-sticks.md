# TK-1125 verifier: the 3 - 5 % sticks beside version 4 (H-633), t3/tk1125-small-sticks @ 833741257

**LAND, with six texts.** No wrong number, no look-ahead, no broken gate.

Owner words: «ключевая задача — это убрать фиксированные 5%» · «нужна максимальная правдоподобность движка» · «меня интересует всегда просадка и риск ревард»

"A grid" = the four grids / 4. Seen days only, LYNUSDT out (0 lots of it in the tables). All counts are measured, backtest.

## 1. Look-ahead: none found

- **The blow is taken at the send of the order that filled.** On the fill the engine writes that send's own extreme (`blow.rs:flight_fill`, `(o.ext, o.price) = (s.ext, s.price)`), and `blow_pct` is |extreme / reference - 1| on all 47 332 stored lots of cell 8704. My rebuild from the prints gives the same extreme at the send.
- **20 ms.** The clock is fill less arrival of the send that filled, so a send after a refusal has its own (8 such lots in four grids). The sieve stands before the deal: a dropped lot holds no coin, side or money. In the engine it blocks nobody either: every filled order of the cell has its lot, none was refused for a lot still open.
- **Version 4's lots are the stored ones.** An S lot pushes one out only while it is open on the coin and side: 107 a grid on February - July (358 $), 55.25 on October - December (277 $). Two more there are pushed by the 500 $ (-10 $). One version-4 lot a grid enters in the place of a pushed one on February - July.

## 2. The recount: equal, lot by lot

My own deal of one 500 $ deposit a grid, from every candidate lot (dumped before the deal): the 11 180 and 3 339 dealt lots of SET are the same, the largest difference 0.00005 $.

| line, range | row | page: fall / R / $ | mine |
|---|---|---|---|
| 4 ms, February - July | version 4 | 10.1 / 1.96 / 4 608 | 10.12 / 1.957 / 4 607.77 |
| 4 ms, February - July | SET | 10.7 / 1.90 / 8 172 | 10.68 / 1.897 / 8 172.20 |
| 4 ms, October - December | version 4 | 9.5 / 2.12 / 1 477 | 9.47 / 2.123 / 1 476.59 |
| 4 ms, October - December | SET | 10.2 / 1.99 / 2 040 | 10.23 / 1.993 / 2 040.40 |
| 8 ms, October - December | version 4 | 8.1 / 1.86 / 830 | 8.06 / 1.861 / 829.63 |
| 8 ms, October - December | SET | 13.5 / 1.84 / 805 | 13.50 / 1.837 / 804.82 |

- Share of paired redraws, 1 000 of my own: **99.3 and 87.9 %** (page 99.6 and 87.0). $ per 1 $ of bad case: 83.6 against 140.1, 26.7 against 33.7 (page 84.9 / 140.1, 26.7 / 34.0). At 8 ms on October - December 1.2 % and 14.1 against 8.0 (page 1.1 %, 14.2 / 7.9).
- SET-half: 9.35 / 1.857 / 6 217 and 10.64 / 2.053 / 1 609, equal.
- The largest single grid's fall in SET is 11.7 and 10.9 %; the page's figure is the mean of four.

## 3. The fills: hold

**Not only 20: every S fill was built again from the raw prints** (own Rust, no crate of the project: blow, bounce, whole ms, send, 4 ms, refusal by the stored list, first ms after the arrival's with a print past our price and a taker who meets us, stop, colour exit).

| | stored | found | arrival ms equal | fill ms equal | engine's exit ms equal |
|---|---|---|---|---|---|
| October - December | 3 652 | 3 652 | 3 652 | 3 652 | 3 652 |
| February - July | 14 643 | 14 638 | 14 634 | 14 630 | 14 634 |

Four grids, every contract, before the list. The 5 not found are two sticks (GWEIUSDT, BOMEUSDT); mine has 3 sticks the engine has not (QUSDT: my price step of the day is ten times coarser, so the refusal list did not match; the other two not traced).

- **The arrival's own ms is not used.** It holds a print past our price on 559 and 922 of these lots a grid; none is filled by it, the shortest wait is 1 ms.
- **20 lots at random (seed 633, ten a range):** send, arrival, first print past our price 20 of 20. Exits: 12 by colour, each at or worse than our side's prints of that ms; 8 by the stop, of them 4 at the stop's own price as a maker with 13 - 304 prints back at it or better, 1 half and half (AIOUSDT, the second half at the market 108 ms later), 3 at the market no better than the print.
- **Exits without a book:** 28 lots a grid on February - July (86 $), 1 on October - December (-4 $).

## 4. The crossed list: one rule for 3 % and 5 %

- `bgrid/quote.rs:judge` sees a send's price, side and arrival, not its blow. The list is keyed by coin, ms, side and price, so version 4's old rows act on S only where it is the same send.
- **No picture of the book:** 1 of 6 957 S sends on October - December, 259 of 18 508 on February - July (each stick once). Of the lots in SET: 0 and 18 a grid (57 $ of 3 923). Where there is a picture, the raw one, without the prints after it, stands clear of our price for every lot in SET.
- The refusals found by the last pass (3 and 6 lines) touch no lot in SET at 4 ms.
- **What the page should say (text 1):** many S orders rest although the last print at their arrival was already past our price. The quote rule lets them; the print rule would not.

| S lots in SET | lots a grid | $ | R a lot |
|---|---|---|---|
| October - December, print already past | 174 of 418 | 187 of 831 | 0.23 |
| October - December, print clear | 244 | 643 | 0.63 |
| February - July, print already past | 170 of 1 417 | 211 of 3 923 | 0.27 |
| February - July, print clear | 1 247 | 3 706 | 0.88 |

Without those S lots SET still stands above version 4: 10.7 / 1.90 / 8 037 (paired share 99.5 %) and 10.5 / 2.09 / 1 944 (98.4 %). So the result does not rest on the quote rule. This is a check, not a rule: whether the print will be past is not known at the send.
- Most of the autumn's quick fills are of this kind: of the 307 S lots a grid filled 1 ms after the arrival 158 had the print already past.

## 5. Order of work, gate, merge

- Rule pushed 28.12 14:32:54 UTC (GitHub's own push log), engine lock 14:49:39, count 20:16, bar 20:18, first $ 20:29. The rule's text has not changed since; only `## Result` was added.
- GC 52384239159 and Quality 52384239163 are green on the head. `kb.py check`: 0 errors.
- Merge with master f82214dd4: the merged tree builds (with my dump of the candidate lots added), and its reader writes the branch's 4 ms tables and all lots again byte for byte. One conflict, the first line under «Next» of `kb/task/TK-1125.md`: keep both.
- The eight committed tables are byte for byte the srv run's; every number of the page I looked up is in them.
- Raw files: 3.87 GB in srv `/tmp/tk1125-ss`. The page names them as not in git, not their size, and `/tmp` there is memory: a restart of the machine takes them (text 4).

## Texts (none is a number of the headline)

1. Say under «What does not» that 174 of 418 S lots a grid on October - December and 170 of 1 417 on February - July rest with the last print already past our price, 0.23 and 0.27 R a lot against 0.63 and 0.88; without them SET is still above version 4.
2. The worst lot: PIEVERSEUSDT is **20 April**, 05:00:00 UTC, not February; the sale stood about 10 % above the entry (net -10.4 %), not 9.
3. «It pushes out 107 / 57»: 55 by the open S lot, 2 by the 500 $ on October - December.
4. Raw files: write the size (3.87 GB) and that `/tmp` on srv is memory. The lots of the page and version 4's own (`/tmp/tk1125-es`) are gone after a restart; the dealt lots of 4 ms are 4.5 MB.
5. «100 times of 100» in the bar is 200 plantings, each read by 300 paired draws of 100 redraws a grid, not the rule's 2 000 of 250.
6. February - July has 28 S lots a grid whose exit no book priced (86 $), and 18 whose send had no picture of the book (57 $): one line under «Checks».

Not checked: the meaning (the critic's); 6 ms; the third's fills at +2.5 % print by print; the queue at our price; whether the book between two pictures had an offer at our price.

Scope vs owner words: one row, one rule, fall and risk / reward first; the page itself says the fixed 5 % does not go.
Speed first: no engine run; the prints were rebuilt only for coin-days with an S fill and a twelfth of the rest (3 567 coin-days, 7 minutes on 2 threads).

LAND t3/tk1125-small-sticks 833741257efafc6b405786a4e0bbc9eb02f23126

## Delta: 833741257 -> e175c985832ae173583321cfdcc90085e4f11fae (29.12)

**LAND, two texts to change.** Best working variant unchanged: version 4 with the 3 - 5 % sticks and the launch brake, 4 ms.

1. **My six texts are in**, and this record in the branch (b0ff16cab) equals mine.
2. **The fast stage deals as the page says.** `fast.rs` marks the missed orders before the deal, so money, coin and side are free; the brake is replayed on the new deal, read at the send. The half is a uniform draw from each grid's fast winners, 1 000 seeds, nothing read from the result. My own deal and my own brake from the stored candidate lots (240 draws on February - July, 600 on October - December), 4 ms with the brake:

| | mine | page |
|---|---|---|
| all fills, SET | 8.68 / 1.93 / 7 778 ; 8.01 / 2.01 / 1 859 | the same |
| all fills, version 4 | 7.11 / 1.98 / 4 366 ; 7.14 / 2.15 / 1 372 | the same |
| half missed, SET | 9.13 / 1.98 / 4 028 ; 8.56 / 2.06 / 553 | 9.12 / 1.98 / 4 036 ; 8.52 / 2.06 / 551 |
| half missed, version 4 | 7.82 / 1.98 / 2 339 ; 8.19 / 2.23 / 667 | 7.81 / 1.98 / 2 332 ; 8.20 / 2.23 / 663 |

   Reading note: each grid draws its own half, so the «bad 1 in 20» is narrower than one line of real orders would give (not counted).
3. **Page against tables:** 480 of 480 figures of the two fast tables and the break-even rows equal the tsv files; the road rows equal the two critics' records; «$ per 1 $ of bad case» is the right label ($ over five times the bad case %). Two texts:
   - «Best working variant and its place», second bullet. «Nobody has measured» and «about 1.5 ms is needed» are no longer true: 1.5 ms was an assumed middle, not a limit, and the way was timed on 29.12. Write: «S stands on two numbers not known at the moment of a blow: the order's own way to Binance (29.12, 60 orders in quiet minutes: 1.3 ms there and back measured, about 0.6 ms one way taken as half; with 3 ms the October - December gain per $ of bad case is gone, -2 to +8 %) and the truth of the fills inside 4 ms (87 % of its October - December $).»
   - Under the table «With the launch brake» (the critic's): two counts of the same rows stand on the page. Add: «The reader's own count of these rows is in "Are the fast fills real?", a. all fills: October - December 1 372 and 1 859 $ at 4 ms (repeated by the verifier), 846 and 919 $ at 6 ms; the critic's differs by up to 43 $ and no sign turns.»
4. **Merge of master** (90c7c229f): a clean re-merge differs only by the three conflict marks in `kb/task/TK-1125.md`; no line of either side lost. Trunk is still f82214dd4. GC and Quality are green on the head. Both records are in the branch.
5. **Days and thresholds:** the fast stage reads 1 February - 31 July and 1 October - 18 December 2026 only (`reader.sh`, `range`). 1 ms and 4 ms are the owner's question; no life, coin or limit is taken from the block. Its code was committed (03:02) before its results (04:19). The live mark «22 of 30» is written before any live fill.

Not checked: the critics' own redraws (bad case with the brake inside each redraw, the road draws), held only against their records; 6 and 8 ms of the fast stage, only against the tables.

Scope vs owner words: «кажется что входы внутри этих 4мс это фейки» - answered as a stress, not a refusal: with half of the fast winners missing both rows still earn, SET ahead on February - July, behind on October - December.
Speed first: nothing re-run on srv; the re-count is local, under two minutes.

LAND t3/tk1125-small-sticks e175c985832ae173583321cfdcc90085e4f11fae

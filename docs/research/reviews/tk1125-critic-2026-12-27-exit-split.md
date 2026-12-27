# TK-1125 critic: H-603, where the first part leaves and how much of it

Read: `kb/task/TK-1125/exit-split.md` @ 61f6c4685 with its tables, `looks/src/riskset/split.rs`, `exitwalk.rs`, `src/wickentry/book/walk.rs`. Own count: `kb/task/TK-1125/exit-split-critic/` (scripts, outputs, the patch that writes the page's own pieces lot by lot; the pieces: srv `/data/tk1125/exit-split-critic/pieces-{fj,od}.tsv.gz`).

**Verdict: FIX (9 texts). A first part works, and on the usual ruler better than the page says: the long half at 1.5 R with the short two thirds at 2.5 % makes 2 300 / 50 against live's 2 141 / 68 and 962 / 38 against 954 / 52. What it buys is a smaller fall; more $ are not shown on both ranges. The histogram's zero is too late for the lots that die: 1.2 and 1.5 % of them live to see it.**

Gate: my pieces give the page's print rows to within 1 $ of fall (2 958 / 52, 2 900 / 37, 2 917 / 37; 1 310 / 34, 1 237 / 32, 1 228 / 29); the usual ruler gives 2 141 / 68 and 954 / 52; the 1 s life with the limit at the stop and the line gives the last record's 3 307 / 46 and 1 284 / 29.

Scope vs owner words: his places (the zero, a third, half, two thirds, long and short apart) are all read; «напоминаю что мы ищем взлом а не опровержение предыдущей версии» - the best row and the lead stand first, section 6 and Development.
Speed first: stored lots, scripts of 5 - 50 s; two builds of the reader on srv (34 and 9 min; the first ran above the 2 threads allowed for about a minute beside a dump of mine, then both held to 2) and two passes of 1 - 3 min; no engine run, no lock.
Drop basis: 5 conditions, 2 checked as detectors (the 1 s life and the still line, both read with and without, section 5), 0 only label, 5 reject (those two, the fine step, the 500 $ deposit, LYNUSDT).
False positive: the mix less today: +159 $ [-61 .. +377] on February - July, +10 without its three best coins, minus in April and May; +7 [-118 .. +138] on October - December, -56 without three coins, December +52, October -43. Of the row itself the ten best trades are 8 and 17 %, the last quarter 26 and 25 %, the best month 26 and 55 %.
False negative: a third at 2 R keeps his ratio (1.58 and 1.55 to 1, as today) with a smaller fall: 2 268 / 60 and 940 / 45. Two thirds at a third of the stick has the smallest fall on February - July, 2 249 / 43, and 893 / 39 on October - December, 61 $ less than today.

## 1. Two prices of one exit

Entries, lots, deposit and moment are the same. **Nearly the whole gap is which print caps the book.** The page: never better than the exit's own print, the first of our side after the order's arrival. The usual ruler (`own_px`): never better than the last print of our side in that ms.

| today's exit, $ / fall | February - July | October - December |
|---|---|---|
| the engine's print and 2 steps | 2 958 / 52 | 1 310 / 34 |
| the page's walk (the vendor's levels) | 2 643 / 54 | 1 202 / 37 |
| the page's cap on the project's books | 2 737 / 53 | 1 225 / 36 |
| **by the order's arrival** (below) | 2 281 / 67 | 998 / 51 |
| the usual ruler | 2 141 / 68 | 954 / 52 |

- Not the arrival: the page reads it too, 2 % apart. Not the entries. An exit without a book costs 76 and 10 $ more on the usual ruler. Levels against bands: 94 and 23 $.
- **It sits in the stops:** 502 of 596 $ and 257 of 271 $ (the page's cap less the usual ruler).
- In 66 and 72 % of the stops our order arrives in the print's own ms. Whether it came before or after the other prints of that ms nobody can see: the page takes the best case, the usual ruler the worst, 397 and 218 $ apart.
- In the other stops, and in 94 % of the colour's exits, the order was there before the print. There the page's cap is right and the usual ruler too hard.
- **For the 4 ms rule: the usual ruler stays the base (the floor), 2 281 / 67 and 998 / 51 is the fair reading, the page's walk is the ceiling.** `exit-split.md:107` calls its cap «the project's own method»; it is not.

| usual ruler, $ / fall / mean of 5 deepest | February - July | October - December |
|---|---|---|
| today | 2 141 / 68 / 60 | 954 / 52 / 40 |
| a third at 2.5 % | 2 207 / 61 / 49 | 950 / 41 / 35 |
| half at 2.5 % | 2 250 / 58 / 46 | 954 / 41 / 33 |
| two thirds at 2.5 % | 2 294 / 53 / 46 | 950 / 41 / 32 |
| **mix: long half 1.5 R, short two thirds 2.5 %** | 2 300 / 50 / 44 | 962 / 38 / 33 |
| all at 2 R | 2 551 / 49 / 45 | 915 / 54 / 37 |
| a third at the zero | 2 118 / 67 / 60 | 914 / 52 / 39 |

The harsher the stop's price, the more a first part is worth: it leaves less for the stop to sell. So «fewer $» of the page turns to «no fewer $»: half less today is -58 and -73 $ at the print, +109 [-85 .. +294] and 0 [-109 .. +111] here. The rest is priced as if it were the whole lot, so the splits are a little underpaid.

The page's caveat (walked, the fall no longer differs, 53 - 57) hangs on one short of -30.8 $. On the project's books no short of these rows loses more than 20 $, and the mix cuts the fall by 18 $ [5 .. 66 on redrawn 3-day stretches]; October - December by 14 [-3 .. 28].

## 2. The moment the first part stands

The page is already at fill + 8 (`split.rs`, `l.t_in + 2 * d`); + 4 is not in its rows. Usual ruler:

| $ / fall | + 4 | **+ 8** | + 9 | + 12 | + 16 | + 100 |
|---|---|---|---|---|---|---|
| half at 2.5 %, February - July | 2 501 / 57 | 2 250 / 58 | 2 229 / 59 | 2 130 / 67 | 2 101 / 67 | 1 998 / 67 |
| the same, October - December | 1 054 / 40 | 954 / 41 | 937 / 41 | 907 / 41 | 881 / 41 | 870 / 42 |
| short two thirds at 2.5 %, alone | 1 502 / 45 | 1 306 / 45 | 1 281 / 45 | 1 223 / 45 | 1 199 / 45 | 1 133 / 46 |
| the same, October - December | 601 / 49 | 501 / 49 | 478 / 49 | 449 / 49 | 425 / 49 | 416 / 53 |

- 4 ms more on the way cost 120 and 47 $ of the half; from + 12 on the half no longer cuts the fall of February - July (two thirds: 64 against 68).
- **Short keeps it at any delay:** even at + 1 s 1 022 / 48 against 1 192 / 57 and 387 / 53 against 429 / 68. From about + 16 it costs $.

## 3. The zero, his own first idea

- Z1 is read right: the first bar from the fill's on where h crosses to our side, the bar's close + 4 ms. A lot whose h is already ours at the fill waits for a new cross, as the engine does.
- **Of the dying lots 1.2 and 1.5 % reach it.** They live 0.4 - 0.5 s at the median; the zero comes after 8 s. All the colour's lots reach it.
- The page's median price at the zero, +1.7 %, counts lots that were stopped long before. Of the lots still open it is +2.6 and +2.7 % (quartiles 1.4 .. 3.7 and 1.6 .. 3.8).
- Read the other way, «h simply on our side after the fill»: 10 and 4 % of the dying lots reach it. A third there: +27 [-53 .. +101] and -43 [-78 .. -10] $.

| a third at the zero, less today, $ | February - July | October - December |
|---|---|---|
| all | -23 [-78 .. +29] | -40 [-70 .. -14] |
| long / short | +15 / -34 | -27 / -17 |
| small / middle / large stick | +11 / -23 / -11 | -28 / -7 / -11 |

No side and no stick size gains on both ranges. His thought is still right in its core: the dying lot does come our way first, 2.1 - 2.2 % at its best price (median). Most of it is over before a part stands: a limit at 2.5 % fills on 18 - 22 % of the dying lots. That is one in five against one in eighty at the zero, and it is what cuts the fall.

## 4. Long and short apart; what 93 rows are worth

| alone, own deposit, $ / fall | February - July | October - December |
|---|---|---|
| short today | 1 192 / 57 | 429 / 68 |
| short two thirds at 2.5 % | 1 306 / 45 | 501 / 49 |
| short all at 2.5 % | 1 348 / 47 | 537 / 46 |
| long today | 933 / 80 | 572 / 33 |
| long half at 1.5 R | 999 / 41 | 478 / 29 |

- **Short: yes, the fall is still cut**, by 12 [0 .. 43] and 18 [-1 .. 34] $, and the $ go up, +114 [-71 .. +282] and +72 [-18 .. +170].
- **Short is not one lucky row:** 41 of 91 rows beat today in $ and in fall on both ranges; the rows' order holds across the ranges (rank 0.82 in $). For long and for both together: none of 91.
- One row alone would do as well by chance in 11 and 7 % of redraws; the best of all rows in 48 and 54 %. So the exact row is a pick, the side is the finding.
- **Long pays for its part in October - December:** -94 $ [-192 .. -13] at half 1.5 R; the fall 33 to 29. In February - July it halves the fall (80 to 41).
- All at 2 R (+410 [+73 .. +743]) and all at 3 R (+412 [+145 .. +693]) stand out in February - July even among 93 rows (7 and 2 % by chance), and give -39 and -24 in October - December.

## 5. Beside the limit at the stop and the still line

| usual ruler, $ / fall | February - July | October - December |
|---|---|---|
| live list, limit at the stop: no part | 2 196 / 61 | 1 037 / 53 |
| + mix | 2 333 / 47 | 1 042 / 37 |
| 1 s life, size by the book, limit at the stop, the line beside: no part | 3 238 / 56 | 1 295 / 35 |
| + half at 2.5 % (now) | 3 307 / 46 | 1 284 / 29 |
| **+ mix** | 3 360 / 46 | 1 300 / 30 |
| + short two thirds only | 3 322 / 47 | 1 363 / 35 |

- Yes, a part still adds beside them: the mix less no part +122 [-84 .. +326] and +5 [-121 .. +130] $, the fall 56 to 46 and 35 to 30, the minuses -2 271 to -1 851 and -778 to -607.
- The mix over the half already in the set: +53 [+1 .. +105] and +16 [-11 .. +44] $, the same fall. A small step, on both ranges.
- **On the line's own lots no part:** the mix there costs 140 and 22 $ and the fall stays. The zero adds nothing here either: -12 and -45 $.

## 6. For the owner

**Best working variant: in the set (1 s life, size by the book, limit at the stop, the still line) the long sells half at 1.5 R and the short two thirds at 2.5 %, the rest on the colour, the line's lots whole: 3 360 / 46 and 1 300 / 30.** Why: one dying lot in five first gives 2.5 %, and what is sold there the stop no longer sells into a thin book (the book takes 36 - 65 bps past the engine's price at the stops). Caveat: the part must stand 8 ms after the fill; at 16 ms the row makes 3 193 / 46 and 1 211 / 30, fewer $ than no part, though the fall stays cut. Next: his ratio falls from 1.57 and 1.53 to 1.29 and 1.19 on the live list - if the ratio matters more, a third at 2 R keeps it (1.58 and 1.55).

## Development

What works: the first part on shorts, at any place from 2 to 3 %, any share. Why short and not long is not explained: the parts fill alike on both sides (18 - 22 % of the dying lots, 78 - 84 % of the colour's). In October - December the short stops lose more to the book (65 against 39 bps) and the long winners are larger (9.9 against 8.3 $ a lot); in February - July neither holds.
1. **Short alone, one row, said before the numbers:** two thirds at 2.5 % beside the set, on days not read yet. That needs the owner's word for closed days; on these ranges the row is already picked.
2. **A sign that is in time for his idea:** the first weaker bar of the histogram against us, or the same histogram on 50 ms bars. Count first what share of the dying lots sees it: the bar to pass is the limit's one in five.
3. **The order inside the ms:** the live robot's own stops against the first and the last print of their ms. They tell which end of 2 141 .. 2 643 is ours; every page of the task gains from it.
4. **The part sent with the entry**, to stand at fill + 4 and not + 8: worth +251 and +100 $ on the half at 2.5 % (usual ruler, the queue not counted).

Not counted: the 1 s life at 6 and 8 ms on the usual ruler; the book's price for a smaller rest; which short is the page's -30.8 $ lot (the page keeps no lots); the queue before the first part's limit (the page's fill rule taken as it is).

## FIX

1. `exit-split.md:107` -> not «the project's own method»: its cap is the exit's own print, the project's is the last print of our side in that ms; the page's walk is the ceiling, 2 141 / 68 and 954 / 52 the floor, by the arrival 2 281 / 67 and 998 / 51.
2. `exit-split.md:48` -> beside the print column the usual ruler, the table of section 1; nothing of this page stands beside other pages at the print's price.
3. `exit-split.md:116` -> «the largest fall no longer differs» rests on one short of -30.8 $; name it and check its book; on the usual ruler the mix cuts 68 to 50 and 52 to 38.
4. `exit-split.md:18` -> say that the limit stands from fill + 8 ms, and that at + 16 the half makes 2 101 / 67 and 881 / 41.
5. `exit-split.md:65` -> +1.7 % counts lots stopped before the zero; of the open ones +2.6 and +2.7 %; add «1.2 and 1.5 % of the stopped lots reach it». The same for the columns `z1_share` (1.000) and `h_z1_*`: count open lots only (`split.rs:920`).
6. `exit-split.md:61` -> short: 41 of 91 rows better than today in $ and fall on both ranges, long and both together none; the row itself by chance 11 and 7 %, among all rows about a half.
7. `exit-split.md:62` -> on the usual ruler the mix gives +50 [-16 .. +116] and +8 [-22 .. +38] $ over the half, fall -8 and -3; beside the set +53 [+1 .. +105] and +16 [-11 .. +44].
8. `exit-split.md:63` -> add what it costs: the ratio of the mean plus to the mean minus goes from 1.57 and 1.53 to 1.29 and 1.19.
9. `exit-split.md:103` -> «the cut is gone at 8 ms» is said of both sides together at the print's price; short keeps its cut with the part standing at + 16 ms and at + 1 s (4 ms exits).

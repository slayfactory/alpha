# TK-1129: the exchange's queue - version 4's year with entry E ms and exit X ms (1.01.2027)

Owner: «и я думаю что уже в целом на основе одной сделки можно анализировать rtt и поведение кода» · «Тут нет ошибки?» ·
«Или лага» · «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично
нивелировать хотяб».

The live trade MAGMAUSDT 1.01 14:08:00.790 UTC: our limit received at +2 ms after the signal print, in the book not before +10,
filled at +13; stop print +22, sale received +24, matched +30.

## First numbers (1 February - 29 December 2026, one 500 $ deposit, mean of four grids, launch brake, filled orders)

Fall % / risk-reward / $. **E** = the entry acts E ms after its print, **X** = the exit. The engine holds one delay for both and
no run of 11 ms is stored, so (11,8) is a pair of bounds from the 8 ms lots: **low** = only lots that filled after send + 11 ms
(a fill at 8 - 11 ms is taken as lost), **high** = every 8 ms lot (a fill at 8 - 11 ms comes back later at our price). High
equals the (8,8) row by construction.

| (E,X) | version 4 | C |
|---|---|---|
| (4,4), control | 7.17 / 1.99 / 7 151 (2 598 lots) | 7.25 / 1.84 / 11 862 |
| (8,8) | 10.88 / 1.77 / 3 628 | 12.45 / 1.66 / 5 341 |
| **(11,8) low** | 7.43 / 1.68 / 2 042 (1 148 lots) | 7.66 / 1.59 / 3 014 |
| (11,8) high | 10.88 / 1.77 / 3 628 | 12.45 / 1.66 / 5 341 |

The year of version 4 by one delay for entry and exit (the same stored lots; also `../TK-1125/print-by-print.md`):

| delay, ms | 3 | 4 | 6 | 8 |
|---|---|---|---|---|
| fall % / risk-reward / $ | 6.06 / 2.05 / 8 345 | 7.17 / 1.99 / 7 151 | 8.34 / 1.89 / 5 228 | 10.88 / 1.77 / 3 628 |

The control repeats `queues.md` § 3 to the dollar. Rows: `exchange-queue/rows.tsv`, `tools/p42/tk1129/exchange-queue.rows`.

Months, version 4, fall % / risk-reward / $:

| month | (4,4) | (11,8) low | (11,8) high |
|---|---|---|---|
| 02 | 4.86 / 1.75 / 271 | 3.13 / 1.82 / 160 | 6.32 / 1.71 / 166 |
| 03 | 5.08 / 2.15 / 485 | 6.60 / 1.62 / 53 | 7.19 / 1.94 / 201 |
| 04 | 5.86 / 1.84 / 1 201 | 7.35 / 1.50 / 352 | 10.13 / 1.79 / 640 |
| 05 | 4.54 / 1.85 / 834 | 4.26 / 1.49 / 186 | 8.40 / 1.57 / 510 |
| 06 | 4.64 / 2.07 / 1 061 | 6.08 / 1.61 / 264 | 8.08 / 1.65 / 600 |
| 07 | 7.11 / 2.12 / 523 | 6.55 / 1.76 / 74 | 7.99 / 1.81 / 251 |
| 08 | 5.71 / 1.89 / 732 | 5.98 / 1.62 / 287 | 6.09 / 1.70 / 379 |
| 09 | 6.33 / 1.84 / 518 | 5.72 / 1.66 / 233 | 10.88 / 1.73 / 131 |
| 10 | 5.68 / 2.39 / 790 | 5.02 / 2.05 / 259 | 6.34 / 2.18 / 339 |
| 11 | 3.57 / 2.56 / 417 | 2.50 / 1.60 / 72 | 4.67 / 1.77 / 232 |
| 12 (to 29) | 7.14 / 1.66 / 319 | 6.36 / 1.57 / 103 | 7.23 / 1.41 / 178 |

Long | short, version 4: (4,4) 6.96 / 1.99 / 4 709 | 6.57 / 1.97 / 2 442; (11,8) low 6.65 / 1.73 / 1 369 | 8.01 / 1.58 / 672;
high 9.75 / 1.84 / 2 456 | 8.69 / 1.66 / 1 172.

## The other pairs

Version 4 | C. An exit at another delay than the entry is read from the stored walk (the lot's stop sale at X; colour and
other exits stay the entry run's). No 16 ms exit tables for February - July and 19 - 29.12: (16,16) and its control are on
1 August - 18 December only, and its entry is a lower bound (8 ms lots filled after send + 16).

| (E,X) | span | version 4 | C |
|---|---|---|---|
| (4,8) | 1.02 - 29.12 | 7.59 / 1.89 / 6 759 | 8.47 / 1.75 / 11 045 |
| (11,4) low | 1.02 - 29.12 | 7.00 / 1.78 / 1 748 | 7.66 / 1.72 / 2 358 |
| (13,8) low | 1.02 - 29.12 | 8.16 / 1.65 / 1 582 | 8.77 / 1.57 / 2 217 |
| (4,4) | 1.08 - 18.12 | 7.14 / 2.00 / 2 623 | not run |
| (16,16) low | 1.08 - 18.12 | 6.81 / 1.58 / 575 | 8.73 / 1.58 / 695 |

Year to 31.12 at (4,4), orders holding their room: version 4 7.17 / 2.01 / 7 158 (2 612 lots), C 7.27 / 1.85 / 11 910.
Only 4 ms tables hold 30 - 31.12. Worst single lot, version 4, $ of the deposit: -20.6 at (4,4) and (11,8) low, -32.1 at (8,8)
and (11,8) high.

## Which part takes the money (item 2), version 4, (4,4) -> (11,8)

Low bound, 7 151 -> 2 042 $: **fills that never come -5 403** (entry acts at 11, exit still 4) · later exit -181 · the 8 ms
run's own orders and price +475.
High bound, 7 151 -> 3 628 $: later exit -392 (to (4,8)) · entry -3 131 ((4,8) -> (8,8)): a later fill, a worse place.

| month | fills that never come | later exit | 8 ms run's orders | all (low) |
|---|---|---|---|---|
| 02 | -137 | -11 | 36 | -112 |
| 03 | -470 | -14 | 52 | -432 |
| 04 | -927 | -114 | 193 | -849 |
| 05 | -713 | 4 | 60 | -648 |
| 06 | -814 | 11 | 7 | -797 |
| 07 | -409 | -10 | -30 | -449 |
| 08 | -465 | 1 | 20 | -444 |
| 09 | -351 | 8 | 58 | -285 |
| 10 | -552 | -49 | 70 | -531 |
| 11 | -349 | 0 | 3 | -345 |
| 12 | -216 | -6 | 5 | -217 |

Rows apart on the deposit, not lot by lot; "lots that reach the stop" are not parted out of the entry's money. Which lots
keep their money: see the crowd thirds below (the quiet third keeps the most); size and speed of the stick are not in the
lot tables and were not counted; still coins = C (keeps 25 % at low, as version 4 29 %).

## What could soften it (item 3)

- **(a) the entry at the first print 2 % back** against the whole ms: **not counted** under (11,8) (no stored lots of it).
  Stored, at 4 ms, October - 18 December, model (`TK-1125/spec.md` § 16): sending at each print makes 853 $ against 1 370.
- **(b) market at the stop instead of the limit 100 ms**, (11,8): worse. Low 9.06 / 1.51 / 1 508 against 7.43 / 1.68 / 2 042;
  high 15.84 / 1.46 / 2 438 against 10.88 / 1.77 / 3 628. At (4,4): 10.05 / 1.69 / 6 164 against 7 151.
- **(c) the lot's own STOP_MARKET on the exchange, standing from fill + 35 ms** (before that our sale), acting 6 ms after the
  stop's print, E = 11, **1.08 - 18.12 only**: worse too.

| | low | high |
|---|---|---|
| version 4, our limit at X = 8 | 6.33 / 1.69 / 925 | 10.88 / 1.80 / 1 205 |
| version 4, exchange stop at 6 ms | 7.62 / 1.58 / 708 | 15.76 / 1.67 / 1 004 |
| C, our limit | 7.58 / 1.56 / 1 190 | 12.45 / 1.63 / 1 132 |
| C, exchange stop | 8.99 / 1.47 / 979 | 14.10 / 1.56 / 915 |

  Within 35 ms of the fill: **392 of version 4's 1 174 stops (33 %), -2 425 of -6 612 $** (each lot's order size x net, not
  deposit $; 8 ms lots, August - September and October - 18.12). The 0 ms bound is not counted: the stored walk holds no
  limit sale at the print. February - July 6 ms tables were still being written.

## (d) The queue against the crowd

Version 4's sends 1.02 - 29.12 (6 213 read, 94 not): prints of the coin on the tick store in the 10 ms after the send: p10 **7**,
p50 **117**, p90 **468**. MAGMA had 1 228 deals at stamps 2 - 10 (live stream, another measure than the tick store's prints):
above p90 if alike. One trade gives no law «deals -> ms of queue»: nothing here says a quiet stick has no queue.

| third by prints | (4,4) | (11,8) low | (11,8) high |
|---|---|---|---|
| up to 52 | 6.34 / 1.75 / 867 | 6.24 / 1.68 / 664 | 6.73 / 1.71 / 801 |
| 53 - 213 | 6.59 / 1.87 / 2 290 | 7.27 / 1.55 / 611 | 7.77 / 1.67 / 1 202 |
| over 213 | 6.97 / 2.09 / 3 955 | 6.55 / 1.72 / 693 | 12.18 / 1.74 / 1 466 |

More than half the money of (4,4) sits in the crowded third (3 955 of 7 113), and it is the third that loses the most at
(11,8): keeps 18 - 37 %, the quiet third 77 - 92 %.

## Two entries that do not stand in the line (H-650, H-649; 1.01, second round)

Owner: «Аааа нихуя себе прогрессивно. Делаем. Поищи еще прогрессивные механик вот такого рода взлома» ·
«сделать так, чтобы палки брались либо целиком, либо не брались».

**One pass over the tick store, 1.02 - 29.12 (all seen days, nothing chosen), no engine pass: `looks/src/bin/xent.rs`.** Fall % /
risk-reward / $ on one 500 $ deposit, four grids, launch brake. Both entries and version 4's own stored lots are sold by **one
exit model** (colour exit, stop a quarter of the stick with the 100 ms limit, third taken at 2.5 %, exit flight 8 ms), which takes
the exit side's next prints for its $: **no book walk and no book shrink of the size (spec 8.3) in any arm.** The model reads
version 4 higher than the stored rows: (4,4) 6.94 / 2.08 / 9 208 $ against 7.17 / 1.99 / 7 151 (+29 %), lots 2 567 against 2 598.
**Compare only inside this table.** 6 729 sticks of 5 % (list, or a still long); all 20 602 stored lots found their stick.

| version 4, same model | all | long | short | lots | won % |
|---|---|---|---|---|---|
| (4,8) | 8.07 / 1.88 / 8 008 | 7.95 / 1.92 / 5 239 | 8.41 / 1.82 / 2 769 | 2568 | 63 |
| (8,8) = (11,8) high | 9.44 / 1.78 / 5 091 | 7.84 / 1.82 / 3 318 | 8.69 / 1.72 / 1 773 | 2215 | 59 |
| (11,8) low | 7.59 / 1.75 / 2 556 | 6.28 / 1.79 / 1 710 | 8.50 / 1.68 / 846 | 1122 | 58 |

### H-650: the exchange's trailing order buys the bounce (`TRAILING_STOP_MARKET`, 2 % back)

**It loses in every row. The idea is false as written: the price paid is far more than the wait costs.** Alive P ms after the
5 % print; it turns on at the first print at or past the 5 % level, its extreme is what it has seen since; it stands 1 s; after
its trigger it buys D ms later the next buyers' prints for our $; taker 0.035 % at both ends; 5 $ at the stop, a quarter of the
stick from the fill price.

| (P, D) ms | all | long | short | lots | won % |
|---|---|---|---|---|---|
| (4, 0) | 557.81 / 0.92 / -2 789 | 312.6 / 0.91 / -1 563 | 245.2 / 0.94 / -1 226 | 3979 | 23 |
| (4, 6) | 192.71 / 1.14 / -951 | 89.4 / 1.14 / -443 | 104.8 / 1.14 / -508 | 3979 | 37 |
| (11, 0) | 276.37 / 1.07 / -1 367 | 157.7 / 1.03 / -781 | 118.7 / 1.13 / -586 | 3052 | 29 |
| (11, 6) | 117.20 / 1.17 / -570 | 64.2 / 1.14 / -315 | 53.5 / 1.22 / -255 | 3052 | 38 |

A fall over 100 % = the fixed deposit lost more than once. No lot: the bounce had passed before the order was alive, or none in
its second: 2 750 sticks of 6 729 (P = 4), 3 677 (P = 11). February - July, grid 0: a lot's mean net -0.29 % (4, 6) against
+1.25 % for version 4 (4,8); won 38 % against 62 %. D = 0 reads worse than D = 6, likely (a guess, not traced) because it takes the rest of the same sweep's
ms, which a real order cannot reach: **read D = 6.** Why: it buys 2 % above the bottom and its stop lies a quarter of the stick
under that price, about at the bottom the price comes back to.

| month | version 4 (4,8) | (4, 6) | (11, 6) |
|---|---|---|---|
| 02 | 5.14 / 1.77 / 257 | 11.37 / 1.12 / -45 | 9.09 / 1.04 / -29 |
| 03 | 6.98 / 1.68 / 459 | 6.26 / 1.24 / -24 | 8.33 / 1.10 / -34 |
| 04 | 5.23 / 1.89 / 1 401 | 26.21 / 1.21 / -131 | 14.39 / 1.26 / -66 |
| 05 | 5.89 / 1.58 / 955 | 13.19 / 1.01 / -66 | 5.93 / 1.05 / -25 |
| 06 | 7.14 / 1.73 / 1 148 | 26.16 / 1.01 / -129 | 21.06 / 1.07 / -105 |
| 07 | 8.07 / 2.14 / 562 | 13.18 / 1.29 / -39 | 9.47 / 1.38 / -26 |
| 08 | 5.63 / 2.00 / 898 | 34.91 / 1.15 / -169 | 29.07 / 1.10 / -127 |
| 09 | 7.58 / 1.80 / 640 | 20.12 / 1.27 / -96 | 9.75 / 1.30 / -42 |
| 10 | 7.25 / 2.25 / 820 | 30.95 / 1.04 / -151 | 16.16 / 1.12 / -69 |
| 11 | 3.01 / 2.06 / 443 | 4.02 / 1.15 / -8 | 2.15 / 1.20 / 11 |
| 12 | 6.79 / 1.59 / 425 | 19.14 / 1.11 / -92 | 12.84 / 1.17 / -58 |

### H-649: a post-only limit at the 5 % level, sent when the fall reaches 4 %

**Makes money, less than version 4 with today's wait in the upper reading: 4 052 $ at 4 ms, 1 811 $ at 11 ms**, against
2 556 ... 5 091 $ for (11,8) and 8 007 for (4,8); fall 9.4 | 15.1 % against 7.6 ... 9.4. Arrival F ms after the 4 % print; refused if the last
print has already reached the level; stands 1 s, filled by 7.1; stop a quarter of the stick as it is at the fill, 5 $ at risk,
maker entry. 13 086 falls of 4 % (one a coin and side a minute); filled 4 395 (F = 4) | 3 498 (11); refused 1 538 | 1 846.

**Flying** = the fill price is more than 1 % above the stick's final end (the furthest price before 2 % back, 60 s at most): known
only afterwards, so the two halves below are a diagnosis, not a row anyone can trade. Each half has its own brake: they do not add.

| | all | long | short | lots | won % |
|---|---|---|---|---|---|
| F = 4 | 9.43 / 1.63 / 4 052 | 15.40 / 1.57 / 2 423 | 11.10 / 1.72 / 1 628 | 4316 | 50 |
| F = 4, at the end | 5.44 / 2.10 / 10 400 | 6.97 / 1.93 / 6 170 | 4.51 / 2.31 / 4 230 | 2257 | 72 |
| F = 4, **flying** | 244.26 / 0.98 / -1 220 | 142.0 / 0.95 / -710 | 102.2 / 1.04 / -510 | 2085 | 26 |
| F = 11 | 15.10 / 1.54 / 1 811 | 13.61 / 1.48 / 1 069 | 10.26 / 1.62 / 742 | 3437 | 48 |
| F = 11, at the end | 4.38 / 2.16 / 7 329 | 4.38 / 2.00 / 4 192 | 4.43 / 2.36 / 3 137 | 1491 | 76 |
| F = 11, **flying** | 224.78 / 1.00 / -1 123 | 128.4 / 0.98 / -640 | 96.7 / 1.05 / -482 | 1963 | 26 |

**His rule is broken in about half the fills: 2 085 of 4 395 (47 %) at 4 ms, 1 963 of 3 498 (56 %) at 11 ms are flying, and they
take -1 220 | -1 123 $.** What works: a limit already in the book meets the stick without a queue, and the fills at the end of the
stick win 72 - 76 %. Why it does not win: a resting order cannot know whether the stick has ended.

| month | version 4 (8,8) | version 4 (11,8) low | F = 4 | F = 11 |
|---|---|---|---|---|
| 02 | 6.25 / 1.79 / 194 | 3.06 / 1.89 / 170 | 7.36 / 1.64 / 110 | 9.50 / 1.31 / -29 |
| 03 | 7.09 / 1.68 / 225 | 7.55 / 1.34 / 34 | 8.44 / 1.90 / 283 | 8.57 / 1.75 / 132 |
| 04 | 8.01 / 1.76 / 958 | 6.02 / 1.71 / 495 | 9.43 / 1.58 / 612 | 10.45 / 1.40 / 338 |
| 05 | 5.87 / 1.67 / 677 | 4.25 / 1.56 / 246 | 6.49 / 1.39 / 515 | 7.27 / 1.42 / 277 |
| 06 | 9.44 / 1.55 / 769 | 7.31 / 1.48 / 284 | 8.83 / 1.54 / 775 | 8.76 / 1.45 / 319 |
| 07 | 8.26 / 1.77 / 318 | 7.18 / 1.67 / 90 | 7.67 / 1.45 / 248 | 7.17 / 1.42 / 131 |
| 08 | 6.38 / 1.90 / 633 | 6.06 / 2.03 / 438 | 8.03 / 1.60 / 327 | 7.83 / 1.68 / 254 |
| 09 | 7.92 / 1.91 / 330 | 4.81 / 1.72 / 323 | 8.25 / 1.43 / 63 | 9.20 / 1.42 / -12 |
| 10 | 8.07 / 2.19 / 429 | 4.97 / 2.14 / 285 | 6.48 / 1.93 / 726 | 5.94 / 1.65 / 351 |
| 11 | 4.62 / 1.71 / 267 | 2.30 / 1.72 / 80 | 4.43 / 1.72 / 289 | 7.69 / 1.52 / 69 |
| 12 | 7.02 / 1.50 / 290 | 6.47 / 1.50 / 110 | 9.31 / 1.48 / 104 | 12.95 / 1.17 / -20 |

**Not checked:** no second reader; the exit model has no book; H-650's turning on (first print at the level) and its 1 s life are
our reading of the exchange's order, its page not opened; H-649's refusal is judged by the last print, not the quotes (spec 6.3).
Data: `exchange-queue/entries.tsv`, `entries-full.tsv`, `entries-count.tsv`; glue `tools/p42/tk1129/xent.sh` (srv, 22 min). Run again on the
CI-green head `65b475cf1`: every row the same.

**Next (done in round 3 below):** what is known at the send does not tell a flying fill; H-650 is not worth another cell as it
is.

## H-649 round 3: can the fall be told at 4 %, or the place be set deeper (1.01)

Owner: «Какие реальные шансы снизить очередь или встать лучше» · «сделать так, чтобы палки брались либо целиком, либо не
брались». `xent.rs` writes one line a 4 % fall (13 086, `falls.tsv` on srv `/root/tk1129-xq/ent3`): known at the print that
reaches 4 % - **ms** since the last print that had not fallen, **prints** and **$** since it, **sweep** = the share of the
biggest one taker order in those $, **gap** = ms since the print of an earlier ms, **still**, **side** - and the path after it
(furthest price before 2 % back, when 5 / 6 / 7 / 8 / 10 % were passed, the lot at each level). The 5 % lots repeat round 2's
file byte for byte.

**February - July only** (7 141 falls). A cell = fall % / risk-reward / $ / share of fills flying / $ of the flying fills; each
cell its own deposit and brake. **72 cells tried: 36 at F = 4 ms and at F = 11.** Same model's version 4 there: (4,8) 8.1 / 1.84 /
4 793; (8,8) 9.4 / 1.72 / 3 152; (11,8) low 7.6 / 1.68 / 1 332.

**(a) One feature, the order at 5 %** (thirds by February - July; cuts: ms 267 | 965, prints 267 | 758, $ 75k | 216k, sweep
0.19 | 0.50; gap is 1 ms in 81 % of the falls, so it has two classes):

| F = 4 ms | low third | middle | high third |
|---|---|---|---|
| ms | 8.5 / 1.49 / 1 334 / 44 % / -533 | 9.8 / 1.50 / 350 / 47 % / -1 513 | 9.6 / 1.57 / 796 / 52 % / -777 |
| prints | 7.5 / 1.51 / 1 293 / 57 % / -120 | 8.8 / 1.39 / 754 / 45 % / -1 129 | 10.4 / 1.67 / 395 / 43 % / -1 574 |
| usd | 7.8 / 1.66 / 1 565 / 53 % / -196 | 10.9 / 1.38 / 527 / 50 % / -1 165 | 10.8 / 1.67 / 606 / 41 % / -1 462 |
| sweep | 10.3 / 1.61 / 347 / 46 % / -1 764 | 12.3 / 1.51 / 791 / 45 % / -1 043 | 7.9 / 1.57 / 1 558 / 55 % / -16 |
| gap | 9.9 / 1.53 / 2 341 / 45 % / -2 163 | - | 8.4 / 1.73 / 248 / 60 % / -660 |
| still (no / yes) | 9.3 / 1.53 / 1 440 / 46 % / -2 452 | - | 7.7 / 1.44 / 1 047 / 54 % / -371 |
| side (long / short) | 9.5 / 1.49 / 1 833 / 49 % / -1 597 | - | 10.6 / 1.56 / 673 / 46 % / -1 226 |

| F = 11 ms | low third | middle | high third |
|---|---|---|---|
| ms | 7.2 / 1.35 / 693 / 52 % / -488 | 9.3 / 1.54 / 273 / 51 % / -1 289 | 11.9 / 1.56 / 335 / 59 % / -796 |
| prints | 9.2 / 1.11 / 380 / 65 % / -179 | 8.5 / 1.39 / 496 / 54 % / -878 | 8.9 / 1.61 / 258 / 48 % / -1 517 |
| usd | 7.6 / 1.29 / 427 / 62 % / -326 | 10.9 / 1.34 / 203 / 58 % / -956 | 8.6 / 1.68 / 625 / 47 % / -1 291 |
| sweep | 10.2 / 1.53 / 221 / 49 % / -1 660 | 9.1 / 1.46 / 493 / 54 % / -779 | 9.0 / 1.16 / 467 / 64 % / -134 |
| gap | 8.8 / 1.46 / 1 418 / 51 % / -1 868 | - | 12.4 / 1.37 / -20 / 64 % / -705 |
| still (no / yes) | 9.3 / 1.49 / 736 / 51 % / -2 342 | - | 7.0 / 1.33 / 529 / 63 % / -231 |
| side (long / short) | 8.6 / 1.40 / 752 / 55 % / -1 441 | - | 8.2 / 1.46 / 350 / 52 % / -1 132 |

**No feature parts them: the flying share is 41 - 60 % in every cell (all falls: 48 % at F = 4, 54 % at 11).**

**(b) Depth by the speed to 4 %** (ms thirds):

| F = 4 ms, level | fast (to 267 ms) | middle | slow (over 965) | every fall |
|---|---|---|---|---|
| 5 % | 8.5 / 1.49 / 1 334 / 44 % / -533 | 9.8 / 1.50 / 350 / 47 % / -1 513 | 9.6 / 1.57 / 796 / 52 % / -777 | 9.4 / 1.57 / 2 543 / 48 % / -2 823 |
| 6 % | 5.7 / 1.56 / 1 000 / 40 % / -193 | 9.2 / 1.58 / 189 / 46 % / -583 | 7.4 / 1.72 / 803 / 49 % / -234 | 9.6 / 1.65 / 1 896 / 45 % / -1 010 |
| 7 % | 6.3 / 1.80 / 744 / 39 % / 94 | 7.3 / 1.48 / 273 / 36 % / -193 | 6.0 / 1.60 / 560 / 44 % / -16 | 8.3 / 1.64 / 1 546 / 39 % / -115 |
| 8 % | 5.1 / 1.93 / 526 / 42 % / 69 | 6.5 / 1.91 / 277 / 37 % / -115 | 3.1 / 2.05 / 495 / 42 % / 43 | 6.3 / 1.95 / 1 258 / 41 % / -3 |
| 10 % | 4.6 / 2.31 / 421 / 35 % / 80 | 5.5 / 1.77 / 51 / 42 % / -20 | 3.9 / 1.43 / 208 / 44 % / 77 | 5.4 / 1.93 / 684 / 39 % / 137 |

| F = 11 ms, level | fast | middle | slow | every fall |
|---|---|---|---|---|
| 5 % | 7.2 / 1.35 / 693 / 52 % / -488 | 9.3 / 1.54 / 273 / 51 % / -1 289 | 11.9 / 1.56 / 335 / 59 % / -796 | 10.4 / 1.47 / 1 168 / 54 % / -2 573 |
| 6 % | 6.5 / 1.71 / 593 / 51 % / -158 | 9.1 / 1.55 / 193 / 50 % / -527 | 6.8 / 1.55 / 384 / 57 % / -254 | 7.8 / 1.62 / 1 146 / 52 % / -940 |
| 7 % | 6.6 / 1.86 / 462 / 47 % / 48 | 6.9 / 1.44 / 180 / 42 % / -230 | 7.8 / 1.43 / 283 / 48 % / 2 | 8.3 / 1.60 / 917 / 46 % / -180 |
| 8 % | 5.2 / 1.77 / 342 / 47 % / 26 | 5.0 / 1.67 / 218 / 46 % / -102 | 2.4 / 2.13 / 337 / 47 % / -10 | 6.3 / 1.87 / 916 / 47 % / -86 |
| 10 % | 3.9 / 2.04 / 251 / 42 % / 54 | 5.9 / 1.57 / 33 / 51 % / -46 | 3.6 / 1.33 / 122 / 51 % / 30 | 6.2 / 1.72 / 354 / 47 % / 38 |

Speed gives no depth rule: in all three thirds the $ and the fall go down together as the level goes deeper. What does change
with depth, the same way at both flights: the flying fills stop losing - $ of the flying at 5 / 6 / 7 / 8 / 10 %: -2 823 / -1 010 /
-115 / -3 / +137 (F = 4), -2 573 / -940 / -180 / -86 / +38 (F = 11). The price: 2 543 -> 1 258 $ (F = 4) from 5 to 8 %.

### The rule, fixed here before any other period is read

**At the print that reaches 4 % from the reference, every fall of the pool, no feature: a post-only limit 8 % from the
reference; it stands 1 s; stop a quarter of the stick as it is at the fill.** Why 8: the middle of 7 - 10 %, where the flying fills
cost about nothing and the fall is lowest at both flights. **It is not the $ maximum** (5 % earns twice as much on February -
July). To be read once: 1 October - 18 December, F = 4 and 11; August - September and 19 - 29.12 as a picture only. Already seen
before the rule: round 2's 5 % rows on all days, and the whole year's counts of fills and flying per level (no $).

### The rule read (once, 1 October - 18 December); the other periods are pictures

Fall % / risk-reward / $ / lots, each period its own deposit and brake. February - July is where the rule was fixed.

**1 October - 18 December (the reading)**

| | all | long | short |
|---|---|---|---|
| **rule, 8 %, F = 4** | 7.0 / 1.64 / 594 / 190 | 5.1 / 1.87 / 330 / 102 | 5.8 / 1.40 / 264 / 88 |
| **rule, 8 %, F = 11** | 6.4 / 1.70 / 433 / 160 | 3.8 / 1.92 / 205 / 84 | 4.1 / 1.48 / 228 / 76 |
| before: 5 %, F = 4 | 9.3 / 1.82 / 1 047 / 751 | 9.7 / 1.56 / 440 / 390 | 5.8 / 2.14 / 607 / 361 |
| before: 5 %, F = 11 | 15.1 / 1.62 / 398 / 618 | 11.0 / 1.54 / 225 / 339 | 6.8 / 1.71 / 173 / 280 |
| version 4 (4,8) | 7.2 / 1.99 / 1 482 / 472 | 4.4 / 2.08 / 877 / 229 | 8.4 / 1.89 / 605 / 242 |
| version 4 (8,8) | 8.1 / 1.87 / 862 / 398 | 4.9 / 2.04 / 590 / 194 | 8.7 / 1.67 / 272 / 203 |
| version 4 (11,8) low | 6.5 / 1.89 / 452 / 200 | 5.5 / 2.22 / 357 / 118 | 6.8 / 1.43 / 95 / 82 |

**February - July (where it was fixed)**

| | all | long | short |
|---|---|---|---|
| **rule, 8 %, F = 4** | 6.3 / 1.95 / 1 258 / 532 | 8.1 / 1.88 / 873 / 312 | 5.9 / 2.02 / 385 / 220 |
| **rule, 8 %, F = 11** | 6.3 / 1.87 / 916 / 452 | 7.5 / 1.94 / 641 / 260 | 5.0 / 1.76 / 274 / 192 |
| before: 5 %, F = 4 | 9.4 / 1.57 / 2 543 / 2 580 | 9.1 / 1.53 / 1 729 / 1 571 | 11.1 / 1.63 / 814 / 1 009 |
| before: 5 %, F = 11 | 10.4 / 1.47 / 1 168 / 1 998 | 10.2 / 1.42 / 734 / 1 181 | 10.3 / 1.55 / 434 / 817 |
| version 4 (4,8) | 8.1 / 1.84 / 4 793 / 1 479 | 8.0 / 1.87 / 3 118 / 897 | 7.7 / 1.80 / 1 675 / 582 |
| version 4 (8,8) | 9.4 / 1.72 / 3 152 / 1 287 | 7.8 / 1.72 / 1 954 / 766 | 7.2 / 1.71 / 1 198 / 521 |
| version 4 (11,8) low | 7.6 / 1.68 / 1 332 / 620 | 5.5 / 1.71 / 839 / 368 | 8.5 / 1.63 / 493 / 252 |

**August - September and 19 - 29.12 (picture)**

| | all | long | short |
|---|---|---|---|
| **rule, 8 %, F = 4** | 6.1 / 1.90 / 488 / 250 | 4.9 / 2.02 / 306 / 147 | 6.6 / 1.74 / 183 / 103 |
| **rule, 8 %, F = 11** | 8.3 / 1.45 / 119 / 224 | 8.1 / 1.41 / 39 / 129 | 5.2 / 1.50 / 80 / 95 |
| before: 5 %, F = 4 | 8.2 / 1.57 / 469 / 984 | 15.4 / 1.60 / 252 / 599 | 6.4 / 1.53 / 218 / 386 |
| before: 5 %, F = 11 | 10.8 / 1.60 / 268 / 820 | 14.1 / 1.55 / 131 / 498 | 4.8 / 1.70 / 136 / 323 |
| version 4 (4,8) | 7.6 / 1.87 / 1 754 / 617 | 4.8 / 1.90 / 1 248 / 403 | 7.3 / 1.80 / 507 / 214 |
| version 4 (8,8) | 7.9 / 1.91 / 1 125 / 530 | 6.3 / 1.92 / 786 / 338 | 5.9 / 1.90 / 339 / 191 |
| version 4 (11,8) low | 6.1 / 1.81 / 791 / 302 | 6.3 / 1.69 / 528 / 208 | 3.2 / 2.10 / 263 / 94 |

**1 February - 29.12 (picture)**

| | all | long | short |
|---|---|---|---|
| **rule, 8 %, F = 4** | 7.0 / 1.88 / 2 320 / 972 | 8.1 / 1.92 / 1 496 / 561 | 6.6 / 1.81 / 824 / 411 |
| **rule, 8 %, F = 11** | 8.3 / 1.79 / 1 442 / 835 | 8.1 / 1.90 / 878 / 472 | 5.8 / 1.64 / 564 / 363 |
| before: 5 %, F = 4 | 9.4 / 1.63 / 4 052 / 4 316 | 15.4 / 1.57 / 2 423 / 2 560 | 11.1 / 1.72 / 1 628 / 1 756 |
| before: 5 %, F = 11 | 15.1 / 1.54 / 1 811 / 3 437 | 13.6 / 1.48 / 1 069 / 2 018 | 10.3 / 1.62 / 742 / 1 420 |
| version 4 (4,8) | 8.1 / 1.88 / 8 008 / 2 568 | 8.0 / 1.92 / 5 239 / 1 530 | 8.4 / 1.82 / 2 769 / 1 038 |
| version 4 (8,8) | 9.4 / 1.78 / 5 091 / 2 215 | 7.8 / 1.82 / 3 318 / 1 300 | 8.7 / 1.72 / 1 773 / 915 |
| version 4 (11,8) low | 7.6 / 1.75 / 2 556 / 1 122 | 6.3 / 1.79 / 1 710 / 694 | 8.5 / 1.68 / 846 / 428 |

By month, all sides (one deposit, 1.02 - 29.12):

| month | rule F = 4 | rule F = 11 | 5 %, F = 4 | version 4 (4,8) | (8,8) | (11,8) low |
|---|---|---|---|---|---|---|
| 02 | 5.8 / 1.91 / 39 / 40 | 5.3 / 1.76 / 55 / 37 | 7.4 / 1.64 / 110 / 201 | 5.1 / 1.77 / 257 / 96 | 6.2 / 1.79 / 194 / 84 | 3.1 / 1.89 / 170 / 56 |
| 03 | 3.6 / 2.04 / 175 / 58 | 2.4 / 2.39 / 108 / 45 | 8.4 / 1.90 / 283 / 260 | 7.0 / 1.68 / 459 / 157 | 7.1 / 1.68 / 225 / 125 | 7.5 / 1.34 / 34 / 66 |
| 04 | 5.2 / 1.84 / 404 / 146 | 4.9 / 1.70 / 340 / 124 | 9.4 / 1.58 / 612 / 695 | 5.2 / 1.89 / 1 401 / 448 | 8.0 / 1.76 / 958 / 391 | 6.0 / 1.71 / 495 / 182 |
| 05 | 3.8 / 1.37 / 219 / 67 | 3.5 / 1.23 / 136 / 52 | 6.5 / 1.39 / 515 / 340 | 5.9 / 1.58 / 955 / 187 | 5.9 / 1.67 / 677 / 161 | 4.2 / 1.56 / 246 / 63 |
| 06 | 5.3 / 2.16 / 326 / 137 | 4.8 / 2.02 / 219 / 120 | 8.8 / 1.54 / 775 / 672 | 7.1 / 1.73 / 1 148 / 366 | 9.4 / 1.55 / 769 / 326 | 7.3 / 1.48 / 284 / 147 |
| 07 | 6.3 / 2.31 / 96 / 84 | 6.3 / 2.29 / 58 / 74 | 7.7 / 1.45 / 248 / 413 | 8.1 / 2.14 / 562 / 225 | 8.3 / 1.77 / 318 / 200 | 7.2 / 1.67 / 90 / 105 |
| 08 | 6.1 / 1.78 / 252 / 105 | 7.0 / 1.46 / 90 / 83 | 8.0 / 1.60 / 327 / 442 | 5.6 / 2.00 / 898 / 300 | 6.4 / 1.90 / 633 / 257 | 6.1 / 2.03 / 438 / 147 |
| 09 | 5.6 / 1.87 / 120 / 121 | 8.3 / 1.26 / -19 / 116 | 8.2 / 1.43 / 63 / 446 | 7.6 / 1.80 / 640 / 263 | 7.9 / 1.91 / 330 / 225 | 4.8 / 1.72 / 323 / 138 |
| 10 | 3.4 / 1.96 / 322 / 87 | 3.2 / 1.74 / 163 / 66 | 6.5 / 1.93 / 726 / 370 | 7.2 / 2.25 / 820 / 243 | 8.1 / 2.19 / 429 / 199 | 5.0 / 2.14 / 285 / 102 |
| 11 | 2.3 / 1.56 / 189 / 40 | 2.3 / 1.65 / 134 / 34 | 4.4 / 1.72 / 289 / 181 | 3.0 / 2.06 / 443 / 100 | 4.6 / 1.71 / 267 / 82 | 2.3 / 1.72 / 80 / 31 |
| 12 | 7.0 / 1.44 / 179 / 87 | 6.4 / 1.52 / 158 / 84 | 9.3 / 1.48 / 104 / 297 | 6.8 / 1.59 / 425 / 184 | 7.0 / 1.50 / 290 / 166 | 6.5 / 1.50 / 110 / 85 |

**Flying fills, before (5 %) -> after (8 %)**, share of fills and their $ (per lot, no deposit):

| | February - July | 1.10 - 18.12 | August - September, 19 - 29.12 | worst lot, $ |
|---|---|---|---|---|
| F = 4 | 48 % (-2 823) -> 41 % (-3) | 45 % (-707) -> 32 % (-9) | 48 % (-1 240) -> 42 % (28) | -38.44 -> -17.04 |
| F = 11 | 54 % (-2 573) -> 47 % (-86) | 60 % (-747) -> 42 % (-2) | 58 % (-1 062) -> 53 % (-55) | -33.59 -> -17.04 |

Worst lot of version 4 in the same model: -27.21 $ at (4,8), -29.64 at (8,8).

**What is read.** On 1 October - 18 December the flying fills under the rule cost about nothing (-9 | -2 $, against -707 | -747 at
5 %), as on the days it was fixed on; the fills are still flying in 32 | 42 % of cases (39 | 47 % on February - July), so **his
"whole or not at all" is not reached: what changes is that a flying fill no longer loses**, likely because it fills deeper and
its stop is a quarter of a longer stick (a guess, not traced). The price is the money: the rule's 594 | 433 $ against 1 047 |
398 at 5 % and 1 482 (4,8), 862 (8,8), 452 (11,8) low. Its fall (7.0 | 6.4 %) is about version 4's (6.5 - 8.1); its worst lot is the
smallest of all the rows. The August - September picture at F = 11 is weak: 119 $, September -19 $.

**What a resting order cannot see:** anything after the print that sent it - the prints and $ between 4 % and its level, how
fast the book is being eaten, whether other coins fall with it, the extreme it will reach. It is filled by whatever reaches it;
the only choices are the place, made at 4 %, and the 1 s it stands (a cancel needs the road again and was not counted).

Data: `exchange-queue/grid-feb-jul.tsv`, `rule-read.tsv`; `tools/p42/tk1129/xent3.sh` (`pass` 27 min, `feb-jul` 4 min),
`xent pick` / `xent worst`. The rule was committed (`46fd87eb0`) before October - December was dealt. Not verified by a second
reader; exit model without a book; **H-649's refusal by the last print, not the quotes.**

## The crowd known at the send (1.01, fourth round)

Owner: «На тихих палках как будто идея не плохая но надо тестить да все остальное тоже». The thirds of (d) above were cut by the
prints **after** the send; here only by what is known at it. Code `looks/src/bin/xcrowd.rs`, glue `tools/p42/tk1129/xcrowd.sh`
(count 10 min, rows 4 min, 3 threads, one read of the tick store's days, no engine pass). 19 244 moments: version 4's sends and
the 4 % falls.

### 1. What foretells the crowd

A window of w ms **ends with the send's own ms**, by the exchange's stamps. Rank = correlation of ranks with the coin's prints in
the 10 ms after that ms (no shared print). Thirds right = the share of the sends put into the same third as (d)'s cut (up to 52 |
53 - 213 | over 213, prints of [send, send + 10 ms): it shares the send's ms with the window); chance 33 %. Each window's thirds
are cut on February - July. What the bot has heard by its send (the stream's lag) is not in this count.

| at the send | Feb - Jul rank / thirds right | 1.10 - 18.12 | quiet called quiet, crowded called crowded (Feb - Jul) |
|---|---|---|---|
| coin, prints, 1 ms | 0.30 / 47 % | 0.57 / 62 % | 52 % , 52 % |
| **coin, prints, 10 ms** | 0.86 / 72 % | 0.86 / 76 % | 80 % , 71 % |
| coin, prints, 50 ms | 0.78 / 66 % | 0.83 / 70 % | 72 % , 66 % |
| coin, prints, 200 ms | 0.58 / 54 % | 0.69 / 61 % | 57 % , 58 % |
| coin, $, 1 ms | 0.32 / 46 % | 0.59 / 61 % | 51 % , 52 % |
| coin, $, 10 ms | 0.82 / 66 % | 0.82 / 71 % | 78 % , 63 % |
| coin, $, 50 ms | 0.77 / 63 % | 0.80 / 68 % | 72 % , 61 % |
| coin, $, 200 ms | 0.66 / 55 % | 0.72 / 64 % | 62 % , 56 % |
| all coins, prints, 10 ms | 0.82 / 70 % | 0.76 / 68 % | 77 % , 69 % |
| all coins, $, 10 ms | 0.74 / 64 % | 0.59 / 65 % | 74 % , 60 % |

Taken: the coin's prints in the last 10 ms; **quiet up to 83, middle 84 - 294, crowded over 294.**

### 2. Version 4 by the third

Fall % / risk-reward / $ / lots; every row its own 500 $ deposit and brake, so «quiet alone» stands on the same deposit as
«all». The all-sticks rows of the year repeat the stored ones to the dollar (7 151 | 3 628 | 2 042). Exits as stored (the
engine's lots, with the book).

**February - July**

| pair, sticks | all | long | short |
|---|---|---|---|
| (4,4), all | 7.1 / 1.98 / 4 387 / 1 482 | 7.0 / 1.97 / 2 922 / 898 | 6.6 / 1.97 / 1 465 / 583 |
| (4,4), **quiet alone** | 6.1 / 1.59 / 279 / 212 | 5.9 / 1.66 / 173 / 137 | 3.6 / 1.50 / 105 / 74 |
| (4,4), middle alone | 6.5 / 2.13 / 1 838 / 498 | 7.0 / 2.04 / 1 516 / 376 | 9.8 / 2.30 / 322 / 122 |
| (4,4), crowded alone | 6.6 / 1.93 / 2 251 / 787 | 6.0 / 1.95 / 1 229 / 400 | 6.5 / 1.91 / 1 022 / 388 |
| (8,8) = (11,8) high, all | 10.1 / 1.75 / 2 376 / 1 292 | 9.8 / 1.79 / 1 534 / 770 | 7.5 / 1.70 / 842 / 522 |
| (8,8) = (11,8) high, **quiet alone** | 7.2 / 1.43 / 157 / 203 | 9.2 / 1.45 / 72 / 131 | 3.8 / 1.47 / 85 / 72 |
| (8,8) = (11,8) high, middle alone | 7.2 / 1.80 / 949 / 406 | 10.3 / 1.77 / 727 / 297 | 12.5 / 1.88 / 222 / 108 |
| (8,8) = (11,8) high, crowded alone | 8.2 / 1.58 / 1 175 / 691 | 7.6 / 1.56 / 609 / 350 | 7.4 / 1.61 / 566 / 342 |
| (11,8) low, all | 7.4 / 1.66 / 1 098 / 620 | 5.6 / 1.65 / 676 / 368 | 7.1 / 1.68 / 423 / 252 |
| (11,8) low, **quiet alone** | 6.5 / 1.48 / 172 / 178 | 8.0 / 1.53 / 76 / 110 | 2.9 / 1.52 / 96 / 68 |
| (11,8) low, middle alone | 7.3 / 1.87 / 447 / 217 | 5.5 / 1.93 / 339 / 149 | 9.0 / 1.72 / 108 / 68 |
| (11,8) low, crowded alone | 5.1 / 1.53 / 469 / 230 | 4.1 / 1.68 / 317 / 115 | 6.1 / 1.38 / 152 / 115 |

**1 October - 18 December**

| pair, sticks | all | long | short |
|---|---|---|---|
| (4,4), all | 7.1 / 2.15 / 1 370 / 474 | 6.3 / 2.19 / 809 / 230 | 5.2 / 2.07 / 562 / 244 |
| (4,4), **quiet alone** | 3.6 / 2.64 / 246 / 65 | 2.6 / 3.75 / 239 / 43 | 4.5 / 1.15 / 7 / 22 |
| (4,4), middle alone | 5.0 / 1.83 / 160 / 72 | 4.0 / 2.17 / 139 / 50 | 5.8 / 1.20 / 21 / 22 |
| (4,4), crowded alone | 7.2 / 2.09 / 994 / 339 | 7.3 / 1.72 / 446 / 139 | 4.0 / 2.39 / 548 / 200 |
| (8,8) = (11,8) high, all | 6.4 / 1.84 / 689 / 400 | 7.2 / 1.94 / 474 / 195 | 7.7 / 1.70 / 215 / 205 |
| (8,8) = (11,8) high, **quiet alone** | 4.7 / 2.13 / 197 / 67 | 3.5 / 3.21 / 215 / 46 | 4.8 / 0.77 / -18 / 21 |
| (8,8) = (11,8) high, middle alone | 5.1 / 1.56 / 147 / 70 | 4.2 / 1.73 / 114 / 46 | 5.6 / 1.23 / 33 / 24 |
| (8,8) = (11,8) high, crowded alone | 7.2 / 1.78 / 321 / 264 | 7.7 / 1.39 / 134 / 104 | 5.3 / 2.10 / 187 / 160 |
| (11,8) low, all | 6.3 / 1.80 / 416 / 203 | 5.2 / 2.13 / 339 / 120 | 8.0 / 1.33 / 77 / 83 |
| (11,8) low, **quiet alone** | 4.6 / 2.14 / 185 / 62 | 2.8 / 3.22 / 196 / 42 | 3.8 / 0.80 / -11 / 20 |
| (11,8) low, middle alone | 3.4 / 1.58 / 142 / 50 | 3.4 / 1.85 / 95 / 32 | 4.9 / 1.20 / 47 / 19 |
| (11,8) low, crowded alone | 6.3 / 1.69 / 107 / 92 | 4.8 / 1.48 / 51 / 48 | 3.6 / 2.01 / 56 / 44 |

**1 February - 29.12 (picture)**

| pair, sticks | all | long | short |
|---|---|---|---|
| (4,4), all | 7.2 / 1.99 / 7 151 / 2 598 | 7.0 / 1.99 / 4 709 / 1 547 | 6.6 / 1.97 / 2 442 / 1 051 |
| (4,4), **quiet alone** | 6.1 / 1.67 / 711 / 398 | 5.9 / 1.85 / 571 / 269 | 4.8 / 1.28 / 140 / 130 |
| (4,4), middle alone | 6.9 / 2.06 / 2 190 / 701 | 7.0 / 2.00 / 1 828 / 532 | 9.8 / 2.15 / 362 / 169 |
| (4,4), crowded alone | 7.5 / 2.00 / 4 348 / 1 526 | 7.3 / 1.96 / 2 342 / 771 | 6.9 / 2.04 / 2 006 / 756 |
| (8,8) = (11,8) high, all | 10.9 / 1.77 / 3 628 / 2 249 | 9.8 / 1.84 / 2 456 / 1 320 | 8.7 / 1.66 / 1 172 / 928 |
| (8,8) = (11,8) high, **quiet alone** | 7.2 / 1.55 / 534 / 394 | 9.2 / 1.78 / 436 / 268 | 5.6 / 1.10 / 98 / 126 |
| (8,8) = (11,8) high, middle alone | 7.2 / 1.75 / 1 111 / 589 | 10.3 / 1.70 / 840 / 432 | 12.5 / 1.91 / 271 / 156 |
| (8,8) = (11,8) high, crowded alone | 10.8 / 1.72 / 1 908 / 1 287 | 7.7 / 1.67 / 1 026 / 639 | 10.2 / 1.78 / 881 / 648 |
| (11,8) low, all | 7.4 / 1.68 / 2 042 / 1 148 | 6.7 / 1.73 / 1 369 / 712 | 8.0 / 1.58 / 672 / 436 |
| (11,8) low, **quiet alone** | 6.5 / 1.56 / 524 / 352 | 8.0 / 1.79 / 403 / 230 | 4.1 / 1.16 / 121 / 121 |
| (11,8) low, middle alone | 7.3 / 1.78 / 585 / 354 | 6.3 / 1.73 / 408 / 248 | 9.0 / 1.88 / 176 / 106 |
| (11,8) low, crowded alone | 6.7 / 1.63 / 872 / 456 | 6.6 / 1.69 / 556 / 246 | 6.1 / 1.54 / 316 / 211 |

By month, all sides (months 02 - 07 from the February - July deposit, 10 - 12 from October - 18.12):

| (4,4) | all | quiet | middle | crowded |
|---|---|---|---|---|
| 02 | 4.9 / 1.75 / 271 / 96 | 3.0 / 1.61 / 54 / 22 | 3.9 / 1.88 / 54 / 28 | 2.7 / 1.74 / 174 / 46 |
| 03 | 5.1 / 2.15 / 485 / 157 | 5.4 / 1.52 / 6 / 28 | 2.0 / 2.94 / 210 / 43 | 4.4 / 1.93 / 271 / 87 |
| 04 | 5.9 / 1.84 / 1 201 / 449 | 4.9 / 1.40 / 98 / 55 | 6.5 / 1.86 / 414 / 146 | 5.2 / 1.86 / 646 / 256 |
| 05 | 4.5 / 1.85 / 834 / 187 | 3.4 / 1.57 / 41 / 22 | 3.0 / 1.62 / 449 / 82 | 3.5 / 2.05 / 341 / 88 |
| 06 | 4.6 / 2.07 / 1 061 / 366 | 6.1 / 1.22 / 22 / 54 | 3.0 / 2.82 / 467 / 117 | 3.8 / 1.94 / 571 / 196 |
| 07 | 7.1 / 2.12 / 523 / 226 | 2.1 / 2.47 / 46 / 30 | 4.7 / 1.98 / 245 / 82 | 6.6 / 2.01 / 248 / 115 |
| 10 | 5.7 / 2.38 / 775 / 242 | 3.6 / 2.67 / 141 / 42 | 2.2 / 1.95 / 86 / 34 | 4.3 / 2.30 / 561 / 167 |
| 11 | 3.6 / 2.56 / 417 / 100 | 1.6 / 1.87 / 10 / 6 | 2.0 / 2.10 / 74 / 20 | 1.6 / 2.84 / 341 / 75 |
| 12 | 7.1 / 1.47 / 178 / 131 | 2.1 / 2.90 / 94 / 16 | 5.0 / 1.31 / 0 / 18 | 7.2 / 1.25 / 92 / 97 |

| (8,8) = (11,8) high | all | quiet | middle | crowded |
|---|---|---|---|---|
| 02 | 6.3 / 1.71 / 166 / 84 | 3.9 / 1.28 / 42 / 20 | 3.9 / 2.05 / 44 / 27 | 4.2 / 1.59 / 80 / 37 |
| 03 | 7.2 / 1.94 / 201 / 125 | 4.4 / 1.56 / 2 / 27 | 5.0 / 2.06 / 93 / 35 | 5.8 / 1.75 / 118 / 64 |
| 04 | 10.1 / 1.79 / 640 / 394 | 4.5 / 1.16 / 68 / 54 | 7.2 / 1.47 / 190 / 118 | 8.2 / 1.59 / 299 / 226 |
| 05 | 8.4 / 1.57 / 510 / 161 | 5.1 / 1.30 / 31 / 20 | 3.9 / 1.57 / 292 / 64 | 7.6 / 1.48 / 192 / 79 |
| 06 | 8.1 / 1.65 / 600 / 326 | 7.2 / 0.98 / 1 / 53 | 5.2 / 2.38 / 264 / 93 | 7.0 / 1.48 / 314 / 180 |
| 07 | 8.0 / 1.81 / 251 / 201 | 1.6 / 2.72 / 9 / 28 | 5.6 / 1.49 / 66 / 69 | 6.8 / 1.72 / 171 / 105 |
| 10 | 6.3 / 2.18 / 339 / 200 | 4.7 / 1.94 / 101 / 46 | 2.1 / 1.99 / 83 / 31 | 5.5 / 2.23 / 162 / 123 |
| 11 | 4.7 / 1.77 / 232 / 82 | 1.6 / 1.77 / 2 / 5 | 3.4 / 1.34 / 54 / 18 | 4.8 / 1.79 / 179 / 60 |
| 12 | 6.0 / 1.38 / 119 / 118 | 2.2 / 2.83 / 94 / 16 | 5.1 / 1.14 / 10 / 22 | 7.2 / 0.84 / -20 / 81 |

| (11,8) low | all | quiet | middle | crowded |
|---|---|---|---|---|
| 02 | 3.1 / 1.82 / 160 / 56 | 3.9 / 1.39 / 33 / 18 | 1.8 / 2.50 / 63 / 22 | 1.6 / 1.71 / 63 / 16 |
| 03 | 6.6 / 1.62 / 53 / 66 | 2.1 / 1.43 / 3 / 20 | 5.5 / 2.19 / 28 / 22 | 4.7 / 1.26 / 28 / 24 |
| 04 | 7.3 / 1.50 / 352 / 182 | 4.5 / 1.14 / 68 / 50 | 7.3 / 1.10 / 68 / 64 | 4.7 / 1.60 / 147 / 72 |
| 05 | 4.3 / 1.49 / 186 / 63 | 4.4 / 1.47 / 40 / 18 | 1.0 / 1.57 / 107 / 22 | 2.8 / 1.43 / 44 / 23 |
| 06 | 6.1 / 1.61 / 264 / 147 | 6.0 / 1.20 / 11 / 45 | 3.0 / 2.57 / 137 / 47 | 3.2 / 1.58 / 146 / 56 |
| 07 | 6.5 / 1.76 / 74 / 105 | 3.1 / 2.53 / 10 / 26 | 4.5 / 1.86 / 44 / 40 | 5.1 / 1.50 / 40 / 39 |
| 10 | 5.0 / 2.05 / 259 / 103 | 4.6 / 1.98 / 99 / 42 | 2.0 / 2.06 / 77 / 21 | 3.3 / 2.19 / 83 / 40 |
| 11 | 2.5 / 1.60 / 72 / 31 | 1.3 / 1.26 / -5 / 4 | 1.0 / 1.89 / 50 / 13 | 1.7 / 1.42 / 36 / 15 |
| 12 | 6.3 / 1.50 / 85 / 68 | 2.2 / 2.39 / 91 / 15 | 3.4 / 0.94 / 15 / 16 | 6.3 / 1.10 / -11 / 37 |

**What is read.** Quiet alone makes far less than all at every pair (year: 711 | 534 | 524 $ against 7 151 | 3 628 | 2 042), its
falls are a point or more smaller and its risk-reward lower. It does keep its money through the queue: (11,8) low / (4,4) is 74 %
for the quiet third, 27 % for the middle, 20 % for the crowded; the crowded third carries 4 348 of the 7 151 $.

### 3. The mixed rows (**a what-if**: the wait by crowd is not measured, the dummy orders' count is not in)

A quiet send taken as (4,4), a crowded one as (11,8). The middle third had no word: both ways. Low / high = (11,8)'s two bounds.

| row (what-if) | Feb - Jul | 1.10 - 18.12 | 1.02 - 29.12 |
|---|---|---|---|
| every send at (4,4) | 7.1 / 1.98 / 4 387 / 1 482 | 7.1 / 2.15 / 1 370 / 474 | 7.2 / 1.99 / 7 151 / 2 598 |
| every send at (11,8) low | 7.4 / 1.66 / 1 098 / 620 | 6.3 / 1.80 / 416 / 203 | 7.4 / 1.68 / 2 042 / 1 148 |
| every send at (11,8) high | 10.1 / 1.75 / 2 376 / 1 292 | 6.4 / 1.84 / 689 / 400 | 10.9 / 1.77 / 3 628 / 2 249 |
| what-if A: quiet (4,4), middle and crowded (11,8) low | 7.4 / 1.65 / 1 181 / 652 | 6.3 / 2.02 / 483 / 205 | 7.4 / 1.70 / 2 196 / 1 193 |
| what-if A, high | 10.0 / 1.78 / 2 467 / 1 298 | 6.4 / 1.94 / 748 / 397 | 11.8 / 1.81 / 3 779 / 2 262 |
| what-if B: quiet and middle (4,4), crowded (11,8) low | 7.2 / 1.85 / 2 579 / 925 | 6.8 / 2.09 / 485 / 226 | 7.4 / 1.88 / 3 693 / 1 538 |
| what-if B, high | 9.2 / 1.83 / 3 289 / 1 388 | 7.0 / 2.00 / 751 / 398 | 12.2 / 1.88 / 4 795 / 2 372 |

**What is read.** What-if A (only the quiet third fast) is worth +154 $ a year over every send at (11,8) low; B (quiet and middle
fast) +1 651 $, and rests on the middle third waiting as little as a quiet one, which nothing has measured.

### 4. Crowded sticks only: the standing limit (8 %, round 3) against version 4's own entry

**One exit model (no book) in every row of these tables**, so they do not compare with sections 2 and 3. (a) = the sticks whose
version 4 send was crowded (1 529): known only after the limit would have been placed, **so (a) is not a row anyone can trade**.
(b) = the sticks crowded at the 4 % print, by the same cut: known when the limit is placed. The earlier sends: not counted (the
page `queue-exact.md`, on branch `t3/tk1129-queue-exact` and not on master, has no row of them).

**(b) crowded at the 4 % print**

| | Feb - Jul | 1.10 - 18.12 | 1.02 - 29.12 | long, year | short, year |
|---|---|---|---|---|---|
| limit 8 %, F = 4 | 6.3 / 2.03 / 618 / 246 | 8.1 / 1.51 / 363 / 120 | 8.1 / 1.85 / 1 145 / 498 | 4.9 / 1.99 / 559 / 225 | 7.9 / 1.74 / 586 / 273 |
| limit 8 %, F = 11 | 5.9 / 1.85 / 479 / 217 | 7.5 / 1.31 / 270 / 94 | 7.5 / 1.76 / 734 / 426 | 6.8 / 1.87 / 320 / 182 | 5.9 / 1.68 / 413 / 244 |
| version 4 (4,8) | 8.1 / 1.77 / 2 240 / 684 | 7.7 / 2.10 / 976 / 314 | 8.1 / 1.85 / 4 251 / 1 367 | 8.0 / 1.80 / 2 196 / 650 | 9.5 / 1.89 / 2 056 / 717 |
| version 4 (8,8) | 8.1 / 1.68 / 1 706 / 612 | 7.8 / 2.04 / 472 / 253 | 9.1 / 1.79 / 2 695 / 1 176 | 8.0 / 1.78 / 1 386 / 544 | 7.1 / 1.79 / 1 310 / 632 |
| version 4 (11,8) low | 4.9 / 1.78 / 710 / 216 | 8.8 / 1.97 / 162 / 87 | 8.8 / 1.74 / 1 108 / 431 | 9.6 / 1.71 / 570 / 210 | 5.1 / 1.79 / 539 / 221 |

**(a) crowded at version 4's send**

| | Feb - Jul | 1.10 - 18.12 | 1.02 - 29.12 | long, year | short, year |
|---|---|---|---|---|---|
| limit 8 %, F = 4 | 3.9 / 2.14 / 716 / 253 | 6.4 / 1.56 / 292 / 102 | 6.4 / 1.95 / 1 202 / 466 | 5.8 / 1.88 / 596 / 220 | 6.6 / 2.02 / 605 / 246 |
| limit 8 %, F = 11 | 4.7 / 2.07 / 608 / 220 | 6.9 / 1.39 / 216 / 89 | 7.0 / 1.81 / 881 / 411 | 6.2 / 1.70 / 389 / 190 | 5.8 / 1.92 / 492 / 221 |
| version 4 (4,8) | 7.4 / 1.77 / 2 439 / 786 | 6.8 / 2.06 / 1 074 / 339 | 8.0 / 1.84 / 4 666 / 1 525 | 10.3 / 1.80 / 2 523 / 770 | 9.1 / 1.87 / 2 144 / 755 |
| version 4 (8,8) | 8.0 / 1.66 / 1 651 / 690 | 7.9 / 1.79 / 443 / 264 | 8.5 / 1.73 / 2 714 / 1 285 | 9.0 / 1.70 / 1 478 / 638 | 7.0 / 1.75 / 1 235 / 647 |
| version 4 (11,8) low | 4.9 / 1.60 / 590 / 230 | 6.5 / 1.80 / 122 / 92 | 6.5 / 1.68 / 1 073 / 456 | 7.1 / 1.69 / 665 / 246 | 6.4 / 1.64 / 408 / 211 |

**What is read.** In (b), the tradeable cut, the limit at F = 4 makes 1 145 $ against version 4's 1 108 at (11,8) low, 734 at F = 11;
against (4,8) it is 27 | 17 %. Its falls are the smaller ones (8.1 | 7.5 against 8.8).

Month rows of every table: `exchange-queue/crowd-rows.tsv`; the counts: `crowd-thirds.tsv`. Not verified by a second reader.

## How

srv `/root/tk1129-xq`, no engine pass, engine lock not taken. `tools/p42/tk1129/exchange-queue*.sh` + `.rows`:
`exchange-queue.sh` (rows over the stored 3 / 4 / 6 / 8 ms tables; `first=` gives the low bounds), `-dump.sh` / `-x6.sh` (the
stored 4 / 8 ms lots sold at 6 / 8 / 16 ms: `book walk --quotes`, then the reader's `double-dump`), `looks/src/bin/xq.rs`
(`stop35`, `crowd`, `relabel`), `-final.sh`. Outputs `exchange-queue/`. Not verified by a second reader.

## State and Next (1.01, the executor stopped at its context limit)

Done: items 1 ((11,8), (13,8), (16,16) as bounds), 2 (by row, not lot by lot), 3b, 3c at 6 ms on August - 18.12, 3d.
Open:
- 3c on February - July: unit `tk1129-xqx-fj2` writes `x6/`, then `xq stop35` over all four ranges (`-final.sh c`, its `RS`
  without 19 - 29.12: books of that block miss a moment, `MAVIAUSDT hour 499547`); the 0 ms bound needs a walk with stop 100.
- 3a under (11,8): needs lots of a send at the first 2 % back.
- The crowd at the send: counted (section above); next, the wait by crowd from the dummy orders (`t3/tk1129-dummy`), then
  what-if A / B read with it.
- H-650, H-649: counted, three rounds (sections above). Next for H-649: a critic reads round 3; then the cancel of the resting
  order by what is seen after the send (the speed of the prints toward the level), February - July.
- Item 6, H-653 (owner: «Слушай а ты уверен что у нас стоп должен был быть там в реальной сделке?»): stop s = 0.25 x
  |extreme known at the news of the FILL / reference - 1| against today's (extreme at the send), size unchanged, same lots,
  (4,4) and (11,8), version 4 to 31.12: fall, R:R, $, long / short; stick's growth during the wait (0, < 0.5, 0.5 - 1, > 1
  points); mean $ lost at the stop; a row scaled to equal worst fall and one with the same 5 $ at risk (scale the lot).
  August - September and after 18.12 shown, never chosen on. Recompute from the tapes if the engine has no key; say which.

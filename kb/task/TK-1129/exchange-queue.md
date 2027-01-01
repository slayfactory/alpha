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

**Next:** on February - July only, count whether anything known at the fill (the speed of the fall from 4 % to the level, the
prints in it) tells a flying fill from one at the end in H-649; H-650 is not worth another cell as it is.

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
- H-650, H-649: counted (section above).
- Item 6, H-653 (owner: «Слушай а ты уверен что у нас стоп должен был быть там в реальной сделке?»): stop s = 0.25 x
  |extreme known at the news of the FILL / reference - 1| against today's (extreme at the send), size unchanged, same lots,
  (4,4) and (11,8), version 4 to 31.12: fall, R:R, $, long / short; stick's growth during the wait (0, < 0.5, 0.5 - 1, > 1
  points); mean $ lost at the stop; a row scaled to equal worst fall and one with the same 5 $ at risk (scale the lot).
  August - September and after 18.12 shown, never chosen on. Recompute from the tapes if the engine has no key; say which.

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
- Item 4, H-650: market buy at the first print 2 % back from the extreme, acting 0 and 6 ms after it, exits as version 4 at
  X = 8 and with the own stop of (c), against version 4 at (11,8). One named cell, reuse walked pages.
- Item 5, H-649: limit at the stick's 5 % level put when the fall reaches 4 %, standing (queue 0) for 1 s, stop a quarter of
  the stick at the fill; count fills more than 1 % above the stick's end and their cost; against version 4 at (11,8).
- Item 6, H-653 (owner: «Слушай а ты уверен что у нас стоп должен был быть там в реальной сделке?»): stop s = 0.25 x
  |extreme known at the news of the FILL / reference - 1| against today's (extreme at the send), size unchanged, same lots,
  (4,4) and (11,8), version 4 to 31.12: fall, R:R, $, long / short; stick's growth during the wait (0, < 0.5, 0.5 - 1, > 1
  points); mean $ lost at the stop; a row scaled to equal worst fall and one with the same 5 $ at risk (scale the lot).
  August - September and after 18.12 shown, never chosen on. Recompute from the tapes if the engine has no key; say which.

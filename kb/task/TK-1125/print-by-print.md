# TK-1125: the send decided print by print, not after the whole ms of the bounce

Owner: «нужна максимальная правдоподобность движка» · «слушай а нет тут нигде никакого заглядывания в будущее?» · «я сколько раз просил считать по вчера».

**Written, committed and pushed before any number of P.**

## What was found

The engine's send at ms t has read every print of ms t (`br=w`, `whole_ms`, `src/wickentry/blow.rs`): a robot does not know at a print whether the ms is over (`docs/research/reviews/tk1125-verifier-2026-12-30-spec-c.md`, section 2).

## The rule P

P = the cell with `br=w` removed, everything else byte-equal: the order is sent at the first print that stands 2 % back from the running extreme, at that extreme. A new extreme printed later in the same ms meets an order already on its way: it arrives 4 ms after the send, at the old price.

Two cells: version 4's entry cell (3504 at 4 ms) and the sticks' cell (3704: the same with `be=3`). Both keep `bx=4` (post-only, refused by the quote alone).

## What else depends on `br` or `bx` (read in the code)

- `br=w` is read at one place, `flight_fill`: it decides whether a print counts as «bounced». That flag drives the first send and the re-send after a refused order. Nothing else in the engine or the readers reads it.
- The price, the arrival 4 ms later, the quote's refusal (`bx=4`), the life of the order and `max_1s` (read up to the send's print in both) are the same code in both.
- `bm` (held send by a low mark) is allowed only with `br=w`; neither cell carries `bm`, `bn`, `hd`, `ma` or `wx`.
- P needs its own refusals judged: a send at an earlier print or a lower extreme is a moment the stored crossed list may not hold. The list starts from the present run's final list, P's new sends are judged, and the pass is run again.

## Is P exactly a robot that decides on each print

At the first send, yes. **Not at a re-send after a refusal**: the engine sends it at the ms the news of the refusal arrives, after reading every print of that ms. This is the same reading of a finished ms, left in place; the lots it can touch are counted below. The order of prints inside a ms is the tape's.

## Thesis

The money does not come from knowing the end of the bounce's millisecond: a robot that decides on each print as it is read keeps at least 95 % of the $ of version 4 and of C on each range, with a largest fall no more than half a percent of the deposit higher.

## Reading (fixed now)

- The thesis holds if on each range, for version 4 and for C: P's $ >= 95 % of the present rule's and P's largest fall <= the present one + 0.5 % of the deposit.
- **Under 95 % on February - July or on 1 October - 18 December = the present figures lean on the last prints of the ms, and every table we show has to name it.**
- Nothing is chosen on these numbers; nothing of 2025 is read. The spec is not changed here.

## Rows

4 ms, four grids / 4, `alpha-rows` `judge=send`, launch brake, fixed 500 $. Version 4 and C (`d4 life=40 caps=300 room=500`), P beside the present rule: largest fall %, risk-reward, $, lots a grid. By range (February - July, August - September, 1 October - 18 December, 19 - 29 December), the 72 days, all of 1 February - 29 December on one deposit, and by month.

## 1 October - 18 December (measured, 4 ms, judged at the send, one deposit of the range)

**P loses: version 4 853 $ against 1 370 (62 %), C 791 against 1 701 (47 %). The thesis is false on this range, and the present figures lean on the last prints of the ms.**

| largest fall % / risk-reward / $ / lots a grid | present | P |
|---|---|---|
| version 4, all | 7.14 / 2.15 / 1 370 / 474 | 11.22 / 1.97 / 853 / 575 |
| version 4, long | 6.35 / 2.19 / 809 / 230 | 7.22 / 1.99 / 509 / 291 |
| version 4, short | 5.23 / 2.07 / 562 / 244 | 6.34 / 1.92 / 344 / 284 |
| C, all | 5.88 / 2.04 / 1 701 / 878 | 8.61 / 1.88 / 791 / 1 310 |
| C, long | 4.81 / 2.12 / 1 050 / 455 | 10.98 / 1.84 / 509 / 695 |
| C, short | 5.98 / 1.92 / 651 / 423 | 6.86 / 1.91 / 282 / 615 |

| $ by month (fall %) | October | November | 1 - 18 December |
|---|---|---|---|
| version 4 present | 775 (5.68) | 417 (3.57) | 178 (7.14) |
| version 4 P | 549 (7.40) | 190 (5.33) | 114 (11.22) |
| C present | 936 (5.84) | 429 (4.21) | 337 (5.80) |
| C P | 533 (8.17) | 128 (7.79) | 130 (8.55) |

### Where the difference sits (raw lots, size x net, $ a grid: before the brake, the room and one lot a coin)

Version 4's cell goes 1 534 -> 1 065 $, the sticks' cell 1 451 -> 1 028 $.

| class (orders / lots P, present / $ P against present) | version 4 | sticks |
|---|---|---|
| the same send (same ms, same price) | 1 726 / 160, 160 / 455 = 455 | 5 427 / 204, 204 / 378 = 378 |
| same ms, order at a less deep extreme | 396 / 99, 89 / 271 against 293 (-22) | 858 / 125, 108 / 77 against 209 (-132) |
| P sends in an earlier ms (the present rule waits: the ms ran on) | 1 160 / 330, 235 / 340 against 737 (-397) | 3 348 / 650, 261 / 606 against 853 (-247) |
| P alone sends | 25 / 7, 0 / -19 | 377 / 33, 0 / -33 |
| P sends in a later ms (after a refusal) | 30 / 5, 12 / 19 against 50 (-32) | 100 / 1, 11 / -1 against 11 (-11) |
| the present rule alone sends | 1 / 0, 1 | 1 / 0, 0 |

- Where P's extreme differs it is the less deep one: by 0.37 % of price on a version 4 order of the same ms (0.33 % on a stick), by 0.88 % (0.74 %) on an earlier ms.
- A lot of the same ms makes 2.73 $ against 3.29 (sticks 0.62 against 1.94); of an earlier ms 1.03 $ against 3.14 (0.93 against 3.26).
- Long / short of every row: `print-by-print/diff-oct.tsv`.

### Is P's number real (item 6)

- Lots that are the same send in both rules have equal $, to the cent, in every class of stream and side (364 lots a grid): the chain does not move money by itself.
- Coverage of P: version 4's cell 2 404 lots in the table, 19 (0.8 %) with no book picture; 12 + 12 exits without a book; refusals judged in three passes, 2 new ones of about 55 000 sends left unlisted.
- The tape agrees with the engine: on 1 604 of 1 615 P sends the fill's ms is that of the first print after the arrival beyond the price (the rest: a print the fill rule does not accept, not opened one by one). Nine lots read by hand: arrival 4 ms after the send; in 5 of 9 the send's ms runs on past the extreme (`BTWUSDT` short 1793024871048: sent at the bounce under 1.352, the same ms climbs to 1.3619, filled 5 ms later at 1.3514).
- **A caveat of both rules, not of P:** on 32.9 % of P's lots (present rule 29.6 %) the last print at the arrival already stands beyond the order, and the post-only refusal rests on the vendor's quote alone. Without those lots the raw $ are P 1 975 against present 2 453 (81 %): still under 95 %. On 2 - 10 November the exchange's own quote refuses 2 of 56 such lots, at worst 13.
- **The twin (br=w) through this chain: the engine's lots equal the stored ones on four grids, the lots table differs from the present one in one order** (of 4 323 lines' lots, `CTUSDT` short: the present run's last pass left its refusal unapplied, mine applies it, and it is sent 16 ms later with another size). The reader's sum is 1 362 $ against 1 366, `alpha-rows` 1 366.5 against 1 370.2 (C 1 700.0 against 1 701.1): 0.3 %, against P's 38 %. The number of stop variants in the quotes walk changes nothing (same table byte for byte). On 19 - 29 December the twin's table equals the stored one byte for byte.
- The sum check the reader holds for the present rule (1 366 $) stops on P; a copy of the same source prints and goes on (`build.sh`, one `ensure!` turned into a line; binary `alpha-look.gate` sha256 03eaee25…).

### How soon the next print comes (P's sends of October - December, grid 0)

| next print after the send's ms within | 1 ms | 2 ms | 5 ms | the send's ms itself runs on past the extreme |
|---|---|---|---|---|
| version 4 (3 339 sends) | 71.8 % | 79.7 % | 86.2 % | 34.7 % |
| sticks (10 116 sends) | 70.2 % | 79.4 % | 86.1 % | 30.4 % |

## The other ranges of P (stopped, 30 December 23:42 UTC)

**February - September of rule P are not counted, because rule P is not the robot's rule and the reading «under 95 % on February - July or on 1 October - 18 December» is already met.** No rows of 19 - 29 December either: its lots table was not written when the reader was stopped.

On disk, srv `/data/tk1125/print-by-print/`: P's engine passes of all four ranges; walks done for 19 - 29 December (`p/dec/v/walk.tsv`, `p/q/*-dec.tsv`) and for February - July grids 0 and 500 (`p/fj/v/walk-p0.tsv`, `walk-p500.tsv`), not for its grids 250, 750 nor August - September. To go on, in `glue/` with `/root/.chft.env` (inputs under `/tmp` and `/dev/shm` must still be there): December `MODE=p STAGES=dump bash reader.sh dec`; August - September `MODE=p bash reader.sh as`; February - July `bash walk-rest.sh`, join `walk-p{0,500,250,750}.tsv` into `walk.tsv`, then `MODE=p STAGES="quotes dump" bash reader.sh fj`.

## The robot's rule (W' of the critic's record)

**The robot judges ms t on the prints in hand at the first print of a later ms, or when 1 ms has passed since the last print heard of ms t, whichever comes first** (`docs/research/reviews/tk1125-critic-2026-12-31-print-by-print.md`; `spec-v10.md` 4.2). It is the engine's ms and extreme in 98.6 | 98.8 of 100 sends (version 4 | sticks, 2 - 10 November). The first form of the rule, below, started its clock at the first message of the ms and gave 90.8 | 93.0.

## The critic's counts of the robot's rule (record: `docs/research/reviews/tk1125-critic-2026-12-31-print-by-print.md`)

**Table A.** Our own first sends of 2 - 10 November on raw `@trade`, in the order a recorder in Tokyo heard them: 293 of version 4, 949 of the sticks (measured; version 4 | sticks).

| the ms is judged | same send as the engine, of 100 | less deep extreme | an earlier ms |
|---|---|---|---|
| at each print (rule P) | 36.9 \| 47.4 | 15.7 \| 9.6 | 47.4 \| 43.0 |
| W, first form: a later print, or 1 ms after the first print | 90.8 \| 93.0 | 3.1 \| 0.8 | 6.1 \| 6.1 |
| W, 2 ms after the first | 99.0 \| 99.5 | 0.7 \| 0.2 | 0.3 \| 0.3 |
| W, 3 ms after the first | 99.7 \| 99.8 | 0.3 \| 0.1 | 0 \| 0.1 |
| **the robot's rule (W'): a later print, or 1 ms after the last print heard of that ms** | **98.6 \| 98.8** | 1.0 \| 0.4 | 0.3 \| 0.7 |
| W', or a quote with a later stamp | 94.9 \| 96.2 | 1.4 \| 0.6 | 3.8 \| 3.2 |

**Table C.** The mixture, **model**: each second of sending draws the lateness one of the November sends had plus 0.6 ms for the order, and takes the lot from the stored 3 / 4 / 6 / 8 ms table that covers that arrival; mean of 8 draws; 1 October - 18 December; fall % / risk-reward / $.

| model | version 4 | C |
|---|---|---|
| the stored 4 ms row | 7.14 / 2.15 / 1 370 | 5.88 / 2.04 / 1 701 |
| *beside the exchange* (the recorder's lateness less 1.1 ms), model | | |
| a robot that knows the ms is over | 6.03 / 2.22 / 1 509 | 5.87 / 2.11 / 2 021 |
| **W', model** | **6.06 / 2.22 / 1 486** | **6.01 / 2.09 / 1 948** |
| W, 2 ms, model | 6.04 / 2.20 / 1 462 | 6.07 / 2.08 / 1 906 |
| W, first form, model | 6.44 / 2.18 / 1 369 | 6.05 / 2.06 / 1 822 |
| *as the recorder heard it* (also: beside the exchange with 1.1 ms of the robot's own work), model | | |
| a robot that knows the ms is over | 6.64 / 2.16 / 1 361 | 6.67 / 2.02 / 1 729 |
| **W', model** | **6.56 / 2.12 / 1 328** | **6.80 / 2.01 / 1 608** |
| W, 2 ms, model | 6.80 / 2.13 / 1 285 | 6.88 / 1.99 / 1 560 |
| W, first form, model | 6.99 / 2.13 / 1 261 | 6.98 / 1.99 / 1 540 |

## The robot that waits: rule W (written before any number of it)

W = send when a print of a later ms arrives, or 1 ms after the last message heard of the bounce's ms by the robot's own clock, whichever is first. (First form, as written before the numbers: «or 1 ms after the first message of the bounce's ms»; 90.8 | 93.0 of 100 sends equal to the engine's.) It decides on what is in hand and costs at most one ms of road over the present rule. A ms whose prints stop for more than 1 ms on their way to the robot is cut short: 1.4 | 1.2 of 100 sends differ from the engine's (table A).

No new run: a road of n ms under W is at worst the present rule's n + 1 ms, so the stored 3, 4 and 6 ms rows bound it.

### The bound (stored rows of the present rule; nothing new run)

**W stands inside the 4 ms we charge at a measured road under 4 ms (an arrival before 5.0): the quiet minute (2.2 ms) and the middle of a crowd (2.7 ms), not the crowd's 75th of 100 (about 5 ms, `launch.md`), where W is a 6 ms road.**

| $ (largest fall %), one deposit a row | 3 ms | 4 ms | 6 ms |
|---|---|---|---|
| version 4, February - July | 4 948 (6.03) | 4 387 (7.11) | 3 489 (7.94) |
| version 4, August - September | 1 560 (5.86) | 1 253 (6.38) | 765 (8.32) |
| version 4, 1 October - 18 December | 1 678 (4.95) | 1 370 (7.14) | 843 (7.97) |
| version 4, 19 - 29 December | 155 (6.03) | 136 (5.59) | 174 (3.76) |
| version 4, 72 days | 1 715 (6.03) | 1 388 (6.38) | 939 (8.32) |
| version 4, 1 February - 29 December | 8 345 (6.06) | 7 151 (7.17) | 5 228 (8.34) |
| C, February - July | 9 199 (7.16) | 8 170 (7.17) | 6 514 (7.32) |
| C, August - September | 2 333 (6.39) | 1 762 (6.73) | 781 (13.52) |
| C, 1 October - 18 December | 2 243 (5.17) | 1 701 (5.88) | 868 (7.72) |
| C, 19 - 29 December | 310 (3.25) | 235 (4.47) | 168 (5.43) |
| C, 72 days | 2 643 (6.39) | 1 997 (6.73) | 903 (13.52) |
| C, 1 February - 29 December | 14 085 (7.16) | 11 862 (7.25) | 8 301 (13.52) |

- The stored roads are 3, 4, 6 and 8 ms; 5 ms is not among them and is read on the 6 ms row: a 2.7 ms road under W is 3.7 ms at most and stands inside the 3 ms row.
- On a print 72 % of the next ms come within 1 ms (table above): there W sends on the print, earlier than its clock.

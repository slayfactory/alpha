# TK-1125: 30 December 2026 (card В-400), and the faster new-day chain

Owner words (31.12.2026): «почему по 18 декабря?) ты даун? я сколько раз просил считать по вчера» · «почему так много времени тратится? можно ли то что делается ускорить кратно? заебался ждать всего».

A new day is loaded with the next count for every variant; nothing is chosen on it. 500 $ fixed at 1x, road 4 ms, launch brake on, four grids / 4. No day of 2025 is opened. Branch `t3/tk1125-dec30`.

## The faster chain, proved on 29 December

The same day loaded again into its own directory (`/dev/shm/tk1125-day29b`), against the stored run of 30.12.

| step | old, s | new, s | what changed |
|---|---|---|---|
| data | 141 | 143 | - |
| list | 172 | 176 | - |
| engine | 540 | 382 | four grids' gaps side by side |
| minute bars | 2 127 | 15 | from the tape, the archive's klines are not waited for |
| walk | 639 | 155 | only the new lots are walked (570 of 18 444), the rest taken from the run before |
| count | 1 218 | 574 | ranges and the two cells read side by side; the size plan's files in the same reading |
| read | 800 (beside) | 38 | no reading of its own |
| export | 828 | 244 | per-trade and volume caches of the run before |
| stage | 63 | 68 | - |
| the whole chain | 5 735 | 1 900 (31.7 min) | target of 25 minutes not met |

Every output table and every file of the page's data equals the stored one, byte for byte, but:

- `trades/index.json` of the four books: the field `v` alone (the time of the export);
- `pass/all/exits.tsv`: the list of exits to warm holds the new lots alone (130 lines against 3 731), by design;
- 29 files of `data/book`: not built again, because the live page holds them since 29.12 was published (each equal to the stored one).

**The minute bars against the archive's klines:** of the 639 bar files one differs from the stored run's, TAKEUSDT's: the stored run had read the prints for 28.12, whose kline was out by the second load. No output row differs.

**After the proof the count step was changed again for memory** (below): one range at a time, under 8 GB. Its time on 30.12 is in the next section.

## Rows through 30 December (sent orders hold room)

`alpha-rows`, one deposit, judged at the send, every sent order holding its room. Cells: largest fall % of 500 $ / risk-reward / $ / lots a grid. A is a label row (`room-left.md`). Corrected on 1.01.2027: the row «version 4» here was counted with unfilled orders holding nothing (about 1 % more $; fall and risk-reward of the whole do not move), see `dec31.md`.

### In all, December, 30 December alone

| row | 1.02 - 30.12 | 1.12 - 30.12 | 30.12 alone |
|---|---|---|---|
| C | 7.27 % / 1.85 / 11 780 / 5383 | 5.80 % / 1.67 / 557 / 344 | 1.52 % / 2.41 / 49 / 23 |
| B | 7.83 % / 1.86 / 12 489 / 5863 | 5.80 % / 1.71 / 577 / 377 | 1.52 % / 2.83 / 47 / 26 |
| version 4 | 7.17 % / 2.00 / 7 150 / 2607 | 7.14 % / 1.74 / 319 / 195 | 3.93 % / 3.24 / -1 / 9 |
| A (label) | 8.70 % / 1.87 / 12 968 / 5908 | 5.80 % / 1.72 / 587 / 380 | 1.52 % / 2.79 / 46 / 26 |

Long:

| row | 1.02 - 30.12 | 1.12 - 30.12 | 30.12 alone |
|---|---|---|---|
| C | 7.16 % / 1.84 / 8 152 / 3412 | 6.11 % / 1.73 / 296 / 169 | 2.88 % / 2.73 / 21 / 14 |
| B | 7.81 % / 1.85 / 8 583 / 3704 | 6.54 % / 1.79 / 304 / 184 | 3.33 % / 3.05 / 19 / 16 |
| version 4 | 6.96 % / 2.00 / 4 705 / 1553 | 5.50 % / 1.85 / 188 / 97 | 2.63 % / 1.88 / -8 / 6 |
| A (label) | 9.11 % / 1.86 / 8 867 / 3728 | 6.42 % / 1.80 / 314 / 184 | 3.40 % / 3.00 / 18 / 16 |

Short:

| row | 1.02 - 30.12 | 1.12 - 30.12 | 30.12 alone |
|---|---|---|---|
| C | 8.16 % / 1.84 / 3 628 / 1971 | 3.77 % / 1.62 / 262 / 175 | 1.31 % / 1.93 / 28 / 9 |
| B | 7.92 % / 1.84 / 3 906 / 2159 | 3.77 % / 1.66 / 274 / 193 | 1.31 % / 2.53 / 28 / 10 |
| version 4 | 6.57 % / 1.98 / 2 445 / 1054 | 3.28 % / 1.64 / 130 / 98 | 1.38 % / 5.39 / 7 / 3 |
| A (label) | 7.59 % / 1.86 / 4 101 / 2180 | 3.77 % / 1.66 / 274 / 196 | 1.31 % / 2.50 / 28 / 10 |

### By month (fall % / risk-reward / $; December to the 30th)

All:

| month | C | B | version 4 |
|---|---|---|---|
| 02 | 4.64 % / 1.64 / 361 | 4.64 % / 1.59 / 391 | 4.86 % / 1.75 / 271 |
| 03 | 5.43 % / 1.98 / 683 | 5.43 % / 1.94 / 736 | 5.08 % / 2.15 / 485 |
| 04 | 6.99 % / 1.75 / 1 993 | 6.95 % / 1.79 / 2 100 | 5.86 % / 1.84 / 1 201 |
| 05 | 3.46 % / 1.92 / 1 645 | 3.82 % / 1.90 / 1 696 | 4.54 % / 1.85 / 834 |
| 06 | 3.56 % / 2.06 / 2 302 | 3.89 % / 2.05 / 2 366 | 4.64 % / 2.07 / 1 061 |
| 07 | 7.17 % / 1.89 / 1 147 | 7.83 % / 1.92 / 1 162 | 7.11 % / 2.12 / 523 |
| 08 | 5.91 % / 1.68 / 1 262 | 6.22 % / 1.71 / 1 322 | 5.71 % / 1.89 / 732 |
| 09 | 6.74 % / 1.61 / 500 | 6.45 % / 1.59 / 617 | 6.33 % / 1.84 / 518 |
| 10 | 5.84 % / 2.20 / 904 | 5.17 % / 2.22 / 1 025 | 5.68 % / 2.39 / 790 |
| 11 | 4.16 % / 2.17 / 426 | 4.01 % / 2.14 / 496 | 3.57 % / 2.56 / 417 |
| 12 | 5.80 % / 1.67 / 557 | 5.80 % / 1.71 / 577 | 7.14 % / 1.74 / 319 |

Long:

| month | C | B | version 4 |
|---|---|---|---|
| 02 | 2.24 % / 1.79 / 262 | 2.24 % / 1.78 / 283 | 1.97 % / 1.80 / 182 |
| 03 | 4.74 % / 1.92 / 425 | 4.73 % / 1.87 / 455 | 3.68 % / 2.18 / 320 |
| 04 | 4.68 % / 1.74 / 1 404 | 4.71 % / 1.81 / 1 478 | 6.12 % / 1.85 / 730 |
| 05 | 4.48 % / 1.98 / 1 292 | 4.20 % / 1.97 / 1 328 | 3.25 % / 1.91 / 640 |
| 06 | 3.73 % / 2.12 / 1 592 | 3.73 % / 2.10 / 1 633 | 5.62 % / 2.03 / 690 |
| 07 | 7.16 % / 1.76 / 897 | 7.81 % / 1.80 / 911 | 6.96 % / 1.95 / 359 |
| 08 | 4.95 % / 1.67 / 923 | 4.95 % / 1.70 / 967 | 4.68 % / 2.03 / 573 |
| 09 | 6.40 % / 1.48 / 254 | 6.45 % / 1.48 / 334 | 5.84 % / 1.68 / 306 |
| 10 | 3.99 % / 2.45 / 627 | 4.32 % / 2.45 / 671 | 6.35 % / 2.67 / 505 |
| 11 | 4.02 % / 1.88 / 180 | 3.71 % / 1.81 / 219 | 1.98 % / 2.34 / 211 |
| 12 | 6.11 % / 1.73 / 296 | 6.54 % / 1.79 / 304 | 5.50 % / 1.85 / 188 |

Short:

| month | C | B | version 4 |
|---|---|---|---|
| 02 | 5.50 % / 1.49 / 99 | 5.50 % / 1.38 / 108 | 4.45 % / 1.70 / 89 |
| 03 | 4.78 % / 2.06 / 259 | 4.78 % / 2.06 / 280 | 5.02 % / 2.07 / 165 |
| 04 | 6.98 % / 1.74 / 589 | 6.62 % / 1.75 / 622 | 4.22 % / 1.83 / 470 |
| 05 | 2.64 % / 1.74 / 353 | 2.87 % / 1.68 / 367 | 2.96 % / 1.66 / 194 |
| 06 | 2.87 % / 1.94 / 711 | 2.87 % / 1.93 / 733 | 3.22 % / 2.11 / 370 |
| 07 | 4.14 % / 2.12 / 250 | 4.14 % / 2.13 / 251 | 6.57 % / 2.58 / 164 |
| 08 | 3.70 % / 1.68 / 338 | 3.77 % / 1.70 / 355 | 3.33 % / 1.56 / 158 |
| 09 | 8.16 % / 1.90 / 245 | 7.92 % / 1.82 / 283 | 3.76 % / 2.22 / 212 |
| 10 | 5.98 % / 1.90 / 276 | 5.23 % / 1.95 / 354 | 5.23 % / 2.09 / 285 |
| 11 | 3.71 % / 2.48 / 246 | 3.41 % / 2.51 / 278 | 2.76 % / 2.79 / 206 |
| 12 | 3.77 % / 1.62 / 262 | 3.77 % / 1.66 / 274 | 3.28 % / 1.64 / 130 |

## The site's figures (published)

| version | $ on the page through 30.12 | 30.12, $ |
|---|---|---|
| 1 | 3 725.31 | -47.57 |
| 2 | 4 777.17 | -46.27 |
| 3 | 7 205.97 | -46.27 |
| 4 | 7 731.39 | -0.61 |

Published 31.12 at 11:22 UTC (`publish.sh`, 32 s): the live set before it is proved on the box, 19 tick files, the stage removed; the verifier's word before it: SITE GO, LAND on `c09f8f0b9`. The page's counter takes the engine's lots and holds no sent order, so its version 4 differs from the row above.

Not computed: versions 1 - 4 from 1 February under the launch brake with months (`dec28 year`) through 30.12 - that reading was killed by its 8 GB cap.

## Gate

- Engine, on the run before: EQUAL, no new row under the cut; fills, `rr-lots`, `blow-orders`: 0 gone on the four grids.
- Walked exits: 12 382 rows before, 0 gone, 164 new.
- The page's lots of versions 1 - 4 (6 151 / 6 643 / 6 643 / 6 643 before): 0 gone, 0 new before 30.12 (GMT+4).
- The page's counter against the reader: 7 128 rows, 0 different.

## The older days' shift

The older days moved by cents: 15 / 20 / 20 / 20 lines of versions 1 - 4 differ (version 4: +0.04 $ on 7 731.97 $). The verifier's cause: the lots of 1.10 - 20.12 without an exit book pay the mean of the worst quarter over the range, and the range grew by a day (-0.935 .. +0.435 bps by volume band).

Two gaps of the check:

- `--one-by-one` (the low-memory reading used on 30.12) was not run against the parallel mode on one input;
- the coins without a fill, and grids 250 / 500 / 750, were not replayed from the tape.

## The load of 30 December: time and memory

The archive's files came out at 08:16 UTC. Steps, s: data 182, list 177, engine 430, walk 148, count 1 633, read 38, export 556, stage 68: about 54 minutes of work. The count was killed twice before it fitted (all ranges at once took 20.6 GB at 08:35; then 8 GB was passed while the books were written). Under the cap of 8 GB and 4 threads it reads one range at a time (6.2 GB of anonymous memory at the peak) and one book is exported at a time: both cost time against the proof's 574 s and 244 s. Minute bars: MAGMAUSDT, MAVIAUSDT, RONINUSDT and RVNUSDT had no kline of 30.12 and the prints were read; not compared since.

## How

`tools/p42/tk1125/new-day/`: `wait.sh` / `day.sh` (the chain to the staged site), `rows.sh` (the rows beside the versions; `page.py` prints them), `compare.sh` (two runs file by file). C = `d4 life=40 caps=300 room=500 resting=on`, B = the same with `beside=pair`, A = with `beside=room` (`room-left.md`), judged at the send, `alpha-rows --blows`.

## Dead links after the removals (31.12)

- Removed (UTC): `day28` 09:52 - 09:53; `day29b` and `dec28` 11:39 - 11:42. Every step of 30 December had ended by 11:37; nothing linked into `day28`. The December tables were written at 11:10.
- 19 - 29 December, stored run of 29.12 -> last run: exits 1 198 | 1 198 rows (1 186 walked, 12 no answer), rows identical; sends 2 058 | 2 058, identical; lot rows 464 | 464, 8 differ.
- The 8: two sends with no picture of the book on 20.12 (BTWUSDT stick, TAKEUSDT version 4), four grids each. The charge for such an exit is the mean of the worst quarter of its band over the range read, and the range grew by 30.12: +21.78 and +6.45 bps. Not the links, not `aad4dd949` (0 empty books here). With the old 8 the rows move by at most 0.2 $.
- `day30` held 11 502 dead links (6 168 under `pass/`, 5 334 under `rows/` through them), all from `day29b`, `dec28`: 2 818 to `/data/tk1125/book-store`, 302 to `newdays`, 2 852 copied from `/tmp/tk1125-exam2`, 196 copied from the two archives on the box. After: 0.
- Guard: `data.sh` and `run.sh` stop on a dead link anywhere in `PREV` (`env.sh`, `base_links`); old chain directories go by `new-day/drop.sh`, which refuses while a link outside them points in.
- Left: the old `/dev/shm/tk1125-day29` holds 6 086 dead links; not a base of any run of 30 December, but the doubling's dry proof `t18` (11:53 - 12:38) read its books through them (`BOOKSFROM`), 38 files compared, bad=1: it counts only after a repeat on a repaired store. The 31.12 load needs `PREV=/dev/shm/tk1125-day30`: the default names the removed `dec28`, so it stops.

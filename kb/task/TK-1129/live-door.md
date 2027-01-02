# TK-1129: the exchange's door as the bot's live records show it (2.01.2027)

Repeat items 1 - 2 later (srv, no key): `bash /root/tk1129-door/src/tools/p42/tk1129/live-door.sh` -> `/root/tk1129-door/out/`
(build: `live-door-build.sh`; year shares: `xlive year`, `xlive shares`, `looks/src/bin/xlive.rs`).

## Answer

**The door fitted on the live dummies does not move the one the year is counted with (4 ms up to 294 prints of the coin in the
10 ms before, 11 above), so the year stays 4 615 $ (version 4) | 8 334 $ (C) by the engine's exits (5 517 | 9 955 $ by the
reader's kinder ones): the thesis («the live wait is shorter») is not confirmed on 29 dummies. Above 294: 4 orders, 6 / 6 / 11 /
46 ms, middle 6 - 11: too few to fit; 11 ms is kept, not found. The storm seconds, where the long waits sit (mostly our hearing
of the print, not the queue): storm alone 229 | 344 $ a year (4a, engine's exits); the busy seconds' late share is not counted.**

One real entry, read another way (bounds, not a stamp; [first-trade.md](first-trade.md)): on 2.01 04:33:46 UTC, in a crowd of
1 146 raw prints, it stood in the book between 9 and 17 ms after its signal. A fifth order of the group above 294; with it the
middle of five is 9 - 11 ms.

**E** = the exchange's stamp of our order - the stamp of the print that made us send (news + inside + road + queue), the span
of the engine's entry delay. Both stamps are whole ms. **Measured** = 29 dummies (1 - 2.01), not one entry: the bot's files hold
no order stamp for a real entry. **Model** = every money number.

## The door, ms (E of the dummies): n / middle / 90 of 100 / worst / hard

Hard = the middle of the worst third. Coin = aggregate prints in the 10 ms before the signal; market = raw prints of the full
line in the signal's second. Every cell: `live-door/door.tsv`.

| coin \ market | all | under 10k | 10k - 30k | 30k and more (storm) |
|---|---|---|---|---|
| all | 29 / 4 / 235 / 446 / 58 | 12 / 4 / 6 / 11 / 6 | 7 / 12 / 56 / 58 / 56 | 6 / 323 / 446 / 446 / 446 |
| 0 - 10 | 5 / 235 / 446 / 446 / 446 | none | 1 / 3 | 3 / 323 / 446 / 446 / 446 |
| 11 - 83 | 12 / 4 / 56 / 58 / 56 | 6 / 2 / 4 / 4 / 4 | 3 / 56 / 58 / 58 / 58 | 1 / 4 |
| 84 - 294 | 8 / 5 / 22 / 421 / 22 | 4 / 5 / 5 / 5 / 5 | 3 / 12 / 22 / 22 / 22 | 1 / 421 |
| over 294 | 4 / 11 / 46 / 46 / 46 | 2 / 11 / 11 / 11 / 11 | none | 1 / 46 |

- Four orders predate the line record (market unknown): E 2, 6, 3, 4. Over 294 has four orders, none over 655 prints.
- **Exits** (conditional order, touch -> its stamp): 0 - 1 ms, n = 4, no storm second. Placing it (another road): 7 - 30 ms, 123 - 445 in storms.
- **Storm orders:** E 235 = news 91 + send -> stamp 143 (ACU); 323 = 101 + 220 (LIT); 421, 446 = news 420, 446; 46 = 28 + 18 (RIVER); 4. Queue long in 3 of 6.
- Usual seconds, send -> stamp over 2 ms: 2.5 (XAI), 3.5, 3.6, 8.3. Probe (no signal): 72 of 74 `order.place` within 2 ms, two at 19 and 23.

## Against the hand count of the 28 cold dummies

At most 1.6 ms: **21 of the first 28** (22 of 29), storm 143 and 220 ms - the same. The three crowded (BAN / MAGMA / BICO): 3.5 / 8.3 / 3.6 ms
against 3.0 / 7.8 / 3.1; prints 1 141 / 916 / 1 111 raw (535 / 655 / 355 aggregate) against 939 / 917 / 1 246 (another window, not traced).

## How often the year stands in each group (version 4, 1.02 - 31.12.2026)

6 381 distinct (coin, ms) of the stored 4 ms sends (round 3: 6 776 sends, not traced). Both counts exact on the tick store (the signal's
calendar second, prints after it included); the market bounds are turned into store prints by **k = 0.36** (aggregate / raw 0.41 of the
live windows, p10 - p90 0.25 - 0.66, x the pool's share 0.87). **k is the weak number**, not checked on a whole second: storm is 2.9 - 13.8 %.

| share of signals, % | under 10k | 10k - 30k | storm | all |
|---|---|---|---|---|
| 0 - 10 | 5.5 | 1.6 | 4.1 | 11.3 |
| 11 - 83 | 16.6 | 3.7 | 1.4 | 21.8 |
| 84 - 294 | 22.8 | 4.6 | 1.1 | 28.6 |
| over 294 | 22.6 | 14.4 | 1.1 | 38.2 |
| **all, k = 0.36** | **67.5** | **24.4** | **7.9** | 100 |
| all, k = 0.22 | 43.1 | 42.9 | 13.8 | 100 |
| all, k = 0.575 | 82.9 | 14.0 | 2.9 | 100 |

## The year by the live door (item 4)

**Middle = today's door: nothing moves. Hard: version 4 2 078 | 1 668 $, C 2 704 | 1 937 $ against 5 517 and 9 955.** Limit stop,
the reader's exits (`money-by-ms.md`), every order of the year waiting the hard value - a bound, not a forecast: fills at 22 / 58 ms
are the prints model's. The tool needs crowd >= calm, so the crowd's 11 | 46 were raised to 22 | 58. Fall % / R:R / $ / lots.

| version and door, span | all | long | short |
|---|---|---|---|
| version 4, middle (4, 11), year | 7.39 / 1.97 / 5517 / 2130 | 6.49 / 2.09 / 3984 / 1305 | 6.76 / 1.74 / 1534 / 825 |
| version 4, middle (4, 11), Feb - Jul | 7.25 / 1.95 / 3462 / 1272 | 6.49 / 2.03 / 2522 / 791 | 6.76 / 1.76 / 940 / 481 |
| version 4, middle (4, 11), 1.10 - 18.12 | 5.70 / 2.08 / 982 / 359 | 5.05 / 2.46 / 670 / 176 | 5.19 / 1.72 / 312 / 183 |
| version 4, hard, usual seconds (22, 22), year | 8.04 / 1.66 / 2078 / 1296 | 7.07 / 1.66 / 1245 / 729 | 7.44 / 1.66 / 833 / 568 |
| version 4, hard, usual seconds (22, 22), Feb - Jul | 8.04 / 1.53 / 1030 / 716 | 7.07 / 1.47 / 584 / 394 | 7.44 / 1.60 / 446 / 322 |
| version 4, hard, usual seconds (22, 22), 1.10 - 18.12 | 7.02 / 2.07 / 575 / 223 | 3.57 / 2.48 / 403 / 112 | 6.98 / 1.68 / 172 / 111 |
| version 4, hard, all seconds (58, 58), year | 7.72 / 1.77 / 1668 / 1060 | 8.89 / 1.81 / 985 / 611 | 7.34 / 1.73 / 683 / 449 |
| version 4, middle, our own sale as the stop, year | 8.93 / 1.82 / 5065 / 2136 | 7.29 / 1.91 / 3669 / 1310 | 7.40 / 1.64 / 1396 / 826 |
| C, middle (4, 11), year | 8.19 / 1.82 / 9955 / 4254 | 7.36 / 1.89 / 7481 / 2837 | 7.16 / 1.66 / 2474 / 1417 |
| C, middle (4, 11), Feb - Jul | 6.95 / 1.81 / 7250 / 2750 | 7.36 / 1.88 / 5530 / 1888 | 7.16 / 1.63 / 1720 / 862 |
| C, middle (4, 11), 1.10 - 18.12 | 6.62 / 1.99 / 1225 / 582 | 4.09 / 2.06 / 910 / 314 | 5.31 / 1.87 / 315 / 268 |
| C, hard, usual seconds (22, 22), year | 8.44 / 1.66 / 2704 / 1937 | 8.24 / 1.68 / 1703 / 1137 | 7.25 / 1.62 / 1001 / 800 |
| C, hard, usual seconds (22, 22), Feb - Jul | 8.38 / 1.56 / 1362 / 1086 | 7.49 / 1.55 / 843 / 642 | 6.77 / 1.59 / 519 / 444 |
| C, hard, usual seconds (22, 22), 1.10 - 18.12 | 6.36 / 1.95 / 774 / 334 | 7.09 / 2.18 / 576 / 178 | 7.25 / 1.66 / 198 / 156 |
| C, hard, all seconds (58, 58), year | 8.93 / 1.81 / 1937 / 1456 | 8.72 / 1.84 / 1131 / 885 | 7.83 / 1.75 / 806 / 572 |
| C, middle, our own sale as the stop, year | 9.16 / 1.66 / 9169 / 4186 | 7.64 / 1.70 / 6898 / 2787 | 6.74 / 1.56 / 2271 / 1399 |

$ by month of exit, limit stop (hard-all's February - October spans and every fall / R:R: `live-door/money-rows.tsv`):

| | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| version 4, 4,11 | 270 | 300 | 924 | 723 | 775 | 470 | 634 | 229 | 519 | 194 | 480 |
| version 4, 22,22 | 194 | 66 | 302 | 245 | 132 | 91 | 284 | 176 | 342 | 65 | 182 |
| version 4, 58,58 | 120 | 66 | 319 | 158 | 78 | 2 | 168 | 162 | 356 | 37 | 201 |
| C, 4,11 | 381 | 507 | 1899 | 1525 | 1850 | 1087 | 1050 | 186 | 658 | 241 | 570 |
| C, 22,22 | 214 | 52 | 390 | 331 | 285 | 90 | 365 | 204 | 451 | 104 | 218 |
| C, 58,58 | 144 | 31 | 456 | 224 | 100 | -7 | 163 | 167 | 377 | 93 | 189 |

## 4a - 4b. What the storm seconds are worth (year, door 4 / 11 ms, the engine's exits)

**Storm seconds (k = 0.36) are worth 229 $ a year of version 4 (39 - 389 $ by k) and 344 $ of C (130 - 716): storm alone, the busy seconds' late share is not counted;
with those signals not sent the year is 4 386 $ and 7 990 $** (limit stop; own sale: 3 262 and 6 248 $). Each row: its own deposit with only that
group removed, so $ do not add up across rows. The base here (4 615 $) is replaced: the reader sold the stop on the exchange at the bounce behind the touch; paid at its level the year is version 4 2 904 $, C 5 879, C half 5 610 ([stop-further.md](stop-further.md)).

| limit stop: version 4, then C | all | long | short |
|---|---|---|---|
| every signal | 8.27 / 1.80 / 4615 / 2153 | 7.11 / 1.92 / 3366 / 1327 | 11.07 / 1.58 / 1249 / 826 |
| without under 10k | 8.43 / 1.87 / 1363 / 953 | 6.02 / 2.11 / 918 / 515 | 9.55 / 1.61 / 445 / 438 |
| without 10k - 30k | 7.04 / 1.81 / 3708 / 1370 | 6.74 / 1.90 / 2891 / 934 | 6.58 / 1.58 / 816 / 437 |
| **without storm, k 0.36** | 8.02 / 1.78 / 4386 / 1992 | 7.11 / 1.87 / 3129 / 1218 | 8.63 / 1.62 / 1257 / 775 |
| without storm, k 0.22 | 7.99 / 1.85 / 4226 / 1792 | 7.11 / 1.93 / 3032 / 1132 | 5.30 / 1.68 / 1194 / 660 |
| without storm, k 0.575 | 8.56 / 1.80 / 4577 / 2096 | 7.11 / 1.92 / 3314 / 1291 | 11.42 / 1.60 / 1263 / 805 |
| **C**, every signal | 9.69 / 1.68 / 8335 / 4277 | 11.39 / 1.77 / 6369 / 2857 | 12.86 / 1.50 / 1966 / 1420 |
| without under 10k | 9.17 / 1.68 / 1551 / 1450 | 6.56 / 1.79 / 1027 / 817 | 11.43 / 1.54 / 524 / 633 |
| without 10k - 30k | 8.81 / 1.69 / 7139 / 3101 | 7.20 / 1.78 / 5736 / 2246 | 6.78 / 1.45 / 1404 / 855 |
| **without storm, k 0.36** | 8.39 / 1.69 / 7990 / 4043 | 10.72 / 1.75 / 6065 / 2693 | 10.93 / 1.53 / 1926 / 1351 |
| without storm, k 0.22 | 8.54 / 1.72 / 7619 / 3778 | 11.62 / 1.77 / 5760 / 2573 | 7.00 / 1.59 / 1859 / 1205 |
| without storm, k 0.575 | 9.89 / 1.69 / 8205 / 4197 | 12.34 / 1.76 / 6272 / 2806 | 12.11 / 1.52 / 1933 / 1391 |

- 0 lots unmatched; `live-door/cut-rows.tsv`. «Not sent» = the live bot's rule for news over 16 ms late (`main_loop.rs` `late_ms`): 5 of 6
  storm dummies were later; a storm signal heard in time is sent, so that row is the lower end.
- The busy seconds (10k - 30k) have late ones too: 3 of their 7 dummies heard the print over 16 ms late (CETUS 55.2, INX 56.7,
  ZKP 20.9 ms). That group is worth 908 $ (version 4) and 1 195 $ (C) by the table above; its late share is not counted.

## Not checked

- No entry or exit order of the bot has a stamp in its files: the door is the dummies' (an ordinary order by WebSocket, 3 % off).
- 29 dummies in two days, one of them the first; the groups' bounds for the market (10k, 30k) were set after seeing them.
- `xdoor money` knows a door by the coin's crowd only: no storm door. Full tables: `live-door/`.

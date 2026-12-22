# TK-1125: exit by the state of the position - the reading of run PS-1461 (H-466), 22.12.2026

Critic 22.12: FIX, 10 items, all applied here; every number recounted equal (`docs/research/reviews/tk1125-critic-2026-12-22-state-exit-reading.md`). The code (`t3/tk1125-state-exit` @ c0c974c2f, binary built from 1f9c5c586) waits for the verifier. Full print: `state-exit-read.txt`; rule: `state-exit-prereg.md` § 4 and `state-exit-amendment-1.md`. Seen days 01.10 - 18.12.2026, four phases, $ a phase, LYNUSDT out, every rung 500 $. Fees 1.4 / 3.5 bps and 2 ticks; exits at the model price, § 6 walks them through the vendor's book.

## 1. Gates
A1 = stored 4000 and B1 = stored 4030, lot for lot, all four phases; the state key with «leave at once» = A1, 13 971 of 13 971 lots. In minus at the break A2 - A1 differs on 14 lots in all four phases (3.5 a phase), all of them lots that joined a handed position: +3.4 $ a phase; the 17 handed siblings of the joined lots -19 $ a phase. § 4 (a) is exactly 0 on the rest: not a bug.

## 2. Live book (part B)
| cell | exit of a position in plus | $ a phase | Oct / Nov / Dec | long | short | minus B1 |
|---|---|---|---|---|---|---|
| B1 | 6/52/21 for all | +2 245 | +431 / +405 / +1 409 | +1 711 | +534 | |
| **B2z** | → flow MACD, leaves at the first bar in minus | +3 018 | +725 / +955 / +1 338 | | | **+773** [208 .. 1 371]; +293 / +550 / -70 |
| B2 | → flow MACD | +3 224 | +884 / +1 000 / +1 341 | +2 119 | +1 105 | +980 [433 .. 1 587]; +453 / +595 / -68; 207 $ of it is waiting in minus, 177 of them short |
| B3 | → three weaker bars | +2 909 | +594 / +761 / +1 553 | +2 107 | +802 | +664 [300 .. 1 035]; +163 / +356 / +145 |
| B4 | → 12/104/42 | +2 668 | +516 / +769 / +1 384 | +2 021 | +647 | +423 [-5 .. 852]; the scan had +917: the engine takes away 494 $, its second exit is not the scan's (any colour) |
| B2L | as B2, by each lot's own price | +3 287 | +982 / +962 / +1 343 | +2 096 | +1 192 | +1 043 [464 .. 1 620]; +550 / +557 / -65 |

- **Headline +773 $ (B2z): no waiting in minus** (В-363 says «запрещено», «below one half» was our bar).
- B2 without its best 3 coins +424 [-49 .. 872], without the best 10 events +570 [100 .. 1 018]. B2z: +279 [-164 .. 706] and +364 [-143 .. 823].
- December: a longer hold was not paid at all in that month (a fixed 6 s gives -6.5 bps against +9.9 / +14.5), on shorts it turned back. B3 leaves after 1 s and is above zero in all three months and four phases: an equal, not the second of three.
- The book becomes more even: B1 makes 63 % of its money in December, B2 42 %.
- 12/104/42 for ALL positions is stored cell 4005, +4 088 $: its gain includes waiting in minus, and it has free re-entry.

## 3. Labels by § 4
- **Engine against the scan:** A2 - A1 on positions in plus +9.28 bps [4.4 .. 14.3], the scan had +8.4 [4.4 .. 12.5] → «repeats on seen days». A3 the same; A4 does not (above).
- **Does the signal know more than a clock of the same holds:** A2 +4.17 bps [2.06 .. 6.36], A3 +3.32 [1.90 .. 4.82] → «something beyond the hold on seen days»; A4 +0.74 [-1.28 .. 2.46] → «not visible». Of the +9.28 bps of A2 5.12 come from holding longer and 4.17 from the signal. **A plain fixed hold of 8 s (A10) makes the same money:** +2 769 $ against +2 679, -90 [-475 .. 259]; what the signal buys is less sitting in minus: 19 % of handed lots against 32 %, 8 stops against 121, worst 5 % -5.31 against -5.51 %. Long: A2 +1.48 [-1.21 .. 3.73] «not visible (sees 3.6 or more)», short +7.04 [2.57 .. 11.69]; the difference of the sides is [-11.5 .. 0.1].
- **Sitting through a loss:** 12 % of the gain of A2, 7 % of A3, 21 % of B2 (short 31 %). Handed lots that never closed a bar in minus +1 918 $, those that did -942 $.
- **МПП / МПУ** (% of the position): B1 1.16 / -0.91, worst 5 % -5.30, worst 1 % -9.56; B2 1.31 / -0.93, -5.33, -9.58; B2L 1.33 / -0.95, -5.39, -9.71. Wins 60.3 → 56.4 %; 398 handed lots a phase end in minus (-972 $, in B1 they made +204): fewer, larger wins.
- **Avalanches are the same by construction**: a position in minus at the break has the same exit in both cells (1 562 lots a phase, -8 730 $). Nothing in this run works on them.
- **Sides (amendment 1):** the gain differs by side by [-8.6 .. 5.2] bps for A2, [-3.0 .. 4.8] for A3 → one setting, two ledgers.

## 4. Deposit 500 $, one order at a time
Seen days; resting margin, cancelling the other orders in time and larger slippage are not modelled: after 48 - 52 % of the taken fills another rung of the same coin fills within 10 ms, so the table is for an account that can hold ONE rung. The «reverse order of names» control is blind (no millisecond has fills of two coins).

| book | phase | 500 $ fixed, $ | Oct / Nov / Dec | drawdown | bps taken / all | taken | with reinvesting, end $ [day band] | drawdown | without the best 10 trades / 3 days |
|---|---|---|---|---|---|---|---|---|---|
| B1 all | 0 | +548 | +7 / +3 / +99 % | 66 % | 6.9 / 12.4 | 1703 of 3908 | 1221 [313 .. 5162] | 50 % | 730 / 811 |
| B1 all | 250 | +424 | +0 / -5 / +90 % | 51 % | 5.3 / 12.5 | 1749 of 3977 | 953 [252 .. 3562] | 45 % | 531 / 577 |
| B1 all | 500 | +372 | -36 / +10 / +101 % | 60 % | 4.4 / 10.1 | 1704 of 4043 | 859 [211 .. 3186] | 50 % | 519 / 543 |
| B1 all | 750 | +279 | +5 / -4 / +54 % | 52 % | 3.9 / 12.5 | 1681 of 3976 | 710 [198 .. 2728] | 46 % | 430 / 463 |
| B2L all | 0 | +804 | +19 / +52 / +90 % | 69 % | 10.0 / 18.2 | 1697 of 3908 | 1921 [518 .. 8697] | 52 % | 1136 / 1298 |
| B2L all | 250 | +623 | +11 / +38 / +76 % | 45 % | 7.6 / 17.4 | 1745 of 3976 | 1346 [395 .. 5000] | 38 % | 726 / 860 |
| B2L all | 500 | +536 | -17 / +29 / +95 % | 54 % | 6.4 / 15.3 | 1700 of 4042 | 1156 [267 .. 4909] | 45 % | 721 / 767 |
| B2L all | 750 | +425 | +26 / +12 / +48 % | 45 % | 5.6 / 17.8 | 1678 of 3976 | 920 [252 .. 3524] | 39 % | 566 / 613 |
| B1 long | 0 | +551 | +52 / +22 / +37 % | 20 % | 13.8 / 19.7 | 840 of 1915 | 1331 [706 .. 2963] | 21 % | 926 / 962 |
| B1 long | 250 | +602 | +57 / +33 / +31 % | 20 % | 14.4 / 21.3 | 874 of 1947 | 1466 [814 .. 3073] | 19 % | 910 / 1093 |
| B1 long | 500 | +563 | +35 / +38 / +40 % | 21 % | 13.8 / 17.4 | 833 of 1965 | 1356 [627 .. 3214] | 20 % | 888 / 993 |
| B1 long | 750 | +370 | +35 / +16 / +24 % | 25 % | 9.5 / 15.1 | 835 of 1954 | 924 [392 .. 2416] | 24 % | 610 / 650 |
| B2L long | 0 | +682 | +49 / +51 / +37 % | 20 % | 17.0 / 24.5 | 836 of 1915 | 1691 [922 .. 3952] | 19 % | 1127 / 1279 |
| B2L long | 250 | +751 | +60 / +65 / +25 % | 22 % | 17.7 / 25.2 | 870 of 1947 | 1939 [1064 .. 4126] | 21 % | 1126 / 1444 |
| B2L long | 500 | +656 | +48 / +45 / +38 % | 22 % | 16.1 / 21.3 | 830 of 1965 | 1600 [776 .. 3762] | 21 % | 1037 / 1197 |
| B2L long | 750 | +403 | +40 / +20 / +21 % | 22 % | 10.0 / 18.5 | 833 of 1954 | 965 [446 .. 2338] | 21 % | 635 / 722 |
| B1 short | 0 | -0 | -44 / -18 / +63 % | 81 % | 0.3 / 5.4 | 864 of 1993 | 449 [169 .. 1249] | 59 % | 283 / 340 |
| B1 short | 250 | -177 | -58 / -38 / +61 % | 111 % | -3.8 / 4.0 | 878 of 2030 | 322 [115 .. 862] | 70 % | 208 / 216 |
| B1 short | 500 | -188 | -71 / -28 / +62 % | 118 % | -4.5 / 3.1 | 872 of 2078 | 308 [101 .. 843] | 72 % | 202 / 234 |
| B1 short | 750 | -88 | -29 / -20 / +31 % | 73 % | -1.4 / 10.0 | 847 of 2022 | 373 [153 .. 962] | 57 % | 243 / 283 |
| B2L short | 0 | +129 | -29 / +1 / +54 % | 76 % | 3.4 / 12.0 | 862 of 1993 | 571 [202 .. 1658] | 55 % | 347 / 401 |
| B2L short | 250 | -125 | -51 / -27 / +53 % | 93 % | -2.5 / 9.9 | 878 of 2029 | 354 [128 .. 954] | 64 % | 222 / 250 |
| B2L short | 500 | -113 | -65 / -16 / +59 % | 107 % | -2.7 / 9.5 | 871 of 2077 | 356 [111 .. 1057] | 68 % | 234 / 262 |
| B2L short | 750 | +45 | -14 / -8 / +32 % | 53 % | 1.7 / 17.1 | 847 of 2022 | 484 [205 .. 1240] | 44 % | 318 / 360 |

- The account with both sides equals the sum of the two (they almost never meet in the slot). Long alone minus both: B1 +116 $ [-350 .. 612], B2L +26 [-458 .. 524]: not told apart in dollars.
- **Long alone is the evener one:** no month below zero in any phase, drawdown 20 - 25 % against 45 - 69 %. Short alone -16 $ [-511 .. 459] (B2L).
- «Two ledgers» = both run, 500 $ each, 1 000 $ in all. Dropping the shorts would be a choice made on these days: December paid both sides +77 % of 500 $, long alone +30 %.
- «Short loses» belongs to the one-slot rule: the slot takes the shallow rung in 71 - 73 % of the trades; in the whole book the shorts lose on the first two rungs (-241 $) and earn deeper (+774 $).

## 5. Drop basis (В-350)
| condition | whose | checked | rejects or labels |
|---|---|---|---|
| LYNUSDT out | his («это неторгуемо») | no | rejects |
| re-entry only on a new impulse (part B) | his word, our definition of new | no | rejects |
| fill cap by the volume through the limit | a fact of the tape | no | cuts the size |
| the engine's coin list and armed hours | ours, older runs | no here | rejects |
| no refills in part A | ours, for exact pairs | - | label only |
| long alone | ours, on these days | no | label only |

## 6. Exits through the vendor's real book
Every exit of part B walked through the vendor's book (`bank/scripts/obqs_read.py`, `bank/out/obqs_read.out`); a frozen feed (older than 2 s) keeps the model price; 99.8 % of the moments are known. $ a phase, seen days, 3-day blocks.

| exit | model | real book | Oct / Nov / Dec | minus B1, model | minus B1, real book |
|---|---|---|---|---|---|
| B1 6/52/21 for all | +2 245 | +1 051 [−1 169..3 182] | −182 +99 +1 134 | | |
| B2 plus → flow | +3 224 | +2 060 [−110..4 069] | +281 +697 +1 083 | +980 | **+1 009** [423..1 588] (+462 +598 −51) |
| B2z the same, nobody waits in minus | +3 018 | +1 845 [−361..3 853] | +122 +646 +1 077 | +773 | **+794** [193..1 360] (+304 +547 −57) |
| B3 plus → three weaker bars | +2 909 | +1 768 [−529..3 935] | −2 +466 +1 304 | +664 | +717 [345..1 076] (+180 +367 +170) |
| B4 plus → 12/104/42 | +2 668 | +1 499 [−637..3 533] | −77 +455 +1 121 | +423 | +448 [19..877] (+104 +356 −13) |
| B2L | +3 287 | +2 290 [119..4 299] | +452 +718 +1 120 | +1 043 | +1 239 [634..1 835] (+634 +619 −14) |

- The real book takes 1 000–1 200 $ a phase from every exit alike (B1 2 245 → 1 051, B2L 3 287 → 2 290), so the difference between the exits stays: the later exit does not cost more to walk.
- The level does not pass: only B2L has its interval above 0 with real exits (+119), and it is one of six cells.
- Longs: B1 +1 125, B2 +1 540 [35..2 903], B2z +1 504 [−8..2 872]. Shorts: B1 −74, B2 +520 [−871..1 798], B2z +341. Without the state exit the shorts of this book earn nothing at real prices.
- Without the best 3 coins: B2 − B1 +432 [−55..889], **B3 − B1 +406 [83..745]**, B2L +625 [175..1 050]: B3 (three weaker bars) is the sturdier one, positive in all three months (critic round 3: PASS, own walk equal on 42 514 exits).
- Exits by a stop use the book at the very millisecond of the stop, when it lags the tape most.
- Not in it: the delay of the robot's order, and the entry's queue.

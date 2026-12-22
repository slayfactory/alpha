# TK-1125: exit by the state of the position - the reading of run PS-1461 (H-466), 22.12.2026

Provisional: the code (`t3/tk1125-state-exit` @ c0c974c2f, binary built from 1f9c5c586) waits for the verifier, this page for the critic. Full print: `state-exit-read.txt`; rule: `state-exit-prereg.md` § 4 and `state-exit-amendment-1.md`. Seen days 01.10 - 18.12.2026, four phases, $ a phase, LYNUSDT out. Fees 1.4 / 3.5 bps and 2 ticks; exits in this print are at the model price, § 5 walks them through the vendor's book.

## 1. Gates
A1 = stored 4000 and B1 = stored 4030, lot for lot, all four phases; the state key with «leave at once» = A1, 13 971 of 13 971 lots. In minus at the break: A2 - A1 is not zero on 14 lots a phase (+3.4 $): 17 lots joined a handed position. By § 4 (a) any difference there is «a bug» unless a joined lot explains it; the critic is asked.

## 2. Live book (part B)
| cell | exit of a position in plus | $ a phase | Oct / Nov / Dec | long | short | minus B1 |
|---|---|---|---|---|---|---|
| B1 | 6/52/21 for all (the site's rule) | +2 245 | +431 / +405 / +1 409 | +1 711 | +534 | |
| **B2** | → flow MACD | +3 224 | +884 / +1 000 / +1 341 | +2 119 | +1 105 | **+980** [433 .. 1 587]; months +453 / +595 / -68; phases +1 040 / +949 / +899 / +1 031 |
| B3 | → three weaker bars | +2 909 | +594 / +761 / +1 553 | +2 107 | +802 | +664 [300 .. 1 035]; +163 / +356 / +145 |
| B4 | → 12/104/42 | +2 668 | +516 / +769 / +1 384 | +2 021 | +647 | +423 [-5 .. 852]; +84 / +364 / -25 |
| B2z | as B2, leaves at the first bar in minus | +3 018 | +725 / +955 / +1 338 | | | +773 [208 .. 1 371]; +293 / +550 / -70 |
| B2L | as B2, by each lot's own price | +3 287 | +982 / +962 / +1 343 | +2 096 | +1 192 | +1 043 [464 .. 1 620]; +550 / +557 / -65 |

Best 3 coins hold +555 $ of the +980 (QUSDT, EVAAUSDT, AGTUSDT), best 10 events +409 of it.

## 3. Labels by § 4
- **Engine against the scan:** A2 - A1 on positions in plus +9.28 bps [4.4 .. 14.3], the scan had +8.4 [4.4 .. 12.5] → «repeats on seen days».
- **Does the signal know more than a clock of the same holds:** A2 +4.17 bps [2.06 .. 6.36] and A3 +3.32 [1.90 .. 4.82] → «something beyond the hold on seen days»; A4 +0.74 [-1.28 .. 2.46] → «not visible». By side: A2 long +1.48 [-1.21 .. 3.73] «not visible», short +7.04 [2.57 .. 11.69]; A3 long +3.03 [1.17 .. 4.83], short +3.57 [1.69 .. 5.42].
- **Sitting through a loss (В-363):** waiting in minus is 12 % of the gain of A2, 7 % of A3, 21 % of B2 (short 31 %): below one half, so the bar of § 4 (c) does not strike the exit out. B2 without it (B2z) keeps +773 $. After the handover 19 % of the lots close a bar in minus, median 0.5 s, 95 % 3.8 s, longest 8.0 s.
- **МПП / МПУ** (% of the position): B1 1.16 / -0.91, worst 5 % -5.30, worst 1 % -9.56; B2 1.31 / -0.93, -5.33, -9.58. The avalanches are untouched: result of the worst 1 % -6.24 % in both.
- **Sides (amendment 1):** the gain differs by side by [-8.6 .. 5.2] bps for A2, [-3.0 .. 4.8] for A3, [-2.6 .. 6.0] for A4 → one setting, two ledgers.

## 4. Deposit 500 $, one order at a time (seen days; resting margin, cancelling in time and larger slippage are not modelled)
| book | 500 $ fixed, phases 0 / 250 / 500 / 750 | drawdown, % of 500 | with reinvesting, end $ | drawdown |
|---|---|---|---|---|
| B1 all | +548 / +424 / +372 / +279 | 66 / 51 / 60 / 52 | 1 221 / 953 / 859 / 710 | 50 / 45 / 50 / 46 % |
| B2L all | +804 / +623 / +536 / +425 | 69 / 45 / 54 / 45 | 1 921 / 1 346 / 1 156 / 920 | 52 / 38 / 45 / 39 % |
| B1 long | +551 / +602 / +563 / +370 | 20 / 20 / 21 / 25 | 1 331 / 1 466 / 1 356 / 924 | 21 / 19 / 20 / 24 % |
| B2L long | +682 / +751 / +656 / +403 | 20 / 22 / 22 / 22 | 1 691 / 1 939 / 1 600 / 965 | 19 / 21 / 21 / 21 % |
| B1 short | 0 / -177 / -188 / -88 | 81 / 111 / 118 / 73 | 449 / 322 / 308 / 373 | 59 / 70 / 72 / 57 % |
| B2L short | +129 / -125 / -113 / +45 | 76 / 93 / 107 / 53 | 571 / 354 / 356 / 484 | 55 / 64 / 68 / 44 % |

With one slot of 500 $ the long-only account ends at or above the account with both sides in B1 in all four phases (551 / 602 / 563 / 370 against 548 / 424 / 372 / 279), in B2L in two of four, with a drawdown of 20 - 25 % of the deposit instead of 45 - 69 %. Short alone ends between -188 and +129 $ on the fixed 500 $. Amendment 1 forbids picking a setting per side on these days; two ledgers with a deposit each are allowed by it.

## 5. Exits through the vendor's real book
Being computed (`bank/scripts/obqs_read.py`): 15 769 exit moments, 8 870 known, 6 899 being fetched.

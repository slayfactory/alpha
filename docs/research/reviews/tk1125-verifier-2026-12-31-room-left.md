# TK-1125 verifier: H-646, version 4 beside a stick at the room left; the stopped ranges of print by print (31 December 2026)

Read: `t3/tk1125-room-left` @ 78fc5c0d8a9390fa318c7428b61052d3392cab9f and `t3/tk1125-pbp-stop` @ c17a324876f771756922259dfb4e6048b0fdf7a0, both against master 8341ec42d. GC and Quality are green on both heads; both merge clean.

Scope vs owner words: «выясни как удвоить прибыль без просадки или с малой просадкой» - B adds 3.9 - 11.7 % of C's $, not a doubling, and the page does not call it one; «нужна максимальная правдоподобность движка» - the room holds every sent order, one size look-ahead is left (item 1), it does not change the choice.
Speed first: n/a - reading, and one replay of 1.1 s on stored tables; nothing was run on srv.

## 1. The code against the rule: right, one size look-ahead left

- Version 4 beside a stick gets min(own order, room left); B also (own order x own stop - the stick's $ x the stick's stop) / own stop. The stop is a quarter of the blow from the engine's order lists, 5 % at most; without a blow B refuses to run.
- The room holds every sent order. The decision takes the same branch for an unfilled and a filled stick, and does not read whether the stick fills or when it is sold.
- «Beside» = same coin and same side. The two lots are counted apart (own pieces, own brake pieces), a further stick is refused while either is out. Under 5 $ no order.
- **Left:** a filled order (the stick's and version 4's own) counts at the table's $, which is cut by the thin book (known at the send) and by the prints of the second after the fill (not known). An unfilled order counts at its full $. C has the same.
- **Its size, by my replay with every order at the $ sent** ($ over C, own fall %):

| row | February - July | 1 October - 18 December | 72 days | 1 February - 29 December |
|---|---|---|---|---|
| C, $ / fall | 8 130 / 7.17 | 1 622 / 5.80 | 1 962 / 6.38 | 11 709 / 7.17 |
| A | +553 / 8.70 | +275 / 5.80 | +305 / 6.55 | +1 123 / 8.70 |
| B | +310 / 7.83 | +177 / 5.80 | +191 / 6.50 | +673 / 7.83 |

Which ranges pass and the choice of B stay the same.

## 2. The main rows and the first 1 ms: equal to the page

Own program (Rust, 1.1 s) on the stored lots and sent-orders tables. Fall % / risk-reward / $:

| row | February - July | 1 October - 18 December | 72 days | 1 February - 29 December |
|---|---|---|---|---|
| C | 7.17 / 1.88 / 8 143 | 5.88 / 2.04 / 1 643 | 6.74 / 1.64 / 1 950 | 7.27 / 1.84 / 11 731 |
| A | 8.70 / 1.88 / 8 717 | 5.80 / 2.07 / 1 931 | 6.41 / 1.69 / 2 288 | 8.70 / 1.86 / 12 922 |
| B | 7.83 / 1.89 / 8 462 | 5.80 / 2.04 / 1 835 | 6.51 / 1.66 / 2 156 | 7.83 / 1.85 / 12 442 |

- First 1 ms of fills missed, $ over C: A +314, +33, +76; B +191, +19, +32. Falls are the page's too.
- Also equal: `resting` off, the months, the lots, the table of the added lots (A 524 lots, 1 208 $; B 478 lots, 687 $).
- The committed `rows.tsv` and `stress.tsv` equal the program's output on srv line by line; the page's stress cells equal `stress.tsv`.

## 3. Rows without the key, tests

- The executor's stored outputs of the two programs are byte-equal: 679, 160 and 340 lines. The sources on srv equal git (head and 1d43c3e5a, 21 files), and `looks/lots` did not change between 1d43c3e5a and master. I compared the outputs, I did not build and rerun the programs.
- The new tests ask for `beside=`, which the old program refuses, so they fail without the change. This is by reading, not by a run.
- No test covers the brake's share in the cut, nor a cut version 4 order that does not fill.

## 4. The choice of B follows the rule

- The rule and the way to choose were committed at 03:08 (0afc8622a, one sentence corrected at 03:09), the code at 03:15, the first numbers at 05:05 (3cf1561bc). No line of the rule was changed later.
- With the first 1 ms missed both rows are above C on all three ranges; both pass the 72 days; the largest rise of the fall is A +1.53, B +0.66. So B.
- The page says that neither row passes February - July (A by the fall, B by $ and by the fall) and that the critic's numbers were seen before the rule was written.

## Texts to correct (no return for them)

1. `room-left.md`, stresses, the bullet on the first 1 ms: «+574 | +289 | +338» are the main rows, while the stress rows have `resting` off. The right base is +574 | +316 | +298. The bullet names A only; B, the chosen row, keeps +191 | +19 | +32 of +319 | +181 | +162.
2. `room-left.md`, the rule: «`stick's order` is as sent» is true of an unfilled order only. Say that a filled one counts at the table's cut $, and give the table of item 1 above.

## `t3/tk1125-pbp-stop`: 6 lines of one page

The files on srv agree with the text: the engine passes of the four ranges are there, December is walked, February - July is walked for two of the four grids, the August - September walk files are empty, no unit of this work is running. The sentence that the reading is already met agrees with the page's 62 % and 47 %.

## Not checked

- 3 and 6 ms, as in life, stops at once, the bad case, the ten best out and the table of what ran on: compared with the stored tables, not replayed.
- The exchange's size step and smallest order for a cut order (the page says so too). 2025 was not opened.

LAND t3/tk1125-room-left 78fc5c0d8a9390fa318c7428b61052d3392cab9f
LAND t3/tk1125-pbp-stop c17a324876f771756922259dfb4e6048b0fdf7a0

# TK-1125 verifier: H-640, a larger order near the top of the deposit

`t3/tk1125-double-gas` @ 79d777a513577d54504a9931fd34023e2ab512a9 against master d71c345c7. **RETURN for texts only (T1 - T4); no rerun. The larger order is real and nothing looks ahead. The bad case as lived hangs on one lot, and so does the large fall of SET; the page says neither.**

Scope vs owner words: «выясни как удвоить прибыль без просадки или с малой просадкой» -> 9 cells, plain twins and item 7 on stored lots; nothing beyond row 2 of `double.md`. «опять взлом системы за счет риска» -> the plain twin at the same bad case answers it.
Speed first: stored lots; own Rust reader on srv, each job 1 - 85 s, a few small ones side by side, no engine, no full read.

$ are February - July (FJ) | 1 October - 18 December (OD), 4 ms, brake on, 500 $ deposit. "Mine" = own count from the stored lots, the stored books and the tape: 1 000 redraws; pieces of other coins leaving together are not joined; lots of 28.12, before the repaired rules (ruler 4 366 | 1 372 against 4 362 | 1 366).

## 1. The page against the frame: holds, two gaps (T1, T4)

- Order (UTC): rule and cells 29.12 20:49, first $ 23:55, twin repaired 23:57, rule of item 7 30.12 00:01, its $ 05:21, page 05:24.
- Days, ruler, version 4 table, compound row, as-lived rows, ceilings and twins equal the stored tables.
- **The twin repair is right.** Under the brake the bad case does not rise steadily with k; the old search stopped at k 0.83 (3 677 $) for a bad case of 7.53, the new one finds k 1.09 (4 570 $). **It moved the pick:** the first reading chose k 1.25 u 1 on FJ (+27.3 | +7.4 %) and k 2 u 1 on OD (+6.4 | +14.0 %); now k 2 u 1 on both (+5.2 | +12.6 %). The page does not say so.
- The two fast-fill stresses that `double.md` asks for are missing. Mine (the ruler gives 3 443 | 708 and 2 352 | 666 $, `launch.md` 3 443 | 708 and 2 332 | 663):

| version 4 | ruler $ | bad % | k 2 u 1 $ | bad % | plain k 1.5 $ | bad % |
|---|---|---|---|---|---|---|
| every fill of the first ms missed | 3 443 \| 708 | 8.7 \| 6.3 | 4 259 \| 774 | 9.0 \| 6.8 | 4 020 \| 731 | 9.0 \| 7.0 |
| half of the fast won lots missed (24 draws) | 2 352 \| 666 | 8.7 \| 8.2 | 2 501 \| 728 | 9.1 \| 8.5 | 2 504 \| 685 | 9.3 \| 8.6 |

- CI on the head SHA: GC and Quality success. New computing code is Rust; `run.sh` is glue.

## 2. The larger order: real, no look ahead

Code read: the state is made of pieces closed at or before the send; the size is fixed at the send; prints after it only cap what is filled. Mine gives k 2 u 1 5 390 | 1 740 $ at a bad case 7.9 | 7.9 (page 5 291 | 1 725 at 8.0 | 8.1). Closes seen 4 ms, 100 ms or 1 s late: 5 383 / 5 381 / 5 381 | 1 740 / 1 740 / 1 731 $.

Three lots by hand (OD, k 2 u 1, grid 0; $ from the tape, exit from the stored book):

| lot | state at the send | order, ruler -> filled | tape: traded in its second / strictly beyond in 100 ms | exit walked, ruler -> larger | $ |
|---|---|---|---|---|---|
| KOMAUSDT long 1794134612632, capped, won | closed 1 131 $, fall 0.29 %, last close 6.5 h before | 323.07 -> 332.13 of 646 | 3 321 / 3 321, a tenth = 332.13 | 0.01900489 -> 0.01900483 | +7.34 -> +7.55 |
| POWERUSDT short 1797416861968, won | 1 672 $, 0.00 %, 2.1 h | 353.95 -> 707.90 | 437 286 / 87 029 | 0.19681408 -> 0.19681817 | +0.36 -> +0.70 |
| IRYSUSDT short 1792783405379, lost | 515 $, 0.00 %, 58 s | 170.24 -> 340.48 | 730 995 / 131 050 | 0.43312567 -> 0.43316134 | -3.71 -> -7.45 |

## 3. Does a claim hang on one lot or one evening?

- **x 1.21 | 1.26 at a small bad case: no.** Over the plain twin: FJ +276 $ in 173 days, 87 up, best evening +54, worst -27; OD +202 $ in 79 days, 41 up, best +46, worst -23.
- **The as-lived bad case of 12.6 - 12.9 % on FJ: yes, on one lot** (T2). KOMAUSDT long, 5 April 09:58 UTC, 316.5 $: -4.93 $ when filled at 4 ms, -29.78 $ at 8 ms, same fill price; doubled -60 $. Mine, bad case %:

| FJ as lived | ruler, 1.5 \| 3 ms | k 1.25 u 1 | k 1.5 u 1 | k 2 u 1 | plain k 1.5 |
|---|---|---|---|---|---|
| all lots | 8.8 \| 9.5 | 9.0 \| 9.6 | 9.7 \| 10.1 | 12.6 \| 13.0 | 11.8 \| 12.6 |
| without DEXEUSDT short 24 May (-4.92 -> -32.08 $) | 8.3 \| 9.1 | 8.4 \| 9.2 | 9.7 \| 10.1 | 12.6 \| 13.0 | 10.0 \| 10.4 |
| without KOMAUSDT too | 8.3 \| 9.1 | 8.3 \| 9.2 | 8.5 \| 9.4 | 8.6 \| 9.5 | 9.1 \| 9.9 |

  Not a licence: at 8 ms 2 of 1 323 lots on FJ and 1 of 423 on OD (POWERUSDT, 10 December) lose over 8 % of their order; at 4 ms none does. OD's calm is as thin as FJ's jump.
- As lived, k 2 u 1 is over its plain twin by only +0.3 | +2.0 % on FJ at 1.5 | 3 ms, +19.9 | +20.5 % on OD (stored table); the page does not say it.
- **The ceiling on the small sticks adds nothing: no, it does not hang.** OD, at most 250 $ less plain k 1.02: -324 $ (page -315), under it on 52 of 79 days, worst evening -46. FJ without the one stick: -96 $, under on 94 of 179 days.

## 4. SET, k 2 u 1, February - July without the one stick (`SET-x`)

No committed table has it. Mine (ruler 7 888 $ at 7.60, page 7 884 at 7.60):

| FJ, 4 ms | ruler | k 1.25 u 1 | k 1.5 u 1 | k 2 u 1 | plain k 1.25 |
|---|---|---|---|---|---|
| SET: $, fall \| bad % | 7 778, 8.7 \| 8.7 | 8 544, 11.0 \| 11.0 | 9 027, 13.3 \| 13.3 | 9 742, 13.8 \| 13.8 | not counted |
| SET-x | 7 888, 7.6 \| 7.6 | 8 690, 7.5 \| 7.5 | 9 231, 7.6 \| 7.6 | **9 957, 7.9 \| 7.9** | 8 840, 8.0 \| 8.0 |
| SET, k on the version 4 lots only | 7 778, 8.7 \| 8.7 | 8 097, 8.9 \| 8.9 | 8 338, 9.1 \| 9.1 | 8 808, 9.5 \| 9.5 | not counted |

Yes, the fall is small then. It still does not allow size near the top on the small sticks: PIEVERSEUSDT lost 42 $ on 406 $; filled at 8 ms two others lose as much, RAVEUSDT 19 April -38 $ on 491 and STOUSDT 24 April -41 $ on 500. Doubled, each is 15 - 17 % of the deposit. OD at 4 ms: 2 171 $ at 7.8 | 8.3 % (stored), 1 853 for the ruler.

## Texts

- **T1**, after "Chosen on FJ and, in the mirror, on OD.": "The twin's repair moved this pick: with the first twin the rule chose k 1.25 u 1 on FJ (+27.3 | +7.4 % over it) and k 2 u 1 on OD (+6.4 | +14.0 %)."
- **T2**, end of "The caveat that changes the decision": "On FJ the jump is one lot, KOMAUSDT long of 5 April: -4.9 $ filled at 4 ms, -29.8 $ at 8 ms, doubled -60 $. Without it and DEXEUSDT short of 24 May the bad case of k 2 u 1 is 8.6 | 9.5 % at 1.5 | 3 ms against the ruler's 8.3 | 9.1 (verifier's count). Such lots are part of the road: at 8 ms 2 of 1 323 on FJ and 1 of 423 on OD lose over 8 % of their order. As lived k 2 u 1 is over its plain twin by +0.3 | +2.0 % on FJ, +19.9 | +20.5 % on OD; its risk-reward on FJ is 1.77 | 1.71, under 1.8."
- **T3**, after "so no SET cell is a small-fall one there": "One small stick decides it (PIEVERSEUSDT, -42 $ on 406 $, doubled -84): without it k 2 u 1 makes about 9 960 $ at 7.9 | 7.9 % (verifier's count, 4 ms). Size near the top is still not carried onto the small sticks: at 8 ms two more lose 38 and 41 $ on 491 and 500 $, doubled 15 - 17 % of the deposit each. With k 2 u 1 on the version 4 lots of SET only: about 8 810 | 2 070 $ at a bad case 9.5 | 8.4 %."
- **T4**, Limits: "The two fast-fill stresses of `double.md` were not run here; the verifier's count: every fill of the first ms missed, k 2 u 1 4 259 | 774 $ against the ruler's 3 443 | 708 at a bad case 9.0 | 6.8 %; half of the fast won lots missed, 2 501 | 728 against 2 352 | 666 at 9.1 | 8.5 %. The gain, +21 | +26 % at 4 ms, is then +24 | +9 % and +6 | +9 %, and the bad case on FJ stands at the 9 % limit."

Not checked: the 3 ms rows of the branch by own count; SET as lived; the random placings (read in the table only).

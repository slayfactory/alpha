# TK-1125 / H-606: the price step the exchange changed

Owner: «погоди. в этой страте же тоже фильтр по шагу цены? если да то проверь не менялся ли он внутри наших монет или у тех кого отсеяли». Then: «в общем держим правило шага цены не двигаем верно?»

Yes: the 0.01 % rule stays; K only says which day's step of a coin the rule reads. It is a measurement beside the rule.

**Rules and reading, written before this task's numbers.** Not blind: the coordinator's small script was seen first (169 of 573 coins changed in February - July; after a coarsening 219.5 lots a grid / +391.7 $ left out; the same coin fine against coarse +0.11 $ a lot [-0.54 .. +0.77] there, +1.51 [+0.25 .. +3.04] in October - December).

**Thesis.** See: after a run-up the exchange makes a coin's step coarser and the coin leaves the list (step of the day before under 0.01 % of the price). Do: keep it by the step it had before the change. Why: the coin is the same, so the step is a mark of the coin and not the cause. False if the lots it brings back are worse than the lots of the coins that stay, or the fall grows faster than the $.

## Data

- Stored lots of cell 3404 (live, 4 ms, one clock), every contract; an exit without a book is charged from cell 1504's walked lots; LYNUSDT out; $ = one 500 $ deposit a grid, four grids / 4. No engine run.
- Ranges: 1 February - 31 July 2026 and 1 October - 18 December 2026, read apart.
- Gate before any row: live on the fine step = 2 141.19 $ / 1 119.75 trades / fall 68.06 $, and 954.39 / 406.25 / 52.41.

## The step

- A day's own step: the coarsest 1 / 2 / 5 x 10^k that 80 % of the day's prints are multiples of (the engine's rule). A day with a 2 or 5 step is a mixed day: not a step.
- A change: two known days in a row with different steps. Its moment is read from the prints of those days: the split that best parts the prints on the coarser grid from those off it.
- False, named and not counted: the share off the coarser grid differs by less than 0.5 between the two sides (mixed day); the step returns within two days (a blip); the new step stands only on the coin's last day of prints while the range goes on (settlement).
- In force at a moment: the step after the last change before it. Changes before a range's first day are not known; August and September are not read.

## The books compared

- **Live as stored:** fine = the step of the day before over the entry price under 0.01 %.
- **Live, step in force:** the same with the step in force at the blow (a robot reads it from the exchange).
- **K:** step in force, except a coin whose step the exchange made coarser is judged by the step it had before that change (before the first of coarsenings in a row), until a finer change.
- **K without the coin that adds most;** **every contract**, with the BABYUSDT lot apart.
- A coin's listing day is counted apart.
- Columns: $, largest fall (of closed $ in a grid, mean of four), minuses, trades, won %, worst lot; by month (of the exit, GMT+4) and side. K against live made larger to K's fall: live $ x K's fall / live's fall. 95 % bands of K less live by 3-day blocks and by coins, 4 000 draws.

## Step or coin

- R = a lot's $ / 5, every contract, no deposit limit, BABYUSDT lot out; bands by coins.
- The experiment: changes that moved a coin across 0.01 % at the change's price. R of the coin's lots on the fine side against the coarse side, the same coin, each direction and both. Placebo: changes that did not move it across.
- Then every coin with lots of both kinds.
- Both again inside equal thirds of the day volume and of the day's range (high less low over low, minute bars), of the day before the blow.

## Reading (by range, rows only, nothing is closed)

- The thesis is **refuted** on a range if R of the lots K adds, less R of live's lots, has its whole 95 % band under zero, or K's $ are under live's $ made larger to K's fall. Otherwise: not refuted there.
- "The step is the cause" needs the fine side to pay more than the coarse side inside the same coin with the band above zero on both ranges.

# What came out (27.12)

**Best working variant: K, a coin the exchange made coarser keeps its old step.** February - July 2 563 $ at a fall of 71 against live's 2 141 at 68; October - December 1 074 at 47 against 954 at 52. At an equal fall K is above live on both ranges, by 324 $ and by 217 $ (live made larger to K's fall). Why it pays: the exchange coarsens a coin that has just run up, and that coin goes on being pushed; the unit changed, the coin did not.

- October - December's +120 $ is two things: +60 $ from a stale step corrected (live took 9 lots by a step that no longer stood) and +59 $ [-92 .. 214] from the memory, on two coins.
- With the February - July coarsenings carried over, K is 1 108 $ at a fall of 43 there (+153 $ to live). That rests on IRYSUSDT: without its memory 1 062 $ / 47, +108 to live, under K's own +120, and 60 $ under the step in force at an equal fall.
- The honest row against live is «all known the evening before»: +379 $ and +105 $.
- The coin list is not changed; this is a measurement.

By the rule above the thesis is not refuted on February - July and refuted on October - December, by R a lot; February - July had been partly seen before the rule was written. The step is not shown to be the cause on either range.

| | February - July | October - December |
|---|---|---|
| K less live as stored, $ [95 % by 3-day blocks] [by coins] | **+422** [167 .. 722] [144 .. 779] | **+120** [26 .. 243] [-0 .. 339] |
| the same, all known the evening before (days before the lot's only), $ | +379 [98 .. 708] [95 .. 738] | +105 [10 .. 213] [-30 .. 339] |
| K less live with the step in force, $ | +444 [183 .. 744] [165 .. 801] | +59 [-92 .. 214] [-63 .. 229]; the other +60 of the +120 is yesterday's step corrected, 9 lots |
| K less its top coin, less live in force, $ | +323 [123 .. 556] (top: ARIAUSDT +121) | +16 [-31 .. 62] (top: AGTUSDT +71) |
| K less its top two / three / four coins, less live as stored, $ | +237 [78 .. 426] / +180 [36 .. 357] / +137 [21 .. 279] | without both its coins 0 |
| R a lot: what K adds / live's lots | 0.466 / 0.380, +0.085 [-0.096 .. 0.270] | 0.233 / 0.509, **-0.276 [-0.450 .. -0.061]**; the 0.233 is AGTUSDT for 64.5 of 74.5 lots, and the clause asks «as good as the list», not «pays» |
| live made larger to K's fall: as stored / in force, against K, $ | 2 239 / 2 216 against 2 563 | 856 / 1 122 against 1 074 |
| coins K adds lots of | 17 (15 in plus) | 2 (both in plus) |
| R a lot: left out after the coarsening / fine lots of coins that never crossed | 0.378 / 0.458, -0.080 [-0.225 .. 0.114] | 0.233 / 0.551, -0.318 [-0.523 .. -0.077] |

K as written judges by the step in force at the blow: a robot must read the exchange's step at the send. The evening-before row needs only a memory of the days past.

On October - December K adds money and pays less per lot than live; against the step-in-force live at K's fall it is short by 49 $. That 49 rests on 4.5 $ of fall, less than one stop, and with the coarsenings of February - July remembered K is 92 $ over; those 92 $ are IRYSUSDT's 16 lots (without its memory K is 60 $ under). That range has two coins to judge by (AGTUSDT and QUSDT), so its bands are thin.

## Gate

February - July: 2 141.19 $ / 1 119.75 / 68.06, exact. October - December: **954.20** $ / 406.25 / 52.41. The 954.39 written above pools cell 504's walked lots into the charge (`srv.sh`, seen days only); by cell 1504 alone it is 954.2 (`risk-set-feb-jul.md`).

## The books, February - July (fine by each rule, one 500 $ a grid, BABYUSDT lot out)

| book | side | $ | fall $ | minuses $ | trades | won % | worst lot $ |
|---|---|---|---|---|---|---|---|
| live, as stored | all | 2 141 | 68 | -2 613 | 1 119.75 | 53.6 | -23.7 |
| live, as stored | long | 945 | 76 | -1 211 | 514.50 | 53.1 | -23.7 |
| live, as stored | short | 1 196 | 57 | -1 402 | 605.25 | 54.1 | -20.0 |
| live, step in force | all | 2 119 | 68 | -2 603 | 1 113.75 | 53.7 | -23.7 |
| live, step in force | long | 922 | 76 | -1 201 | 508.50 | 53.3 | -23.7 |
| live, step in force | short | 1 196 | 57 | -1 402 | 605.25 | 54.1 | -20.0 |
| K | all | 2 563 | 71 | -3 027 | 1 304.50 | 53.2 | -23.7 |
| K | long | 1 122 | 76 | -1 471 | 624.00 | 51.8 | -23.7 |
| K | short | 1 441 | 47 | -1 555 | 680.50 | 54.4 | -20.0 |
| K less its top coin | all | 2 442 | 71 | -2 893 | 1 258.75 | 53.4 | -23.7 |
| K less its top coin | long | 1 107 | 76 | -1 394 | 603.00 | 52.4 | -23.7 |
| K less its top coin | short | 1 335 | 47 | -1 499 | 655.75 | 54.2 | -20.0 |
| every contract | all | 5 026 | 123 | -7 641 | 3 054.75 | 52.7 | -33.3 |
| every contract | long | 2 879 | 137 | -4 223 | 1 694.25 | 52.7 | -33.3 |
| every contract | short | 2 147 | 74 | -3 418 | 1 360.50 | 52.6 | -31.2 |

By month of the exit, $ / trades:

| book | side | 2026-02 | 2026-03 | 2026-04 | 2026-05 | 2026-06 | 2026-07 | 2026-08 |
|---|---|---|---|---|---|---|---|---|
| live, as stored | all | 127 / 96 | 38 / 104 | 653 / 356 | 461 / 119 | 520 / 268 | 328 / 178 | 15 / 1 |
| live, as stored | long | 38 / 33 | -48 / 32 | 275 / 190 | 264 / 54 | 312 / 124 | 103 / 82 | - |
| live, as stored | short | 89 / 63 | 86 / 72 | 378 / 166 | 196 / 65 | 207 / 144 | 225 / 96 | 15 / 1 |
| live, step in force | all | 127 / 96 | 38 / 104 | 653 / 356 | 461 / 119 | 513 / 264 | 313 / 176 | 15 / 1 |
| live, step in force | long | 38 / 33 | -48 / 32 | 275 / 190 | 264 / 54 | 305 / 120 | 88 / 80 | - |
| live, step in force | short | 89 / 63 | 86 / 72 | 378 / 166 | 196 / 65 | 207 / 144 | 225 / 96 | 15 / 1 |
| K | all | 127 / 96 | 35 / 106 | 858 / 426 | 498 / 166 | 596 / 302 | 434 / 208 | 15 / 1 |
| K | long | 38 / 33 | -48 / 32 | 330 / 225 | 260 / 81 | 372 / 151 | 170 / 102 | - |
| K | short | 89 / 63 | 83 / 74 | 528 / 201 | 238 / 85 | 224 / 151 | 264 / 106 | 15 / 1 |
| K less its top coin | all | 127 / 96 | 35 / 106 | 737 / 380 | 498 / 166 | 596 / 302 | 434 / 208 | 15 / 1 |
| K less its top coin | long | 38 / 33 | -48 / 32 | 315 / 204 | 260 / 81 | 372 / 151 | 170 / 102 | - |
| K less its top coin | short | 89 / 63 | 83 / 74 | 422 / 176 | 238 / 85 | 224 / 151 | 264 / 106 | 15 / 1 |
| every contract | all | 298 / 284 | 411 / 345 | 1 371 / 1 010 | 923 / 338 | 1 151 / 569 | 851 / 506 | 21 / 2 |
| every contract | long | 148 / 123 | 265 / 158 | 733 / 586 | 624 / 201 | 715 / 329 | 393 / 296 | - |
| every contract | short | 150 / 161 | 146 / 187 | 639 / 424 | 298 / 137 | 436 / 240 | 458 / 209 | 21 / 2 |

April is 49 % of the gain (+206 $); without April's memory K is still +216 $ [81 .. 385] above live.

## The books, October - December (fine by each rule, one 500 $ a grid, BABYUSDT lot out)

| book | side | $ | fall $ | minuses $ | trades | won % | worst lot $ |
|---|---|---|---|---|---|---|---|
| live, as stored | all | 954 | 52 | -1 002 | 406.25 | 56.1 | -17.4 |
| live, as stored | long | 525 | 32 | -338 | 154.25 | 58.8 | -12.9 |
| live, as stored | short | 429 | 68 | -664 | 252.00 | 54.4 | -17.4 |
| live, step in force | all | 1 014 | 42 | -963 | 398.25 | 56.9 | -17.4 |
| live, step in force | long | 574 | 32 | -311 | 149.25 | 60.1 | -12.9 |
| live, step in force | short | 440 | 66 | -652 | 249.00 | 54.9 | -17.4 |
| K | all | 1 074 | 47 | -1 132 | 471.75 | 55.1 | -17.4 |
| K | long | 606 | 23 | -395 | 181.50 | 57.3 | -12.9 |
| K | short | 468 | 68 | -737 | 290.25 | 53.7 | -17.4 |
| K less its top coin | all | 1 030 | 42 | -988 | 408.25 | 56.5 | -17.4 |
| K less its top coin | long | 577 | 23 | -334 | 157.25 | 59.0 | -12.9 |
| K less its top coin | short | 453 | 66 | -654 | 251.00 | 55.0 | -17.4 |
| every contract | all | 1 262 | 143 | -3 084 | 1 142.00 | 48.8 | -26.2 |
| every contract | long | 849 | 87 | -1 448 | 564.75 | 49.8 | -18.6 |
| every contract | short | 413 | 132 | -1 636 | 577.25 | 47.7 | -26.2 |

By month of the exit, $ / trades:

| book | side | 2026-10 | 2026-11 | 2026-12 |
|---|---|---|---|---|
| live, as stored | all | 569 / 220 | 271 / 84 | 114 / 102 |
| live, as stored | long | 393 / 97 | 48 / 27 | 84 / 30 |
| live, as stored | short | 176 / 124 | 223 / 57 | 30 / 72 |
| live, step in force | all | 629 / 212 | 271 / 84 | 114 / 102 |
| live, step in force | long | 442 / 92 | 48 / 27 | 84 / 30 |
| live, step in force | short | 187 / 120 | 223 / 57 | 30 / 72 |
| K | all | 578 / 227 | 371 / 116 | 125 / 128 |
| K | long | 402 / 104 | 128 / 38 | 76 / 40 |
| K | short | 176 / 124 | 243 / 78 | 49 / 88 |
| K less its top coin | all | 608 / 218 | 295 / 86 | 127 / 104 |
| K less its top coin | long | 422 / 97 | 72 / 29 | 83 / 32 |
| K less its top coin | short | 186 / 122 | 223 / 57 | 43 / 72 |
| every contract | all | 704 / 458 | 379 / 302 | 179 / 381 |
| every contract | long | 590 / 240 | 191 / 150 | 68 / 174 |
| every contract | short | 114 / 218 | 188 / 152 | 111 / 206 |

## The steps

| | February - July | October - December |
|---|---|---|
| coins / changed / changes | 573 / 169 / 183 | 526 / 54 / 54 |
| finer / coarser | 159 / 24 | 51 / 3 |
| took a coin out of the list / brought one in | 23 / 1 | 3 / 0 |
| moment, UTC hour of the change | 06: 89, 07: 77, 03: 17 | 06: 49, 07: 5 |
| share of prints off the coarser step, jump at the moment: least / middle | 0.74 / 0.87 | 0.67 / 0.85 |

«Brought one in: 1» counts the moment of a change only. By lots, 247.8 of February - July (29 coins, R 0.35, 430 $) and 32 of October - December (4 coins, R 0.56, 90 $) are in the list because the step had become finer; they crossed later by price.

- Every change has its moment in `step-change/<range>/changes.tsv`.
- False, named: **GUAUSDT 17.12** 09:00 UTC, 0.00001 -> 0.0000001, settlement prints on the coin's last day.
- Mixed days (the day's own step came out 2 or 5 x 10^k; not counted as a step): February - July 13.06 DEXE, 15.04 GUA and SIREN, 06.04 GWEI, 06.06 HOME, 09.02 IRYS, 18.03 JST, 04.06 LAB; October - December 22.10 AGT.
- The coordinator's script was rerun and gives its numbers (169, 183, 159 / 24, 23 out, 219.5 lots / +391.7 $, +0.11 and +1.51). Its $ are of cell 1504's usual-clock lots; the tables here are one clock.

## By a step that was not in force

| | February - July | October - December |
|---|---|---|
| live took by a step not in force, lots / $ | 6.00 / 22 | 9.00 / -33 |
| live left out by a step not in force | 0.00 / -0 | 0.00 / -0 |
| on a coin's listing day (live) | 20.25 / 37 | 2.00 / 15 |
| the BABYUSDT lot, apart | 1.00 / -9 373 | 0.00 / -0 |
| live's $ with the step in force at the blow | 2 119 (2 141 as stored) | 1 014 (954), fall 42 against 52 |

The BABYUSDT lot (-9 373 $, 5 June) is in no book: not fine by the stored step, the step in force or K. The every-contract rows are without it.

## The step or the coin

R = $ / 5 a lot, every contract, no deposit; "fine side" = the step in force judged at one price (the coin's first crossing), so only the exchange's change moves a lot across. Bands by coins.

**February - July**

| row (A less B) | coins | lots A | lots B | R A | R B | A less B |
|---|---|---|---|---|---|---|
| taken out by the exchange: fine side less coarse, the same coin | 14 | 376 | 255 | 0.165 | 0.368 | -0.202 [-0.537 .. 0.102] |
| both directions: fine side less coarse, the same coin | 14 | 376 | 255 | 0.165 | 0.368 | -0.202 [-0.537 .. 0.102] |
| both directions, the same coin, inside thirds of volume and range | 14 | 169 | 168 | 0.209 | 0.302 | -0.094 [-0.448 .. 0.202] |
| placebo, a change that crossed nothing: after less before, the same coin | 15 | 171 | 160 | 0.570 | 0.022 | +0.547 [0.247 .. 0.967] |
| every coin with both kinds: fine less coarse, the same coin | 77 | 1 014 | 1 056 | 0.366 | 0.341 | +0.025 [-0.127 .. 0.173] |
| every coin with both kinds, the same coin, inside thirds | 73 | 560 | 585 | 0.367 | 0.329 | +0.039 [-0.187 .. 0.251] |
| all coins: fine less coarse, inside thirds | 262 | 1 062 | 1 672 | 0.376 | 0.319 | +0.057 [-0.101 .. 0.204] |
| after the coarsening, left out, less fine lots of coins that never crossed | 101 | 356 | 795 | 0.378 | 0.458 | -0.080 [-0.225 .. 0.114] |

**October - December**

| row (A less B) | coins | lots A | lots B | R A | R B | A less B |
|---|---|---|---|---|---|---|
| taken out by the exchange: fine side less coarse, the same coin | 2 | 72 | 74 | 0.336 | 0.233 | +0.103 [-0.054 .. 0.172] |
| both directions: fine side less coarse, the same coin | 2 | 72 | 74 | 0.336 | 0.233 | +0.103 [-0.054 .. 0.172] |
| both directions, the same coin, inside thirds of volume and range | 2 | 64 | 54 | 0.326 | 0.119 | +0.207 [0.148 .. 0.436] |
| placebo, a change that crossed nothing: after less before, the same coin | 5 | 14 | 45 | 0.229 | -0.199 | +0.428 [-0.289 .. 1.363] |
| every coin with both kinds: fine less coarse, the same coin | 30 | 324 | 358 | 0.477 | 0.151 | +0.325 [0.058 .. 0.641] |
| every coin with both kinds, the same coin, inside thirds | 30 | 217 | 224 | 0.385 | 0.094 | +0.291 [0.073 .. 0.555] |
| all coins: fine less coarse, inside thirds | 225 | 398 | 914 | 0.519 | 0.096 | +0.423 [0.224 .. 0.649] |
| after the coarsening, left out, less fine lots of coins that never crossed | 52 | 74 | 328 | 0.233 | 0.551 | -0.318 [-0.523 .. -0.077] |

- Across the exchange's own change, inside the coin: February - July the coarse side paid more (-0.20 [-0.54 .. 0.10], 14 coins), October - December the fine side (+0.10 [-0.05 .. 0.17], 2 coins). Neither band is above zero.
- That experiment is weak: the placebo (changes that crossed nothing) moves +0.55 a lot on February - July by time alone.
- On October - December the fine side is better across coins (+0.42 [0.22 .. 0.65] at equal volume and range) and inside a coin with lots of both kinds, however it crossed (+0.33); on February - July neither shows (+0.06, +0.03).

## What the list by the step picks

**February - July**

| lots | coins | lots a grid | median price | median day-before M$ | median day-before range % | median stick % | R a lot |
|---|---|---|---|---|---|---|---|
| fine | 101 | 1 122 | 0.17206 | 89.2 | 41.0 | 6.02 | 0.378 |
| coarse | 278 | 1 988 | 0.05084 | 14.6 | 22.3 | 6.15 | 0.295 |

**October - December**

| lots | coins | lots a grid | median price | median day-before M$ | median day-before range % | median stick % | R a lot |
|---|---|---|---|---|---|---|---|
| fine | 53 | 404 | 0.13934 | 141.4 | 41.6 | 6.03 | 0.518 |
| coarse | 202 | 917 | 0.03200 | 8.3 | 21.4 | 6.34 | 0.073 |

On both ranges the step list picks the coins that had just traded more and swung wider: 89 against 15 M$ a day and a range of 41 against 22 % on February - July, 141 against 8 M$ and 42 against 21 % on October - December; the stick itself is the same size.

The step is not a stand-in for those three: R a lot does not grow with range, turnover or the 30-day run-up on either range, and at the same range and turnover the list is +0.02 [-0.16 .. 0.18] (February - July) and +0.40 [0.15 .. 0.76] (October - December) over coarse coins.

## The coins the exchange took out of the list, and when they came back

"Back" = the first day whose last price makes the step in force fine again; a coin may leave again. Lots and $ are every contract, no deposit: before = taken up to the change, out = left out from the change to the day back (or to the range's end).

«Out» below is not what K adds: it stops at the first return by price, K goes on. GUAUSDT 5 lots out against 41.5 that K adds, VELVETUSDT 2 / 14, SIRENUSDT 0 / 20, LABUSDT 0 / 6; the other way DEXEUSDT 24.5 / 5.5, ESPORTSUSDT 47.8 / 28. The 23 exits of February - July are 22 coins (GWEIUSDT twice). «That K adds» here counts lots before the deposit: ESPORTSUSDT 28 and SIRENUSDT 20, on the deposit 25 and 19.

**February - July: 23 left, 8 came back**

| coin | left | step | price | back | how | before, lots / $ | out, lots / $ |
|---|---|---|---|---|---|---|---|
| IRYSUSDT | 2026-02-09 | 0.000001 -> 0.00001 | 0.05093 | did not | - | 0.0 / -0 | 5.0 / 8 |
| JSTUSDT | 2026-03-18 | 0.000001 -> 0.00001 | 0.05579 | 2026-07-10 | the price | 0.0 / -0 | 0.0 / -0 |
| STABLEUSDT | 2026-04-06 | 0.000001 -> 0.00001 | 0.02655 | did not | - | 1.0 / 1 | 0.0 / -0 |
| GWEIUSDT | 2026-04-06 | 0.000001 -> 0.00001 | 0.05454 | 2026-04-18 | the price | 4.0 / 7 | 0.0 / -0 |
| ARIAUSDT | 2026-04-06 | 0.00001 -> 0.0001 | 0.596 | did not | - | 1.0 / 14 | 56.8 / 140 |
| GUAUSDT | 2026-04-15 | 0.00001 -> 0.0001 | 0.648 | 2026-05-11 | the price | 3.0 / 24 | 5.0 / 26 |
| SIRENUSDT | 2026-04-15 | 0.00001 -> 0.0001 | 0.7332 | 2026-04-16 | the price | 92.0 / 3 | 0.0 / -0 |
| ESPORTSUSDT | 2026-04-21 | 0.00001 -> 0.0001 | 0.3514 | 2026-06-11 | the exchange's next change | 1.0 / 9 | 47.8 / 63 |
| LABUSDT | 2026-04-21 | 0.00001 -> 0.0001 | 0.5796 | 2026-05-01 | the price | 0.0 / -0 | 0.0 / -0 |
| RAVEUSDT | 2026-04-27 | 0.00001 -> 0.0001 | 0.8717 | did not | - | 62.0 / -64 | 3.0 / 15 |
| HOMEUSDT | 2026-06-06 | 0.000001 -> 0.00001 | 0.0516 | did not | - | 1.0 / 12 | 0.0 / -0 |
| BTWUSDT | 2026-06-10 | 0.000001 -> 0.00001 | 0.0856 | 2026-06-20 | the price | 15.0 / -14 | 3.0 / -4 |
| 币安人生USDT | 2026-06-10 | 0.00001 -> 0.0001 | 0.7026 | did not | - | 13.0 / 23 | 4.0 / 28 |
| TAGUSDT | 2026-06-13 | 0.0000001 -> 0.000001 | 0.001001 | did not | - | 2.0 / 1 | 9.0 / -6 |
| ATUSDT | 2026-06-13 | 0.00001 -> 0.0001 | 0.1636 | did not | - | 0.0 / -0 | 0.0 / -0 |
| KGENUSDT | 2026-06-13 | 0.00001 -> 0.0001 | 0.1619 | did not | - | 0.0 / -0 | 0.0 / -0 |
| DEXEUSDT | 2026-06-13 | 0.001 -> 0.01 | 19.45 | did not | - | 7.0 / 14 | 24.5 / 98 |
| APRUSDT | 2026-06-13 | 0.00001 -> 0.0001 | 0.194 | did not | - | 0.0 / -0 | 1.0 / 0 |
| VELVETUSDT | 2026-06-13 | 0.00001 -> 0.0001 | 0.4236 | 2026-06-27 | the price | 10.8 / 10 | 2.0 / -10 |
| GWEIUSDT | 2026-06-17 | 0.00001 -> 0.0001 | 0.1178 | did not | - | 4.0 / 7 | 4.0 / -9 |
| BEATUSDT | 2026-06-17 | 0.0001 -> 0.001 | 2.08 | did not | - | 3.0 / 7 | 2.0 / 13 |
| SYNUSDT | 2026-07-07 | 0.00001 -> 0.0001 | 0.368 | did not | - | 14.0 / 17 | 3.0 / 14 |
| TSTUSDT | 2026-07-30 | 0.000001 -> 0.00001 | 0.01154 | did not | - | 10.0 / -22 | 1.0 / -1 |

**October - December: 3 left, 0 came back**

| coin | left | step | price | back | how | before, lots / $ | out, lots / $ |
|---|---|---|---|---|---|---|---|
| BRUSDT | 2026-10-22 | 0.00001 -> 0.0001 | 0.483 | did not | - | 4.0 / 21 | 0.0 / -0 |
| AGTUSDT | 2026-10-22 | 0.000001 -> 0.00001 | 0.05842 | did not | - | 41.8 / 82 | 64.5 / 71 |
| QUSDT | 2026-10-28 | 0.000001 -> 0.00001 | 0.05595 | did not | - | 30.0 / 39 | 10.0 / 16 |

## Run and limits

- `alpha-look step-change` (`looks/src/stepchange/`, tests for the moment of a change, K and the false ones), build `alpha-look.22f04797` on srv, `/data/tk1125/step-change/run.sh`, tables `step-change/<range>/`. Wall 11 s (October - December) and 25 s (February - July), 2 threads; no engine run.
- 19 - 25 December not added: the stored week holds no day-step list and no walk of its lots, so it would need a run.
- K as computed knows only changes inside its range. Counted: nine coins coarsened in February - July still had the coarse step on 1 October; remembered, they add 23 lots at R 0.44, 51 $ (IRYSUSDT 16 lots), and K is 1 108 $ / fall 43: +153 [32 .. 311] [-14 .. 404] to live as stored, +93 [-3 .. 204] to the step in force, 92 $ over it at an equal fall. The carried memory rests on IRYSUSDT: without it K is 1 062 $ / 47 (+108 to live, under K's own +120; 60 $ under the step in force at an equal fall), and with the coin out of both books K is +75 [-34 .. 194] against the step in force. August and September are not read.

## How long the memory lasts

Lots of the memory alone, by days since the coarsening (the critic's count):

| days since the coarsening | February - July: lots, R, $ | October - December |
|---|---|---|
| 0 - 1 | 3, 0.85, 13 | 4, -0.89, -18 |
| 1 - 7 | 45, 0.35, 78 | 13, 0.11, 7 |
| 7 - 30 | 57, 0.66, 188 | 31.5, 0.55, 86 |
| 30 - 60 | 65.5, 0.34, 112 | 26, 0.09, 11 |
| 60 - 90 | 23, 0.63, 72 | - |
| over 90 | 2, -1.48, -15 | carried from February - July: 23, 0.44, 51 |

| the memory ends after | 7 days | 30 | 60 | 90 | never |
|---|---|---|---|---|---|
| February - July, less live, $ | +56 | +236 | +365 | +437 | +422 |
| October - December, less live, $ | +22 | +108 | +120 | +120 | +120 |

No decay up to 90 days; «without an end» rests on 25 lots. An end at the first return by price would cost: 78.5 of the 195.8 memory lots of February - July (R 0.48, 187 $) come after such a return, and stopping there leaves +248 [35 .. 556] of +422.

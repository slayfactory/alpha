# TK-1125 verifier: one score of all signs (H-634), t3/tk1125-one-score @ 6c1a2da8f

**LAND, with six texts.** No wrong number. One sign looks past the send on 19 of 2 013 sticks and moves nothing.

| my own count (stored lots; own sticks, ridge, thirds, deposit, fall, redraws) | page | mine |
|---|---|---|
| February - July, version 4: fall / R / $ | 10.1 / 1.96 / 4 608 | 10.12 / 1.957 / 4 607.77 |
| February - July, score (ridge) | 7.8 / 2.12 / 3 185 | 7.84 / 2.123 / 3 185.49 |
| October - December, version 4 | 9.5 / 2.12 / 1 477 | 9.47 / 2.123 / 1 476.59 |
| October - December, score (ridge) | 6.0 / 2.28 / 971 | 5.99 / 2.275 / 971.33 |
| rank correlation, February - July / October - December | 0.092 / 0.115 | 0.0918 / 0.1152 |
| paired redraws over version 4, % (mine: 20 000 other draws) | 16 / 75 | 15.3 / 75.1 |
| $ per $ of bad case, version 4 and score | 87.2, 84.3 / 27.5, 29.7 | 85.7, 84.0 / 27.4, 31.2 |

- **Tables.** The committed tables are byte for byte the srv run's; months, thirds, leave-one-out and coverage on the page agree with them.
- **Critic's counts re-counted:** one sign alone 0.134 / 0.117; lowest tenth +0.39 / +0.49 R, highest +1.06 / +1.11; coin-days drawn whole, zero or less in 0.0 / 0.2 %; one stick in two 48.7 / 20.0 $ per $ of bad case (page 48.9 / 19.4); random deals spread 11 / 19 % (page 12 / 20). The one sign as a size loses in each form I tried (-5 ... -20 %); the critic's own -10.8 / -0.7 % is not reproduced, «adds nothing» holds.
- **Learning.** Ranks, weights, penalty (a month left out inside the training range) and the thirds' borders come from the training range alone.
- **Signs.** Prints end at the bounce print, which is never after the send; bars are closed minutes; the book is the last one before the send. One exception, text 1.
- **Ten texts:** all in, in the critic's sense; his numbers are marked as his.
- **В-394:** both quotes verbatim, no approval added; the reading is labelled ours.
- **Code.** `second.rs` splits `bad_case` into `draws` with the same redraws; the other shared files only widen visibility or add. Quality and GC are green on 6c1a2da8f. The merge with master b6c2419fe is the head's own tree.

## Texts (none holds the landing)

1. `one-score.md:81`, `:98` «All at the send»: `others10m` counts other coins' sticks that got an order, also when that order left after ours: 12 of 1 515 and 7 of 498 sticks. Counted by what was sent by then, the row is 3 185 / 973 $, correlation 0.092 / 0.115. Say so, and mend it before the score is a label in the live log.
2. `one-score.md:81` «A window that would start before its range's first day is blank»: `since_stick` is 168 h there, not blank (7 and 26 sticks of the first week). Blank, the row is 3 194 / 972 $.
3. `one-score.md:60` «a large weight of the same sign in both trainings»: true for longs (-0.41, -0.14); the short model taught on October - December has -0.003, under three other signs.
4. `one-score.md:62` «checked by the writer, not by a critic»: its first item is now the critic's count.
5. `looks/src/assembly/rows/score/` (1 704 lines) has no test of its own: the ridge, the ranks and the shuffles stand on the $ gate and on this recount.
6. The tables were made before master was merged in; not run again at the head. Master's changes to the reader stand behind `--clean`, and the $ gate is in the code.

Not checked: 8 ms; the signs from the raw tape; the critic's planted worlds, tree refits and 1 000 $ rows.

Scope vs owner words: one search for a smaller risk, read by fall and risk / reward as asked; no launch step taken.
Speed first: no engine run; my recount on stored lots takes under 2 minutes.

LAND t3/tk1125-one-score 6c1a2da8f03e310fab59727acee3af5dbd901c43

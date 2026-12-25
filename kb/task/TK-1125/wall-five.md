# TK-1125 H-547 and H-552 (PS-1566): the wall's own step, and why 5 for our entry

Page: `wall-five-draft.md`. Reader: `alpha-look wall-five` (`looks/src/wallfive*`). Days 1 October - 18 December, all seen. No engine run, no filter, no rule changed. Full output: `wall-five/words.txt`; tables beside it.

Owner: «почему там именно 5%. нужно доебаться до структуры рынка, выяснить почему 5» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**Result** (after the verifier, `docs/research/reviews/tk1125-verifier-2026-12-25-wall-five.md`). A: **the wall cuts the tip; that it ends the stick is not shown** (from the same moment 47 of 100 go 0.5 % on against 57 / 59, the price equal at 10 s). B: **no step of half a lot's R or more at a gap of 5; a smaller one is not seen.**

Gates, all passed: 75 blows at the wall; at 0.02 % 23 straight on, 51 turned first, 1 neither; cell 1700 = 1 344 events, 1701 = 2 836; 20 417 blows in the ends.

## Answer A: the wall cuts the tip of the stick; that it turns the stick is not shown

By the page's line the word is «the wall ends the stick»: 27 of 100 go 0.5 % on before a 2 % turn (20 of 75) against 74 (109 of 147) and 69 (128 of 186). **The verifier's reading takes the word back:** the race is won by the second in which nobody may print past the wall.

| | wall less the line, points | 95 % band | sees (2.8 se) |
|---|---|---|---|
| bound less 2 | -47 | -60 ... -31 | 20 |
| bound less 3 | -42 | -53 ... -28 | 18 |

**What this word is made of, the attack on it.**
- **The turn comes in milliseconds.** At the wall the median turn is 2 ms after the touch; 48 of 69 turns come under 100 ms. The lines turn as fast (106 of 132, 142 of 169). A 2 % turn here is mostly a bounce inside the rush, on the stick's own side's prints. At the wall nothing may go past for up to a second. A turn that has to last 100 ms - 1 s changes nothing (-57 ... -47, verifier): not the bounce but the second wins the race.
- **The part that does not lean on the turn:** 0.5 % past within 10 s, whatever turned first: wall 35 of 75 (47 of 100), lines 137 of 147 (93) and 168 of 186 (90). A count of kinds, no band, not a word of the page.
- **From the same moment** (the first row that moved the line on, verifier): 0.5 % past within 10 s 47 of 100 at the wall, 57 and 59 at the lines, -10 [-20; +2] and -12 [-22; +1], sees 16 (with a 60 s window -13 [-24; -2] and -14 [-26; -3]): a quarter of the race's difference is left, at the edge of the noise. Where the price stands 10 s after the touch: -1.8 % against -1.7 and -1.3; at 60 s -2.7 against -2.9 and -2.3. A turn that has to last 100 ms - 1 s changes nothing (-57 ... -47).
- The rows did make room: in 74 of 75 a row moved the wall 0.5 % on within 10 s, and 20 of those 74 went.
- Without the largest coin (AGTUSDT, 8 blows) -51 / -44; without the largest day (13 October, 11 blows) -45 / -40.
- Without touches that had already jumped over 0.1 % past the line: -44 / -39. Lines without the blows that also reached the wall (chosen by what came later): -37 / -31.
- One vote a coin-day: 26 against 76 and 68. Falls 17 of 100 (4 of 24), rises 31 (16 of 51).
- How far past the old wall within 10 s, 10 / 50 / 90 of 100: -0.06 / 0.18 / 15.7 %. So one in ten still runs 15 % more.

The page's change (a way out and an order against the stick at the wall) does not follow. What stands: at the wall less of the stick runs on: 2 % past within 10 s in 35 of 100 against 48 and 74. No fill, no queue, no money was counted.
(Those three are counted from the wall's row and from the lines' touch. From the same moment they are 35 against 37 and 46, verifier § 1: the difference is the first second.)

**The clock** (no word): 39 passes after a row that let them: 6 at 0 - 50 ms, 21 at 50 - 250, 4 at 250 - 1 000, 8 later; 2 came before the next row. 27 of 39 (69 of 100, about ±16) are within 250 ms of the stamp, against 27 by chance (critic's dealt waits). Mostly with the wave (50 - 250), not at the stamp. The control on the two lines is empty: 138 of 139 and 176 of 177 had passed before such a row or never passed.

## Answer B: no step of half a lot's R or more at a gap of 5; a smaller one is not seen

A step of 0.3 R would be met in 33 of 100 (model). Without 4 December the band leaves +- 0.5 at the page's level: «our grid's number» hangs on one day.

**The ends (first word): not decidable.** Ends at a gap of 4.75 - 5.25 % against their two neighbours: with our weight 0.25+ 0.97 [0.82; 1.13], without our weight 0.86 [0.74; 0.98]. The first over the second 1.13 [0.91; 1.40] (Holm, 97.5 %): «none» needs it inside 0.75 - 1.33. With weight there is no crowd at 5 itself; the excess is the dip without weight. About 1.5 times more ends would decide «none» if the number held (model). At 3.25 - 3.5: nothing (0.95 [0.81; 1.11]).

**R (second word): our grid's number.** The step of R at a gap of 5, weight 0.25+: +0.03 R [-0.43; +0.47] (Holm, 97.5 %), inside ±0.5 R. Weight 0: +0.06; the difference -0.04 [-0.61; +0.51]. It sees 0.56 R, the difference 0.80.

**The attack on it.**
- **The band fails without the largest day.** Without 4 December (324 events) the step is +0.08 [-0.34; +0.53] at 95 %: over 0.5 by a hair. Still no step, but «inside ±0.5» is not firm. Without the largest coin (AINUSDT): +0.03 [-0.36; +0.43].
- **The live cell differs.** 1700 (blows of 5 %+): step at 5 with weight +0.73 [+0.09; +1.39]. It is not the exchange's rule by the page's line: less weight 0 it is +0.94 [-0.34; +1.81], and the border at 8 has a larger ratio (3.4 against 2.2). With a curve in the gap +0.61 [-0.05; +1.27], on coins within 2 % of their index before the blow +0.57 [-0.12; +1.30] (verifier): open, not a step of the exchange's shown.
- Fine step, 1701: +0.23 [-0.40; +0.83].
- **Seen after the look, no word:** with weight the largest step of all 17 borders is a fall at 8 %: -0.97 R [-1.55; -0.38] (1701), -0.96 [-1.50; -0.39] (live), `wall-five/b-borders*.tsv`. One of 16 borders picked after. Weight 0 at 8: -0.42 [-1.05; +0.19], the difference -0.55 [-1.40; +0.37]. A dealt border gives one so large in 1 - 2 of 1 000 (verifier), so it is not the luck of the pick; four events of one coin-day (EVAA, 5 December) hold a fifth of it: without them -0.79 [-1.52; -0.07]. A lead for days not seen.

**The 333 live events of coins that stood off their index before the blow** (gap under 5): R +0.39 against +0.39 for the rest, difference +0.01 [-0.27; +0.26].

**Money by the gap** (1701, R an event; every cell, with lots, won of 100, МПУ and the furthest print, buys and sells: `words.txt`):

| gap, % | weight 0 | under 0.25 | 0.25 + |
|---|---|---|---|
| under 3 | -0.18 (316) | +0.04 (164) | +0.04 (206) |
| 3 - 4 | +0.39 (218) | +0.29 (116) | +0.15 (181) |
| 4 - 5 | +0.31 (263) | +0.14 (128) | +0.27 (210) |
| 5 - 6 | +0.37 (138) | +0.45 (72) | +0.21 (129) |
| 6 - 8 | +0.43 (120) | +0.41 (87) | +0.74 (131) |
| 8 + | +0.08 (116) | +0.37 (92) | +0.12 (91) |

The gap before the blow (reference price over the index), 10 / 50 / 90: -5.5 / 0.10 / 1.4 %.

## Choices made where the page was silent
- The touch is looked for from the blow to its full extreme, 1 s at least, the window of the 75. A first run searched 60 s and gave the lines 170 / 210 blows and 74 / 70 of 100; the page's «about 140 and 180» is this window. The word was the same.
- «A later row» of the clock = 1 000 ms and more after the stamp that let the print. The row that let it = the first whose line is at or past the print, within the price step.
- Coin-days and 3-day blocks by UTC day of the blow (A), of the send (B).
- One event's gap comes from the order of the first grid that holds it.
- The fine step = the tape's price step of the day before under 0.01 % of the order's price.
- The furthest print beyond the entry reads our own side's prints.
- «Sees X» = 2.8 standard errors. The wider band of the two clusterings, 4 000 draws, seed 1.

## Not checked
- The bound is of 22 December; up to the next row the price stopped at it in 74 of 75 (at the lines in 15 of 333), one blow would change (verifier). No older `exchangeInfo` is held.
- A: a fair twin: 35 different ones exist, they see 50 points. No money, no fill at the wall. The lines are reached earlier in a blow than the wall.
- B: the lots are on the old clock of the map (not the mended exits). The weight is of 24 December. `LYNUSDT` out.
- One autumn: nothing here says it lasts.

## Hand check
Three blows of A (one of each kind) and three events of B, from raw prints, mark rows and fills by a script that shares no code with the reader (`tools/p42/tk1125/wallfive/hand.py`): all six agree (`wall-five/hand.txt`).

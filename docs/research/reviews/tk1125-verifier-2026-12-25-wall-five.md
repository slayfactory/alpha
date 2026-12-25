# TK-1125 verifier: the wall's own step and why 5 (H-547, H-552), `t3/tk1125-wall-five-run` @ 27ad07153 - RETURN

25.12.2026. Owner words: «почему там именно 5%. нужно доебаться до структуры рынка, выяснить почему 5» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование».

**RETURN: texts and a merge, no run.** Every count reproduces. But «the wall ends the stick» is a false yes by the page's own ruler, and «no 5 of the exchange's in our entry» is said stronger than the count sees. Master moved to a44158b12: conflicts in the card and `looks/src/main.rs`.

**CI** of 27ad07153: GC and Quality success (read).

**How.** Own Rust reader (`kb/task/TK-1125/wall-five-verify/w5v.rs`, no crate of the project; outputs `a.txt`, `b.txt`, `a-window-60s.txt` beside it): raw prints, mark rows, orders and fills. Bands: the wider of coin-days and 3-day blocks, 2 000 draws. Measured unless marked.

Scope vs owner words: A answers «чтобы не втыкаться посередине палки» only by the second sentence below; B answers «почему 5» for our entry down to half a lot's R, not to the end.
Speed first: stored tapes and marks, two parts side by side on 3 threads, 52 s; the 60 s window once more, 13 s. No engine run.

| claim | verdict |
|---|---|
| 27 of 100 against 74 and 69 | reproduces: 26.7 / 74.1 / 68.8, -47.5 [-59.4; -31.5], -42.2 [-54.4; -29.7] |
| «the wall ends the stick» | **false yes. The wall cuts the tip; it does not turn the stick** |
| R has no step at a gap of 5 | reproduces, +0.03 [-0.37; +0.42]; it says «no step of half an R», no more |
| the fall at 8 % | not the luck of a picked border (1 - 5 of 1 000); not our weight's either |
| the bound of 22.12 | in force for 74 of the 75 by their own prints |

## 1. Does the wall end the stick

**A turn that lasts does not mend the race**, 0.5 % on first, of 100:

| the turn lasts | wall | bound less 2 | bound less 3 | wall less the lines |
|---|---|---|---|---|
| 0 ms (the page) | 27 | 74 | 69 | -47 / -42 |
| 100 ms | 35 | 92 | 87 | -57 / -52 |
| 250 ms | 37 | 92 | 88 | -54 / -51 |
| 1 000 ms | 43 | 92 | 90 | -50 / -47 |

The bounce is not the fault, the second is: at a line the rush runs through in its first milliseconds, at the wall it may not for 964 ms (median; 283 - 1 995). So each has to be read from the same moment.

| 0.5 % past the old line, of 100 | wall | less 2 | less 3 | wall less the lines |
|---|---|---|---|---|
| wall from its row, lines from the touch, 1 s | 27 | 90 | 85 | -64 [-73; -52] / -58 [-69; -47] |
| the same, 3 s | 43 | 93 | 88 | -50 [-62; -35] / -45 [-59; -32] |
| the same, 10 s | 47 | 93 | 90 | -47 [-58; -32] / -44 [-56; -30] |
| **both from the first row that moved the line, 1 s** | 27 | 51 | 49 | -24 [-35; -14] / -22 [-33; -11] |
| **the same, 3 s** | 43 | 54 | 55 | -12 [-22; +1] / -12 [-23; +1] |
| **the same, 10 s** | 47 | 57 | 59 | **-10 [-20; +2] / -12 [-22; +1]** |
| 2 % past, both from that row, 10 s | 35 | 37 | 46 | -2 [-13; +12] / -12 [-23; +1] |

Where the price stands, % past the old line (mean, held to +- 15):

| | wall | less 2 | less 3 | wall less the lines |
|---|---|---|---|---|
| 1 s after the touch | -3.0 | -2.2 | -1.6 | -0.8 [-1.5; -0.1] / -1.4 [-2.1; -0.6] |
| **10 s after the touch** | -1.8 | -1.7 | -1.3 | **-0.2 [-1.2; +1.3] / -0.5 [-1.7; +1.0]** |
| **60 s after the touch** | -2.7 | -2.9 | -2.3 | **+0.2 [-0.9; +1.9] / -0.3 [-1.7; +1.5]** |

- **True: the wall cuts the tip.** 2 % past within 10 s: 35 of 100 at the wall (from its row), 48 and 74 at the lines from the touch.
- **Not true: that it turns the stick.** Sticks at the lines turn as well: of those that went past, 66 and 61 of 100 stand back under the line at 10 s (the wall: 40). Ten seconds on, the price stands in the same place.
- With the second taken out a quarter of the difference is left, 10 - 12 points at 3 - 10 s, at the edge of the noise (sees 16): on zero with the page's window, just off it with a 60 s one (-13 [-24; -2] / -14 [-26; -3], § 2). A few more sticks may stop at the wall; most of the 47 / 42 is the clock.
- So nothing here speaks for a way out **at the wall** against one at any place 12 - 15 % out. For an order against the stick it says one thing: less runs over it.

## 2. A twin of my own

Sticks that reached the same distance from the mark (10 / 15 / 20 / 25 %) on coins whose bound is 3 points and more further; the three nearest by the move of the last second and the last 10 s before the touch, another coin. 67 of 75 walls have one; **only 35 different twins**.

- The lines are smaller sticks (12.9 and 12.0 % in the last 10 s against 14.9), of the same speed in the last second. Half of the first line's blows are the wall's own blows, two seconds of fall earlier.
- Twins: race 40 against 27, -16 [-58; +16] with the twins drawn too. Same moment, 10 s: -18 [-47; +36]. All 23 sticks at 15 % on wider coins: -34 [-55; -3] in the race, -6 [-28; +23] from the same moment.
- **They do not contradict and cannot decide:** they see 50 points and more. Where the price stands at 10 s: +2.3 [-2.8; +6.7].

**The executor's deviation (147 / 186 blows, not «about 140 / 180»): accepted.** The 75 were picked by a touch between the blow and its full extreme, 1 s at least; the lines have to be picked the same way. The window was changed after a first count, and it is declared. Counted by me with 60 s: 170 / 210 blows, race 74 / 70, -47 [-60; -31] / -43 [-54; -31], as he says: the word does not hang on it. My own reading does a little: from the same moment, 10 s, 59 / 61 against 47, -13 [-24; -2] / -14 [-26; -3]. Where the price stands does not move: 10 s -0.2 [-1.2; +1.2] / -0.6 [-2.0; +0.8], 60 s -0.2 [-1.3; +1.5] / -0.8 [-2.3; +0.9].

## 3. Why 5

- **Ends:** 20 411; 0.86 [0.74; 0.98] at weight 0, 0.97 [0.81; 1.13] with weight, over each other 1.13 [0.94; 1.35] (95 %). «Not decidable» is right. A window twice as wide (looked at after, no word): 1.05 [0.93; 1.18], inside the page's 0.75 - 1.33.
- **R at 5:** +0.03 [-0.37; +0.42]; weight 0 +0.06; the difference -0.04 [-0.64; +0.48]. The same with a curve in the gap (+0.06), with the gap before the blow beside (-0.01), on coins that stood within 2 % of their index (+0.04 [-0.43; +0.53]).
- **Without 4 December** +0.08 [-0.35; +0.50] at 95 %: at the page's own level (97.5) it is out of +- 0.5. «Our grid's number» hangs on one day.
- **What it cannot see:** a step of 0.3 R is met in 33 of 100 (model, error 0.20). 0.5 R is a lot's whole mean. So the answer is «no step as large as a whole lot», not «no 5».
- **The live cell's +0.73** [+0.08; +1.42]: alone, a dealt coin gives one so large in 24 - 41 of 1 000. It is one row of five. With a curve in the gap +0.61 [-0.05; +1.27], on coins that stood near their index +0.57 [-0.12; +1.30], less weight 0 +0.94 [-0.34; +1.86]; the wider cell holds these sticks and shows nothing. **No sign that the line misses something, and no proof that it does not:** open, it sees 0.95 R.

## 4. The fall at 8 %

- 1701: -0.97 [-1.51; -0.39]. **Dealt** (no step anywhere, the residuals turned by whole coin-days or blocks, the largest of all 17 borders kept): so large a step in **1 - 2 of 1 000**, so large a ratio in **2 - 5**. Picking the border does not make it. In the live cell the ratio in 7 - 8 of 1 000, the step in 192 - 279 (its thin borders swing more).
- **Weight 0 at 8: -0.42 [-1.05; +0.19]**, under 0.25 -0.12 [-1.18; +0.60]. With weight less weight 0: -0.55 [-1.40; +0.37]. Not shown to be the exchange's.
- It stands on 37 events, 31 coin-days, mean -0.10 R, where the line goes on to about +0.9. Four events of EVAA on 5 December make -6.3 R: without them -0.79 [-1.52; -0.07], ratio 2.1. Without 4 December -1.18.
- Not the size of the blow: with a step at a blow of 8 beside it -1.04 [-1.59; -0.44].
- **A lead, not a chance hit and not a rule:** a page of its own on days not seen.

## 5. The bound

- No other day's `exchangeInfo` is in the data (`exinfo-20261222.json` alone on srv, none in the repository).
- **The prints answer for the day.** Up to the next row, nothing over 0.1 % past the line: at the wall in **74 of 75**, at the lines in 5 of 147 and 10 of 186. The price stops where the bound of 22.12 says. One would change: 1000000BOBUSDT, 1791183848965 (0.41 % past before the next row).
- No sign of a lower bound then on coins that have 15 % now: at 10 % from the mark 20 of 324 stop, as at any line (6 against 3 - 5 of 100).

## 6. Texts to paste

1. `wall-five.md`, title of A → "## Answer A: the wall cuts the tip of the stick; that it turns the stick is not shown". First line → "By the page's line the word is «the wall ends the stick»: 27 of 100 go 0.5 % on before a 2 % turn (20 of 75) against 74 (109 of 147) and 69 (128 of 186). **The verifier's reading takes the word back:** the race is won by the second in which nobody may print past the wall."
2. A, after «The part that does not lean on the turn» → "**From the same moment** (the first row that moved the line on, verifier): 0.5 % past within 10 s 47 of 100 at the wall, 57 and 59 at the lines, -10 [-20; +2] and -12 [-22; +1], sees 16 (with a 60 s window -13 [-24; -2] and -14 [-26; -3]): a quarter of the race's difference is left, at the edge of the noise. Where the price stands 10 s after the touch: -1.8 % against -1.7 and -1.3; at 60 s -2.7 against -2.9 and -2.3. A turn that has to last 100 ms - 1 s changes nothing (-57 ... -47)."
3. A, «What the page says it changes» → "The page's change (a way out and an order against the stick at the wall) does not follow. What stands: at the wall less of the stick runs on: 2 % past within 10 s in 35 of 100 against 48 and 74. No fill, no queue, no money was counted."
4. Title of B → "## Answer B: no step of half a lot's R or more at a gap of 5; a smaller one is not seen". Add: "A step of 0.3 R would be met in 33 of 100 (model). Without 4 December the band leaves +- 0.5 at the page's level: «our grid's number» hangs on one day."
5. B, live cell, last sentence → "With a curve in the gap +0.61 [-0.05; +1.27], on coins within 2 % of their index before the blow +0.57 [-0.12; +1.30] (verifier): open, not a step of the exchange's shown."
6. B, the fall at 8 % → "Weight 0 at 8: -0.42 [-1.05; +0.19], the difference -0.55 [-1.40; +0.37]. A dealt border gives one so large in 1 - 2 of 1 000 (verifier), so it is not the luck of the pick; four events of one coin-day (EVAA, 5 December) hold a fifth of it: without them -0.79 [-1.52; -0.07]. A lead for days not seen."
7. «Not checked», the bound → "The bound is of 22 December; up to the next row the price stopped at it in 74 of 75 (at the lines in 15 of 333), one blow would change (verifier). No older `exchangeInfo` is held."
8. «Not checked», A → drop "no test that the 2 % turn survives a later read"; add "a fair twin: 35 different ones exist, they see 50 points".
9. The card's item (42 on the branch, 46 at the merge) → "... at the exchange's bound 27 of 100 sticks go 0.5 % on before a 2 % turn against 74 / 69: by the page's line «the wall ends the stick», **taken back by the verifier: from the same moment 47 against 57 / 59 (-10 [-20; +2] / -12 [-22; +1], the edge of the noise), and 10 s later the price stands in the same place; the wall cuts the tip (2 % on: 35 against 48 / 74)**. Why 5: ... R has no step of half an R at a gap of 5 (+0.03 [-0.43; +0.47]; smaller ones not seen; without 4 December the band is over); ... a fall at 8 with weight (-0.97; dealt 1 - 2 of 1 000; weight 0 -0.42; a fifth on one coin-day): a lead." «No critic, no verifier yet» goes.
10. Ledger row 13, result → "race -47 / -42 by the page's line; from the same moment -10 [-20; +2] / -12 [-22; +1]: the wall cuts the tip, a turn is not shown". Row 14 → "ends not decidable 1.13 [0.91; 1.40]; R at 5 +0.03 [-0.43; +0.47], no step of 0.5 R, smaller not seen; the fall at 8: dealt 1 - 2 of 1 000, a lead".
11. Merge: master a44158b12 conflicts in `kb/task/TK-1125.md` (42 is the exit clock's on master, this one becomes 46) and `looks/src/main.rs` (keep both modules and both arms); `t3/tk1125-mark-fade-trade` @ 1aedeb28e conflicts in the same two. `mark-study.md` merges clean with both.

**The one sentence for the owner:** «Стена биржи только срезает кончик палки: секунду дальше печатать нельзя, а через 10 секунд цена стоит там же, где у палок без стены; и своей пятёрки биржи в нашем входе не видно, но мелкую, меньше половины R, мы бы и не заметили.»

## Development

- What works in A: less runs over an order at the wall. That is a count of fills and of our 500 $ there, beside the same order 2 points earlier.
- The first second after the row still differs (27 against 51 / 49): the place to look if the wall is to say anything about the turn.
- The fall at 8 on fresh days, with EVAA apart.

## Not checked

- Money, fills, queue at the wall. The fine-step row, buys and sells, the table of money by cells (the cell counts of the fit agree: 921 / 530 / 806 and 360 / 249 / 377).
- The clock's 39 passes; the Chronicle entries; the executor's tests beyond CI.
- «From the same moment» was looked at after the page: a reading that takes a word back, not a new word. A line that was passed and left again before its row counts as not past.

**Delta 25.12, @ 4c2619df7: LAND.** The 11 texts stand in the note, the card (item 46) and rows 13 / 14; master a44158b12 is inside, `main.rs` holds both modules and arms, reader code and tables are unchanged since 27ad07153, GC and Quality success; his own line (2 % past from the same moment 35 against 37 / 46) equals my `a.txt`. Texts only, no recount. Two words to mend at the merge, they hold nothing up: «half a lot's R» is my own bad wording (note: Result and title of B; here: Scope and text 4) and means half an R (0.5 R); «no critic» in item 46 means none on the result, the page had one (13 texts).

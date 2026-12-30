# TK-1125 H-645: where C's small sticks lose

**The sticks earn less a lot because each risks less: 2.6 | 2.7 $ against version 4's 4.2 | 4.3 (a stop of 0.97 | 0.95 % against 1.66 | 1.69, the same order in $). Per $ at risk they win more, 1.76 | 1.89 R against 1.63 | 1.72. C's risk-reward gap to version 4 in R, 0.04 | 0.08, is inside its noise. No kind of exit carries it.**

A better sale at the stop could give C + 95 | + 23 $ if its market-sold stops lost what version 4's lose, and + 394 | + 89 $ if no stop lost over 1.03 R (hindsight). Neither rule below is run.

The parts: the kinds of exit (table 1), the gap to version 4 kind by kind (table 2), what was known at the send (table 3), the two rules (end of page).

The code of the count is not on the trunk: tag `archive/tk1125-h645-lost-sticks` (commit e861d4fca) holds `alpha-rows --lots`, `looks/lots/src/bin/lost-sticks.rs`, the rows and `tools/p42/tk1125/lost-sticks/run.sh`; check the tag out and run `run.sh` to rebuild `lost-sticks/lost.tsv` (12 s on stored lots).

Owner: «меня интересует всегда просадка и риск ревард» · «ну давай ещзе поищешь взлом для сокращения риска» · «таймер мне совсем не нравится».

**Thesis (written before the count).** The small sticks win less for each loss than version 4 (72 days: risk-reward 1.64 against 1.87) because **one** kind of exit loses more per lot, not because every exit is a little worse. **False if the gap is spread evenly over the kinds.** The 72 days it names are not read here; on these ranges the gap is 0.09 | 0.11 in $, not 0.23.

This is a count: no rule is run, no verdict. Days read: February - July and 1 October - 18 December 2026 only (FJ | OD). The 72 days and 2025 are not read.

## Rows and columns, written before the numbers

- **Lots:** the lots C (`d4 life=40 caps=300 room=500`, judged at the send, 4 ms) takes on its real path, four grids; counts and $ are a grid (the sum of the four / 4). Version 4 alone (`v4`) is read beside as the reference.
- **Groups:** version 4's lots on the list's coins; version 4's still lots; the small sticks on the list's coins (S); the still sticks. Each long / short / all.
- **Kind of a lot, one each, in this order:**
  1. `take`: the third at +2.5 % filled (whatever closed the rest);
  2. the engine's exit of the lot is the stop (`fills.tsv` `how` = 4), split by how the reader sold it: `stop-at-once` (the limit took at its arrival: the stored market sale), `stop-rested` (the limit rested and filled within its 100 ms), `stop-market` (sold at the market after 100 ms, a partly filled limit included);
  3. `colour`: the engine's colour exits (`how` 30, and 36 = the colour break with the position in minus);
  4. `other`: the rest (end of the tape, netted).
- **The stop's split:** the trigger is `t_out_ms - mx_stop_gap_ms`; the reader's sale at or before trigger + 105 ms = rested and filled, later = market; equal to the market sale in time and $ = at once. No stop is inferred from a lot's $.
- **R** of a lot = its $ / (its $ size x its stop distance, the engine's `rr-lots.tsv` `r_pct`): the stop distance is 1 R, fees are inside.
- **Table 1, a kind a row:** lots a grid, won %, $ won, $ lost, the middle and the tenth-worst loss in R and in $, share of all lost $, risk-reward (mean winning lot / mean losing lot, the program's) with that kind left out (the lots are taken out of the sum; the brake is not replayed).
- **Table 2, the gap:** C's risk-reward against version 4's alone, as a sum over the kinds: for each kind its share of the lots and its $ loss per losing lot against version 4's; «closed» = C's lots of the kind lose per losing lot what version 4's lots of that kind lose, the counts kept: the risk-reward and the $ that gives. Also the same in R, so that the sticks' smaller order does not hide the loss. The gap is «carried by one kind» if closing it alone gives at least two thirds of the gap on both ranges, «spread» otherwise.
- **Table 3, before the send (only for the kind that carries the gap, or for the worst two if it is spread):** blow in %, stop in %, the blow's largest 1 s move and ms from its first 5 % print to the bounce, hour (GMT+4), list or still, side, minutes since the coin's last stick (candidates of the same grid): the middle of the lots of the kind beside the other lots', both ranges. Named only what splits the same way on both ranges; the number of looks is given. $ in the book, the spread and the day's volume are not in the stored files: not counted unless a stored source is found.
- **Rules:** at most two, proposed only, none run: testable on new days, no timer, no holding of losses, no bigger size; with each, the winners it would cost by the count.

Program (in the tag): `alpha-rows --lots` (the dealt lots) and `lost-sticks` (the join with the engine's files and the tables), on the stored tables and `box:offload-srv-2026-12-28/tk1125-double-set-lots.tar.zst`; no engine pass.

## The count (30.12)

**The largest difference by kind is in the stops sold at the market after 100 ms: in R they lose 0.27 | 0.25 more per losing lot than version 4's, and closing that alone gives 172 % | 59 % of the R gap; the gap itself is -0.04 [-0.14 .. +0.07] | -0.08 [-0.29 .. +0.11], so its shares say little; by the mark written above (two thirds on both ranges) the gap is therefore «spread», not «one kind».** Rested stops (+0.01 | +0.01) and colour exits (+0.01 | +0.08) lose a little more per lot in R too, worth +11 | +5 and +2 | +3 $. In $, C does not lose more per lot at all: its mean losing lot is 0.81 | 0.86 of version 4's and its mean winning lot 0.77 | 0.81, so in $ both the wins and the losses of the sticks are smaller: a smaller bet. In R their wins are larger (1.76 | 1.89 against 1.63 | 1.72) and so are their losses (0.92 | 0.91 against 0.83 | 0.83), the latter because version 4 has 75 | 31 lots that took the third and lost 0.25 R.

C = 8 170 | 1 701 $, fall 7.17 | 5.88 %, judged at the send (the program's own line, as `double-days.md` has it). Every dealt lot (24 518 in four grids, both rows) was found in the engine's files; none was guessed. A rested limit's sale stands at most 100 ms after the trigger and a market sale at least 108 ms after it, so the two do not mix. Files: `lost-sticks/lost.tsv` (every group, side, both rows), rows and glue in the tag, `tools/p42/tk1125/lost-sticks/`.

### Table 1: C's lots by kind, FJ \| OD, all sides, $ a grid

| kind | lots | won % | $ won | $ lost | middle loss R | 1 in 10 loss R | middle loss $ | 1 in 10 loss $ | % of lost $ | RR without it, $ | RR without it, R |
|---|---|---|---|---|---|---|---|---|---|---|---|
| take | 918 \| 255 | 92 \| 91 | 5567 \| 1705 | 74 \| 25 | 0.16 \| 0.19 | 0.44 \| 0.47 | 0.61 \| 0.91 | 1.71 \| 2.10 | 2 \| 2 | 1.52 \| 1.53 | 1.56 \| 1.58 |
| stop-at-once | 720 \| 207 | 38 \| 37 | 494 \| 143 | 807 \| 257 | 0.62 \| 0.61 | 0.99 \| 0.98 | 1.56 \| 1.74 | 3.84 \| 4.33 | 25 \| 22 | 1.67 \| 1.98 | 1.72 \| 1.95 |
| stop-rested | 455 \| 200 | 0 \| 0 | 0 \| 0 | 1500 \| 687 | 1.03 \| 1.03 | 1.03 \| 1.03 | 3.04 \| 3.11 | 4.94 \| 4.94 | 47 \| 59 | 2.13 \| 2.46 | 2.16 \| 2.38 |
| stop-market | 116 \| 31 | 1 \| 0 | 12 \| 0 | 759 \| 187 | 1.84 \| 1.50 | 3.31 \| 4.14 | 5.81 \| 5.17 | 10.81 \| 10.31 | 24 \| 16 | 2.22 \| 2.24 | 2.31 \| 2.24 |
| colour | 1087 \| 185 | 95 \| 93 | 5305 \| 1023 | 66 \| 13 | 0.39 \| 0.30 | 0.80 \| 0.69 | 1.19 \| 0.93 | 2.77 \| 2.10 | 2 \| 1 | 1.89 \| 2.01 | 1.93 \| 1.93 |
| ALL | 3297 \| 878 | 65 \| 55 | 11377 \| 2871 | 3207 \| 1170 | 1.01 \| 1.02 | 1.09 \| 1.04 | 2.53 \| 2.65 | 4.94 \| 4.94 | 100 \| 100 | 1.88 \| 2.04 | 1.93 \| 2.01 |

### The sticks alone

| kind | lots | won % | $ won | $ lost | middle loss R | 1 in 10 loss R | middle loss $ | 1 in 10 loss $ | % of lost $ | RR without it, $ | RR without it, R |
|---|---|---|---|---|---|---|---|---|---|---|---|
| take | 440 \| 110 | 100 \| 98 | 2568 \| 758 | 0 \| 2 | 0.07 \| 0.42 | 0.07 \| 0.42 | 0.06 \| 1.51 | 0.06 \| 1.51 | 0 \| 0 | 1.61 \| 1.48 | 1.58 \| 1.57 |
| stop-at-once | 513 \| 147 | 41 \| 40 | 319 \| 97 | 434 \| 129 | 0.59 \| 0.55 | 0.99 \| 0.97 | 1.33 \| 1.43 | 2.77 \| 2.56 | 26 \| 22 | 1.59 \| 1.96 | 1.62 \| 2.01 |
| stop-rested | 292 \| 127 | 0 \| 0 | 0 \| 0 | 791 \| 354 | 1.03 \| 1.03 | 1.03 \| 1.04 | 2.74 \| 2.80 | 3.55 \| 3.58 | 48 \| 59 | 2.10 \| 2.39 | 2.08 \| 2.40 |
| stop-market | 66 \| 19 | 0 \| 0 | 0 \| 0 | 383 \| 104 | 2.03 \| 1.50 | 3.67 \| 4.61 | 4.57 \| 4.58 | 9.84 \| 11.29 | 23 \| 17 | 2.22 \| 2.27 | 2.29 \| 2.31 |
| colour | 798 \| 118 | 97 \| 93 | 3424 \| 522 | 27 \| 7 | 0.35 \| 0.30 | 0.72 \| 0.72 | 0.85 \| 0.73 | 2.33 \| 1.76 | 2 \| 1 | 1.84 \| 2.05 | 1.93 \| 2.03 |
| ALL | 2110 \| 520 | 67 \| 53 | 6312 \| 1377 | 1635 \| 596 | 1.02 \| 1.03 | 1.04 \| 1.04 | 2.44 \| 2.49 | 3.60 \| 3.60 | 100 \| 100 | 1.88 \| 2.03 | 1.91 \| 2.06 |

### Version 4's lots inside C

| kind | lots | won % | $ won | $ lost | middle loss R | 1 in 10 loss R | middle loss $ | 1 in 10 loss $ | % of lost $ | RR without it, $ | RR without it, R |
|---|---|---|---|---|---|---|---|---|---|---|---|
| take | 478 \| 145 | 85 \| 85 | 2998 \| 947 | 74 \| 23 | 0.17 \| 0.19 | 0.44 \| 0.47 | 0.61 \| 0.91 | 1.71 \| 2.10 | 5 \| 4 | 1.61 \| 1.66 | 1.49 \| 1.62 |
| stop-at-once | 207 \| 60 | 30 \| 28 | 174 \| 46 | 373 \| 128 | 0.68 \| 0.76 | 0.98 \| 1.01 | 2.57 \| 3.11 | 4.62 \| 4.86 | 24 \| 22 | 1.87 \| 1.95 | 1.83 \| 1.90 |
| stop-rested | 163 \| 73 | 0 \| 0 | 0 \| 0 | 709 \| 334 | 1.02 \| 1.02 | 1.02 \| 1.02 | 4.93 \| 4.93 | 4.95 \| 4.96 | 45 \| 58 | 2.32 \| 2.52 | 2.24 \| 2.37 |
| stop-market | 51 \| 12 | 2 \| 0 | 12 \| 0 | 376 \| 83 | 1.56 \| 1.53 | 2.98 \| 3.28 | 7.06 \| 6.62 | 11.51 \| 10.31 | 24 \| 14 | 2.33 \| 2.15 | 2.30 \| 2.15 |
| colour | 288 \| 67 | 92 \| 93 | 1881 \| 501 | 39 \| 6 | 0.45 \| 0.32 | 0.82 \| 0.47 | 1.34 \| 1.53 | 3.17 \| 2.25 | 2 \| 1 | 1.90 \| 1.88 | 1.94 \| 1.83 |
| ALL | 1187 \| 357 | 62 \| 57 | 5065 \| 1494 | 1572 \| 574 | 1.00 \| 1.01 | 1.22 \| 1.02 | 3.73 \| 4.77 | 4.97 \| 4.96 | 100 \| 100 | 1.99 \| 2.00 | 1.95 \| 1.95 |

Version 4 has 1 187 | 357 lots here and 1 482 | 474 alone. Its orders are refused 293 | 112 times a grid because a stick holds the coin, 981 | 489 $ at C's size, and 32 | 27 times for the room. The sticks that hold the coin at that moment lose 259 | 158 $; all the others make 4 936 | 939 $ (`tk1125-critic-2026-12-31-lost-sticks.md`).

### Version 4 alone (the ruler)

| kind | lots | won % | $ won | $ lost | middle loss R | 1 in 10 loss R | middle loss $ | 1 in 10 loss $ | % of lost $ | RR without it, $ | RR without it, R |
|---|---|---|---|---|---|---|---|---|---|---|---|
| take | 582 \| 203 | 87 \| 85 | 3712 \| 1366 | 76 \| 34 | 0.14 \| 0.15 | 0.44 \| 0.47 | 0.59 \| 0.72 | 1.79 \| 2.10 | 4 \| 5 | 1.62 \| 1.68 | 1.52 \| 1.53 |
| stop-at-once | 269 \| 85 | 30 \| 34 | 221 \| 74 | 474 \| 151 | 0.65 \| 0.76 | 0.98 \| 1.01 | 2.35 \| 2.81 | 4.62 \| 4.86 | 25 \| 22 | 1.83 \| 2.13 | 1.82 \| 2.07 |
| stop-rested | 207 \| 90 | 0 \| 0 | 0 \| 0 | 894 \| 389 | 1.02 \| 1.02 | 1.02 \| 1.02 | 4.92 \| 4.93 | 4.95 \| 4.95 | 46 \| 58 | 2.33 \| 2.75 | 2.27 \| 2.60 |
| stop-market | 58 \| 15 | 2 \| 0 | 12 \| 0 | 434 \| 96 | 1.65 \| 1.36 | 2.98 \| 3.28 | 6.92 \| 6.40 | 12.20 \| 10.31 | 23 \| 14 | 2.29 \| 2.32 | 2.30 \| 2.29 |
| colour | 366 \| 80 | 92 \| 94 | 2363 \| 606 | 43 \| 6 | 0.30 \| 0.32 | 0.82 \| 0.47 | 1.20 \| 1.48 | 3.10 \| 2.25 | 2 \| 1 | 1.89 \| 2.06 | 1.95 \| 2.04 |
| ALL | 1482 \| 474 | 62 \| 58 | 6308 \| 2046 | 1921 \| 676 | 1.01 \| 1.01 | 1.14 \| 1.02 | 3.75 \| 4.37 | 4.97 \| 4.96 | 100 \| 100 | 1.98 \| 2.15 | 1.97 \| 2.09 |

### The sticks, list and still coins apart, long and short: the stop-market lots

| group | side | lots | $ lost | middle loss R | 1 in 10 loss R | % of the group's lost $ |
|---|---|---|---|---|---|---|
| sticks-list | all | 44 \| 13 | 218 \| 70 | 2.15 \| 1.56 | 3.67 \| 4.61 | 20 \| 14 |
| sticks-list | long | 23 \| 8 | 110 \| 43 | 1.85 \| 1.68 | 3.12 \| 4.83 | 19 \| 21 |
| sticks-list | short | 20 \| 5 | 108 \| 27 | 2.21 \| 1.29 | 3.67 \| 4.61 | 22 \| 10 |
| sticks-still | all | 22 \| 6 | 165 \| 34 | 1.98 \| 1.50 | 3.37 \| 4.49 | 29 \| 30 |
| sticks-still | long | 22 \| 6 | 165 \| 34 | 1.98 \| 1.50 | 3.37 \| 4.49 | 29 \| 30 |
| sticks-still | short | - \| - | - \| - | - \| - | - \| - | - \| - |
| v4-list | all | 34 \| 9 | 216 \| 66 | 1.48 \| 1.53 | 2.84 \| 4.14 | 19 \| 14 |
| v4-list | long | 14 \| 3 | 92 \| 33 | 1.46 \| 3.28 | 2.84 \| 4.14 | 18 \| 18 |
| v4-list | short | 21 \| 6 | 124 \| 33 | 1.56 \| 1.35 | 2.74 \| 2.12 | 20 \| 12 |
| v4-still | all | 16 \| 3 | 160 \| 18 | 1.99 \| 1.36 | 3.36 \| 1.91 | 35 \| 14 |
| v4-still | long | 16 \| 3 | 160 \| 18 | 1.99 \| 1.36 | 3.36 \| 1.91 | 35 \| 14 |
| v4-still | short | - \| - | - \| - | - \| - | - \| - | - \| - |

### Table 2: the gap, one kind closed to version 4's loss per losing lot (counts kept)

in R (size does not enter):

| kind | FJ share C / v4 | FJ loss a losing lot C / v4 | FJ RR if closed | FJ $ | OD share C / v4 | OD loss C / v4 | OD RR if closed | OD $ |
|---|---|---|---|---|---|---|---|---|
| take | 28 / 39 % | 0.26 / 0.25 | 1.932 | +2 | 29 / 43 % | 0.23 / 0.24 | 2.009 | -2 |
| stop-at-once | 22 / 18 % | 0.57 / 0.60 | 1.907 | -41 | 24 / 18 % | 0.60 / 0.64 | 1.977 | -20 |
| stop-rested | 14 / 14 % | 1.03 / 1.02 | 1.938 | +11 | 23 / 19 % | 1.03 / 1.02 | 2.020 | +5 |
| stop-market | 4 / 4 % | 2.17 / 1.89 | 1.993 | +95 | 4 / 3 % | 1.96 / 1.71 | 2.055 | +23 |
| colour | 33 / 25 % | 0.40 / 0.39 | 1.933 | +2 | 21 / 17 % | 0.36 / 0.28 | 2.017 | +3 |

Risk-reward, C against version 4: 1.931 against 1.967 (FJ), 2.011 against 2.086 (OD).

in $ (C's sticks are smaller orders: a $ closing mostly raises C's losses):

| kind | FJ share C / v4 | FJ loss a losing lot C / v4 | FJ RR if closed | FJ $ | OD share C / v4 | OD loss C / v4 | OD RR if closed | OD $ |
|---|---|---|---|---|---|---|---|---|
| take | 28 / 39 % | 1.02 / 1.01 | 1.884 | +1 | 29 / 43 % | 1.03 / 1.10 | 2.036 | -2 |
| stop-at-once | 22 / 18 % | 1.80 / 2.51 | 1.714 | -318 | 24 / 18 % | 1.96 / 2.69 | 1.886 | -95 |
| stop-rested | 14 / 14 % | 3.30 / 4.32 | 1.645 | -465 | 23 / 19 % | 3.44 / 4.32 | 1.771 | -177 |
| stop-market | 4 / 4 % | 6.58 / 7.62 | 1.815 | -121 | 4 / 3 % | 6.04 / 6.38 | 2.020 | -11 |
| colour | 33 / 25 % | 1.28 / 1.49 | 1.877 | -11 | 21 / 17 % | 1.08 / 1.27 | 2.035 | -2 |

Risk-reward, C against version 4: 1.884 against 1.978 (FJ), 2.039 against 2.153 (OD).

Only the sticks' lots closed, in R: stop-market gives 1.998 (+82 $) | 2.047 (+17 $). Why the sticks lose more R there is not measured; their stops are tighter (the stop-market sticks 0.95 | 1.00 % of the entry, C's other lots together 1.10 | 1.12 %), so the same slip past the stop is more R - a guess.

The closing changes the loss per losing lot only. It does not see the wins or the mix of kinds.

### Table 3: what was known at the send, the kind's lots beside the others (middle; shares are %)

stop-market, sticks:

| known at the send | FJ kind / others | OD kind / others |
|---|---|---|
| blow % | 3.81 / 3.81 | 3.99 / 3.74 |
| stop % | 0.95 / 0.95 | 1.00 / 0.93 |
| largest 1 s move % | 3.81 / 3.81 | 3.99 / 3.73 |
| first 5 % print to bounce, ms | 1.00 / 1.00 | 2.00 / 2.00 |
| hour, GMT+4 | 13.00 / 12.00 | 12.00 / 12.00 |
| still coin, % of lots | 33.59 / 30.82 | 31.58 / 16.45 |
| long, % of lots | 68.70 / 70.27 | 73.68 / 51.15 |
| minutes since the coin's last stick | 1721.26 / 1659.34 | 1150.70 / 425.86 |

stop-market, all:

| known at the send | FJ kind / others | OD kind / others |
|---|---|---|
| blow % | 4.67 / 4.39 | 4.81 / 4.50 |
| stop % | 1.17 / 1.10 | 1.20 / 1.12 |
| largest 1 s move % | 4.64 / 4.38 | 4.81 / 4.48 |
| first 5 % print to bounce, ms | 2.00 / 2.00 | 3.00 / 3.00 |
| hour, GMT+4 | 13.00 / 12.00 | 12.00 / 12.00 |
| still coin, % of lots | 33.05 / 29.10 | 29.03 / 18.63 |
| long, % of lots | 64.38 / 66.29 | 64.52 / 51.34 |
| minutes since the coin's last stick | 2342.65 / 1322.32 | 1150.70 / 357.71 |

stop-rested, sticks:

| known at the send | FJ kind / others | OD kind / others |
|---|---|---|
| blow % | 3.73 / 3.82 | 3.68 / 3.76 |
| stop % | 0.93 / 0.95 | 0.92 / 0.94 |
| largest 1 s move % | 3.73 / 3.82 | 3.68 / 3.75 |
| first 5 % print to bounce, ms | 2.00 / 1.00 | 2.00 / 2.00 |
| hour, GMT+4 | 11.00 / 12.00 | 13.00 / 11.00 |
| still coin, % of lots | 30.65 / 30.95 | 16.54 / 17.15 |
| long, % of lots | 70.03 / 70.25 | 44.88 / 54.26 |
| minutes since the coin's last stick | 917.02 / 1790.68 | 319.33 / 447.47 |

stop-rested, all:

| known at the send | FJ kind / others | OD kind / others |
|---|---|---|
| blow % | 4.26 / 4.41 | 4.39 / 4.56 |
| stop % | 1.06 / 1.10 | 1.10 / 1.14 |
| largest 1 s move % | 4.25 / 4.40 | 4.41 / 4.53 |
| first 5 % print to bounce, ms | 2.00 / 2.00 | 3.00 / 3.00 |
| hour, GMT+4 | 12.00 / 12.00 | 13.00 / 11.00 |
| still coin, % of lots | 27.69 / 29.49 | 19.00 / 19.00 |
| long, % of lots | 64.89 / 66.44 | 45.50 / 53.67 |
| minutes since the coin's last stick | 943.38 / 1440.20 | 302.29 / 395.62 |

64 comparisons (8 features x 2 kinds x 2 groups x 2 ranges). What splits the stop-market lots the same way on both ranges: **within the sticks**, still coins (34 against 31 %, 32 against 16 %) and a longer pause since the coin's last stick (1721 against 1659 min, 1151 against 426); the blow and the stop are equal on February - July (3.81 | 3.81 %, 0.95 | 0.95 %). **In all of C**, a deeper blow (4.67 against 4.39, 4.81 against 4.50 %), a wider stop (1.17 against 1.10, 1.20 against 1.12 %), still coins and the longer pause; that mixes the sticks with version 4's lots. Each split is small on one range or both, so no rule is built on it. For the rested stops the same-sign splits are the reverse: a shallower blow, a tighter stop, a shorter pause. The long share points opposite ways. $ in the book at the send, the spread and the day's volume are not in the stored files: **not counted**.

### Two rules, proposed and not run

No split at the send is large enough on both ranges to choose lots by, so both rules act only on a lot already stopped; neither touches a take or a colour exit. Both are testable on new days from stored prints.

1. **A second price under the stop for the sticks:** if the limit has not filled and a print goes half a stop distance past the stop, cancel the limit and sell at the market then, not at the 100 ms. A price, not a clock; no loss is held longer than now; no size changes. Cost by the count: no winner is touched; a rested limit that would still have filled after that print is sold worse (the 292 \| 127 rested stop lots a grid are the ones at risk; how many of them see that print is not counted).

2. **The sticks' limit one or two price steps past the stop** (a marketable limit with a floor), so it fills in more of the fast slips. No clock, no holding, no size. Cost by the count: every rested limit that fills now sells at most that many steps worse (292 \| 127 lots a grid); no winner is touched.

Brought to version 4's sales the two could give + 95 | + 23 $. H-643 (another wait at the stop) did not pay; these two move a price, not the wait.

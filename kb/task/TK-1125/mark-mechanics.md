# TK-1125, study of the mark price, block M: how the mark and the index are made (M1, M2, M2b, F2, M4)

24.12.2026, executor. Owner: «почему там именно 5%. нужно доебаться до структуры рынка, выяснить почему 5» · «марк прайс же зависит от спота, даже если спота нет на бинансе. как это вообще работает?». No price of ours, no order, no money: nothing here is a trading result. Study plan: `mark-study.md` (branch `t3/tk1125-behind`). All numbers measured unless marked «reading».

## Result

**The 5 %: beyond a gap of 2 - 4 % our futures' moves stop passing into the index on three coins (EVAA, BULLA, BTW). Whether they are held or thrown out this table cannot say, nor where the line stands. On the level one coin shows a hold at 5 %: AKE 05.11, the index stood 1.75 % off the spot venues at a gap of 13.9 % (weight 0.353 x 5 = 1.76; 401 rows from a gap of 4.7 %, one coin-day).** (The level on AKE: verifier.) On a pool the pass-through falls from 2 % on, but a pool of coins with a sharp edge each at its own place looks the same.

Coin by coin on the unbent axis (gap = futures / index; a reading): EVAA and BULLA pass about 0.1 or less from 2.5 – 3 % on, BTW falls later (0.20 at 3.5 – 4, 0.14 at 4 – 5, verifier); from 3 % up the bands are wide (3 – 18 coin-days).

**On jumps: not decidable on jumps, sees 0.21 of slope, a holding rule makes 0.05 - 0.11.**

- Mark = median(index x (1 + last funding x part of the interval left), index + mean of (futures - index) over 30 s, last futures price), **then held at 3 % a row** (3 728 rows at 3.000, 19 above). 30 s beats 60 s in every month; 30 and 35 s are not told apart. In hours of a large gap the formula misses by 0.1 - 0.3 % at the median, measured without the 3 % hold. (The funding term, 35 s and the miss: verifier.)
- The index is a second behind our futures: in the row right after a jump its median step is 0; our futures' prices 950 ms before the stamp foretell the next row best.
- From our own futures alone: 0.15 of the index step on rows that **turned out** to move 0.3 % and more. **Known beforehand, nothing: when the forecast is 0.3 % and more the index goes that way in 61 of 100 [59; 63], 0.3 % and more in 36, and the forecast is worse than «no change» (-0.18; at half size +0.02). The mark goes that way in 79 of 100 [77; 80], 0.14 foretold.** (Beforehand: verifier.)
- **One update of the index moves 5 % at most.** 633 rows of exactly 5.000 % (109 coins, 204 coin-days, 1 row in 104 000). A row can hold two updates: 55 of the 407 larger steps are exactly +10.25 or -9.75 %, 4 are beyond. The limit holds in 1 036 of 1 040. (204 coin-days, 55, 4, 1 036 of 1 040: verifier.)

Data: stored mark rows, 505 coins, 66.1 M rows, 1 October – 18 December (hours near a blow or near the wall); random set, 1 500 coin-hours drawn evenly from 989 592 (538 contracts, seed 20261224, `need-random.tsv`), 496 coins, 5.4 M rows, none missing at the vendor. Weights of the index: `/fapi/v1/constituents` of 24.12.2026 (521 contracts answered, 18 did not; `constituents-20261224.jsonl`, the only copy). The store was fetched again on 24.12 after a restart and is 1.47 M rows (20 coins) shorter (verifier); only `m2-gap-raw.tsv` was read from it.

## M2. The 5 % rule of the index

Texts of the exchange differ: 5 % (1.05 / 0.95) in some versions of its page, 3 % (1.03 / 0.97) in others, by the summary of a search; the page itself refuses automated reading (verifier).

### The table: small moves of the futures at a standing gap

How much of a small move (0.05 – 1 % over 3 rows) of our futures passes into the index, by how far the futures already stand from the other sources (`others = (index − w × futures) / (1 − w)`, futures 950 ms before the stamp). Stored set, both sides, band by coin-days (`stored/m2-gap.tsv`).

| gap futures / others, % | weight 0 (control) | under 0.25 | 0.25 and more |
|---|---|---|---|
| 0 – 1 | 0.39 | 0.37 | **0.43** [0.41; 0.44] |
| 1 – 2 | 0.37 | 0.35 | **0.39** [0.36; 0.42] |
| 2 – 3 | 0.40 | 0.37 | **0.32** [0.29; 0.34] |
| 3 – 4 | 0.42 | 0.35 | **0.27** [0.22; 0.31] |
| 4 – 4.5 | 0.43 | 0.44 | **0.20** [0.13; 0.27] |
| 4.5 – 5 | 0.41 | 0.30 | **0.16** [0.07; 0.27] |
| 5 – 5.5 | 0.42 | 0.29 | **0.12** [0.01; 0.23] |
| 6 – 8 | 0.43 | 0.27 | **0.10** [−0.03; 0.24] |
| 8 – 12 | 0.40 | 0.36 | **0.13** [0.03; 0.28] |

- Rows: 0.25+ 1.74 M at 0 – 1, 2 500 – 17 000 a bin from 5 up; control 3.5 M and 11 000 – 33 000.
- The drop for 0.25+ is 0.43 → about 0.10 = 0.33; the median weight of that group is 0.33. Under 0.25 drops less, weight 0 not at all. Reading: what goes away is the pass-through of our futures' moves (held or thrown out is not told). What stays beyond 5 % (and all of the control's line) is the other venues moving with us.
- **The axis bends.** «others = (index − w × futures) / (1 − w)» is right only while our futures are in. Once they are out, the true gap is shown 1 / (1 − w) times too large: for a weight thrown out, 5 % on the page is 3.4 % at w 0.33 and 2.5 % for EVAA. So «gone by 5» does not say where the exchange's line is.
- Half of the drop is reached at 3 – 4 %, not at 5. Reading: today's weights and a weighted mean in place of the exchange's median of sources smear the gap by a point or two. A rule with a threshold lower than 5 % is not excluded by this table.
- «Held at 1.05 of the median» and «weight zero» both give no pass-through: this table cannot tell them apart. Rows under 5 % that came after a gap of 5+ in the last 60 rows pass the same (4 – 4.5: 0.102 against 0.102 for all), so no «let back only within 3 %» is seen.
- **It rests on three coins.** EVAA, BULLA and BTW hold 78 % of the 41 653 rows beyond 5 %. With 100 rows and more beyond 5 % there are 7 coins of weight 0.25+ (`stored/m2-gap-coins.tsv`). Fall from «gap under 2» to «5 and more»: EVAA 0.39 → 0.04 (w 0.50), BULLA 0.36 → 0.03 (0.29), BTW 0.42 → 0.15 (0.30), AKE 0.52 → 0.30 (0.35), RIVER 0.39 → 0.31 (173 rows), IOST 0.52 → 0.48 (none), SIREN 0.31 → 0.60 (the other way, 240 rows).
- **The level tells «held» from «out»** (verifier; index against the spot venues on tape, prices still 3 s; held at c it stands w × min(gap, c) off). AKE 05.11, index off at gaps 4.7 / 5.7 / 13.9 %: 1.81 / 1.72 / 1.75 %; held at 5 gives 1.76, held at 3 gives 1.06, out 0. BTW stands lower than any hold (0.30 of its index is on no tape, so «out» is not proven); ORDER reads between.
- Random set: almost no rows with a gap (0.25+: 0.36 at 0 – 1, control 0.23; nothing to read from 2 % up).

### The three coins one by one, on the axis where our futures are out

Same reading (moves 0.05 – 1 % over 3 rows, futures 950 ms before the stamp), gap = futures / index with no division by 1 − w. A cell: share passed [band by coin-days] coin-days (`stored/m2-gap-raw.tsv`).

| gap futures / index, % | EVAA (w 0.50) | BULLA (w 0.29) | BTW (w 0.30) |
|---|---|---|---|
| 0 – 1 | 0.39 [0.35; 0.42] 46 | 0.36 [0.32; 0.41] 63 | 0.42 [0.41; 0.43] 65 |
| 1 – 1.5 | 0.35 [0.29; 0.41] 38 | 0.31 [0.25; 0.35] 49 | 0.40 [0.36; 0.44] 57 |
| 1.5 – 2 | 0.33 [0.27; 0.39] 32 | 0.26 [0.19; 0.33] 36 | 0.37 [0.30; 0.42] 37 |
| 2 – 2.5 | 0.20 [0.06; 0.30] 24 | 0.25 [0.16; 0.46] 33 | 0.31 [0.22; 0.37] 26 |
| 2.5 – 3 | 0.10 [−0.01; 0.53] 21 | 0.09 [−0.04; 0.16] 23 | 0.32 [0.20; 0.43] 19 |
| 3 – 3.5 | 0.08 [−0.13; 0.22] 12 | 0.08 [−0.15; 0.29] 18 | 0.27 [0.08; 0.56] 17 |
| 3.5 – 4 | −0.05 [−0.39; 0.06] 6 | 0.08 [−0.08; 0.82] 15 | 0.29 [0.15; 0.52] 11 |
| 4 – 5 | 0.01 [−0.59; 0.06] 9 | 0.03 [−1.27; 0.10] 13 | 0.09 [−0.16; 0.19] 10 |
| 5 – 6 | 0.07 [0.02; 0.57] 4 | −0.02 [−0.89; 0.02] 7 | 0.28 [0.17; 0.62] 10 |
| 6 – 8 | 0.12 [0.09; 0.85] 3 | 0.07 [−0.46; 0.24] 8 | 0.17 [0.09; 0.69] 6 |
| 8+ | 0.01 [−0.06; 0.51] 3 | 0.02 [−0.07; 0.16] 5 | 0.13 [0.12; 0.20] 5 |

- While our futures are still in, this axis shows (1 − w) of the true gap; once they are out, the true gap. So a sharp line at L with the weight thrown out would read: full pass under (1 − w) × L, none from L, a mix between. If the futures are held at L and not thrown out, the line stands at (1 + L) / (1 + w x L) - 1 on this axis: 2.4 % for EVAA and 3.5 % for BULLA and BTW at L = 5 (verifier; at L = 3: 1.5 and 2.1 %).
- Reading (verifier): EVAA passes in full at 1.5 – 2 and falls at 2 – 3, where a hold at 5 puts it, not one at 3; BTW too is nearer to 5 than to 3; BULLA does not fit 5 with today's weight (0.11 at 2.5 – 3 where full pass is due up to 3.5). One line for all three is not seen.
- The verifier's own read (all three row phases, the 83 protected hours out), EVAA / BULLA / BTW: 2.5 – 3 %: 0.11 / 0.11 / 0.29; 3.5 – 4: 0.03 / 0.07 / 0.20; 4 – 5: 0.04 / 0.05 / 0.14.
- The rows were read again from the re-fetched store: EVAA and BTW have the same row counts as the run above, BULLA 1 223 818 against 1 303 018 (rows beyond 5 % the same, 8 926).

### Jumps of the futures (the test the brief asked): not decidable on jumps, sees 0.21 of slope, a holding rule makes 0.05 - 0.11

Jump of the last price in 1 s with a quiet index for 10 s before and the futures within 1 % of the index; «stood» = 0.8 of the jump was there 500 ms before the stamp. Median step of the index from the row before the jump, % (`stored/m2-sizes.tsv`; 3 s jumps are in the same file and read the same):

| jump, % | weight | n | row +1 | +2 | +3 | +5 | +10 |
|---|---|---|---|---|---|---|---|
| 1 – 2 | 0 | 3 134 | 0.03 | 0.53 | 0.86 | 1.01 | 1.14 |
| 1 – 2 | 0.25+ | 2 221 | 0.08 | 0.59 | 0.78 | 0.93 | 1.12 |
| 3 – 4 | 0 | 176 | 0.03 | 1.28 | 2.46 | 2.75 | 3.04 |
| 3 – 4 | 0.25+ | 155 | 0.09 | 1.41 | 2.06 | 2.46 | 3.01 |
| 5 – 6 | 0 | 21 | 0.11 | 2.08 | 4.54 | 4.89 | 4.54 |
| 5 – 6 | 0.25+ | 38 | 0.01 | 1.97 | 3.53 | 4.47 | 4.94 |
| 8 – 10 | 0 | 7 | 0.00 | 0.81 | 5.69 | 9.44 | 9.82 |
| 8 – 10 | 0.25+ | 7 | 0.01 | 1.46 | 4.98 | 7.02 | 7.45 |
| 10+ | 0 | 19 | 0.00 | 2.38 | 5.54 | 11.63 | 13.08 |
| 10+ | 0.25+ | 6 | 0.00 | 4.94 | 5.11 | 10.45 | 12.12 |

Slope of the index step on the jump, under 5 % and from 5 % (`stored/m2-fits.tsv`, band by coin-days; the last column is the difference):

| rows on | weight | under 5 | 5 and more | difference |
|---|---|---|---|---|
| +2 | 0.25+ | 0.46 | 0.37 | [−0.24; 0.06] |
| +2 | 0 | 0.42 | 0.22 | [−0.30; −0.05] |
| +3 | 0.25+ | 0.60 | 0.59 | [−0.20; 0.10] |
| +3 | 0 | 0.69 | 0.68 | [−0.26; 0.15] |
| +10 | 0.25+ | 0.87 | 0.89 | [−0.03; 0.06] |
| +10 | 0 | 0.86 | 0.95 | [0.00; 0.17] |

- The control (no futures of ours in the index) follows a jump about as much as the coins with 0.25+, or more: a jump of our futures is mostly a move of every venue at once. The slope is therefore not the weight (0.6 at weight 0.33, 0.7 at weight 0).
- **Power** (from the bands above, 80 of 100, two-sided 5 %): the test sees a difference of the two slopes of 0.21 at +2 and +3 rows and 0.07 at +10 (weight 0.25+). Model: a rule that holds our futures at 5 % moves that slope by w × (1 − 5 / jump) = 0.05 – 0.11 at w 0.30 for jumps of 6 – 8 %; and it acts only while the other venues stand, who follow within 2 s. Only a full drop of the weight with still venues (0.30) would be seen.
- The difference of the gap futures − median of the index before the jump reads the same (in the file). The best knee of `y = a × min(x, c)` at +3 is c = 8 for both groups and improves on a straight line by under 2 %.
- Listed before June 2026 / after: only one coin of weight 0.25+ is new; the split says nothing.

### Three jumps by hand (`stored/m2-hand.tsv`, weight 0.25+, at 1/6, 1/2, 5/6 of the 71)

- EVAA (w 0.50), 01.12: futures +5.5 % at +1 s; index 0 at +1, +4.5 % at +2, +5.8 % at +4. The rule with the others standing would give +2.3 %: the other venues moved within 2 s.
- ALCH (w 0.32), 20.10: futures +5.6 %; index +4.7 % at +2. The rule alone would give +1.5 %: the others moved.
- SIREN (w 0.375), 17.10: futures −5.5 %; index −1.7 % at +2 (the rule alone: −1.7 %), −3.6 % at +4: our part first, the others two seconds later.

## M2b. The index steps 3 % and more while the futures are quiet

980 rows of 66.1 M (4 of 5.4 M in the random set); weight 0: 530, under 0.25: 97, 0.25+: 213, no weights: 140 (`stored/m2b-steps.tsv`, `m2b-rows.tsv`).

- Sizes fall smoothly from 3 % (151 rows in 3 – 3.25) to 45 in 4.5 – 4.75, then stand at **5.00** (228 rows within 0.001 of it), then 7 in 5.25 – 5.5. Nothing stands at 3.
- Of the 228, 203 came with the futures already 3 % and more off the index.
- **All rows, not only quiet ones** (`stored/m1-index-steps.tsv`): 633 index steps of exactly 5.000 % on 109 coins (GUA 163, BULLA 47, PUMPBTC 36, EVAA 25), 99 of them right after another; 8 rows in the window just below (4.978 – 4.998) and 10 just above; 407 rows over 5.022. Reading: a limit of 5 % an update, two updates in a row at most. Of the 407: 29 are exactly +10.25 %, 26 exactly −9.75 %, 4 beyond them; in 234 the row before stood still; after 408 of the 633 the next row goes on the same way (all: verifier). The pages of the exchange quoted in the study name no such limit.
- Coins and coin-days: all 633 on 109 coins and 204 coin-days (verifier); the 228 quiet-futures ones on 28 coins, 36 coin-days.
- No level at weight × 5 % was looked for on the other venues: their prices are not in the rows.

## M1. Which number the mark is

The gap for the mean is the last futures price less the index (a stand-in for the middle of the best quotes). Share of rows within 0.01 % of the printed mark, rows where the ratio mark / index moved (`*/m1-nearest.tsv`):

| month | gap futures / index, % | median(index, +30 s, last) | same, 60 s | last price | index + 30 s |
|---|---|---|---|---|---|
| Oct | under 0.3 | **0.63** | 0.57 | 0.50 | 0.37 |
| Nov | under 0.3 | **0.60** | 0.55 | 0.46 | 0.39 |
| Dec | under 0.3 | **0.56** | 0.51 | 0.41 | 0.36 |
| Oct | 1 – 5 | **0.26** | 0.20 | 0.18 | 0.13 |
| Nov | 1 – 5 | **0.23** | 0.17 | 0.15 | 0.12 |
| Dec | 1 – 5 | **0.18** | 0.13 | 0.11 | 0.09 |
| Oct | 5 and more | **0.15** | 0.10 | 0.10 | 0.08 |
| Nov | 5 and more | **0.16** | 0.11 | 0.10 | 0.09 |
| Dec | 5 and more | **0.11** | 0.07 | 0.07 | 0.06 |

- The median of the three, 30 s, is best in every month, gap and set; median error 0.002 % in calm, 0.02 (0.3 – 1), 0.03 – 0.05 (1 – 5), 0.05 – 0.07 (5+). Random set: 0.64 – 0.74 in calm. Between 30 s and 60 s alone, 30 s is nearer in 60 – 73 rows of 100 (random 62 – 80). No sign of a 1-minute mean for these months.
- The ratio mark / index stays the same from row to row in 59 – 65 rows of 100 in calm (random 80), 42 – 44 at a gap of 1 – 5, 26 – 37 at 5+.
- The index itself is unchanged from the row before in 41 – 46 % of rows (random 71 – 73 %): it does not tick every second.

### The cap on the mark and the protected mode

- Steps of exactly 3.000 %: 1 185 / 731 / 1 812 rows (Oct / Nov / Dec), 0 – 10 in windows of the same width beside them; 1 214 coin-hours, 261 coins. Random set: 8 rows, 3 coin-hours.
- Steps of exactly 1.000 %: 1 379 / 302 / 428 against about 100 on each side; 314 coin-hours, 118 coins, two and more in 92 coin-hours on 11 coins: PREDICT (1 126 steps, 35 hours, 25.10 – 11.12) and BULLA (739, 47 hours); the other nine have 2 – 4. Random: 1 row.
- Hours where the index is a futures print in half and more of its moves: **83, all BULLA**, 28.10 – 10.11; the mark never moved over 1.000 % a row in any of them, 48 hold steps of exactly 1.000. This is the «Last Price Protected» mode. PREDICT's 1 % hours are not of this kind (its index is no futures print, and the mark also steps 3 %): not explained. Random set: none of 1 500.

## F2. The next row from our own futures

`row before × (1 + w × change of (futures / index − 1), held at ±5 %)`. «Foretold» = 1 − sum of errors / sum of the rows' own moves. Stored set, futures 950 ms before the stamp (`*/f2.tsv`; band by coin-days).

| target | rows | weight | n | foretold | way right of 100, rows where both move |
|---|---|---|---|---|---|
| index | move 0.3 %+ | 0.25+ | 189 501 | **0.15** [0.13; 0.17] | 73 |
| index | move 0.3 %+ | under 0.25 | 126 150 | 0.07 [0.06; 0.08] | 71 |
| index | all | 0.25+ | 11.5 M | −0.14 (worse than no change) | 67 |
| index | we foretell 0.3 %+ | 0.25+ | 51 771 | -0.18 [-0.26; -0.11] | 82 |
| index | move 0.3 %+, random set | 0.25+ | 318 | 0.15 [0.11; 0.21] | 73 |
| mark | move 0.3 %+ | any | 368 339 | **0.16** [0.15; 0.17] | 80 |
| mark | the same, catch-up of the cap alone | any | 368 339 | 0.01 | 83 |
| mark | we foretell 0.3 %+ | any | 57 923 | 0.14 [0.10; 0.19] | 88 |
| mark | the catch-up foretells 0.3 %+ | any | 1 458 | **0.42** [0.32; 0.52] | 82 |

- By the lag (0.25+, rows that move): 0 ms 0.04, 100 ms 0.06, 500 ms 0.11, 950 ms 0.15, 1 950 ms 0.13. Reading: the index takes our price about a second before its stamp.
- The hold matters where it should: with the futures 5 % and more off the last index the held guess is as good as «no change» (0.00), the unheld one is 0.38 – 0.45 worse.
- The catch-up is rare and strong; our futures are frequent and weak. They were not combined beyond the formula above.
- 950 ms before the stamp the row before has not arrived yet (it comes at about +95 ms, that is 905 ms before): a robot has these numbers only at about −900 ms.
- The rows «move 0.3 %+» are chosen by what came; chosen by the forecast (the added row, `stored/f2.tsv`) the index is not foretold. The rest of the step is other venues: not reachable from Binance's futures.

## M4. The ms of the liquidations after the whole second

All vendor liquidations 1 October – 10 December, 2.70 M rows, trade time (`m4-ms.tsv`). No mark rows are used, so there is one set.

| group | p10 | median | p90 | share 50 – 250 ms |
|---|---|---|---|---|
| all | 83 | 165 | 570 | 0.79 |
| Oct / Nov / Dec | 81 / 82 / 91 | 161 / 168 / 168 | 381 / 714 / 499 | 0.83 / 0.75 / 0.81 |
| 1 coin in the second | 84 | 164 | 509 | 0.81 |
| 2 – 5 coins | 83 | 166 | 620 | 0.78 |
| 6 – 20 | 81 | 167 | 725 | 0.76 |
| 21 – 50 | 81 | 166 | 709 | 0.78 |
| over 50 | 86 | 164 | 329 | 0.83 |
| turnover, low / middle / high third (crypto) | 86 / 86 / 83 | 160 / 160 / 157 | 272 / 272 / 270 | 0.87 |
| stock and commodity contracts | 77 | 587 | 940 | 0.27 |

- **The wave does not come later when many are thrown out** (median 164 – 167 ms at any crowd); the first liquidation of a coin in a second reads the same.
- By hour the median is 157 – 173 ms; 14 – 15 UTC are the latest and widest (p90 766, share 0.71 – 0.74).
- Contracts outside the crypto list are not tied to the second.

## What contradicts the result, and the attacks

- **Other venues at the same second** can make any picture on jumps: the control shows they do. Hence no claim from jumps.
- **The gap table could be selection**: a large gap exists where the others do not follow, so their part of the pass-through is low by construction. Against: the control's line is flat to 12 %; for: the control is other coins, whose venues may follow differently. SIREN and IOST do not fade.
- **The median of sources** (two or more sources over 5 % off → index = median) is not told apart from the hold; the sources are not in the rows.
- **Today's weights are not October's necessarily.** The check by month (`m2-weight-by-month.tsv`, slope of jumps of 1 – 4 %) is useless: weight-0 coins read 0.7. Not verified.
- **The lag**: the index behind the futures widens the computed gap just after a move. The control has the same artefact and is flat.

## Not checked

- M1 with the middle of the best quotes in place of the last price (the book store holds only some hours); funding was not read by this note (the verifier's read puts it into the mark).
- Why four steps (1000000BOB 05.10, PREDICT 11.12) pass 10.25 %.
- PREDICT's 1 % hours.
- A forecast from the spot of other venues (F3).
- Liquidations after 10 December; the vendor's trade time is taken as Binance's; a wave later than 1 000 ms is counted in the next second.
- The protected-mode reader's threshold (half of the index's moves are a futures print) was not varied.

## Tried

One formula for M2 jumps (two windows, two samples, three forms of the fit), then the gap table (one and three rows apart; one choice of lag, 950 ms, taken from F2); F2: two forms (held, not held) × five lags; M1: seven candidates. No money was counted.

## Reproduce

Reader `looks/src/markmech/` (`alpha-look mark-mech --mode draw | read | liq`), glue `mark-mechanics/run.sh` and `constituents.sh`; srv `/data/tk1125/mark-mech`, unit `tk1125-mmk-*`, random rows `/dev/shm/tk1125-mark-rnd` (127 MB), futures prices beside the rows `/dev/shm/tk1125-mmk`. Draw 1 s, fetch 14 s, liquidations 35 s, read of both sets 199 s first (160 – 166 s with the prices kept). The three coins: the same `--mode read` with `--symbols` of the three and `--set stored=…`, 52 s, unit `tk1125-mmk-gap3`. The verifier's numbers: record `docs/research/reviews/tk1125-verifier-2026-12-25-mark-mechanics.md`, reader on srv `/data/tk1125/vq-mm`.

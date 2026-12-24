# TK-1125 verifier: how the mark and the index are made (block M), `t3/tk1125-mark-mechanics` @ 90a0720cb - RETURN

25.12.2026. Owner words: «почему там именно 5%. нужно доебаться до структуры рынка, выяснить почему 5» · «марк прайс же зависит от спота, даже если спота нет на бинансе. как это вообще работает?» · «поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование».

**RETURN for texts only, no code and no run.** Two sentences later pages would build on are wrong or told by hindsight: «the limit holds in three of five steps» (it holds in 1 036 of 1 040) and «0.15 ... way right 73 of 100» (chosen beforehand: worse than no change, 61 of 100). The counts themselves reproduce.

**CI** of 90a0720cb: GC success, Quality success (read, not rerun). **Merge** with origin/master 15a81024b: clean; card item 36 stands after 34.

**How.** Own Rust reader (srv `/data/tk1125/vq-mm/src/main.rs`; outputs beside it) over the mark rows, the futures' tape and the spot tapes of F3. Hand rows by a separate script. All numbers measured unless marked.

Scope vs owner words: the note answers «как это вообще работает» and stays without money; «почему 5» is answered better by its own rows than it says (points 2 and 5).
Speed first: stored rows only, five parts side by side under a quota of 2 cores, 123 s; the level again 42 s; the caps 2 s. No engine run.

| claim | verdict |
|---|---|
| 1. Mark = median of three, 30 s before 60 s | **stands**; add the 3 % hold and the funding; in wild hours the formula misses |
| 2. The weight leaves on three coins, 2.5 - 5 % | **the fall stands, «leaves» does not**: on AKE the futures are seen held at 5 % |
| 3. Not decidable on jumps | **stands** |
| 4. 0.15, way 73 of 100 | true only of rows that moved; **beforehand -0.18 and 61 of 100** |
| 5. 633 steps of 5.000 % | rows real; **the reading is wrong: a limit per update, two updates fit in a row** |
| 6. Two stores | yes: 20 coins, 1.47 M rows (2.2 %) fewer now; no number of the note moves |
| 7. Texts | «often» stayed against the critic; the rest of the critic's texts are in |

## 1. The mark

Rows where mark / index moved, median(index, index + mean gap, last price); within 0.01 % / median miss / 90th of 100, %:

| coin | all hours, 30 s | all hours, 60 s | calm hour, 30 s | wild hour, 30 s |
|---|---|---|---|---|
| EVAA | 0.23 / 0.033 / 0.17 | 0.18 / 0.043 / 0.20 | 0.41 / 0.014 / 0.05 | 0.04 / 0.174 / 0.59 |
| BTW | 0.43 / 0.014 / 0.08 | 0.33 / 0.021 / 0.10 | 0.90 / 0.000 / 0.01 | 0.04 / 0.138 / 0.42 |
| GUA | 0.36 / 0.026 / 0.27 | 0.32 / 0.034 / 0.34 | 0.58 / 0.006 / 0.04 | 0.26 / 0.282 / 1.93 |
| SOL | 0.82 / 0.001 / 0.01 | 0.82 / 0.002 / 0.01 | 0.99 / 0.001 / 0.01 | 0.49 / 0.011 / 0.05 |
| AKE | 0.36 / 0.020 / 0.10 | 0.30 / 0.026 / 0.11 | | |
| BULLA | 0.27 / 0.038 / 0.27 | 0.22 / 0.049 / 0.28 | | |
| RIVER | 0.25 / 0.027 / 0.11 | 0.19 / 0.037 / 0.13 | | |
| PREDICT | 0.26 / 0.032 / 0.38 | 0.22 / 0.038 / 0.44 | | |

- 30 s before 60 s on all eight (wild = the hour of the largest gap, 1.8 - 44 %). Among 13 lengths the best is 32 - 35 s, level with 30; with the mean taken to the row before, 30 s gains the same. This stand-in (last price, no quotes) cannot part 30 from 35.
- «Index side» is not explained in the note. Index x (1 + last funding x the part of the interval left) is nearer than the bare index: BTW 0.447 against 0.426, AKE 0.387 / 0.361, EVAA 0.267 / 0.230. So funding belongs in it.
- **The 3 % hold is absolute**: 3 728 rows of 3.000, 19 over 3.001, none over two of them. It belongs in the formula of the result; without it the formula misses by 0.1 - 0.3 % (median) in wild hours.
- **Published words.** The FAQ page (binance.com 360033525071) answered 202 with an empty body: left alone. By the summary of a web search only: median of index x (1 + funding x time left), index + 30-second mean of (middle of the quotes - index), contract price; 30 seconds in place of 1 minute since 18.09.2025. It agrees with the rows.
- The same summaries give **two** texts for a source far from the median: held at 1.05 / 0.95 in some versions, **1.03 / 0.97 (3 %) in others**. Which one is live I could not read. The study names only the first.

## 2. Where our futures go beyond the gap

**The fall is real** (all three row phases, the 83 protected hours out):

| gap futures / index, % | EVAA | BULLA | BTW |
|---|---|---|---|
| 0 - 1 | 0.39 [0.35; 0.42] | 0.34 [0.31; 0.37] | 0.42 [0.40; 0.43] |
| 1.5 - 2 | 0.33 [0.26; 0.39] | 0.28 [0.24; 0.32] | 0.36 [0.30; 0.40] |
| 2 - 2.5 | 0.21 [0.11; 0.30] | 0.24 [0.18; 0.30] | 0.32 [0.25; 0.37] |
| 2.5 - 3 | 0.11 [0.04; 0.23] | 0.11 [-0.03; 0.15] | 0.29 [0.20; 0.38] |
| 3.5 - 4 | 0.03 | 0.07 | 0.20 [0.08; 0.25] |
| 4 - 5 | 0.04 | 0.05 | 0.14 [0.04; 0.20] |

- **The unbent axis is right for a weight of zero, not for a hold.** Held at L, the index keeps w x L, so the gap futures / index at the line is (1 + L) / (1 + w x L) - 1: for 5 % that is 2.4 % (EVAA), 3.5 % (BULLA, BTW); for 3 %: 1.5 and 2.1 %.
- So EVAA still passes in full at 1.5 - 2 and falls at 2 - 3: where a hold at 5 puts it (2.4), not one at 3 (1.5). BTW too is nearer to 5 than to 3. **BULLA does not fit 5 with today's weight**: 0.11 at 2.5 - 3 where full pass is due up to 3.5. One line for all three is not seen.
- **A stale index is not the cause.** Beyond 2.5 % the index stands still over 3 s in 1 - 8 % of rows (EVAA), 6 - 25 % (BTW), 17 - 27 % (BULLA). Frozen rows can take 0.09 of BULLA's 0.29, not all of it.
- **Today's weights on October: not verified.** On the level BTW's share at a small gap reads 0.25 - 0.34 (today 0.30), AKE's 0.42 - 0.50 (0.35; the untaped venues go with us). EVAA is unreadable, BULLA has no tape.

**The level tells «held» from «out», and the note did not look.** Index against the spot venues on tape, prices still for 3 s. Held at c: the index stands w x min(gap, c) off. Out: 0.

| coin-day | gap | rows | index off, % | held at 5 | held at 3 | out |
|---|---|---|---|---|---|---|
| AKE 05.11 | 4.7 | 120 | 1.81 | 1.76 | 1.06 | 0 |
| AKE 05.11 | 5.7 | 165 | 1.72 | 1.76 | 1.06 | 0 |
| **AKE 05.11** | **13.9** | 116 | **1.75** | **1.76** | 1.06 | 0 |
| ORDER 24.10 | 5.2 | 137 | 0.40 | 0.79 | 0.47 | 0 |
| ORDER 24.10 | 8.3 | 25 | 0.74 | 0.79 | 0.47 | 0 |
| BTW 22.10 | 15.0 | 1 726 | 0.42 | 1.50 | 0.90 | 0 |
| BTW 26.10 | 5.6 | 656 | 0.07 | 1.50 | 0.90 | 0 |

- By hand from the raw tapes, AKE 05.11, Gate and KuCoin: 1.72 / 1.71 / 1.65 / 1.71 % at gaps 4.8 / 5.1 / 5.8 / 13.1.
- **Reading: on AKE our futures are held at 5 % of the others and stay in the index.** One coin-day, 401 rows, 3 hours. BTW stands lower than any hold; 0.30 of its index is Binance Alpha, which is on no tape, so «out» is not proven either. EVAA on 04.12: Bitget itself stood 25 % off, nothing to read.
- A fitted break for a hold: AKE 3.25 [3; 6], BTW 2 [1.5; 4], EVAA 2.5 [1.5; 12]. The place of the line stays open; the critic's sentence is right about the place, too strong in «leaves».

## 3. Jumps

- The sum is right: the bands [-0.20; 0.10], [-0.24; 0.06], [-0.03; 0.06] give 0.21, 0.21, 0.07 at 80 of 100. A hold moves the slope by w (1 - 5 / jump): 0.05 at 6 %, 0.11 at 8 %. Over the 71 jumps as they are (38 / 20 / 7 / 6 by size) about 0.07 (model).
- One more reason against the test: **the index's own limit of 5 % an update (point 5) bends +1 and +2 rows for every jump over 5 %, our futures or not.** That is what the control's [-0.30; -0.05] at +2 can be (a reading).

## 4. The forecast, chosen beforehand

Reproduced: 189 238 rows of 0.3 % and more, 0.146 [0.128; 0.165], 73.3 of 100. **73 is of rows where both move; of all those rows 66.** Chosen by the size of the forecast (bands by coin-days):

| our futures say, 950 ms before (weight 0.25+) | forecasts | index that way, of 100 | index 0.3 % + that way | foretold | at half size | mark that way (all weights) |
|---|---|---|---|---|---|---|
| 0.3 % and more | 51 744 | **61** [59; 63] | 36 | **-0.18** [-0.27; -0.10] | +0.02 | **79** [77; 80] |
| 0.5 % and more | 14 418 | 63 [61; 64] | 46 | -0.17 | +0.03 | 80 |
| 1 % and more | 2 270 | 65 [63; 67] | 53 | -0.24 | +0.02 | 82 [79; 84] |
| 2 % and more | 162 | 53 [46; 60] | 40 | -1.70 | -0.49 | 78 [72; 84] |

- **What is left of 0.15 is nothing at full size and 0.02 at half.** It says 0.48 %, 0.29 comes.
- `stored/f2.tsv` held this row (51 771 forecasts, -0.178) and the note does not name it.
- For the mark the forecast keeps: 0.14 [0.09; 0.18], half size 0.17. The note's «88 of 100» is again of rows where both move; of all 79. 49 of 100 go 0.3 % and more that way.

## 5. The steps of 5.000 %

- 633 rows, 109 coins, **204 coin-days** (the note: «not held»); GUA on 16.12 alone 124. All 633 equal the row before x 1.05 or 0.95 to the last digit (2 units of 1e-8). Real rows.
- **What they are: a limit of 5 % on one update of the index, and a row can hold two updates.** Of the 407 larger steps **29 are exactly +10.25 % (1.05 x 1.05) and 26 exactly -9.75 % (0.95 x 0.95)**, no row stands within 0.05 inside those two, and **only 4 of 407 are beyond them** (1000000BOB 05.10, three; PREDICT 11.12, one). In 234 of the 407 the row before stood still.
- So the limit holds in **1 036 of 1 040** steps that reach it. The next row goes on the same way in 408 of 633: the index is still catching up, and that is known beforehand.
- Three drawn by a hash of coin and stamp, raw rows (index x 1e8):

| coin, stamp | row before | row | step | next rows |
|---|---|---|---|---|
| IOTX 1796816408001 (09.12 11:40:08) | 243563 | 255741 | +5.000 | 0, +5.000, **+10.250**, -3.07 (three of +5.000 before it) |
| TRUST 1797465608003 (17.12 00:00:08) | 6947454 | 7294827 | +5.000 | +1.91, 0, +1.92 |
| SIREN 1797486585000 (17.12 05:49:45) | 1547620 | 1470239 | -5.000 | -1.90, +0.03, -1.78 |

- And BULLA 1794793539002 (16.11 01:45:39): +5.000, -0.97, **+10.250**, +5.000. The mark makes +3.000 in the same rows.

## 6. The two stores

- Now 64 680 580 rows of the 66 148 876 the tables were read from: **20 coins shorter, 1 468 296 rows (2.2 %)**, 5 to 23 hours a coin. BULLA 79 200 = 22 hours. The refetch reports 0 missing at the vendor; its fourth list did not run at first (`fu.err`: binary not found) and was fetched after (`u.log`: 7 452 of 7 452). This is the size of the 20 days of the first wall fetch known to be missing; I did not trace the hours one by one.
- **Yes, the note rests on two stores**: everything from the first, `m2-gap-raw.tsv` from the second. On the second I get the same 633 / 407, the same 0.146 / 73.3, BULLA under 2 % 0.359 against 0.360, beyond 5 % the same 8 926 rows. Nothing moves.

## 7. Texts to paste

1. Result, headline → "**The 5 %: beyond a gap of 2 - 4 % our futures' moves stop passing into the index on three coins (EVAA, BULLA, BTW). Whether they are held or thrown out this table cannot say, nor where the line stands. On the level one coin shows a hold at 5 %: AKE 05.11, the index stood 1.75 % off the spot venues at a gap of 13.9 % (weight 0.353 x 5 = 1.76; 401 rows from a gap of 4.7 %, one coin-day).**"
2. Result, the mark → "Mark = median(index x (1 + last funding x part of the interval left), index + mean of (futures - index) over 30 s, last futures price), **then held at 3 % a row** (3 728 rows at 3.000, 19 above). 30 s beats 60 s in every month; 30 and 35 s are not told apart. In hours of a large gap the formula misses by 0.1 - 0.3 % at the median."
3. Result, the forecast → "From our own futures alone: 0.15 of the index step on rows that **turned out** to move 0.3 % and more. **Known beforehand, nothing: when the forecast is 0.3 % and more the index goes that way in 61 of 100 [59; 63], 0.3 % and more in 36, and the forecast is worse than «no change» (-0.18; at half size +0.02). The mark goes that way in 79 of 100 [77; 80], 0.14 foretold.**"
4. Result, the second 5 % → "**One update of the index moves 5 % at most.** 633 rows of exactly 5.000 % (109 coins, 204 coin-days, 1 row in 104 000). A row can hold two updates: 55 of the 407 larger steps are exactly +10.25 or -9.75 %, 4 are beyond. The limit holds in 1 036 of 1 040." («often» goes, as the critic asked.)
5. M2b, «Reading: a limit of 5 % a row that does not bind in every mode» → "Reading: a limit of 5 % an update, two updates in a row at most."
6. «Not checked», the 5.000 % line → "Why four steps (1000000BOB 05.10, PREDICT 11.12) pass 10.25 %."
7. The three coins, axis → add "If the futures are held at L and not thrown out, the line stands at (1 + L) / (1 + w x L) - 1 on this axis: 2.4 % for EVAA and 3.5 % for BULLA and BTW at L = 5."
8. M2 → add "Texts of the exchange differ: 5 % (1.05 / 0.95) in some versions of its page, 3 % (1.03 / 0.97) in others, by the summary of a search; the page itself refuses automated reading."
9. F2 table → add the row "index | we foretell 0.3 %+ | 0.25+ | 51 771 | -0.18 [-0.26; -0.11] | 82"; heading of the last column → "way right of 100, rows where both move".
10. Data → add "The store was fetched again on 24.12 after a restart and is 1.47 M rows (20 coins) shorter; only `m2-gap-raw.tsv` was read from it."
11. Card item 36 → "... pass-through fades 0.43 -> about 0.10 as the gap grows (three coins: EVAA, BULLA, BTW; the line 2.5 - 5 % not placed; AKE shows a hold at 5 %); own futures foretell 0.15 of an index row that turned out to move 0.3 %+, **beforehand nothing (61 of 100; the mark 79)**; one update of the index moves 5 % at most, two fit in a row. ..." and drop "what caps index steps at 5.000 %" and "hold at 1.05 or zero weight" → "hold or zero weight outside AKE".

## Development

- For our own mark: the two limits are the part known beforehand. After a row at 5.000 % the index goes on the same way in 408 of 633, after a 3.000 % row of the mark the catch-up is told already.
- The hold against the zero weight: Binance Alpha's price for BTW, EVAA and AKE on the days above closes it.

## Not checked

- The middle of the best quotes; Binance Alpha and MEXC (on no tape); the live text of the exchange's page.
- M4 (the ms of the liquidations), the protected hours of BULLA beyond taking them out, PREDICT's 1 % hours, the random set beyond its tables.
- Which hours exactly the 20 coins lost; October's weights.
- Hours outside the store: they are hours of blows, chosen afterwards; elsewhere the forecast can only be tested on the random set (38 forecasts).

Sources of point 1 (search summaries): https://www.binance.com/en-AE/support/announcement/detail/c00588a7e8504b3eb28d02a2da00530b · https://www.binance.com/en-IN/support/faq/detail/360033525071

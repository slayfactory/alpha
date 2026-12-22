# TK-1125: the MACD exit on event bars — MVP, protocol

Written 22.12.2026 and registered before any $ of the event and control rows was printed; the critic's six edits are in (`docs/research/reviews/tk1125-critic-2026-12-22-event-bars-prereg.md`). Owner: «а ты пробовал ивент дривен приколы?» · «что то около лопеса де прадо» · «сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца» (В-370).

## 1. Question
The histogram lives on bars of 250 ms. In a blow a hundred times more is traded in such a bar than in a calm minute, and in silence empty bars push the histogram to zero by themselves: the clock decides, not the market. López de Prado's bars close by the market's own events. **Thesis:** with a bar that closes by trades, dollars, signed flow or a step of the price the same rule P 12/104/42 sees the end of the move earlier in the rush and is not shaken out by silence, so the same entries bring more $ and win / loss rises. **The other explanation, to be told apart: the bars are only faster or slower.** On all 79 days the MACD twice as fast (6/52/21) alone moves the ladder by −0.74 $ a trade.

## 2. Cells (30 rows)
Days 1 – 18 December 2026 (seen), four grids, the engine's list, LYNUSDT out. Two entries: the ladder of the site (cell 4350) and X3 (`q-be4-w1000`). Entries, stops, sizes, delays as they are; only the bar of the MACD changes:

| clock | a bar closes when | sizes | rows |
|---|---|---|---|
| time (base) | 250 ms | – | 2 |
| time (control) | 125, 500 ms: what the speed alone does | – | 4 |
| trades | n trades | k = 4, 12, 36 | 6 |
| dollars | $ traded | k = 4, 12, 36 | 6 |
| signed flow (imbalance) | the absolute sum of buys minus sells since the bar opened | k = 4, 12, 36 | 6 |
| price (CUSUM) | the price is x % away from the bar's open | 0.05, 0.1, 0.2 % | 6 |

k = how many times the coin's own mean per 250 ms in the 60 minutes that end one minute before the blow (for the signed flow: the mean of the absolute imbalance per 250 ms). Known at the entry. Dollars k = 12 gives about as many bars after the fill as the 250 ms clock (4.2 and 5.8 a second, scaled from the measured k = 25); k = 125 leaves 38 % of X3 without a warm series. A bar closes at the print that reaches the size; the next opens with the next print. No bar is filled in silence: no trades, no signal (the stop works on every print as before). Periods stay 12 / 104 / 42 bars. Warm-up of the event rows: 1 040 bars (10 × 104; what is left of the start is e^−20), of the time rows 4 160; bars are built from at most 72 h before the blow. A lot without a warm series has only its stop. Built: `ck` / `cs` on `t3/tk1125-event-bars` @ 5d83f2cea (`../event-bars.md`; binary md5 a6c0fb75…, cells' md5 there); dry run of grid 0 with all 30 rows: base rows 112 of 112 and 832 of 832 equal the stored fills. The entry does not change with the row: X3's order lives by the 250 ms wave in every row (key `wo`; without it a control would have moved the entry).

**Our own rules that remove a trade from the pair, with the count (dry run, grid 0):** lots without a warm series: 0 in the main row and in all time, trades, dollars and price rows of k = 4 and 12, at most 5 of 112 (X3) and 22 of 789 (ladder) at k = 36 and flow 12; flow 36 45 of 112 and 177 of 765 → «не посчитано» already now. Base lots of the ladder without a partner (netting, a limit armed again later): 0 – 43 of 832, 11 in the main row; their $ is printed. No entry is dropped by the clock itself.

A row whose median is under 1 or over 16 bars a second in the first 5 s after the fill is marked «too slow» or «too fast» before the $ is read. By the dry run: flow 36 too slow on both entries; price 0.05 and 0.1 % too fast on both, 0.2 % on X3. **The signal of dollars k = 12 comes at the median 9.4 s after the fill on X3 and 5.3 s on the ladder; the time controls 5.4 / 4.9 s (125 ms) and 19.8 / 17.9 s (500 ms).**

## 3. Reading
Paired on the entries both rows share, lots without a warm series out of the pair and counted, more than a fifth out → the row is «не посчитано». $ of the row minus $ of the base at the model price (entries and stops are the same; the real book only for the best row of each clock, stored hours). A pair is averaged over the four grids first. Bands and the level of the largest row by **days** (19 at GMT+4: seven ladder lots of the block fill on 30 November before midnight), signs flipped by whole days, all 2^19 patterns, each row in units of its own error; the maximum is taken over all counted rows but the two bases, controls included.
- **MAIN: dollars k = 12 on the ladder, both sides, $ a trade against the base in pairs.** X3 with the same row is the second number. Known before: 2.8 SE at least 0.56 $ on the ladder (its base 1.96 $ a trade), 1.31 $ on X3 (base 0.87). The other event rows are the map.
- **Labels.** The band above 0 **and** the same sign on X3 **and** better than both time controls → «видно на 18 днях», next October and November. The band above 0 but not better than a control → «это скорость, а не часы». Across 0 → «не видно на 18 днях»; below → «хуже».
- **Beside, first table:** the $ of base lots without a pair (the price of sitting is there, not in the pair); seconds in the trade (quarters) and seconds in a loss, against the base; МПП / МПУ, mean and worst loss; rows of one clock also on the lots that are warm in all its sizes; share of wins, win / loss, share left by the stop, ms and bars from the entry to the signal, long / short / both.
- **The rush apart:** the quarter of the lots with the densest flow in the first 5 s, one line (in the dry run the signal of dollars k = 25 came 8.9 s earlier only there, 49.9 s later in the calmest quarter).

## 4. Not in this MVP
Triple barrier: stop, target and their pairs were run on these entries (PS-1470, 297 cells, none passes the bar); a time barrier is a timer («таймер мне совсем не нравится», his words of 21.12.2026 about the exits). Meta-label (a model that sizes the trade): 108 trades of X3 in 18 days are too few; it needs all blows of 2.5 % and more, second step if the bars show a direction. The blow in the coin's own volatility, counted on the 79 seen days: −0.27 $ a trade between the halves [−1.99..1.37], nothing. Bars with a moving expectation: the signed flow with one more parameter, second step if that clock shows a sign. A bar that closes by $ or after 250 ms, whichever is first: the next step if the loss comes from the calm lots.

## 5. Speed
Dry run: 30 rows, grid 0, 18 days: 127 s (measured).

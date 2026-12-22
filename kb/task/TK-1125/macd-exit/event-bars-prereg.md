# TK-1125: the MACD exit on event bars — MVP, protocol

**DRAFT, not registered.** Written 22.12.2026 before any number of these cells. Owner: «а ты пробовал ивент дривен приколы?» · «что то около лопеса де прадо» · «сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца» (В-370).

## 1. Question
The histogram lives on bars of 250 ms. In a blow a hundred times more is traded in such a bar than in a calm minute, and in silence empty bars push the histogram to zero by themselves: the clock decides, not the market. López de Prado's bars close by the market's own events. **Thesis:** with a bar that closes by trades, dollars, signed flow or a step of the price the same rule P 12/104/42 sees the end of the move earlier in the rush and is not shaken out by silence, so the same entries bring more $ and win / loss rises.

## 2. Cells (34 rows)
Days 1 – 18 December 2026 (seen), four grids, the engine's list, LYNUSDT out. Two entries: X3 (`q-be4-w1000`) and the ladder of the site (cell 4350). Entries, stops, sizes, delays as they are; only the bar of the MACD changes:

| clock | a bar closes when | sizes |
|---|---|---|
| time (base) | 250 ms | – |
| trades | n trades | k = 1, 5, 25, 125 |
| dollars | $ traded | k = 1, 5, 25, 125 |
| signed flow (imbalance) | the absolute sum of buys minus sells since the bar opened | k = 1, 5, 25, 125 |
| price (CUSUM) | the price is x % away from the bar's open | 0.02, 0.05, 0.1, 0.2 % |

k = how many times the coin's own mean per 250 ms in the 60 minutes that end one minute before the blow (for the signed flow: the mean of the absolute imbalance per 250 ms). Known at the entry. A bar closes at the print that reaches the size; the next opens with the next print. No bar is filled in silence: no trades, no signal (the stop works on every print as before). Periods stay 12 / 104 / 42 bars. Built: `ck` / `cs` on `t3/tk1125-event-bars` (`../event-bars.md`); dry run of grid 0: base rows 112 of 112 and 832 of 832 equal the stored fills. **Warm-up of the event rows: 1 040 bars (10 × 104; what is left of the start is e^−20), not the 4 160 of the time bars:** the coin's quiet hours give few event bars, and with 4 160 bars 36 of 112 lots of the main cell had no signal at all (with 1 040 about 4). Bars are built from at most 72 h before the blow. A lot still without a warm series has only its stop.

## 3. Reading
Paired on the entries both rows share (dry run: 109 of 112 for X3, 791 of 832 for the ladder; the exit changes which later entries happen), lots without a warm series out of the pair and counted, more than a fifth out → the row is «не посчитано»; the whole sum of each row beside. $ of the cell minus $ of the base, sum of four grids / 4, 3-day blocks (6 of them: bands are wide and said so), model price (the entries and stops are the same; the real book only for the best cell of each clock, stored hours).
- **MAIN: dollars k = 25 on X3, both sides, $ a trade against the base.** The other 31 rows are the map; the level of the largest of them comes from shuffled signs of the pairs (whole blocks).
- Labels: the band above 0 → «видно на 18 днях», the next step is October and November; across 0 → «не видно на 18 днях», the neighbours of the clock say whether it is worth a month more; below 0 → «хуже».
- Beside: share of wins, win / loss, seconds in the trade, bars and ms from the entry to the signal, share left by the stop, МПП / МПУ, long and short apart, lots without a warm series.

## 4. Not in this MVP
Triple barrier: stop, target and their pairs were run on these entries (PS-1470, 297 cells, none passes the bar); a time barrier is a timer («таймер мне совсем не нравится», his words of 21.12.2026 about the exits). Meta-label (a model that sizes the trade): 108 trades of X3 in 18 days are too few; it needs all blows of 2.5 % and more, second step if the bars show a direction. CUSUM as the entry: the map of the blow says the window of 0.25 – 2 s does not matter and 5 s is worse for shorts; the size in the coin's own volatility is a separate cheap cut on stored orders.

## 5. Speed
Dry run: 4 rows, grid 0, 18 days: 27 s (measured).

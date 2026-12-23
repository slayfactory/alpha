# TK-1125 critic: protocol of the MACD exit on event bars, MVP (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/event-bars-prereg.md` @ 036dffb1b, `../event-bars.md` @ 7a5a07413, dry run of grid 0. My scripts: `/data/tk1125/critic-else/`. **No money of an event row was read:** only times, bar counts and the warm-up of the dry run; $ below are from stored time-bar cells (model price) and seen X3 lots.

**Verdict: FIX, 6 edits; the plan becomes smaller (30 rows, not 34).** The idea is the right first MVP. As written the main cell tests a **slower** MACD, not a better clock, on the entry that sees least, with a level that six blocks cannot give.

Scope vs owner words: «сначала мвп собирай на неделю или 2 или 3 или месяц» is kept: 18 days, fewer rows, no new code.
Speed first: stored tables only, five scripts of up to a minute on srv, no build, nothing downloaded, engine lock not touched.
Drop basis: 2 conditions, 1 checked as a detector, 1 only label (checked: lots without a warm series; label: LYNUSDT out).
False positive: any slower or faster exit would look like «event bars»: a MACD twice as fast alone moves the ladder by −0.74 $ a trade over 79 days (2.8 SE 0.47).
False negative: X3 in 18 days shows nothing under 1.3 $ a trade, and its base makes 0.9.

## 1. Does the histogram see anything in the seconds of a trade?
| dollars, k | bars a second after the fill, median X3 / ladder | 12 bars last | cold at 1 040 bars, X3 / ladder |
|---|---|---|---|
| 1 | 50 / 70 (never more than the prints) | 0.2 s | – |
| 5 | 10 / 14 | 1 s | – |
| **12** | **4.2 / 5.8** (time bars: 4) | 3 s | under 4 / 2 % |
| 25 (measured) | 2.0 / 2.8 | 6 s | 4 / 2 % |
| 125 | 0.4 / 0.6 | 21 – 30 s | **38 / 20 %** |

All but k = 25 are scaled from it.
- **k = 125 is dead before the run:** 38 % of X3 cold, over the protocol's own fifth, and 12 bars outlast the trade.
- **k = 25 is a slower MACD for most lots.** Same ladder lots, both with a signal (409): median 11.7 s against 9.2 on time bars, later in 57 %. X3 (28 lots): 14.7 against 11.1, later in 68 %.
- **The thesis holds in the rush only:** with 40 bars and more in the first 5 s the signal is 8.9 s earlier (96 lots), under 10 bars 49.9 s later (98 lots).
- «Not shaken out by silence» has a price: ladder lots are held 18.0 s instead of 9.5, the slowest quarter over 46 s instead of 11.4 (the dry run's 124 cold lots, which have only the stop, are in this). That may be sitting in a loss (`В-363`), so it must be printed.

**Main cell: k = 12.** There the average speed equals the 250 ms bars, so a difference comes from where the bars stand.

## 2. What is visible in 18 days
Measured on a stored change of the exit, 12/104/42 → 6/52/21 on the same entries, 1 – 18 December:

| | pairs a grid | exits that differ | 2.8 SE, $ a trade | base, $ a trade |
|---|---|---|---|---|
| blow entry, 1 % stop | 112 | 42 % | **1.31** | 0.87 |
| ladder | 847 | 97 % | **0.56** | 1.96 |

**The ladder is the main row:** it sees 2.3 times finer, and on X3 more than half of the lots leave by the stop, where the clock changes nothing. The real spread of the event rows can only be larger: their exits move further.

## 3. Pairs and cold lots
- Cold lots out: no bias inside a row, the history is known at the entry and the base is read on the same lots. But rows of different k stand on different lots.
- Shared entries: X3 loses 3 lots of 112. The ladder loses 41 base lots, because the event row still sat in the trade. **Their $ is the price of sitting and is not in the pair.**

## 4. The level of the largest row
Six 3-day blocks give 64 patterns of signs: the smallest chance they can show is 3 %, and the 95 % level rests on the top two or three of them. Days are free of each other (seen trades of one day: 0.00), 18 days give 262 144. Event bars have no grid, so the four grids are one trade written four times: average them first. Rows on X3 and on the ladder have different noise: take each in its own error.

## 5. A better first MVP? No
A clock is read in pairs on the same entries; every other idea chooses or sizes trades and has none. **2.8 SE on X3 in 18 days: 1.3 $ in pairs against 4.3 – 5.3 $ for a cut in halves.** The blow in the coin's own volatility, counted now on all 79 seen days (one second move over the NATR of 180 minutes): −0.27 $ a trade [−1.99..1.37], nothing. A meta-label is such a cut with a model on top. The triple barrier has its 297 cells. Bars with a moving expectation are the signed-flow clock with one more parameter and a longer warm-up: a second step if that clock shows a sign.

## 6. Edits, ready text
1. **§ 2, sizes:** «trades, dollars, signed flow: k = 4, 12, 36; price: 0.05, 0.1, 0.2 %.» Reason beside: «k = 12 gives as many bars after the fill as the 250 ms clock; 125 leaves 38 % of X3 cold». Rows whose median is under 1 or over 16 bars a second in the first 5 s are marked «too slow» or «too fast» before the $ is read.
2. **§ 2, control:** «Time bars of 125 and 500 ms on both entries (4 rows): what the speed alone does.» Together 2 + 24 + 4 = 30 rows.
3. **§ 3, MAIN:** «Dollars k = 12 on the ladder, both sides, $ a trade against the base in pairs. X3 with the same row is the second number. Known before: 2.8 SE at least 0.56 $ on the ladder, 1.31 on X3.»
4. **§ 3, noise:** «A pair is averaged over the four grids first. Bands and the level of the largest row by **days** (18), signs flipped by whole days, each row in units of its own error.»
5. **§ 3, beside, first table:** «The $ of base lots without a pair; seconds in the trade (quarters) and seconds in a loss, against the base; mean and worst loss; rows of one clock also on the lots that are warm in all its sizes.»
6. **§ 3, labels:** «The band above 0 **and** the same sign on X3 **and** better than both time controls → «видно на 18 днях», next October and November. The band above 0 but not better than a control → «это скорость, а не часы». Across 0 → «не видно на 18 днях»; below → «хуже».»

## Development
1. **Read the rush apart:** the signal is 8.9 s earlier only in the quarter of lots with the densest flow. If the clock helps, it is there; one line of the table, no new cell.
2. **Two clocks in one bar** (closes by $ or after 250 ms, whichever is first) keeps the haste of the rush and does not sit through silence. The next step if edit 5 shows that the loss comes from the calm lots.

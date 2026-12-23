# TK-1125 critic: protocol «the map of the blow» (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/blow-map-prereg.md` @ f3722a424, before the run. No $ of the map was computed; counts come from the stored orders of PS-1470 – PS-1472.

**Verdict: FIX, 8 edits.** The map is worth its 3 minutes. MAIN 1 as written cannot fail: the neighbours carry the centre's own trades. Read the trades the centre does **not** have, and split the size into rings.

Scope vs owner words: answers «Почему именно 4% за одну секунду?» only after edits 1 and 2; as written it would call shared trades a plateau.
Speed first: the engine once, 64 rows, about 3 minutes a grid; everything else is a table over stored lots.
Drop basis: 4 conditions, 1 checked as detectors, 3 only label (checked: one blow a minute; label: coin list, hours, range gate).
False positive: n/a — before the run; how a false plateau would arise is § 1.
False negative: n/a — before the run; what cannot be seen is edit 8.

## 1. Do the neighbours answer the question?
No. Filled orders of the 4 % / 1 s cell, a grid, by the largest move within one second:

| side | all | 4 – 5 % | 5 – 6 % | 6 – 8 % | 8 % and more |
|---|---|---|---|---|---|
| long | 188 | 76 | 41 | 30 | 41 (15 coins) |
| short | 209 | 91 | 39 | 49 | 30 (8 coins) |

- **60 % of the longs and 57 % of the shorts are blows of 5 % and more**: the three 5 % neighbours are made of the centre's trades, and the 3 % ones contain them.
- Even «4 % in 10 s» (row 302, far outside the ring of neighbours) has a fill within a minute for 75 % of the centre's fills; 0.5 and 2 s must share more. Half of the bounces come within 20 ms of the blow, so the window hardly matters for the fast ones.
- **The answer for size is partly known on these days** (`hypothesis-bank.md`, another order form): 3 – 4 % makes 0.05 $ a trade, 4 – 5 % 0.32, above 5 % 2.75. So 4 looks like a low threshold, not a peak; the mean of eight mixed cells would hide that.

## 2. Edits
1. **MAIN 1, per side: the own trades of the neighbours.** A trade is own if the centre has no fill on that coin, side and grid within 60 s; the same trade in several neighbours counts once. Sum and $ a trade, with the band. The mean of the eight cells is printed beside, without a label.
2. **Size and time in rings, not in cells that contain each other.** Size, 1 s, by `max1s_pct`: 2.5 – 3, 3 – 4, 4 – 5, 5 – 6, 6 – 8, 8 and more. Time, 4 %: the shortest window in which the blow was 4 %. «The slope in R» is read on the rings only.
3. **The bounce is a second factor: hold it at 2 % in the neighbours.** On the same 4 % blows a bounce of 1 % instead of 2 % gives 618 trades instead of 397, and only 84 % of the old orders stay. With half the blow every column mixes the two. Add under `q` with a 2 % bounce: 3 % and 5 % × 0.5, 1, 2 s (3 % / 1 s is there) and 2.5 % / 1 s: six rows. MAIN 1 and the rings use these; the scaled ones stay as the pair that shows the bounce.
4. **MAIN 2: the slow trades themselves,** fills of the 2 s cell with `max1s_pct` < 4, not the difference of two cells. The difference also contains trades lost to «one blow a minute»: a smaller or slower blow takes the minute of a larger one (3 602 blows in 10 s against 1 637 in 1 s; 25 % of the centre's fills have no fill there). Print the lost ones. So § 6 «the same in every cell» is not true of the minute. Beside it, without a run: the 161 trades a grid of row 302 that were never 4 % in 1 s.
5. **The book gap is misquoted and must go by trades.** X3: 67 $ on 386 trades, 0.17 $ a trade (long 0.14, short 0.21), not 110 and 0.28. By size it holds: 0.17 – 0.33 $ up to 8 %, about 0 above. By speed it grows a little: without a stop 0.24 – 0.34 $ for blows slower than 4 % in 1 s, 0.13 – 0.30 for the fast ones. Use the gap a trade × the cell's trades, 0.3 for slow blows.
6. **The disk decides the price now.** 21 GB are free and the rule stops at 20: almost no new book can be fetched. Free space first, or write that both MAINs are read at the model price minus edit 5, with the share of known books. A band that is above 0 only before the gap is «не видно».
7. **The labels.** «Не подобраны» and «подобранный пик» are both too strong for days that chose the number. Four answers, by side:
   - own trades above 0 → «платят и соседние удары: деньги держатся не на числе 4»;
   - across 0, while the ring of 5 % and more is above 0 → «4 % — нижний порог, не пик; о меньших ударах не видно»;
   - below 0 → «меньшие и медленные удары теряют: граница настоящая»; X3 stays;
   - 4 – 5 % above 0 and 5 % and more not → «похоже на подобранный пик»; only this takes the word «candidate» from X3.

   § 5 follows: «a blow of 3 – 5 % in up to 2 s» goes into the spec only if the rings 3 – 4 % and 2 s pay by themselves. «Four direct neighbours of the same sign» counts for a cell only on its own trades.
8. **Cells and power.** Drop 8 % × 0.25 and 0.5 s under both stops (4 rows): shorts have 30 trades a grid at 1 s, under the grey line. 62 − 4 + 6 = 64. Write down the power: X3 shorts see 270 $ on 203 trades, so about 400 own trades would see roughly 0.9 $ a trade (my estimate). The 0.05 $ of the bank is far below that: «не видно» is the likely answer for 3 – 4 %.

## 3. What I expected to be wrong and is not
- **The size cap.** A quarter of 2.5 % is a stop of 0.6 % and asks for more than 500 $. In PS-1472 (0.15 of the blow, the same stop) 60 % of the trades hit the cap and still lose 5.0 $ at a stop, as the others do (4.9): R can be compared.
- `a` beside `q` without a choice between them: right. Small blows under `q` have stops under 1 %, which our own sweep hits; look at `a` before saying that small blows do not pay.

Not checked: the overlap with 0.5 s, 2 s and 3 % (no stored orders; it needs the tape); how much disk one missing book takes.

## Development
1. **5 % and more as its own row,** shorts, X3's stop: 118 trades a grid. If the ring carries the money, fewer trades with more $ each is what the owner asks for: «либо в этом со стопом, но если сджелки реально охуевше приносят».
2. **The blow in the coin's own measure** (its size over the mean minute range of the hour before) in place of a fixed percent: answers «why 4» for every coin at once. The mark is F15 of the touch count.
3. **Let a larger blow replace a smaller one inside the minute:** the quiet minute is ours, not the market's.

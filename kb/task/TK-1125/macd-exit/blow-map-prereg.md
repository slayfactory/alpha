# TK-1125: the map of the blow — how many percent in how many seconds — pre-registration

Card `kb/task/TK-1125.md`. Written 22.12.2026 before the run. Critic: `docs/research/reviews/tk1125-critic-2026-12-22-blow-map-prereg.md`, FIX, its 8 edits are in. Owner: «Почему именно 4% за одну секунду?» · «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» · «либо в этом со стопом, но если сджелки реально охуевше приносят» · «лонги надо отделить от шортов». Basis: `spec-v6-reading.md` (X3), `pause-reading.md` § 4 (three candidate rows for shorts), `hypothesis-bank.md` (the $ a trade grow with the size of the blow, 1 s window only, model price).

**Thesis.** What pays is the distance a forced order drives the price, not the number 4 and not the second. If so, the neighbours of «4 % in 1 s» pay too, a larger blow pays more a trade, and a slower blow of the same size pays less (it is a move, not a sweep). If only 4 % in 1 s stands out, the number is a fitted one. **Vessel row:** wins against the number of trades: a smaller blow gives more trades and less a trade.

## 1. Object
1 Oct – 18 Dec 2026, days seen hundreds of times: which form the entry has here, never «earns». LYNUSDT out, four bar grids, $ = sum / 4, longs and shorts two strategies. Engine `/data/tk1125/risk-reward/bin/parts` md5 ab7af90e…. Cells `/data/tk1125/blow-map/cells-p{0,250,500,750}.tsv` md5 b13e1f0a…, 9ad97c6d…, 7260613f…, ede54173…, writer `tools/p42/tk1125/blowmap_cells.py`; 64 rows, all parse on four grids. Exit by rule P on 12/104/42, order AT the extreme after the bounce, order life by 6/52/21, one blow a minute: as in X3.

## 2. Cells
Blow 2.5, 3, 4, 5, 6, 8 % × window 0.25, 0.5, 1, 2, 5 s without 8 % × 0.25 and 0.5 s (under 40 trades a grid) = 28, each under two stops the shorts have shown:
- `q`: the stop at a quarter of the blow, size by 1 % risk (X3 of PS-1471 is `q-be4-w1000`): the stop scales with the blow, so the columns can be compared in R.
- `a`: 1.5 % from the entry, awake 0.05 s after the fill, 500 $ (row 6 of PS-1472 is `a-be4-w1000`). Small blows under `q` have stops below 1 %, which our own filling sweep hits: `a` is looked at before «small blows do not pay» is said.
The bounce that arms the order is half the blow in these 56 rows. **It is a second factor** (on the same 4 % blows a bounce of 1 % gives 618 trades, of 2 % 397), so eight more rows under `q` hold it at 2 %: 3 and 5 % × 0.5, 1, 2 s, 2.5 % and 6 % × 1 s (`-bb2`). The main questions and the rings use these; the scaled rows are the pair that shows the bounce.

## 3. Gates, before any $ is read
(a) `q-be4-w1000` = row 39 and `a-be4-w1000` = row 6 of the pause run on every grid: coin, times, prices. (b) `rc=0`, 64 rows a grid. (c) Unknown books ≤ 5 % of the exits of a walked cell, else the model price and said so. (d) The blow of every filled order is ≥ the cell's size inside the cell's window (from `blow-orders.tsv`). (e) Trades a grid printed first; a side of a cell with fewer than 40 trades a grid is printed grey and never named.

## 4. Reading
**Why not the cells against each other:** 60 % of the centre's longs and 57 % of its shorts are blows of 5 % and more, so the 5 % cells are made of the centre's trades and the 3 % cells contain them. A mean of the neighbours could not fail. What is read are the trades the centre does not have, and rings that do not contain each other.

Price: the disk leaves almost no room for new books (21 GB free, the rule stops at 20). Where the stored books cover an exit the real price stands; elsewhere the model price minus the gap of X3 by trades: 0.17 $ a trade (long 0.14, short 0.21), 0.30 for blows slower than 4 % in 1 s; the share of known books is printed. A band that is above 0 only before the gap is «не видно». Band: 3-day blocks, 4 000 draws, all grids inside.

- **MAIN 1, per side: the own trades of the neighbours** (blow 3, 4, 5 × window 0.5, 1, 2 s with a 2 % bounce, without the centre `q-be4-w1000`). Own = the centre has no fill on that coin, side and grid within 60 s; the same trade in several neighbours counts once. Sum and $ a trade. The mean of the eight cells beside it, without a label.
- **MAIN 2, per side: the slow trades:** fills of `q-be4-w2000` whose largest move within one second (`max1s_pct`) is under 4 %. Beside it the trades lost to «one blow a minute» (a slower or smaller blow takes the minute of a larger one: 25 % of the centre's fills go lost in a 10 s window), and without a run the 161 trades a grid of row 302 of PS-1470 that were never 4 % in 1 s.
- **Rings.** Size at 1 s by `max1s_pct`: 2.5 – 3, 3 – 4, 4 – 5, 5 – 6, 6 – 8, 8 % and more. Time at 4 %: the shortest window in which the blow was 4 %. For each: trades, $, R a trade with its band, wins, win / loss, coins. «R rises with the size and falls with the time» is read here only.
- **Four answers for a side:** (i) own trades above 0 → «платят и соседние удары: деньги держатся не на числе 4»; (ii) across 0 while the ring of 5 % and more is above 0 → «4 % — нижний порог, не пик; о меньших ударах не видно»; (iii) below 0 → «меньшие и медленные удары теряют: граница настоящая», X3 stays; (iv) the ring 4 – 5 % above 0 and 5 % and more not → «похоже на подобранный пик»: only this takes the word «candidate» from X3.
- **5 % and more as its own line** (shorts, about 118 trades a grid): $, R, wins, win / loss, months, coins, the ten best, beside X3: if the ring carries the money, fewer trades with more $ each are what he asks for. No label: it was seen in the bank (3 – 4 % 0.05 $ a trade, 4 – 5 % 0.32, above 5 % 2.75; another order form, model price).
- A cell is named as better than X3 only if the widened band of its difference is above 0; as a candidate beside it if its own widened band is above 0, win / loss ≥ 1.3 and its four direct neighbours have the same sign **on their own trades**.
- `a` against `q`: the same tables in the other stop; no choice between the two stops here.
- Beside every cell: trades, share of wins, win / loss, worst loss, МПП / МПУ, drawdown, months, three best coins, without the ten best.
- **What can be seen, known before:** X3 shorts see 270 $ on 203 trades, so about 400 own trades would see about 0.9 $ a trade (the critic's estimate). The 0.05 $ of the bank for 3 – 4 % is far below: «не видно» is the likely answer for small blows.

## 5. What follows
«A blow of 3 – 5 % in up to 2 s» goes into the spec only if the ring 3 – 4 % and the slow trades pay by themselves. Answer (ii) → the spec says «4 % and more», and the next question is the blow in the coin's own measure (its size over the mean minute range of the hour before). Answer (iv) on a side → X3 leaves the candidates of that side.

## 6. Trials, speed, drop basis
64 rows × 4 grids, two main questions a side, on the days of PS-1470 – PS-1472. Engine about 3 minutes a grid. Drop basis: nothing is dropped; coins, hours and the range gate are the same in every cell. The quiet minute after a blow is not: a smaller or slower blow takes it from a larger one, and that is counted (MAIN 2).

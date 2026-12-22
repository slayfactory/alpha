# TK-1125: the map of the blow — how many percent in how many seconds — pre-registration

Card `kb/task/TK-1125.md`. Written 22.12.2026 before the run. Owner: «Почему именно 4% за одну секунду?» · «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» · «либо в этом со стопом, но если сджелки реально охуевше приносят» · «лонги надо отделить от шортов». Basis: `spec-v6-reading.md` (X3), `pause-reading.md` § 4 (three candidate rows for shorts), `hypothesis-bank.md` (the $ a trade grow with the size of the blow, 1 s window only, model price).

**Thesis.** What pays is the distance a forced order drives the price, not the number 4 and not the second. If so, the neighbours of «4 % in 1 s» pay too, a larger blow pays more a trade, and a slower blow of the same size pays less (it is a move, not a sweep). If only 4 % in 1 s stands out, the number is a fitted one. **Vessel row:** wins against the number of trades: a smaller blow gives more trades and less a trade.

## 1. Object
1 Oct – 18 Dec 2026, days seen hundreds of times: which form the entry has here, never «earns». LYNUSDT out, four bar grids, $ = sum / 4, longs and shorts two strategies. Engine `/data/tk1125/risk-reward/bin/parts` md5 ab7af90e…. Cells `/data/tk1125/blow-map/cells-p{0,250,500,750}.tsv` md5 e5cad6cc…, 1fac3f67…, cd6ab967…, 7fad95d2…, writer `tools/p42/tk1125/blowmap_cells.py`; 62 rows, all parse on four grids. Exit by rule P on 12/104/42, order AT the extreme after the bounce, order life by 6/52/21, one blow a minute: as in X3.

## 2. Cells
Blow 2.5, 3, 4, 5, 6, 8 % × window 0.25, 0.5, 1, 2, 5 s = 30, each under two stops the shorts have shown:
- `q`: the stop at a quarter of the blow, size by 1 % risk (X3 of PS-1471 is `q-be4-w1000`): the stop scales with the blow, so the columns can be compared in R.
- `a`: 1.5 % from the entry, awake 0.05 s after the fill, 500 $ (row 6 of PS-1472 is `a-be4-w1000`).
The bounce that arms the order is half the blow in every cell (2 % at 4 %). Two more rows with the bounce left at 2 %: `q-be3-w1000-bb2`, `q-be6-w1000-bb2`: they say how much of a difference is the bounce.

## 3. Gates, before any $ is read
(a) `q-be4-w1000` = row 39 and `a-be4-w1000` = row 6 of the pause run on every grid: coin, times, prices. (b) `rc=0`, 62 rows a grid. (c) Unknown books ≤ 5 % of the exits of a walked cell, else the model price and said so. (d) The blow of every filled order is ≥ the cell's size inside the cell's window (from `blow-orders.tsv`). (e) Trades a grid printed first; a side of a cell with fewer than 40 trades a grid is printed grey and never named.

## 4. Reading
Price: step 1 the model price for the whole map; step 2 the real book for `be4-w1000`, its eight neighbours (blow 3, 4, 5 × window 0.5, 1, 2 s) under `q`, and any cell that stands on the map; books that lack are fetched only while 20 GB of the disk stay free, the order: neighbours first. The gap between model and book of X3 (about 110 $ on 390 trades, 0.28 $ a trade) is printed beside every model number. Band: 3-day blocks, 4 000 draws, all grids inside; widened over 60 cells × 2 sides.

- **MAIN 1, per side: the mean $ of the eight neighbours of `q-be4-w1000`** (the centre itself is out). Band above 0 → «плато: 4 % за секунду не подобраны»; across 0 → «по соседям не видно»; below → «4 % за секунду — подобранный пик», and X3 leaves the candidates of that side. The mean of the neighbours and the centre stand side by side.
- **MAIN 2, per side: `q-be4-w2000` − `q-be4-w1000`**: what the slower blows add. Printed beside it: the $ of the trades that only the 2 s cell has (no fill of the 1 s cell on that coin and side within a minute).
- **The slope in R:** R a trade over the blow size at 1 s and over the window at 4 %, by side: does it rise with the size and fall with the time, as the thesis says. Six and five points, a table, no fit.
- A cell is named as better than X3 only if the widened band of its difference is above 0; as a candidate beside it if its own widened band is above 0, win / loss ≥ 1.3 and its four direct neighbours have the same sign. For blow ≥ 6 % also the count of blows and coins: a few coins make them.
- `a` against `q`: the same map in the other stop: does the shape hold. No choice between the two stops here (PS-1472: +61 [−50..170] at one risk).
- Beside every cell: trades, share of wins, win / loss, worst loss, МПП / МПУ, drawdown, months, three best coins, without the ten best.
- **What can be seen, known before:** 2.8 SE of X3 shorts is about 270 $, of a difference of neighbours 90 – 190 $ (PS-1472, `q` rows).

## 5. What follows
MAIN 1 above 0 on shorts → the spec says «a blow of 3 – 5 % in up to 2 s» with the plateau's middle, and the shorts go to the owner as a page of trades on the site. Across 0 → X3 keeps the word «candidate» with the number of neighbours beside it. A side below 0 → that side leaves this entry. Slower blows pay → windows 3 – 10 s get their own map.

## 6. Trials, speed, drop basis
62 rows × 4 grids, two main questions a side, on the days of PS-1470 – PS-1472. Engine about 2 – 3 minutes a grid. Drop basis: nothing is dropped; coins, hours, the range gate and one blow a minute stay as in X3 and are the same in every cell.

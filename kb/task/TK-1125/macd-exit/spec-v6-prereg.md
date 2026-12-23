# TK-1125 protocol: the bare spec, one removed rule at a time (22.12.2026)

Written before the run. Owner words: «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» · «развалить спеку потому что в ней наблюдался самосаботаж и глупые синтетические решения» · «таймер мне совсем не нравится» · «но соответствующий риску профит должен быть тогжа». Basis: `docs/research/reviews/tk1125-critic-2026-12-22-spec-synthetics.md` (row ids K, A, B), page `kb/task/TK-1125/spec-v6-draft.md`.

**Thesis.** A rule without a reason must earn its place: if taking it away costs nothing that can be seen, it goes. **Vessel row:** stops (X2, X3, X4, X10, X15), wins (X8, X9), the number of trades (X1, X5, X6, X7, X11); what flows over: a wider net brings trades and may bring avalanches, a working stop on the ladder cuts avalanches and may cut the returns.

## 1. Object
Days 1 Oct – 18 Dec 2026, seen hundreds of times: the run says what a rule was worth here, never «earns». LYNUSDT out. Four bar grids (`mo` 125 / 187 / 0 / 62), $ = their sum / 4. Engine `/data/tk1125/risk-reward/bin/parts` md5 ab7af90e4a829ddb7e852dd9c1bf0e73 (LAND 700c9d087). Cells `/data/tk1125/spec6/cells-p{0,250,500,750}.tsv` md5 50592e9a…, d805e2d0…, f0bec7c4…, fb79c7ac…, made by `tools/p42/tk1125/bare_cells.py` from the page; all 17 rows parse on all four grids. Real book: `book walk` (`alpha-wickentry-2` md5 cc6b5d74…) and `book read` with the store; unknown book = the model price, counted.

## 2. Cells

| cell | name | against | the change |
|---|---|---|---|
| 0 | B | – | the blow entry with the 1 % stop, exit 12/104/42 (cell 167 of PS-1470) |
| 1 | A | – | the ladder, exit 12/104/42 (cell 4350): its stop sleeps 10 s and closes almost nothing |
| 2 | X1 | B | his 20 coins instead of 25 |
| 3 | X2 | B | his lowest stop, 0.1 % |
| 4, 5 | X3, X4 | B | the stop is 0.25 / 0.35 of the blow |
| 6 | X5 | B | a shorter clock: 15 s from the last counted blow instead of a minute |
| 7 | X6 | B | bounce 1 % instead of 2 % |
| 8 | X7 | B | the order lives by the exit's own MACD |
| 9 | X8 | B | his 2/39/15 for the exit, on his 0.25-s bar |
| 10 | X9 | A | no range gate |
| 11 | X10 | A | the stop awake at once, 1 % from the average of the position |
| 12 | X11 | A | his 20 coins |
| 13 | X12 | A | bare A: X9 + X11, the stop of A kept (a new stop would decide the row alone) |
| 14 | X13 | B | bare B: X1 + X5 + X7 |
| 15 | X14 | X13 | bare B with the stop at 0.25 of the blow |
| 16 | X15 | A | as X10, 3 % from the average |

Nothing is chosen from this table by its largest $; X14 stands here because its stop scales with the impulse («сообщающиеся сосуды»).

## 3. Gates, before any $ is read
(a) Row 0 = the stored rows of cell 167 of the registered risk run, row 1 = the stored rows of cell 4350 of `/data/tk1125/ladder/p*/fills.tsv`, on every grid: number of lots, coin, times, both prices, net $ (0.01 $). A difference stops the reading of that side of the table and is explained first. (b) `rc=0`, no error row, 17 cells on each grid. (c) Unknown books ≤ 5 % of the exits of a cell, else that cell has the model price only and says so. (d) X10 and X15: the loss at the stop, real price, mean and worst, in % of the position. Counted, not a stop: lots of X1 and X11 that differ from their base outside the coins of rank 21 – 25 (a dropped lot moves later fills of its rung); positions of two lots in X5, X13, X14 (each lot is sized at 1 %, together 2 %).

## 4. Reading
Longs and shorts are two strategies: every line long / short / all. $ on the real book, the model beside it. Band: 3-day blocks, 4 000 draws, all grids inside. B-type cells: one 500 $ deposit, size by 1 % risk. A-type cells: every limit 500 $ (`ladder`) and beside it the first limit alone on one deposit (`one500`; not for X10 and X15: the first lot's stop moves with rungs that account does not hold). X9 and X12: message peaks and margin beside the $.

**MAIN 1:** X13 − B, a side. **MAIN 2:** X12 − A, a side. 2.8 SE of each is printed first; above half of the base's $ the answer is «эти дни не могут ответить». The other rows say which rule carries the difference; they decide nothing alone.
- The band of the difference below 0 on a side, the same sign in at least two of three months → the removed rules were worth their place there; the single cells say which one, and it comes back with that number beside it.
- Across 0 or above → **our** filters stay out (X5, X7, X9). It does not touch his own number (X1, X11: 20 coins stand, the row reports the price of it) nor a new stop (X10, X15: the line below). «Across 0» is said as «не видно разницы», with 2.8 SE beside it, never as «equal».
- X10 / X15 are read as $ against the lots with −3 % and worse (count and $, before and after), in the words «со стопом 1 % (3 %) от средней лестница даёт N $», with mean win / mean loss. Expected from the stored fills (own fill, model price): 1 % −703 $ [−1 553..112], 3 % +2 338 [836..3 905] against +5 110. X10 / X15 are a lower bound: a rung whose lot was stopped stays out to the end of its window piece (up to 2 h, `engine.rs:2346`); the fills lost to that are printed beside.
- Mean win / mean loss and the share of wins for every cell; below 1 → «планку 1 к 1 не проходит». Seconds in minus and МПП / МПУ (В-363) for every cell; a cell whose gain comes from waiting longer in minus says so first.
- Beside, decide nothing: months, without the ten best trades, drawdown.

## 5. What follows
The bare spec that stands becomes spec v6 and the base of every next run: one row less to correct for with each rule gone. X3 / X4 against B, or X14 against X13, with a band above 0 on both sides → the stop as a share of the blow replaces the fixed 1 % in the next protocol (still to be shown on the entry with the blow). X9 above A → the range gate goes, and the blows inside the ladder are read apart. No verdict on the strategy follows.

## 6. Trials, speed, drop basis
15 new rows × 4 grids after 304 cells of PS-1470 on the same days; two main questions, Holm beside. Engine ≈ 1 – 2 min a grid (36 s + 17 cells), book from the store. Drop basis: every removed rule was a filter that nobody had checked as a detector (the critic's 31 of 32); this run is that check. Ours and only labels: «two of three months», «−3 %».

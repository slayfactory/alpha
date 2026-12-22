# TK-1125 protocol: the pause of the stop on the blow entry (22.12.2026)

Written before the run. Owner words: «очень короткий, без стопа, чтобы дышал импульс» · «за импульсный хай от которого лимитки» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «но соответствующий риску профит должен быть тогжа». Basis: `docs/research/reviews/tk1125-critic-2026-12-22-risk-reading.md` § 4 and § 6: none of the 297 cells of PS-1470 had his pause; of 259 touches of −1 % 73 come within 50 ms of the fill and 175 within a second.

**Thesis.** The burst that fills the limit at the extreme runs on for a moment and hits a stop that stands right behind it; a stop that wakes a moment later is hit only by a move that goes on. **Vessel row:** stops. What flows over: fewer small full losses, each remaining loss larger, because the avalanche is met later.

## 1. Object
1 Oct – 18 Dec 2026, days seen hundreds of times: what the pause is worth here, never «earns». LYNUSDT out, four bar grids, $ = sum / 4. Engine `/data/tk1125/risk-reward/bin/parts` md5 ab7af90e…. Entry and exit of the row `299` of PS-1470: a blow of 4 % in a second, a 2 % bounce, a limit at the extreme, exit by rule P on 12/104/42. Every cell 500 $ (no `rx`: the pause and the risk exits cannot be combined). Cells `/data/tk1125/pause/cells-p{0,250,500,750}.tsv` md5 6c7678fc…, 1ff779c2…, 378003f7…, 1118d7fa…, writer `tools/p42/tk1125/pause_cells.py`; all 41 rows parse on four grids.

## 2. Cells
- `none`: no stop (row 299), reference only, not offered (В-363).
- `aS-pT`: the stop S % from the entry (`sr=a`), asleep for T seconds after the fill, then awake; beyond its level already → closed at the next print. S = 1, 1.5, 2; T = 0, 0.05, 0.25, 1, 3; also S = 0.5 with T = 0, 0.25, 1 and S = 1 with T = 2. The order stands AT the extreme, so S % from the entry is **his level** «за импульсный хай от которого лимитки».
- `wS-pT`: our reading of the same words after a pause: S % beyond the extreme the price reached while the stop slept (`sr=w`). S = 0.1, 0.3, 0.5, 1; T = 0.05, 0.25, 1, 3; S = 0.5 also with T = 2.
- `q0.15`, `q0.2`, `q0.25`, `q0.3`: no pause, the stop is that share of the blow, size by 1 % risk (`rs`, `rx=b`): the neighbours of X3 of PS-1471 (`q0.25` = X3).

**The base is T = 0**: the engine's stop is triggered from 4 ms on and sells 100 ms after its trigger, so the travel is already paid; T = 0.05 sells at 150 ms or later and is a real pause. T = 3 is a control, almost no stop (222 of 259 touches fall inside it), not a neighbour of 1 s.

## 3. Gates, before any $ is read
(a) `none` = the stored row 299 and `a1-p0` = the stored row 167 (coin, fill time, exit time, both prices; the size differs: 500 against 477 $) on every grid, but for the lots that met an opposite fill (`np=1` nets them here, `rx` ignores it there): those are counted and named. (b) `rc=0`, 41 cells a grid. (c) Unknown books ≤ 5 % a cell. (d) No stop closes a lot before its pause ends: count of `how` 4 with `t_out − t_in` < T = 0. (e) A lot that never touches S % leaves in every `aS` cell exactly as in `none`. (f) First touches come from cell 167 by coin, side and fill time (without `rx` the engine writes none); lots that do not join are named. (g) Positions of two lots are counted (about 4 of 393 a grid: the second fill puts the stop of both to sleep again). (h) `q0.25` = the stored row X3 on every grid.

## 4. Reading
Longs and shorts are two strategies. Real book, the model beside it; 3-day blocks, 4 000 draws, all grids inside. The zero legs of netted pairs are not trades: struck out of counts and shares.

**MAIN 1:** `a1-p1` − `a1-p0`, a side: a pause of a second on the 1 % stop. **MAIN 2:** `w0.5-p1` − `a1-p0`, a side: the stop behind the new extreme; it changes level, anchor and pause at once, so `w0.5-p1` − `w0.5-p0.05` is printed beside it. **What can be seen at all, known before the run:** if the lots touched within a second were never stopped again, 1 s against 0 would be worth +374 $ for longs (2.8 SE about 473) and +122 for shorts (599); «не видно» is the likely answer on both sides, and this limit is printed beside the result. **Each MAIN is read twice**, at 500 $ and at the size that loses 5 $ in the mean stop of the cell (one factor a cell, both sides, at most 500 $, known only afterwards); different signs → «не видно». Band above 0 → «пауза помогает», across 0 → «не видно», below → «мешает».

What weighs as much as the $:
- **The loss is no longer 1 %.** For every cell and side: mean, 95 % and worst loss of the stopped trades in % of the position, and $ per 1 $ of the mean loss, so that cells with different real risk can be compared. The mean of **all** losing trades stands beside: a sleeping stop moves losses to the MACD exit.
- Mean win / mean loss, share of wins. Below 1 → «планку 1 к 1 не проходит». A candidate for him: a side with the **widened** band above 0, ratio ≥ 1.5, the neighbours in T (0.25 and 2 s of 1 s) and in S of the same sign.
- **Waiting in minus:** where does the gain come from? Split the trades by the first touch of −1 %: inside the pause / after it / never. If the gain of a cell comes only from T = 3, it is waiting, not breathing, and the sentence says so. МПП and МПУ for every cell, seconds in the trade for wins and losses.
- **`q` rows:** X3's shorts keep their mark only if 0.2 and 0.3 (the nearest neighbours) are above 0 on that side with win / loss at least 1.3; 0.15 is printed. Nothing is chosen between them.
- Months, coins (the share of the best one), without the ten best trades: printed, decide nothing.

## 5. What follows
MAIN 2 or MAIN 1 above 0 on a side → the pause with the shortest T that holds it goes into spec v6 for that side, and into the entry with the blow as its twin. Across 0 with fewer full stops but larger ones → the question moves to what tells a 1 – 3 % dip from an avalanche at the touch (109 trades against 122). Below 0 → a stop awake at once stays, and the pause is written down as tried.

## 6. Trials, speed, drop basis
39 new rows × 4 grids on the days of PS-1470 and PS-1471. Two main questions, Holm beside. Engine ≈ 1 min a grid; the books of these exits are mostly in the store. Drop basis: nothing is dropped, the entries are the same in every cell.

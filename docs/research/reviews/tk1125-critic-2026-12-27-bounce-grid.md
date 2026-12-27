# TK-1125 critic: H-607 / H-608, the size of the bounce and a limit a little short of the extreme

Read: `kb/task/TK-1125/bounce-grid.md` @ 182b9d860 with its tables, `looks/src/bgrid/`, `src/wickentry/blow.rs`, `short-of-extreme.md` (PS-1515), `В-384`. Own count: `kb/task/TK-1125/bounce-grid-critic/` (scripts and outputs).

**Verdict: FIX (8 texts). A limit 0.05 % short of the extreme is the best working variant at the same risk; how much of its gain is real hangs on one thing nobody has measured: does an order at the extreme fill when the price only touches it.** The number that decides, February - July: +954 $ if a touch never fills live, about +510 .. +640 if it does half of the time, about +65 .. +325 if always (model, section 1). On October - December the answer hardly matters: +61 / +49 / +37 $ (counted, the limit 0.1 % short).

**What could be recounted.** The February - July lots of the nearer limits were in `/dev/shm` and are deleted. +954, 3 095 and 3 823 $ are read from the page's tables; nobody can recount them by lots. By lots I have live on both ranges, and for October - December the limits 0.1 / 0.3 / 0.5 % short, stored by PS-1515 on the usual clock (live there 1 000 $, 0.1 % short 1 062 $). No engine run.

Scope vs owner words: «чтобы если уходило без нас но прям впритик к нам то забирало хотя бы одну лимитку или 2» is answered by the near limit; his grids were run as he named them; «мы ищем взлом а не опровержение предыдущей версии» - the best variant and the lead stand first, sections 6 and Development.
Speed first: stored lots, passes of 5 - 60 s; four readings of the tape by the executor's stored reader, one thread each, 1 - 10 min; no engine run, no lock. One slip of mine: a plain `find /` over ssh on srv, about 2 min, stopped by its own PID.
Drop basis: 6 conditions, 3 checked as detectors (the distance; a send refused as post-only, section 3; the fine step, section 1), 0 only label, 6 reject (distance, refusal, fine step, 2 % bounce, the 500 $ deposit and LYNUSDT - his; the BABYUSDT lot out).
False positive: June holds 32 % of the +954 $ and April 28 %, all six months are above live; last quarter and ten best trades of the near limit are not counted (lots deleted; live 24 and 15 %). October - December, 0.1 % short: BTWUSDT gives 45 of the 61 $, without the three best coins -10 $; October +88, November -10, December -17.
False negative: every contract, 0.1 % short earns more with a smaller fall on both ranges: 7 069 / 93 against 5 026 / 123 and 1 532 / 99 against 1 263 / 143 - the page gives the 0.05 % row only. But there the touches hold it (section 1).

## 1. The fill rule

- Both orders fill by one rule: a print at least a step beyond their own price (`blow.rs`, `strict_fill`, `flight_fill`). The near one does not fill «on a touch» of its own price; a touch of the extreme is 5 steps and more beyond it. So its fills are the safe ones; the doubt is about live's missing ones.
- **The distance is never lost on a fine step:** 0.05 % is at least 5 price steps in all 2 417 orders a grid (February - July) and 880 (October - December). On coarser steps it is: the limit stands at the extreme itself in 25 % of the orders (1 210 of 4 883) and 30 % (723 of 2 432).
- **The page counts too many touches.** Its count starts with the prints of the arrival's own ms, which the engine takes as before the arrival. After it: 73 instead of 86 (February - July), 6 instead of 19 (October - December).

| new blows, fine step | lots a grid | $ | of it touches |
|---|---|---|---|
| February - July, 0.05 % short | 134 | 1 134 | 73 lots at most; 620 - 880 $ (model: at the mean of a new lot; by month and side, 12 points) |
| October - December, 0.1 % short | 31 | 193 | 6 lots, 28 $ (counted) |
| the same, every contract | 122 | 876 | 63 lots, 402 $ (counted) |

| near limit less live, $ | a touch never fills live | half of the time | always |
|---|---|---|---|
| February - July, 0.05 % (model) | +954 | +510 .. +640 | +65 .. +325 |
| October - December, 0.1 % (counted) | +61 | +49 | +37 |
| the same, every contract (counted) | +263 | +139 | +7 |

So the two ranges pay by different blows: February - July mostly by touches, October - December by turns in between. On coarser steps the gain is the fill rule itself. What the page calls a caveat is the main question.

## 2. Speed

- 856 of 1 134 $ within 50 ms of the blow is not a weakness of the near limit: live itself has 1 979 of 2 141 $ in the first 50 ms after the arrival.
- October - December, fills in the first 1 / 4 / 8 ms after the arrival taken from both rows: +48 / +68 / +75 $ (all: +61). The gain does not sit in the fastest fills. A floor: a late order may still fill later.
- February - July: by the page's files 570 less 350 $ sit in the first ms, so about +734 stays. 4 and 8 ms cannot be counted (lots deleted). Live alone at an 8 ms flight keeps 1 411 of 2 141 $ (`fast-turn.md`).
- **The first-ms row of the page is not stable.** Live has 336 $ on the page, 350 in `fj2/rows.tsv`, 368 in `fj/rows.tsv`; by lots it is 342. `rows.rs:517` keys the arrival by grid, coin, side and fill time, without the cell, so another cell's order can answer.
- The extreme: the price is taken from the prints up to the one that sends the order, in tape order; a later extreme of the same ms or of the flight is not used. Known at the send, no look-ahead.

## 3. Post-only

Counted: a send is refused if the last print before the arrival is beyond the order's price; the robot learns of it 4 ms later and sends again.

- October - December, every contract: 637 refused sends a grid at 0.1 % against live's 252; orders with at least one: 270 against 227 of 3 311. Fine step: 255 against 117.
- Of the 30 new fine-step lots that got room in the deposit 5 come after a refusal, 50 of 185 $.
- **Without the second send the gain is gone:** near 814, live 820 $ (every contract 1 174 against 1 096). Live itself makes 180 of its 1 000 $ that way; in February - July 36 of 2 141.
- Not seen by the model: the quote. A print says nothing of the best price of the other side at the arrival. How many new lots stood a step or two from it is not counted.

## 4. October - December

- Long is level: +6 $ [-45 .. +63] at 0.1 % (page: +4 at 0.05 %). Short +61 [-33 .. +151] at 0.1 %.
- Both sides, 0.1 %: 3-day blocks [-43 .. +164], coin-days [-49 .. +179], coins [-48 .. +192]. 17 coins up, 38 down: few new blows pay for a worse price on all the shared ones.
- **PS-1515 read these days first: 0.1 % short, +61 $ [-45 .. +165], «not told apart», no second pass with another distance on them.** The owner's order `В-384` opens them again, but +79 [-4 .. +165] is the same blows once more, picked from about 150 rows. It agrees with the February - July finding in sign; it does not confirm it.

## 5. The second limit

- Less live, February - July: +1 682 = +542 for the added size at the extreme, +1 140 for the nearer price. Inside the 1 140: new blows +1 373, the worse price on the shared ones -234. October - December: +430 = 200 + 230, inside it +290 and -60. So against the control it is the price, not the size.
- **But the control that decides is missing: the near limit twice.** October - December, 0.1 % short: live + near 1 356 / 70, near twice 1 334 / 70, difference +22 [-67 .. +122]. Two at the near price are as good; live's own order adds nothing shown.
- **500 $ hold both lots in one blow of five:** 88 of 432 (counted, October - December); two live lots 220 of 1 114 (February - July). In the rest the model gives the room to the first fill and forgets the other order. A resting order is not forgotten: both fill in 408 blows a grid, in 265 of them in the same ms, and in 318 they need more than 500 $.
- An honest reading, October - December: both sent only where 500 $ hold both, else the near one alone - 1 255 / 71 against 1 203 / 71 for two live ones. With 1 000 $: 2 126 / 105 against 2 060 / 105; the fall doubles from 52.

| October - December | live | near 0.1 % | live + near, 500 $ | live + near, 1 000 $ |
|---|---|---|---|---|
| $ / fall | 1 000 / 52 | 1 062 / 53 | 1 356 / 70 | 2 128 / 105 |
| worst blow, $ | -17.5 | -17.9 | -18.1 | -35.4 |
| blows worse than -10 $, a grid | 15 | 14 | 32 | 102 |
| longest run of minuses | 9, -52 $ | 9, -53 $ | 9, -70 $ | 9, -105 $ |

February - July, two live lots (the near one is deleted): worst blow -23.7 $ in 500 $, -47.4 with room for both; longest run 10 blows, -108 $.

## 6. For the owner

**The best working variant: one limit 0.05 % short of the extreme in place of live's, bounce 2 %, 5 $ a blow, fine step: 3 095 / 68 against 2 141 / 68 and 1 033 / 52 against 954 / 52.** Why it pays: the price often comes back to the tip or stops just before it; the near order is already filled there, live's still waits. The caveat: most of the February - July gain is blows where the price only touched the tip; if the exchange fills live's order there, the gain is a third or less. Next: count how much was traded at the tip in those touches.

The second limit is a way to take more risk, not a better entry: say so.

## FIX

1. `bounce-grid.md:46` -> 73 touches, not 86 (14 were in the arrival's own ms); add the row «if a touch filled live: never +954, half +510 .. +640, always +65 .. +325 (model)».
2. `bounce-grid.md:66` -> «The jump is the exact touches» holds for February - July at most; on October - December (0.1 % short) touches are 28 of 193 $.
3. `bounce-grid.md:26` -> say that 500 $ hold both lots in one blow of five, that the model drops the other resting order, and that the control «the near limit twice» was not run (October - December: +22 [-67 .. +122]).
4. `bounce-grid.md:124` -> count the first-ms row again with the cell in the key (`looks/src/bgrid/rows.rs:517`); the files give 350 and 368 $ for the same live row.
5. `bounce-grid.md:46` -> add the post-only line: refused sends 637 against 252 a grid, without the second send October - December gives -6 $ (0.1 % short).
6. `bounce-grid.md:18` -> beside +79: «PS-1515 read the same days: 0.1 % short +61 [-45 .. +165], not told apart; without the three best coins -10; not an independent second range».
7. `bounce-grid.md:24` -> every contract: at 0.05 % 25 - 30 % of the coarser orders stand at the extreme itself; give the 0.1 % row (7 069 / 93, 1 532 / 99) and that there a touch that fills live leaves +7 of +263 $.
8. `bounce-grid.md:151` -> say that the lots are deleted; keep the lots of 3404 and of the 0.05 and 0.15 % cells at the next pass (about 11 MB for a walk of five cells).

## Development

1. **What traded at the tip in the touches.** For the 73 + 6 touches a grid: $ traded at the extreme's price after the arrival, against our 300 $. If mostly many times our size, live's order would have filled and the gain is the small one; if a few hundred $, the queue was ahead of us and +954 stands. One reading of the tape by a small Rust reader, minutes, no engine. It decides the variant.
2. **The same touches from live orders.** A post-only order of the least size at the extreme on real blows, marked filled / touched / left: the only true answer. Cost: days, not money.
3. **One engine pass with the lots kept:** 0.05 and 0.1 % short at 4 and 8 ms, both ranges, plus the row «near twice». The second pass took about 30 min for eight cells on February - July (engine 14, books, walk and reading 17); it repairs the deleted lots, section 2 and section 5 together.
4. **Every contract, 0.1 - 0.15 % short.** The largest $ of the page (7 069, 1 532) with a smaller fall, the first row that lifts October - December off the fine step; all of it hangs on step 1.
5. **Short first.** The near limit pays for short on both ranges (+593, +82), for long on one. If one side goes to a small live check, it is short.

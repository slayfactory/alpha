# TK-1125 H-609: the loss beyond the planned stop

Owner: «поищи как  бороться с такими пидорасами как сирен. там же буквально случайные 63 сделки на фев-июль. Как бы суммарно плюс но просадку давало» (В-385)

Stored lots of live (cell 3404, one clock, 4 ms), the tick store read only around our sends and fills, the warm books, no engine run. Backtest, not live fills. $ and %, hours GMT+4.

## Written before any new number

**Known before this page** (the coordinator's quick count, one grid of the site's book; not blind): loss beyond 5 $ in all 510 $ February - July, 310 $ October - December; 20 + 20 trades with 5 $ and more over make 190 + 202 $ of it. No minus over 5 $ (a ceiling, not a rule): 2 223 $ / fall 68 -> 2 733 / 42 and 976 / 109 -> 1 287 / 41; with the risk set 2 027 / 53 -> 2 247 / 28 and 919 / 32 -> 1 023 / 16. SIRENUSDT 93 trades +19 $, 12 of its 60 minuses over 7.5 $; with the risk set 63 trades +81 $, its own fall 78 -> 29. A cap of trades a coin, the coin's past money and past slips do not carry on both ranges and are not tried again; without SIRENUSDT the fall stays (67.6).

**Thesis.** See: the price passes the stop in one jump, so the lot loses more than planned. Do: size by the whole likely loss (stop + expected jump), not by the stop alone; or leave in a way that does not wait 4 ms. Why: the jump is a property of the emptied book of this stick and is seen before the send. **False if** no mark known at the send orders the jump the same way on both ranges, and no lever beats live at live's fall on both.

**1. The slip.** For every stopped lot (four grids / 4, fine step and every contract) the net of the lot less the net it would have had at the stop price, split into three parts that add up:
- **jump**: from the stop price to the first print at or beyond it after the fill;
- **way**: from that print to the engine's exit price (4 ms later; a stop crossed before we knew of the fill is here too);
- **book**: the stored walk of our size through the book less the engine's exit price.
In % of price and in $. By coin (SIRENUSDT, RAVEUSDT, POWERUSDT, IRYSUSDT, AGTUSDT beside all), side, ms from the fill to the stop, stop width.

**2. Marks known at the send**, terciles with borders from October - December carried to February - July:
- **G (named)**: the widest step between two neighbour prints of this stick (from 1 s before the 5 % print to the bounce), % of price;
- R: the largest return step inside one millisecond; BS: $ in the book from the extreme to our stop; BB: $ in the next stop's width behind the stop (warm books where they exist); turns (0.5 %, 100 ms); stick size; stop width; minutes since the coin's last blow with an order.

**3. Levers**, raw and at live's fall (every size times one factor, the deposit dealt again):
- **e (NAMED, added on the owner's word «а реально че стоп то выше», before any number of this page's code)**: at the crossing of the stop send a LIMIT at the stop price (at arrival, 4 ms later, it takes whatever stands better, as the stored exit does; the rest waits inside the emptied spread and is filled only by the other side's takers strictly beyond it, for no more $ than printed after the arrival); not filled in X ms - the market order, 4 ms more on the way. X = 20 / **100** / 500 / 2 000 ms; beside, the limit 0.25 / 0.5 / 1 % nearer to us. The late market order is priced by the same book walk as the stored exits (a print-only price is too kind: -1 487 against -1 880 $ at the same moment), with a calibration line: X = 0 must return the stored $. Every row shows its worst lot and adverse excursion; X of 2 s and more is holding a loser and is said so.
- **e-spread**: the same with no clock: the spread at the crossing narrow - the market order at once, wide - the limit (stored quotes where they exist; the border is the upper tercile of the spread on October - December).
- **a (by G)**: size = 5 $ / (stop + fee + the mean jump of G's tercile on October - December); the other marks beside;
- **b**: a stop resting at the exchange: filled at the first print at or beyond the stop (ceiling), at the next print after it (honest); the stored book cost of the lot's exit is added to both, no 4 ms;
- **c**: leave when half the stop is crossed by a print that jumped more than x (x = the upper tercile of that jump on October - December): the price is the first print 4 ms later, the lot's stored book cost added;
- **d**: each on top of the risk set (life 1 s, size by the book, take on half at 2.5 %);
- **4.** SIRENUSDT alone under every lever: trades, $, its own fall; and the whole book.

**Reading rule.** A lever **pays** when at live's fall its $ are above live's on both ranges, fine step, all sides. Live is the ruler, not the thing on trial.

Known before this (the coordinator's quick count, one grid, prints only, not blind): 274 of 525 stops leave worse than the stop by 0.01 % and more (stored -1 880 $); 5 ms after the exit the price is back on our side of the stop in 59 % of the stops, 5 s after in 70 %; at the stop price 100 ms: 75 % filled, about +170 $ and fall 68 -> ~54; 500 ms: 84 %, ~+190 $, fall ~50.

**Prediction (a guess).** The way and the book are each a smaller part than the jump; G orders the jump on both ranges; lever a lowers $ and fall alike and does not clearly beat live at live's fall; b (ceiling) does, its honest version less.

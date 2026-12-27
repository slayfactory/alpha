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
- **a (named: by G)**: size = 5 $ / (stop + fee + the mean jump of G's tercile on October - December); the other marks beside;
- **b**: a stop resting at the exchange: filled at the first print at or beyond the stop (ceiling), at the next print after it (honest); the stored book cost of the lot's exit is added to both, no 4 ms;
- **c**: leave when half the stop is crossed by a print that jumped more than x (x = the upper tercile of that jump on October - December): the price is the first print 4 ms later, the lot's stored book cost added;
- **d**: each on top of the risk set (life 1 s, size by the book, take on half at 2.5 %);
- **4.** SIRENUSDT alone under every lever: trades, $, its own fall; and the whole book.

**Reading rule.** A lever **pays** when at live's fall its $ are above live's on both ranges, fine step, all sides. Live is the ruler, not the thing on trial.

**Prediction (a guess).** The way and the book are each a smaller part than the jump; G orders the jump on both ranges; lever a lowers $ and fall alike and does not clearly beat live at live's fall; b (ceiling) does, its honest version less.

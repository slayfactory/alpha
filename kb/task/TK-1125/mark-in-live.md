# H-571: the mark at the entry of the live rule (skip A, wait B, futures control C)

Owner: «А для чего ты марк делал? Задача была сделать марк для стратегии с палкой» · «как взять палку ближе к ее концу, иссяканию ее инерции» · «убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались».
**Thesis.** See: the mark printed a row of 1 % and more in the stick's way; more rows come. Do: no order then (A), or only after a calm row (B). Why: the mark still owes the move, forced orders push on through our limit. If false: such lots pay as much a unit of risk as the others, and leaving them out lowers the $ and not the drawdown.
Written before any run; nothing is tuned after. Seen days only, 1 October - 18 December 2026. A label at most: no verdict.

## Cells (engine key `ma`, four grids, sum / 4; fine step = price step of the day before under 0.01 % is the headline, every contract beside)
- **3404** the live rule: cell 1504 and `book stop-news` 4 / 4. Gate: its `fills.tsv` rows byte-equal to the stored ones.
- **A skip** (`ma=a`): at a send of the live rule (the first, or a re-send after a refusal) a known big row stands -> that order and the blow's later ones are not sent. An order already resting or flying stays.
- **B wait** (`ma=b`): the same moment -> the order goes at the first known calm row later than the last big one (at once if that row is already known), at the running extreme that stands then, with or without a fresh bounce; only if the life of the blow (MACD wave) has not ended.
- **C control for A** (`ma=c`): A with the futures' own rows: the last print at each whole second against the last print one second earlier (1 % in 1 s), same stamps, same 250 ms, same 60 s.

## Words and clock
- Row, move, reset: `looks/src/markevent/fade/rec.rs::steps` (move from the stored row before; reset = rows over 1.5 s apart, or mark over 15 % off index and not at the 3 % cap). Rows: `/dev/shm/tk1125-mark` and `-mev-mark` merged by stamp.
- Big row: not reset, move in the stick's way >= 1.0 %. Calm row: not reset, move in the stick's way < 0.3 % (any move the other way is calm).
- **Clock:** all stamps are the exchange's. A row is known at stamp + 250 ms (assumed delay, model); the send is the time of the print that sends (arrival = send + 4 ms). Big row stands: known at the send and send - stamp <= 60 000 ms. No row stamped later than the send is read.

## Scoreboard, every cell, lots a grid
1. **In a flying stick:** stopped within 1 s of the fill: count and R. Beside: within 0.1 s: count, $, and how many of live's A and B take out.
2. **Where in the stick:** share = (fill price - final extreme) / (reference price - final extreme), signed by side; final extreme = the furthest print in the stick's way from the reference print to the blow print + 60 s. <= 0.1 «whole», > 0.25 «in the middle».
3. Sticks live took «whole» and the cell has no lot of (same grid, coin, side, blow).

## Beside the cells (no word, nothing removed)
- **Gap fifths:** at live's last send, sd x (last known row's mark / order price - 1) x 100 (sd = +1 buy: how far the mark still stands on the pre-stick side of the extreme). Live's lots in fifths by rank: R a lot, $, stopped share. No known row in 60 s = its own line.
- **Random control:** from live's lots take out, per grid, day and side, as many as A loses, at random, 4 000 draws, seed 1: where A's $ and drawdown stand.
- Orders that rest when a big row becomes known; B orders sent at once / after a wait / never.

## Printed for every cell
$ and % of the 500 $ deposit, fixed and reinvested; drawdown $ and %; Sharpe; trades; won of 100; plus over minus; worst lot; MFE, MAE; months; long / short; $ at live's drawdown; difference from live with the wider of 3-day-block and coin-day bands; lots stay / moved / gone / new; without the largest coin and day; the ten largest lots A takes out, by hand. Headline reader `book hold` (the 954 $ one); reinvestment from the site reader (`book flight --lots`, own price; its fixed $ differ a little and are shown).

## Drop basis
| condition | whose notion | formula | checked by | removed, lots or orders a grid |
|---|---|---|---|---|
| A: order not sent | H-571 (chosen as best of about 150 cuts on these days) | big row stands at the send | unit tests; orders re-derived from the rows | orders 1060.25 (every contract); lots 110.25 fine, 361 every contract |
| B: order held | H-571 | A's moment, released by a calm row inside the blow's life | unit tests | never sent 51.75 orders (every contract); lots gone 18.75 fine, 60.5 every contract |
| C: order not sent | control, not a rule | the same on the futures' 1-s rows | unit tests | orders 1636; lots gone 172.75 fine, 542.5 every contract |
| LYNUSDT out | owner, В-356 | coin name | reader constant | 0 lots in the engine fills |
| coin-hours without stored rows | ours, data hole | treated as «no row»: nothing removed | `.hours` files; shown as a row | 0 orders without stored rows |

## Power (model)
79 new days are as many as these: a difference is seen at 80 of 100 only if it is about 2.8 standard errors of the paired difference measured here (two-sided 5 %).

## Scoreboard, second definition (the coordinator's, added while the engine ran, before any money table was read)
Owner: «Целиком слишком амбициозно, но хотяб верхнюю/нижнюю треть четверть пятую хз на сколько хватит идеи».
Every cell, fine step and every contract, all / long / short, on the site reader's lots (own price, R = $ / 5):
- start = `ref` of the last row of the coin and side in `/data/tk1125/who-blow/marks25.tsv` with `t0` <= fill (under 600 s back);
- tip = the furthest price from the fill's print on until the price has come back by half of the way start - tip, 60 s at most;
- share left = (tip - fill price) / (tip - start). Fills with share left <= 1/5, <= 1/4, <= 1/3: of 100 and a grid; R inside the last third and of the rest; stopped within 1 s (of 100, a grid). <= 0.1 and > 0.25 beside.
- Gate on live, fine: 64.9 / 71.5 / 77.2 of 100; inside the last third +281.1 R, the rest 92.7 lots -91.3 R. Code `book stick-share`, after `/data/tk1125/stick-share/share.rs` (functions `tip`, part A; not verified).

Results: `mark-in-live/results.md`.

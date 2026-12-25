# TK-1125 critic: an exit standing at the fill (H-581), and the spec amendment of 26.12

Read: `kb/task/TK-1125/exit-ahead.md` @ 1af1b46bc with its tables and `looks/src/exit_ahead/`; `spec-v8-draft.md` @ b3602546a; `life-flight.md`, `delay-curve.md`, `exit-clock.md`, my two calibrations. Seen days, 1 October - 18 December 2026, fine step, $ a grid (sum of four / 4), one 500 $ deposit. Labels, no verdict on the rule: **H-581 FIX, 8 texts; spec FIX, 6 texts.**

Scope vs owner words: «купить в конце палки так чтобы ебало себе не сломать если что» - a smaller loss when wrong is read first, $ second; «чек спеки калибровка» - item 6 only, no rule moved.
Speed first: stored per-order and lot tables only, passes of seconds on one thread; no engine run, no pass over the tape.
Drop basis: 3 conditions, 0 checked as detectors, 1 only label (the coarse step, shown apart), 2 reject, both the owner's (LYNUSDT; the 500 $ deposit, 27 fills).
False positive: the pre-sent row's +305 $ is 122 % ten best days (+373; -67 without them), 59 % December, -10 % November; the 2 ms take's +276 $ is 103 % ten best days (-8 without).
False negative: the 2.5 % take on live's own clock has 19 % less minus (-1 002 -> -812 $) for -87 $ [-314 .. +121]; the page prints it in a side table and says of takes «only while the flight is 2 - 4 ms».

## Best-founded statement for the owner

«Частично: тейк +2,5 %, отправленный сразу после входа, режет сумму минусов на пятую часть, с 1 002 до 812 $, убыточных 179 → 144. Цена: 87 $ из 949, от нуля не отличить. Худшая сделка та же, −17,4 $.»

Measured on the tape, seen days, one of four take sizes on that clock (+3 % and half the 1-s move make 877 $ with minuses of -879 and -898).

## 1. The «no» of the pre-sent sell

**As worded it is false.** The row opened by what happened to the order (`store-per-order.tsv`, back 1.0 %, half 1-s move):

| part | n a grid | live $ / minuses | row $ / minuses | losers |
|---|---|---|---|---|
| filled, nothing sold before | 284.5 | 552 / -733 | 573 / -636 | 135 -> 117 |
| filled, sold before the fill | 121.75 | 397 / -269 | 1 062 / -29 | 44 -> 6 |
| never filled, sold | 227.75 | 0 | -381 / -534 | 0 -> 154 |

- On the 406 lots that fill, the minuses fall by a third: -1 002 -> -665 $, losers 179 -> 123.
- All of it comes back through 228 sells on orders that never fill. That is the reason for the «no», and it is about this form: a sell that does not depend on the fill.
- As an exit proper (first line) it is worth +21 $ [-150 .. +187] and 97 $ of minuses.
- **The form that answers him is the take after the fill,** and it is under-told, but at another number than the brief's: see 2.

## 2. The take after the fill

**Its 2 and 4 ms are not live's clock.** Live (cell 3404) learns of a fill 4 ms late and then sends for 4 ms: its stop is there 8 ms after the fill. A take sent by the same robot stands at 8 ms too. The rows at 2 and 4 ms compare a faster robot's take with a slower robot's stop.

| +2.5 % | $ | to live [coin-days] | minuses | losers | won % | mean plus / mean minus | over 7.5 $ lost | fall / without 23.10 |
|---|---|---|---|---|---|---|---|---|
| live | 949 | | -1 002 | 179 | 56 | 1.53 | 33 | 52 / 41 |
| stands at 2 ms | 1 224 | +276 [38 .. 506] | -681 | 121 | 70 | 1.18 | 20 | 42 / 42 |
| stands at 4 ms | 1 047 | +98 [-142 .. 322] | -743 | 132 | 68 | 1.16 | 24 | 42 / 42 |
| **stands at 8 ms, live's clock** | **862** | **-87 [-314 .. 121]** | **-812** | **144** | 65 | 1.13 | 26 | 42 / 42 |
| half the lot, 8 ms | 906 | -43 | -823 | 156 | 62 | 1.31 | 26 | 41 / 41 |

- **The smaller fall is one evening.** Without 23.10 live falls 41 $, every take 42. Nothing may be said of the drawdown.
- **The smaller minus is real on every clock:** -32 / -26 / -19 % at 2 / 4 / 8 ms. By `В-263` that is a result at flat $.
- **Same money in another shape, at 4 ms and slower.** The gain at 4 ms is -130 $ without its ten best days.
- **What he loses:** live has 79 lots over 10 $, 1 174 of its 1 950 $ of plus; the take leaves none, the best lot goes 50 -> 9.5 $. The ratio 1.13 is over his «минимум 5 прибыль» and under his «1к1.5 или 1к2»; live has 1.53. Half the lot keeps 1.31 and a best lot of 30 $.
- The worst lot does not move (-17.4 $): the take helps the lots that flash our way first, not the ones that never do.

## 3. Flight

- **Not like for like at 8 ms.** Entry and exit both fly 8 ms, but the take stands 8 ms after the fill where one clock would give 16: the takes are flattered and still lose. Live's 567 $ is an approximation (moved lots keep their exits, no new lots); the engine on one clock has 524.
- **Break-even of the take against live: about 6 ms from the fill to a standing order** (model: a line between +98 at 4 and -87 at 8 ms; the entry stays at 4 ms). News and send together, so about 3 ms each way.
- **Break-even of the whole rule: none up to 40 ms on the seen sum** (engine, old clock: 1 000 / 575 / 385 / 241 / 235 $ at 4 / 8 / 12 / 20 / 40 ms). The band is above zero to 12 ms [101 .. 701] and covers it from 20 ms [-55 .. 555]. About a quarter of the money needs no race, three quarters are gone by 20 ms: 174 of 406 lots fill within 8 ms of the send and make 660 of 949 $.
- **Cheapest honest measurement without an order:** a small server in Tokyo, three days, about 20 blows of 4 % a day.
  1. Received less trade time of the raw trades in the 24 ms before each send: the feed's part, in the rush itself.
  2. The way to the exchange's door and back on a warm connection: the time request; with a key also Binance's [test order](https://developers.binance.com/docs/derivatives/usds-margined-futures/trade/rest-api/New-Order-Test), which by its page is not submitted to the matching engine.
  - Feed + half the way is a **floor**. It can refuse (over 8 ms: the spec's 4 ms row is not ours), it cannot confirm: the queue at the matching is seen only by a real order, and that needs his word. So do the server and the key.

## 4. The sells with no buy

- **A trade of its own, not an artefact of the arithmetic:** 350 sells a grid, +681 $ with what the lots left over make [443 .. 928], 3-day blocks [402 .. 987], October / November / December 370 / 118 / 193, +437 without its ten best coin-days.
- **All of it is the cover at the extreme.** Closed 4 ms after the sale it is -16 $: the sale itself has no edge. 122 sells covered by the entry make +1 062 $, 228 not covered -381.
- **It stands on the same milliseconds as live:** 81 of the 122 covers fill within 8 ms of the entry's send. At 8 ms the row falls to 297 $ against live's 567, its fall to 82 $. It doubles the bet on the flight and does not hedge it.
- **Against his words:** he asked to buy at the end of the stick; this shorts the bounce with a stop of its own, 77 stops a grid more. It is a separate hypothesis, not a repair of this one.
- Two places in the code, both to be counted by the verifier. `sim.rs:271`: when the short's stop has fired and the entry fills before the stop's order arrives, the entry is taken as the cover and the stop's order vanishes; in truth both trade (leans to the row). `sim.rs:230`: «back within a» also accepts a print of the send's own ms, the extreme itself included, so part of these sells go out with the entry order (no look-ahead, a wrong label).

## 5. What to try next (not a filter on the spent days)

1. **The floor of our flight** (section 3). Refused as a 4 ms strategy if the median floor in the rush is over 8 ms; the takes are out if fill news plus send is over 6 ms.
2. **A take the exchange itself holds until the fill:** no news, no flight of ours, no sell without a buy. Bybit's [order page](https://bybit-exchange.github.io/docs/v5/order/create-order) has a take profit sent with the entry, as a limit, for the filled quantity; when it becomes active is not stated in what I read. For Binance futures I did not find one (search only, not confirmed). The 2 ms row is the nearest count (+276 $, minuses -32 %). Refused if the documents rule it out, or if the smallest live orders show it active later than 6 ms after the fill.
3. **The 2.5 % take on live's clock, whole and half, as two rows of the frozen page,** read once on the days he opens. Refused if the minuses fall by less than 10 % or the $ stand more than 20 % under live. It costs no new look at the spent days.

## 6. Spec calibration

**a. Numbers against sources.** Equal: place 65 / 72 / 77 and 48 / 56 / 63; 191 / 163 / 130 / 105 %; 178 % at 8.2 against 191 % at 10.5 %; 85 [15; 162] and 377 [200; 571]; 184.5 stops, 72 over 5.5 $ (-595 $, 234 beyond the plan), 33 over 7.5 $, worst 17.4 $; 110 within 1 s (-514 $), 77 within 0.1 s (-341 $); 43 of 100 within 8 ms. Three sentences over them do not hold:
- «27.9 of 100 against 18.9» is the open half of the days, on prices, in a machine that is not live's. Two bullets lower live has 110 of 406 = 27 of 100. Without the label the page contradicts itself.
- «The plan holds at the mean» rests on 13 stops a grid that ended in plus (+44 $), which the spec itself calls luck of the flight. The 171.5 stops that lost cost 5.8 $ each.
- «No mark tells the flying stick» is too hard: all marks together sort the fast death at 0.61 (0.5 is chance), and the worst tenth holds 44 dead of 100 on every contract (24 on the fine step) where over 53 would pay.

**b. The expectation.** 55 % = 105 % x 500 / 954, so the lateness of the rush (x 0.81) is in it.
- If the 8 ms are the whole way, rush included, it is counted twice. Without it: 57 % by the rate of November - December (178 $ in 48 days), 72 - 84 % with the fit off: **about 70 %**.
- If the rush comes on top of 8 ms: 45 - 68 %, about 55 %. The factor 0.81 was read at 4 ms, not at 8.

| 79 new days (model; 3-day blocks drawn twice) | centre $ | two in three | 95 of 100 | under zero |
|---|---|---|---|---|
| 4 ms | 500 (100 %) | 280 - 730 | 80 - 1 000 | 1 in 100 |
| 8 ms, rush inside | 350 (70 %) | 170 - 530 | 10 - 750 | 2 in 100 |
| 8 ms, rush on top | 275 (55 %) | 100 - 450 | -60 - 660 | 6 in 100 |

**c. Against his words.**

| rule | his word | state |
|---|---|---|
| 60 s of quiet | «таймер мне совсем не нравится» | contradicts |
| 5 % fixed | «убрать фиксированные 5%» (`В-376`) | contradicts |
| the stop's cap of 5 % | «стоп 5% нигде не может быть» | contradicts; 3 lots a grid, -6 $; **missing in the amendment's list** |
| whole or not at all | «палки брались либо целиком, либо не брались» | not met: 23 of 100 fills (by the whole way 37) are outside the last third |
| second MACD, the order's life | none; he never asked for it | ours, not a contradiction: he prefers a MACD to a timer |
| exit 12/104/42 | the MACD exit is his, the periods ours | in practice a clock: 90 of 100 leave 5 - 16 s after the fill; he should hear it |

Also ours and not in the list: the window of 1 s, the limit exactly at the extreme, the floor of 0.3 % under the stop, bars of 0.25 s, the look back at the news of the fill.

**d. The risk.** 5 $ is the plan, not the price. One stop in four costs over 6.7 $, one in ten 10 $ and more, the worst 17.4 $. The 18.5 stops over 10 $ (20 separate cases over the four grids) make -225 $. The other side is as large: 184.5 stops cost 949 $ against a plan of 922. So the sum is honest and the single stop is not: **the spec must name both.** 20.5 of the 33 stops over 7.5 $ come within 0.1 s of the fill, faster than most orders of ours can matter. A smaller size would cut the tail and the $ alike.

## Texts to change

In `kb/task/TK-1125/exit-ahead.md`:
1. The bold line under «Answer» and the sentence after it → «**Partly. A sell sent before the fill cuts the minuses of the lots that fill by a third (-1 002 -> -665 $), but 228 sells a grid on orders that never fill bring them back (-534 $): -1 198 in all. A take of 2.5 % sent on the news of the fill, on live's own clock, cuts the minuses by a fifth (-1 002 -> -812 $) and costs 87 $ of 949 [-314 .. +121].**»
2. Table under «Answer», new row after «live» → «| take on live's clock (stands 8 ms after the fill), +2.5 % | 862 | 172 | -812 | 42 | 10.4 | 448 / 263 / 151 | 872 | 459 |»; to the names of the two other takes add → «(a faster clock than live's)».
3. «The minuses grow (…): the thing asked for does not happen.» → «The minuses of the whole row grow (-1 002 -> -1 198 $): the sells with no buy add 534. The fall stays 52 $.»
4. «A take sent after the fill does cut minuses (…), only while the flight is 2 - 4 ms.» → «A take after the fill cuts minuses on every clock: -681 / -743 / -812 $ when it stands 2 / 4 / 8 ms after the fill. It adds $ only when it stands within about 6 ms (model). The smaller fall (42 against 52 $) is the evening of 23.10: without it 42 against 41.»
5. Item 2, «The plus of the sell without a buy is the entry order covering it: a second trade, not an exit.» → «122 sells covered by the entry make +1 062 $, 228 not covered -381. 81 of the 122 covers fill within 8 ms of the send. A second trade on the same milliseconds, not an exit.»
6. Attack (d), last paragraph, add → «In this table the takes stand 8 ms after the fill, one clock would give 16: they are flattered and still lose. Live by the engine on one clock is 524 $ at 8 ms.»
7. Attack (f), add → «Live's 79 lots over 10 $ hold 1 174 of its 1 950 $ of plus; the take leaves none. Mean plus over mean minus 1.53 -> 1.13 on live's clock, 1.31 with half the lot.»
8. «Development paths», «Next» → the three items of section 5 of this record.

In `kb/task/TK-1125/spec-v8-draft.md`, the amendment of 26.12:
1. First bullet, «(dead within 1 s 27.9 of 100 against 18.9, H-573)» → «(open half of the days, on prices, at an equal number of fills: dead within 1 s 27.9 of 100 against 18.9, H-573; live on all days has 27)».
2. Second bullet: after «before the whole way is» → «, 60 s at most. So 23 to 37 of 100 fills are not in the last third». Last sentence → «The marks known at the send tell the flying stick only weakly (0.61, chance is 0.5): the worst tenth holds 44 dead of 100 on every contract, 24 on the fine step; over 53 would be needed.»
3. Third bullet → «**What a wrong one costs.** Planned 5 $ = 1 % of the deposit. The sum holds (184.5 stops a grid, 949 $ against 922 planned), the single stop does not: one in four costs over 6.7 $, one in ten 10 $ and more (2 %), the worst 17.4 $ (3.5 %). The 171.5 stops that lost cost 5.8 $ at the mean; 13 more ended in plus by luck of the flight. 72 cost more than 5.5 $, 234 $ beyond the plan. 110 stops come within 1 s of the fill (-514 $), 77 within 0.1 s (-341 $), and these hold 20.5 of the 33 over 7.5 $.»
4. Fifth bullet → «**To expect of 79 new days (model): at 4 ms about 100 % (two draws in three 56 - 146, 95 % 16 - 200). At 8 ms about 70 % if the 8 ms already hold the rush (34 - 106, 95 % 2 - 150), about 55 % if the rush comes on top (20 - 90, 95 % -12 - 132).**»
5. «Under check», the H-581 half → «read (H-581): a take of 2.5 % on live's clock cuts the minuses by a fifth (-1 002 -> -812 $) for -87 $ [-314 .. +121]; a sell sent before the fill opens shorts with no buy. Neither is in the rule.»
6. Last bullet → «**Against his words:** 60 s of quiet (rule 3), the fixed 5 % (rule 2), the cap of 5 % on the stop (rule 10; 3 lots a grid, -6 $). **Ours and synthetic, no word of his against them:** the second MACD for the order's life (rule 9), 0.01 % (rule 1), the window of 1 s (rule 2), 2 % (rule 4), the place exactly at the extreme (rule 7), a quarter and the floor of 0.3 % (rule 10), 12/104/42, in practice a clock of 5 - 16 s (rule 11).»

## Development

- **What works:** the flash our way after the fill is real volume (42 of 100 lots within 4 ms) and turns 35 to 58 losers a grid into plus, more the sooner the take stands.
- **Why it does not pay more:** the same take cuts live's long lots, and on live's clock it comes after most of the flash.
- **Next:** the three items of section 5; first the floor of the flight, it decides both the take and the expectation of the spec.
- **Alive beside them:** half the lot at +3 % on live's clock (913 $, minuses -885, ratio 1.35, best lot 31 $); the sold bounce as a hypothesis of its own once the flight is known.

## Not checked
- The take at 0 - 1 ms after the fill (what an exchange-held one would be). The takes and live at one flight for entry, news and exit other than 4 ms. The size of the two places in the code. The order of prints inside one ms.
- The 8 ms ranges use grid 0 alone on the old clock (526 $ against the engine's 524 on one clock).
- The new counts are cuts of rows already looked at (31 of H-581); only the half-lot takes are new, 3 shown and 1 more counted.

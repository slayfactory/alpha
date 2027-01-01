# TK-1129 critic: two cures for the queue made of orders that already lie inside the exchange (1.01.2027)

Read: `origin/t3/tk1129-stop-limit` @ 2234748ae (H-658, `stop-limit.md`, `xstop.rs`, `xtape.rs`) and `origin/t3/tk1129-queue-exact` @ 0090eb493 (`queue-exact.md` round 2, `xq.rs`).
Owner: «Ну в общем идеи чтобы хоть чут снизить очереди есть? Может виды заявок? Ищи что то» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «что угодно кроме можешь юзать как взлом системы но не просадку».

Recounts are from stored lots, dealt by the same `alpha-rows` on one 500 $ deposit; no engine pass, no tape pass. My control rows equal both pages (2 022 | 3 805 $; 439 | 583 | 618 $). Cells: fall % / $ unless named. All of it is a **model** in which **every** order waits 11 ms; that wait is one live trade, and calm is 0 - 2 ms.

## Verdicts

| item | verdict | the count behind it |
|---|---|---|
| 1. levels sent ahead (S2) | **holds in part**: at trigger-to-book 0 ms | exit 8 ms: 2 802 against 1 732 $, 1 000 against 577 $; at 2 ms the same fall buys as much with a larger ordinary order |
| 2. the stop on the exchange, limit | **holds** up to 6 ms in March - April, thin in October | 583 against 439 $, 334 against 243 $; 6 ms late 557 and 265 $ |
| 2. the stop on the exchange, market | **does not hold** outside March - April | October 278 against 243 $; 245 against 230 $ once no sale is priced above its stop level; 6 ms late 207 $ |

## Item 1

**The row to read is the 8 ms exit, not the headline's 4 ms:** the live stop waited 6 ms.

| 11 ms door, exit 8 ms | February - July | 1 October - 18 December |
|---|---|---|
| ordinary order | 7.8 / 1 732 | 5.9 / 577 |
| ordinary order made larger (500 $ cap), near S2's fall | x1.65: 10.2 / 2 362 | x1.5: 9.5 / 633 |
| S2, trigger to book 0 ms | 10.7 / 2 802 | 9.8 / 1 000 |
| S2, 2 ms | 10.2 / 2 127 | 11.2 / 687 |
| S2, 2 ms, sent 1.9 points ahead | 10.0 / 2 102 | 10.4 / 996 |
| S2, 11 ms | 11.8 / 1 295 | 7.8 / 655 |

- **Equal fall keeps the gain at 0 ms:** about +440 and +370 $. At a 4 ms exit: 3 805 $ at 8.0 % against 2 511 $ at 8.9 % (x1.5); October - December 1 253 $ at 9.4 % against 928 $ at 5.6 % (x1.65), where the larger order never reaches S2's fall.
- **Where the money is:** on sticks both forms fill, S2 makes LESS (1 362 against 1 961 $ on 846 sticks; 527 against 758 $ on 264). All the gain is sticks the ordinary order misses: 626 sticks, 2 371 $, and 242 sticks, 905 $. A dollar put in earns no more (6.8 against 7.5 $ per 1 000 $; 7.5 against 9.0). These sums are before the deposit.
- **In which ms it dies.** Of the conditional lots' $ (4 ms exit, February - July) 43 % fill in the first ms after the trigger, 71 % within 3 ms. The gain before the deposit, exit 8 ms: +1 595 $ at 0, +775 at 2, -276 at 11; placed between by the lots' waiting (a guess, not a count): about +990 at 1 ms, +40 at 4 ms. October - December: +627, +249, +232.
- **The alive time is the open hole.** Every S2 row takes a sent order as alive 7 ms after its print, at the 11 ms door too. In calm the exchange stamps it at 3 - 9 ms and it acts from 4 - 11 ms (`mechanics.md`); in a rush nobody knows. **Not counted: S2 with `AHEAD_ALIVE` 11 and 15.** It decides the entry code and is one constant.
- **500 $ a stick is not kept by anything a robot can do.** In 30 % of the sticks (1 764 of 5 888 over four grids) two or more levels fill; in 904 of them within one ms. The count cuts the second lot to fit in 92 % of them, and gives the whole size to the deeper, better price.

| exit 8 ms, 0 ms to the book | February - July | October - 18 December | worst stick, $ |
|---|---|---|---|
| as counted | 10.7 / 2 802 | 9.8 / 1 000 | -41 |
| the shallower level first, cut to 500 $ | 10.7 / 2 747 | 9.8 / 1 008 | -41 |
| each order whole (middle 674 $, most 972 $ in a stick) | 9.3 / 2 952 | 9.8 / 1 067 | -60 |
| only the first lot of a stick | 8.6 / 2 215 | 8.8 / 831 | -32 |

  The ordinary order's worst is -25 | -30 $. The money does not rest on the cut; the exposure does.
- **Look-ahead, small for the fills.** A fill needs a print through the level, and that print is itself the 5 % blow; so falls of 4 - 5 % add orders, not lots (a band of 4.95 - 5.0 % and falls slower than 1 s are left). Their orders are **not counted**. The reference is the price 1 s before the 5 % print, unknown at the 4 % print: it shifts the levels' places, not their order.
- **The fill model is fair.** The trigger's own ms never fills, a print strictly past our price and a taker on our side are asked for. In 108 of 3 012 single lots the takers set the size. One flaw: two lots of a stick count the same takers; its $ are not counted.
- **The cells do not make it.** At 0 ms and an 11 ms door the four g / cancel cells lie within 1 % (3 767 - 3 805 $, exit 4 ms); all four pass the ordinary order in both periods at 0 and at 2 ms. At 11 ms none does in February - July.
- **Concentration (exit 8 ms, before the deposit).** February - July: the gain without its five best coins 974 of 1 595 $, 116 days up and 56 down. October - December: BTWUSDT alone is 212 of 627 $, without five coins 231 $, 57 coins up and 55 down: thin.

## Item 2

With "no sale better than its own stop level" put on both sides, our own sale included (one deposit):

| | March - April as on the page | with the cap | October as on the page | with the cap |
|---|---|---|---|---|
| our own sale, 8 ms | 439 | 381 | 243 | 230 |
| limit, stands from send + 4 | 583 | 536 | 334 | 305 |
| limit, from send + 11 | 608 | 567 | 341 | 318 |
| limit, 6 ms late | 557 | 511 | 265 | 250 |
| market, from send + 4 | 618 | 521 | 278 | 245 |
| market, from send + 11 | 503 | 424 | 244 | 226 |
| market, 6 ms late | 463 | 396 | 207 | 200 |

- **The sale's price of a market stop.** 139 of 518 stopped lots (March - April) and 56 of 256 (October) are sold ABOVE the level whose print fired them: the stored book is older than the fall. Lot by lot that is 46 of the 102 $ gained in March - April and 21 of 24 $ in October. My early word «mostly» was right for October only.
- **The limit does not lean on it:** +95 -> +91 $ and +30 -> +28 $ lot by lot; better on 31 orders and worse on 4, then 10 and 4. Five orders carry 49 of the 95 $ and 28 of the 30 $: **October rests on ten orders**, a direction, not a size.
- **In which ms it dies:** limit 6 ms late keeps +62 $ of +95 in March - April and +2 of +30 in October; at 8 ms it is our own sale by construction. The market stop is gone at 6 ms in both periods, lot by lot (+7 and -29 $).
- **The level touched before the entry arrives** takes the stop away in 220 of 1 849 lots and 156 of 780. The count is right: those lots keep our own sale. A stop that stands only from the arrival pays more in both periods (608 against 583, 341 against 334 $). A touch after the arrival passes our price first, so it is not a hole.
- **Not in the count:** a stop that fires on a part-filled entry, after which the rest fills bare. Worst lot: our sale -27.2 | -20.6, limit -25.3 | -12.0, market -25.0 | -11.6 $.
- «2 % back stays best» holds on the four months read (637 against 412, 356, 144 $; October 243 against 122, 217, 200 $). May - September, November, December are not counted.

**Choice: limit**, with our own sale at market 100 ms later as today, and the 10 % `closePosition` stop kept as the spare.

## Item 3: what may be said, what the dummies must show, what the code must do

**What I believe.** Entry: about +440 | +370 $ at an equal fall, only at 0 - 1 ms. Stop, limit: about +95 to +185 $ on March - April and +30 to +100 $ on October, the same fall.

**Words for the owner** (each with «модель»):
- Entry: `Модель, если бы каждая заявка ждала 11 мс: заявки, заранее лежащие на бирже, дают 2 802 против 1 732 $ (февраль - июль) и 1 000 против 577 $ (октябрь - 18 декабря). Просадка больше: 10,7 против 7,8 % и 9,8 против 5,9 %. Всё держится на том, что биржа ставит сработавшую заявку в стакан за 0 - 1 мс; при 2 мс выигрыша почти нет.`
- Stop: `Модель, те же 11 мс: стоп лимиткой на бирже даёт 583 против 439 $ (март - апрель) и 334 против 243 $ (октябрь), просадка та же. Октябрьский выигрыш держится на десяти сделках.`
- Not to be said: 3 805 | 1 253 $ without «выход 4 мс», and the market stop's 618 $.

**The dummies, in a rush, not in calm:**

| what is measured | go | no |
|---|---|---|
| entry: trigger's print to our limit in the book | 0 - 1 ms | 2 ms and more |
| entry: our send to the order standing | 7 ms and less | 11 ms: first the rerun with `AHEAD_ALIVE` 11 |
| stop: trigger's print to our limit in the book | under 6 ms | 8 ms = today's sale |

**What the live code must do differently from the count**
1. Entry: freeze the reference at the first send; the count knows the stick's own, the robot has a rolling one.
2. Entry: split 500 $ over the standing levels or keep one alive. A cut after the fill comes too late in half of the cases.
3. Entry: count the orders sent on falls of 4 - 5 % against 300 in 10 s; ask again on `-2021`; no ordinary send while a reached level stands.
4. Entry and stop together: a stop sent beside a level that still waits lies about a quarter of the depth under it (1.25 % at 5 %). A fall that runs through both fires the stop on no position and it is gone. Send it at the trigger's news, not with the level; the lot is bare until it stands.
5. Stop: hear `REJECTED` and keep our own sale; send the stop again at the fill's news if none stands.
6. Stop: when it fires, cancel what is left of the entry; 100 ms later cancel the limit and sell at market.

## Development

- **Send 1.9 points ahead instead of 1.** At 2 ms and a 4 ms exit it gives 2 906 against 2 682 $ (fall 9.6 against 11.2 %) and 1 326 against 1 067 $ (8.5 against 8.7 %); at an 8 ms exit 2 102 against 2 127 and 996 against 687 $. It also leaves more ms to become alive. It was seen after the look, so October - December is no longer blind for it.
- **Stop first, entry second.** The exchange's stop shortens the exit, and S2 gains most from that: 2 802 -> 3 805 $ from 8 to 4 ms. S2 with the limit stop is not counted; it is the next row.
- **One level at a time** (first lot only) is the simple robot: 2 215 | 831 $ at 8.6 | 8.8 % against 2 021 | 614 $ of a x1.25 ordinary order at 9.0 | 8.3 %. Little in spring, more in autumn, the smallest worst stick.
- **Levels first, the ordinary order after 11 ms** (I dealt it): 2 652 | 821 $ at 10.3 | 9.2 %: no better than S2.
- **Finer levels near the bounce** (every 0.25 %) against the loss on shared sticks (1 362 against 1 961 $): not counted.
- **Outsider that stays:** the market stop, if the dummy shows a sale at or above the trigger's print on a thin book.

## Lines

- Scope vs owner words: items 1 - 3 of the brief only; he asked to search for order kinds, and both cures are that.
- Speed first: no engine or tape pass; 30 stored tables recounted, `alpha-rows` two or three at a time, about 5 minutes in all.
- Drop basis: 7 conditions, 1 checked as detectors, 0 only label, 6 reject, all ours or the spec's: BABYUSDT's print of 5 June (one fill); lots under 5 $ (not counted); the 500 $ cut (1 620 of 1 764 sticks cut, lots left out not counted); the order's life (not counted); falls under 5 % (not counted); LYNUSDT out of the list (not counted). Checked on the tape: the touched stop (220 of 1 849, 156 of 780), which removes no lot.
- False positive: S2 at 0 ms, exit 8 ms: last quarter 20 % of the $, best month (August) 16 %, top-10 sticks 6 %; but BTWUSDT is 34 % of the October - December gain, and five orders are 93 % of the limit stop's October gain.
- False negative: 1.9 points ahead at 2 ms has the smaller fall in all four comparisons and +309 | +259 $ in October - December (exit 8 | 4 ms), -25 | +224 $ in February - July; first lot only loses 587 | 169 $ for a fall lower by 2.1 | 1.0 points and a worst stick of -32 against -41 $.
- Cell: item 1 true+ at 0 ms, false+ if the 4 ms exit or a 2 ms trigger is hidden; limit stop true+ in March - April, size open in October; market stop false+ in October.

How: `tk1129-critic-2027-01-01-orders-inside.py.txt` beside this record (analysis only, over stored tables).

# TK-1125 verifier: the launch page (`t3/tk1125-launch` @ 3ed1abf1bf525e209bc862c3c20f63498be1964e) - RETURN

Object: `kb/task/TK-1125/launch.md` (111 lines) and one card line, diff against origin/master e2df5d64b. Text only, no engine line.

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод»

Scope vs owner words: «думать над запуском в прод» - one page of facts for that talk is the right size; the page leaves out what he needs first: the unseen days, the total of the losses, the look-ahead answer.
Speed first: n/a - reading; four counts over stored files on srv, seconds each, no engine run, no lock.

Most of the page holds. It returns for four facts that change a decision (M1 - M4) and three that are missing (M5 - M7). All are texts.

## Must: the words to write

**M1. §6, the machine in AWS Tokyo.** He has said it is closed to him: «у меня нет авс», «я заблокирован там» (`В-378`). The page asks for it with a price, as if new. Replace the two machine rows by:
- «machine beside the exchange: the exchange stands in AWS Tokyo, and AWS is closed to the owner («я заблокирован там», `В-378`). Another way in (a host or reseller with machines in that region) is **not looked for yet**, no price».
- «Google Cloud Tokyo, the owner has it; the probe was agreed in `В-378`, put off by `В-383`: ~0.125 $/h, ~9 $ for 72 h. Known from there: the last print of our send's ms is heard 3.3 ms late at the middle, 4.0 at 75 of 100, 7.2 at 90 (autumn, 106 sends); 3.7 / 4.6 / 6.0 (February - July, 358 sends) (`feed-lateness.md`). What Google adds over a place in AWS is **not counted**: at most the 2.6 ms after the exchange's own stamp, in which its sending, the road and the recorder are not parted. The order's way from there: not measured».

**M2. §6 row 1 is out of date.** `В-394` amends `В-383`: the live matters come back after this round. Write: «word to go live: the talk is open again (`В-394`); no live order, purchase or sign-up without the owner's word».

**M3. §1, «Coins: every USDT-M coin contract at once».** `LYNUSDT` is out of every list by his order: «лин не может быть в выборке. это неторгуемо» (`В-356`, spec 0.2). The word LYNUSDT is nowhere on the page; a robot built from it trades the coin. Add to the line: «except `LYNUSDT` (`В-356`)».

**M4. §5 (a), the delay mark is twice too strict or twice too loose, by how it is read.** The page: «Order's way (unsigned round trip): half < 1.5 ms and one in ten < 3». The critic's marks (`true-to-life.md` §6) are for the way = **half** of the round trip. Write: «Order's way = half of an unsigned round trip (a lower edge): the median under 1.5 ms and one in ten over 3 at most | stops: the median over 3 ms or one in ten over 8».

**M5. The unseen days are absent.** The page rests on seen days only and says so, but the one reading of 61 unseen days exists (`docs/research/reviews/tk1125-critic-2026-12-27-aug-sep-reading.md`, on master). Add above §4: «August - September, read once: version 4 with a third +1 340 $, fall 35 $ (7 %), risk / reward 1.72; version 1 +603 / 106 $ / 1.47. As in life +1 182 / 34 / 1.67. **The fall to plan with is about 107 $ (21 %):** one still-coin long (ROBOUSDT, 4 September) loses 57.5 $, 64 by the book, and was left out only because the deposit was busy. Before the stop's repair».
And in §5: «that one lot is 11 - 13 % of 500 $: at full size it alone crosses the 7.2 % line of a sound robot».

**M6. §4 gives rows that «do not add up» and no total.** The total is counted (`true-to-life.md` A.3, the refusal rule of H-621, before the stop's repair). Add: «All at once: as in life **3 781 | 1 162 $** (fall 11 | 12 % of 500 $), worst sensible **1 857 | 627 $** (14 | 18 %), of the engine's 4 396 | 1 339. 59 | 66 % of version 4's $ is filled in the first 4 ms after the arrival».

**M7. §2, his first question.** He has asked it already: «а нет тут нигде никакого заглядывания в будущее?» «Walks a slice of the file ahead of the print» reads as a yes. Add under the table: «**Not look-ahead: a way of walking the file.** The code computes the end of the wave from later bars, but uses it only once the print in hand is past that end (`blow.rs`, `Life::over`). A second engine without that shortcut makes the same trades on 99 % of the sticks and decides the same on cut tapes (134 023 and 62 876 decisions, 0 differ); the stored engine itself was not run on a cut tape. What the $ do use afterwards: the size is cut to what printed in the second after the fill, the 1 s is judged at the fill, the deposit is dealt in the order of fills (`spec-v9.md`, «Known only afterwards»)».

## The 252 of 300 (§3)

Arithmetic right, meaning wrong: it gives four orders to every send, and only 48 of 100 sends fill in February - July, 45 in October - December. Counted from the same files (cell 6101, grid 0, moments of send, fill and exit; busiest 10 s = 4 December 22:47 UTC):

| October - December, most in 10 s / 1 min | entries | new orders | with cancels |
|---|---|---|---|
| every contract (the page's set) | 63 / 155 | **129 / 336** | 178 / 446 |
| list both sides + every long off the list (still an upper edge for version 4) | 32 / - | **78 / 195** | 109 / 263 |
| list only | 12 / - | 34 / 38 | 48 / 56 |

February - July, every contract: 32 / 58 new, 43 / 82 with cancels. New orders = a send and its refused ones, a take for a filled list lot, a market order at each exit, a limit before it at each stop. «List» here is by the decimals of the prices, not the 80 % rule: near, not exact.

Write in place of the last table row: «all new orders, counted: 32 / 58 | **129 / 336** (every contract); version 4's own coins at most 27 / 41 | **78 / 195**. If every send had four: 64 / 120 | 252 / 620».

- **Cancels are answered by the page's own source.** In `rest_api/api/trade_api.py` a new order and a modify carry «1 on 10s order rate limit», a cancel carries only «Weight(IP): 1». Write: «by the connector's text a cancel does not count against the orders (IP weight 1); the header of one cancel confirms».
- The page cites `true-to-life.md:142` for the limits and is silent that the same line has «2 | 1 windows over 300» for all contracts with cancels. I do not get it: at most 282, with a limit and a market order at every exit. Say so in a word.

## Nice: smaller texts

1. §1: the bar grid is missing. The $ are the mean of four starts of the 0.25-s bar (125, 187, 0, 62 ms, spec 0.4): «the robot is given one».
2. §1 row 1, a start or a new coin: «after a start 1 040 s of prints and 240 closed minutes a coin come from the exchange's history, or the coin waits 17 minutes (still coins 4 hours)». It belongs in §2 «state after a restart» too.
3. §1 row 3: «no book, or a stop over 10 % from the best price: full size» (spec 8.3). A lost depth feed therefore sends full orders: say what the robot does then. «Deposit free» and «one a price, 10 a side» are judged in the backtest at the **fill**, not before the send (7.2, 13.1).
4. §1 row 4: not «the same order» but «a new order at the latest extreme; with no bounce since, at the next ms that shows one; only while the life lasts» (6.5).
5. §1 row 8: add «first the histogram must cross into our favour after the fill» (11.2).
6. §2 «take as is (one value at a time)»: not the price step. `blowlist.rs:198` takes a whole day's prints, and on a coin's first day the backtest uses that same day, which is a look at later data (spec: «a few lots»). Write: «price step: once a day over D-1; a coin with no D-1 is not traded, or gets a rule».
7. §3 smallest order: «closing orders exempt» is for **reduce-only** orders (the title of the linked thread), and the row above says reduce-only cannot be sent in hedge mode. So «not known in hedge mode». It decides step (b): the take is a third, so an entry under 15 $ gives a take under 5 $. Lots under 15 $ today: 8 | 13 a grid.
8. §3: «3 505» and «1 478» are the fills of cell 6101 on **every contract**, not version 4's lots (1 490 | 485 a grid). On the list the two sides are open at once for 19 - 21 of 1 708 and 4 - 5 of 674: hedge mode stands. The 5 $ row's source is `true-to-life.md:141`, not 139.
9. §3 margin: the top leverage of our small coins is not known (brackets by contract). At 10x the page's 8 500 $ hold 850 $, more than the deposit. On version 4's own coins at most 7 | 11 orders rest at once, not 8 | 16.
10. §3 «shares the order count with REST»: the linked file gives only the IP weight 0. Mark it as not shown there.
11. §4: funding is missing: none in the backtest; 4.75 | 1 lots a grid stand over a mark, 11 | 4 $ at a rate of 1 % (`true-to-life.md:140`).
12. §4 row 1: the ruler after the repair exists (`post-only.md`): 4 ms 4 608 | 1 477, 8 ms 2 802 | 830, so 8 ms costs **-1 806 | -647** (fall 10.1 -> 17.6 | 9.5 -> 8.1 %). 2, 3 and 6 ms: old ruler only.
13. §4 row 4: «over 4 ms in 17 of 100» is «at 5 ms and later». Over 4 ms: about 25 of 100 in the three days, 37 in the nine days of November.
14. §2 `aggTrade`: add «30 s of measurement»; the lateness is between the exchange's own two stamps, so it is not the road to srv.

## What holds

- §1: the other steps, their clocks and what is cancelled, against spec 1 - 13. There is no separate wait after a stop in version 4; the 60 s of quiet is in row 1.
- §2: every named function stands at its line; line counts equal (3 669 for 3 670). `f64` and «research pass» as written. No «take as is» part but the price step reads later data.
- §3: `aggTrade` «Update Speed: 100ms»; diff depth 250 / 500 / 100 ms; `reduceOnly` «Cannot be sent in Hedge Mode»; `countdownCancelAll` weight 10, 30 s / 120 s, about 10 ms, orders only; `order.place` IP weight 0. 300 in 10 s and 1 200 a minute by the search extract of the same FAQ. No futures documentation of raw `@trade` found by me either; the files of `feed-lateness.md` hold that stream up to 1 December.
- §3 counts repeated on four grids: sends 7 291 - 7 307 | 3 306 - 3 315, 16 / 30 | 63 / 155, resting 8 | 16, both sides 31 - 36 | 21 - 24, under 5 $ 4 | 2.
- §4: every $ equals its page. That the rows stand before the repair is said once, over the table: enough.
- §5: the two-number line, 16 of 50, 44 of 100, one in 20 within 300 lots, 67 / 212 / 166 equal the critic of H-635; a 70 % queue in ten days «about half the time» = 30 % by 50 lots, 81 by 100. What has no count is marked so.
- §6: 500 $ is `В-364`.

## Not checked

- Binance's own pages (they refuse this machine): 200 resting a contract, -5022 in no stream, 20x in the first 30 days. The machine prices.
- The take, the limit at the stop and the entry together against the position's size in hedge mode: may the closing orders add up to more than the position? Not on the page; needs one own order.
- CI of the head: GC and Quality still running when this was written; the diff holds no code. `kb.py check`: 0 errors.

## Delta: 3448f039d78e37e8078546f07c82e7ad739b1274 - LAND

M1 - M7, the order count and the fourteen small texts are in, in their sense. Beside the page the diff against master 1cf2a4d92 holds only the card line and this record. GC and Quality green on the head.

**The new first step.** Both days are seen ones and the busiest of their ranges: 155 sends, 82 filled; 434 and 229, equal by my count (the median day of February - July is 32 by mine, 33 on the page). No sentence there changes the owner's decision, but the comparison as written would call sound code faulty, or miss a fault. For the core's brief, before any code:

1. **Exits are not in cell 6101.** That cell has one clock: a stop can leave before the news of the fill. Compare sends, fills and cancels with 6101; exits with **7101** (`new4/sn/`, after `book stop-news`), and the take and the stop's limit with the reader's lots (`looks/src/assembly`).
2. **9.5 of the spec is the rule before the repair.** The code now also asks the price the lot is charged (`read.rs:420`, `limit_sale`). Write «9.5 as repaired in `post-only.md`» and compare with lots of the repaired reader.
3. **The whole ms is missing from the allowed differences, and it touches every send.** The engine stamps the send with the bounce's own ms T; a core fed one print at a time knows that ms is over only at the next print or at T + 1. Write: «the core stamps the send T; how long it had to wait is written apart».
4. **The simulator must not say «stopped».** The stop is the robot's own (9.3, nothing rests at the exchange). The simulator says only «refused», «filled», «cancelled»; else the stop rule is not tested.
5. **Cancel reason «extreme» does not exist in version 4.** A later extreme never takes an order away (5.3); it fills it. Reasons: 1 s, wave.
6. More allowed differences, else each is «a fault»: the step of an order is that of the day the engine's window starts (1.5); four still lots differ by minute bars against prints (R3), so give the core the same bars; an exit without a book is priced from the gaps of the whole run (11.4), so give the simulator the same table.

**Line 1 of the five** is a shade too flat for his question. Write: «The engine's decisions do not look into the future (a second engine on cut tapes, 0 differences; the stored one was not cut); three things in the $ are known only afterwards (§2)».

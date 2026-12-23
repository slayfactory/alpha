# TK-1125: the live spec, v8 (23.12.2026, after the owner's «перепроверяй спеку»)

The critic's 12 texts are in (`docs/research/reviews/tk1125-critic-2026-12-23-spec-v8.md`).

What changed against `spec-v7-draft.md` and what is weak. The rule itself is cell 1504, not one key moved (the honest look `new-days-freeze.md` is frozen on it). Read against the code (`run.rs`, `blow.rs`, `riskexit.rs`), the re-check map (PS-1508), PS-1511 - PS-1518. Seen days 1 Oct - 18 Dec 2026, one 500 $ deposit, no verdict.

**The trade.** A coin's price is 5 % or more away from its last print of a second before and comes back 2 %. At the end of that millisecond one post-only limit is sent to the extreme, against the move. It is filled only by a print beyond it. Out by a stop a quarter of the blow away or when the MACD colour breaks.

**The book now: contracts whose price step of the day before is under 0.01 % of the price** (every USDT crypto contract, LYNUSDT out). 1 000.70 $ = 200 %, drawdown 10 %, Sharpe 10.4, 406 trades, won 57 %, plus over minus 1.53, worst trade -3.5 %, МПП +2.09 R, МПУ -0.87 R (1 R = 1 % of the deposit), Oct / Nov / Dec 123 / 55 / 22 %, long / short 109 / 91 %. Every contract beside: 267 %, drawdown 31 %. A fair reader expects about 100 % of 79 new days (model).

| # | rule | v7 said | now | state |
|---|---|---|---|---|
| 1 | coins | «Список» | **stale: the list is out.** Price step of the day before under 0.01 %; inside it listed coins +0.57 R, others +0.49 | found on these days; carries by PS-1508 3a, waits for new days |
| 2 | blow 5 % in 1 s: a print 5 % or more away from the last print at or before 1 s ago. In a coin that was silent that print is older: 18 of 413 lots by more than one more second | no step at 5 % | on every contract 3 % is worse (77 % with a drawdown of 139 %); on the book 3 / 4 / 6 % the same at equal risk | the rule carries, the number 5 is not shown |
| 3 | one blow in 60 s | never counted | 300 s -8 R [-24..6]; 15 s +38 R, one coin | a timer, **synthetic**. Its replacement was counted the same evening (S1 PS-1521, S2 PS-1524): no gain at an equal drawdown, under 1504 without IRYSUSDT. The 60 s stay and are called a timer |
| 4 | bounce 2 % | not told apart | 1 % -1 R, 3 % -50 R (at equal risk not told apart) | not decided |
| 5 | end of the millisecond | keep | - | measurement |
| 6 | 4 ms in, 4 ms out | 2 and 8 beside | 2 / 4 / 5 / 8 / 20 ms = 304 / 200 / 174 / 115 / 48 %. If the rush blows still come at 8 ms, 2 ms gives 211 % (1 056 $, +56 [-391 .. +533] over 4 ms): the gain is gone. The exit's delay alone moves little (8 ms: 198 %) | **weak place 1** |
| 7 | limit exactly at the extreme | offsets not counted | 0.1 % beyond -20 R [-45..3], 0.1 % nearer +12 % of the deposit [-9..33]; on every contract beyond is worse. The extreme is the one known at the send; an order in the book is not moved to a newer one. If the price is beyond it at the arrival the exchange refuses, we learn it 4 ms later and send again if the bounce stands: 50 lots, 39 of 212 R | not decided on the book |
| 8 | fill by a print beyond | keep | 71 % of the R is filled within 4 ms of the arrival. A real move: in 127 of these 184 lots the side we sell to came back 1 % or more too, the other 57 earn +0.70 R. The whole lot fills in one ms; its size is cut to what trades at our price in the next second (`fc=100`, reads ahead, 2.9 % of lots). In 64 lots less than our size printed beyond in that ms: 20 R | fact of the model |
| 9 | life of the order, MACD 6/52/21 | synthetic | the exit's own MACD does the same on the book (-3 R [-24..29]), worse on every contract | may go after the honest look, if the row P13 is not under the base there; on the seen days it brings no money and is not moved |
| 10 | stop a quarter of the blow | chosen on these days | 0.25 / 0.35 / 0.5 the same at equal risk; narrower is worse at the worst price; no hole behind the stop at 4 ms (PS-1512). Held between 0.3 and 5 %. The robot sends it, it does not rest at the exchange. The exchange bounds a market order by the mark price (15 % for most of these coins): 6 stops a grid would be beyond it if the mark has not moved; not modelled | **weak place 2** |
| 11 | exit by MACD 12/104/42 | chosen on the ladder | carries: a stop or a target instead -61 / -64 R; his 2/39/15 -86 R | the periods are a fit in part |
| 12 | 5 $ at the stop, fees included | keep | The limit of 500 $ never acts: the largest lot is 385 $ | his |
| 13 | price of the exit | worst reading 830 $ of every contract | the book: 160 % at the worst of three prices, drawdown 11 % | keep, a floor |
| 14 | fees 0.014 / 0.035 % | his | - | his (В-269) |

`mt=2` (two price steps of slip) moves the model's price alone, not the money above: that is our side's print through the book. v7 did not say it. Also acting and not in the table: closed bars of 0.25 s (`mi=0`, `mw=250`; the four grids differ only in where a bar begins, `mo`); the MACD break closes a lot in plus and in minus, there is no target (`rx=b`, `mx=1`); an order that would take is refused (`bx=2`). The ladder's coin selector is off.

## The weak places, in the order of money
1. **4 ms in a rush is not a fact.** 301 of 3 331 blows (1 000 prints and more in 24 ms) hold 665 of the 1 000 $. The recorder's feed was late by 1.15 ms at the median at 1 000 - 2 500 prints (8 blows) and by 3.65 over that (6 blows; 5 more unreadable). With that lateness 812 $ [408..1 306], 162 %; with 8 ms in all of them 134 %; with no fill in them 67 %. The way of our order in the rush is not measured. **Test 0:** smallest post-only orders on every live blow until 30 arrivals in the rush, about 8 days, at most about 14 $ of loss (model); it reads the arrival, the refusals (model 6.3 %) and the share of the model's fills that are real (model 100 %).
2. **The stop knows of the fill at once.** It is watched from the fill's own print: in 625 of 2 724 stop lots (23 %) the trigger comes within 4 ms of the fill, before the exchange's own message could reach the robot. A robot that infers the fill from the tape (a print beyond its price) can do it, with a reduce-only order that is refused if the fill did not happen. Waiting for the message costs 48 - 59 $ of the 1 000 (5 - 6 %); a message of 10 ms about 80. A wrong inference costs a refused message, unless an opposite lot of the same coin is open (3.75 pairs a grid): then no stop by inference.
3. **The step, the stop, the exit's periods and the bounce were chosen on these 79 days.** The fit is 17 - 29 % of the sum (model).
4. **Post-only in the rush.** The refusal by the exchange, its own delay and our place in the queue are model.

## What goes, what stays (proposal, nothing is run or moved)
- Out of the spec: «Список» (rule 1). The second MACD (rule 9) may go after the honest look, if the row P13 is not under the base there.
- Not to be moved on these days any more: 2, 4, 7, 10 - every further choice here is fit.
- Beside the headline from now on: 812 $ (lateness as measured) and 670 $ (8 ms in the rush).

# TK-1125: the live spec, v8 draft (23.12.2026, after the owner's «перепроверяй спеку»)

What changed against `spec-v7-draft.md` and what is weak. The rule itself is cell 1504, not one key moved (the honest look `new-days-freeze.md` is frozen on it). Read against the code (`run.rs`, `blow.rs`, `riskexit.rs`), the re-check map (PS-1508), PS-1511 - PS-1518. Seen days 1 Oct - 18 Dec 2026, one 500 $ deposit, no verdict.

**The trade.** A coin moves 5 % within a second and comes back 2 %. At the end of that millisecond one post-only limit is sent to the extreme, against the move. It is filled only by a print beyond it. Out by a stop a quarter of the blow away or when the MACD colour breaks.

**The book now: contracts whose price step of the day before is under 0.01 % of the price** (every USDT crypto contract, LYNUSDT out). 1 000.70 $ = 200 %, drawdown 10 %, Sharpe 10.4, 406 trades, won 57 %, plus over minus 1.53, worst trade -3.5 %, МПП +2.09 R, МПУ -0.87 R (1 R = 1 % of the deposit), Oct / Nov / Dec 123 / 55 / 22 %, long / short 109 / 91 %. Every contract beside: 267 %, drawdown 31 %. A fair reader expects about 100 % of 79 new days (model).

| # | rule | v7 said | now | state |
|---|---|---|---|---|
| 1 | coins | «Список» | **stale: the list is out.** Price step of the day before under 0.01 %; inside it listed coins +0.57 R, others +0.49 | found on these days; carries by PS-1508 3a, waits for new days |
| 2 | blow 5 % in 1 s | no step at 5 % | on every contract 3 % is worse (77 % with a drawdown of 139 %); on the book 3 / 4 / 6 % the same at equal risk | the rule carries, the number 5 is not shown |
| 3 | one blow in 60 s | never counted | 300 s -8 R [-24..6]; 15 s +38 R, one coin | a clock, not decided, **synthetic** |
| 4 | bounce 2 % | not told apart | 1 % -1 R, 3 % -50 R (at equal risk not told apart) | not decided |
| 5 | end of the millisecond | keep | - | measurement |
| 6 | 4 ms in, 4 ms out | 2 and 8 beside | 2 / 4 / 5 / 8 / 20 ms = 304 / 200 / 174 / 115 / 48 %; the exit's delay alone moves little (8 ms: 198 %) | **weak place 1** |
| 7 | limit exactly at the extreme | offsets not counted | 0.1 % beyond -20 R [-45..3], 0.1 % nearer +12 % of the deposit [-9..33]; on every contract beyond is worse | not decided on the book |
| 8 | fill by a print beyond | keep | 71 % of the R is filled within 4 ms of the arrival | fact of the model |
| 9 | life of the order, MACD 6/52/21 | synthetic | the exit's own MACD does the same on the book (-3 R [-24..29]), worse on every contract | **can go: one MACD instead of two**; the frozen page keeps it, P13 is a row there |
| 10 | stop a quarter of the blow | chosen on these days | 0.25 / 0.35 / 0.5 the same at equal risk; narrower is worse at the worst price; no hole behind the stop at 4 ms (PS-1512) | **weak place 2** |
| 11 | exit by MACD 12/104/42 | chosen on the ladder | carries: a stop or a target instead -61 / -64 R; his 2/39/15 -86 R | the periods are a fit in part |
| 12 | 5 $ at the stop, at most 500 $ | keep | - | his |
| 13 | price of the exit | worst reading 830 $ of every contract | the book: 160 % at the worst of three prices, drawdown 11 % | keep, a floor |
| 14 | fees 0.014 / 0.035 % | his | - | his (В-269) |

`mt=2` (two price steps of slip) moves the model's price alone, not the money above: that is our side's print through the book. v7 did not say it.

## The weak places, in the order of money
1. **4 ms in a rush is not a fact.** 301 of 3 331 blows (1 000 prints and more in 24 ms) hold 665 of the 1 000 $. The recorder's feed was 3.5 ms late there at the median. With 8 ms in those blows alone: 134 % instead of 200 %; with no fill at all in them 67 %. Only real orders tell (Test 0).
2. **The stop knows of the fill at once.** It is watched from the fill's own print: in 625 of 2 724 stop lots (23 %) the trigger comes within 4 ms of the fill, before the exchange's own message could reach the robot. A robot that infers the fill from the tape (a print beyond its price) can do it, with a reduce-only order that is refused if the fill did not happen. The price of waiting for the message is being counted (verifier of PS-1518, item 5).
3. **The step, the stop, the exit's periods and the bounce were chosen on these 79 days.** The fit is 17 - 29 % of the sum (model).
4. **Post-only in the rush.** The refusal by the exchange, its own delay and our place in the queue are model.

## What goes, what stays (proposal, nothing is run or moved)
- Out of the spec: «Список» (rule 1). Named as able to go: the second MACD (rule 9).
- Not to be moved on these days any more: 2, 4, 7, 10 - every further choice here is fit.
- Beside the headline from now on: the row «8 ms in the rush».

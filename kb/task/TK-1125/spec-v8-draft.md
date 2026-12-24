# TK-1125: the live spec, v8 (23.12.2026, after the owner's «перепроверяй спеку»)

The critic's 12 texts are in (`docs/research/reviews/tk1125-critic-2026-12-23-spec-v8.md`), and 7 more after the owner's POWERUSDT trade (`tk1125-critic-2026-12-23-call-off.md`).

What changed against `spec-v7-draft.md` and what is weak. The rule itself is cell 1504, not one key moved (the honest look `new-days-freeze.md` is frozen on it). Read against the code (`run.rs`, `blow.rs`, `riskexit.rs`), the re-check map (PS-1508), PS-1511 - PS-1518. Seen days 1 Oct - 18 Dec 2026, one 500 $ deposit, no verdict.

**Amended 24.12.2026 (H-536, PS-1546, L-1125, verified; `reject-news.md`).** The rule is the same cell; the clock of the stop is new and so is the headline: **954 $ = 191 %, drawdown 52 $ (10 %), Sharpe 9.9, 406 trades, won 56 %, plus over minus 1.53, worst trade -3.5 %, Oct / Nov / Dec 569 / 271 / 114 $, long / short 525 / 429 $; every contract 1 262 $ (252 %), drawdown 143 $.** Numbers below not marked «one clock» are of the old clock (the stop knew of the fill at once) and stand as they were read.
- **The news of the fill comes 4 ms late, the news of a refusal too.** The stop is not sent before the news of the fill. At that news the robot **looks back**: it leaves if any print since the fill stood at the stop or beyond it, also when the price is back inside. Looking at the present price only costs 40 - 46 $ more [-106 .. 13] (verifier, tape prices).
- **The network.** The engine as it is, the stop knowing of the fill at once: 1 009 $ at 4 ms, 575 $ (115 %) at 8 ms, drawdown 50 $. One clock at 8 ms is not read at the book. By tape prices, one clock, one grid: 1 477 / 1 321 / 1 029 / 924 / 714 $ at 3 / 4 / 5 / 6 / 8 ms, about 150 $ a millisecond; the 1 321 there stand for the 954 of the headline (verifier of H-539).
- **Asked beside it and not taken:** the border at 3 % with the order taken back after 20 ms (H-539, L-1126): 226 % at 4 ms on one clock, better in 0.88 of the draws where 0.9 was asked. On the old clock 216 % at 4 ms and 38 % at 8.

**The trade.** A coin's price is 5 % or more away from its last print of a second before and comes back 2 %. At the end of that millisecond one post-only limit is sent to the extreme, against the move. It is filled only by a print beyond it. Out by a stop a quarter of the blow away or when the MACD colour breaks.

**The book now: contracts whose price step of the day before is under 0.01 % of the price** (every USDT crypto contract, LYNUSDT out). **One clock (24.12): 954 $ = 191 %, drawdown 10 %, 406 trades, won 56 %, plus over minus 1.53 (long 1.78, short 1.38, December 1.13). A day: October 18, November 9, December 6 $. That is the seen days. Of 79 new days expect about 500 $ = 100 % (model; two draws in three 280 - 730, 95 % 80 - 1 000) with a drawdown of about 82 $ (16 %), over 149 $ in one path of twenty.** Taken off: the lateness of the rush, the fit or the rate after October (not both, they are partly the same dollars), what did not print. Not taken off: the worse exit price, fills in the rush that are not real.
**Who carries it (one clock):** without BTWUSDT 151 %, without BTWUSDT and MAGMAUSDT 127 %, without the five best coins 86 %; without the best day 174 %, without the ten best days of 70 71 %. December without BTWUSDT and POWERUSDT is 4 %.

Rows 1 - 13, where not marked, were read on the old clock (base 1 000 - 1 039 $). Their differences hold as read; their levels are not the headline's.

| # | rule | whose | v7 said | now | state |
|---|---|---|---|---|---|
| 1 | coins | ours; takes the place of his list | «Список» | **stale: the list is out.** Price step of the day before under 0.01 %; inside it listed coins +0.57 R, others +0.49. The border is ours and nothing breaks at it: 0.008 - 0.010 % +0.45 R a lot, 0.010 - 0.012 % +0.34, 0.012 - 0.015 % -0.17. The step is read from the prints of the day before | found on these days; carries by PS-1508 3a, waits for new days |
| 2 | blow 5 % in 1 s: a print 5 % or more away from the last print at or before 1 s ago. In a coin that was silent that print is older: 18 of 413 lots by more than one more second | ours | no step at 5 % | on every contract 3 % is worse (77 % with a drawdown of 139 %); on the book 3 / 4 / 6 % the same at equal risk. The 1 second is ours: 300 ms -40 R [-89..-2], 3 s -18 R [-58..19] | the rule carries, the number 5 is not shown |
| 3 | one blow in 60 s | **ours, against his word** | never counted | 300 s -8 R [-24..6]; 15 s +38 R, one coin | a timer, **synthetic**. Its replacement was counted the same evening (S1 PS-1521, S2 PS-1524): no gain at an equal drawdown, under 1504 without IRYSUSDT. The 60 s stay and are called a timer. Ours, against his «таймер мне совсем не нравится». 15 s +188 $ [-97..648], 300 s -42 $ [-122..30] |
| 4 | bounce 2 % | his notion, the 2 ours | not told apart | 1 % -1 R, 3 % -50 R (at equal risk not told apart) | not decided |
| 5 | end of the millisecond | ours | keep | - | measurement |
| 6 | 4 ms in, 4 ms out | his (В-372) | 2 and 8 beside | Old clock: 2 / 4 / 5 / 8 / 20 ms = 304 / 200 / 174 / 115 / 48 %. If the rush blows still come at 8 ms, 2 ms gives 211 % (1 056 $, +56 [-391 .. +533] over 4 ms): the gain is gone. The exit's delay alone moves little (8 ms: 198 %). 123 lots with 103 of the 200 R are filled in the first ms our order is in the book | **weak place 1** |
| 7 | limit exactly at the extreme | one limit his, the place ours | offsets not counted | 0.1 % beyond -20 R [-45..3], 0.1 % nearer +12 % of the deposit [-9..33]; on every contract beyond is worse. The extreme is the one known at the send; an order in the book is not moved to a newer one. If the price is beyond it at the arrival the exchange refuses, we learn it 4 ms later and send again if the bounce stands: 50 lots, 39 of 212 R | not decided on the book |
| 8 | fill by a print beyond | the market's, as a model | keep | 71 % of the R is filled within 4 ms of the arrival. A real move: in 127 of these 184 lots the side we sell to came back 1 % or more too, the other 57 earn +0.70 R. The whole lot fills in one ms; its size is cut to what trades at our price in the next second (`fc=100`, reads ahead, 2.9 % of lots). In 64 lots less than our size printed beyond in that ms: 20 R. In 43 lots the two sides print 5 % and more apart inside the ms of the fill: +25 R, +0.58 a lot, no worse than the rest | fact of the model |
| 9 | life of the order, MACD 6/52/21 | ours, synthetic | synthetic | the exit's own MACD does the same on the book (-3 R [-24..29]), worse on every contract | may go after the honest look, if the row P13 is not under the base there; on the seen days it brings no money and is not moved |
| 10 | stop a quarter of the blow | place his, the quarter ours | chosen on these days | 0.25 / 0.35 / 0.5 the same at equal risk; narrower is worse at the worst price; no hole behind the stop at 4 ms (PS-1512). Held between 0.3 and 5 %. The robot sends it, it does not rest at the exchange. The exchange bounds a market order by the mark price (15 % for most of these coins): 6 stops a grid would be beyond it if the mark has not moved; not modelled. A stop costs 0.97 R at the mean: 70 a grid cost more than 1.1 R (-115 R together), 38 less than half, because the price came back in 4 ms. 3 lots a grid stand at the cap of 5 % (-6 $); he: «стоп 5% нигде не может быть» | the place is his, the quarter ours; the exchange's bound is not modelled |
| 11 | exit by MACD 12/104/42 | rule his, periods ours | chosen on the ladder | carries: a stop or a target instead -61 / -64 R; his 2/39/15 -86 R | the rule is his, the periods are ours and a fit in part. His 2/39/15 makes 415 $ less [-656..-213]. He asked for the search by the money and by the look of the histogram; the look is not read yet |
| 12 | 5 $ at the stop, fees included | his (В-364, В-368) | keep | The limit of 500 $ never cuts one lot (the largest is 385 $); together the open lots reach it: 6.75 lots a grid are not taken | his |
| 13 | price of the exit | the market's | worst reading 830 $ of every contract | one clock: 954 $; at the first book after the exit 998; at the worse of the two for each lot about 790 (158 %) | keep, a floor. Old clock: Not the market's in it: 2 lots priced 12 % from a stale best (POWERUSDT, FIGHTUSDT; from 23.12 at the first book after: 1 009 $, 202 %), 2.75 lots with a book over 2 s old at the model's price less 92 - 138 bps, 1.75 lots without a book at the model's price with nothing taken off (+2.75 R). All exits at the first book after: 199.9 R against 200.1 |
| 14 | fees 0.014 / 0.035 % | his (В-269) | his | - | his (В-269) |

`mt=2` (two price steps of slip) moves the model's price alone, not the money above: that is our side's print through the book. v7 did not say it. Also acting and not in the table: closed bars of 0.25 s (`mi=0`, `mw=250`; the four grids differ only in where a bar begins, `mo`); the MACD break closes a lot in plus and in minus, there is no target (`rx=b`, `mx=1`); an order that would take is refused (`bx=2`). The ladder's coin selector is off.

**His bars.** Volume 70 - 850 M$ is not used: under 70 M$ 102 lots make +306 $, over 850 M$ 27 lots lose 46 $ [-138..43]. Plus over minus 1.53 is over his 1, not his 2. A share of wins of 90 % is not this rule: it has 56 %. **Rows on the frozen page, not in the rule:** the wall (H-537), the size by the money behind the extreme (H-540), one second of life for the order (H-530).

## How it is read (24.12, clean room)
A verifier rebuilt the trades from this text with a reader of its own (`docs/research/reviews/tk1125-verifier-2026-12-24-spec-clean-room.md`). From the words above alone: 38 of 59 fills of 40 coin-days the same, 21 missed, 29 too many. With the sixteen places below said: 59 of 59, and on every day of the fine step 416 of 416 lots of grid 0 with every field equal (tape prices, 1 383 $ = 1 383 $). The engine was wrong nowhere. Most lots move at 4, 3 and 1, most money at 3, 1 and 12.
1. **Price step.** The coarsest of 1, 2, 5 x 10^k that at least 80 % of the prints of the UTC day before the blow stand on, divided by the price of the order. Not the common divisor (one settlement print makes it ten times finer) and not the exchange's present tick size. Without a day before, the step of the day itself (2 of 416 lots; it reads ahead, live such a contract waits a day).
2. **Deposit.** 500 $ without leverage. Lots are taken in the order of their fills, a lot only while its whole size fits beside the open ones; 6.75 of 413 lots a grid are refused (63 $ at tape prices). A resting order holds nothing.
3. **The colour breaks.** Histogram of the MACD on closed bars, in our favour = above zero for a long, below for a short. First it must cross into our favour on the bar of the fill or a later one (a histogram already in our favour at the fill does not count, it must leave and come back). Then the first closed bar whose histogram is lower in our favour than the one before is the break. No bar before the one after the fill's can break. The order's life ends by the same rule with 6/52/21, counted from the print of its extreme.
4. **Arrival.** All prints of the arrival's ms stand before our order: they decide on the refusal and cannot fill it.
5. **Fill.** The first ms with a print strictly beyond our price in which the other side's taker trades at our price or beyond it.
6. **Extreme.** The furthest print since the reference print (the last one at or before 1 s before the first 5 % print), not since the blow.
7. **Bounce.** At the end of a ms: its last print is 2 % back from the extreme, no print of that ms from the bounce on made a new extreme, and it comes after the blow's own print.
8. **Resend.** At the news of the refusal, at once and at the newest extreme, if since that extreme one ms has ended 2 % back, wherever the price is now; else at the next such ms.
9. **Life.** Counted from the print of the extreme the order is sent at; every new extreme before the send starts it anew; the taking back flies 4 ms.
10. **60 s.** For each coin and side, from the first 5 % print, filled or not; the next blow counts when more than 60 s have passed.
11. **Stop.** A quarter of |extreme at the send / reference print - 1|, from our entry price; the reference stays that of the first 5 % print. Any side's print at the stop or beyond it triggers, from the fill's own print on.
12. **Exit.** The market order leaves at the trigger or at the bar's close, not before the news of the fill, flies 4 ms and gets the first print of our side at or after that ms (tape) or the book.
13. **Bars.** 0.25 s, begun at 0, 62, 125 or 187 ms after the quarter second; the headline is the mean of the four, **the robot must be given one**.
14. **History.** 40 times the slow period: 520 s for the life, 1 040 s for the exit; a bar without a print keeps the last price.
15. **Two sides.** Opposite lots of a coin stand beside each other: the account must be in hedge mode, else the exchange nets them.
16. **Size cut.** Other side's takers at our price or beyond, from the start of the fill's ms, 1 000 ms, the last one out.

**Keys of the cell string that the text does not name:**

| keys | state | why |
|---|---|---|
| `kg` `cl` `nw` `sf` `taux` `rg` `dmax` `ls` `lk` `ln`, base `120:2.5:a0.275@2`, `rn` | **dead** | `ba=1`: the ladder is not run (`retune/driver.rs`, `blow.alone`); a window without an armed second still runs the blow; centre and sigma only fill the columns `level` / `centre` of a blow lot |
| `topn=0`, `2880:0` | **dead** | `armed_at` with 0 known wicks and rank 0 is always true (`grid.rs`) |
| `np=1` | **dead** | netting is skipped when `rx` is on (`driver.rs`, `rr.on()`); see place 15 |
| cap `10:1` | alive in the code, **never acts** | refuses the 11th lot of a side, and a second lot at the same price; on these days no two lots of one side of a coin were open together |
| `mt=2` | alive in the model's price only | 416 exits equal the tape's print less two steps (12 $ a grid) |
| `fc=100` | **alive** | cuts 12 of 416 lots; also makes the fill and the exit ask for the right taker (places 5, 12) |
| `rq=1`, `rs=0.25`, `rx=b`, `mx=1` | alive, in the text | 1 % of a fixed 500 $: 5 $ does not grow with the deposit |
| `mr=P`, `mo`, `ml=4`, `br=w`, `bx=2` | **alive**; `mr`, `mo` not said | places 3, 13 |

Defaults that act and are not in the string: `bq` 60 000 ms, `bw` 1 000 ms, `rsl` / `rsh` 0.3 / 5 %, `wf/ws/wg` 6/52/21, `rd` 500 $, fees 0.014 / 0.035 %.

## The weak places, in the order of money
1. **4 ms in a rush is not a fact.** 301 of 3 331 blows (1 000 prints and more in 24 ms) hold 639 of 948 $ (one clock). The recorder's feed was late by 1.15 ms at the median at 1 000 - 2 500 prints (8 blows) and by 3.65 over that (6 blows; 5 more unreadable). With that lateness about 764 $ (153 %; -190 [-422..45], old clock); with 8 ms in all of them about 626 $ (125 %); with no fill in them 309 $ (62 %). The way of our order in the rush is not measured. **Test 0:** smallest post-only orders on every live blow until 30 arrivals in the rush, about 8 days (about 11 at the rate of November - December), at most about 14 $ of loss (model); it reads the arrival, the refusals (model 6.3 %) and the share of the model's fills that are real (model 100 %).
2. **The way of the news.** Paid for in the headline at 4 ms: -55 $ [-103..-19]. Not measured on the exchange's line: a message of 10 ms costs about 80 $ (old clock). A robot may learn of the fill from the tape earlier, with a reduce-only order; not while an opposite lot of the same coin is open.
3. **The step, the stop, the exit's periods and the bounce were chosen on these 79 days.** The fit is 17 - 29 % of the sum (model). Not to be added to the fall after October: 6 of 8 numbers are the same when picked on October alone, so November - December is outside that choice.
4. **Post-only in the rush.** The refusal by the exchange, its own delay and our place in the queue are model.

## What goes, what stays (proposal, nothing is run or moved)
- Out of the spec: «Список» (rule 1). The second MACD (rule 9) may go after the honest look, if the row P13 is not under the base there.
- Not to be moved on these days any more: 2, 4, 7, 10 - every further choice here is fit.
- Beside the headline from now on: about 500 $ of 79 new days (model), 764 $ (lateness as measured) and 309 $ (no fill in the rush).

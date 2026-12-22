# TK-1125: the working line, its rules written down and changed one at a time — protocol (22.12.2026), before the run

Critic: FIX, 9 edits, all in with the critic's text: `docs/research/reviews/tk1125-critic-2026-12-22-line-check-prereg.md`.

Owner words: «перепроверь спеку заодно» (typed in the other layout) · «пока продолжай покать перекапывать» · «делал ли ты брекивен или частичный выход?» · «таймер мне совсем не нравится» · «не забывай проверять себя в спеке на хуйню» · «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик».

## 1. The line as it is run today (the page `spec-v6-draft.md` does not describe it: there 4 %, a 1 % stop, 20 coins, one MACD)

| # | rule | key | whose, basis |
|---|---|---|---|
| 1 | Coins: rank 1 – 25 of the hour by volatility, armed for 24 h after a known wick (72 h for the top 20), from 1 M$ a day, no LYN; a coin with 6 known wicks and more | `topn=25` | the 1 M$ is his; his is 20, 25 is ours: rank 21 – 25 gives one trade a grid → 20 from now on |
| 2 | Blow: 5 % and more within 1 s, read at the bounce print; a blow of 4 – 5 % is dropped and still holds the minute | `be=4`, read ≥ 5 | ours, chosen on these days (PS-1476); the 1 s is a clock too, ours |
| 3 | Bounce: 2 % back from the extreme | `bb=2` | the idea is his («можно на этой заходить когда откат пошел»), the 2 is ours |
| 4 | One limit at the extreme, in the book 50 ms after the bounce print; filled only by a print beyond the price; a new extreme within the 50 ms takes the order back | `bf=50` | ours |
| 5 | The unfilled order leaves by a second MACD, 6/52/21 | `bl=w` | ours; removes 71 % of the orders |
| 6 | One blow a minute, a coin and side | `bq=60000` | ours; **a timer** |
| 7 | Stop: a quarter of the blow (0.3 – 5 %), awake at once, sold 100 ms after the touch | `rs=0.25`, `ml=100` | ours; the 0.3 % never acts at 5 % |
| 8 | Exit: the MACD colour on 0.25-s bars breaks, in plus and in minus alike, 12/104/42 | `rx=b` | the rule is his, the periods ours |
| 9 | Size: 1 % of 500 $ at the stop, 500 $ at most; a deposit of 500 $, first come | `rq=1` | his; "first come" is ours; the cap of 500 $ never acts at 5 % |

Base **M** = `q-be5-w1000-bb2`, the form a robot runs. **L** (`q-be4-w1000`, read at 5 % and more) stands beside it for the base and Q3 only.
No netting; a second order at the same price is refused; the size is granted by the $ traded against us in that second (`fc=100`: 1 % of the lots, 97 % of the planned $).

## 2. Seen before this protocol (looks of the coordinator in Python, grid 0, one grid, no deposit rule, 229 trades, +393 $ at the real price; nothing rests on them)
- **Rules against the raw tape:** 229 of 229 have their own 5 % within a second before the bounce print and a bounce of 2.0 % or more; the price is the extreme in all; the order goes 50 ms after the print; no signal exit had touched the stop level before; the stop is sold 100 – 136 ms after the touch in nine of ten (longest 695 ms). In 76 trades the tape had traded at our price before the fill the engine gives (median 13 ms): the engine fills later, not earlier.
- **Delay, a bound:** trades filled so early that a later order would have missed the first touch: +100 ms 24 trades (+10 $), +200 ms 37 (+41 $), +450 ms 68 (+132 $), +950 ms 116 (+224 $ of 393). A missed first touch may be filled later, so these are bounds, not results.
- **A clean breakeven** (base exit untouched, only the stop moves; model price of the moved stop): to the entry at +1 R −187 $ (saved 108, thrown out 295), at +0.5 R −333, at +1.5 R −76, at +2 R −29; to −0.5 R at +1 R −44; to +1 R at +2 R −45; steps 1:0, 2:1, 3:2 −215. Below zero in all eight, both sides together. The earlier «breakeven −474 $» of PS-1470 carried a second change with it (a break between 0 and +1 R was held), so it was not this question.
- **Half out** (my first count at +1 / +1.5 / +2 / +3 R: −38 / −26 / −11 / −8 $ on L at the real price, no deposit rule; the critic's count from the stored first touches, model price and one deposit, stands in the next line; why the two differ by 13 – 20 $ was not looked at).
- **Drop basis:** no engine run. The early breakeven (+0.5 R, +1 R) costs money on grid 0; the later one, the stop to −0.5 R and the half exits are **not visible** (four grids, half at +1 / +2 / +3 R: −18 / +2 / +8 $, 2.8 SE 50 – 81). The clean form has no key. 326 of the 340 $ come from the 24 trades a grid whose best move reaches 3 R. Direction kept: shorts, half at +2 R, +22 $ [−6..58].
- **Counted by the critic from stored rows:** 15 s of quiet together with the order's life by 12/104/42 on L −89 $ [−275..98], 2.8 SE 262, worst chain −39.6 against −18.6 $; stop 0.35 of the blow −65 [−143..3]; his 20 coins −4 [−12..0].

## 3. Thesis
What makes the money is a large blow and a limit nobody else holds; the clock, the second MACD and the exact quarter are ours and should not matter. A late robot does not lose the first touch, it crosses the price; what it loses are the trades that came back before its order arrived. **Against it:** the money dies when any single constant moves (then the line is a lucky cell), or a shorter clock walks one position after another into the same avalanche.
**Vessel row:** the number of trades (clock, order's life, coins, bounce), stops (quarter, delay of the sale), the entry price (delay). What flows over: more trades → more stops in one avalanche; a tighter stop → a larger size at the same risk.

## 4. Cells: 15, one change each, four grids
**13 on M:** base · our exits later or sooner `ml` 50 / 250 / 500 ms (S1 – S3) · quiet after a blow `bq` 15 000 / 5 000 / 1 000 ms (Q1 – Q3; 1 s is the blow's own window, the form without a number of its own) · the order lives by the exit's MACD 12/104/42 (W1) · stop 0.2 / 0.3 / 0.35 of the blow (R1 – R3) · bounce 1 / 3 % (B1, B2). **2 on L:** base, Q3.
No engine row for the delay of the order (`blow.rs:617` takes the order back on a new extreme in flight) and none for his 20 coins (a subset of the stored orders: −4 $).
Days 1 Oct – 18 Dec 2026, seen hundreds of times; no other day is opened (В-358). LYNUSDT out. Engine `/data/tk1125/risk-reward/bin/parts` md5 ab7af90e…, contexts as PS-1476, real book by `book walk`, unknown book = the model less the worst quarter of the gaps of its volume band, counted.

## 5. Gates before any $
(a) L0 and M0 equal the stored rows of cells `q-be4-w1000` and `q-be5-w1000-bb2` of PS-1476 on every grid: lots, times, prices, net $. (b) rc 0, 15 cells a grid. (c) Unknown books ≤ 5 % of a cell's exits, else model price only, said so. (d) S rows: entry time, price and size equal to the base on every lot; no exit earlier than its trigger + `ml`; the share of exits that did not move is printed.

## 6. Reading
Every line long / short / all, in $ and % of the 500 $ deposit, real price with the model beside it; band = 3-day blocks, all grids inside; 2.8 SE of a difference is printed before the difference.
- **MAIN 1, the order comes late (no engine run).** For every stored trade of M and N = 100 / 250 / 500 / 1 000 ms: touched later than N after the bounce print → unchanged. Touched earlier → the book at bounce + N (`book quotes`): the other side at our price or better → filled there, the lot through the book, taker fee; otherwise the order rests and the trade is given twice, as in the base and as 0. The exit is the base's; trades the base had closed before N are counted apart. Read: 250 ms, both bounds. Both below zero with their bands → «задержка 0,25 с стоит N $»; else «не видно».
- **MAIN 2, our exit comes late:** S2 (250 ms) − base on M, the lots that leave by the MACD in both rows. Band below zero → «поздний выход стоит N $»; across zero → «не видно». The stops stand beside it (seen: later is better), never in one sum.
- **The timer is map:** Q3 − base on M, with the added fills apart (after our own stop, after another exit, no fill before), drawdown and worst chain. Band above zero → the minute goes. Otherwise the minute stays and is named on the page «ours, not proven». Known: 15 s with the longer order life −89 $ [−275..98], drawdown 90 against 40. («таймер мне совсем не нравится» was said about the exits; using it for the minute is our extension.)
- **The map.** Every constant gets one word, for the page of § 1: **«стоит на ней»** = the band of the difference is below zero; **«не стоит»** = the whole band is within ± half of the base's $; **«не видно»** = anything else. 2.8 SE stands in front. No count of rows makes a verdict on the line, no best row is chosen.
- Beside every cell: trades, wins, win / loss, drawdown, Sharpe, worst trade, МПП / МПУ, months, $ without the ten best blows, without the coins whose price step is above 0.05 %.

## 7. Trials, speed
12 new rows on M, 1 on L after about 430 rows on the same days; two main questions, Holm beside. 97 % of the fills are common to all four grids: the bands are by days, the number of trades is that of one grid. 64 cells took 252 – 353 s a grid in PS-1476; 15 cells: not measured, less than that. Books from the store where present.

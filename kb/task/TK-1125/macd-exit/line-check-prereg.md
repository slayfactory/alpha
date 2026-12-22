# TK-1125: the working line, its rules written down and changed one at a time — protocol (22.12.2026), before the critic

Owner words: «перепроверь спеку заодно» (typed in the other layout) · «пока продолжай покать перекапывать» · «делал ли ты брекивен или частичный выход?» · «таймер мне совсем не нравится» · «не забывай проверять себя в спеке на хуйню» · «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик».

## 1. The line as it is run today (the page `spec-v6-draft.md` does not describe it: there 4 %, a 1 % stop, 20 coins, one MACD)

| # | rule | key | whose, basis |
|---|---|---|---|
| 1 | Coins: rank 1 – 25 of the hour by volatility, armed for 24 h after a known wick (72 h for the top 20), from 1 M$ a day, no LYN | `topn=25` | his is 20; 25 is ours |
| 2 | Blow: 5 % and more within 1 s, read at the bounce print; a blow of 4 – 5 % is dropped and still holds the minute | `be=4`, read ≥ 5 | ours, chosen on these days (PS-1476) |
| 3 | Bounce: 2 % back from the extreme | `bb=2` | the idea is his («можно на этой заходить когда откат пошел»), the 2 is ours |
| 4 | One limit at the extreme, in the book 50 ms after the bounce print | `bf=50` | ours |
| 5 | The unfilled order leaves by a second MACD, 6/52/21 | `bl=w` | ours; removes 71 % of the orders |
| 6 | One blow a minute, a coin and side | `bq=60000` | ours; **a timer** |
| 7 | Stop: a quarter of the blow (0.3 – 5 %), awake at once, sold 100 ms after the touch | `rs=0.25`, `ml=100` | ours |
| 8 | Exit: the MACD colour on 0.25-s bars breaks, in plus and in minus alike, 12/104/42 | `rx=b` | the rule is his, the periods ours |
| 9 | Size: 1 % of 500 $ at the stop, 500 $ at most; a deposit of 500 $, first come | `rq=1` | his |

Base **L** = `q-be4-w1000`, read at 5 % and more. Twin **M** = `q-be5-w1000-bb2`: the cell that asks for 5 % itself, the form a robot runs without a reading rule.

## 2. Seen before this protocol (looks of the coordinator in Python, grid 0, one grid, no deposit rule, 229 trades, +393 $ at the real price; nothing rests on them)
- **Rules against the raw tape:** 229 of 229 have their own 5 % within a second before the bounce print and a bounce of 2.0 % or more; the price is the extreme in all; the order goes 50 ms after the print; no signal exit had touched the stop level before; the stop is sold 100 – 136 ms after the touch in nine of ten (longest 695 ms). In 76 trades the tape had traded at our price before the fill the engine gives (median 13 ms): the engine fills later, not earlier.
- **Delay, a bound:** trades filled so early that a later order would have missed the first touch: +100 ms 24 trades (+10 $), +200 ms 37 (+41 $), +450 ms 68 (+132 $), +950 ms 116 (+224 $ of 393). A missed first touch may be filled later, so these are bounds, not results.
- **A clean breakeven** (base exit untouched, only the stop moves; model price of the moved stop): to the entry at +1 R −187 $ (saved 108, thrown out 295), at +0.5 R −333, at +1.5 R −76, at +2 R −29; to −0.5 R at +1 R −44; to +1 R at +2 R −45; steps 1:0, 2:1, 3:2 −215. Below zero in all eight, both sides together. The earlier «breakeven −474 $» of PS-1470 carried a second change with it (a break between 0 and +1 R was held), so it was not this question.
- **Half out** at +1 / +1.5 / +2 / +3 R by the best move of each trade, every touch counted as filled (four grids / 4): −38 / −26 / −11 / −8 $.
- **Drop basis:** breakeven, led stop and half exit get no engine run: every form is below zero in a look that flatters the half exit, and PS-1470 says the same of blows from 4 %. Direction kept: shorts, half at +2 R, +17 $.

## 3. Thesis
What makes the money is a large blow and a limit nobody else holds; the clock, the second MACD and the exact quarter are ours and should not matter. The delay should: a robot that is 0.25 – 0.5 s late loses the fills that come first. **Against it:** the money dies when any single constant moves (then the line is a lucky cell), or a shorter clock walks one position after another into the same avalanche.
**Vessel row:** the number of trades (clock, order's life, coins, bounce), stops (quarter, delay of the sale), the entry price (delay). What flows over: more trades → more stops in one avalanche; a tighter stop → a larger size at the same risk.

## 4. Cells: one change each, on L and on M (17 × 2), four grids
`L0/M0` base · delay of the order `bf` 100 / 250 / 500 / 1000 ms (D1 – D4) · delay of our exits `ml` 50 / 250 / 500 ms (S1 – S3) · quiet after a blow `bq` 15 000 / 5 000 / 1 000 ms (Q1 – Q3) · order lives by the exit's MACD 12/104/42 (W1) · stop 0.2 / 0.3 / 0.35 of the blow (R1 – R3) · bounce 1 / 3 % (B1, B2) · his 20 coins (T1).
L rows are read at 5 % and more **at the bounce print** (for D rows never by a move that came while the order was in flight).
Days 1 Oct – 18 Dec 2026, seen hundreds of times; no other day is opened (В-358). LYNUSDT out. Engine `/data/tk1125/risk-reward/bin/parts` md5 ab7af90e…, contexts as PS-1476, real book by `book walk`, unknown book = the model minus 0.17 $, counted.

## 5. Gates before any $
(a) L0 and M0 equal the stored rows of cells `q-be4-w1000` and `q-be5-w1000-bb2` of PS-1476 on every grid: lots, times, prices, net $. (b) rc 0, 34 cells a grid. (c) Unknown books ≤ 5 % of a cell's exits, else model price only, said so. (d) D rows: every `t_order_ms − t_bounce_ms` equals `bf`; S rows: the exit times move by the change of `ml`.

## 6. Reading
Every line long / short / all, in $ and % of the 500 $ deposit, real price with the model beside it; band = 3-day blocks, all grids inside; 2.8 SE of a difference is printed before the difference.
- **MAIN 1, the delay:** D2 (250 ms) − base, L, both sides together, and the level of D2 with its band. Difference below zero with its band → «задержка 0,25 с стоит N $»; across zero → «не видно». The curve D1 – D4 is printed whole; the delay at which half of the base's $ is gone is read off it and is the number for the robot.
- **MAIN 2, the timer:** Q2 (5 s) − base, L, both sides. Band below zero → the minute stays, with this number beside it. Across zero or above → the timer goes («таймер мне совсем не нравится») and the shorter clock becomes the base, **unless** the worst chain (sum of one coin and side inside 10 minutes) is worse than the base's worst chain by more than 5 $ (one risk).
- The rest is a map: a neighbour (S, R, B, W, T) whose own $ is below zero on both sides says «the line stands on this constant»; four or more such rows of twelve → «удачная клетка», and the line loses its place as the base of the search. No best row is chosen.
- Beside every cell: trades, wins, win / loss, drawdown, Sharpe, worst trade, МПП / МПУ, months, $ without the ten best blows, without the coins whose price step is above 0.05 %. M rows stand beside L rows; where the two disagree in sign, neither is quoted alone.

## 7. Trials, speed
32 new rows after about 430 rows on the same days; two main questions, Holm beside. Engine ≈ 1 – 2 min a grid by PS-1476 (64 cells), books from the store where present.

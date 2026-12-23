# TK-1125 / H-534: the order at the exchange's own wall - the end of the stick known before the stick

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «почему там именно 5%. нужно доебаться до структуры рынка, выяснить почему 5. Действительно ли  причина в магическом числе(я верю в них если что)» · «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят».

**The mechanics (measured, exchangeInfo of 22 and 24 December).** Binance fills no market order further than `marketTakeBound` from the mark price, and takes no limit order to buy above mark x `multiplierUp` (to sell below mark x `multiplierDown`). For 517 of 517 perpetuals the two numbers are the same: 15 % on 392 coins, 10 % on 83, 5 % on 17, the rest 3 - 40 %. So above the wall nobody can buy at all until the mark price itself moves. A stick has an end that is written in the exchange's rules.

**What the count says (H-503, `exchange-bound.md`, not verified yet).** Of 775 blows of 8 % and more the extreme stands within 0.25 % of the wall 4.03 times as often as beside it (p 0.0001; placebos 1.14 and 0.82). A limit resting 0.1 % before the wall: 99 touches; within 1 s the price came back by 5.9 % and went on by 0.39 % (medians), at a wall drawn at 12.5 % on by 2.31 %. Shorts on 0.16 %, longs on 0.97 %. 70 blows printed within 0.1 % of the wall or beyond: 38 days, 50 coins, at most 8 on one coin. Best point of a window, no exit, no fee: no money yet.

**Row.** Vessel «wins». **Thesis.** See: a blow runs towards the wall. Do: an order just before the wall, the stop just behind it. Why: at the wall the aggressor is cut off by a rule and not by a mood; beyond it the reason is gone, so the stop may be short. If it is false, the way on beyond our price is as long as at a wall drawn elsewhere.

## The rule
- **Wall** = mark price x (1 +- the coin's bound); mark = close of the public one-minute mark candle before the minute of the signal (what is known at that time). Bounds: the snapshot of 22 December for all days (said, a changed bound is not seen).
- **Order:** at the live rule's blow print (5 % in 1 s) one post-only limit 0.1 % before the wall, 4 ms flight; refused when the price is already there. It lives as the live order (MACD 6/52/21). Beside, a row: the same order resting there all the time (what the 4 ms and the signal cost).
- **Stop, main:** 1 % beyond the entry, market 4 ms late. Beside: 0.5 %, 2 %, the live quarter of the way.
- **Exit:** the live one, MACD 12/104/42 on closed bars of 0.25 s, 4 ms.
- 5 $ of risk, at most 500 $, fees 0.014 / 0.035 %, the last print of our own side, every contract, LYNUSDT out; four grids = one sample. It is a second order beside the live one, one deposit.

## Order of work
1. **Engine key** (`bp=0.1`: the order's price from a table coin / minute / wall, off = byte for byte the old output), tests on hand tapes. Blind: signals, share whose wall is touched, share touched later than 4 ms after the signal, refused, by month, side, coin, bound; standard error of R. Fewer than 25 fills a grid = only rows.
2. **Placebo walls:** the same cell with the wall drawn at 0.8 and at 1.2 of the coin's bound.
3. **R a lot** of the main cell: band by 3-day blocks (4 000 draws, seed 1), the wider one with coin-days; the paired placebos; long / short; without the best coin and the best day; stops within 1 s; МПП / МПУ.
4. **One deposit of 500 $:** the live rule alone, the wall order alone, both: profit, drawdown, $ at the live drawdown, Sharpe, trades, won, plus / minus, worst, months, long / short.
5. Five fills by hand beside the tape and the mark candle.
**Word** (one cell, one try): the main cell. «Candidate» = R a lot above zero with the wider band AND above both placebos in the point. The other stops and the resting order are rows. Refuted: the band reaches no higher than +0.1 R, or a placebo wall does as well.
**Reading.** Seen days; the crowd at the wall was found on these days (31 blows made the thesis), so a «candidate» asks for days not seen before any money.
Drop basis: LYNUSDT, the owner's word; blows under 5 % in 1 s send nothing (the live signal, a row beside shows what it costs).

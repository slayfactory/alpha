# TK-1125 critic: protocol of the working line, one rule at a time (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/line-check-prereg.md` @ 77de61931 (below «lc»). Code: master `src/wickentry/{blow,riskexit,run,engine}.rs`. Counts: stored rows of PS-1476 (cells 12, 61) and PS-1473 (`/data/tk1125/spec6`, cells 4, 5, 15), my scripts in `/data/tk1125/critic-line/`; model price, one deposit by the first order, 5 % and more. Base L 223 trades +340 $ [112..592], M 260.5 +352 [110..628].

**Verdict: FIX, 9 edits.** The page of the line is right in every key. But both main questions are answered before the run: the delay rows measure our engine's reset and not a late robot, and the timer's rule is already decided by stored rows. The vote «four of twelve» cannot come out. With the edits 15 cells do the work of 36, and both main questions can be answered.

Scope vs owner words: «перепроверь спеку заодно» - served by § 1 and by one word per constant (edit 8), not by a vote; «делал ли ты брекивен или частичный выход?» - answered by § 2 with edit 3.
Speed first: stored tables, four scripts of under two minutes, no tape, no book, no engine run. The run shrinks from 36 cells to 15.
Drop basis: 6 conditions, 4 checked as detectors, 2 only label (checked: breakeven, half exit, his 20 coins, stop 0.35; label: LYNUSDT, price step above 0.05 %).
False positive: «below zero in all eight» for the breakeven: only the 2 early forms are clearly bad (−187 and −333 $ on grid 0); half exits on four grids are −18 / +2 / +8 $, noise of 50 – 81 $.
False negative: a late robot looks worse than it is: 37 of 223 trades (+46 $) are touched within 250 ms, and the engine takes back their orders, which a robot has already sent.

## 1. The page of the line
**Every key is right.** `2880:0` in the cell string is an arm of zero wicks, that is off; the list alone decides, as the page says. Missing or to be marked:

| rule | where | effect on L |
|---|---|---|
| filled only by a print **beyond** our price, never by a touch | `blow.rs`, `strict_fill` | the page is silent; the look of § 2 sees it (76 trades) |
| **a new extreme within the 50 ms of flight takes the order back** and asks for a new bounce | `blow.rs:617` | see § 3 |
| a coin needs 6 known wicks before a window opens | `wickwin`, D4 | cuts whole coins |
| size granted by the $ traded against us in that second | `fc=100` | 1 % of the lots, 97 % of the planned $ |
| exit two ticks worse, taker fee; an exit MACD without warm-up leaves only the stop | `mt=2` | in the model price |
| no netting; a second order at the same price is refused | `riskexit` | 2 orders in the 15-s row |
| the 1 s of the blow is a clock too | `bw`, default | ours, mapped in PS-1476 |

- His / ours: 1 M$ a day is his («объём вообще любой мне кажется от ляма»); the 500 $ and the 1 % are his, **«first come» is ours**. The rest is marked right.
- **Dead constants:** at 5 % the stop is never under 1.25 %, so the floor 0.3 % and the cap 500 $ never act (planned lot 291 $ at the median). The coins of rank 21 – 25 give one trade a grid.
- Messages are no question: 9.5 orders a day.

## 2. Breakeven and half exit: is the drop right?
**Yes for the engine run, no for the sentence.** Recount from the stored first touches, all four grids:

| form | $ [band] | 2.8 SE | long / short |
|---|---|---|---|
| half at +1 R | −18 [−75..35] | 77 | −23 / +5 |
| half at +2 R | +2 [−57..56] | 81 | −20 / +22 [−6..58] |
| half at +3 R | +8 [−30..43] | 50 | +1 / +6 |
| stop to −0.5 R at +1 R (35 of 128 lots not decidable) | −31 [−108..36] | 106 | +5 / −36 |

- So «every form is below zero» does not hold: the half exits are **not visible**. Only the early breakeven is clearly bad (the coordinator's grid 0: −187 at +1 R, −333 at +0.5 R; my tables cannot decide 84 of 128 lots there, only the tape can).
- **Why it cannot help:** the trades whose best move reaches 3 R are 24 a grid and bring 326 of the 340 $. Any rule that acts before 3 R touches them.
- An engine run would need a new key: `rx=b` has no steps, `rx=s` holds a break between 0 and +1 R (that was PS-1470). For an effect of 20 – 30 $ against 2.8 SE of 50 – 100 it is not worth it.
- What the look cannot see: shorts, half at +2 R. 2.8 SE there is 46 $, the effect 22: it needs four times the trades. A direction, no run.

## 3. MAIN 1, the delay: the rows measure the reset, not the robot
- `blow.rs:617`: while the order is in flight, a print beyond the extreme moves the extreme and waits for a new bounce. At 50 ms this is rare. At 250 ms it is the row: **«no new extreme for 250 ms», a timer of the entry.** A robot cannot take back what it has sent.
- All trades touched later than the delay are the same as in the base. So D − base consists only of the trades touched in flight, what replaces them, and fills in the longer cancel.
- **A late limit does not lose the first touch, it crosses:** it arrives when the price is beyond it and fills at our price or better, as a taker. Lost are only those that came back before. (Post-only would be refused; the protocol must say which.)
- Counted: touched before 100 / 250 / 500 / 1 000 ms after the bounce print 9 / 37 / 67 / 112 trades, −3 / +46 / +153 / +221 $.
- Noise of the lost trades alone, 2.8 SE: 46 / 96 / 268 / 287 $. «The delay at which half of the $ is gone» would be read off a curve that is noise from 500 ms on. Earlier rows without a stop did not even fall evenly: +531 / +585 / +481 $ at 50 / 100 / 200 ms.

## 4. MAIN 2, the timer: decided by rows we have
- Stored: 15 s **and** the order's life by 12/104/42 on L (cell 15 of PS-1473): 335 trades, +250 $ [−38..599], against the base −89 [−275..98]. **2.8 SE = 262 $, three quarters of the base's whole $.** «Across zero» is the expected answer, and lc:43 then removes the minute: a decision made by not seeing.
- **The other half of the rule is decided as well:** its worst chain is −39.6 $ (8 lots) against −18.6 (2 lots), 21 $ worse where 5 are allowed; the drawdown 90 $ against 40.
- 5 s instead of 60 s is a shorter timer, not none. The form without a number of its own is Q3: **1 s, the blow's own window.**
- «таймер мне совсем не нравится» was said about the exits (so our event-bar protocol, § 4). Using it for the minute is our extension; say so.
- On L the row mixes two things: a 5 % blow hidden behind a 4 % one, and a second 5 % blow after the first. M has only the second.
- From the same row: the order's life by 12/104/42 adds 36 fills, −20 $ [−91..54]; the shorter quiet adds 105 fills, +136 [−219..723], 28 of them right after our own stop.

## 5. The map and the rest
- lc:44 counts twelve rows, S R B W T are ten; lc:33 lists 18 cells, not 17, so 36, not 34.
- **The vote cannot fail.** S, R and T keep the fills of the base (sides +153 / +186); both sides below zero needs −340 $. Stop 0.35 is stored: −65 [−143..3], sides +123 / +151.
- **Known already, no run:** T1 = the base's orders of rank 1 – 20, since the list does not touch the quiet minute: 222 trades, −4 $ [−12..0]. Take his 20.
- **Four grids are one sample:** 97 % of L's fills are the same in all four, only the bars of the two MACD shift. They say nothing about luck at the entry. 223 trades, not 893.
- Q rows: a later blow of the same crash gets its own reference price: another stop, another size, and its largest second is counted from there. A 5 % crash may read under 5 % the second time.
- S rows: `ml` moves the stop and the MACD exit together, and they pull apart: the stop 0.15 s later is better on these days (+82 [44..123]). One sum hides both.

## 6. Edits, exact text
1. **lc:9-17, page.** Add to row 4: «filled only by a print beyond the price; a new extreme within the 50 ms takes the order back». Row 1: «a coin with 6 known wicks and more; the 1 M$ is his; rank 21 – 25 gives one trade a grid → 20 from now on». Row 2: «the 1 s is a clock too, ours». Row 7: «the 0.3 % never acts at 5 %». Row 9: «his; "first come" is ours; the cap of 500 $ never acts at 5 %».
2. **lc:19, base.** → «Base **M** = `q-be5-w1000-bb2`, the form a robot runs. L (`q-be4-w1000`, read at 5 % and more) stands beside it for the base and Q3 only.»
3. **lc:26, drop basis.** → «**Drop basis:** no engine run. The early breakeven (+0.5 R, +1 R) costs money on grid 0; the later one, the stop to −0.5 R and the half exits are **not visible** (four grids, half at +1 / +2 / +3 R: −18 / +2 / +8 $, 2.8 SE 50 – 81). The clean form has no key. 326 of the 340 $ come from the 24 trades a grid whose best move reaches 3 R. Direction kept: shorts, half at +2 R, +22 $ [−6..58].»
4. **lc:29, thesis**, last sentence of the first part → «A late robot does not lose the first touch, it crosses the price; what it loses are the trades that came back before its order arrived.»
5. **lc:33, cells.** → «13 cells on M: base · S1 – S3 · Q1 – Q3 · W1 · R1 – R3 · B1, B2; 2 on L: base, Q3. No engine row for the delay of the order (`blow.rs:617` takes the order back on a new extreme in flight) and none for his 20 coins (a subset of the stored orders: −4 $).»
6. **lc:38, gates.** (b) «15 cells a grid». (d) → «S rows: entry time, price and size equal to the base on every lot; no exit earlier than its trigger + `ml`; the share of exits that did not move is printed.» (The exit is the first print of our side after `ml`, so it does not move by exactly the change.)
7. **lc:42-43, the main questions.** → «**MAIN 1, the order comes late (no engine run).** For every stored trade of M and N = 100 / 250 / 500 / 1 000 ms: touched later than N after the bounce print → unchanged. Touched earlier → the book at bounce + N (`book quotes`): the other side at our price or better → filled there, the lot through the book, taker fee; otherwise the order rests and the trade is given twice, as in the base and as 0. The exit is the base's; trades the base had closed before N are counted apart. Read: 250 ms, both bounds. Both below zero with their bands → «задержка 0,25 с стоит N $»; else «не видно».
 **MAIN 2, our exit comes late:** S2 (250 ms) − base on M, the lots that leave by the MACD in both rows. Band below zero → «поздний выход стоит N $»; across zero → «не видно». The stops stand beside it (seen: later is better), never in one sum.
 **The timer is map:** Q3 − base on M, with the added fills apart (after our own stop, after another exit, no fill before), drawdown and worst chain. Band above zero → the minute goes. Otherwise the minute stays and is named on the page «ours, not proven». Known: 15 s with the longer order life −89 $ [−275..98], drawdown 90 against 40.»
8. **lc:44, the map.** → «Every constant gets one word, for the page of § 1: **«стоит на ней»** = the band of the difference is below zero; **«не стоит»** = the whole band is within ± half of the base's $; **«не видно»** = anything else. 2.8 SE stands in front. No count of rows makes a verdict on the line, no best row is chosen.»
9. **lc:35 and :48.** Unknown book → «the model less the worst quarter of the gaps of its volume band» (0.17 $ is the mean and flatters thin coins). Speed → «64 cells took 252 – 353 s a grid in PS-1476; 15 cells: not measured, less than that». Trials → «12 new rows on M, 1 on L». Add: «97 % of the fills are common to all four grids: the bands are by days, the number of trades is that of one grid.»

## Development
- If one engine key is to be built, then this: an order in flight is not taken back, it crosses on arrival. It makes every delay of this entry honest, in the backtest and on the site.
- What these days can still show is what leaves the entries as they are (stop, exit, their delay): 2.8 SE about 100 $. Whatever changes the set of trades (clock, order's life, bounce) needs 260 $ and more. New trades come only with new days.

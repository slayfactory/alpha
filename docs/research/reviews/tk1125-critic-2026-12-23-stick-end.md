# TK-1125 critic: H-532, where the stick ends (`stick-end-draft.md` @ 307d2dfdc), 24.12.2026, before registration

**FIX, 8 texts. The question «is this extreme the last one» picks the sticks where our order is never filled. All 200 R come from the other ones: the price must first go beyond the extreme. As written, step 0 would also stop the study on a count that a walk without inertia gives.**

Scope vs owner words: «взять палку ближе к ее концу» is an entry, so the end counts only where an entry can be had; «иссякание инерции» is kept in the marks. The 1 s life of the paper order is a clock and ours («таймер мне совсем не нравится»).
Speed first: stored tables only, two scripts of a few seconds; no run, no pass over the tape.
Drop basis: 4 conditions, 0 checked as detectors, 3 only label; 1 rejects and is a FIX item: the cap of 30 moments, ours, cuts the ends of the longest sticks.
False positive: n/a - a protocol before the run.
False negative: n/a - a protocol before the run.

## 1. The question
Cell 1504, grid 0, every contract: 3 639 blows, 3 314 sent, **1 325 filled (40 %)**; fine step 960, 883, 415 (47 %). In the others the extreme was the last one while the order lived, and we earned and lost nothing there. A fill needs a print beyond the extreme, so `last` is mostly «no trade». A mark that finds it saves no money.

Among the filled the way beyond the entry is the money (fine step, a grid, until the exit):

| beyond the entry, in stops | lots | R a lot |
|---|---|---|
| under 0.25 | 81 | +1.95 |
| 0.25 - 1 | 141 | +1.58 |
| 1 and more | 184.5 | -0.97 |

Rank correlation of that way with R: -0.77 (partly by construction: the stop ends it). So `left` is the right thing **among the passed extremes only**, and what matters is one border: a stop beyond, or back first. The other hole, a stick that ends and stays there, is seen by the same answer: it does not come back by a stop.

## 2. Look-ahead
- **One stick = one vote, shared among its moments, uses the number of moments, and that is known only at the end.** A stick that flew far gets little weight at each of its moments, so the weight itself knows `left`.
- **Inside one stick `left` falls to zero as the moments go on.** Any mark that grows with time follows it, a plain counter too. Three baselines held by rank do not surely take that away. The cure: compare sticks at the same way, one moment a stick at each level.
- The cap: 30 steps of 0.1 % are 3 % of way. 24 % of the blows go past 8 % (fine 18 %), and just their ends are cut.
- The robot sends after the whole ms and arrives 4 ms later. What is left before that is out of reach and has to be counted apart.
- `own size` needs earlier sticks that ended before T. `bound`: if its table holds today's list, it is not the bound of those days.

## 3. Marks and baselines
- At `ext` T is itself a new extreme: `pause` is zero and `answer` is empty. The 32 tries are really 24.
- At `bounce` the depth of the return is missing from the baselines. By construction: without any inertia a return of b % out of a way of w % ends without a new extreme in 2b/w of the cases, at w = 6.3 (the median) 32 % after 1 %, 63 % after 2 %.
- `pause` with «ms since the last extreme» held is only the stick's median gap. `own size` with the way held is only the coin's usual size. `climax` is near `one` of PS-1496.
- **Time marks have no room in many sticks:** of the 3 970 blows of 5 % in `marks25` 24 % reach their extreme within 3 ms of the blow print and 40 % within 10 ms. There D is longer than the stick, and the gaps between extremes are 0 or 1 ms. `dear` needs no clock.
- **The list beside is another object:** 22 564 of its 37 414 blows stand in the 5 s window (`window_ms`), not 1 s.

## 4. Power
Halves: 1 623 and 2 016 blows. A side in a half is 742 - 1 030, so 0.07 holds for both sides together; one side needs about 0.10, and with Holm over 32 about 0.14 (model, before clustering). The second half has 14 blocks, and one of them, from 3 December, holds 615 blows, 31 % of it.

## 5. What a mark has to reach
- Step 0 has its answer in the stored lots: a perfect call of the stops is worth 180 R beside the 200 (110 lots stopped within 1 s: -93 R). An entry at the farthest price of the lots that lived: +91 R. The ceiling is not small. «In most sticks the last one» is true in 53 - 60 % and says nothing.
- **The bar belongs to the mark, not to the ceiling.** A lot not stopped earns 1.71 R, a stopped one loses 0.97. A group of lots loses only when over 64 % of it is stopped; all lots have 45 %. So the worst fifth of a mark must have 1.4 times the share of all. A correlation of 0.07 is far from it (about 0.26 is needed, model).

## 6. Step 2
- A fixed target with the same stop is not the forbidden trick by itself, the loss is bounded. But it keeps a lot in minus after the live exit has left, and on the same entries it is known to be worse: -61 R at 2 stops, -64 at 3 (re-check map). It would rank entries by an exit we do not use.
- **A target of 1 stop would invent money:** 110 of the 184.5 stopped lots had touched +1 stop before they left, 35 of them within 10 ms of the fill, where the two sides print apart.
- «R a lot in both halves» cannot be met: two sets of 200 lots show 0.48 R a lot and more. It also rewards an entry for trading less.

## Texts
1. «Answer» → «**Answer**, counted from T + 4 ms, T = the end of its millisecond. (0) `pass`: does the price print beyond the extreme of T before it is back by half of the way (measured to the running extreme) or 60 s are over; no pass = no fill, no money, counted apart. (1) **Main, among the passed: `stop first`** = the price goes a quarter of the way beyond the extreme before it comes back a quarter of the way inside it; neither in 60 s = its own group, counted. (2) Label, among the passed: `left`, as a share of the way. How much of `left` was over before T + 4 ms is said.»
2. «Moments T» → «`ext`: the first new extreme at a way of 5, 6, 8, 10, 15 and 20 %, one moment a stick at each level, no cap. `bounce`: the first return of 1 % and of 2 % from the running extreme.»
3. «One stick», the row beside → «beside: the 20 417 blows of 2.5 % in 1 s (`who-blow/wide-list.tsv`), levels from 2.5 % on.»
4. Step 0, in place of its last sentence → «Beside every share stands what a walk without inertia gives: at a new extreme `left` under a tenth of the way in 17 %, over a quarter in 64 %, median 0.41 of the way; no pass after a return b out of a way w in 2b/w. No stop rule here: the ceiling is known from the stored lots, 180 R for a perfect call of the stops, 91 R for an entry at the farthest price of the lots that lived.»
5. Baselines → «the way in %, ms since the start, and at `bounce` the return at T over the way. All comparisons are made inside a level of the way, then averaged by the number of sticks.»
6. Test → «Four tests, Holm, rises and falls together, the sides printed apart: `dear` and `dry` at `ext`; `dear` and `answer` at `bounce` 1 %. The rest are labels: `pause`, `slow`, `climax`, `own size`, `bound`. `dry`, `slow` and `pause` have no value for a stick under 10 ms. Rank correlation with `stop first`, bands by 3-day blocks, the wider one with coin-days; 1 Oct - 8 Nov choose, 9 Nov - 18 Dec confirm with the same sign and the band off zero, printed also without the block of 3 December. Seen at 80 %: about 0.08 in the first half on every contract, 0.14 on the fine step (model, before clustering and before the sticks that do not pass are taken out). **Carried to step 2 only if the worst fifth has 1.4 times the share of `stop first` of all the passed;** a mark that is seen but does not reach it is a row, and the study ends there.»
7. Step 2 → «Paper entry, no engine: limit at the extreme of T, 4 ms flight, post-only, refused and sent again as in the live rule. The order's life and the exit are the live ones (6/52/21; stop a quarter of the way, 12/104/42 on closed bars of 0.25 s, 4 ms), one lot a side at a time, the last print of our own side in the ms of the exit. Gate: the reader gives the stored exits of cell 1504 back, lot for lot. Beside the same entry at the live bounce of 2 %: sum of R, drawdown, R a lot, МПП / МПУ. It goes to the engine if over all days the sum of R at an equal drawdown is higher with the band of the paired difference off zero, and both halves have the same sign. Beside, no word: a target of 1 stop, in the book not before 8 ms after the fill (4 to learn of it, 4 to send).»
8. «Reading», its second sentence → «Refuted for this use if no mark reaches 1.4 times in the worst fifth; a mark that keeps sign and band under that is «seen, too weak to act».»

## Development
- The walk's numbers are the interesting baseline of the owner's idea: if `left` at a new extreme is longer than 0.41 of the way at short ways and shorter at long ones, the stick has an inertia that dies, and the level where it turns is «the end» without any mark.
- `dear` is the strongest candidate: it needs no clock, works in a stick of 3 ms, and says that somebody takes the push. The stored books could say who, later.
- A mark too weak to refuse may still set the size: a fifth with 55 % stopped earns about +0.24 R a lot and deserves less, not nothing.

## Not checked
- H-528 and H-530 are taken as the page states them. The table of H-503 was not opened.
- `left` until the half-way return was not computed; the fills within the order's life stand in for it.
- The walk is a model: no steps, no spread, no drift.
- 64 % assumes that the lots of a marked group win as much as the rest when they win.

## Reproduce
`lev2/x1/p0/blow-orders.tsv` (sent, filled, ways, halves, blocks), `lev2/out/f1/lots.tsv` (way beyond the entry, stops, touches), `who-blow/marks25.tsv` (length of the sticks), `blow-elsewhere/blows.tsv` (`window_ms`), all under srv `/data/tk1125/`.

# Part 2. H-533, an explosion on the scale of minutes (`explosion-draft.md` @ 3bd253672), 24.12.2026, before registration

**FIX, 8 texts. The idea can be tested on these days, over the whole period and not in each half. As written the main cell is under the owner's ratio by its own arithmetic (0.9 to 1), its even chance is not 50 %, and the random print is not a zero.**

Scope vs owner words: «резкий проброс или взрывной рост» is kept, rises and falls are two answers. «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2» is not met by a target of 1 to 1 after costs.
Speed first: one awk pass over stored minute bars (18 s, 2 threads) and a walk of a minute; no run, no pass over the tape.
Drop basis: 4 conditions, 0 checked as detectors, 1 only label (the 60 min); LYNUSDT is the owner's word, the 10 min of the order and one fill an event are ours and get counted.
False positive: n/a - a protocol before the run.
False negative: n/a - a protocol before the run.

## 1. The even chance
Waiting for the fill and moving the order with the extreme do not bend it by themselves: from any moment known in time a price without memory has the same chance in both directions. What bends it is the jump: the print that fills us is already below our price, nearer to the stop.

| jump at the fill, in stops | wins, 1 to 1 | R a lot before costs |
|---|---|---|
| 0.09 | 46 % | -0.08 |
| 0.13 | 44 % | -0.12 |
| 0.22 | 41 % | -0.18 |

(model, a walk without memory, 8 000 - 20 000 lots a row.) So 50 % is too high a bar for the share, and the right zero is known lot by lot from the print that filled it. A second bias is not named on the page: post-only orders refused because the price fell through within 4 ms. If they are dropped, only the slow pullbacks remain.

## 2. Look-ahead
- The event, the leg and the moving order use only the past. Clean, if entry, stop and target come from the leg the **resting** order was made for, not from the extreme of the last 4 ms.
- **Point 4 looks ahead:** «sell at the extreme of the leg» needs to know which extreme was the last.
- The random print of the same day looks ahead too: the day is chosen by its explosion.

## 3. The wide stop
- A cut size is his own way: «у нас должна быть сниженная позиция при этом чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше». So 5 $ of risk is honest, the ratio is what fails. Leg of 10 %, a third given back: win 3.10 %, loss 3.3 - 3.5 % with fees and 0.1 - 0.3 % of slip, **0.89 - 0.95 to 1**. Half given back, stop at five sixths, target the extreme: 4.73 against 3.3 - 3.5 %, **1.3 - 1.4 to 1**. That one should be the main cell.
- At equal risk a wider stop has added nothing so far (table of В-368, exit `12/104/42`: 2 % +395 $, 5 % +216 $, 8 % +145 $). The same fills with half the stop show whether it does here.
- **His own case is a loss in this protocol.** From the page's minutes: leg 0.1691 - 0.2137, a third given back 0.1988, stop 0.1840, then 0.1762 before any new high. With the half: 0.1914, stop 0.1765, passed by 0.2 %. Only a fill on the way up, before the top of 05:24, could have won. He has to see that row first.

## 4. Power
Minute bars of 5 - 13 November, 458 coins: 323 events (172 rises, 151 falls) on 55 coins; AKEUSDT, JCTUSDT and AINUSDT hold 39 %. Scaled by the blows of 5 % to all days: about 1 500 a side, 680 and 840 in the halves (model; three bars reach up to 180 s, so rather too many, and before the unfilled).

| to see at 80 %, Holm over 2 | 1 to 1 | 1.5 to 1 |
|---|---|---|
| lots needed for 0.15 R, all independent | 420 | 630 |
| seen in the first half | 0.12 - 0.22 R | 0.14 - 0.27 R |
| seen in the whole period | 0.08 - 0.14 R | 0.10 - 0.18 R |

The right end holds if the lots of one coin-day win and lose together (mean group 3.4). So 0.15 R is about within reach over the whole period and not in each half: «the band off zero in both» would refuse a true 0.15 R in a quarter of the cases at best, and in most of them if the lots cluster.

## 5. Is the random print a fair zero
No. Prints crowd inside the explosion itself, so many draws are the event again; the quiet ones mostly touch nothing in 60 min at a distance of 3 % (by construction, not counted). The zero from the filling print needs no draws. What the explosion adds is shown by the same bracket on slow legs of the same size.

## 6. What is already known
- 127 of the 323 events (39 %) hold a blow of 5 % in one second, the object of H-488 and PS-1494; 20 hold one of 10 %. The other 61 % are new.
- On that object the approach over a minute, an hour and a day does not order the fades: a shuffle gives the same spread in 22 % and 35 % of the draws. Point 4 («our own lots inside an event against those outside») asks it again: a row, no word.
- Along with the new high: -0.55 R, and **-0.27 R [-0.43, -0.11] at the extreme's own price without any cost.** Not the cost, the direction. Later than 10 ms after the bounce it is -0.05 [-0.29, +0.21]. So the ground beyond the extreme, where the targets of 2 and 3 stops and the MACD live, showed no gain on the object these 39 % belong to. The way back **to** the extreme is not measured: that is the new part.
- The fade at the extreme made +0.22 R on both sides. No contradiction: the lot along ends where the fade begins.

## Texts
1. «New here» → «**New here.** Legs of 10 % and more in two minutes, entered by a resting limit on the pullback, out at the old extreme. About four events in ten hold a blow of 5 % in one second, the object of PS-1494; every table is printed with and without them. In PS-1494 the entry along lost 0.27 R before any cost, so the direction is asked here, not the cost.»
2. «Order» → «**Order:** from the event on, one post-only limit at half of the leg given back (beside: a third), moved with every new extreme (4 ms late). A refused one is counted and sent again as in the live rule. Entry, stop and target come from the leg the resting order was made for. Filled when a print of the other side passes it; taken back 10 min after the last extreme. One fill an event.»
3. «Stop … Target» → «**Stop** at five sixths given back (for the third: at two thirds), by a touch, market, the worst print of our own side in the first ms that has one from 4 ms on. **Target**, main: a print beyond the extreme (1.5 to 1). Beside: the third with the same target (1 to 1), 2 and 3 stops, the MACD 12/104/42 on 5-s bars, and the main fills with half the stop. What touches neither in 60 min is closed at the market; its share and its R stand apart.»
4. Point 1, added → «Also blind: orders refused, the jump at the fill in stops, events with a blow of 5 % in one second, lots a coin-day, the three largest coins. 3.1 standard errors of R stand before any mean; above 0.2 R over the whole period the word is «not decidable».»
5. Point 2 → «**Main:** R a lot after costs, by side, Holm over 2, the band of the whole period by 3-day blocks (4 000 draws, seed 1), the wider one with coin-days. The halves, 1 Oct - 8 Nov and 9 Nov - 18 Dec, must have the same sign. Printed also without the three largest coins.»
6. Point 3 → «**Zero beside it, no draws:** a market without memory pays each lot minus (entry - the print that filled it) / (entry - stop) before costs, and wins with the chance (that print - stop) / (target - stop); falls mirrored. Mean R before costs and the share of wins stand beside these two. And the same bracket on slow legs: 10 % made in 10 to 60 min.»
7. Point 4, first sentence → «**The other side at the same moments:** when the along order is filled, a limit goes to the running extreme, the stop a third of the leg beyond it: R a lot, known in time.» Point 5, added → «For the wide stop: mean win against mean loss in %, sides apart; МПУ of the lots that won, in stops, and the share of them that was over half a stop in minus; minutes in minus; the worst loss in R (the slip); lots open at once.»
8. «Worth an engine cell» → «the main cell of a side above zero with the band over the whole period, both halves of the same sign, mean win not below mean loss, and the main fills with half the stop shown beside.»

## Development
- **Speed:** minute bars find the days: a range of 10 % over three bars stands on 108 of about 4 100 coin-days, 2.6 %. The tape is needed only there; the store `/data/bars/m42` holds the other days.
- The lot along and the fade share one price: the extreme. If both hold, one order at the extreme closes the first and opens the second.
- If the main cell fails but the way back to the extreme beats its own zero before costs, the pullback is a place to take the fade's profit, not a place to enter.

## Not checked
- The share of fills, the jump on the real tape and every R: not looked at, on purpose, the days stay unread for H-533.
- The tape of POWERUSDT 7 December was not opened; the case is read from the page's minutes.
- The nine days of November stand in for all 79; the minute bars of the other days were not decoded.

## Reproduce
`/data/klines/binance/*/2026-11-{05..13}.csv` (high against the lows of this and the two bars before, 30 min apart), `lev2/x1/p0/blow-orders.tsv` (cell 1504: 386 of 3 639 blows in these days), `macd-exit/new-highs-main.tsv`, `new-highs.md`.

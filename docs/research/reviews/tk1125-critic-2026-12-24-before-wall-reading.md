# TK-1125 critic, 24.12.2026: the reading of H-537 (PS-1547)

Note: `kb/task/TK-1125/before-wall.md` @ `13168387f` (t3/tk1125-before-wall), tables `before-wall/step1/`, page PS-1547. My counts: stored lots only (`lots.tsv.gz`, `bw-rows.tsv.gz`), under a minute each.

**Verdict: PASS for the first word, FIX for the second, 6 texts.** "Candidate on seen days" is the page's own word and holds against everything I could split. "The wall adds: no" is not the page's word: the page says «not decidable» and "is not a no". Place 0.5 % does not earn more money on the same size; it earns the same money at half the risk.

Scope vs owner words: «либо в этом со стопом, но если сджелки реально охуевше приносят» - mean win 13.00 $ against mean loss 4.70 $, on days already seen. «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе» - exactly what the nearer place changes (section 2). «чет многовато исполнителей не?» - one next page, one pass of the same reader, one word.
Speed first: no new pass over the tape; the next page costs one pass of the existing reader (base 135 s + 29 s, measured) and one build (20 min 27 s, measured).
Drop basis: 2 conditions, 1 checked as detectors, 1 only label (checked: a stop filled better than its price; label: LYNUSDT out).
False positive: 46 % of the money comes from 3 events of 143; without them +0.59 R, so the size of +0.83 R is likely too high, its sign is not.
False negative: "the wall adds" moves from +0.27 to +0.89 R by the way the stops of the false walls are filled; a "no" would bury it.

## 1. Is the reading the page's own words?

**First word: yes.** All six conditions stand in `r-words.tsv` as registered. Two harder splits of my own agree:

| split | lots | R a lot [3-day blocks] |
|---|---|---|
| all | 421 | +0.83 [0.45; 1.27] |
| first fill of a coin and side in 10 min | 216 | +0.98 [0.51; 1.50] |
| later fills of the same blow | 205 | +0.67 [-0.11; 1.12] |
| a stop never filled better than its price | 421 | +0.73 [0.39; 1.17] |

**Second word: not as written.** The page: "«not decidable» is a likely answer and is not a no". Measured +0.27 [-0.23; 0.60], while these lots see 0.78 - 0.93 R. So the word is «not decidable here». The name «a deep stick comes back, the wall is not shown» stays.

**A mix of books in the message to me.** 1 596 $ at 76 $ is the 1x deposit; 3 285 $ for place 0.5 % is the plain sum. Like with like, one 500 $ deposit at 1x (my recount gives the note's 391 lots, 1 596 $, 76 $ exactly):

| place | lots taken | $ | drawdown $ |
|---|---|---|---|
| 0.5 % | 288 of 331 | 2 564 | 90 |
| 1 % | 305 of 359 | 1 606 | 68 |
| **1.5 %** | 391 of 421 | 1 596 | 76 |
| 2 % | 411 of 454 | 1 209 | 83 |

## 2. What pays

**The wall pays through the first second of the stop, not through a larger win.**

| wall (order 1.5 % before it) | stopped in 0.1 s | in 1 s | in 5 s | ever | net of a lot not stopped |
|---|---|---|---|---|---|
| true | 1 % | 14 % | 39 % | 46 % | +4.85 % |
| false, 13 % from the mark | 35 % | 54 % | 68 % | 72 % | +4.55 % |
| false, 11 % | 34 % | 51 % | 66 % | 70 % | +3.88 % |
| false, 9 % | 26 % | 40 % | 56 % | 61 % | +3.15 % |

The row "true" is all 421 lots, the false walls exist on the 15 % coins only.

- **Depth** makes the win: from 9 to 13 % the lots that live bring 3.15 -> 4.55 %, and the true wall lies on that way (4.85 %).
- **The wall** makes the stop: nobody can run through it until the mark steps. The lots that live are over in 9 s (median; nine of ten in 16 s), so one quiet second is worth much.
- **Why the R of the line hides it.** At the false walls 33 - 45 % of the stopped lots leave **better than the stop** by over 0.5 %, about 7 ms after the touch: the sweep runs through the stop and is back before our order arrives. Their stopped lots lose 0.26 - 0.75 R in the mean, at the true wall 0.94 R. If no stop may fill better than its price, the false walls read -0.07 .. -0.25 R, the true one +0.62, and the wall stands **+0.89 R above the line [0.36; 1.38]**. The bounce is on the tape (the price is still there after 1 s), so this is the harsh end; the truth lies between +0.27 and +0.89. A row, seen after R, no word.

**The place 0.5 %: how much is only the smaller distance.** On the same armings (256 fills of both):

| step | R a lot |
|---|---|
| 1.5 %, all 421 | 0.83 |
| 1.5 %, only the 256 filled at both places | 0.56 |
| the same $ move over the smaller stop | 1.10 (**+0.54**) |
| the price nearer by 1 % (net 1.16 -> 2.23 %) | 2.11 (**+1.01**) |
| with the 75 fills only the nearer place has | 1.98 |

So about a third of the gain is division by a smaller stop and two thirds the better price, and the nearer place gives away 165 fills that turned before it, good ones (+1.24 R, 28 % stopped). The two losses are 0.27 and 0.13 R.

**In money there is no gain, in risk there is.** The same 470 $ in every lot:

| place | $ | drawdown $ |
|---|---|---|
| 0.5 % | 3 270 | 125 |
| 1 % | 3 180 | 147 |
| 1.5 % | 3 360 | 194 |
| 2 % | 3 353 | 260 |

The +1.98 R is therefore not "a better place" but "the same money with the stop at half the distance", allowed by the wall. Its price: the worst stop -4.87 R against -3.00, nine of ten within -1.65 against -1.37, and one lot fills the whole deposit.

## 3. What would make it false

**Looked at now**

- **4 December** does not carry it: 64 fills on 20 coins, +0.29 R, 92 $. It drags.
- **Events.** 143 events (10 min apart), 129 of them one coin. Three bring 796 of 1 739 $: 05.10 12:30 (44 lots, PUMPBTCUSDT 27 of them, 386 $), 13.10 19:20 (22 lots on 21 coins, 224 $), 23.10 23:19 (IRYSUSDT, 34 lots, 186 $), GMT+4. Without them +0.59 R; without the best ten +0.47 R (a cut of the best always pushes down). The sign is not one event's.
- **The mark that walks.** Fills with the mark standing +0.83 (304), after a walk over 2 % +0.70 (49, stopped 63 %). No break.
- **The bound of 10 %**: 43 lots on 8 coins, +0.52 R, against +0.28 at the same depth on the 15 % coins without a wall. The right direction, far too few.

**Not looked at by anybody, the heaviest first**

1. **All the coins at once.** The deposit book takes a lot when it is **filled**. Live the orders must already rest, and on the best events they rest on many coins: 21 lots were open together, up to 402 orders rest at once. "Over two in 4.4 % of the time" is an average over calm time; a fill comes in the other moments. How many orders rest **at the ms of a fill** was not counted. If 500 $ holds five of them, the 21-coin event is a different one.
2. **Orders against fills.** 3 538 orders and 12 569 moves a day for 5.3 fills. No tape shows what the exchange does with such an account. The page arms wherever a coin moves 1 % in 1 s, however far from its wall.
3. **4 ms in the worst second of the day.** Every flight in the count is 4 ms, also on 13 October. The orders, the moves and the stops fall into exactly the seconds when the exchange is slowest. The tape cannot tell.
4. **Our order alone there.** The first print goes beyond our price by 0.036 % (median), so the price passes, but how many $ were printed beyond it is not counted. A small sum is a part fill: 242 $ at 1.5 %, 470 $ at 0.5 %. It cuts the size, not the sign.
5. **Liquidations at the wall.** For a resting limit they are ordinary takers. Forced reduction hits the side that has won (shorts in a fall), we are a fresh long: my reasoning, not a count. What it could change is who sells after our fill; nothing in the tables sees it.

## 4. The next page

**One page: can the order stand there.** Blind, seen days, the same reader, one pass; then the frozen cell on new days, which waits for the owner.

| chosen | why it may be chosen |
|---|---|
| main cell 1.5 % / 0.5 %, MACD exit | registered before its count, passed |
| place 0.5 % as the **second** test, read only if the first passes | a reason that is not the money: the same win with half the stop; the fixed order costs no power |
| arming only near the wall | chosen on blind counts, no R |

**Not to be chosen from these rows:** the half-way target, the stop of 0.25 or 1 %, 2 %, falls or rises, the fine step, coins, months, the 60 s of quiet, the wall above the line with harsh stops. They are the same 421 fills cut again.

**Needs new days (closed by `В-358`, only his word opens them):** whether +0.83 R is real; the place 0.5 %; whether the wall adds. Model, if blows are as frequent as in autumn: six months hold about 960 fills and see 0.4 - 0.6 R.

**A page about depth** is what PS-1547 names as the way on. I would not open it now: its best row is +0.43 R at 13 % with 72 % stopped, on the same days. The false walls ride along on the new days as the comparison. This departs from the page's words and must be said.

**The first live check, with the smallest orders,** shows what no tape can: is a post-only limit 13.5 % from the mark accepted at all; how much margin a resting order takes and how many may rest; how late the mark row reaches us and how long an order travels inside a blow; whether we are filled where the tape says so; what a stop gets while the wall stands before it (refused, expired, price); what the exchange does at 3 500 orders for 5 fills. The first two need no blow: ten orders placed and taken back on a calm market. It does not measure R: about 37 fills in 13 events a week. Live orders are money: his word.

## Texts

**1.** In the note replace "«The wall adds»: no." with:
"**«The wall adds»: not decidable on these lots** (+0.27 R [-0.23; 0.60]; they see 0.78 - 0.93 R), and the page says beforehand that this is not a no."

**2.** Under the line of the false walls add:
"Row, after R (critic): at the false walls 33 - 45 % of the stopped lots leave better than the stop by over 0.5 %, about 7 ms after the touch; at the true wall 22 %. With no stop filled better than its price: false walls -0.07 .. -0.25 R, the true one +0.62, +0.89 above the line [0.36; 1.38]. The truth lies between +0.27 and +0.89. Where the wall works: stopped within 0.1 s 1 % against 35 % at the false wall of 13 %, within 1 s 14 % against 54 %; the lots that live earn the same, 4.85 against 4.55 %."

**3.** Under the neighbours add:
"Place 0.5 % on one 500 $ deposit at 1x: 288 of 331 lots, 2 564 $, drawdown 90 $ (main: 1 596 $, 76 $). With the same 470 $ in every lot all four places earn the same, 3 180 - 3 360 $, at a drawdown of 125 / 147 / 194 / 260 $: the nearer place halves the risk and does not add money. Of the step from +0.56 to +2.11 R on the 256 common fills, 0.54 is the smaller distance and 1.01 the better price."

**4.** To "Not checked" add:
"Orders resting at the ms of a fill, and their margin: the deposit book takes lots when they are filled, not when they are sent. $ printed beyond our price. A flight longer than 4 ms inside a blow. 3 538 orders and 12 569 moves a day for 5.3 fills."

**5.** For the owner, one sentence:
«На знакомых днях (1 октября - 18 декабря, измерено) лимитка за 1.5 % до биржевой стенки со стопом 0.5 % за ней дала 421 сделку по +0.83 R, выигрыш 13 $ против проигрыша 4.7 $; это кандидат: новые дни и живой ордер не проверены, а что помогает именно стенка, пока не доказано.»

**6.** The next page, ready to paste:

"# TK-1125: can the order before the wall stand there

**Question.** H-537 passed on seen days with fills taken for granted. How many of its 421 fills could one 500 $ deposit really hold? No new R is chosen here.

**Object.** The 421 fills of PS-1547 (1.5 % / 0.5 %) and the 331 of place 0.5 %, the same reader, one pass.

**Step 0, blind (no R, no $ of result).**
a. At the ms of every fill: orders of ours resting on all coins, their notional; the share of fills kept when 1 000, 2 500 and 5 000 $ of notional may rest and stand (2x, 5x, 10x), the order nearest to its wall first.
b. Arming only when the last print is within 3, 5 or 8 % of the wall: orders and moves a day, the share of fills kept. The narrowest that keeps 95 % of the fills is taken; if none does, the widest.
c. $ printed beyond our price from the fill to 1 s later; the share of fills with less than our size. A fill is worth no more than what was printed.
d. Every flight 20 and 100 ms instead of 4 ms, the mark row still at + 95 ms: the share of fills kept, and of stops touched before the stop order could stand.

**Step 1, one number.** The main cell on what is left after a (5x), b and c together, at 4 ms. «The order can be held» = R a lot above zero with the wider band off zero and at least 70 % of the fills kept. Else: «the candidate is smaller than its fills», the new days are not asked for, and the rows of step 0 say what is missing. Flights of 20 and 100 ms are rows. Tries: 1.

**Step 2, new days: waits for the owner (`В-358`).** Frozen now: 1.5 % / 0.5 %, live MACD exit, arming and margin of step 1. «Holds on new days» = R a lot above zero with the wider band of 3-day blocks and coin-days off zero, and the mean win at least the mean loss. Only then place 0.5 % is read by the same bar. The five false walls run beside, with the stops filled both ways (as printed; never better than the stop): «the wall adds» needs the band off zero in both.

**Beside it, the owner's word needed:** ten smallest post-only orders 13.5 and 14.5 % from the mark on a calm market, placed and taken back: accepted or not, the margin each one takes. No fill is wanted.

Drop basis: LYNUSDT, the owner's word."

## Development

- Best working part: a stop that cannot be run through in its first second. It suits any entry whose stop can be put behind the wall, the live rule included: a label of how many live lots within 3 % of the wall had their stop on this side of it costs one minute on stored tables.
- The nearer the place, the smaller the stop for the same money. If the live check shows that the mark reaches us on time, 0.5 % is the place to grow into; if it comes late, 1.5 % is the one that forgives it.

## Not checked

- The knowledge of the mark, exits by the book, size, exchange limits, bounds: the verifier's, not repeated.
- $ beyond our price and orders at the ms of a fill: not in the stored rows; asked for in text 6.
- The fees (0.049 % round trip) are taken from the note.
- My splits were made after R was seen; they test the reading and choose nothing.

## Reproduce

Files `step1/lots.tsv.gz` and `bw-rows.tsv.gz` @ `13168387f`. Events: fills sorted by time, a new event after 10 min without a fill. Common fills: the same coin, side and arming ms at both places. Same size: 470 $ x net of the lot. Harsh stop: R of a stopped lot = min(R, -1). Line: least squares over the lots of the five false walls, read at 15 %; band by 400 draws of 3-day blocks (coin-days give [0.46; 1.30]). The same script gives the note's own +0.27 with [-0.21; 0.62].

# TK-1125 critic: the spec and the launch page as a text to write a live robot from, 31.12

Read: `kb/task/TK-1125/spec-v10.md`, `kb/task/TK-1125/launch.md` @ d7f6bbb27, PS-1575, L-1235, the critic's records of 27, 28, 29 and 31.12, the code of `limit_sale`. A verifier rebuilds single trades at the same time: not here. C is touched only where version 4's robot meets it.

Owner: «Сначала проверь спеку стратегии финальной.» · «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» · «не забывай проверять себя в спеке на хуйню» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

**Verdict: FIX, texts only. READY WITH THE 14 SENTENCES OF SECTION 6. The best row stands: version 4 with the launch brake, 4 ms, 7.1 / 1.98 / 4 362 | 7.1 / 2.15 / 1 366, and 9.09 / 1.82 / 2 164 on 2025. No contradiction found moves these figures.**

Three things worth more than the rest:

1. **The robot can be simpler at no price.** No second send after a refusal, and 1 s of life for still coins too: 7.2 / 2.02 / 4 350 | 6.4 / 2.20 / 1 389.
2. **The 57 - 64 $ lot is not a still-coin disease.** One lot of 1 075 still sticks read. Losses over 20 $: 3 of 1 075 on still coins, 6 of 3 180 on the list. A ceiling on still lots costs $ and buys no fall.
3. **The day a coin is listed is the understated look ahead:** «a few lots, not counted» is 27 | 3 lots a grid and 75 | 14 $.

**How it was counted.** My replay of the stored 4 ms lots (`/dev/shm/tk1125-day30/rows/tables`, the sealed 2025 table for counts), page's rule: fill order, 500 $, brake set at the send. Gate: 7.11 / 1.98 / 4 362 | 7.14 / 2.15 / 1 366, equal to the page. All rows: largest fall % / risk-reward / $; with the launch brake; mean of four grids. Ranges: February - July | August - September | 1 October - 18 December | 19 - 30 December 2026, all seen. Figures in `tk1125-critic-2026-12-31-spec-final.tsv`. Measured, not verified by a second reader.

## 1. Contradictions

| # | where | the two readings | take, and why |
|---|---|---|---|
| 1 | spec 8.3 against PS-1575 | the page: x1 is the default, the owner chooses. PS-1575: the version goes on «with both borders doubled if F is kept», and F was kept. L-1235 says only «in the robot both borders are a setting» | **x1.** F was measured without the brake; beside it x2 costs 24 \| 18 \| 8 % of the $. It departs from the registered route, so it needs his word in a card, not a default |
| 2 | spec 8.3, `launch.md` §6 against §5 | the border is chosen «before step (d)»; but the size module M5 and the live book already work at (c) | choose **before (c)** |
| 3 | spec 8.3 against `launch.md` §1 row 3 | no book = full size; «what the robot does then: not decided» | **full size**, as in the backtest: section 2, row 5 |
| 4 | spec 15 against `launch.md` §5 | a sound robot is called in 3.0 \| 25.3 % of histories; 2.4 \| 0.4 % | **2.4 \| 0.4 % at 6 ms, 0.0 at 4 ms.** 3.0 \| 25.3 belongs to the won-share line, which is only logged |
| 5 | spec 9.4 against `launch.md` §1 row 7 | the stop waits for the news of the fill; the stop is armed by the print that fills us | **the launch page's.** It is earlier and safe: a close of a lot we do not have is refused. `launch.md` §5 must add it to the allowed differences, or (a) and (b) report a fault that is none |
| 6 | spec 13.1, `launch.md` §1 row 3 against spec «C» | the 500 $ are judged at the fill, resting orders hold nothing; a robot must judge at the send, every order holding its room | **at the send.** Price -27 \| -54 $ (`robot-room.md`) |
| 7 | spec 1.2 against 1.3 and `launch.md` §2 | a first day takes its own day's step; no step = not listed (and so may enter as a still coin by 1.6); not traded, or a rule | **not traded at all**: section 2, row 3 |
| 8 | spec 5.2, 9A, 10.1 against `launch.md` §3 | prices rounded to the 80 % step; to the exchange's `tickSize` | **`tickSize` for every price sent**, the 80 % step only for the list |
| 9 | `launch.md` line 1 against step (d) | fixed 500 $; «частичный компаунд» (position up to 1 000 $) | **fixed 500 $** until the page's own «positions up to 1 000 $: not counted» is counted |
| 10 | `launch.md` line 2 | «fall to plan with: 107 $ (21 %)» stands in a plan with the brake; it was counted on 27.12, before the brake existed | with the brake and room for that lot: **55 $ (10.9 %)** as the brake stood that day, **83 $ (16.7 %)** if it goes at full size, about 90 by the book's own levels (arithmetic). 107 is the no-brake number: say so |
| 11 | spec 14, «Ours» | the second step «does nothing on the seen days» | it acts: 20 \| 0 \| 22 \| 0 lots a grid go at a quarter. What does not move is the fall. On 2025 about 134 of 1 360 lots |
| 12 | spec 4.2 against `launch.md` §1 row 1 | several connections «each read in its own order»; «first heard wins» | both: a print counts once, by its trade id, when first heard; a ms is closed by the first connection that shows a later ms |

The brief's «L-1235 says written to F» is not so: the registration says it, L-1235 says a setting.

## 2. One trade as the robot meets it

| # | moment | the backtest | the simplest safe rule | $ at stake, a grid |
|---|---|---|---|---|
| 1 | 00:00 UTC | D-1's step is known at once | count D-1's prints as they come; trade on yesterday's list until the new one is ready, at most 5 minutes. A robot started without a whole D-1 does not trade before the next midnight | the first 5 minutes: 6 \| 1 \| 2 \| 0 lots, 26 \| 0 \| 19 \| 0 $ |
| 2 | the 80 % rule | counted on the archive's joined prints | the robot hears raw prints: a coin near the border can change sides. Compare the two lists at (a), daily | not counted |
| 3 | listing day | trades it on a step from the same day | **no order until the coin has a whole D-1**, neither as a list coin nor as a still one | 27 \| 0 \| 3 \| 0 lots; without them 4 287 \| 1 264 \| 1 352 \| 135 $, falls equal |
| 4 | room | judged at the fill | at the send: open lots + resting orders + this one <= 500 $, else not sent, not kept for later | -27 \| -54 (page) |
| 5 | no book at the send | not refused, not shrunk | the same: full size, and a line in the log. List orders with no book not sent at all: -47 \| 0 \| -14 \| 0 $. The whole depth feed lost, every order full: 7.7 / 1.96 / 4 634 \| 5.7 / 1.87 / 1 343 \| 7.5 / 2.08 / 1 334. **A lost depth feed is no danger** | 0.6 points of fall at most |
| 6 | order under 5 $ | taken | no order under 5 $ after rounding the coins down. A take under 5 $: no take, all by the exit | under 5 $: 6 \| 6 \| 0 \| 0 lots, 0.3 $; a list order under 15 $: 9 \| 12 \| 0 \| 0 (at the brake's quarter 26 \| 32 \| 1 \| 0) |
| 7 | the send's answer does not come | never happens | the order counts as resting: cancel by our own id at its time, ask its state, send no other for that blow | not counted |
| 8 | partial fill | whole, in one ms | one lot: every fill message adds coins. The price is the same (our limit), so **the stop never moves**. The rest stays until 1 s after arrival. The take is a third of what is filled when the entry has ended. A stop or colour exit cancels the entry's rest first | the full order against the cut one: for us, 88 \| 23 (page) |
| 9 | fill while the cancel flies | the lot is dropped | it is a lot like any other. An order is dead only by the exchange's answer | +18 \| -5 (page) |
| 10 | two fills in one ms | dealt by coin name | nothing to do if room is held at the send | 2 \| 0 \| 0 \| 0 pairs |
| 11 | same coin and side again | allowed at another price | one lot or order a coin and side. **It has never happened:** the longest hold is 52.8 s, the quiet 60 s. The other side of the coin does stand beside: 3 \| 7 \| 3 \| 0, hedge mode | 0 |
| 12 | the stop crossed before we hear of the fill | sold at fill + 8 ms | armed by the first print past our price; if the close is refused (no position yet), again at the fill message | 162 \| 74 \| 71 \| 10 lots, -265 \| -128 \| -144 \| -21 |
| 13 | the order at the stop | takes at arrival if the price is there, else rests 100 ms | **one plain limit at the level, not post-only.** Post-only would be refused in just the good case | 9A in all: section 3 |
| 14 | the take still stands when the lot leaves | cut at the exit's ms | cancel the take and sell **the lot less the take's coins** at once; the take's unfilled coins go by market on the cancel's answer. In hedge mode an order over the position is refused whole and the lot would stay | a take print within 8 ms before the exit: 18 \| 16 \| 13 \| 2 lots |
| 15 | a market order past the price band (10 - 15 % for 312 of 332 coins) | filled whole | what is left goes again at once until the exchange shows a zero position | -80 \| -25 (page) |
| 16 | silence on all connections | none | after 1 s: cancel everything, sell everything, no send before the warm-up is whole again. The watcher does the same from outside | fall at 1 s 8.7 \| 9.8 %, at 60 s 36 \| 14 % (page) |
| 17 | late news | 4 ms always | send anyway and log it: at 12 ms the $ are still +1 092 \| +245, at 16 ms +781 \| +461 (old refusal rule). Later than 16 ms is not counted: no send | the page's table of roads |
| 18 | restart | no gap | the brake's sum, top and two marks from disk; close-all first, its results into the sum; then the warm-up, 17 minutes, which also covers the lost 60 s | not counted |
| 19 | where the brake and the switch-off line begin | at the first lot of a range | at 0 with the first lot of (c), in shares of the deposit of that step; it goes over to (d) unchanged. The 20 lots and the 100 small ones count from there | - |
| 20 | trading halted, contract settled | none held | `exchangeInfo` once a day and the answer's error code: no send unless `TRADING`, none on a coin with a settlement date set. A lot caught inside costs at most its whole size, 385 $ (arithmetic) | **48 of the 334 coins of our lots carry the status `SETTLING`** in the file of 28.12: contracts leave often |

## 3. Synthetics

**Can go; price = the row without it against 4 362 | 1 264 | 1 366 | 135 $, falls 7.1 | 5.9 | 7.1 | 5.6.**

| what | without it | why it can go |
|---|---|---|
| **the second send after a refusal (6.4, 6.5, `H9`)** | 7.1 / 1.98 / 4 380 \| not joined \| 7.1 / 2.16 / 1 372 \| not joined | it **loses** money: 9 \| 4 lots, -17 \| -2 $ raw. A whole branch without a limit on the count of sends |
| **the second MACD after the send (12.1 for still coins)**: 1 s for all | 7.2 / 2.01 / 4 332 \| 5.7 / 1.85 / 1 265 \| 6.4 / 2.19 / 1 390 \| 4.5 / 2.17 / 138 | one clock for both classes; -30 \| +1 \| +24 \| +3 $ |
| ten a side, one a price (7.2) | never acted | one lot a coin and side says it |
| `min(500, ...)` in 8.1 | never acts: the largest order is 384.9 $ | leave as a guard, it is no rule of the strategy |
| stop floor 0.3 %, cap 5 % (9.1) | 0 and one lot (page) | dead |
| the brake's second step | 7.1 / 1.98 / 4 400 \| the same \| 7.1 / 2.15 / 1 406 \| the same | costs 38 \| 40 $ and no fall here. On 2025 it worked on about 134 lots and what it did there is not read. Free to keep, nothing lost by dropping |
| BABYUSDT, the print cap, the four grids, R5's bands | - | the backtest's, not the robot's: one line at the top of the spec should say so |

- **The first two together: 7.2 / 2.02 / 4 350 | 6.4 / 2.20 / 1 389.** The smaller robot is as good.
- **The second MACD could go whole:** the bounce at most 2 s after the blow, the order 1 s: 7.2 / 2.02 / 4 275 | 6.4 / 2.22 / 1 379. What the clock removes is priced; the sends it would add are not (5 of 100 waves end within 3.2 | 2.9 s, 1 of 100 within 1.7 | 1.2 s). He dislikes timers («таймер мне совсем не нравится»): his choice, not ours.
- **The thin-book factor is weak beside the brake.** Without it 7.7 / 1.96 / 4 634 | 5.7 / 1.87 / 1 343 | 7.5 / 2.08 / 1 334 | 5.6 / 2.11 / 131: +272 | +79 | -32 | -4 $ for 0.6 | -0.2 | 0.4 | 0 points. It is the only reason for a live depth feed at the send. Keep it by the frozen text, but it is the first to drop if the depth feed is late or costs weeks.
- **The take buys fall, not $.** Without it 7.8 / 1.90 / 4 290 | 7.5 / 1.84 / 1 144 | 7.0 / 2.12 / 1 386 | 5.6 / 2.39 / 132. Keep; it is not needed before (c).

**Must stay:** the limit at the stop (all by market: 7.6 / 1.68 / 3 908 | 9.4 / 1.60 / 990 | 7.2 / 1.67 / 1 105 | 5.9 / 1.91 / 122); the brake's first step (without: 10.1 | 6.8 | 9.5 | 6.6 % of fall); the still coins (without: 2 750 | 827 | 1 020 | 148 $, falls 5.9 | 6.6 | 5.8 | 4.2); 5 % and 1 s, the bounce, 0.05 %, the quarter, the exit MACD (neighbours on the page).

## 4. The lot that loses 57 - 64 $

**ROBOUSDT long, 4 September, 12:30:11 UTC (the hour of the US jobs report), 380 $.** Planned 4.8 $. The price fell 7.4 % under the fill within 10 - 20 ms: a market order at once is **-28.7**. The limit waited its 100 ms and then found 11 $ of bids within 10 %: **-57.5**. The tape's last print would have given -14.

- **So: 24 $ the jump, 29 $ the wait into an empty book.** The 64 is the same sale by the book's own levels. In life the price band (15 %) would leave a part unsold, and buyers were back above the stop at +210 ms (record of 27.12).
- **The coin's other lot** (15 March) had 267 000 $ within 1 % at its exit. The hole is of that moment, not of the coin.

| sticks, all five ranges (2025 as a count) | read | losing | over 10 $ | over 20 $ | over 30 $ |
|---|---|---|---|---|---|
| still coins | 1 075 | 437 | 21 (2.0 %) | 3 (0.28 %) | 1 |
| the list, both sides | 3 180 | 1 391 | 41 (1.3 %) | 6 (0.19 %) | 1 |

- **What makes a loss over 10 $:** still coins: planned 105 $, the jump before any order of ours 167, the wait 69. The list: 205 / 260 / 198. The list's worst are YBUSDT -34.7 $ (-16.7 at market at once) and 0GUSDT -26.7 (-12.7), both 2025.
- **An order larger than the $ within 5 % of the best at its sale:** 0 | 2.25 | 0 | 0 lots a grid, and 7.25 on 2025 (18 of its 29 lots on 10 October).
- **Pricing is not the culprit:** without ROBOUSDT and three lots of 22 August the empty-book charge touches nothing on 2026.

**A ceiling on a still lot (a label):**

| at most | February - July | August - September | 1 October - 18 December | 19 - 30 December |
|---|---|---|---|---|
| none | 7.1 / 1.98 / 4 362 | 5.9 / 1.82 / 1 264 | 7.1 / 2.15 / 1 366 | 5.6 / 2.20 / 135 |
| 300 $ | 7.7 / 1.97 / 4 228 | 5.6 / 1.81 / 1 227 | 7.1 / 2.13 / 1 349 | 4.9 / 2.28 / 139 |
| 200 $ | 7.1 / 1.94 / 3 872 | 7.2 / 1.81 / 1 149 | 6.6 / 2.08 / 1 287 | 4.2 / 2.47 / 152 |
| 100 $ | 6.3 / 1.91 / 3 366 | 6.0 / 1.77 / 1 047 | 6.1 / 2.06 / 1 165 | 4.2 / 2.68 / 150 |

- **No ceiling.** 200 $ costs 11 | 9 | 6 % of the $. At 250 $ and under the ROBOUSDT lot finds room and enters: the fall of August - September grows to 8.2 %.
- With room for that lot and no ceiling: 10.9 / 1.90 / 1 194. The brake stood at a half that morning, by luck.

## 5. Known only afterwards

**Missing, two:**
1. **A send with no picture of the book is never refused and never shrunk** (6.3, 8.3). For us: 38 | 3 lots, 79 | 20 $ (record of 29.12). On 2025 the registered row without such sends is 2 458 $ for 2 655, no brake: 7 % of the $. On 2025 all of them stand on a coin's first day in the store (212 of 212 moments, record of 31.12).
2. **A record of the archive joins up to 100 ms of fills under the first one's stamp.** The page says it under «Words», not in the list. The coins that fill the take, the limit at the stop and the cap of 8.2 are partly later than their stamp. For us in the take and the limit, $ not counted.

**Understated, one:** «a coin's first day takes its own day's step: a few lots, not counted». By the exchange's listing dates: 27 | 0 | 3 | 0 lots a grid, 75 | 0 | 14 | 0 $ with the brake. It is the same day as point 1: rule 3 of section 2 closes both.

**Right, and 2025 says something new about the largest item.** Fills within 4 ms carry 59 | 62 | 68 % of the $ in 2026 (brake), the first ms alone 20 | 39 | 53 %. On 2025 it is 20 % within 4 ms and 6 % in the first ms (my count; 19.6 % in the record of 31.12), and by lots 22 % within 4 ms against 52 - 62 % in 2026. On those days the strategy leaned on the fast fills three times less. **Why is not known:** another market, or an archive that joined prints in another way (missing point 2). Until that is counted 2025 is no proof that the fast fills are not needed. The live count of step (b) stays the judge.

Small and said nowhere: the brake hears a closed piece some ms late, 0 - 1 $ (29.12).

## 6. The sentences

For `spec-v10.md`, a new section «The robot, where it differs from the backtest»:

1. The hand-removed fill, the print cap of 8.2, the four grids and the charge of an exit without a book are the backtest's; the robot has none of them.
2. Every price sent is rounded to the exchange's `tickSize`; the 80 % step only makes the list.
3. A coin without a whole previous day is not traded, neither as a list coin nor as a still one; a robot without a whole previous day waits for the next midnight; yesterday's list holds until the new one is ready, at most 5 minutes.
4. No send unless the contract is `TRADING` with no settlement date set.
5. The 500 $ are judged at the send: open lots, resting orders and this one; what does not fit is not sent and not kept.
6. One lot or order a coin and side.
7. No book at the send, or no depth feed: full size, written to the log. The border is x1 until the owner says otherwise, his word before (c).
8. A refused order ends that blow: no second send. (A change of the rule: -17 | -2 $ raw stood on it.)
9. An order lives 1 s from the exchange's stamp of its answer, on still coins too, and is dead only by the exchange's answer; a later fill is a lot like any other. (A change of the rule for still coins.)
10. All fills of one order are one lot; its stop stands from the first of them and does not move; the take is a third of what is filled when the entry has ended; an order or a take under 5 $ is not sent.
11. The stop is armed by the first print past our price; if the close is refused, again at the fill message.
12. The order at the stop is one plain limit at the level, not post-only, for the lot less the take's coins; at 100 ms it is cancelled and the rest goes to market. Any exit first cancels the entry's rest and the take. What the exchange leaves unsold goes again until the position is zero.
13. All connections silent for 1 s: cancel all, sell all, warm up again. News later than 16 ms: no send.
14. The brake and the switch-off line start at 0 with the first lot of (c), in shares of the step's deposit, live on disk, and take in the lots closed at a restart.

**8 and 9 change the frozen text.** If they are not wanted, H9 and 12.1 stay as written and the other twelve are enough.

Repairs of existing lines:

- `spec-v10.md` 15: «in 3.0 % of February - July histories and 25.3 % of October - December ones» -> «in 2.4 | 0.4 % at 6 ms and 0.0 % at 4 ms (`launch.md` §5; 3.0 | 25.3 % is the won-share line, only logged)».
- `spec-v10.md` 14: «does nothing on the seen days» -> «does not move the fall on the seen days (20 | 22 lots a grid at a quarter, -38 | -40 $); on 2025 about 134 of 1 360 lots». The same in the row «brake 7 / 3.5 %».
- `spec-v10.md` «Known only afterwards»: the two rows of section 5; «a few lots, not counted» -> «27 | 3 lots a grid, for us 75 | 14 $».
- `launch.md` line 2: «107 $ (21 %)» + «counted without the brake; with it 55 $ (11 %) as that day went, 83 - 90 $ (17 - 18 %) if the lot goes at full size».
- `launch.md` §1 row 3: «what the robot does then: not decided» -> «full size; every order full costs 0.6 points of fall at most».
- `launch.md` §5, allowed differences: add «(9) the stop armed by our own print (§1 row 7)»; with sentences 8 and 9 also «(10) no second send, (11) 1 s of life on still coins».
- `launch.md` §6 and `spec-v10.md` 8.3: «before step (d)» -> «before step (c)».

## Development

- **What works and why:** the income stands on which sticks, on being there in the first ms and on the limit at the stop. Everything the robot can lose is around these: that is why two rules go at no price.
- **Next:** (0) why a 2025 order fills later: the gaps between the prints of one stick, 2025 against 2026, a small count in Rust. (1) the robot of sentences 8 and 9 as the core's own row beside version 4, both from step (a), so the simpler one is chosen on new days; (2) the market sale after the 100 ms in slices no deeper than 5 % under the last print: it touches only the empty-book lots, wants a small pass in Rust; (3) the jump itself: 167 of 341 $ of the still coins' large losses are gone before any order can stand. Does the minute of a scheduled US release mark them? One lot is not a sign; count all five ranges.
- **Outsiders kept alive:** no thin-book factor (+272 | +79 $ against -32 | -4); the brake with one step; the bounce clock of 2 s in place of the second MACD.

## Axes and attack on this record

- False positive: of version 4's $ the last quarter holds 23 | 21 %, the best month 27 | 56 %, the ten best sticks 5 | 16 % (record of 29.12, no brake). Mine: the +18 | +6 $ of «no second send» stand on 9 | 4 lots a grid: read it as «costs nothing», not as a gain.
- False negative: steadier rows with less $: still lots at most 100 $, falls 6.3 | 6.0 | 6.1 % for -23 | -17 | -15 % of the $; no still coins 5.9 | 6.6 | 5.8 % for -37 | -35 | -25 %.
- Drop basis: 4 conditions, 2 checked as detectors, 0 only label. Checked by what they throw away: no second send, 1 s for still coins. They reject and are not checked as detectors: no trade on a listing day (closes a look ahead, 75 | 14 $), no send on a contract being settled.
- Cell: «the text is enough to write from, with the sentences» = true plus for the entry; the exits' order handling (rows 8, 13, 14) is untested until the drill (a2).
- About ten forms were tried for sections 3 and 4, all on seen days; none is adopted here.
- «No second send» is not joined for August - September and 19 - 30 December: the order lists there have another cell name.
- 2025: only counts of stored lots, no new row. My re-deal of the registered row on the doubling's table gives 9.10 / 1.79 / 2 097 for 9.09 / 1.82 / 2 164, so «about 134 lots» is rough.
- The listing day comes from the stored `exchangeInfo` (332 of 334 coins). Two calls that listed the tick store's file names beside a Python script were refused by the project's hook; that route was dropped.
- The order-size counts under 5 and 15 $ are after the print cap, which a robot does not have: fewer in life.

Scope vs owner words: «проверь спеку стратегии финальной» -> sections 1, 2, 6; «нет ли дебильных синтетик» -> section 3 with the price of each; «просадка и риск ревард» -> in every row; «ищем взлом» -> the simpler robot and Development. Nothing beyond the six items.
Speed first: no engine run; stored lots replayed in 1 - 3 s a table of rows, under 1 GB on srv.

## Not checked

The 80 % rule on raw against joined prints. The $ of the joined records in the take and the limit. The settlement date's lead time. `launch.md` §2's line numbers against today's tree. The 7 ms road of 2025. C's own robot sentences.

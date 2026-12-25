# TK-1125 critic: against the thin twin (H-564), the page before any $, 25.12.2026

**Verdict: STOP as written. At the page's own 8 ms, on the open half, 2 638 orders are filled: in 505 the deep price stood, in 1 567 it had gone 0.25 % and more against us, in 714 of these 0.5 % and more. At equal size (500 $ and more beyond our price): 371 against 1 039. This is not "it loses": no $ of a lot was opened. What is left alive is D 1 % at 4 ms, and one count from the books decides it.**

Read: `usdc-pair-trade-draft.md` @ ff4b7e254, `usdc-pair.md`, `report.md`, `clock.md`, `gaps.tsv` @ 0172c15e3, `В-368`, `В-372`, the ban in `tk1127-critic-2026-12-25-notice-trade.md`.

Scope vs owner words: «либо где огромный винрейт типа 90%+» - with F held still after the fill, 43 of 100 lots of this page can end in plus at 8 ms, 57 at 4 ms, 76 with D 1 % at 4 ms (model); «таймер мне совсем не нравится» - no clock is in the rule, kept; «поверхностные выводы ложно положителные ложноотрицательные не нужны» - both errors are named with a count below; «искать взлом рынка в другом месте» - the place is new, the trap (a resting order that is late) is the one we know.
Speed first: one pass of 73 s on 4 threads over 1 458 coin-days (257 million USDT rows, 73 million USDC rows), run three times (a wider table, then one decision a ms); all other numbers from its rows in seconds.

Code and all tables: `kb/task/TK-1125/usdc-trade-critic/` (`fills.rs`, `agg3.awk` - `agg6.awk`, `out.txt`); rows on srv `/data/tk1125/critic-small/usdc/v3/fills.tsv`. Open half only, 40 days, 38 coins, PNUTUSDC out from the minute of the ban. Blind: prices up to the ms of the fill, nothing after it.

## 1. The gate: taking PNUTUSDC out is allowed, calling the gate met is not

- The ban is the exchange's (new positions forbidden from 15 December 11:15 UTC), known to a trader at that minute, the same rule for every contract. By the minute it takes out 244 gaps and leaves 734, WLFIUSDC 20.3 % (measured on `gaps.tsv`); the same 734 as by whole days.
- The answer does not hang on it: without the whole coin the gate is met too (726 gaps, 20.5 %).
- But the gate was fixed before the count, and it was missed: 25.8 % against 25 %. The page may go on by a decision that says so, not by a gate read anew.

## 2. The fills the count did not see (decides the page)

Measured, D 0.5 %, order moved at D / 5, 8 ms late. "Edge" = how far our price lies from F at the ms of the fill.

| the deep price, last 8 ms (and 100 ms) | fills | with 500 $+ beyond | mean edge, % | the way out already true at the fill | in the second of a USDT stick (2.5 % / 5 %) |
|---|---|---|---|---|---|
| stood (under D / 4 in both) | 505 | 371 | 0.469 | 0 | 9 / 1 |
| gone with us | 188 | 79 | 0.596 | 0 | - |
| gone against, under 0.25 % | 378 | 258 | 0.362 | 0 | - |
| gone against 0.25 - 0.5 % | 853 | 536 | 0.110 | 579 | 45 / 10 with the next row |
| gone against 0.5 % and more | 714 | 503 | -0.281 | 705 | - |
| all | 2 638 | 1 747 | 0.131 | 1 284 | 111 / 25 |

Check of my reader: the count has 381 «stood» gaps on the same days (329 of 500 $+) against my 505 (371); an order may stand up to D / 5 nearer, and no 10 s of quiet are asked. Rows are by the last 8 ms at every delay.

- **Bad against good at equal size: 1 039 to 371; to 708 if every fill that is not bad is called good.** The rule of the brief says STOP.
- **At 4 ms:** 1 970 fills, 496 stood, 833 gone 0.25 % and more. At equal size 574 to 362, or to 729. So the clock turns the wider reading, not the narrow one.
- **What no tape can show.** The deep price went through our standing order by over 0.1 % in 1 763 episodes (a coin and side, 1 s apart); in 818 of them no USDC print beyond our price came within 1 s. At 4 ms: 1 021 of 1 604. Whoever is faster than we are may sell to us there; the page counts zero. All are bad (0.16 - 0.17 % through on average). With them the bad outnumber the good at 4 ms in every reading: 1 854 to 1 137. This is an upper bound: that they would be hit is not measured.
- **The sticks are not where the losses sit.** 25 of 2 638 fills lie in a second with a USDT range of 5 %, 111 with 2.5 %. The bad ones come in plain jumps of 0.3 - 1 %. The trap of the page is misplaced.
- **Pulling back when the deep price stirs does not save it:** in 759 of the 1 567 bad fills the USDT range of the second before the last 8 ms was under 0.1 %. Half come out of the blue.
- **What the plan leaves (model, F held still after the fill, way out at D / 3, fee 0.04 %, half a price step):**

| D, delay | fills | plan, $ in 40 days | % of $ filled | lots in plus | 500 $+: not gone / gone half of D | pierced with no print |
|---|---|---|---|---|---|---|
| 0.5 %, 8 ms | 2 638 | 501 | 0.049 | 43 % | 708 / 1 039 | 818 |
| 0.5 %, 4 ms | 1 970 | 731 | 0.096 | 57 % | 729 / 574 | 1 021 |
| 0.3 %, 8 ms | 11 696 | -94 | -0.002 | 34 % | 2 580 / 4 391 | not counted |
| 1 %, 8 ms | 306 | 313 | 0.271 | 64 % | 116 / 79 | 211 |
| 1 %, 4 ms | 232 | 317 | 0.382 | 76 % | 114 / 25 | 208 |

  From this the exit in a swept book, the deep price running on, and the pierced orders are still to be paid. 818 pierced orders at 500 $, 0.16 % through and the fee cost 829 $ (model): more than the whole plan. The same at 4 ms (1 082 $ against 731) and at D 1 %, 4 ms (350 $ against 317).

## 3. Clock and lateness: 4 ms, one truth

The live strategy counts 4 ms from the print to the order at the exchange, news included. The owner's word is the whole delay: «у нас же задержка 4мс» and «4мс даже длинная задержка для колокации» (`В-372`). 8 ms doubles it for this page alone. Headline 4 ms, 8 ms a row. The verdict does not rest on it (item 2, the narrow reading and the pierced orders). USDT rows are joined within 100 ms and stamped by their first fill; the first print at a new price is exact, so a jump is not late here.

## 4. The exchange's limits

- **Counting:** a change of an order counts 1 in the 10 s and 1 in the minute ([Binance, Modify Order](https://developers.binance.com/docs/derivatives/usds-margined-futures/trade/rest-api/Modify-Order)). Two orders a move.
- **38 coins, move at D / 5:** 12 orders in 10 s at the middle, 124 at the 99th, 10 778 at the busiest. Only 0.15 % of the 10 s windows are over 300. **But the fills live there:** 815 of 2 638, and 228 of the 505 good ones. With one move a coin in 8 ms: 786 and 224. Move at 0.2 %: 575 and 183.
- **The silent deep contract:** the USDT contract is silent for over 1 s in 48 % of the coin-hours. Taking orders down and up again makes 1.78 million orders a day; 57 % of all minutes go over 1 200. It would save 47 fills. The clause cannot stand.
- **Margin (arithmetic):** at 20x one side of 38 coins needs 950 $, the deposit is 500 $. 20 coins take all of it and leave nothing for a loss. No bracket was read.
- **What exists within the limits:** the 20 coins of the largest turnover, 1 174 fills at 8 ms, 844 outside the crowded windows: 244 good or middling against 449 bad at equal size. At 4 ms 509 fills, 247 against 172, plan 225 $ in 40 days before the exit is paid. 5 coins fit almost always (8 of 191 fills in a crowded window), with 38 good fills in 40 days.
- **"The rest is counted as not taken":** nearly fair. 48 fills came within 8 ms of another coin's, at most 3 in one 8 ms (1 500 $ on a deposit of 500 $). But at most 22 in one second: every other order must be taken down at the first fill.

## 5. The way out

- **It is true at the fill in 1 284 of 2 638:** the thin price that filled us already lies within D / 3 of F, because F came down to it. Those lots are closed 8 ms later at a loss by the rule for a gain.
- **It can pay only when our price lies over 0.207 % from F at the fill** (D / 3 + fee 0.04 %): 1 152 of 2 638.
- **Gain is not loss (`В-368`), model:**

| edge at the fill | gain at (a) | loss at (b), at least | won lots needed |
|---|---|---|---|
| 0.47 % (deep stood) | 0.26 % | 0.24 % | 48 of 100 |
| 0.25 % | 0.04 % | 0.46 % | 91 of 100 |
| 0.11 % (gone 0.25 - 0.5 %) | -0.10 % | 0.60 % | no share is enough |

  "At least": at (b) the thin price is still over D / 3 beyond F. So "loss planned = gain planned" is true for one fill in five.
- **The first book 8 ms after the return** is right as a clock and unread as a price: at the middle the return comes 5 ms after the sweep, so the book is about 13 ms old. The plan at 8 ms bears 0.049 % of slippage, half a price step already paid. The mean price step of the fills is 0.019 %, so 2 - 3 steps eat it.

## 6. Who else rests there

- In 134 of the 505 good fills no more than 500 $ was printed beyond our price: we alone would have ended the sweep. For these the tape says nothing of a return from our price.
- 207 had 5 500 $ and more beyond it: ten others like us still leave us a fill. So about 4 of 10 good fills are safe from the neighbours, 1 of 4 is ours alone.
- He who rests at 0.45 % is filled first and takes the good ones; the bad ones reach everyone. My reasoning, not measured: with company the share of bad grows.

## 7. Power (model)

- 2 638 fills are worth 120 coin-days and 10 blocks (largest block 462). With a spread of about 0.4 % of a lot, 80 of 100 are seen from 0.39 $ a lot (0.10 % of the $ filled). The plan before the exit is 0.05 % at 8 ms and 0.10 % at 4 ms. **The page could not tell its own best case from zero.**
- D 1 %, 4 ms: 62 coin-days, spread about 0.8 %, seen from about 1.0 $ a lot; the plan is 1.4 $.
- One word is right. The halves are right; block 27 is one day (18 December). WLFIUSDC's night (28 November) lies in the shut half.

## 8. What the page asks too much of

Twenty-five rows and five counts for one yes or no. The smallest first run has no $: text 3.

## Texts

1. **Head of the page, new second line:** "STOPPED 25.12 before any $ (critic): on the open half at 8 ms 1 039 fills of 500 $+ came after the deep price had gone 0.25 % against us, 371 while it stood. No $ of a lot was opened; the shut half is unread. Not a verdict on the gaps: they are there (`usdc-pair.md`)."
2. **«Seen before this page», the gate:** "The gate was missed as fixed (PNUTUSDC 25.8 % against 25 %) and stays missed. The coordinator goes on by decision: the concentration it guards against is gone both with PNUTUSDC out from the minute of the exchange's ban (734 gaps, WLFIUSDC 20.3 %) and with the whole coin out (726, 20.5 %)."
3. **The next step in place of the $ (a count, one word):** "**The pierced order.** D 1 %, 4 ms, open half, the 38 contracts. For every episode in which F went through our standing order by over 0.1 % and no USDC print came beyond our price (208 on the 38 coins): the USDC book of that second. Hit = before our move arrives the best opposite quote stands at our price or through it. **«The stale order is hit»** = in more than half of the 208 (half cost 175 $ of the plan's 317 $, model). Yes: D 1 % waits for a faster order or another way in. No: a $ page for D 1 % may be written. Cost: about 208 coin-hours of books, 0.5 MB each."
4. **«The rule», lateness:** "A print of the deep contract acts on the order at the exchange **4 ms later**, news and flight together, as in the live strategy (`В-372`). 8 ms is a row."
5. **«Object»:** strike "a minute in which the deep contract has not printed for over 1 s (no order rests then)"; put: "Silence of the deep contract moves no order: it is silent over 1 s in 48 % of the time, and orders taken down for it break the limit of a minute in 57 of 100 minutes. Fills after a silence of over 1 s are a counted row (47)."
6. **«The rule», limits:** "The 20 contracts of the largest turnover of the day before; one move a coin in 4 ms; over 300 orders in 10 s the robot takes all orders down and stands out until the window is free, and the fills of those windows are not ours. At the first fill every other order is taken down; a fill of another coin before that arrives is a lot of its own and counts."
7. **«Way out»:** "Take: the thin price is back at F or at our price + D, whichever is nearer to our price; never while it lies on the losing side of our price + 0.04 %. Stop: F has gone past our price by the distance that the take had at the fill. A fill with F already nearer than D / 2 to our price is a kind of its own: closed at once by market, counted as a loss."
8. **Traps, the fourth from the end:** "The deep price itself jumps, and not in the sticks: 25 of 2 638 fills lie in a second of 5 %, 111 in one of 2.5 %; the bad ones come in jumps of 0.3 - 1 %, half of them out of a quiet second."

Drop basis: 5 conditions, 3 checked as detectors: the ban (1 960 fills of PNUTUSDC after it, first pass), the listing week (6 coin-days of HYPEUSDC and TRXUSDC, left out by date, their fills not counted), deep silence over 1 s (47), BTC and ETH (a row of the page, not run), refused post-only orders (an order that would cross on arrival waits for the thin price; 1 009 in the first pass).
False positive: the plan's 501 $ and 731 $ are a model with F held still; the 818 and 1 021 pierced orders alone could turn both below 0, so nobody may quote them as money.
False negative: STOP may bury a live thing at D 1 %, 4 ms (114 good against 25 bad at equal size, 232 fills); text 3 keeps it open for the price of 208 coin-hours of books. At 4 ms and D 0.5 % the wider reading is 729 to 574 for the good.

## Development

What works: a sweep of the thin book while the deep price stands is real and is paid 0.47 % at the fill. Why it is not enough: our order is the last one still standing when the deep price jumps, and jumps are three times as frequent as sweeps. Next: (a) text 3; (b) D 1 % keeps the good apart from the bad because a jump of half of D in 8 ms is rare there (45 fills against 187); (c) the same count for the coins of the live list is not possible: they have no USDC twin.

## Not checked

- No book of a USDC contract was opened: spread, exit price and the pierced orders are open.
- The leverage brackets of the USDC contracts and the fee page of the exchange (the count's note names secondary sources).
- The orders in crowded windows were counted as if all were taken; a refused move makes the bad fills more, not fewer.
- Sums over my own rows are awk; the reading of the tapes is Rust.

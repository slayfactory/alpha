# TK-1125 critic: PS-1493, impulse new highs, before the run (22.12.2026)

Object: PS-1493 (registered 23:45) and «Link 2 at once» of PS-1494 (23.12, 00:09), its material on srv. My reader and rows: `/data/tk1125/critic-high/` (Rust over the tick store, counts by small scripts). 1 Oct – 18 Dec 2026, seen days, LYNUSDT out.
**Not read by me: any result of E2 or E3 on the 538 coins.** Read: E0 in the bracket on the 329 stored entries of the site book, stored trades of L-1081 by class, counts of events. By accident also the count of test c for «1 s before» (§ 5).

**Verdict: FIX, 10 edits before any outcome is read (§ 7).** The question is right. As written the event list leaves out most of the blows it was drawn from, and the class «wild» is mostly the blow itself. **PS-1494 took all ten; its new section on `wx`: FIX, 9 edits (§ 8).**

Scope vs owner words: «падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом» - a fall is one class of his and «механика шорта и лонга отличается закономерно»; the protocol pools both sides in MAIN 1 and 3 (edit 4).
Speed first: 37 414 blows and 3 620 engine orders replayed on 3 cores in about 5 minutes, no engine run, no lock, no build on the PC.
Drop basis: 3 conditions, 3 checked as detectors, 0 only label (`m1` by the text, the list of 2.5 % with its quiet minute, 120 s instead of the wave).
False positive: «95 % of the wild losers come 5 % our way»: 20 of 21, but won trades 14 of 17, losers after a strong hour 14 of 16; 9 of the 21 are IRYSUSDT, 12 coin-days in all.
False negative: the bracket gives the rises of the site book −0.09 R a trade where its own exit made +0.17 R; it would throw away what already earns.

## 1. Classes, E2, the comparison
- **The list is not the one that was looked at.** `blows.tsv` counts one blow a minute from 2.5 % on; today's rule counts from 5 % on with its own quiet minute. Of the 329 entries of the site book 194 are the first blow of a list event, 106 come later inside its quiet minute, 29 are not there. Only 89 are there with a size of 5 % and more. Of 3 620 engine orders of 5 % and more on the 538 coins the list holds 1 541.
- **It leaves out the studied class first:** of the 82 wild entries of the look 14 are first blows, 68 are not. «3 % in the minute before» mostly means that there already was a blow in that minute.
- **`m1` up to the last print before t0 holds the blow.** A sweep prints level by level; at t0's print before last the price has already gone 2.49 % (median). The border of 3 % is then one of 0.5 %. On the engine's 3 620 blows the text calls 2 189 wild; by the price one second before the blow it is 602. The look itself used the second form (median difference 0.18 points against 2.51).
- **The first «new extreme» is often no event.** In 61 % of the cases that have one it prints within 4 ms of the bounce, inside the same burst, before any order can arrive. E2 would let that one go and then be today's E0 under another name.
- **120 s is not today's order.** It lives by the wave: the longest wait to a fill in the engine is 18 s, 2 297 of 3 620 orders are taken away. 10 % of the new extremes come later than that. The gate against the engine cannot close.
- **E2 less E0 is won by not trading.** Where E0 loses, an E2 that never fills gets 0 R and beats it. «The next extreme can be faded» needs E2 itself above zero. Up to three steps are also up to three risks of 5 $ against one.
- **81 % of the list are blows under 4 %**, which the blow map has shown to lose. MAIN 1 and 3 name no size, so these would decide them.
- Causal otherwise: E', its bounce, the stop (the quarter of the leg equals the quarter of the blow at the median, 1.3 – 1.7 times at the upper tenth), three steps. «One position at a time» across events is not fair: a lot can be open when the next blow comes, and E0 and E2 would then skip different events.

## 2. The control for «95 %»
Share that comes 5 % or more our way within 30 minutes, distinct entries; random = 200 moments of the same coin and hour for each entry.

| rises (short) | n | our way | against us | random moment, our way | random, after a stop was touched first |
|---|---|---|---|---|---|
| wild, losers | 21 | **95 %** | 71 % | 61 % | 49 % |
| wild, won | 17 | 82 % | 71 % | 60 % | 48 % |
| strong hour, losers | 16 | 88 % | 88 % | 57 % | 49 % |
| ordinary, losers | 51 | 57 % | 69 % | 46 % | 37 % |

It is more than the volatility of the hour (95 against 61), but not a mark of the losers: won trades and the strong hour show nearly the same. The entry stands at the top of a spike by construction, and part of the 5 % is the blow going back. The same trades go 5 % against us in 71 %.

## 3. MAIN 2 and the costs
- **The class named is the worst one.** Stored trades of L-1081, with a rise of 5 % and more after the break of a 1 % bounce, +3 % before −1 % (a fair game 25 %): minute 3 % and more **0 – 9 %** (18 and 22 trades), ordinary 17 %, **hour 15 % and more 25 – 26 %** (62 and 55). So «если было движение до» points to the hour, not to the minute, and even there only to a fair game before costs.
- **The tape price is too cheap.** 2 376 stored entries with a book: worst print of the millisecond 0.046 % from the middle, the book walked for 400 $ 0.117 %. Two market sides and two fees: 0.19 % on the tape, 0.33 % in the book. The difference is 0.09 R at a blow of 6 %.
- With 0.33 % the game needs about 30 % of wins, not 25. In 59 % of cases the millisecond 4 ms later has no print at all; the text gives no price for it.

## 4. +3R / −1R and the cut at two hours
- No hidden timer in practice: 2 of 329 stored entries touch neither side in two hours, 90 % are decided in 128 s. Count them as open and the question is closed (`В-363`).
- **It does not measure what earns on rises.** 171 short entries: −0.09 R in the bracket, +0.17 R with the MACD exit. Falls agree: +0.42 and +0.40 R. Rank correlation of the two 0.61. «Exit P only for what passes here» would have thrown away today's shorts.
- **MAIN 3 has no sign on its own trades:** in the bracket ordinary +0.19 R, wild +0.25 R with both sides pooled; rises alone −0.09 against −0.15. The 150 $ against −5 $ is a fact of the exit P.

## 5. «Why 5»
- **Power in one number: a true step of 0.3 R at 5.0 comes out first of the 25 in 24 % of draws** (0.5 R: 60 %; one side alone 13 % and 32 %), before the 95 % line is even asked. The raw jump favours the empty bins: its error is 0.11 R at 5 and 0.31 R at 8.5. Divided by its error: 59 % and 87 %. So «else smooth» would call most real steps smooth.
- **Bunching is free of the selection on the list of 2.5 %:** nothing is cut at 5 there. It would not be on a list of 5 % blows, so test c must stay on the old list when edit 1 is taken. Seen by accident: 233 blows with a size of 4.9 – 5.1 against 219 expected from both sides, ratio 1.06, 2.8 SE 0.21. No bunching there; excesses under a fifth are not visible.
- **Five is not a number of the exchange for these coins.** Public settings of 22.12: the limit for market orders and for the protection of a stop is 15 % on 408 coins, 10 % on 85, 5 % on 17. **None of the 3 620 blows of 5 % and more was on a coin with a limit of 5 %.** The limit counts from the mark price, a distance the protocol does not have. If the exchange stops blows somewhere, it is at 10, 15 or 20 % by coin. That is a better test than any shuffle. (Today's settings, October's may differ.)

## 6. Holm, label, seen days
Noise 2.0 R a trade (329 entries). One grid, engine's blows, wild = a second before:

| question | fills | 2.8 SE |
|---|---|---|
| MAIN 1 as written, a wild rise (217 events) | 81 E0, about 75 with a second new extreme | 0.36 R an event |
| MAIN 2, a rise after a wild minute / a strong hour | 81 / 119 | 0.62 / 0.51 R |
| MAIN 3, both sides / rises | 633 and 248 / 332 and 81 | 0.42 / 0.69 R |
| E2 alone, all rises of 5 % and more | about 450 | **0.26 R** |

- Over-claimed: classes and borders were cut on 329 entries that are in the object again. Under-claimed: «not seen» where 2.8 SE is 0.4 – 0.7 R says nothing.
- Only E2 alone on all rises has a word it can reach: today's entry makes about 0.2 – 0.4 R. Holm and «candidate» as the best label are right.

## 7. Edits, exact text
1. **Object** → "All blows of 5 % and more by the engine's own rule and its own quiet minute (`be=5`, `bw=1000`) on the 538 coins: 3 620 orders in `/data/tk1125/blow-elsewhere/run/p0/blow-orders.tsv`, cell 61, max1s >= 5. The list `blows.tsv` (2.5 %) serves only «Why 5», a - c. Gate before any result: at least 95 % of the 329 distinct entries of the site book are found in the object; the others are listed." (My check: 329 of 329.)
2. **Features** → "`m1`, `h1`, `h4`, `d1` end at the price one second before the first moving print (the engine's `ref_price`), not at the print before it, and start 1 min / 1 h / 4 h / 24 h before that moment. The earlier extremes of `beyond` end there too. `liq1m` is counted by the time of receipt. Gate: the classes of the 329 entries agree with the look in 94 % or more." (My check: 312 of 329, 95 %.)
3. **Event** → "E = the extreme at which the order of E0 rests: sent at the 2 % bounce, in the book 4 ms later, a rejected one sent again. New extreme = the first print beyond E after that arrival, the print that fills E0. Everything before it belongs to the blow. Orders of E0 and of every step of E2 live by the engine's wave, not by 120 s; new extremes from there to 120 s are counted apart."
4. **Sides** → "MAINs are read on RISES only. A fall is one class (his «падение»); its four sub-classes are rows. No row pools the sides."
5. **MAIN 1** → "E2 on all rises of 5 % and more: mean R a trade above zero after costs. Beside it, without a word: E2 by class; E2 less E0 on the same events (no fill = 0 R) with the number of events where E2 did not trade; R for each 5 $ risked; the first step alone. «One position at a time» holds inside an event, never between events."
6. **MAIN 2** → "E3 on rises of 5 % and more after an hour of +15 % and more or with a new 24 h high: mean R above zero, costs as in edit 8. The two halves and the wild minute are rows. The class was taken from stored trades of the same days (critic: 25 – 26 % against 0 – 9 % of wins)." **MAIN 3** → "a row with its 2.8 SE, no word." Holm over two.
7. **Measure** → "+3R / −1R as written; a trade that touches neither in two hours is counted as open and apart, not closed by the clock. The bracket does not reject: on the rises of the site book it gives −0.09 R where the exit P made +0.17 R. E2 on rises goes on to the exit P whatever the bracket says, unless its interval lies wholly below zero."
8. **Price** → "Every market side (stop, entry of E3) = the worst print of the first millisecond with a print from the arrival on, plus 0.07 % (critic: book 0.117 %, tape 0.046 % from the middle, 2 376 entries). The share of arrivals without a print in their own millisecond is printed. A word for E3 must also stand with 0.33 % a trade in all."
9. **Why 5, a** → "The jump is divided by its own error, both sides together. «Magic» as written; else «no step of 0.5 R or more seen at 5; smaller ones are not excluded», with the chance to see 0.3 and 0.5 R beside it (critic: 59 and 87 %)." **c** → add: "The settings of the exchange by coin (`marketTakeBound`, public `exchangeInfo`): count of E within 0.1 points of the coin's own limit from the price 60 s before, against 0.4 points on each side; no blow of 5 % was on a coin with a limit of 5 %. The test «1 s before, 5 %» was seen by the critic (1.06) and leaves Holm: 9 tests."
10. **Label and the seen part** → "«Seen» also needs the same sign without the 329 entries of the site book. 2.8 SE stands before every mean; where it is above 0.4 R the word is «not decidable», not «not seen»." In «What was seen» replace the sentence on 95 % by: "Losing shorts of the wild class: 20 of 21 come 5 % our way within 30 min; won trades 14 of 17; a random moment of the same coin and hour 61 %; 9 of the 21 are IRYSUSDT."

## 8. PS-1494, «Link 2 at once» (key `wx`), 23.12 — FIX, 9 edits before the run
No outcome of a second entry was read: counts of orders and fills only (`/data/tk1125/critic-high/`, `r.py`, `t.py`), noise from the stored first entries.

**The ten edits of § 7 say what mine say.** One thing was added, and it cannot work as written: `wave` = the number of blows of the same side in the last minute. The engine counts one blow a minute, so by its rule the value is always 0. The hint was mine, without a definition (edit 9).

**His words.** «просто рост на 5% условно, откат, закол хая, и возврат обратно под палку» is `wx=1`: the stab fills, the return pays. `wx=2` is the stab after that one. It may be tested, but it is not his picture and should not be told to him as such.

1. **Defined? No, five choices are open:** which print is the first new extreme when the first order was rejected or taken away; what ends a wave after a gain; whether a bounce during an open first lot counts; from where the low and the blow are measured for the second stop; what a new blow does to an old second order.
2. **Reachable? By half.**
   - One grid, rises of 5 % and more: 500 first fills, 493 second orders, **293 broken within 18 s** (the longest wait of today's order) on 186 coin-days. The wave takes away more, so this is an upper bound. The four grids are the same events, not four times as many.
   - Noise of today's entry with the exit P on these rises: 8.4 $ a lot, error 0.37 $ on 289 coin-days. Scaled to 186: 0.46 $, **2.8 SE about 1.3 $ = 0.26 R** (a model). To be seen in four draws of five it must pay about 1.4 $ a trade; today's entry makes 1.07 $ (model price). An equal one is seen in about half of the draws.
   - R and $ are one unit here: with a source of 5 % the largest size is 384 $, the ceiling of 500 $ never binds. It matters only for two lots at once on one book.
3. **`wx=12` is no averaging-down in the strict sense** (the first lot is closed, the size is not raised), but it is a second ticket after a loss: a sale about 1.6 % above the first one, up to 10 $ a wave. On rises 244 of 500 first lots are stopped, 152 of these can get a second fill. The longest chain of stops with gaps under an hour is 4 on rises and 6 on falls; `wx=12` can double it. Counted by lot, a wave of −5 and +6 $ looks like a system with half of its trades won. Only the count by wave and the second lots alone show it.
4. **Holm of three is valid** (it holds under any dependence), but MAIN 1 and `wx=2` are the same entry with two exits: two tickets for one question. Better two. Point 7 of PS-1494 also still lets the bracket stop the exit P, while link 2 runs at once.

**Exact text**
1. `wx=2` → "The order of `wx=1` is followed without money: sent, rejected, sent again, taken away as in the cell. The print that would have filled it is the first new extreme; an order taken away before gives nothing. From that print on the furthest print is E'. At the first later print 2 % back from E' a post-only order goes to E' under the rules of the first one: 4 ms, a rejected one again, a further print before the send asks for a new bounce. The life by 6/52/21 counts from E', the waiting for the bounce included. One fill a wave; after it the wave is over. This is the first step of E2, without its second and third."
2. `wx=12` → "The first lot is that of `wx=1`. Only its exit by the stop (`how=4`) opens the way; after rule P, after netting or at the end of a window the wave is over, in plus or in minus. E' = the furthest print since the first fill. The order is sent at the first print after the stop's exit has filled that is 2 % back from E'; a bounce that came and went while the lot was open does not count. If the life counted from E' has ended by then, there is no second order. Never a third lot."
3. Second stop and size → "Low = the lowest print between the print of E and the print of E' (falls: the highest). Distance = the larger of a quarter of the way from it to E' and a quarter of the blow of the FIRST order (`ref_price` to E), both in percent. Size = 5 $ / distance, at most 500 $ and never above the first lot's size. The share of lots where the way decides is printed."
4. Quiet minute → "It runs from the first moving print as today; a second order neither starts nor prolongs it. A new counted blow of the same coin and side takes away a waiting or resting SECOND order (gone 4 ms later); first orders behave as in the cell. An open lot stays; the opposite side closes it as `np=1` does today."
5. Gates → add: "The first lots of `wx=12` equal those of `wx=1` line by line. On grid 0 the orders of `wx=2` equal the reader's first step of E2 (coin, side, ms, price) in 97 % or more, the others listed. Both before any $ of a second lot is printed."
6. MAIN → "`wx=2` on RISES, source 5 %, all 538 coins: mean R a trade above zero, bootstrap by coin-day with the four grids inside a coin-day. $ of one 500 $ book beside it, with the lots it could not take. Each of the three prices (capped, cap at our own side's print, first book after the exit) is printed; the word is that of the worst; a difference between cells is taken under one and the same price. 2.8 SE (expected 0.26 R) before the mean; without the word: «less than <this number> is not excluded». Rows: armed hours of the engine's list, the same coins in other hours, coins never on it (known only after 18 December). «Without the 329 entries» = without the waves whose first order is one of them."
7. `wx=12` → "All metrics by WAVE (one wave = one trade), those by lot beside. The second lots alone: number, mean R with its band, share won, win / loss. Waves with both lots stopped: number, $ and the share expected if the two were independent. Worst wave in $, the longest chain of stopped lots with gaps under an hour and its $, against `wx=1`; the longest hold of a stopped lot. «The second try helps» only when the second lots ALONE are above zero by their band. A higher share of wins by lot is no reason."
8. Family → "Holm over two: `wx=2` on rises (exit P) and MAIN 2 (E3). MAIN 1 (E2 in the bracket) becomes a row with its interval and stops nothing. No mean of either is printed before both readers have passed their gates."
9. `wave` → "= the number of bursts of the blow's side in the 60 s that end one second before its first moving print: prints with a one-second move of 2.5 % and more, a new burst after a second without such a print; no quiet minute." (My count on the 3 620 blows: 0 / 1 / 2 / 3 and more = 2 641 / 413 / 161 / 405. Of the 82 wild entries of the look 63 have one or more, of the other 247 only 55.)

## Development
- **Say «wild» as a robot would:** the number of blows of the same side in the last minute (0, 1, 2 and more). 68 of the 82 wild entries are second or later blows. It needs no border of 3 % and is his «зверский подход» in one count.
- **The next extreme as an engine key at once:** E0 with «skip the first fill of the wave», exit P, on the stored cell: one run answers MAIN 1 with the exit that earns.
- **Falls are the better half already** (+0.42 R in the bracket, +0.40 R with the exit, 158 entries); a wild fall is no worse than an ordinary one (+0.61 against +0.47 R).

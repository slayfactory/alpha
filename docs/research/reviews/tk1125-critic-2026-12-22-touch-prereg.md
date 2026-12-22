# TK-1125 critic: protocol «what tells a dip from an avalanche at the −1 % touch» (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/touch-prereg.md` @ 497f0d4f3, before the count. No D of any mark was computed here.

**Verdict: FIX, 10 edits.** The question, Y3, the 1 % level and the shuffle are right. Three things would spoil the count: MAIN 2 is a tie at zero, F13 sees liquidations a second before we could, and a D that is just visible is worth nothing in $ against the −3 % stop.

Scope vs owner words: answers «нет тут надо конкретно разобраться как убрать лавины»; Y3 respects «запрещено пользоваться пересидкой как взломом системы», Y∞ is only printed; for «дебильных синтетик ради синтетик» see edits 1 and 5.
Speed first: stored lots only, one Rust pass under 2 minutes, no engine lock. My scripts: up to 2 threads, about a minute each.
Drop basis: 4 conditions, 1 checked as detectors, 3 only label (checked: the clock of the touch; label: LYNUSDT out, unknown book, lots that do not join).
False positive: n/a — nothing counted yet; the bar for chance finds is edit 8.
False negative: n/a — nothing counted yet; what the count cannot see is in § 1.

## 1. Power, from the stored rows (model)
Sale at the level + 0.22 %; the −3 % stop from the stored worst move; bps of the lot; a random half of the blows against the other; 3-day blocks. Script `/data/tk1125/critic-spec6/pw.py`, `pw2.py`, `pw3.py`.

| set, side | touches a grid | reach −3 % | mean Y3 [95 %] | **2.8 SE of D** | perfect mark | rule beats both from D | its gain is visible from D |
|---|---|---|---|---|---|---|---|
| A long | 345 | 26 % | +20 [8..31] | **40** | 268 | 39 | ≈ 96 |
| A short | 386 | 30 % | +15 [3..28] | **42** | 298 | 31 | ≈ 90 |
| B long | 116 | 54 % | +2 [−42..39] | **119** | 404 | 4 | ≈ 170 |
| B short | 116 | 52 % | +16 [−33..83] | **127** | 432 | 32 | ≈ 210 |

- **A can see a MAIN, B cannot.** 40 bps on A is a mark that puts a returner above an avalanche with chance 0.57 – 0.59; on B it takes 0.64 – 0.68. The marks of our bank stood at 0.43 – 0.57, so a mark of that size stays at the edge on A.
- **Visible is not yet useful.** At D = 2.8 SE the rule earns over «always −3 %» 0 $ on A longs and about +60 $ on A shorts. For a gain visible by itself the chance must be about 0.65 – 0.68.
- **Level, side, unit:** −0.5 % gives 33 / 32 bps, −2 % (held to −5 %) 74 / 71, both sides of A together 27. In $ all of them are alike (160 – 230 a side), so 1 % stays. In the owner's unit: 11 points of the share that reaches −3 % on A, 25 on B.
- **The model against the real book:** real sales at −1 % on B are −139 long and −119 short (10 – 90 %: −253 … −40; 155 of 232 lots join) against −122 here. The −3 % stop costs A 990 $ here and 600 $ in the engine run, so the true mean Y3 on A is probably about 10 bps higher, and «beats both» harder.

## 2. Does the −3 % stop bury the answer?
Partly, and it should. Of the A touches that reach −3 %, 28 % (long) and 39 % (short) would still end better than the sale at −1 %; on B 43 % and 34 %. For Y3 they are avalanches. Holding them is what the owner forbids, so Y3 decides. Y3 and Y∞ go together only at 0.59 – 0.71: a mark can be right on one and wrong on the other.

## 3. Edits
1. **MAIN 2: take F11 out of the main place.** For 97.6 % of the A touches (grid 0, 719) no other coin was filled by the ladder on that side in the 60 s before (a stand-in for the 2 % count). The median is then 0 and there is no split; and company cannot explain the 28 % that reach −3 %. Make it continuous (median move of the other coins of the list against us in 60 s) and leave it on the map. New MAIN 2: **F14, is the selling drying up**: taker $ against us in the last 250 ms over the same length of the last 2 s, less = dip; 100 and 500 ms printed. If you do not want a new main, run MAIN 1 alone.
2. **F13 looks ahead.** The liquidation row carries `trade_time`, but it is published 1 005 ms later (5 – 95 %: 837 – 1 011) and received 1 128 ms later (41 520 rows). Count only rows with `recv_ms` ≤ touch. The files end on 10 Dec 19:00 and have holes before that: about 19 % of the A touches are unknown (73 of 719 after the end, 31 of 300 sampled before it). Unknown is not zero; gate (c) applies to F13 too.
3. **«Last hour» (F4, F12, F13) must end before the blow**, else the hour's volume contains the blow it measures.
4. **F4: strike «per 1 % of travel».** From the fill to a touch at 1 % the travel is 1 % by definition; the division only adds the overshoot.
5. **Twins and gaps.** F1 and F3 are one burst; F5, F6, F7 one thin book; F10, F11 one market. Drop F6 and F10. Add F14 (edit 1), **F15: 1 % in the coin's own mean minute range of the hour before the blow** (the same 1 % is noise on one coin and a break on another), and **F16: is the touch beyond the extreme of the last 24 h**. That makes 14 marks. F3 expects a burst and F14 a drying-up; both cannot be right, so make F3 two-sided. F1 and F8 (shorts) have already been seen on B: there they are no new evidence.
6. **MAIN 1 stays F5**: it has a meaning (seconds of this selling the book can hold). Print the 250 ms and 5 s windows beside. The book row is 14 ms old at the median and 34 ms at 95 %, and 28 % of B's touches come within 50 ms of the fill: there the book can still show what the sweep has eaten. Print the share of touches whose book row is older than the fill, and F5 – F7 without them.
7. **The clock of the touch.** Count from the fill's own print in both sets, as the engine's stop does: 27 touches a grid come at 0 ms, 23 more within 4 ms, and cell 167 stops them. Do not select touches by `mae`: it starts later and misses 6 lots a grid at 1 %. (Corrected the same day: I had written that cell 167 triggers only from 4 ms.)
8. **Three answers instead of one, written now:** (i) |D| under the level → not visible; (ii) band above 0 but the rule does not beat both → «tells them apart, does not pay for a decision»; (iii) the rule beats the better of the two stops → candidate for a key, with the band of that difference printed. A point comparison is enough for (iii) on A, where it asks as much as the MAIN; on B it is far too soft (from 4 bps on longs), so B gives no rule.
9. **Compare at one risk.** The −3 % stop loses about three times more a stop. Print the rule and both stops at 5 $ a mean stop, as `pause-reading.md` does; «beats both» is read there and in raw $.
10. **B's sign is weak evidence, not a veto.** The blows are mostly different (17 % of B's touches live together with an A touch of the same coin and side, 32 % within 10 minutes). But with a true D of 40 bps B shows the right sign in about 83 % of cases, and in 50 % with none. Print it, also without the shared blows; do not strike a mark for it.

## 4. What I expected to be wrong and is not
- **The shuffle.** I expected it to be too narrow for marks common to a day. Counted with random marks on A (long / short): constant over a blow 40 / 43, hour 41 / 42, coin and day 39 / 38, day 37 / 40, 3-day block 34 / 37. It holds. Say what a blow is: one coin and side, fills within a minute over the four grids. On B shorts a mark common to a day has 184 against 135: there only the block band counts.
- **Median split:** no search, right. But the median of all 79 days is not known on the day: for a named mark print the rule with the median of the earlier blocks only.
- **One deposit on A:** an earlier sale frees the deposit for another lot; it concerns about 18 lots a grid of 1 680. Say it, change nothing.

Not checked: whether the day's list is known at the start of the day; D of any mark; the real price at −3 % lot by lot.

## Development
1. **Ask the same marks a second time, 1 s after the touch.** In a touch by the sweep that filled us the answer is not on the tape yet. PS-1472 says that waiting a second changes the 1 % stop by +11 $ (long) and +86 $ (short), neither visible: the second look costs little. Same pass, a second table, no main.
2. **B shorts at their own stop:** the same table at a quarter of the blow, the one stop that keeps the ratio there.
3. **If nothing sorts them at the touch,** the same 14 marks at the fill: which blows not to take. An avalanche avoided there costs no stop at all.

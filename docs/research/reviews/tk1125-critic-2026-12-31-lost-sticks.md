# TK-1125 critic: H-645, where C's small sticks lose

Reviewed: `kb/task/TK-1125/lost-sticks.md` and `lost-sticks/lost.tsv` @ 9ced4f694.

**Verdict: FIX. The counts are right, the reading is not. The sticks do not win less: per $ at risk they win more (1.76 | 1.89 R a winning lot against version 4's 1.63 | 1.72). They earn fewer $ a lot because each bet risks 2.6 | 2.7 $ against 4.2 | 4.3. And the loss that matters is not an exit kind: 293 | 112 sticks a grid run on into version 4's own blow. They lose 259 | 158 $, and they keep out version 4 orders worth 981 | 489 $.**

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

Scope vs owner words: «удвоить прибыль» - the page asks why the sticks pay less a lot; the $ it passes by are version 4's lots that C gives away. No other topic opened.
Speed first: no engine. The deal replayed on the stored 4 ms lots, under a minute a range.
Drop basis: 1 condition (C drops an order whole when its coin is held or it does not fit; ours, not the owner's), 0 checked as detectors, 0 only label, 1 rejects: 325 | 139 version 4 orders a grid.
False positive: October holds 55 % of C's $ of October - 18 December and 56 % of the lever's (177 of 316 $). The ten best added lots (four grids) carry 6 | 12 % of the lever.
False negative: "the pair risks no more than version 4 alone" makes less (+323 | +188 $ against +573 | +316) and is steadier, fall 7.73 against 8.70 %. The sticks are the better bet on February - July by R a lot (0.88 against 0.71) and the page calls them the weaker one.
Axes: "smaller wins" = false plus (a bet size read as a property of the trade). "Only market-sold stops lose more" = false plus (the gap is inside its noise). "At most + 95 | + 23 $" = false minus as a ceiling. "Nothing to win here" = false minus.

All figures: February - July | 1 October - 18 December 2026, seen days, 4 ms, $ a grid on 500 $, judged at the send, launch brake.
**Gate:** my replay gives version 4 at 4 386.9 | 1 370.2 $ and 7.11 | 7.14 %, C at 8 169.9 | 1 701.1 $ and 7.17 | 5.88 %, 3 296.8 | 877.8 lots: the page's rows. R is taken as the page takes it (`rr-lots.tsv`, `r_pct`).

## 1. Is the reading right?

**The counts: yes.** Kinds, lots, $ and R of tables 1 and 2 agree with the replay wherever I met them.

**«Smaller wins»: no, smaller bets.**

| | sticks in C | version 4 alone |
|---|---|---|
| mean order, $ | 264 \| 278 | 266 \| 270 |
| stop, % (mean) | 0.97 \| 0.95 | 1.66 \| 1.69 |
| $ at risk a lot | 2.56 \| 2.66 | 4.19 \| 4.26 |
| winning lot, R | **1.76 \| 1.89** | 1.63 \| 1.72 |
| losing lot, R | 0.92 \| 0.91 | 0.83 \| 0.83 |
| won, % | 67.3 \| 53.3 | 62.4 \| 58.4 |
| R a lot | **0.88 \| 0.58** | 0.71 \| 0.66 |
| $ a lot | 2.22 \| 1.50 | 2.96 \| 2.89 |

- The order is the same number of dollars, the stop is 0.6 of version 4's, so the bet is 0.6. The 300 $ ceiling holds 73 | 82 % of the sticks there. The page's own $ columns measure the ceiling, not the sticks.
- Per R the sticks are better on February - July by 0.175 a lot [0.08 .. 0.26] and not told apart on October - December: -0.09 [-0.26 .. +0.09] (95 %, 3-day blocks redrawn).
- By month a winning stick makes more R than a winning version 4 lot in 7 of 9 months; March and May are level.

**«Not larger losses; only market-sold stops lose more»: an artefact twice.**
- **The gap is not there to be split.** C against version 4 in R is -0.04 [-0.14 .. +0.07] | -0.08 [-0.29 .. +0.11]. "172 % | 59 % of the gap" are shares of a number not told from zero.
- **Table 2 closes only the loss per losing lot.** It cannot see wins or the mix, so it cannot say "smaller wins", nor "one kind".
- **Where the larger mean loss comes from:** version 4 has 75 | 31 lots a grid that took the third and then lost a little (0.25 | 0.24 R). The sticks have 1.5 | 2: with a stop under 1 % the third at + 2.5 % pays for the stop of the rest. Without the lots that took the third version 4's mean loss is 0.92 | 0.93 R, the sticks' 0.93 | 0.92. The difference is a few cheap losses that version 4 has more of, not dearer stops.
- With every lot that took the third left out, the risk-reward in R is 1.59 | 1.57 for the sticks and 1.52 | 1.53 for version 4.

**October.** It holds 55 % of the $ of its range but not the gap: October 2.23 against 2.28 in R, November 2.06 against 2.50, December 1.79 against 1.58. The gap of the second range is November's.

**Long / short.** Sticks 0.92 | 0.66 R a lot long, 0.80 | 0.48 short; version 4 0.75 | 0.80 and 0.63 | 0.53. The weak corner is the stick short in October - December, and it still earns 304 $.

**The question it set out from is not answered.** The thesis is about the 72 days (1.64 against 1.87). The page does not read them. On its own ranges the gap is 0.09 | 0.11 in $, half of that.

**«At most + 95 | + 23 $» is not the most.** It is C's market-sold stops brought to version 4's, which are also sold badly. If no stop of C lost over 1.03 R, the $ would be + 394 | + 89 (the sticks' + 221 | + 51), 4.8 | 5.2 % of C. That is hindsight and nobody reaches it, but it is the ceiling. Not running the two price rules stays a fair choice: they act on a quarter of it.

## 2. The lever the table holds

**Version 4's order at the room left while a stick holds its coin, in place of no order.**

It stands in the page's own "ALL" rows, unnamed: version 4 has 1 482 | 474 lots alone and 1 187 | 357 inside C, 4 387 | 1 370 $ against 3 493 | 920.

| the sticks of C | lots | won % | R a lot | $ |
|---|---|---|---|---|
| the blow ran on to 5 %: version 4 asked for the coin while the stick held it | 293 \| 112 | 35 \| 24 | -0.35 \| -0.47 | **-259 \| -158** |
| all the others | 1 817 \| 408 | 72 \| 61 | 1.08 \| 0.87 | 4 936 \| 939 |

These sticks are 14 | 22 % of the sticks and hold 34 | 42 % of their lost $. They are in minus in 8 of 9 months. The stop ends 259 | 104 of them; the page splits stops by how they were sold, not by what the price did next, so it does not see them.

**Why it should pay**
- Version 4's order goes 8 | 7 ms after the stick's (the middle) at a price 1.6 | 1.4 % better.
- Those added orders win 64 | 64 % with a risk-reward of 1.90 | 2.69.
- The stick holds at most 300 $ of the 500 $ of room. The other 200 stand idle only because an order goes whole or not at all.
- No order over 500 $, no more than 500 $ out, no loss held longer, no clock.

**The ceiling** (a count on seen lots, about ten forms looked at, no rule chosen):

| | $ | against C | fall % |
|---|---|---|---|
| C | 8 170 \| 1 701 | | 7.17 \| 5.88 |
| version 4 whole or nothing beside the stick (C2, known) | 8 314 \| 1 735 | +144 \| +34 | 7.40 \| 5.80 |
| **version 4 at the room left** | **8 743 \| 2 017** | **+573 \| +316 (7.0 \| 18.5 %)** | **8.70 \| 5.80** |
| the pair risks no more than version 4 alone would, room left | 8 493 \| 1 889 | +323 \| +188 (4.0 \| 11.1 %) | 7.73 \| 5.80 |
| version 4 at a quarter of its order | 8 367 \| 1 830 | +197 \| +129 (2.4 \| 7.6 %) | 7.57 \| 5.80 |

**At the present fall: 0 on February - July, + 316 $ on October - December.** No form keeps 7.17 % on February - July. The reason is one coin and one morning: TACUSDT, 11 July, where the stick loses 29 $ and version 4's added order 11 more. Without TACUSDT and PIEVERSEUSDT, C falls 6.03 % and the first form 6.70, the second 6.63.

**Attacked**
- Added $ by 3-day blocks redrawn: 630 [458 .. 824] | 303 [180 .. 441] raw. Plus in every month.
- **If the fills of the first ms after the arrival go to others, October - December gives + 33 $, not 316** (February - July + 314). This is the caveat that decides.
- H-644 (`stop-frees.md`) freed the coin only when the stick's stop had already fired, and asked + 5 % on both ranges at half a point of fall. By that rule neither form passes: the first by its fall, the second by its $ and, narrowly, its fall.
- H-644, C2 and 1 000 $ of room tried the order whole. An order cut to the room was not tried; I found it on no page.
- Not counted: other roads, as in life, stops at the market at once, bad case, the 72 days.

**Second, smaller:** a stop that fires and finds the price back at its arrival (`stop-at-once`) is 720 | 207 lots of C, and 38 | 37 % of them are sold above the entry. Whether such a lot should be sold at all needs the tape after it; the stored lots do not say. H-643 (a 20 ms wait on the sticks) made nothing, so I rank it low.

## 3. Texts

**`lost-sticks.md`, the bold line under the title:** replace by
> **The sticks earn less a lot because each risks less: 2.6 | 2.7 $ against version 4's 4.2 | 4.3 (a stop of 0.97 | 0.95 % against 1.66 | 1.69, the same order in $). Per $ at risk they win more, 1.76 | 1.89 R against 1.63 | 1.72. The risk-reward gap to version 4 in R, 0.04 | 0.08, is inside its noise. No kind of exit carries it.**

**The next sentence ("The ceiling ...")** ->
> A better sale at the stop could give C + 95 | + 23 $ if its market-sold stops lost what version 4's lose, and + 394 | + 89 $ if no stop lost over 1.03 R (hindsight). Neither rule below is run.

**"The count", first paragraph:**
- "closing that alone gives 172 % | 59 % of the R gap" -> add "; the gap itself is -0.04 [-0.14 .. +0.07] | -0.08 [-0.29 .. +0.11], so its shares say little"
- "so the $ risk-reward gap (...) comes from smaller wins" -> "so in $ both the wins and the losses of the sticks are smaller: a smaller bet. In R their wins are larger (1.76 | 1.89 against 1.63 | 1.72) and so are their losses (0.92 | 0.91 against 0.83 | 0.83), the latter because version 4 has 75 | 31 lots that took the third and lost 0.25 R"

**Under table 2:**
> The closing changes the loss per losing lot only. It does not see the wins or the mix of kinds.

**Under "Version 4's lots inside C":**
> Version 4 has 1 187 | 357 lots here and 1 482 | 474 alone. Its orders are refused 293 | 112 times a grid because a stick holds the coin, 981 | 489 $ at C's size, and 32 | 27 times for the room. The sticks that hold the coin at that moment lose 259 | 158 $; all the others make 4 936 | 939 $ (`tk1125-critic-2026-12-31-lost-sticks.md`).

**The thesis:** add
> The 72 days it names are not read here; on these ranges the gap is 0.09 | 0.11 in $, not 0.23.

**"The most either could give is table 2's closing"** -> "Brought to version 4's sales the two could give + 95 | + 23 $".

**Label for the bank, H-645: descriptive.** Words: "The thesis (one kind of exit loses more) is not confirmed: the gap in R is inside its noise and is made of version 4's small losses after the third. The sticks are smaller bets, not worse ones. Path: version 4's order at the room left while a stick holds the coin."
**The path is a row of its own in the bank: not clear.** February - July does not hold the present fall, October - December leans on the first ms.

## Development

- **Works:** the sticks that stay sticks: 72 | 61 % won, 1.08 | 0.87 R a lot. Version 4's order right after a stick that ran on is a good order too.
- **Why:** the same move, a deeper extreme. The stick bought too early, and version 4's price is past the stick's stop in 191 | 67 of the 293 | 112 cases.
- **Next, in order:**
  1. Register "version 4 at the room left" with "the pair risks no more than version 4 alone" beside it: its rule and reading before any more numbers. The 72 days, then 2025 after its own reading. First ms missed, as in life and the bad case in the same table.
  2. What is known at the stick's send about the blow running on to 5 %. The page's table 3 split by exit kind; split it by "ran on" instead. Worth at most 259 | 158 $ of losses, and more if the freed coin goes to version 4 whole.
  3. The two price rules at the stop: cheap on stored prints, ceiling 394 | 89 $.
- **Outsiders kept:** the quarter order (smallest fall of the forms), C5 of H-644 (frees the room of a fired stop; the two can stand together), the stop that finds the price back.

## Not checked

Other roads and stresses of the lever but the first ms; the 72 days and 2025 (not read); the kinds of H-645 at 3, 6, 8 ms; whether a robot's cut order would meet the step and the smallest size of a coin. My replay is analysis only (`/dev/shm/tk1125-critic-w` on srv, gone at a reboot); a registered row belongs in `alpha-rows`.

# The 2025 registration, last look before the Chronicle

Reviewed: `kb/task/TK-1125/double-2025/prereg.md` @ cf0b63fee (branch `t3/tk1125-texts-31`), its change against master, `robot-room.md`, `looks/lots/src/roads.rs`, `double-2025/srv.sh`; H-646's page and `spec.rs` @ 82978a073. Nothing of 2025 was read.

**Verdict: FIX, texts only: 1 and 3 below are needed, 2 if H-646 is to be read on these days. With them in, the body is ready for `chron.py psec add P-42 --prereg`; no further reading by me is needed. No mark, road or row changes.**

Owner: «чистый форвард это любой ансин разве нет? хоть в прошлое хоть в будущее» · «выясни как удвоить прибыль без просадки или с малой просадкой»

Scope vs owner words: «любой ансин» - these days are unseen once; a second row read after C's word is known is a second look, so it is bound before the days open. No other topic opened.
Speed first: no run; H-646 on these days needs no engine pass (below).
Drop basis: 0 conditions, 0 checked as detectors, 0 only label (the three sentences and the clause add none to C).
False positive: H-646 read after a weak word of C could be taken for a rescue of C (its gain on seen days, + 573 | + 316 $); the clause forbids it.
False negative: without the clause the body forbids H-646 on the only large unseen set held (166 days).

## 1. The three sentences

- **The wait: true**, moves nothing.
- **The as-in-life rows: one word is false.** The order's time is not fixed. `way()` draws it: the named ms is the middle, one draw in ten is over twice that. Replace the sentence by
> The as-in-life rows add to the news a time for the order that is drawn, 0.6 / 1.5 / 3 ms at the middle and one in ten over twice that. The 3 ms holds the wait (0.6 the order, up to 1 the wait, the rest the robot's own work, not timed); the 1.5 ms holds the order and most of the wait and nothing for the robot's work; the 0.6 ms does not hold the wait.
- **The room and the refusal: true.** C 8 170 -> 8 143 and 1 701 -> 1 643, version 4 4 387 -> 4 360 and 1 370 -> 1 317 (53.5 $ unrounded); falls 7.17 | 5.88 and 7.11 | 7.14 % on both sides. The refusal alone at 0 $ is the verifier's replay (`tk1125-verifier-2026-12-31-robot-room.md`), not a row of the page's table. The sentence moves no word on the seen days: C over version 4 is x 1.24 and + 331 $ without the room, x 1.25 and + 326 $ with it, on October - 18 December.

## 2. Does anything of this night change a mark, a road or a row?

No.
- **The ms rule:** the wait lies inside the 4 ms and the road clause already counts from the stamp of ms t. A longer road is met by the clause "over 4 to 6 ms: the weaker of the words".
- **The room:** it takes nearly the same $ from both rows, so ratio and difference stand.
- **The sticks that run on:** they are part of the frozen C. A change here would be a new row chosen after the freeze.

**H-646 on these days: yes, but only with a clause in this body.** As written it is forbidden three times: "no other reading of S is made on these days", "No new pass, no other row", and PS-1575's Row H line (S is read once). After `psec add` the clause cannot be added. Put after "No new pass, no other row.":
> One exception. One row of H-646 (C with version 4's order cut to the room left beside a stick) may be read once on these days, if its own registration is in the Chronicle before the read marker of PS-1575 and names one row. It is read only after C's word is written and pushed, and only if that word at 4 ms is keep, near or twice. It is made from the same sealed inputs without an engine pass. It moves no word of C and rescues none; if it is not registered by then, it is not read here.

If the coordinator does not want the clause, the body stands as it is and H-646 is read on days from 30.12.2026 only.

**What H-646's own registration must say:**
1. One row, A or B, named; chosen by the page's written rule on seen days. If that rule names none, there is no registration. The number of forms tried (about ten) and that neither row can pass the page's own rule as a whole on seen days.
2. Its base: C with every sent order in the room (`resting=on`), not the C of the word. Both $ of C are printed, so the reader sees which one the gain is over.
3. The inputs. "From the stored tables" is not enough: the sealed tables hold filled lots only. The sealed order lists (`v/sn/p*/blow-orders.tsv`, under `seal.sha256`) hold the rest; the table of sent orders is written from them by a later reader than the pinned one. So: its own md5 of reader and `alpha-rows`, the seal checked again, its own marker.
4. The gate: the new program with `beside` and `resting` off gives C and version 4 of the pinned program line by line; the count of sent orders closes with no remainder.
5. The marks: $ at least C + 5 %; largest fall at most C's + 0.5 % of the deposit and at most 11 %; otherwise "too few", or "no" at or under C's $ or over 11 %. C's `x 1.2` and "twice" are not used for it.
6. **Both ways of 10 - 11 October and of the lots with no picture of the book:** `resting=on` refuses `cut=` and `blind=drop` today (`spec.rs`, the last `ensure`). Either the program learns them before the registration, or these readings go with `resting` off for the row and for C, said so.
7. The row with the fills of the first ms missed, `resting` off for both: above C, else "too few". On October - 18 December this is where the gain was thin (+ 33 $).
8. What follows from a pass: a candidate for days from 30.12.2026, nothing adopted. A pass is said as the second look at the same days.

## 3. The page beside the body

`double-2025.md` line 19 still says "about 19 | 42 $, at most 52 | 100 $", and the body points to that page. Add to the body after "The page: ... @ 3e7d3eb8a.":
> Where the page and this text differ, this text stands (the page's figures of the room of unfilled orders are older).

The program, `rows.txt`, `srv.sh` and the pins are untouched by all three texts.

## Development

- **Works:** the word of C rests on a ratio that the night's findings did not move.
- **Why:** the wait and the room hit both rows alike.
- **Next:** the three texts, `psec add`; H-646 finishes on seen days, and if its rule names a row, items 1 - 8 go into the Chronicle before PS-1575's marker.

Not checked: that the later reader writes the sent orders of 2025 without a remainder (it closed on the four seen ranges); the size of H-646 on the 72 days (being counted).

# TK-1125 critic: how true to life the engine is (validation B)

Owner: «нужна максимальная правдоподобность движка» · «так досчитывай 4 вариант и делай валидацию всего что есть потому что это выглядит супер подозрительно» · «надо доебаться».

State: the marks of August - September are frozen (end of section 5, commit 923820c4f). Section A stands on the repaired post-only rule; the numbers of sections 1 - 4 and of the summary under A are **old rule**. **The fee is a constant, 0.014 / 0.035 % (`В-391`, 27.12):** the worst sensible rows of A.3 are restated with it; the old-rule worst rows below (sections 2 - 4, the summary) still hold a new account's fee, which was worth +65 and +21 $ there (section 2).

Scope vs owner words: «меня интересует всегда просадка и риск ревард» -> the fall and risk / reward stand first in A.3; «нужна максимальная правдоподобность движка» -> sections 1 and 2; «это выглядит супер подозрительно», «надо доебаться» -> sections 1, 2, 3 and 6; «не с 500 до 1000 а со старта до 1000», «со старта поза где то 300+» -> section 4; «и че за хуйня с августа по октябрь сделок нет?» -> section 5. Nothing beside these was counted.
Speed first: every number is a sum over stored lots (seconds each); the only passes were two readings of stored tables for the 16 ms cell and the new order rule; no engine run.
Drop basis: 0 conditions dropped, 0 checked as detectors, 0 only label.

## A. The repaired post-only rule (27.12, lots of H-621, `t3/tk1125-post-only` @ b84abe823). Everything below section A stands on the old rule unless it says so

### A.1 The repair, attacked

**It holds, and what is left of the error is against us.** The old rule refused a send whenever the last print stood beyond our price. The books say such a send almost always rests: the other side's best price is far away then, because the 2 % bounce we send on is itself a trade against that far side a few ms before.

| a grid, every contract, 4 ms | February - July, live's / near limit | October - 18 December, live's / near limit |
|---|---|---|
| sends | 7 301 / 7 301 | 3 316 / 3 316 |
| last print beyond our price at the arrival | 293 / 362 | 231 / 261 |
| of them the quote test refuses (the crossed list) | 0 / 0 | 1 / 2 |
| of them a taker had just traded with the other side at or under our price (the reader's `seen` test) | 19 / 28 | 19 / 25 |
| distance to the other side's best in pictures 0 - 2 ms old, half (one in ten nearer than) | 1.9 % (0.9) / 1.8 % (0.8) | 2.7 % (1.2) / 2.4 % (1.1) |
| the first book after the arrival crosses us, where it comes within 5 ms | 2 of 25 / 2 of 31 | 3 of 32 / 4 of 38 |
| the same for sends with no print beyond | 5 of 1 210 / 6 of 1 202 | 4 of 568 / 3 of 562 |

- **Is a list of 0 and 3 sends believable? As a direction yes, as a count no.** The older test's 12 and 18 refusals a grid for the near limit are not a contradiction: there the engine sent again and again after a wrong refusal (2 413 and 2 400 refusals on 1 449 and 1 044 orders); the new rule makes one send an order. But the list knows only half of the evidence. Between the picture and the arrival it lets the other side's best move **away** from us and never towards us, and it leaves out the `seen` test that the same reader already computes. Two independent looks say the same: 7 - 10 % of the sends with a print beyond are truly refused (28 and 25 a grid of the near limit by `seen`; 6 and 11 % by the next book within 5 ms).
- **What it costs, version 4** (a refused stick takes the stored rule's lot, which is the engine's own second send):

| refused | February - July: $ / fall / risk-reward | October - 18 December |
|---|---|---|
| as run | 4 396 / 51 / 1.76 | 1 339 / 48 / 1.80 |
| the crossed list | the same | 1 344 / 48 / 1.80 |
| **the list and `seen` (my best guess)** | **4 412 / 51 / 1.78** | **1 384 / 48 / 1.87** |
| every send the next book crosses, however late it comes (too many) | 4 566 / 51 / 1.81 | 1 553 / 33 / 1.91 |
| every print beyond (the old rule) | 4 404 / 47 / 1.83 | 1 388 / 26 / 1.91 |

Version 1 moves the same way: 2 103 -> 2 118 and 909 -> 911 $. So no refusal test lowers version 4 by more than 4 $; the new rows are the careful side.

- **No picture = the order rests:** 174 of 7 301 sends a grid in February - July (2.4 %), 4 of 3 316 in October - December. Only 13 a grid of them had a print beyond. Refusing all 13 changes 4 396 to 4 392 $.
- **No fill from before the arrival.** In the code a print fills only when its ms is later than the arrival's; in the lots 0 of 38 748 fills come at or before it (four grids, both cells, both ranges). So prints of our own ms never fill us, which errs against us.
- **The second pass is not in the tables.** `new4`, and with it `versions.tsv`, is the first run: BTWUSDT of 20 October still fills there although the list refuses it. It is worth +5 $ for version 4 and -8 $ for version 1. The second run's own new sends are not judged again (12 in all).
- The list carries no coin name, only ms, side and price. With 3 sends that cannot hit a stranger; with a longer list it should carry the coin.
- **To do before the rule is called final:** let the list take `quote or seen`. It is a change of one line in `crossed_list` and one more engine pass; the exam does not need it, since the difference is under 1 % on one range and 3 % on the other.

### A.2 The autumn fall, 26 -> 47 $

**It is the rule, not one event, and it shows in autumn only.** The sticks whose price was still flying at our arrival now fill at the first send. They are 129 lots a grid of version 4's 485 in autumn, +215 $ at a risk / reward of 1.40, and alone they fall 53 $; the other 356 make 1 124 $ at 1.98 and fall 31. In February - July they are 186 of 1 490, +240 $ at 1.39.

- **Where it sits.** Grids 0 and 750: 6 - 10 December, 21 lots, of which POWERUSDT in one hour (10 December 17 h) is -32.5 $. One lot of it makes the difference: at 17:26:22 the long now fills 1 ms after the arrival at 0.11775 and loses 15.7 $; the old rule's second send took 0.11178 and lost 1.1. The next book, 10 ms later, has the offers 1.8 % under our price, so this very send may have been refused in life. Grids 250 and 500: 12 - 13 October, 9 lots, the minute of 13 October 15:20 UTC is -21 $ of 47.
- **Not one event:** without its worst coin-hour version 4 still falls 47 $, without the two worst 47. Drawn again from 3-day blocks, the fall goes from 21 .. 30 .. 39 $ (old) to 34 .. 43 .. 57 (new), deeper in 95 % of the draws. In February - July it is no deeper: 38 .. 46 .. 54 against 37 .. 44 .. 58, deeper in 31 %.
- **Version 1's 71 $** is the same minute of 13 October: a short that the old rule let in 10 ms later and higher (+3.2 $) now fills at once and loses 32.6 $.
- **H-621's «215 lots, -62 $»** are live's cell on every contract. In the set version 1 really trades the flying lots earn +136 $ (autumn) and +36 $ (February - July) at a risk / reward of 1.18 and 1.04; in version 4 +215 and +240 at 1.40. They are the weakest lots of the book and still pay.
- The range to carry: an autumn fall of 33 $ if every send the next book crosses was refused, 48 $ if none was.

### A.3 As in life, and the worst sensible, on the new lots

The same fixed values as section 2. Fixed 500 $, mean of four grids and of 24 draws of the flight. The new rule has been run at 4 ms only, so a draw of 5 ms and more takes the old rule's 8 and 16 ms lots, and a stick the rule changed at 4 ms (281 and 338 a grid in February - July, 215 and 234 in autumn) keeps its new 4 ms lot there. Without this stand-in autumn would read 1 181 / 46 and 667 / 72 for version 4: the $ do not hang on it, the fall does.

| | | largest fall | risk / reward | $ | won | months, $ |
|---|---|---|---|---|---|---|
| **as in life** | version 4, February - July | **53 $ (11 %)** | **1.71** | **3 781** | 61 % | 265 · 417 · 1 018 · 667 · 911 · 491 |
| | version 4, October - 18 December | **58 $ (12 %)** | **1.72** | **1 162** | 58 % | 647 · 331 · 184 |
| | version 1, February - July | 67 $ (13 %) | 1.50 | 1 847 | 53 % | 100 · 54 · 572 · 405 · 441 · 260 |
| | version 1, October - 18 December | 69 $ (14 %) | 1.45 | 795 | 53 % | 537 · 186 · 73 |
| **worst sensible** | version 4, February - July | **72 $ (14 %)** | **1.28** | **1 857** | 57 % | 109 · 186 · 439 · 431 · 445 · 233 |
| | version 4, October - 18 December | **89 $ (18 %)** | **1.41** | **627** | 54 % | 392 · 202 · 33 |
| | version 1, February - July | 103 $ (21 %) | 1.25 | 733 | 50 % | 24 · -31 · 167 · 287 · 187 · 85 |
| | version 1, October - 18 December | 123 $ (25 %) | 1.17 | 263 | 51 % | 273 · 80 · -90 |
| the engine, new rule | version 4 | 51 and 48 $ | 1.76 and 1.80 | 4 396 and 1 339 | 62 and 58 % | |
| | version 1 | 69 and 71 $ | 1.52 and 1.49 | 2 103 and 909 | 54 % | |

Superseded worst rows, with a new account's fee ($ / fall / risk-reward, before `В-391`): version 4 1 791 / 73 / 1.25 and 605 / 90 / 1.39, version 1 672 / 109 / 1.24 and 238 / 128 / 1.15; the money plan below +4 029 / 448 / 1.12.

- **Version 4 over version 1:** as in life +1 935 $ [1 518; 2 356] and +366 [73; 694]; worst +1 123 [767; 1 477] and +364 [130; 619]. Ahead in all nine months of both readings, and without a losing month in either. Its fall is the smaller one in 88 and 83 % of the draws as in life, in 100 and 96 % in the worst reading.
- **What the new rule changed against the old rows:** the $ hardly (3 755 -> 3 781 and 1 166 -> 1 162; worst 1 852 -> 1 791 and 727 -> 605, both with a new account's fee), the autumn fall much (32 -> 58, worst 47 -> 90), risk / reward a little (1.75 -> 1.71 and 1.81 -> 1.72).
- **The range of the fall between the draws:** as in life 42 .. 66 and 45 .. 76 $; worst 53 .. 90 and 69 .. 113. For words to the owner: about 60 $ on 500 (12 %), up to 113 (23 %) in a bad draw of the worst reading.
- **Filled within 4 ms of the arrival:** 59 % of version 4's $ in February - July (846 of 1 490 lots) and 66 % in autumn (306 of 485); on the old rule 58 and 64 %, the second engine's own numbers. Version 1: 57 and 77 %. So more than half of the money is made in the first 4 ms of an order's life, which is why the order's own way (section 6) stays the largest unknown.
- **The as-in-life marks of the exam**, by the formula of section 5 from these rows (gain 2 301 $, version 4 4 943 $): question 1: +210 and more / under +63; question 2: +555 and more / under +239. They are for the words about money; the verdict is taken on the engine's lots.

**«Частичный компаунд», version 4** (every order by the risk rule from the grown deposit, none over 1 000 $; 500 $ at the start, one deposit through both ranges, two draws of the flight):

| | largest fall, $ | the same in % of the deposit then | risk / reward | $ | worst trade | mean position | months: Feb - Jul, Oct - 18 Dec |
|---|---|---|---|---|---|---|---|
| the engine, a tenth of the prints | 348 | 8.1 (at most 8.5) | 1.39 | +10 818 | -95 $ | 713 $ | 278 · 545 · 1 871 · 1 832 · 2 480 · 1 240 · 1 436 · 931 · 156 |
| **as in life** | **299** | **6.2 (at most 6.3)** | **1.61** | **+14 776** | -95 $ | 891 $ | 353 · 847 · 2 917 · 2 345 · 3 021 · 1 750 · 1 969 · 945 · 582 |
| **worst sensible** | **451** | **12.3 (at most 14.0)** | **1.13** | **+4 237** | -117 $ | 627 $ | 86 · 199 · 607 · 942 · 848 · 288 · 901 · 421 · -109 |

- The worst reading has one losing month here, December. The fall comes late, on a grown deposit: 30 % of one position as in life, 45 % in the worst reading.
- The same stop in $ (deposit counted to 1 800 $) now has the smaller fall: 255 against 299 $ as in life, 295 against 451 in the worst reading, for the same money (+14 733 and +4 605). On the old rule the two were close (234 against 217). **It is the better form if he wants a smaller fall**; his own form stays sound.

## Summary on the old rule (order 8)

**The best working reading: version 4 with a third taken, as in life: 3 755 $ in February - July and 1 166 $ in October - 18 December on one 500 $ deposit, fall 54 and 32 $, risk / reward 1.75 and 1.81.** That is 85 % of what the engine shows. With every assumption at its hard value at once it still earns 1 852 and 727 $, about twice version 1 on the same terms.

**Why it holds.** It is paid for being hit by a crowd that sells through the price, and our order is 1.5 % of what that crowd trades past our price in 100 ms (a trade in ten: over 21 - 33 %). A later order misses trades, it does not spoil those it keeps: at 8 ms instead of 4, February - July, 1 739 $ go with missed fills and 174 $ with worse prices. Its smaller size on thin sides and the third at +2.5 % cut the lots where a bad exit hurts, so the errors of the engine cost version 1 more.

**What falls away.** The reinvested 52 - 70 thousand: it rests on taking all that printed in a second at 5 000 - 50 000 $ an order. The engine's fall of 47 and 26 $: count on 54 and 32, and up to 120 and 72 in a bad draw of the worst reading. Nothing else of the engine's advantage does.

## 2. As in life, and the worst sensible: every assumption at once

Version 4 (a third), one 500 $ deposit, fees and lots as `assembly.md`; **lots of the old post-only rule** (the repair takes about 6 - 8 % more off the $, `bounce-grid.md`; to be counted again on its lots). $ and fall: the mean of four grids and of 24 draws of the flight.

| | | $ | largest fall | risk / reward | won | months, $ |
|---|---|---|---|---|---|---|
| **as in life** | version 4, February - July | **3 755** | 54 $ (11 %) | 1.75 | 62 % | 241 · 366 · 1 001 · 694 · 905 · 535 |
| | version 4, October - 18 December | **1 166** | 32 $ (6 %) | 1.81 | 60 % | 619 · 335 · 212 |
| | version 1, February - July | 1 847 | 79 $ (16 %) | 1.54 | 53 % | 78 · 24 · 602 · 406 · 450 · 271 |
| | version 1, October - 18 December | 800 | 53 $ (11 %) | 1.51 | 54 % | 496 · 216 · 89 |
| **worst sensible** | version 4, February - July | **1 852** | 84 $ (17 %) | 1.28 | 57 % | 104 · 162 · 479 · 421 · 418 · 255 |
| | version 4, October - 18 December | **727** | 47 $ (9 %) | 1.50 | 57 % | 412 · 204 · 111 |
| | version 1, February - July | 760 | 115 $ (23 %) | 1.27 | 50 % | 20 · -50 · 243 · 268 · 183 · 81 |
| | version 1, October - 18 December | 383 | 73 $ (15 %) | 1.22 | 53 % | 299 · 109 · -25 |
| the engine | version 4 | 4 405 and 1 388 | 47 and 26 $ | 1.83 and 1.91 | 63 and 62 % | |
| | version 1 | 2 102 and 954 | 68 and 52 $ | 1.57 and 1.53 | 54 and 56 % | |

- **As in life version 4 keeps 85 % of the engine's $** (85 and 84 %), the worst sensible keeps 45 % (42 and 52 %). It has no losing month in either; version 1 has two in the worst one.
- **Its lead over version 1 does not hang on the assumptions**: as in life +1 908 $ [1 483; 2 333] and +366 [114; 653], worst +1 092 [700; 1 478] and +343 [150; 554] (3-day blocks drawn again); above version 1 in all nine months of both readings. The same error hits both, and version 1 more.
- What stood together, as in life / worst: news as measured in Tokyo (half 3.3 ms, one in ten over 7.2) plus the order's own way of 1.5 ms (one in ten over 3) / 3 ms (over 8), and 16 ms whenever 4 coins jump in one second · at most what printed beyond our price in 100 ms / a tenth of it, at the 2.5 % take too · the limit at the stop filled only by prints after its arrival / by ten times our $ · market exits by the book at our order's arrival / at the worst of three books, before, at and after it · our fee level / a new account's (out of the worst reading since `В-391`) · the exchange's 5 $ and lot step in both · an exit past the exchange's price border loses twice in the worst one. The flight is drawn once a second, so sticks of one second are late together; it takes the lots of the engine's own 4, 8 and 16 ms runs, between them by chance.
- Between the draws: as in life 3 579 .. 3 924 and 1 021 .. 1 301 $, fall 46 .. 69 and 25 .. 46; worst 1 690 .. 1 960 and 619 .. 861, fall 68 .. 120 and 31 .. 72.
- In the worst reading, one item put back to its lifelike value gives version 4: share of the prints +557 and +162 $, the flight +462 and +97, the exit book +446 and +78, the price border +111 and +31, the limit at the stop +88 and +19, fees +65 and +21.

## 1. Every assumption between a stick and a $

Each alone against the engine's 4 405 and 1 388 $ (version 4) and 2 102 and 954 (version 1); February - July | October - 18 December.

| what | the engine | the exchange | version 4, $ | version 1, $ |
|---|---|---|---|---|
| **flight of the news and the order** | 4 ms, always | the news alone: half 3.3, one in ten over 7.2 ms; the order's way is **not measured** | way 1 ms: -417 \| -123; **1.5 ms: -578 \| -183**; 3 ms: -1 225 \| -325 | -172 \| -123; -233 \| -168; -496 \| -273 |
| jitter instead of a constant | none | as measured | a constant of the same mean would give 3 725 \| 1 211, the spread gives 3 827 \| 1 205: no harm of its own | the same |
| thousands of orders at once | not seen | slower | 15 \| 14 lots a grid with 4 and more coins in the second: **-14 \| +10 $** in all: nothing to lose there | +23 \| -7 |
| **share of the prints we get** | all that printed beyond us in a second | who sells below us must hit us first, so at 300 $ all of it is the rule; a tenth if others stand with us | 100 % of 100 ms -73 \| -33; 25 %: -371 \| -165; **10 %: -797 \| -257** | -15 \| +19; -92 \| -65; -220 \| -117 |
| the queue at our price | a print strictly beyond is needed | a touch may fill us | errs against us: +97 \| +40 | +619 \| +30 |
| **the book we sell into** | the book at our order's arrival, 500 $ walked | the crowd eats it with us | worst of three books: **-654 \| -99**, fall 47 -> 74 and 26 -> 32 | -636 \| -168 |
| no stored book | the last price less the usual cost | | 47 \| 4 lots, their whole $: 180 \| 20 | 62 \| 3 |
| the market order's price border | none | 5 - 30 % off the mark price by contract | 18 \| 6 lots a grid pass it; loss twice: -80 \| -25 | -61 \| -32 |
| the limit at the stop | by prints at once | by prints after its arrival; behind a queue | -3 \| -3; ten times our $: -82 \| -12 | has none |
| the stop | our robot, on the last print, 4 ms | the same if the robot sends it; an order resting at the exchange starts without the news' flight but in its queue | in the flight row; the resting one **not counted**, needs own orders | the same |
| fees | 0.014 / 0.035 % | a new account 0.02 / 0.05 % | -78 \| -23 | -70 \| -25 |
| funding | none | at the hour marks | 4.75 \| 1 lots a grid stand over a mark, 1 099 \| 379 $: at 1 % of rate 11 \| 4 $ | less |
| lot step, 5 $ least order | none | both | -7 \| -1 | -7 \| -1 |
| order-count limits | none | 300 orders in 10 s, 200 resting a contract | all contracts with the cancels counted: 2 \| 1 windows over 300; our list alone none: 0 | 0 |
| contracts taken off | in the store | | all 576 \| 529 coin contracts that lived are there; the 149 \| 248 missing are shares and goods, not his list; two coins of December are missing. Those taken off since gave 664 \| 40 $: no hidden dead ones | 311 \| 19 |
| the last half hour of a contract | trades | no new positions (its notices; not checked by contract) | 3 lots, -47 \| 0 | +11 \| 0 |
| prints inside our own ms | all before us | some after | errs against us; inside the touch row | the same |
| two sticks at once | one deposit, a lot without room is not taken | the same | 23 \| 24 lots a grid refused: already in | the same |
| **post-only by the last print** | refuses by the print | refuses by the quote | being repaired: about -6 .. -8 % | a like share |
| another robot at our price | none | not visible in the tape | **not counted**; the 10 % row is its price | the same |

**The coordinator's rough counts, checked on the same lots (version 4, both ranges):** 5 793 -> 5 687 at 100 % of what printed past our price in 100 ms, 5 264 at 25 %, 4 746 at 10 % (his 5 684, 5 280, 4 769). Lots with at most 10 000 $ printed there: 737 a grid, +3 590 $, won 76 and 74 %; with more: 1 099, +2 341 $, won 55 and 54 % (his 700 / +3 446 / 74 % and 1 087 / +2 349 / 54 %). They stand: the thin sticks pay the most, so a tenth of the prints hurts where the money is.

**Not counted, and what it needs:** the order's own way and the matching queue in a stick, a stop resting at the exchange, another robot at our price (own orders or the machine of section 6); the mark price at each exit past the border (one minute marks only); the lateness of February - July (section 6, step 1).

## 3. Luck and choice, one line

With the lifelike engine under it and half of version 4's lead put down to choice (`tk1125-critic-2026-12-27-assembly.md`, section 6), **2 801 and 983 $ are left, 1.5 and 1.2 x version 1** (worst sensible: 1 306 and 555, 1.7 and 1.4 x); the luck of the days alone moves the lifelike $ between 2 996 and 4 593, and between 855 and 1 513.

## 4. The money plan he chose

Every order by the risk rule from the grown deposit from the first trade, no position over 1 000 $ (`В-390`). One deposit of 500 $ from 2 February through July, then October - 18 December; the mean of four grids and two draws of the flight; an order of 1 000 $ pays 5 bps more on its exit than one of 500 (the site's own walk at 2 x).

| version 4 | $ | largest fall, $ | the same in % of the deposit then | risk / reward | worst trade | mean position | months: Feb - Jul, Oct - 18 Dec |
|---|---|---|---|---|---|---|---|
| **as in life** | **+14 955** | 234 | 9.6 (at most 11.7) | 1.67 | -76 $ | 875 $ | 256 · 680 · 3 047 · 2 288 · 2 975 · 1 820 · 2 182 · 949 · 712 |
| as in life, a tenth of the prints (the page's default) | +9 448 | 191 | 9.5 | 1.44 | -77 $ | 683 $ | 216 · 351 · 1 679 · 1 629 · 1 893 · 1 117 · 1 601 · 546 · 359 |
| **worst sensible** | **+4 624** | 371 | 14.8 (at most 17.3) | 1.14 | -139 $ | 624 $ | 124 · 184 · 664 · 1 124 · 761 · 267 · 804 · 441 · 200 |
| version 1, as in life | +7 108 | 243 | 14.8 | 1.53 | -69 $ | 787 $ | 58 · 3 · 1 114 · 1 272 · 1 544 · 748 · 1 458 · 598 · 253 |
| version 1, worst sensible | +1 524 | 268 | 18.7 | 1.16 | -101 $ | 535 $ | 27 · -65 · 295 · 443 · 317 · -6 · 366 · 220 · -117 |

- The first position of 1 000 $ comes on 1 April as in life, 23 April in the worst reading. The largest fall in $ comes after that and is 23 % of one position (37 % in the worst reading).
- **The coordinator's count stands**: engine, a tenth of the prints: +11 615 / 224 here against 11 817 / 220 there (four grids against one).
- **The fixed 1 000 $ breaks the equal risk and costs nothing by it.** At its stop a flat 1 000 $ loses 13 .. 15 .. 24 $ (10, 50, 90 of 100 trades), at most 51; by the same stop in $ (stage of 1 800 $, mean position 960 $) it is 8 .. 18 .. 18. But the worst trades are not worse: one loss in a hundred is over 55 $ against 59, the worst -77 against -79, because the big losses are jumps past the stop and the equal-stop rule sends up to 1 386 $ into them. The money is the same: ramp and ceiling +14 955 / 234 against ramp and the same stop +14 690 / 217; worst reading 4 624 / 371 against 4 877 / 311. The quarter of trades with the widest stop earns the most at a flat 1 000 $ (6 033 $ of 15 742).
- **So his plan is sound as he said it**; the choice between the two is a matter of taste, not of $.
- What doubling the position buys: as in life 1 000 $ earns 3.1 x the fixed 500 $ rule (mean position 875 against 276); in the worst reading only 1.9 x, because a tenth of the prints does not fill it.

## 5. The exam: August and September 2026, once, on the repaired engine

Written before the pass. No price, lot or $ of these days was read; the marks come from the seen days only (February - July and October - 18 December, stored lots of `assembly.md`).

**What is frozen.**

| | rule |
|---|---|
| version 4 | his list by the price step of the day before (under 0.01 %), long and short; stick 5 % in 1 s; one limit 0.05 % short of the extreme after the 2 % bounce, taken away after 1 s; size = 5 $ at the stop (500 $ at most) x min(1, $ in the book between the extreme and the stop / 35 425 long, 50 067 short), full without a book; **a third** taken at 2.5 % from fill + 8 ms; the rest on the colour |
| its still coins | a long on a coin outside the list whose minute closes of the 240 minutes before the stick's minute stay within 10 %; the same limit, 5 $ at the stop, whole to the colour |
| both | at the stop's crossing a limit at the stop price for 100 ms, then market |
| version 1, the ruler | live: the list, the limit at the extreme, market at the stop, 5 $ at the stop |
| money | one 500 $ deposit a grid, never more than 500 $ out, no reinvestment, 1 x; the mean of the four grids |
| engine | the repaired post-only rule of H-621, 4 ms, fees 0.014 / 0.035 % (`В-269`), exits by the stored books; first gated on a seen range |

Nothing of this table changes after the first lot is seen. A pass that breaks for a technical reason may be run again; the reason is written before its $ are read. Versions 2 and 3 are printed beside and decide nothing.

**What to expect if these 61 days are like the seen ones** (3-day blocks drawn again, 5 .. 50 .. 95 %):

| | version 4 | version 1 |
|---|---|---|
| lots a grid | 260 .. 365 .. 565, of them 65 - 130 on still coins | 235 .. 325 .. 460 |
| $ | 945 .. 1 300 .. 1 740 | 395 .. 685 .. 1 060 |
| largest fall, $ (share of 500 $) | 20 .. 37 .. 46 (4 .. 7 .. 9 %) | 39 .. 58 .. 88 (8 .. 12 .. 18 %) |
| risk / reward | 1.65 .. 1.86 .. 2.17 | 1.37 .. 1.54 .. 1.73 |

**The marks** (old order rule; the formula below carries them to the new one):

| question | confirmed | refuted | in between |
|---|---|---|---|
| **1. does version 4 earn more than version 1 on the same days** | **+250 $ and more** | **under +75 $** | left open |
| 2. the $ of version 4 themselves | +650 $ and more | under +280 $ | left open |
| 3. its largest fall | less than version 1's and at most 50 $ (10 %) | not less than version 1's, or over 60 $ (12 %) | left open |
| 4. its risk / reward | 1.6 and more | under 1.4 | left open |

- **How the marks were made.** +250: a set with no gain at all passes it in 5 % of the draws. +75: a set with half of today's gain falls under it in 5 %. The same for the $: a set that earns nothing passes +420 in 5 %, one that earns half of today's pace falls under +280 in 5 %; +650 is that half.
- **What the exam can see.** With the whole gain it says yes in 100 % at the pace of February - July and in 71 % at the pace of October - December; with half of the gain in 82 % and 25 %. So a «left open» with few lots (under 240 for version 4, or under 60 on still coins) says the market was quiet, not that the rule is bad.
- **Question 1 is the exam.** 2 - 4 are read beside it, each by its own mark. Confirmed as a whole = 1 and 3 confirmed and 2 not refuted. Refuted as a whole = 1 refuted, or 2 refuted.
- **One formula for the repaired engine, fixed now.** When the seen days stand on the repaired engine, and before August is opened, the mark of question 1 is multiplied by (new gain of version 4 over version 1 on the seen days, both ranges added) / 2 737 $ (the old one: 2 303 + 434) and the marks of question 2 by (new $ of version 4 on the seen days) / 5 793. Marks 3 and 4 stay.
- **The same lots are read twice:** as the engine gives them and by the reading «as in life» of section 2, whose marks follow by the same formula from its own seen numbers. The verdict of question 1 is taken on the engine's lots, the words to the owner about money on «as in life».
- **After it** no lever, size or border is chosen on these 61 days; every later row on them is a re-choice and says so.

### The marks, frozen on the repaired engine (27.12.2026, pushed while the pass was sealed)

By the formula written above before the new lots stood, with H-621's table (`/tmp/tk1125-po/v-both/versions.tsv`, `t3/tk1125-post-only` @ b84abe823). Gain of version 4 over version 1: 2 292.58 + 430.21 = 2 722.79 $, factor 2 722.79 / 2 737 = 0.9948. $ of version 4: 4 395.54 + 1 339.41 = 5 734.95 $, factor 5 734.95 / 5 793 = 0.9900.

| question | confirmed | refuted | in between |
|---|---|---|---|
| **1. version 4 less version 1, the same 61 days** | **+249 $ and more** | **under +75 $** | left open |
| 2. the $ of version 4 | +643 $ and more | under +277 $ | left open |
| 3. its largest fall | less than version 1's and at most 50 $ | not less than version 1's, or over 60 $ | left open |
| 4. its risk / reward | 1.6 and more | under 1.4 | left open |

- **Mark 3 still says what I meant.** It asks for a smaller fall than live's on the same days, and on the new lots version 4 has it: 51.4 against 69.4 $, and 47.5 against 71.0. The room under 50 $ is thinner than when the mark was written (it was 47.0 and 26.4 then), so «left open» between 50 and 60 $ is now the likely place of a quiet miss, not a sign against the rule. The mark is not moved for that.
- The whole is read as before: confirmed = 1 and 3 confirmed and 2 not refuted; refuted = 1 or 2 refuted. The $ are the engine's, a third taken, closed $, the mean of four grids.
- These numbers are final: a later change of the seen lots does not move them. Nobody has read a lot of August or September for them.

## 6. The one thing that would change the picture most

**Our own order's way into the exchange inside a stick.** Everything else is either measured or small. News of a print reaches Tokyo in 3.3 ms at the middle, and in none of 178 crowded moments took 8 ms (`feed-lateness.md`); the rest of the 4 ms is an order nobody has timed. At 1 ms version 4 loses 417 and 123 $, at 3 ms 1 225 and 325; a constant 8 ms leaves 2 639 and 928. The second is the share of the prints (a tenth: -797 and -257), the third the book after the crowd (-654 and -99).

How to settle it without a live order, cheapest first:

1. **Free, no machine:** the news' lateness for February - July from the same free first-of-month files (1 March .. 1 July) with the code that read the autumn. It tells whether 3.3 / 7.2 ms holds in the months that earn the most. About five days of sticks.
2. **A small machine in the exchange's region for some days, without a key:** it writes the arrival of every print and quote and the round trip of an unsigned request on a warm connection each second and at once on every 5 % stick. Half the round trip is the lower edge of our way; its growth inside a stick is what no file has. Marks before it starts: half under 1.5 ms and one in ten under 3 -> the lifelike row stands; half over 3 ms or one in ten over 8 -> the worst flight row is the true one.
3. **What it cannot tell:** the matching queue behind the gate. That needs an own order and stays closed (`В-383`).

The share of the prints can be settled the same way without orders: on the same machine write the book's queue at our price at the arrival and after the stick. If the $ standing at the price 0.05 % short of the extreme are mostly gone before the prints go beyond, all of it is ours at 300 $.

False positive: on the repaired rule all hard values at once, his fee kept, take 3 251 of version 4's 5 735 $ (57 %) and lift its autumn fall from 48 to 89 $. On the old rule, what could make version 4 look good and is not - the shares of its $ that hang on one assumption: flight up to 1 550 of 5 793 $ (27 %), prints up to 1 054 (18 %), the exit book 753 (13 %), fees and border 206 (4 %); all at once 3 214 (55 %).
False negative: on the repaired rule the truly refused sends the list misses are worth +16 and +45 $ to version 4 (up to +170 and +214). On the old rule, what the engine refuses and life may give - touches that fill +137 $, prints inside our own millisecond (inside the same row), an own maker level better than taken (not counted).
Axes: time (nine months), side, his list and still coins, coins in the same second, contracts taken off, size of the position, flight.

## Development

- The refused list takes `quote or seen` (one line in `crossed_list`), then the new rule runs at 8 ms too: the as-in-life rows stand on stand-ins there, and the autumn fall hangs on them.
- The flying lots (129 and 186 a grid) are the weakest and the fastest: a robot that sees its own fill 1 - 2 ms after the arrival knows it was one of them. What it could do in that moment (leave at once, a tighter stop) can be read on stored lots.
- Print «as in life» beside the engine for every version on the page, by the same fixed values as section 2: one row, no new pass.
- The crowded seconds earn nothing (29 lots, -4 $ over both ranges): a limit of three coins in one second frees the deposit and the order counter, and can be tried on stored lots.
- The exit book is the third largest unknown and the only one a rule can improve: price the colour exits as limits at the best price for some ms before going to market (`t3/tk1125-exits-v4` has the lots).
- Step 1 of section 6 is an hour's work for one executor and needs nobody's permission.

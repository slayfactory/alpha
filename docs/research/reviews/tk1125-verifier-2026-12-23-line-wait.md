# TK-1125 verifier: line-wait @ 26b4168ac (PS-1491 as amended by PS-1492)

RETURN for the merge and three words. The keys, the replay and the money are clear: the re-check reads only the merge of master and the repaired lines.

Scope vs owner words: «и 4мс даже длинная задержка для колокации» - 2, 4 and 8 ms are in the table; at 2 ms waiting costs (below). «проверь еще с ебаным шагом цены монеты» - the note has no row by price step; mine is below. «не забывай проверять себя в спеке на хуйню» - the sentence is attacked in section 3.
Speed first: own numba replay from raw ticks, 903 or 1 637 orders a cell, 27 - 33 s a batch, one core, no engine lock, no build, no download.

## What must change
1. **Merge of master: conflict** in `src/wickentry/book/flight.rs` (`pub mod border; pub mod joint;` of master against `pub mod wait;`). Taking both lines is not enough: the branch changed `priced(lots, price, gaps, any)` to `priced(lots, price, &Charges)`, and master still calls the old form in `border.rs:164, 228`, `joint.rs:298, 399, 436, 467`, `flight_lots.rs:69, 133`, `flight.rs:990 - 992, 1012`. After the merge the stored tables of `book border` and `book joint` must come out unchanged: name that check in the card.
2. `kb/task/TK-1125/line-wait.md:16` «Unknown exits are not in the real sum» is false: `Charges` charges each of them the worst quarter, and only with that charge do my sums meet the table. Say: charged as the worst quarter, 1.2 - 1.8 % of exits.
3. The note does not say that N = 2 on source 5 % is not the pick of the registered rule (it is N = 1), nor that `whole` is above zero under both ties too.
4. The coarse price step is not in the note; the table of section 4 may be copied.

CI: GC and Quality are a success on 26b4168ac (read by me). No Python computing code in the diff.

## 1. Keys
- `bn`: the send is decided on prints not later than the send's own print: N ms passed since the print of the last extreme, the bounce seen since then. No later print is read.
- `bi=1` moves only the place of the order inside its arrival millisecond (before its prints instead of after); exits are untouched.
- Own replay from raw ticks, engine tie and after tie. Four grids of the 5 % robot at 4 ms: N = 0, 1, 2. Grid p0 only: N = 0, 2 at 2 ms; N = 2, 8 at 8 ms; N = 0, 2 of the 4 % robot. **No fill missing on either side**; price, arrival, rejections, old-extreme flag and size equal on every fill. The fill's millisecond differs on one fill a cell at most (BULLAUSDT 1793091144849, mine 1 ms earlier).
- Gate: my sums of the N = 0 row and of stored cell 401 are identical at all three prices. The row-for-row comparison of 401 and 421 is the executor's script; I read it, I did not rerun it.

## 2. Recount ($ a 500 $ deposit, mean of four grids, my account; the note's number in brackets)
| source 5 % | engine tie: real | own side | book after | after tie: real | own side | book after |
|---|---|---|---|---|---|---|
| 4 ms, N = 0 | 387 [8..800] (378) | 264 [-93..636] (255) | 344 [-34..741] (336) | 631 [226..1088] (634) | 483 (486) | 561 (563) |
| 4 ms, N = 1 | 537 [178..937] (527) | 473 (463) | 555 (545) | 528 [181..900] (529) | 432 [91..797] (433) | 532 (533) |
| 4 ms, N = 2 | 528 [225..845] (529) | 496 [197..808] (497) | 519 [207..840] (520) | 642 [293..1042] (643) | 591 (592) | 624 (625) |
| 8 ms, N = 2 | 296 [57..534] (297) | 267 [31..504] | 283 [43..523] | 330 (331) | - | - |
| 4 ms, whole | 659 [340..1009] (660) | 610 [296..957] | 671 [327..1037] | 809 (810) | 751 | 805 |

The four sums hold. Gain of N = 2 over N = 0, engine tie: real +141 [-212..447] (note +151 [-186..467]), own side +232 [-74..518], book after +175 [-120..435]; after tie +11, +107, +64.

### The named deviation: the resend at N = 0
Replayed by PS-1492 point 3 (first print after the knowledge of the rejection). The fills are the same in 98 - 99 % of cases. Of 3 406 fills by the rule (two ties, four grids) 44 have no stored twin with an exit: 36 took the exit of the stored fill of the same blow moved by the entry price, 8 stay out of the sum.

| real price | N = 0 stored | N = 0 by the rule | moves | N = 2 less it | N = 1 less it |
|---|---|---|---|---|---|
| engine tie | 387 | 394 | +7 [-39..56] | +134 [-195..429], was +141 | +143 [-91..365], was +150 |
| after tie | 631 | 599 | -32 [-113..33] | +43 [-359..353], was +11 | -71 [-368..195], was -103 |

Own side and book after move by the same +6 .. +7 and -32 $. **No word changes**: the gain is unproven either way, and the plain order stays unproven at the own-side (271 [-81..637]) and after-book (350 [-23..737]) price.

## 3. The sentence
«On the 5 % robot waiting 2 ms … gives a sum above zero by its band under both ties and all three prices … which neither the plain order … nor the robot's own cancel has … It is the sturdier robot, not the richer one.»

- True as arithmetic for N = 2 and for the plain order. **Not special to N = 2**: at 4 ms every waiting row (1, 2, 4, 8, 20 ms and `whole`) is above zero by its band under both ties and all three prices (the lowest lower end is 50 $, 20 ms at the own-side price). `whole` was already stored (cell 402) and earns more: N = 2 less `whole` is -131 [-330..50] real, -114 own side, -152 [-328..2] after; under the after tie -167 [-356..6], -161, -181 [-366..-11]. The sentence must name it.
- The plain order fails the real price by a hair (note -7, mine +8 at the lower end) and only under the engine tie. At a 5 ms arrival it passes all three prices (564, 429, 512).
- **The own cancel: the sentence is wrong as worded.** It is above zero under both ties at all three prices: 443 [163..737] / 416 / 419 and 604 [249..991] / 504 [136..898] / 552 [168..959]. It fails only when the cancel lands 1 ms behind the order: 318 [-14..683] / 245 [-70..595] / 289 [-27..636]. No waiting row had such a test: they have no cancel.
- **At a 2 ms delay waiting costs**: N = 2 less N = 0 is -242 [-534..13] under the engine tie, -407 [-692..-157] under the after tie. The sums there are 1 067 / 1 324 $ without a wait and 827 / 919 $ with 2 ms. For a colocated robot this row is the nearer one.
- Two ties at three prices are one test on mostly the same trades, not six.
- «Sturdier» rests on the spread between the ties (114 $ against 256 $), a description, not a tested difference.
- **What the pick costs.** The registered rule (PS-1492 point 4) picks N = 1 on source 5 %, not 2. In my block draws the best of the waits 1 - 20 is overstated by about 37 $ (own side 36), 63 $ with N = 0 in the row (own side 46); N = 2 is the best in about half of the draws. The chance of such a best row with all true sums at zero is 0.005 at most. So the sign survives the pick; the level is nearer to 490 $ than to 529 $, and the number 2 does not survive. MAIN (source 4 %) reads «still hangs on the ms». All of it on seen days.

Suggested: «On the 5 % robot at 4 ms any wait after the last extreme (1 to 20 ms, or the whole millisecond) keeps the sum above zero under both ties and all three prices; the plain order does so only under one tie. The whole millisecond earns most (660 $), the registered rule picks 1 ms (527 $), 2 ms gives 529 $. The gain over the plain order is not proven, and at a 2 ms delay waiting costs.»

## 4. For the site: source 5 %, 4 ms, real price, engine tie, mean of four grids
| | N = 2 | cell 403 (own cancel) | `whole` |
|---|---|---|---|
| $ | 528 | 450 | 659 |
| trades a grid | 353 | 319 | 365 |
| wins | 172 (49 %) | 156 (49 %) | 186 |
| win / loss | 1.69 | 1.64 | 1.68 |
| drawdown $, mean / worst grid | 61 / 63 | 44 / 45 | 43 / 46 |
| Sharpe | 6.9 | 6.2 | 8.3 |
| October / November / December | 309 / 114 / 105 | 308 / 56 / 86 | 434 / 125 / 100 |
| long | 385 [126..727] | 306 [84..630] | 410 |
| short | 143 [-45..336] | 144 [-78..368] | 249 [49..459] |
| worst trade | -17.4 | -17.4 | -18 (note) |
| without the ten best | 278 | 197 | 402 |
| without two coins | 253 | 215 | 345 (note) |
| most frequent price step over 0.05 % of price: trades, $ | 42, +32 | 38, +6 | not counted |
| finest price step over 0.05 % of price: trades, $ | 30, +26 | 26, +14 | not counted |

N = 2 less cell 403: +78 [-76..231] real, +74 own side, +93 [-42..231] after: not proven. The drawdown of N = 2 is larger by 17 $. Coarse-step coins carry 6 % of the sum; without them N = 2 gives 496 $. On grid 0, which the site draws: N = 2 354 trades, 522 $, drawdown 59, Sharpe 6.9; cell 403 321 trades, 455 $, 45, 6.4.

## Not checked
The money of source 4 %; the fills of the 4, 8 and 20 ms rows at 4 ms and of N = 0 at 8 ms by my own replay (their money is summed from the stored lots); the entry 2 and 8 ms replay on grids other than p0; the choice price by months; `book wait` after a merge with master.

RETURN t3/tk1125-line-wait 26b4168ac913ce5ea0e9c7288d7e5bffe6553c6d

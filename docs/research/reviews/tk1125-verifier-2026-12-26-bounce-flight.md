# TK-1125 / H-582 verifier: a smaller bounce against the flight - RETURN for five texts, every number stands

Branch `t3/tk1125-bounce-flight` @ 3c53458f028ce142a210e730df6ca7e137d362a8, page `kb/task/TK-1125/bounce-flight.md`. 26.12.2026. % of one 500 $ deposit, mean of four grids, 1 Oct - 18 Dec 2026 (seen days). 1 % = 5 $ = 1 R. No run and no code change is asked for.

**Verdict: RETURN, texts only.** All 50 rows, the blind count and the fills come out the same by my own code. Three sentences are wrong or too wide, and the 2 ms figures stand without the caveat that decides them:
1. «A smaller bounce does not get the order in time for a hit the 2 % order misses» is against the page's own table: at 8 ms the 1 % order fills on 498 blows a grid where the 2 % order never does.
2. **297 % at 2 ms is the engine's own account, not a place we can stand at.** If only the 301 crowded blows still arrive at 8 ms, the row is 199 % against 191 at 4 ms.
3. On the fine step «2 % is better at 8 ms» is not shown either: the 18 points are one coin and the refused blows. On every contract the direction holds.

Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - answered: the smaller bounce enters earlier in a stick that still flies (62 shared lots a grid at a worse price: - 42 % against + 10). «можно подумать над снижением до 2 мс если это чето даст» - the page gives the row and not what it hangs on. Inside the words.

Speed first: money rows a few seconds, the tape 27 s on 4 threads (measured); no engine run. The engine turn of the branch was four grids in about two minutes each; the walk is the long part and ran once for all flights.

## How
Own files `kb/task/TK-1125/bounce-flight-verify/{money,tape}.rs`, no crate of the project; outputs `money.txt`, `money2.txt`, `tape.txt`. Read: `hold-granted.tsv` of the five flights, the four grids' `blow-orders.tsv` and `rr-lots.tsv` from `runs.tgz`, the tick store. **Not rebuilt: the $ of a lot through the vendor's book.** The walked lots are deleted, so a lot's $ is the stored one.

## 1. The diff
- `book hold --granted`: off by default; it writes one more file and touches no other table. No test of the flag. 0 granted lots without their own filled order (time and price); at no moment more than 500 $ held.
- The reader's three tests cover the following of the extreme, the whole ms and the quartiles. `lots.rs` (concentration, print by print) has none; its concentration rows I looked at come out the same.
- One quiet place, harmless here: `looks/src/bouncelead/mod.rs:279` turns a thread that died into an empty list; the output prints «not read 0», so it would be seen.
- GC and Quality are success on the head SHA, the merge with master 0935386ed is clean, `kb.py check` 0 errors.

## 2. The rows by my own reader
| row | lots | % | minus lots, their $ | fall % | less the 2 % bounce, by coin-days |
|---|---|---|---|---|---|
| fine, 2 % at 8 ms | 363 | 104.7 | 178, - 1 009 | 10.3 | - |
| fine, 1 % at 8 ms | 486 | 87.1 | 257, - 1 469 | 16.6 | - 18 [- 71; + 35] |
| fine, 2 % at 2 ms | 457 | 297.3 | 182, - 970 | 8.3 | - |
| fine, 1.5 % at 2 ms | 534 | 318.8 | 229, - 1 214 | 9.5 | + 21 [- 12; + 56] |
| every, 2 % at 8 ms | 1 072 | 157.5 | 568, - 3 116 | 32.8 | - |
| every, 1 % at 8 ms | 1 517 | 70.4 | 853, - 4 649 | 52.4 | - 87 [- 195; + 21] |
| every, 2 % at 2 ms | 1 236 | 499.2 | 576, - 2 892 | 20.3 | - |
| every, 1.5 % at 2 ms | 1 482 | 532.9 | 713, - 3 547 | 19.4 | + 34 [- 22; + 90] |

The other 42 rows are in `money.txt`, equal to `tables.md`; bands within 7 points (other draws).

**Blind count, own tape reader:** the 1 % print in the same ms 60.9 of 100; in time at 8 ms 57.9 against 57.7 (page 57.8, one blow); the engine's 2 % print found again on 3 082 of 3 087 (page 3 083).

**The orders followed print by print** (bounce, flight, refusal, second send), ten cells against the stored orders of grid 0: 3 612 - 3 624 of 3 639 the same, the number of refusals the same on all 3 639. At 2 ms, 2 %: 1 432 fills against 1 431.

**Exits by the tape:** the first print of the closing side at the exit's ms gives 1 922 $ for 2 % at 2 ms where the stored account has 1 470 (4 ms: 1 299 and 959; 8 ms: 713 and 532; fine lots of the joint deposit). The book takes about a quarter at each flight, so the order of the flights is not made by it.

## 3. The attack
### «No smaller bounce beats 2 % at 8 ms»: what the 1 % row's minus is made of
| 1 % less 2 %, 8 ms | fine: lots, % against % | every contract |
|---|---|---|
| shared, same price | 289, + 86.7 / + 84.3 | 839, + 100.4 / + 98.0 |
| **shared, filled at an earlier, worse price** | **62, - 41.7 / + 10.0** | **188, - 125.4 / + 28.9** |
| new | 132, + 43.0 | 483, + 93.8 |
| lost | 9, + 13.9 | 38, + 32.0 |

- **Which extreme: yes, the whole of it.** The page's reason is right and here it has its size.
- **The re-send after a refusal: on the fine step it decides the sign.** Blows refused in neither row: 1 % 94.0 against 79.1, + 15 [- 34; + 63]. The minus sits in the blows with a refusal: the smaller refused - 8, both - 8, the 2 % alone - 16. The last is not the re-send but the same early fill. On every contract blows without a refusal still read - 42 [- 148; + 63]. For 0.5 % and 1.5 % on the fine step - 3 and + 1.
- **One order a blow:** where the earlier lot is already out before the 2 % order fills (24 lots a grid fine, 72 every), I let that second order go too: 103.6 against 104.7 fine, 94.8 against 157.5 every. It catches up on the fine step and is not ahead; on every contract it stays behind. No deposit was shared again. What else a second order in the same minute could catch is not counted.
- **One coin on the fine step:** IRYSUSDT - 64 of the - 88 $, without it - 24 $ (- 5 points); without 23 October - 31 $ (`concentration.tsv`). The page's «not one coin, day or month» is counted for every contract and is right there.
- So: no smaller bounce is ahead at 8 ms by any of these cuts, except 1 % on the fine step in blows refused in neither row, and that band is wide on both sides of zero. «Beats» stands; «2 % is better» stands as a direction on every contract alone.

### 297 % at 2 ms against 191 at 4 ms
- **The engine's own account: yes.** Cell 4041 of the same run, fills rebuilt from the tape. The landed `delay-curve.md` (H-497) had 304 against 200 before `stop-news`. Difference + 106 [+ 26; + 197] by blocks, [+ 44; + 176] by coin-days.
- **The evening: no.** Without 23.10 19:55 - 24.10 01:30 it is 305 against 201, + 104.
- **Three coins: a good part.** POWERUSDT, QUSDT, AINUSDT give 69 of the 106; without them 202 against 164, + 38 [- 7; + 85] by blocks. The pick leans against the gain by design. The row's own three best (POWERUSDT, BTWUSDT, AINUSDT) are 113 of the 297. Without the three days it gains most on + 62 [+ 5; + 119]. Every contract without its three coins + 142 [+ 84; + 201].
- **It hangs on one millisecond.** 173 of the 457 lots are hit in the first ms after the order is in the book and bring 155 of the 297 %. At 4 ms the same is 123 lots and 97 of 191.
- **It hangs on the crowd.** 301 blows have 1 000 prints and more in the 24 ms before the send:

| the 301 crowded blows at | the rest at | fine % | less 191 at 4 ms, blocks | every contract % |
|---|---|---|---|---|
| 2 ms | 2 ms | 297 | + 106 [+ 26; + 197] | 499 |
| 4 | 2 | 271 | + 80 [+ 32; + 137] | 464 |
| **8** | **2** | **199** | **+ 8 [- 74; + 96]** | 384 (+ 131 [+ 42; + 223]) |
| 8 | 4 | 120 | - 71 [- 130; - 20] | 172 |

  The lots of two flights are put side by side, the deposit is not shared again. H-497 read the same: + 56 $ of + 518.
- **The news alone.** `feed-lateness.md` (branch `t3/tk1125-feed-late` @ 6e4829e95, not verified) has the print reach a recorder in Tokyo 2.7 ms after its time at the middle, within 2 ms in 7 of 100 sends. 2 ms for news and order together is below that.
- **For the owner:** 297 is right as what the engine gives if every order stood 2 ms after the print; it is not what a faster line would bring. Of the gain on the fine step nearly nothing is left if the crowd holds the orders to 8 ms.

## 4. The page's words
- Numbers against tables: equal, all I compared (heading, both tables of rows, attack, concentration, `moved.md`: BTWUSDT 11 / 27 / 36 ms, six gains, three losses, one of the 2 % row alone).
- Direction and not closure: kept; «no row is chosen», trials named.
- «The hits that come within 1 - 3 ms of the print cannot be caught by any order sent at a bounce» is not so at 2 ms: the hits 3 ms after the print are the 173 lots above.
- «A smaller bounce whose order follows the extreme» is no open question: the print that makes the new extreme is the one that fills the resting order.

## Ready texts
1. Heading, for «The thesis is not seen: …misses.»: «The thesis is not seen. For the hit at the extreme where the 2 % order is sent the smaller bounce wins no time. At 8 ms the 1 % order does fill 498 blows a grid that the 2 % order never fills (every contract). Fine step: 132 new lots bring + 43 %, and 62 shared lots filled at an earlier extreme cost 52 (- 42 against + 10).»
2. Heading, after the 2 ms figures: «The 2 ms rows are the engine's, for an order that stands 2 ms after the print every time. 173 of the 457 lots are hit in the first ms after that (155 of 297 %). With the 301 crowded blows at 8 ms and the rest at 2 the 2 % row is 199 against 191 % at 4 ms (+ 8 [- 74; + 96]; verifier), as in `delay-curve.md`.» And at path (c): «only if a line of 2 ms is real in the crowd».
3. Path (b): «the hits that come within the flight cannot be caught by an order sent at a bounce».
4. Not checked, for «A smaller bounce whose order follows the extreme …»: «A second order in the same blow after the early lot is out. With the 2 % order as that second one: 104 against 105 % fine, 95 against 157 every contract (verifier, 1 % at 8 ms, no new deposit account).»
5. Concentration, after «Not one coin, day or month»: «On the fine step it is: IRYSUSDT - 64 of - 88 $, without it - 24; and on blows refused in neither row 1 % is + 15 [- 34; + 63] (verifier). There the 18 points are no measured lead of the 2 % bounce.»

Optional: the card `kb/task/TK-1125.md` does not name the page; the bank row H-582 says «no time is won» without the 498 blows and without the caveat of 2 ms.

## Where it can go
- The early fill is the cost and the new fills are the gain: a rule that tells them apart at the send (how many extremes the blow has made, prints in the last ms) would keep the + 43 and leave the - 52. Blind count first.
- The second order after the early lot is out, as a cell of its own: it takes the fine step from - 18 to - 1 without any choice.
- The 2 ms question is one of the crowd, not of the line: lateness by class of crowd is the count that decides it.

## Not checked
The vendor's book at the exits; the place in the queue; a second blow inside the same minute; days outside 1 Oct - 18 Dec; the place-of-fill table (tips A and B) was not rebuilt.

# TK-1125 verifier: the joined branch of the doubling (cell C, `alpha-rows`, the critic's two records), 30.12

**RETURN t3/tk1125-double-join efcdb31190da0362b048b67cfc2f9603a84004f1.** The page's numbers equal the tables and the program. Two things return it:

1. **C's rule looks a few ms ahead, and the page does not say so.** Room and «one lot a coin and side» are judged at the fill. A robot has to judge them at the send, and there C makes **about 8 170 | 1 680 $ in place of 8 621 | 1 888** (x 1.87 | x 1.26 of version 4 in place of x 1.98 | x 1.38).
2. **The head is not on origin.** efcdb3119 is a local commit; `origin/t3/tk1125-double-join` is 6437d2bfb, which does not hold C at all. CI has not run on efcdb3119, and its worktree has uncommitted text edits (`docs/COMMANDS.md`, `double-set.md`, `fast-rows.md`).

Scope vs owner words: «выясни как удвоить прибыль без просадки или с малой просадкой», «или приблизиться к удвоению» -> one frozen cell, its roads, stresses and marks; the program and its refusals serve that. Nothing of another task in the diff.
Speed first: the tables were read on the PC by a scratch Rust replay (under 1 s for all rows of both ranges); on srv two parallel calls of the program, 26 and 30 s, output to stdout only, nothing written there.

FJ = February - July, OD = 1 October - 18 December 2026, FJ | OD; $ on 500 $, mean of four grids, launch brake, 4 ms unless said. Measured on stored lots; the unfilled orders' part is an estimate (below).

## 1. The look ahead in the refusal

`looks/lots/src/deal.rs`, `deal`: lots go by their fill; `held.retain(|h| h.0 > t_in)` and `apart ... > t_in` ask what is open at the **fill**. The brake is read at the send, rightly. The size and the ceiling use only what is known at the send. No lot's own result enters anything.

**Where it bites:** a coin falls 3 %, the stick is bought; at 5 % version 4's order goes out; the same move stops the stick out 2 - 11 ms later, before version 4's order fills. At the fill the stick is gone, so version 4's lot is taken. At the send the stick is still open, so a robot that keeps C's rule does not send it.

- These are **119.0 | 43.0 lots a grid, +487 | +170 $: 11 | 32 % of C's gain over version 4** (4 259 | 522 $).
- The other way round is not possible for a robot either: when the stick is still open at version 4's fill, the replay drops version 4's lot, but a resting order cannot be taken back at its fill.
- Version 4 alone has no such lot: its own $ hardly move (4 362 -> 4 387, 1 366 -> 1 370).

| judged at | version 4, $ | C, $ | x | C's fall % |
|---|---|---|---|---|
| the fill (the page) | 4 362 \| 1 366 | 8 621 \| 1 888 | 1.98 \| 1.38 | 7.17 \| 5.80 |
| the send, orders that later filled hold their $ from the send | 4 387 \| 1 370 | 8 170 \| 1 701 | 1.86 \| 1.24 | 7.17 \| 5.88 |
| the send, unfilled orders hold their $ too | 4 377 \| 1 335 | 8 167 \| 1 679 | 1.87 \| 1.26 | 7.17 \| 5.80 |

**So the brief's question, orders SENT against lots FILLED:** not said on the page (`spec-v10.md` 13.1 says it for version 4 alone; the critic's first record says «no harm», for f at 1 000 $ of room). Unfilled orders holding room cost C only 2 | 22 $; the coin's own open stick costs 451 | 187 $.

By flight, filled orders only, C and its x of version 4:

| flight | at the fill | at the send |
|---|---|---|
| 3 ms | 9 773 \| 2 483 (1.98 \| 1.48) | 9 199 \| 2 243 (1.86 \| 1.34) |
| 6 ms | 6 823 \| 1 024 (1.97 \| 1.22) | 6 514 \| 868 (1.87 \| 1.03) |
| 8 ms | 4 194 \| 628 (1.78 \| 0.92) | 4 059 \| 624 (1.71 \| 0.91) |

**What stands:** near on FJ (over 7 415 $ and x 1.7), the falls, and C beside B: with everything at the send B makes 8 130 | 1 776 $, fall 7.62 | 5.88. The same few ms are in every joined row (D4 40 ms 10 134 | 2 234 -> 9 617 | 2 061).

**The other rule a robot can keep** (seen days, not a proposal to swap the cell): version 4's order goes out whatever its coin's stick does. That keeps the lots, and the falls add up:

| version 4's order beside its coin's stick | $ | fall % | most out, $ |
|---|---|---|---|
| room 500 $, the stick's $ counted | 8 312 \| 1 703 | 7.40 \| 5.80 | 499 |
| room 500 $, the stick's $ not counted | 9 043 \| 2 185 | 9.54 \| 5.80 | 685 |
| room 1 000 $ | 8 995 \| 2 269 | 9.54 \| 5.83 | 993 |

**To do:** name the moment in C's rule («judged at the send» or «at the fill, a replay's convention») on the page, in `double.md` and in the card, with the figures at the send beside 8 621 | 1 888. Better: a key of `alpha-rows` that judges at the send, and C's row by it on every road, before C is read on more unseen days. The marks compare C and version 4 under one convention, so they can stay, but they must say which.

**How it was counted.** My replay, written from the rule: at the fill it gives the program's version 4, C, B and D4 40 ms to 0.1 $, 0.01 point and 0.1 lot on both ranges. Unfilled orders come from the engine's order list (all 14 669 | 4 323 table lots are found in it): 13 851 | 4 734 a grid, on the list's coins only, size by the blow (5 $ of risk over a quarter of it), held for 40 ms or 1 s. Still coins' unfilled orders are not in, so that part is a lower bound. Ties at one ms move FJ by up to 11 $.

## 2. The numbers

- **By a script over the page and the tsv:** 1 652 printed numbers of the tables of C, D4, A, B, f, of the falls by month and of H-642: all equal. 513 of the older tables (rows a - h, roads, stresses, item 9): 512 equal, one cut and not rounded (`FJ 250 $` per risk 213, tsv 213.6).
- **Months sum to the range** in all 1 206 rows to 0.3 $ (the lot after 31 July is 11.8 $ for C, as the page says «12 $»).
- **The program again:** C at 4 ms, with every stop at once and with the first ms missed are the lines of `c-rows.tsv` byte for byte.
- **The critic's figures with no tsv:** 40 over 20 ms inside C +66 | +168 $: right (8 554.8 | 1 719.9 at 20 ms). D4 9.03 % and A 7.78 % with 500 $ of room and every stop at once: right.

## 3. C in words and in the code

Right: the ceiling cuts after the brake's share (`measure.rs`, `card`); 40 ms from the arrival; one 500 $ room over both streams; version 4's sizes and rules untouched. **But not its lots:** beside the sticks version 4 has 1 323.0 | 401.2 of its 1 483.5 | 474.8 lots a grid. The page should say that the sticks take 11 | 15 % of them away.

## 4. The critic's nine texts, the words

- All nine of the second record are in, none softened. The first record's nine stand; its «every stop at once» row carries the corrected 8 975 | 1 206 and 89 %.
- «Near» and «twice» are used as the frame has them: C near on FJ, twice missed by 99 $, OD under near.

## 5. The refusals, documents, links

- The three refusals (`spec.rs`: a key twice, a still cap without still sticks, a longer preset name without its preset) are right and have a test each. GC and Quality are a success on 6437d2bfb, which holds all the Rust of efcdb3119 (the merge after it brings texts, a tsv and a rows file).
- `python tools/kb.py check`: 0 errors. `chron.py check` (needs `PYTHONUTF8=1` on this PC): 6 broken links of older entries, none of this branch. No conflict with master 4f77121cf.

## Small texts (no RETURN by themselves)

1. `double-set.md`, «Falls by month»: «The new variant falls deeper ...» speaks of D4. C is 6.58 in April and 7.17 in July.
2. «## Result»: «Best row: f» and items 11 - 14 «No pick here» stand beside a frozen C; a word that they are the state before the choice.
3. C misses lines the frame asks of every row: the longest losing run, $ without the ten best sticks and without the best coin, the most out (500 | 488 $ by my replay), and that no larger version 4 stands beside it since its bad case is under version 4's own (7.18 | 5.80 against 7.34 | 7.53); the paired share is not counted.
4. «C by month»: «% of 500 (and $)» reads as the fall in $; the $ are the month's profit.
5. `docs/COMMANDS.md` names `bin/alpha-rows.old`, and items 11 - 14 name the program of 8f4fb398d: both are mended in the uncommitted edits, commit them.
6. The Chronicle rows H-639 and H-642 still have their first «next step»; C and its marks have no entry there.

**Not checked:** the engine's cells and stored lots behind the tables; the bad case, the as-in-life roads and the stresses judged at the send; the critic's redraws and planted lots; `t3/tk1125-double-days` and `t3/tk1125-double-2025` (out of scope, no table of theirs opened; one commit title of `double-days` with C's ratio on the 72 days was seen in the log).

# TK-1125 verifier, second reading: the doubling and the 72 days on one branch, 30.12

**LAND t3/tk1125-double-days 9465057561998ce3083d3a31ebe36c7166e0bb3f.** Both causes of my RETURN of efcdb3119 are repaired. C, version 4 and the hard road were recounted by my own replay from the lot tables: the 4 and 3 ms figures are equal to the page to 0.1 $ and 0.01 point. Eight texts below, none of them a false number or rule in the word.

Scope vs owner words: «выясни как удвоить прибыль без просадки или с малой просадкой», «почему по 18 декабря?) ты даун? я сколько раз просил считать по вчера», «можно ли то что делается ускорить кратно?» -> C through 29 December, on days the cell was not chosen on, by one program. Nothing of another task in the diff.
Speed first: 16 tables (13 MB) copied once from srv, all my rows and draws counted on the PC; nothing computed or written on srv.

Head: `t3/tk1125-double-days` @ 9465057561998ce3083d3a31ebe36c7166e0bb3f, local = origin, holds bacafbcee; no conflict with master 4f77121cf. GC and Quality are a success on this head (runs 52793717359, 52793717174).

## 1. My two causes and six texts

| what | state |
|---|---|
| cause 1, the room and «one lot a coin and side» judged at the fill | repaired: the send is the default of `alpha-rows`, `judge=fill` a label; page, card, `double.md` and COMMANDS carry 8 170 \| 1 701 $, fall 7.17 \| 5.88 %, with 8 621 \| 1 888 $ named «a replay's convention» |
| filled or unfilled orders | plain: «The tables hold filled orders only», the unfilled orders' part (2 \| 22 $) named as my estimate |
| cause 2, the head not on origin | repaired |
| text 1, falls by month speak of D4 | repaired |
| text 2, the state before C was chosen | repaired |
| text 3, the frame's lines (losing run, ten best sticks, best coin, most out, no larger version 4) | repaired; «1 323 \| 401 lots» there is my figure at the fill and says so |
| text 4, «% of 500 (and $)» | repaired in C's own table; the same heading still stands over the H-642 months (`double-set.md:407`), where the brackets are the profit too |
| text 5, the program's name in COMMANDS | repaired |
| text 6, Chronicle rows H-639 and H-642 | not done: the first «next step» stands in both, C and its marks are not there |

## 2. The merge

`git diff bacafbcee 946505756 -- looks/lots` read in full. One implementation of the send (`deal.rs`): the 72-days side adds only what is recorded (`missed`, the reason coin / full), not what is decided. Both sides' tests are there; nothing of bacafbcee is lost. 946505756 differs from 961135f99, whose GC and Quality are green, by the card and `double-days.md` only.

## 3. The page

**Before and after the numbers (git and the CI push times, UTC).** D4's rows and mark: pushed before the first number, unchanged since. C's rows and marks: aa4447ee0, pushed 14:30; the first number of C, 6a21bb841, 14:53. The marks have not changed since.

Two things a reader should know, neither moves the word:
- D4, D4 40 ms, f and version 4 had already been read on these days when C's marks were written. The page's body says so; the section's title says «before any row of August - September was read», which is not so. By D4's older mark (1.30 x, fall 14.5 %) C passes as well.
- The send came after C at the fill had been seen here (x 1.55), forced by my RETURN. It lowers C to x 1.44.

**Recount, $ (largest fall, % of 500), my replay, version 4 | C, at the send:**

| | 4 ms | 3 ms |
|---|---|---|
| 72 days, one deposit | 1 388.3 (6.377) \| 1 996.8 (6.732), x 1.438 | 1 714.6 (6.026) \| 2 643.2 (6.391), x 1.542 |
| August - September | 1 252.7 (6.377) \| 1 761.8 (6.732) | |
| 19 - 29 December | 135.7 (5.589) \| 235.0 (4.466) | |
| 1 February - 29 December | 7 150.9 (7.174) \| 11 862.1 (7.254), x 1.659 | 8 344.9 (6.059) \| 14 085.2 (7.157) |

All equal to the page. September 518 | 498 $. Version 4 lots the sticks take away, all dates, 4 ms: 518.5 lots, 1 871.6 $; full room 34.8 lots, 101.3 $: equal.

**The hard road, 600 draws of my own (the page has 60), 72 days:**

| news + way | version 4 | C |
|---|---|---|
| 0.6 ms | 1 412 (6.51) | 2 048 (7.23) |
| 1.5 ms | 1 187 (7.25) | 1 616 (8.26) |
| 3 ms | 922 (8.74) | 1 111 (10.32) |

- The $ agree with the page (925 | 1 126) within the draws; September 262 | 217 (page 268 | 219). C is above version 4 in $ in 98 % of the draws.
- **«10.002 %, over by 0.002 point (0.01 $)» is finer than the count can see.** The mean of 60 draws moves by 0.2 point. By 600 draws the fall is 10.3 %, and C is over 10 % in 52 % of them. The honest text: about 10.0 - 10.3 %, over the line in half of the draws. It stays on the side the page puts it, «no» by the letter of the mark.

**Page against the stored tables, by script:** `double-days.md` 731 numbers compared, 730 equal (the odd one is text 5); `double-set.md` at the send 262 of 262.

## 4. The glue and the other files

- `tools/p42/tk1125/double-days/`: no path to the live site. `/data` is read only; every output goes under `/tmp/tk1125-dd` or `/dev/shm`. The one `rm -rf` is `"${V:?}"` inside its own scratch. Stored books are taken by symlink copies, so a new book lands in the copy.
- `src/wickentry/book/walk.rs`, `looks/src/fastturn/mod.rs`, `tools/p42/tk1125/new-day`: not in this diff, they are in master already (the 29 December landing).
- `looks/src/bgrid/mod.rs`: the allowed days gain 1 August - 30 September by В-389 and В-402; the last day (29 December) is as in master. The days of 2025 stay closed.
- `sticks/double.rs`: a range with no stored $ prints that it has none; it does not pass for a met gate.

`kb.py check`: 0 errors. `chron.py check`: 6 broken links of older entries, none of this branch.

## Texts (no RETURN)

1. The hard road's fall: «10.002 %, over by 0.002 point» -> «about 10.0 - 10.3 %, over the line in half of the draws», on the page (three places) and in the card.
2. 10.002 and 8.471 are in no stored table: `send-72days-life.tsv` has two places (10.00).
3. The title of C's section: «before any row of August - September was read» -> «before any row of C, A or B was read; D4 was».
4. One line that the send was taken after C at the fill had been seen on these days, and that it lowers C.
5. The table at the fill, A at 3 ms: x 1.95 -> x 1.94 (1.9449).
6. `double-set.md:407`: «(and $)» -> «(in brackets the month's profit, $)».
7. H-639 and H-642 in the Chronicle: next step, C and its marks.
8. The top says «written and pushed before any number of the sticks on these days»: true of D4's section only; point to C's own section for C.

**Not checked:** the engine passes and stored lots behind the tables; the redraws, the half-missed and market-stop rows by my own replay (compared with the tsv only); D4, A and B by my own replay; `double/days.rs` line by line (its tables were compared with the page, and the page's gate has them equal to `alpha-rows` at the fill); H-644, the 2025 page and the choice of the cell (out of the brief).

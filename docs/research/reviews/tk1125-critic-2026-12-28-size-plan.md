# TK-1125 critic: the size plan (H-624, H-625, H-626)

Read: `kb/task/TK-1125/size-plan.md` @ fbace099e with its tables, `looks/sitecount/src/{count,book,cap,feed}.rs`, `looks/sitecount/src/bin/sizeplan.rs`, `looks/src/assembly/site/size.rs`, `looks/src/riskset/books.rs`. Seen days only: 1 February - 31 July and 1 October - 18 December 2026; August - September only in question 6. All plans start from 500 $, means of four grids, fee 0.014 / 0.035 %, 4 ms unless said. "Bad" = the one-in-twenty largest fall of redrawn 3-day blocks. "The page's" = version 4 at a fixed 500 $, 1x.

**FIX: seven texts and two lines of code. The direction stands and is stronger than claimed, but in another place: not 75 % / 1.5x, but low leverage with full compounding and a small book share. "Everything back in, 0.7x, an order at most 0.5 % of the book behind the stick" has a smaller bad case than the page on both ranges, at 4 and at 8 ms, and more income (at 8 ms on October - December the same: 481 against 479 $); at 4 ms this holds at a fill share of 10, 5 and 2 %.**

| question | verdict | in one line |
|---|---|---|
| 1. look ahead, price of a big order | clean, one hole | mark and walks hold to the cent; 1 lot in 9 has no ceiling at all, worth 1 225 $ of the 9 120 |
| 2. the bad case | FIX | 100 different draws, not 400: error 0.5 - 0.8 points, and the days a block starts on move it by 1.4 more; open lots are not in it |
| 3. the choice | FIX | the chosen plan sits on its own limit; at 1x the dull plans give 76 - 95 and 52 - 77 % of its income with 2 - 4 points less; its rule breaks its own limit on unseen weeks |
| 4. the book share | FIX | true, but it acts only on the still coins' longs; thin sticks are bad lots at any size only among the shorts of October - December |
| 5. delay | FIX | hold 0.7x, 0.5 % of the book: bad 12.6 / 11.7 % at 8 ms |
| 6. August - September | outside | no 61-day run of February - July has such a bad case |

Scope vs owner words: «какой компаунд или частичный компаунд», «плюс малое плечо», «снижение плеча и вытягивание за счет компаунда» are all in the page's grid, but the page leads with the largest income, while «меня интересует всегда просадка и риск ревард» and «13% просадка мне не нравится» ask for the other end of the same table; that end is put first here.
Speed first: no engine run; the branch's own counter crate builds in 11 s, each table takes 10 - 60 s on one or two threads of srv; only the test of the choice is long (845 plans x 60 redraws x 21 splits, about 70 s a split).
Drop basis: 4 conditions, 1 checked as a detector (the thin stick's weight, section 4), 0 only label; 3 not checked here: the stop past 10 % of the best price has no mark (ours, `books.rs:16`), an order at most 10 % of the $ traded beyond it (ours, a guess, section 1), a lot refused when the deposit is used up (arithmetic, 2 - 21 lots a range).
False positive: 1 225 of the claimed plan's 9 120 $ on February - July come from lots without a mark (70 of 3 333 on October - December). After the repair its edge over the page is 4 298 $: the best sixth of the range (June) gives 1 692 of it, the last sixth 609; its 10 best lots give 1 580 of 7 895 $ (the page's 251 of 3 597). For the plan put first here: edge 993 $, June 561, last sixth 100; 10 best lots 633 of 4 590 $.
False negative: the page's own table holds 75 plans, 74 of them at 0.7x, that earn more than the page with no worse bad case on both ranges; 22 of them have risk / reward at or over 1.6 / 1.7. The text names one of the 75, among the four with the lowest risk / reward on February - July (1.44; the group's middle is 1.57).

Axes: "growth pays" = true plus on both ranges. "75 % / 1.5x / 2 % is the best" = false plus in rank, true plus in direction. "The book share lifts risk / reward" = true plus, its cause misnamed. H-625 / H-626 = not readable, rightly said.

## 1. Look ahead, and the price of a bigger order

- **The mark is known at the send.** Asked again from the stored books for 7 206 lots of the four grids: equal to the page's in all. The picture's age at the send is 10 / 22 / 47 ms (quarter, half, three quarters) on February - July, 6 / 15 / 22 on October - December. Asked 2, 4 and 9 ms earlier, it differs by over 10 % on 0.5 - 0.9 %, 1.1 - 1.2 % and 2.3 - 2.7 % of the lots. Lateness changes nothing.
- **One and the same question for the still coins' longs:** the same code, 91 % of them have a mark.
- **By the fill the book is thinner** on one lot in four to five (over 10 %), 3 - 5 % in the sum. Harmless at these shares.
- **24 big lots recounted by a second hand** (1 471 - 7 024 $, 12 a range; exits by colour, stop limit filled wholly, partly and not at all, with and without the take): all equal to 0.01 $. With the money of each band at the band's far edge instead of evenly spread, a big lot loses 0 - 3.3 $ more, once 11.6 $.
- **The hole: a lot without a mark is let through whole.** 159 of 1 506 lots of the plan on February - July, 45 of 489 on October - December. Of the unmarked lots of one grid only 9 in 174 have no book; the rest have the stop more than 10 % from the best price (`books.rs:16`). The robot sees that book, so nothing forbids asking it. No mark means no ceiling and no thinning (`sizeplan.rs:282`, `:298`). With those marks put in:

| plan | Feb - Jul $ | bad % | with open lots % | Oct - 18 Dec $ | bad % |
|---|---|---|---|---|---|
| 75 % / 1.5x / 2 % as claimed | 9 120 | 12.7 | 14.3 | 3 333 | 12.8 |
| the same, every lot marked | **7 895** | 11.8 | 9.9 | **3 263** | 13.0 |
| the page's "calmer" plan as claimed | 7 416 | 7.3 | 8.6 | 1 538 | 9.1 |
| the same, every lot marked | **6 812** | 7.2 | 7.0 | **1 539** | 9.1 |

- **The stop's limit order takes all the prints that pass,** while the take and the entry may have only a tenth (`count.rs:234` against `:281`). With a tenth at the stop too: 8 606 $ (rr 1.35) and 3 274 $ (1.74) for the claimed plan.
- **The entry's 10 % within 100 ms is the number the whole growth rests on, and it is a guess.** The claimed plan / the page's, $:

| an order may have, of the $ traded beyond it | Feb - Jul | Oct - 18 Dec | the plan's risk / reward |
|---|---|---|---|
| 10 % (the page) | 9 120 / 3 597 | 3 333 / 1 104 | 1.44 / 1.80 |
| 5 % | 6 585 / 3 096 | 2 506 / 989 | 1.32 / 1.62 |
| 2 % | 3 450 / 2 204 | 1 311 / 801 | 1.12 / 1.31 |
| 1 % | 1 698 / 1 468 | 711 / 551 | 0.95 / 1.11 |

- **The compounding ends by itself.** The claimed plan's order is 0.72 of what its deposit asks for in the first month, 0.35 in the third, 0.17 - 0.18 in the last two; its mean order grows from 400 to 800 $ by June and to 1 100 $ in the last weeks, while the deposit grows fifteenfold. The tape and the book set the size then, not the deposit. So 50, 75 or 100 % differ little after spring, and the leverage decides mostly the first two months: their fall, not the later income.

## 2. The bad case

- **The path is recounted inside each draw,** sizes, ceilings and refusals included (`deal_ruled` runs on the drawn order). Right.
- **400 draws are 100.** The four grids get the same 100 seeds (`sizeplan.rs:490`) and hold almost the same lots. Groups of 100 of my draws put the 95 % point apart by 0.5 - 0.8 points. So 12.8 and 12.0 are each +- 0.5 - 0.8.
- **With 8 000 draws: the page's own blocks give 12.8 and 11.6 %, blocks that may start on any day 12.2 and 13.0 %, 7-day blocks 12.1 and 13.7 %.** On October - December the claimed plan stands on its own 13 % limit, not one point under it.
- **Joining months hides nothing.** Bad case of the claimed plan by the block's length, 1 / 3 / 7 / 14 / 30 days: 13.1 / 12.3 / 12.2 / 11.6 / 10.8 and 13.0 / 13.3 / 13.7 / 13.7 / 13.5 (2 000 draws). Blocks drawn only from their own three weeks: 11.0 and 11.8. Rows of losses are not lost by joining months.
- **Open lots are not in "fall".** Every open lot at its own worst at once (an upper bound): 14.3 against 8.7 % and 10.8 against 9.7. The 14.3 is one long without a mark: 2 207 $ of order, 659 $ under water on a deposit of 4 698 $, closed at -11 $ (5 June). With the mark put in: 9.9 %.

## 3. The choice

- **Neighbours.** The chosen plan is first by 436 $ (5 %). The next 14 are 75 - 100 % growth at 1x or 50 % at 1.5x, mostly with 1 - 4 % of the book: 7 900 - 8 700 $, bad 9.3 - 12.3. Its own income moves by a quarter between redraws (8 940 $ in the middle, 6 630 at the 5 % point), so its first place is not told from theirs.
- **Between the ranges the order of the 845 plans carries for $ (rank correlation 0.81) and for the bad case (0.96), both set by the leverage. It does not carry for risk / reward (-0.05) nor for $ over the bad case (0.05).** "The best risk / reward of 845" is not a find, whichever plan has it.
- **Chosen on a random half of February - July's weeks, read on the other half (21 splits):** the rule "most $ with bad under 13" picked 14 different plans, leverage 1.5 - 2 in 20 cases, a book share of 1 - 4 % in 20.
  - The income is not luck: 4 249 $ where chosen, 4 051 on the other half, 3 525 on October - December.
  - The bad case is: 12.6 where chosen, 13.8 on the other half, 13 or more in 57 % of the splits.
  - Beside it on the same unseen halves 100 % / 1x / 2 % has 510 $ less in all 21 and 4.0 points less of bad case. 13 or more there: the claimed plan 29 % of the halves, the plans at 1x 0 - 5 %, at 0.7x none.
- **Against the dull plans, every lot marked** ($ / bad):

| plan | Feb - Jul | Oct - 18 Dec |
|---|---|---|
| 75 % / 1.5x / 2 % | 7 895 / 11.8 | 3 263 / 13.0 |
| 100 % / 1x / 2 % | 7 520 / 9.6 | 2 502 / 11.0 |
| 75 % / 1x / 2 % | 7 103 / 8.7 | 2 076 / 10.8 |
| 50 % / 1x / 2 % | 6 492 / 7.9 | 1 702 / 10.5 |
| 50 % / 1x / 1 % | 6 006 / 8.2 | 1 684 / 10.4 |

  The step from 100 % / 1x to 75 % / 1.5x buys 375 and 761 $ for 2.2 and 2.0 points of bad case.
- **The mirror's failure is the limit's own doing.** "The most $ with bad under 13" always stops at the limit, so its bad case is the luckiest of those near it. The mirror was picked at 12.9; with 2 000 draws that plan has 14.8 on the same days and 15.9 on February - July. The claimed plan stands in the same place, one step of leverage lower: 12.2 and 13.0. A limit of 13 has to be asked for with room, 10 - 11 on the choosing range.

## 4. The book share

- **The ceiling acts on the still coins' longs only.** The grown thinning already holds every other lot: its size becomes book x (the lot's 500 $ order) / border, whatever the deposit wants, that is 0.5 - 0.7 % of the book for a 2 % stop. At a 5 000 $ deposit the 2 % ceiling changes the mean order of those lots from 850 to 853 $, and of the still coins' longs from 1 813 to 868 $.

| 75 % / 1.5x | Feb - Jul $ | fall % | rr | Oct - 18 Dec $ | rr |
|---|---|---|---|---|---|
| no ceiling | 7 769 | 12.7 | 1.12 | 3 263 | 1.70 |
| 2 %, only on the lots the thinning holds | 7 798 | 12.7 | 1.12 | 3 265 | 1.70 |
| 2 %, only on the still coins' longs | 9 076 | 8.7 | 1.43 | 3 331 | 1.80 |
| no ceiling, the thinning on every lot | 8 254 | 8.9 | 1.51 | 3 238 | 1.85 |

  So the find is: **version 4's weight for a thin book must hold the still coins' longs too once the order grows.** One rule for every lot, no second one.
- **Are thin sticks bad lots at any size? No on February - July; on October - December only the shorts'.** R a lot at a fifth of the page's order, quarters by the book behind the stick, thin to thick:

| | Feb - Jul | Oct - 18 Dec |
|---|---|---|
| all | 0.71 / 0.65 / 0.61 / 0.55 (+-0.08) | 0.35 / 0.39 / 0.70 / 0.81 (+-0.15) |
| short | 0.66 / 0.62 / 0.50 / 0.45 (+-0.11) | -0.04 / 0.33 / 0.82 / 0.65 (+-0.19) |
| long | 0.79 / 0.59 / 0.67 / 0.65 (+-0.10) | 0.81 / 0.36 / 0.62 / 0.98 (+-0.20) |
| still coins' longs | 0.91 / 0.70 / 0.74 / 0.79 (+-0.14) | 0.43 / 1.13 / 0.24 / 1.26 (+-0.31) |

- **What thin does on both ranges is cost:** $ per 100 $ of order at 0.2 / 4 / 16 times the page's order, thinnest quarter 1.11 / 0.98 / 0.68 and 0.48 / 0.33 / -0.03; thickest 0.88 / 0.84 / 0.77 and 1.23 / 1.21 / 1.16.
- **A smaller weight at a fixed 500 $** ($ / bad / rr):

| weight | Feb - Jul | Oct - 18 Dec |
|---|---|---|
| none | 3 741 / 8.4 / 1.60 | 1 047 / 16.2 / 1.60 |
| version 4's | 3 597 / 7.5 / 1.63 | 1 104 / 10.2 / 1.72 |
| on every lot | 3 491 / 7.5 / 1.66 | 1 089 / 10.2 / 1.75 |
| version 4's, border twice as high | 3 278 / 6.9 / 1.65 | 1 108 / 7.6 / 1.83 |
| on every lot, border twice as high | 2 952 / 7.0 / 1.67 | 1 099 / 7.5 / 1.89 |

  A border twice as high takes 0.6 and 2.6 points off the bad case and lifts risk / reward on both ranges, for -319 and +4 $. It is a direction for version 4 itself, seen on the same days: a row, not yet a rule.

## 5. The delay is not known to be 4 ms

8 ms, bad case % / $ / rr, 6 000 draws (error about 1 point at a count of 100). The marks past 10 % are not made for the 8 ms lots, so there a lot without one gets at most the page's order:

| plan | Feb - Jul | Oct - 18 Dec |
|---|---|---|
| 75 % / 1.5x / 2 % | 23.0 / 3 468 / 1.26 | 22.7 / 885 / 1.44 |
| the page's | 16.3 / 1 931 / 1.36 | 14.9 / 479 / 1.48 |
| the page's "calmer" (0.7x, 4 %) | 15.0 / 2 661 / 1.25 | 13.2 / 445 / 1.43 |
| 50 % / 1x / 2 % | 16.9 / 2 636 / 1.28 | 15.9 / 556 / 1.45 |
| 100 % / 0.7x / 1 % | 14.7 / 2 666 / 1.33 | 13.3 / 443 / 1.44 |
| **100 % / 0.7x / 0.5 %** | **12.6 / 2 366 / 1.40** | **11.7 / 481 / 1.50** |
| 100 % / 0.5x / 1 % | 11.7 / 2 124 / 1.35 | 9.8 / 319 / 1.43 |

I would hold 100 % / 0.7x / 0.5 % until the delay is measured. It is under 13 % on both ranges, with little room (12.6), and against the page's it is better or equal in all three numbers.

## 6. August - September

Outside. The claimed plan's own bad case there is 25.3 %; 31 runs of 61 days inside February - July have 10.9 in the middle and 14.7 at most. The page's plan: 17.4 against 9.0 at most. The fall that happened, 12.6 %, is at the edge: 5 % of redrawn 61-day stretches reach it. So a bad case read on one range is not a bound for another season. Not used in any choice here.

## FIX

1. `looks/src/assembly/site/size.rs:256`: write a second mark without the 10 % cut of `looks/src/riskset/books.rs:73` (version 4's own mark stays as it is); the bot sees that book. `looks/sitecount/src/bin/sizeplan.rs:282, :298`: a lot with no book at all is at most the page's order, not without a ceiling.
2. `looks/sitecount/src/count.rs:234`: the stop's limit order gets the same share of the prints as the take (`c * slice`).
3. `size-plan.md:9` → «On the edge of the 13 % limit: 75 %, 1.5x, <= 2 % of the book. With every lot marked: February - July 7 895 $ (fall 8.7, bad 11.8 +- 0.8, 1.42), October - 18 December 3 263 $ (9.7, 12 - 13.7 by the block, 1.80).» and before it → «**Best working plan for a small fall: all profit back in, 0.7x, an order <= 0.5 % of the book: February - July 4 590 $ (5.2, 7.0, 1.58), October - 18 December 1 487 $ (6.1, 7.5, 1.80); at 8 ms bad 12.6 / 11.7.**»
4. `size-plan.md:11` → «The ceiling works on the still coins' longs, which version 4's thinning does not hold; on every other lot the grown thinning is already a tighter ceiling (0.5 - 0.7 % of the book).»
5. `size-plan.md:13` → add «The low-leverage plan with 0.5 % of the book keeps the bad case under 13 % at 8 ms too.»
6. `size-plan.md:15` → the "calmer" plan: 6 812 / 1 539 $ with every lot marked; risk / reward 1.41 / 1.66, under the page's on both ranges; at 8 ms its bad case is 15.0 / 13.2.
7. `size-plan.md:17` → «The order of the plans by risk / reward does not carry from one range to the other (rank correlation -0.05 over 845); by $ and by the bad case it does.»
8. `size-plan.md:281` → «100 different draws (the four grids share them): the bad case is +- 0.5 - 0.8 points, and 11.6 - 13.7 on October - December by the block's start and length. The largest fall leaves out open lots: with them up to 14.3 % on February - July. The income rests on a guessed fill share of 10 %: at 5 % 6 585 / 2 506 $, at 2 % 3 450 / 1 311 $.»
9. `kb/task/TK-1125.md:17` → the same numbers as in 3.

## Plans for the owner

Every lot marked, from 500 $, 4 ms. "At 8 ms" = the bad case there. Bad cases from 6 000 draws. With the stop's prints cut to a tenth as well (FIX 2) plan 1 is 4 475 / 1 473 $, risk / reward 1.56 / 1.78, bad 6.9 / 7.5; the page's 3 535 / 1 096, 1.58 / 1.71, 7.8 / 10.2.

| plan in plain words | range | fall % | bad case % | risk / reward | income $ | at 8 ms % |
|---|---|---|---|---|---|---|
| **1. All profit goes back in, leverage 0.7, an order at most half a percent of what stands in the book behind the stick** | Feb - Jul | 5.2 | 7.0 | 1.58 | 4 590 | 12.6 |
| | Oct - 18 Dec | 6.1 | 7.5 | 1.80 | 1 487 | 11.7 |
| 2. The same, but up to one percent of the book | Feb - Jul | 5.2 | 7.4 | 1.54 | 6 065 | 14.7 |
| | Oct - 18 Dec | 6.4 | 9.0 | 1.71 | 1 516 | 13.3 |
| 3. All profit back in, leverage 0.5, up to one percent | Feb - Jul | 3.9 | 5.6 | 1.57 | 5 077 | 11.7 |
| | Oct - 18 Dec | 5.3 | 7.2 | 1.68 | 986 | 9.8 |
| 4. Half of the profit back in, leverage 1, up to two percent | Feb - Jul | 5.8 | 7.9 | 1.50 | 6 492 | 16.9 |
| | Oct - 18 Dec | 7.3 | 10.5 | 1.71 | 1 702 | 15.9 |
| 5. Three quarters back in, leverage 1.5, up to two percent (the claimed one) | Feb - Jul | 8.7 | 11.8 | 1.42 | 7 895 | 23.0 |
| | Oct - 18 Dec | 9.7 | 13.0 | 1.80 | 3 263 | 22.7 |
| Now on the page: 500 $ always | Feb - Jul | 5.6 | 7.5 | 1.63 | 3 597 | 16.3 |
| | Oct - 18 Dec | 6.5 | 10.2 | 1.72 | 1 104 | 14.9 |

**First: number 1.** It is his own third idea, «снижение плеча и вытягивание за счет компаунда». Against the page it has a smaller bad case on both ranges and at both delays, and more income (the same at 8 ms on October - December); at 4 ms this holds at a fill share of 10, 5 and 2 % (at 2 %: 2 826 / 917 $ against 2 204 / 801, bad 7.9 / 7.1 against 9.5 / 10.3). Risk / reward is a hair under the page's on February - July and over it on October - December. Paired on 48 random halves of the weeks: more income and no worse bad case together in 81 % on February - July; on October - December the bad case is smaller in all of them, the income larger in 48 %: over five or six weeks from 500 $ compounding only makes up for the lower leverage. Number 2 comes in its place once the delay is shown to be 4 ms.

I named 18 plans of the page's table before my own counts and picked number 1 by "under 13 % at both delays", on the same seen days: it is a direction for a forward check, not a proof.

## Development

1. **One weight for every lot** instead of a ceiling and a thinning: book behind the stick against the order, the still coins' longs included, the mark also past 10 %. Fewer rules, same gain (section 4). To count: the border at 1x, 1.5x, 2x, 3x under plan 1.
2. **Border twice as high in version 4 at a fixed 500 $:** bad case -0.6 / -2.6 points, risk / reward up on both ranges. Its own page with the days fixed in advance.
3. **Measure the fill share.** The robot's first weeks: our order's share of the $ traded beyond it in 100 ms, by order size 100 / 250 / 500 / 1 000 $. This one number moves the income three times over; no more plans are worth counting before it.
4. **Leverage by the deposit, not constant:** the fall is made in the first two months, the income later is held by the book. Try 0.5x until the deposit doubles, 1x after; the later income should stay and the early fall go.
5. **Money that no longer works:** from about 3 000 $ the order grows much slower than the deposit. Take the rest out, or give it to a second instrument (other coins, another exchange); a fall in % of money that does not trade flatters the plan.
6. **Two orders at two depths instead of one large** on thick sticks: the 10 % share holds a fifth to a third of the lots; two rungs ask two different tapes.
7. **H-625 / H-626** need their own sample: the unreturned stick over all sticks, not over our 4 lots; the crowd as a weight on the whole day's orders, not on the third lot.
8. **Regime:** August - September lies outside February - July's redraws, so set the limit with a season's reserve: a plan whose bad case is 7 - 8 on both ranges, not 12 - 13.

## Counts

One scratch counter on the branch's crate (srv `/tmp/tk1125-crit2`, `sizecrit.rs`, and `late.rs` / `marks.rs` for the stored books); the page's table reproduced first: the claimed plan, the page's, the calmer and the mirror equal in every cell. Not checked: marks at 8 ms (not repaired), the queue at the entry, our order's effect on the tape, 19 - 25 December (12 lots).

Verdict: **FIX** (texts 3 - 9, code 1 - 2).
H-624: **works in part** - growth and the book's weight carry on both ranges; the plan put first is 100 % / 0.7x / 0.5 %, not 75 % / 1.5x / 2 %; next = the fill share measured live.
H-625: **not readable** - 4 lots of 1 916; no reading either way.
H-626: **not readable** - moves a total by under 20 $; no reading either way.

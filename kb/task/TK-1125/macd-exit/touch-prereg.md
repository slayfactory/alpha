# TK-1125: what tells a dip from an avalanche at the −1 % touch — a count, no engine run

Card `kb/task/TK-1125.md`. Written 22.12.2026 before the count. Critic: `docs/research/reviews/tk1125-critic-2026-12-22-touch-prereg.md`, FIX, its 10 edits are in. Owner: «нет тут надо конкретно разобраться как убрать лавины» · «запрещено пользоваться пересидкой как взломом системы» · «ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» · «плюс покрутить дневной объём и объём за час». Basis: `spec-v6-reading.md` § «what follows» 3, critic records `tk1125-critic-2026-12-22-risk-reading.md` § 3 and `…-spec-v6-reading.md` path 2.

**Thesis.** A price that has gone 1 % beyond our limit is either the tail of the blow that filled us (it comes back) or a move that has a reason outside the blow (it goes on). The second meets a thin book, runs with the market and needs little volume per percent. If one of these marks is there at the touch, the stop is asked only of the avalanche. **Vessel row:** stops against small minuses.

## 1. Object
1 Oct – 18 Dec 2026, days seen hundreds of times; LYNUSDT out; four bar grids, $ = sum / 4; real book. Two lot sets, each lot one 500 $ limit, exit rule P on 12/104/42, no working stop:
- **B**: the blow entry, cell 299 of PS-1470, `/data/tk1125/risk-reward/run/p*/`; about 259 touches a grid.
- **A**: the first limit of the site ladder on one 500 $ deposit (set `one500` of `book read`), cell 1 of PS-1471, `/data/tk1125/spec6/run/p*/`; about 731 touches a grid.

**Touch** = the first trade at or beyond 1 % against the entry price, counted from the fill's own print on, as the engine's stop does (27 touches a grid come at 0 ms, 23 more within 4 ms; `mae` starts later and is not used to select), the same in both sets, before the stored exit. (Amended before the count: the first text said «from 4 ms», the critic's own mistake.) Neighbours 0.5 % and 2 % are printed with the same tables.
**Y** = what holding is worth at the touch, $ on 500 $: the result of the held lot minus the result of selling it 100 ms after the touch as a taker through the real book. Two holds: **Y3 = held to its own exit or to −3 %, whichever is first (sold 100 ms after that touch, real book): this one decides**, because a lot without a stop is not allowed (В-363, В-368); Y∞ = the stored exit, printed beside.

## 2. Marks, all known at the touch (nothing later than the touch print; book = the last state before it)
Direction = what I expect of a dip (Y3 high), written before the count. «Last hour» ends one second before the blow that filled us, so it does not hold the blow it measures. Struck by the critic: the share of our side in the book (twin of F5), the move of BTC (twin of F11).

| | mark | a dip has |
|---|---|---|
| F1 | time from the fill to the touch | seen on B before; two-sided |
| F2 | best price for us between fill and touch, % (did it bounce at all) | more |
| F3 | move against us in the last 250 ms, % | two-sided (a burst against a drying-up: F14 says the opposite) |
| F4 | taker $ against us from the fill to the touch, over the coin's $ a minute of the last hour | more (the move is resisted) |
| **F5** | **resting $ on our side within 1 % beyond the touch, over taker $ against us in the last second: how many seconds of this selling the book holds** | **more** (windows of 250 ms and 5 s printed) |
| F7 | spread at the touch, % | less |
| F8 | size of the blow that filled us, % (A: distance of the entry from the centre) | more; shorts of B seen before |
| F9 | change of the MACD histogram (12/104/42) over its last closed bar, for us, over the price | more |
| F11 | median move of the other coins of the day's list against us in the last 60 s, % | less |
| F12 | $ volume of the last hour | two-sided |
| F13 | liquidations on the blow's side in the last 60 s, $ over the hour's volume; only rows RECEIVED by the touch (`recv_ms`; they come about 1 s after the trade). The files end 10 Dec 19:00 with holes before: unknown is not zero, about 19 % of the touches | more |
| **F14** | **is the selling drying up: taker $ against us in the last 250 ms, over the same length of the last 2 s** | **less** (100 and 500 ms printed) |
| F15 | 1 % in the coin's own mean minute range of the last hour: noise on one coin, a break on another | more ranges = less of a dip |
| F16 | is the touch beyond the extreme of the last 24 h | no |

The book row is 14 ms old at the median, 34 ms at 95 %: the share of touches whose book row is older than the fill is printed, and F5, F7 without them.

## 3. Gates
(a) The held results equal the stored walk rows, lot by lot. (b) On B the first touches of −1 % equal the stored first touches of cell 167 by coin, side, fill time (lots that do not join are named), and Y∞ summed equals the stored difference of `299` and `167` up to the size (500 against 477 $) and the counted netted lots. (c) Unknown book at the touch ≤ 5 % a set, else F5 and F7 are read on the known part and it says so; the same for F13 (known to be above 5 %). (d) No mark reads anything after the touch print: a test moves every later trade and book row and the marks stay equal. (e) Two of the lots by hand: tape and book rows printed.

## 4. Reading
Longs and shorts apart, sets A and B apart. A mark splits a set at **its own median over the four grids** (no search of a threshold); fifths are printed. **D** = mean Y3 above the median minus mean Y3 below it, in the expected direction.
- **MAIN 1: F5. MAIN 2: F14.** Each per side on A (three times the touches), B beside it. **Known before the count** (critic, stored rows): 2.8 SE of D on A is 0.40 % of the lot for longs (2.0 $) and 0.42 % for shorts (2.1 $), on B 1.19 and 1.27 %: A can answer, B cannot. A D that is only just visible earns nothing over the −3 % stop on A longs and about 60 $ on shorts. Band: 3-day blocks, 4 000 draws, all grids inside. 2.8 SE of D printed first.
- The other twelve are a map: a mark is named only if D on A is beyond the 95 % level of **the largest |D| of all marks and both sides** when Y3 is shuffled between touches of different 3-day blocks (2 000 shuffles; a blow = one coin and side, fills within a minute over the four grids, moves together). The sign on B is printed, also without the blows that A holds too (17 %); it is weak evidence, not a veto.
- For a named mark or a MAIN with the band above 0: **the rule in $**: sell at the touch below the median, hold to −3 % above it; against «always sell at −1 %» and against «always the −3 % stop» (both printed for every set and side). Read on A only; B gives no rule. The three (rule, both stops) stand in raw $ and at the size that loses 5 $ in the mean stop; the rule must beat both stops in both. For a named mark also the rule with the median of the earlier 3-day blocks only.
- **Three answers:** (i) |D| under the level → not visible; (ii) the band of D above 0 but the rule does not beat both stops → «отличает, но на решение не хватает»; (iii) the rule beats the better of the two stops → a candidate for a key, with the band of that difference beside it.
- Also printed: mean, 95 % and worst loss of the rule's losers, share of wins, ratio, МПП / МПУ, months, the share of the best coin, the same without the ten best touches.
- **A second look, no main:** the same marks and tables one second after the touch (Y3 and the sale from there on; lots that left or reached −3 % within that second are out and counted). In a touch by the sweep that filled us the answer is not on the tape yet.
- An earlier sale frees the deposit for another lot (about 18 lots a grid of 1 680 on A): said, not modelled.
- Nothing above the level → «на касании провал от лавины не отличается ни одним из 14 признаков»; the sentence names the smallest D that could have been seen.

## 5. What follows
A rule that beats both stops on a side → an engine key (the stop asks the mark), with its neighbours at the 0.5 % and 2 % touch, registered apart. Nothing → the stop stays without questions and the same 14 marks go to the fill: which blows not to take.

## 6. Trials, speed, drop basis
14 marks × 2 sides × 2 sets, two of them MAIN, a second look beside; earlier looks at the same question by other marks: about 40 at the fill, 30 of depth (`hypothesis-bank.md` § 7.2: chance 0.43 – 0.57, before the first fill, not at the touch). Rust only, a new subcommand over the stored lots, tape and book store; wall time goal under 2 minutes for all grids. Drop basis: nothing is dropped; a lot without a touch keeps its stored result in every rule.

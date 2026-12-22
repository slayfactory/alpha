# TK-1125: what tells a dip from an avalanche at the −1 % touch — a count, no engine run

Card `kb/task/TK-1125.md`. Written 22.12.2026 before the count. Owner: «нет тут надо конкретно разобраться как убрать лавины» · «запрещено пользоваться пересидкой как взломом системы» · «ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» · «плюс покрутить дневной объём и объём за час». Basis: `spec-v6-reading.md` § «what follows» 3, critic records `tk1125-critic-2026-12-22-risk-reading.md` § 3 and `…-spec-v6-reading.md` path 2.

**Thesis.** A price that has gone 1 % beyond our limit is either the tail of the blow that filled us (it comes back) or a move that has a reason outside the blow (it goes on). The second meets a thin book, runs with the market and needs little volume per percent. If one of these marks is there at the touch, the stop is asked only of the avalanche. **Vessel row:** stops against small minuses.

## 1. Object
1 Oct – 18 Dec 2026, days seen hundreds of times; LYNUSDT out; four bar grids, $ = sum / 4; real book. Two lot sets, each lot one 500 $ limit, exit rule P on 12/104/42, no working stop:
- **B**: the blow entry, cell 299 of PS-1470, `/data/tk1125/risk-reward/run/p*/`; about 259 touches a grid.
- **A**: the first limit of the site ladder on one 500 $ deposit (set `one500` of `book read`), cell 1 of PS-1471, `/data/tk1125/spec6/run/p*/`; about 731 touches a grid.

**Touch** = the first trade at or beyond 1 % against the entry price after the fill, before the stored exit. Neighbours 0.5 % and 2 % are printed with the same tables.
**Y** = what holding is worth at the touch, $ on 500 $: the result of the held lot minus the result of selling it 100 ms after the touch as a taker through the real book. Two holds: **Y3 = held to its own exit or to −3 %, whichever is first (sold 100 ms after that touch, real book): this one decides**, because a lot without a stop is not allowed (В-363, В-368); Y∞ = the stored exit, printed beside.

## 2. Marks, all known at the touch (nothing later than the touch print; book = the last state before it)
Direction = what I expect of a dip (Y3 high), written before the count.

| | mark | a dip has |
|---|---|---|
| F1 | time from the fill to the touch | seen on B: both early and late touches pay, late ones more a trade; two-sided |
| F2 | best price for us between fill and touch, % (did it bounce at all) | more |
| F3 | move against us in the last 250 ms, % | more (a burst) |
| F4 | taker $ against us from the fill to the touch, per 1 % of travel, over the coin's $ a minute of the last hour | more (the move is resisted) |
| **F5** | **resting $ on our side within 1 % beyond the touch, over taker $ against us in the last second** | **more** |
| F6 | share of our side in the resting $ within 1 % both ways | more |
| F7 | spread at the touch, % | less |
| F8 | size of the blow that filled us, % (A: distance of the entry from the centre) | more |
| F9 | change of the MACD histogram (12/104/42) over its last closed bar, for us, over the price | more |
| F10 | move of BTCUSDT against us in the last 60 s, % | less |
| **F11** | **how many other coins of the day's list moved 2 % or more the same way within the last 60 s** | **fewer** |
| F12 | $ volume of the last hour | two-sided |
| F13 | liquidations on the blow's side in the last 60 s, $ over the hour's volume | more |

## 3. Gates
(a) The held results equal the stored walk rows, lot by lot. (b) On B the first touches of −1 % equal the stored first touches of cell 167 by coin, side, fill time (lots that do not join are named), and Y∞ summed equals the stored difference of `299` and `167` up to the size (500 against 477 $) and the counted netted lots. (c) Unknown book at the touch ≤ 5 % a set, else the marks F5 – F7 are read on the known part and it says so. (d) No mark reads anything after the touch print: a test moves every later trade and book row and the marks stay equal. (e) Two of the lots by hand: tape and book rows printed.

## 4. Reading
Longs and shorts apart, sets A and B apart. A mark splits a set at **its own median over the four grids** (no search of a threshold); fifths are printed. **D** = mean Y3 above the median minus mean Y3 below it, in the expected direction.
- **MAIN 1: F5. MAIN 2: F11.** Each per side on A (three times the touches), B beside it. Band: 3-day blocks, 4 000 draws, all grids inside. 2.8 SE of D printed first.
- The other eleven are a map: a mark is named only if D on A is beyond the 95 % level of **the largest |D| of all marks and both sides** when Y3 is shuffled between touches of different 3-day blocks (2 000 shuffles, the four grids of one blow move together), and B has the same sign on that side.
- For a named mark or a MAIN with the band above 0: **the rule in $**: sell at the touch below the median, hold to −3 % above it; against «always sell at −1 %» and against «always the −3 % stop» (both printed for every set and side). It must beat **both**; else the mark only says which stop is better for everything.
- Also printed: mean, 95 % and worst loss of the rule's losers, share of wins, ratio, МПП / МПУ, months, the share of the best coin, the same without the ten best touches.
- Nothing above the level → «на касании провал от лавины не отличается ни одним из 13 признаков»; the sentence names the smallest D that could have been seen.

## 5. What follows
A rule that beats both stops on a side → an engine key (the stop asks the mark), with its neighbours at the 0.5 % and 2 % touch, registered apart. Nothing → the stop stays without questions and the work goes to the entry (which blows not to take, H-486 the entry with the blow).

## 6. Trials, speed, drop basis
13 marks × 2 sides × 2 sets, two of them MAIN; earlier looks at the same question by other marks: about 40 at the fill, 30 of depth (`hypothesis-bank.md` § 7.2: chance 0.43 – 0.57, before the first fill, not at the touch). Rust only, a new subcommand over the stored lots, tape and book store; wall time goal under 2 minutes for all grids. Drop basis: nothing is dropped; a lot without a touch keeps its stored result in every rule.

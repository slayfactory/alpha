# TK-1125 critic: H-621, the post-only repair, and what the delay takes

Reviewed: `t3/tk1125-post-only` @ 901836173, page `kb/task/TK-1125/post-only.md`. Owner: «нужна максимальная правдоподобность движка» · «надо доебаться» · «меня интересует всегда просадка и риск ревард» · «убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит».

Every number: version 4, a third taken, one 500 $ deposit, a grid (sum of four / 4), written $ / largest fall $ / risk-reward, February - July | October - 18 December 2026 (seen days). Measured on stored lots unless marked. Fee 0.014 / 0.035 % is a constant (`В-391`). August - September was not opened, no lever is chosen here.

Scope vs owner words: «меня интересует всегда просадка и риск ревард» -> the fall stands in every row; «не входили с лимитками там, где палка ещё летит» -> sections 3 and 4; «нужна максимальная правдоподобность движка» -> sections 1 and 2.
Speed first: no engine run; lot dumps under 20 min each on one thread, the tape recount under 2 min a delay, the rest is seconds over stored rows.
Drop basis: 25 conditions, 25 checked as detectors, 0 only label.

## The best working direction first

**Milliseconds, not refusals.** From 4 to 8 ms version 4 loses 1 759 $ [1 367; 2 180] | 613 $ [402; 841] (95 % by 3-day blocks). Of that 1 413 | 538 $ (80 % | 88 %) are orders that filled at 4 ms and never fill at 8: the stick has ended and the price does not come back. They are the best lots of the book: 7.2 | 7.0 $ a lot, won 90 | 84 %, against 2.3 | 2.1 $ and 58 | 53 % for the others. On the old rule the curve is 4 405 -> 2 639 -> 1 149 | 1 388 -> 928 -> 565 $ at 4, 8, 16 ms: the first four ms cost 441 | 115 $ each, the next eight 186 | 45 $ each. The nearer to zero, the dearer a ms.

| question | verdict |
|---|---|
| 1. Is the refusal rule the exchange's | **HOLDS**; what is not known errs against us in the fall, and at 8 ms in $ too. FIX 1, 2 |
| 2. Do the tables follow from the lots | **YES**, all six versions, both spans, both delays; `new8c` moves +17 and +1 $, against us. FIX 3 |
| 3. What takes the money from 4 to 8 ms | **Lost fills**, 80 - 88 %; refusals and flying sticks are small in $, flying sticks carry the fall. FIX 4 |
| 4. Are the marks real | **For flying yes, for money no**: a filter by them has nothing to earn. FIX 5 |

## 1. The refusal rule

**The exchange.** Binance rejects a `GTX` order (-5022) when it could not be executed as maker ([change log](https://binance-docs.github.io/apidocs/futures/en), read through search). That is a match against the other side's best at the arrival, equality included; `crosses()` does that. The percent-price filter bounds a buy from above and a sell from below only ([definitions](https://developers.binance.com/docs/derivatives/usds-margined-futures/common-definition), read through search), so our orders pass it.

**Sends whose state is not known** (near limit, last pass, a grid):

| | Feb - Jul 4 ms | Oct - Dec 4 ms | Feb - Jul 8 ms | Oct - Dec 8 ms |
|---|---|---|---|---|
| sends | 7 332 | 3 338 | 7 390 | 3 373 |
| no picture of the book | 174 | 4 | 174 | 5 |
| picture older than 20 ms | 3 977 | 1 362 | 3 871 | 1 297 |
| last print beyond our price | 370 | 263 | 514 | 233 |
| refused by the rule | 35 | 27 | 95 | 62 |
| **not known where it matters**: print beyond, no picture or an old one, last print not a trade with the other side (at most) | **223** (3.0 %) | **85** (2.5 %) | **251** (3.4 %) | **69** (2.0 %) |

With no print beyond, the last trade itself says the other side is not at our price, so an old picture does no harm there.

**How often is "rests" wrong?** Where a new picture is stamped within 4 ms after the arrival, it crosses us in 4 of 84, 8 of 124, 12 of 168, 28 of 112 resting sends with a print beyond (four grids together; columns as above): 5, 6, 7, 25 %. Within 20 ms 18, 25, 28, 34 %, but by then the price may simply have run through a resting order, which is a fill and no refusal. The truth lies between.

**In dollars** (a refused stick takes the old rule's lot, which is its own second send):

| refused besides | Feb - Jul 4 ms | Oct - Dec 4 ms | Feb - Jul 8 ms | Oct - Dec 8 ms |
|---|---|---|---|---|
| nothing (as run) | 4 404 / 51 / 1.78 | 1 377 / 48 / 1.87 | 2 645 / 90 / 1.53 | 764 / 52 / 1.73 |
| no picture, print beyond | 4 401 / 51 / 1.78 | the same | 2 688 / 74 / 1.54 | the same |
| no picture or older than 20 ms, print beyond | 4 369 / 47 / 1.82 | 1 362 / 46 / 1.85 | 2 725 / 72 / 1.59 | 847 / 35 / 1.77 |
| the book as of 4 ms later crosses | 4 409 / 51 / 1.78 | 1 384 / 48 / 1.87 | 2 683 / 90 / 1.54 | 797 / 52 / 1.73 |
| the book as of 20 ms later crosses (looks ahead: an upper bound) | 4 486 / 51 / 1.80 | 1 433 / 48 / 1.93 | 2 828 / 86 / 1.57 | 932 / 34 / 1.76 |
| every print beyond (the old rule) | 4 401 / 47 / 1.83 | 1 388 / 26 / 1.91 | 2 635 / 64 / 1.63 | 928 / 35 / 1.75 |

| doubt | direction |
|---|---|
| the picture lags inside a stick, so the rule says "rests" | against us: refusing the unknown ones moves $ by -34 and -16 at 4 ms, +81 and +83 at 8, and lowers the fall by 5, 2, 18, 17 $ |
| no picture = rests | one row matters: 16 raw lots a grid at 8 ms, February - July, hold 16 of the 90 $ of fall |
| the rule refuses, the book does not cross within 20 ms | 16 of 140, 24 of 108, 48 of 380, 64 of 248 sends (4 grids): these may be refused wrongly. In $ unmeasured without the engine; at 4 ms all `seen` refusals together moved +8 and +38 $ (first pass against final) |
| prints of the arrival's own ms count as before it | against us: a fill in that ms is not taken |
| every order takes exactly 4 ms, a refusal is answered at once | **for us or against us, not known, and the largest of all**: in autumn 713 of 1 377 $ come from fills in the first ms after the arrival (February - July 825 of 4 404) |

## 2. The recount

| | page | my money layer from my own dump of the lots | the verifier's separate program, adapted: tape, depth, stops, takes from the raw files |
|---|---|---|---|
| Feb - Jul 4 ms | 4 404 / 51 / 1.78 | 4 403.6 / 51.3 / 1.78 | not run |
| Oct - Dec 4 ms | 1 377 / 48 / 1.87 | 1 377.4 / 48.4 / 1.87 | 1 377.35 / 48.37 / 1.873 |
| Feb - Jul 8 ms | 2 645 / 90 / 1.53 | 2 644.5 / 90.3 / 1.53 | not run |
| Oct - Dec 8 ms | 764 / 52 / 1.73 | 764.1 / 52.0 / 1.73 | 764.11 / 52.02 / 1.726 |

- The other five versions agree as well. From the tape alone 1 893 of 1 895 lots (4 ms) and 1 593 of 1 595 (8 ms) repeat the signal, the price, the fill, the stop and the exit; the two left are CTUSDT, 1 October, two grids, another exit moment (2.3 $ a grid in all).
- The program turns away the same number of lots at both delays (23 a grid). That looked like an error; they are the same 92 sticks, 44 of them on 7 October.
- My per-send table repeats the counts of the four last passes to the unit: 4 ms against `final/counts3-4-fj.tsv` and `counts2-4-oct.tsv`, 8 ms against srv `crossed8/counts.tsv` (`final8/` holds no counts file).
- Scripts: srv `/data/tk1125/assembly-critic/h621/` (`po.py`, `split*.py`, `marks.py`, `q4.py`, `q5.py`, `near*.py`, `ver2.rs`, the reader patch `sends.patch`).
- **`new8c`.** 44 | 4 lots a grid have no book at the exit; the charge on them is 99 | 6.5 $. The 8 ms lots' own charge is mostly lower (70 - 850 million $ a day: 63 against 87 bps | 73 against 123). With it version 4 makes 2 661 / 89 / 1.54 | 765 / 52 / 1.73: **+17 | +1 $, the borrowed rows err against us**. Version 1: +14 | +4 $.

## 3. What takes the money between 4 and 8 ms

Stick by stick (same grid, coin, side, 5 % print), $ a grid:

| what became of the 4 ms lot | Feb - Jul: lots, $ at 4 -> at 8 | Oct - Dec: lots, $ at 4 -> at 8 |
|---|---|---|
| **never fills at 8 ms (or only after its 1 s of life)** | 197, 1 413 -> 0 | 77, 538 -> 0 |
| of these refused at least once at 8 ms and never filled | 19, 7 | 12, 83 |
| of these flying at the 4 ms arrival | 25, 116 | 15, 97 |
| fills at the same price, later | 618, 1 320 -> 933 | 209, 439 -> 337 |
| same fill, the exit 4 ms later | 643, 1 792 -> 1 711 | 177, 451 -> 433 |
| another price | 18, -69 -> 17 | 11, -51 -> 4 |
| deposit turned, sticks only at 8 ms | 19, -53 -> -17 | 2, 0 -> -9 |
| **sum** | **1 484 -> 1 290 lots, 4 404 -> 2 645** | **474 -> 399 lots, 1 377 -> 764** |

- **Refused sends: no.** Sticks refused at 8 ms and never filled held 7 | 83 $ of the loss.
- **Fills on a stick that now flies: small in $.** Sticks not flying at 4 ms and flying at 8 lose 113 | 36 $.
- **The fall is another story.** Replacing the lots group by group (the order matters): 51 -> 63 by stops served 4 ms later -> 73 by later fills -> 90 by the best lots gone; autumn 48 -> 50 -> 52 -> 52. And without the lots flying at 8 ms version 4 is 2 501 / 54 / 1.61 | 754 / 33 / 1.73: they earn almost nothing and hold 36 | 19 $ of the fall. At 4 ms they still pay: without them 4 129 / 56 | 1 128 / 31.
- **A nearer limit does not bring the lost ones back.** After the 8 ms arrival the price comes to 0.9 % of our price at the nearest (median, first second). Within 0.2 % come 17 | 15 % of them, worth 236 | 82 $; an entry worse by 0.15 % costs 542 | 173 $ on the lots we have (model: the same sizes, no new fills counted).

## 4. The marks known at the send

25 marks from the tape and the book at the moment of sending. AUC for "the last print at the arrival is beyond our price" (0.5 = tells nothing), with long / short:

| mark | Feb - Jul 4 ms | Oct - Dec 4 ms | Feb - Jul 8 ms | Oct - Dec 8 ms | the same for a **losing** lot |
|---|---|---|---|---|---|
| ms since the extreme | 0.38 (.36 / .40) | 0.40 (.39 / .40) | 0.39 (.40 / .38) | 0.40 (.40 / .40) | .53 .51 .52 .48 |
| longest pause between prints since it | 0.39 (.37 / .41) | 0.41 (.40 / .41) | 0.40 (.41 / .39) | 0.40 (.41 / .39) | .52 .51 .51 .47 |
| prints since the extreme | 0.41 (.42 / .39) | 0.39 (.37 / .40) | 0.41 (.41 / .41) | 0.40 (.41 / .39) | **.59 .56 .58 .53** |
| $ in the last 20 ms | 0.63 (.62 / .64) | 0.62 (.63 / .60) | 0.60 (.54 / .69) | 0.70 (.59 / .75) | .51 .48 .49 .52 |
| $ in the last 100 ms | 0.62 (.60 / .63) | 0.60 (.63 / .57) | 0.58 (.51 / .68) | 0.70 (.59 / .76) | .53 .49 .50 .53 |
| all 25, fitted on the other span | 0.59 [.54; .65] | 0.62 [.53; .69] | 0.58 [.54; .62] | 0.63 [.56; .70] | .53 .50 .49 .50 (fitted for losing) |

- **Real for flying: yes.** The first four hold on both spans, both sides, both delays. Together they give no more than the best of them alone.
- **For money: no, and here is the trap.** One of the four, few prints since the extreme, is also the mark of the better lots. At 4 ms the fifth of the lots a joint score calls least flying makes 404 of 4 404 $ | 294 of 1 377 $, the fifth it calls most flying 958 | 397 $. At 8 ms the order turns over a little (591 -> 490 | 291 -> 234 $), and every fifth still earns. A filter would throw out good sticks to catch weak ones.
- **"The book behind" is not one of them**: 0.59 | 0.58 at 4 ms, 0.50 | 0.61 at 8 (the page's table).
- **My own guess fails.** A 2 % bounce seen on the stick's own takers, not on one taker hitting the far side of an empty book, was to mark an ended stick: 0.47 | 0.49 and 0.54 | 0.43. It tells nothing.
- **What is left for a new hypothesis**: lots with 6 prints or fewer since the extreme pay 3.5 against 2.6 $ a lot [difference 0.3; 1.6] | 3.6 against 2.6 [-0.5; 2.4]; at 8 ms 2.3 against 1.9 | 2.4 against 1.8. One mark of 25 looked at, so it is a hypothesis for size, no lever.

## FIX: exact texts

1. `post-only.md`, after "**New sends of the passes.**": "**State not known.** Near limit, a grid: no picture of the book 174 of 7 332 sends (February - July) and 4 of 3 338 (October - December). A print beyond our price with no picture, or one older than 20 ms, and no trade with the other side last: at most 223 and 85 sends at 4 ms, 251 and 69 at 8 ms. They rest by the rule. Refused instead, version 4 (a third) reads 4 369 / 47 $ and 1 362 / 46 $ at 4 ms, 2 725 / 72 $ and 847 / 35 $ at 8 ms: the doubt errs against us in the fall."
2. `post-only.md`, § Result at 8 ms, second bullet, add: "The fall of 90 $ is soft: 16 raw lots a grid without any picture of the book hold 16 $ of it (refused, 2 688 / 74 $)."
3. `post-only.md`, bullet "The charge cell", add: "With the 8 ms lots' own charge version 4 (a third) makes 2 661 and 765 $ instead of 2 645 and 764: the 4 ms rows err against us by 17 and 1 $."
4. `post-only.md`, § Result at 8 ms, new bullet: "**From 4 to 8 ms** version 4 (a third) loses 1 759 and 613 $. 80 and 88 % of it are orders that fill at 4 ms and never at 8 (197 and 77 lots a grid, 7 $ each): the stick has ended and the price does not come back. Refused and never filled: 7 and 83 $. The flying lots carry the fall, not the loss: without them 2 501 / 54 $ and 754 / 33 $."
5. `post-only.md`, § The flying stick, replace "Three marks differ the same way on both ranges: the flying lot is sent sooner after the extreme, with more $ printed in the last 100 ms and a thicker book to the stop." with: "Two marks of this table differ the same way on both ranges and at both delays: the flying lot is sent sooner after the extreme and with more $ printed in the last 100 ms; the thicker book to the stop does not repeat at 8 ms (0.50 on February - July). They tell flying, not money: for a losing lot the same marks read 0.48 - 0.53."

Axes: delay (4, 8 ms; 16 on the old rule), span (two), side, version (six), state of the book at the arrival, what became of the stick, 25 marks. Not examined: a delay with a spread, delays under 4 ms, live fills.
False positive: the lost sticks' $ are above zero in 47 of 50 and 23 of 24 three-day blocks, bands [1 138; 1 707] and [361; 737]; the size mark is one of 25, its band leaves zero out on February - July at 4 ms only, so about even odds that it is chance (guess).
False negative: the bands of a single mark are about 0.04 wide each way on February - July and 0.07 on October - December, so a mark of 0.54 - 0.57 would be missed; "no money in the marks" is said for marks stronger than that.

## Development

1. **The ms curve under 4 ms** (the main one): engine cells at 2 and 3 ms and one with a spread of delays, 4 ms on average. Claim to test: each ms under 4 is worth at least the 441 | 115 $ of the ms above it. Beside it, measure the robot's real time from a print's stamp to the exchange; the feed's half needs no order (`В-383`).
2. **Let the exchange judge the flying stick at the arrival.** At the send it cannot be known (0.58 - 0.63), and a cancel comes too late. A conditional order is refused when its trigger is already passed at the arrival, which would be the old rule done by the exchange (from memory; the exchange's page and the time from trigger to book are to be checked). Worth at 8 ms: 36 | 19 $ of the fall for 144 | 10 $.
3. **Size by prints since the extreme**: 6 or fewer against more, one cut fixed before the reading, on days not seen.

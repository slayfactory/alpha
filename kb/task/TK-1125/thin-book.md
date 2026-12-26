# TK-1125 / H-594: a thin book against the coin's own usual one

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «возможно это работает алгос и нужно что то поискать в стакане» · «Есть у нас что то, что могло бы помогать тречить индивидуальность монеты/маркетмейкера?» · «проверь еще с ебаным шагом цены монеты» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Thesis.** The same money stands behind the extreme of this coin nearly every time; when the maker has taken his part away (the span is thin against the coin's own last sticks) the stick runs through our price and goes on, when it is as thick as usual it holds. **«The maker has taken his part away» is not shown: 3 435 of 4 621 fills use a book from before the stick** (critic, 26.12). False if on days this was not found on the share in flight after a fill is the same on both sides of the border.

**Origin.** The verifier of H-591 (`docs/research/reviews/tk1125-verifier-2026-12-26-fresh-book.md`, Development 1): 1.29 [1.12 .. 1.51] on 1 - 10 November after about 70 looks. **That 1.29 is the split at the median (mark under 1.0 against the rest), not the low third**; on the low third the same days give 1.10 by Tardis (table below).

## Frozen (before any outcome of the other days)

- **Days** 1 October - 18 December 2026 without 1 - 10 November; sticks `/data/tk1125/who-blow/cut2/marks25.tsv` (status ok, LYNUSDT out); sticks from 24 September feed the history only (in fact the rows start on 1 October, so that day has a shorter history than named; verifier).
- **Moments, outcomes, refusals, span, stop** as `fresh-book.md`: A = in flight after a fill (a limit that fills and is not refused), B = a quarter on within 1 s.
- **Book** = the vendor's `orderbook` hour, read into memory, only the span's $ kept. **Clock (named): the vendor's own received time** (the file has `received_time`): a message is known when its received time is at or before the send = the print's ms + 3.3 ms (`feed-lateness.md`). The vendor's recorder stands about 135 ms from the exchange, so **the named book is about 140 ms old, not the 18 ms a server in Tokyo sees**. Beside it, the exchange's clock (event time + 3.3 ms at or before the send). A book over 2 s old is no book.
- **Mark** = the span's $ over the median of the coin's own spans at its moments of the same kind in the 24 h before (3 and more).
- **Borders** (1 - 10 November by the vendor's book, history from 31 October; lower third border, no outcome): third of the way fine **0.727**, coarse **0.747**; live's fine **0.853**, coarse **0.718**. Neighbour: under 1.0.
- **Bar** (third of the way, A): low third over the rest **at least 1.2**, the 95 % band by coin-days above 1.0. One named mark, one border.
- **Power** (model, about 43 of 100 fills and in-flight 0.43): 80 % power from about 1.10 (1.15 with clustering x 1.5): the bar is within reach.
- **Guess:** low third over the rest about 1.05, under 1.0 about 1.1: neither reaches 1.2.
- **Rows:** fine / coarse, long / short, months, live's moments, B, history of 2 and 5 and of 7 days, the exchange's clock, without the top coin, without the 23.10 evening, day $, way, hour, number of earlier moments; controls: the span's $ alone, the coin's usual alone, the span's $ over the coin's 24 h $.
- **Money beside, no bar:** live's filled lots (cell 1504) by the borders of live's moments; one 500 $ deposit: skip the thin side, half size on the thin side.
- **Drops: none.** Nothing is removed from a result; a moment without a mark is counted apart.

## Same-thing check (1 - 10 November, seen; `thin-book/thin-same.md`)

| book, clock | rank corr. of the mark with Tardis | same side of 1.0 | under 1.0 / rest on A | low third / rest on A |
|---|---|---|---|---|
| vendor, received (named) | 0.963 | 95.1 of 100 | 1.31 [1.11 .. 1.57] | 1.11 [0.97 .. 1.31] |
| vendor, exchange | 1.000 | 100.0 of 100 | 1.32 [1.14 .. 1.56] | 1.09 [0.94 .. 1.29] |
| Tardis | | | 1.31 [1.13 .. 1.53] | 1.10 [0.94 .. 1.28] |

Third of the way, 1 587 marks. On the split it was found on, the vendor's book keeps 1.31 (over the 1.15 of the brief): the mark does not need the fresh book. The low third, which the bar is on, was 1.10 - 1.11 on these days by either book.

## Blind (no outcome read; `thin-book/thin-borders.md`)

- 26 542 moments of 1 October - 18 December; 9 418 coin-hours (1 862 are in the book store, which keeps no received time, so all were fetched), 103.0 GB, 1 absent, 1 459 s on 10 threads.
- Days to be read: third of the way 17 545 moments, 17 258 with a book, 11 799 with a mark, 3 780 in the low third, 5 635 under 1.0; live's 6 141 / 6 015 / 3 499 / 1 236 / 1 747.

Code: `looks/src/tipquotes/thin.rs` (`alpha-look tip-quotes --stage thin-marks | thin-same | thin-borders | thin-read`).

## Result (read once, after the freeze 23bf1f3b8; days 1 October - 18 December without 1 - 10 November; tables `thin-book/thin-read.md`)

**The bar is met by the rule written above: third of the way, A, low third 48.5 of 100 (n 1 587) against 39.4 (n 3 034), ratio 1.23 [1.15 .. 1.32] by coin-days (881).** The guess (1.05) was wrong. The label is the rule's; the verdict is the critic's.

- **48.5 is under half:** a thin book makes the second hit a coin toss, not a flight. Above 1.0 is told; «at least 1.2» is not: the critic puts the chance of a true ratio of 1.2 or more at about 0.76 (model, from the band), the verifier counts 78 of 100 coin-day draws at 1.2 or more (the draws of the measured ratio).
- The thin side is refused less (7.7 against 12.6 of 100); with the refused counted in the ratio is 1.19 [1.12 .. 1.26] (verifier).
- Carried by coins with many sticks a day: 20 and more earlier moments 1.36 [1.23 .. 1.51]; previous stick over 10 min ago 1.11 [0.96 .. 1.27] (verifier, cuts after the reading).

| row | low / rest on A [95 %] |
|---|---|
| under 1.0 (neighbour) | 1.26 [1.17 .. 1.35] |
| fine / coarse step | 1.31 [1.14 .. 1.50] / 1.18 [1.09 .. 1.28] |
| long / short | 1.21 [1.10 .. 1.33] / 1.26 [1.14 .. 1.39] |
| October / 11 - 30 November / December | 1.21 / 1.24 / 1.24, each band over 1.0 |
| live's moments | 1.28 [1.10 .. 1.47] |
| without the top coin / without the 23.10 evening | 1.23 / 1.23 |
| book by the exchange's clock | 1.22 [1.13 .. 1.30] |
| history 2+ / 5+ / 7 days | 1.23 / 1.27 / 1.24 |
| history of only 3 - 4 moments | 1.01 [0.82 .. 1.25] |
| way third 3 (cut across coins) | 1.09 [0.94 .. 1.25] |
| **B (a quarter on within 1 s)** | **0.93 [0.85 .. 1.02]**; live's moments 0.72 [0.56 .. 0.89] (the other way) |

- **What it says and does not:** a thin span goes with more stick after the fill over 60 s. It says nothing about the second after the **send** (on live's moments the thin ones go on less there); after the **fill** live's fine lots are stopped within 1 s 43 against 21 of 100 (under 1.0; the critic's own count of fine lots: 41 against 19).
- Fills (not refused), of moments with a mark: low third 42 of 100, rest 38.
- Third of the way 17 545 moments: 5 746 without a mark (5 602 with fewer than 3 earlier, 2 804 with none), a third of the object.

## Attack (after the reading; `thin-book/thin-attack.md`; no bar)

| in the mark's place, low third | low / rest on A | the same with the threshold held at 1 % |
|---|---|---|
| the mark | 1.23 [1.14 .. 1.32] | 1.22 [1.12 .. 1.31] |
| the way alone against the coin's usual, no book | 0.98 [0.91 .. 1.05] | 1.00 |
| the coin's 24 h $ against its usual, no book | 1.06 [0.99 .. 1.14] | 1.05 |
| $ per 1 % of the span against its usual | 1.25 [1.16 .. 1.34] | 1.26 |
| the span's $ alone (other fills: 6 302, 1 681 of them without a mark) | 1.14 [1.07 .. 1.21] | |
| the coin's usual span $ alone | 1.14 [1.05 .. 1.22] | |
| the span's $ over the coin's 24 h $ | 1.07 [1.00 .. 1.14] | |

- **The way's size is not it.** The span is a quarter of the way wide, but the way alone gives 0.98, the threshold held at 1 % gives 1.22, and inside way thirds against the coin's usual 1.28 / 1.30 / 1.12.
- **The mark is the book's density against the coin's usual** (rank correlation 0.91 with $ per 1 %; 0.26 with the way, 0.22 with the day's $). Inside density thirds it has nothing left (1.01 - 1.03): one and the same quantity.
- Clusters: by days (69) 1.23 [1.16 .. 1.32], by 3-day blocks (25) 1.23 [1.16 .. 1.34]. Hours of day 1.15 - 1.27. Inside one coin-day the flying one has the smaller mark in 57.2 of 100 pairs.
- Not checked: queue and own impact; the refusals of a slower order; live's own lots with a fresh Tokyo book; days after 18 December (not opened).

## Money beside, no bar (live's filled lots, cell 1504; a grid = four / 4; R = $ / 5; borders of live's moments)

| fine step (live's filter) | lots a grid | R a lot | $ a grid | stopped <= 1 s of 100 |
|---|---|---|---|---|
| thin (low third) | 47.2 | -0.025 | -6 | 44 |
| rest | 217.2 | +0.494 | +537 | 23 |
| no mark | 100.8 | +0.648 | +326 | 29 |
| thin (under 1.0) | 70.2 | -0.094 | -33 | 43 |
| rest | 194.2 | +0.581 | +564 | 21 |

Thin less rest, R a lot [95 % by coin-days]: low third **-0.52 [-1.10 .. -0.15]**, under 1.0 -0.67 [-1.12 .. -0.32]; every contract -0.22 [-0.52 .. +0.11] and -0.26 [-0.52 .. +0.01].

The coarse step alone, under 1.0: thin less rest 0.00 R [-0.35 .. +0.36] on 445 lots a grid («every contract» hides it).

| one 500 $ deposit, fine step | $ (% of 500) | fall $ (%) | without the 23.10 evening: $ / fall $ |
|---|---|---|---|
| live | +857 (171) | 52 (10.5) | +905 / 40 |
| half on the thin side, low third | +860 (172) | 43 (8.6) | +898 / 41 |
| skip the thin side, low third | +863 (173) | 45 (9.1) | +890 / 45 |
| half on the thin side, under 1.0 | +874 (175) | 40 (8.0) | +909 / 37 |
| skip the thin side, under 1.0 | +890 (178) | 37 (7.5) | +913 / 37 |

The engine's 949 $ on the fine step less 92 $ of 1 - 10 November, not read here, give the 857 $.

Every contract: live +1 370 $ (274 %), fall 104 $; skip low third +1 352, 77; skip under 1.0 +1 376, 64; half +1 361 - 1 384, 83 - 85.

- **The thin lots earn about nothing, so skipping them changes $ by little** (+6 to +33 $ a grid on the fine step; the largest, +33 $ [-80 .. +143]). The thin lots are 71 different sends, 17 coins, 38 coin-days.
- **The smaller fall on the fine step is the 23.10 evening:** without it skipping gives no smaller fall on the low third (45 against 40 $; under 1.0 a little is left, 37 against 40 $, critic). On the fine step a chance skip of as many coin-hours gives the same fall (48 $ at the half, 5 % under 37; verifier).
- **The lots' loss sits where the way is under the coin's usual** (fine, low third: -0.54 against +0.67 R, difference -1.21 [-1.70 .. -0.77]); where the way is at or over it, thin lots are not worse (+0.71 against +0.37, band over 0). The way alone does not part the lots (+0.39 against +0.41 R). Found after the reading, one of many cuts: a hint.

## Algorithm

At each moment: span = the prices from the extreme to live's stop (a quarter of the way, 0.3 - 5 %); $ of the side the stick eats in the last book known at the send; divided by the median of the same at the coin's moments of the same kind in the 24 h before (3 and more). Low = at or under the lower third border of 1 - 10 November (kind, step class). The history mixes long and short sticks; the same direction only gives 1.20 [1.11 .. 1.30] (verifier).

## Weak points

- The named book is about 140 ms old (the vendor's received time); the 18 ms clock beside gives the same rows.
- A third of the moments and 28 of 100 live lots have no mark; with only 3 - 4 earlier moments the mark tells nothing.
- The days are seen for other levers; the ratio was not read on them; its numerator was, in R, by H-540.
- Money rows: no bar, four grids, lots of one coin-hour correlate; the fall rests on one evening.
- The bar's 1.29 it came from was the split at the median; on the low third the seen days gave 1.10.

## Development

1. **The size by the mark, on live's lots:** half on the thin side keeps $ and takes some of the fall; price it in the engine with one deposit, not by dropping lots.
2. **Thin and a smaller way than usual together** (the hint above): a lead, not a row; the one list of rows for new days stands in the card (`kb/task/TK-1125.md`, H-594).
3. **Longer and surer history** (5+ moments 1.27, 10+ 1.30): a mark for more moments, from the coin's book at any time, not only at its sticks.
4. It tells the 60 s, not the second after the send: a key for the exit and the size, not for the moment of the send.

## Cost and drops

Marks pass 1 459 s on 10 threads, 9 418 coin-hours, 103.0 GB; reading 29 s. **Drops: none.** Moments without a mark are counted apart and kept in every money row.

# H-596: does the extreme hold where the book is thin

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «поверхностные выводы ложно положительные ложноотрицательные не нужны» · «проверь еще с ебаным шагом цены монеты».

**Thesis.** A book thinner than the coin's usual does not say that the stick flies when we send; it says that the extreme does not hold when the price comes back to it, and this shows in the first second after the fill. False if the share through within 1 s of the fill is the same on both sides, or if the thin share does not fall with the time since the coin's last stick once the way is held.

## H-596 frozen (before any outcome of this section; all days are seen, so a candidate at best)

- **Object:** H-594's marked fills of the third-of-way moments (the limit fills and is not refused): 4 621, the same days, marks and borders.
- **Outcomes:** (i) a quarter of the way beyond our price within 1 s of the **fill**, before a quarter back; (ii) within 60 s of the send, three classes apart: a quarter beyond / a quarter back / neither.
- **Marks on the same fills:** the plain $ of the span, the coin's usual (the median), the ratio. Each thin at or under its own lower third border of 1 - 10 November (kind, step class; the same marked moments). The plain $ and the usual are nominal dollars, so their thin share on the days read is not a third (`thin-book/hold-blind.md`): equal thirds of the fills themselves are printed beside.
- **Bar 1:** (i), the ratio, thin over the rest at least 1.2, the 95 % band by coin-days above 1.0.
- **Bar 2 (a mark of its own):** one logistic fit of (i) on the log plain $, the log usual (each in standard deviations) and a constant for the coarse step: the usual's weight has its band above zero (2 000 coin-day draws); the ratio's thin / rest less the plain $'s is printed with its band. The same fit on A beside.
- **Power** (model; thin 1 587, rest 3 034; the two logs correlate 0.73): bar 1 is met with chance 0.8 at a true 1.25 - 1.29, with about 0.5 at a true 1.2; the usual's weight is seen with chance 0.8 from 0.14 - 0.21 log odds a standard deviation.
- **Guess:** bar 1 met, about 1.35; the usual's weight small, its band touching zero.
- **Rows:** fine / coarse, long / short, months, live's moments, 3 - 4 / 5 - 9 / 10+ earlier moments, way thirds, without the 23.10 evening, without the top coin, hours, the time since the previous moment and its side. No money rows. **Attack:** the refused limits counted in, all marked moments, the share of «neither».
- **Stored:** every moment's outcomes in `/data/tk1125/thin-book/thin-outcomes.tsv` (srv), beside `thin-rows.tsv`.

## The mechanism, no outcome read (`thin-book/hold-blind.md`)

Third of the way, 11 799 marked moments, by the time since the coin's previous moment:

| since | n | thin, of 100 | by way third: 1 / 2 / 3 | span $ over usual, median |
|---|---|---|---|---|
| under 1 min | 2 211 | 49.6 | 67.1 / 59.0 / 34.6 | 0.74 |
| 1 - 10 min | 4 358 | 33.8 | 39.7 / 39.4 / 21.3 | 1.00 |
| 10 - 60 min | 2 649 | 23.0 | 25.1 / 27.9 / 14.7 | 1.19 |
| over 60 min | 2 581 | 23.2 | 26.0 / 25.6 / 15.8 | 1.23 |

- **The $ behind the extreme come back with time**, with the way held: this half of the refutation is not met.
- **The side of the previous stick changes little:** same side / other side thin 32.3 / 35.8 (1 - 10 min), 21.6 / 24.8 (10 - 60), 20.1 / 26.9 (over 60). Under a minute the previous one is nearly always the other way (2 174 of 2 211): the return wave of the same burst.
- It does not show **who** left the book: an eaten level and a maker stepping back look alike here.

Code: `looks/src/tipquotes/thin/hold.rs` (`alpha-look tip-quotes --stage hold-blind | hold-read`).

## H-596 result (read once, after the freeze 84e60ed62; tables `thin-book/hold-read.md`)

**Bar 1 met, bar 2 not: after a fill a thin book goes through within 1 s 37 times in 100 against 29 (1.31 [1.19 .. 1.43]), but the plain dollars of the span do the same (1.31). Whether the coin's usual is a mark of its own on the first second is not told.**

| 4 621 marked fills, thin / rest [95 % by coin-days] | through in 1 s | a quarter beyond in 60 s |
|---|---|---|
| **ratio** (span $ against the coin's usual) | **37.2 / 28.5: 1.31 [1.19 .. 1.43]** | 48.5 / 39.4: 1.23 [1.15 .. 1.32] |
| plain $ of the span | 36.4 / 27.7: 1.31 [1.20 .. 1.43] | 48.6 / 37.7: 1.29 [1.21 .. 1.38] |
| coin's usual $ | 33.5 / 29.8: 1.12 [1.02 .. 1.24] | 45.1 / 40.2: 1.12 [1.04 .. 1.21] |
| ratio, equal thirds of the fills | 37.0 / 28.8: 1.28 [1.17 .. 1.41] | 48.2 / 39.6: 1.22 |
| plain $, equal thirds of the fills | 37.4 / 28.6: 1.31 [1.20 .. 1.42] | 49.2 / 39.1: 1.26 |
| live's 1 173 fills, ratio | 23.8 / 18.1: 1.31 [1.05 .. 1.61] | 45.2 / 35.3: 1.28 [1.10 .. 1.47] |
| live's 1 173 fills, plain $ | 24.1 / 16.7: 1.44 [1.18 .. 1.78] | 43.9 / 34.2: 1.28 [1.12 .. 1.50] |

- **Bar 2.** One fit on the 4 613 fills with dollars in the span (8 with none left out: no logarithm; the fix came after the first pass, which printed no fit), outcome (i): span $ -0.35 [-0.45 .. -0.25], usual $ **+0.11 [-0.01 .. +0.22]**: the band touches zero. The ratio's thin / rest less the plain $'s: **-0.01 [-0.13 .. +0.10]**. On 60 s (beside) the usual's weight is +0.11 [+0.01 .. +0.20], the ratio less the plain -0.06 [-0.15 .. +0.03].
- **«Neither»** is under 1 of 100 on each side (0.1 / 0.4): the 60 s answer is beyond or back, and the ratio is not activity in that sense.
- **Guess:** bar 1 about 1.35 (read 1.31); the usual's weight touching zero (as read).
- **Rows** (ratio, through in 1 s): fine 1.23 [1.01 .. 1.46], coarse 1.32 [1.19 .. 1.48]; long / short 1.31 / 1.30; October / 11 - 30 November / December 1.26 / 1.41 / 1.27; without the 23.10 evening 1.30; without the top coin 1.34; way thirds 1.25 / 1.34 / 1.31; 3 - 4 earlier moments 1.13 [0.88 .. 1.44], 5 - 9 1.17 [0.96 .. 1.41], 10+ 1.39 [1.25 .. 1.55].

### Attack

- **The fall with the time since the last stick is the ratio's only** (first second, thin / rest of the 4 621 fills): by the ratio 1.50 / 1.30 / 1.20 / 1.08 (under 1 min, 1 - 10, 10 - 60, over an hour; under against over 10 min 1.21 [1.00 .. 1.48]); plain $ do not show it, 1.48 / 1.21 / 1.34 / 1.27 (1.00 [0.85 .. 1.21]; over an hour 1.27 [1.01 .. 1.57]; verifier). «Eaten and not put back» is shown for the **thinness** of the span. It is not the cause of the outcome: where no taker of the stick's side had traded in the span for an hour (1 523 fills), thin / rest is 1.29 [1.03 .. 1.56] by the ratio, 1.27 [1.06 .. 1.49] by plain $. A book that stands thin without having been eaten lets the price through too.
- **Refusals:** the thin side is refused less (7.7 against 12.6 of all marked moments). With the refused limits counted in: 1.20 [1.12 .. 1.29] (ratio), 1.26 (plain $). Of all marked moments, filled and through in 1 s: 15.6 against 10.8 of 100 (1.45); filled and not through: 26.3 against 27.0 (0.97).
- **Activity:** the neighbouring rows of earlier moments rise with activity (1.13 → 1.17 → 1.39). Of the ratio's 1.50 under 1 min, the spans the same burst had just run through read 1.75 [1.37 .. 2.31], the others 1.27 [0.92 .. 1.74] (verifier).
- **Size:** 37 against 29 of 100: on the thin side 63 of 100 are still alive after a second. It shifts odds, it does not sort sticks into whole take / no take.
- Not checked: the queue, our own impact, a fresh Tokyo book (the named book is about 140 ms old), days after 18 December (not opened). All days are seen: a candidate at best.

### For the thesis and what next

- **Thesis not refuted:** the second after the fill differs, and the thin share of the ratio falls with the time since the last stick with the way held. That explains the thinness, not the outcome.
- **The coin's individuality: not told, not «no».** Plain $ carry most of it: inside tenths of plain $ the ratio keeps 1.12 [1.00 .. 1.23]. The usual's weight is +0.11 [+0.00 .. +0.22] (the verifier's draws; the page's [-0.01 .. +0.22]), at the edge of zero, and the frozen power sees no less than 0.14 - 0.21. Plain $ work inside one coin (1.24 [1.14 .. 1.37]) as between coins, so one dollar border does for all.
- **Next** (one row for new days, not read here): the plain span $ alone; the time adds nothing among the thin (36.6 against 35.7 of 100 through in 1 s, 1.02 [0.90 .. 1.18]). Beside it, picked after the looks on seen days: **thick and quiet** (over 10 min since) as the good side for 60 s, live's fills 29.9 against 41.9 of 100, 0.71 [0.59 .. 0.84]; no money counted. A second lever to price in the engine, not by dropping lots: the stop or a second part where the span is thin (the critic's ranking). H-595 read both in the replay: parts +32 $ [-154 .. +168], no better than the skip; a stop 1.8 times further +60 $ [-10 .. +131] on the thin fine lots. The row for new days is rule E of H-540 (plain $), one list in the card.

Outcomes per moment: `/data/tk1125/thin-book/thin-outcomes.tsv` (srv), columns day, coin, d, kind, ts, step, way, ratio, plain, usual, filled, refused, a_in, fast, beyond, back, b1s. Cost: the reading 31 s on 8 threads (H-594's 29 s). **Drops: none**; 8 fills with no dollars in the span are out of the fit only.

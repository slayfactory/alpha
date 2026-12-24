# TK-1125 critic: is the live spec calibrated (24.12.2026)

Read: `kb/task/TK-1125/spec-v8-draft.md` on master 0d3a5ad8a with the amendment of 24.12, `new-days-freeze.md`, `reject-news.md`, `quick-small.md`, `recheck-map.md`, my record of the delay curve. Counts: stored lots only, 1 Oct - 18 Dec 2026, seen days, no engine run. Label, no verdict: **FIX, 14 texts.**

Scope vs owner words: «чек спеки. калибровка» - how far the numbers of the page stand from what a live robot would see; the rule itself is not moved, and the five items are answered one by one.
Speed first: stored tables, 22 - 60 s a pass, two passes side by side at most, 1 thread each; nothing was run in the engine.
Drop basis: n/a — nothing is dropped here; the rules' origin and the level of the money are read.

My rebuild of the one-clock book from the walk table: 948 $, 406.25 lots, drawdown 52, Oct / Nov / Dec 562 / 271 / 114. The page has 954; the 6 $ are October lots without a book. All splits below are of the 948.

## 1. One number to believe
**About 500 $ of 79 new days = 100 % of the deposit, 6.3 $ a day, +0.25 R a lot (model).** Two draws in three 280 - 730 $, 95 % 80 - 1 000 $, under zero in 1.3 %. **Drawdown to expect 82 $ (16 %)**, over 114 $ (23 %) in one path of six, over 149 $ (30 %) in one of twenty. The 52 $ of the page is the seen path; the same edge drawn again gives 55.

| part | its own count | way A: all days, fit off | way B: the rate of Nov - Dec |
|---|---|---|---|
| start, one clock | 954 $ | 954 | 954 |
| the days | 385 $ in 48 days; October 569 in 31 | not taken | x 0.66 → 634 |
| the fit of the numbers | 17 - 29 % (map, model) | x 0.71 - 0.83 → 677 - 792 | **not taken: the same dollars, see below** |
| lateness in the rush, as our feed had it | -190 $ [-422..+45] of 1 009; ratio 0.81 on all days, 0.76 - 0.82 after October | x 0.81 | x 0.76 - 0.82 |
| what did not print outside the rush | 63 lots a grid got more than printed beyond the price in that ms: 48 $, of it 32 outside the rush | x 0.97 | x 0.97 |
| the price of the exit | first book after +5 %, tape +19 %, the worse of two -17 % (Nov - Dec -28 %) | no cut; it widens the range down | the same |
| **sum** | | **533 - 623** | **469 - 503** |

The middle of the two is about 530. I put 500 because what is not counted only takes away: the worse exit price, the exchange's bound on a market order (6 stops a grid), our own order's way in the rush.

- **The fit and October were cut twice before.** «About 100 %» was 1 039 $ less the fit and then at the rate of November - December. Pick each number on October alone: in 6 of 8 rules it is the live number (window, bounce, offset, life, exit, stop). So November - December is already outside that choice and owes no fit. The two that differ: blow 3 % (+91 $ there), quiet 15 s (-61 $).
- **The old text also left the lateness out.** One cut too many and one missing: the figure stays near 100 %, its reasons change.
- Every cut in a row, overlap ignored: 330 - 410 $. That is the low end of the model.
- The fit may be larger than 29 %. Random halves of the days give 29 % for the four numbers and up to 52 % for eight rules; the second charges rules whose live number is not the best cell (3 % and 15 s stand above it), so it is a ceiling. Way A would then be about 360 $.
- **The clock and the lateness overlap little.** The clock costs 51 $ on 41.5 lots a grid: 31 $ in the rush, 21 outside.
- **The share of fills that are real is not measured.** With no real fill in the rush the 948 is 309 $ and the figure about 230 $.
- Range: 27 blocks of 3 days drawn twice (which days we saw, which days come), each lot cut by 1.10 $ so that the mean is 500. At a mean of 400: drawdown 93, under zero 3.2 %.

False positive: the page's 954 $ = 191 % read as an expectation overstates new days about twice; its drawdown of 52 $ understates the usual one by more than a third.
False negative: the fit and the fall after October taken together would call the rule worth 330 - 410 $; part of that is one loss counted twice.

## 2. The slope: fewer blows is shown, fading is not
December has 18 days, so its 12 % of the money is not a third month. By the day:

| | Oct (31) | Nov (30) | Dec (18) |
|---|---|---|---|
| $ a day | 18.1 | 9.0 | 6.3 |
| orders a day, fine step (8 % of them not sent) | 16.9 | 7.2 | 11.8 |
| lots a day | 7.1 | 2.8 | 5.7 |
| R a lot | 0.51 [0.34..0.73] | 0.65 [0.19..1.06] | **0.22 [0.14..0.31]** |
| plus over minus | 1.70 | 1.58 | **1.13 [0.97..1.28]** |
| R a lot in the rush / outside | 0.79 / 0.30 | 1.15 / 0.17 | 0.16 / 0.26 |

- **October against the rest: fewer blows.** Of the fall in $ a day, 74 % is lots a day, 26 % R a lot. Orders: p 0.004 by blocks; lots p 0.015; $ p 0.085. R a lot differs by 0.10 [-0.21..0.39]: not told apart.
- **November to December is the other way round:** the blows came back, the lots got thinner. December against the days before: -0.32 R, p 0.09, 7 blocks, and the month was picked after the look. Not shown, not excluded. The thin part is the rush lots (37 a grid, +0.16 R); outside the rush December is like October.
- The market did not go quiet: on the other contracts orders a day went 26 / 26 / 62. The blows moved to contracts with a coarse step, where a lot makes +0.04 R in October and +0.11 after.
- **November - December as a year:** 385 $ [180..610] in 48 days = 2 930 $ [1 370..4 640], 586 % of the deposit, nothing reinvested. With the lateness and the print cut about 2 170 $ (430 %). December alone: 114 $ [56..180], 2 310 $ a year [1 130..3 650]; without BTWUSDT and POWERUSDT December is 19 $.

## 3. Whose each rule is
v7 had a column «whose»; v8 lost it.

| # | rule | whose | rests on | against his words |
|---|---|---|---|---|
| 1 | fine step | ours | seen days; on October alone +0.54 against +0.04 R, after it +0.43 against +0.11 | takes the place of his list («топ 20 монет по волатильности за которыми следим»); **he has to be told** |
| 2 | blow 5 % in 1 s | ours | 300 ms -40 R; the 5 is not shown | none |
| 3 | 60 s | ours | nothing but a guard | **leaves: «таймер мне совсем не нравится»** |
| 4 | bounce 2 % | his notion, the 2 ours | not decided | none |
| 5 | end of the ms | ours | measurement | none |
| 6 | 4 ms | his (`В-372`) | colocation; not measured in the rush | none |
| 7 | one limit at the extreme | one limit his, the place ours | not decided | none |
| 8 | fill by a print beyond | the market's, as a model | 71 % of R within 4 ms | none |
| 9 | life of the order, MACD 6/52/21 | ours, synthetic | -3 R without it | a second MACD he did not ask for |
| 10 | stop a quarter | place his, the quarter ours | seen days, a peak | cap of 5 %: 3 lots a grid, -6 $; he: «стоп 5% нигде не может быть» |
| 11 | exit | rule his («как только тренд зеленых прервется»), periods ours | seen days | below |
| 12 | 5 $ at the stop | his (`В-364`, `В-368`) | - | none |
| 13 | price of the exit | the market's | book and prints | none |
| 14 | fees | his (`В-269`) | - | none |

- **The 60 s timer.** His word was said of the exit, but it is general. In $: 15 s +188 [-97..648], 300 s -42 [-122..30]. S1 and S2 did not better it. It stays as ours, called a timer, not as agreed.
- **MACD 12/104/42 against his 2/39/15.** His makes 624 $ against 1 039, -415 [-656..-213]; 235 against 277 in November, 15 against 108 in December. He allowed the search: «с перебором понятное дело этой настройки не только по заработку но и по виду гистограммы». **Half of that is done:** the shape of the histogram is stored as labels, and nothing was chosen or read by it on the page.
- **The volume band.** His: «от 70 лямов дейли вольюм», «до 850 лямов». On the one-clock book the band alone makes 685 $, 278 lots, drawdown 49.
  - Under 70 M$ the lots are good: 102 lots, +306 $, 0.56 - 0.67 R. The floor would cost a third of the money for no gain in drawdown.
  - **Over 850 M$ they lose: 27 lots, -46 $ [-138..43], in minus in every month.** Not told apart; his ceiling belongs on the frozen page as a row.
- **Plus over minus 1.53 [1.33..1.73] against «если 5 стоп, тогда должна быть минимум 5 прибыль».** Met, at the low edge of the 1.5 he wants. By side, as `В-368` asks: long 1.78, short 1.38. At the worse price 1.37, at the figure of item 1 about 1.23, December 1.13. Not 1 to 2 anywhere.
- **56 % won against «либо где огромный винрейт типа 90%+».** Not that kind. It has to be judged by his other door: a short stop and winners many times the risk. The mean win is 1.7 R; 6 % of the lots make 3 R and more and bring 488 of 948 $.

## 4. What is stale
The amendment is right; the body under it still speaks the old clock without a mark on each number: «The book now», «Who carries it», rows 6, 8, 10, 13, weak places 1 - 3, the last line of «What goes». «Weak place 2» contradicts the amendment above it. Exact words below.

## 5. The cheapest measurement

| what | moves the figure | cost |
|---|---|---|
| **Test 0: arrival and real fills in the rush** | 230 (none real) .. 530 (late as the feed) .. 660 (no lateness): **430 $** | live, his word; 30 rush arrivals, 8 days at the seen rate, about 11 at that of Nov - Dec, at most about 14 $ (model) |
| new days (his `В-358`) | one SD about 220 $ | waiting or opening closed days |
| a recorder of the feed at the robot's future place, no orders | 325 (12 ms) .. 660: at most 340 $, and nothing on real fills | not live, a machine there; the lateness rests on 14 blows today |
| the fit | about 110 $ | cannot be measured on seen days |
| one clock at 8 ms in the rush, at the book | about 50 $ | one engine run |

**Test 0 first.** In 118 lots a grid the fill comes in the rush within 4 ms of the arrival: 608 of 948 $. About 17 of 30 arrivals should fill; that tells a real share of 0.8 from 0.3, not from 0.6. Not live, the feed recorder is the best, and it answers half of the question.

## Development
- His ceiling of 850 M$ as a row of the frozen page: one line, nothing run.
- The look of the histogram for 12/104/42 beside 2/39/15: his eye on ten trades, no money.
- December's rush lots: read again when new days are opened, with Test 0's shares.

## Not checked
- The rebuild of the rule from the text (the verifier's). Lateness and the clock together at the book. Partial fills of 5 $ orders against 317 $ lots: Test 0 with small orders does not show them. Funding, outages. Reinvesting.
- The p values are of splits seen before the test; no correction for their number.

## Texts to change
In `spec-v8-draft.md`:
1. Paragraph «The book now», from «1 000.70 $» to «(model).» → «**One clock (24.12): 954 $ = 191 %, drawdown 10 %, 406 trades, won 56 %, plus over minus 1.53 (long 1.78, short 1.38, December 1.13). A day: October 18, November 9, December 6 $. That is the seen days. Of 79 new days expect about 500 $ = 100 % (model; two draws in three 280 - 730, 95 % 80 - 1 000) with a drawdown of about 82 $ (16 %), over 149 $ in one path of twenty.** Taken off: the lateness of the rush, the fit or the rate after October (not both, they are partly the same dollars), what did not print. Not taken off: the worse exit price, fills in the rush that are not real.»
2. «Who carries it» → «**Who carries it (one clock):** without BTWUSDT 151 %, without BTWUSDT and MAGMAUSDT 127 %, without the five best coins 86 %; without the best day 174 %, without the ten best days of 70 71 %. December without BTWUSDT and POWERUSDT is 4 %.»
3. A line before the table → «Rows 2 - 13 were read on the old clock (base 1 000 - 1 039 $). Their differences hold as read; their levels are not the headline's.» And a column «whose» as in § 3 of the critic's record of 24.12.
4. Row 3, add → «Ours, against his «таймер мне совсем не нравится». 15 s +188 $ [-97..648], 300 s -42 $ [-122..30].»
5. Row 6, before «2 / 4 / 5 / 8 / 20 ms» → «Old clock:».
6. Row 10, state «weak place 2» → «the place is his, the quarter ours; the exchange's bound is not modelled». Add → «3 lots a grid stand at the cap of 5 % (-6 $); he: «стоп 5% нигде не может быть».»
7. Row 11, state → «the rule is his, the periods are ours and a fit in part. His 2/39/15 makes 415 $ less [-656..-213]. He asked for the search by the money and by the look of the histogram; the look is not read yet».
8. Row 13, from «the book: 160 %» to «drawdown 11 %» → «one clock: 954 $; at the first book after the exit 998; at the worse of the two for each lot about 790 (158 %)». Before «Not the market's in it» → «Old clock:».
9. Weak place 1, from «hold 665» → «hold 639 of 948 $ (one clock)»; from «With that lateness» to «67 %.» → «With that lateness about 764 $ (153 %; -190 [-422..45], old clock); with 8 ms in all of them about 626 $ (125 %); with no fill in them 309 $ (62 %).» After «about 8 days» → «(about 11 at the rate of November - December)».
10. Weak place 2, whole → «**The way of the news.** Paid for in the headline at 4 ms: -55 $ [-103..-19]. Not measured on the exchange's line: a message of 10 ms costs about 80 $ (old clock). A robot may learn of the fill from the tape earlier, with a reduce-only order; not while an opposite lot of the same coin is open.» Then strike the bullet «Weak point 2 below is therefore paid for …» of the amendment.
11. Weak place 3, add → «Not to be added to the fall after October: 6 of 8 numbers are the same when picked on October alone, so November - December is outside that choice.»
12. «What goes», last line → «Beside the headline from now on: about 500 $ of 79 new days (model), 764 $ (lateness as measured) and 309 $ (no fill in the rush).»
13. New lines after the table → «**His bars.** Volume 70 - 850 M$ is not used: under 70 M$ 102 lots make +306 $, over 850 M$ 27 lots lose 46 $ [-138..43]. Plus over minus 1.53 is over his 1, not his 2. A share of wins of 90 % is not this rule: it has 56 %. **Rows on the frozen page, not in the rule:** the wall (H-537), the size by the money behind the extreme (H-540), one second of life for the order (H-530).»

In `new-days-freeze.md`:
14. § 6, «(the seen days less the fit, at the rate of November - December, 385 $ of 48 days)» → «(385 $ of 48 days of November - December, 8.0 a day on one clock, less the lateness of the rush and what did not print; the fit is not taken off a second time)». The 6.3 $ a day stays. Add → «Drawdown to expect in 79 days about 82 $, over 149 $ in one path of twenty.»

## Reproduce
srv `/data/tk1125/critic-recheck/`: `c21b.py` (the join of `/data/tk1125/reject/read/walk.tsv`), `c21c.py` (the flag of the fine step, 947.7), `c21d.py`, `c21h.py` (months, plus over minus, concentration), `c21e.py` (picks by half and by month), `c21f.py` (lateness, volume), `c21g.py` (range, drawdown), `c21i.py` (scenarios). `OPENBLAS_NUM_THREADS=1 python3 -W ignore <file>`, under a minute each, 4 000 draws of 27 blocks, seed 1.

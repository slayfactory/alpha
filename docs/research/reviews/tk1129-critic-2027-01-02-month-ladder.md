# TK-1129 critic: one month from 500 $ (`kb/task/TK-1129/month-ladder.md` @ 8328b24e5, H-660), 2.01.2027

**FIX (texts and one line of code). Best working row: C at its own size on a 6 ms crowd wait - half month 616 $, fall 4.3 half / 8.3 worst, R:R 1.80, 500 $ and more in 63 % of windows and 7 of 11 months. At 11 ms the same row makes 374 $ and passes 500 $ in 5 of 11 months, none of them after August.**
Scope vs owner words: «как имея 500 баксов депозит заработать деньги ниже» - nine sums answered; «импровизировать разрешается» - thin above 1 000 $, filled in section 3; «меня интересует всегда просадка и риск ревард» - first in every row.
Speed first: stored lots only, no engine; 4 dealings 90 s, size curves and month walks under 110 s each, 3 threads, nice 15.
Drop basis: 5 conditions, 2 checked as detectors (the walk borrowed within 2 s; the prints' ceiling), 3 only label (launch brake, room of 500 $, order under 5 $).
False positive: «500 $ yes» at 11 ms - 88 % of the windows that touch April - June pass, 16 % of the others, 6 % of those that start in August or later.
False negative: «C stops growing at x3» - 366 losing sticks a year were grown on a borrowed walk; held at their own order, C still grows at x4 (10 293 against 9 091 $ in my walk; the page 8 674).

## 1. The bar
- **1 220 windows are 11 months.** Year redrawn by 30-day pieces, 90 % band: C x1 at 11 ms passes 500 $ in 44 % [17 .. 70], 250 $ in 66 % [38 .. 88]; at 6 ms 500 $ in 66 % [39 .. 89], 1 000 $ in 31 % [10 .. 58]. So 52 % against a bar of 50 % tells nothing; write «5 of 11 months».
- **The regime, not the size, answers now.** C x1, September | October | November | December: 3 | 142 | 95 | 202 $ at 11 ms, 306 | 570 | 258 | 389 $ at 6 ms. At 11 ms even 250 $ was not made in any of the four.
- Passed: grids as windows (the mean of four gives 59 | 44 | 25 % against the page's 61 | 45 | 25); order of events (sized at the send or at the fill: the same $); open losers counted from the entry add under 0.2 points to the worst fall. Not seen by either of us: the dip of a lot that later wins.
- My walk repeats the page: year x1 2 923 | 5 642 $ (2 903 | 5 878), x4 6 123 | 9 091 (6 055 | 8 674). C's 4 % is my matching of sticks to trades.

## 2. Size
- **«Their orders are never grown» is wrong both ways.** 1 957 sticks a year grow from a 216 to a 404 $ order (the 300 $ cap is lifted to the lot's 500: 3 794 -> 6 807 $). 366 more take the walk of version 4's order on the same stick (`walk_of`, 2 s, any stream) and grow to x4: these are the sticks that ran on past 5 %, -695 -> -2 649 $. Repair: ask for the same stream.
- **Honest ceiling, a month at x4 (mean of 11; +-10 % by days):** version 4 550 $ at 11 ms, 1 050 at 6; C 940 and 1 520 (the page's 790 is a floor), 1 100 and 1 830 if sticks grow as version 4 does (model). Half month of C 725 and 1 270 $; worst fall 36 and 31 %. September - December alone: C 220 $ at 11 ms.
- **The queue decides before the size.** The code fills x1 whole even where the prints did not hold it (20 % of lots): by the prints version 4's year is 2 317 $, not 2 923. If half of the prints beyond our price reach us: 1 972 | 2 852 | 3 104 $ at x1 | x2 | x4; a quarter: 1 515 | 1 776 | 1 272; a tenth: 789 | 481 | -908 (losers fill whole, winners do not). Model; the live share is not counted.
- Leverage above x3 buys nothing: months drawn from September - December at 11 ms, compound 5 - 10 lose half the deposit in 9 - 11 % of months for a half month of 92 - 142 $. The margin of 2.5 % is not what binds; the book is.

## 3. Above 1 000 $
**From 500 $ in one month no counted way makes 2 500 $ in half of the months.** On this one book no deposit does: with the order grown with it, the half month tops at 683 - 830 $ (11 ms) and 1 066 - 1 331 $ (6 ms) near 1 500 - 2 000 $. The three nearest:
1. **C, crowd wait 6 ms, compound 1.5** (orders to 2 000 $, 14 lots a day, one exchange): 2 500 $ in 19 - 24 % of windows, 2 of 11 months, May and June; fall 7.9 / 15.3; half lost: 0 windows. Live: 37 dummies wait 6.6 ms, six real orders 6 - 17.
2. **The same sticks on a second exchange.** Bybit (H-511): 342 $ in 79 days = 130 $ a month, fall 41.5 %. OKX 60 ms late (H-515): 7 - 15 fills a day with 1 612 $ standing, no $ counted; at version 4's 0.67 % of the order it would be 680 - 1 500 $ a month (guess, a ceiling: lateness is not in it). Needs a second account.
3. **The end of a storm (H-659)**, the only one not tied to the stick's book: +0.83 % a storm day, 6.2 days a month, 0.07 % fee = 4.7 % of the position a month. 2 500 $ needs 53 000 $ a storm day: 18 000 $ of deposit at 3x; 500 $ at 10x gives 235 $. A glance on seen days, 1 of 6 cells; fall and chance to lose half not counted; waits for the owner's word.

## 4. The ladder (11 ms | 6 ms; fall half / worst %, R:R; months of 11, of them September - December)
| sum, $ | fall, R:R | set and months that made it | ordinary from a deposit of |
|---|---|---|---|
| 250 | 5.7 / 10.7, 1.62 \| 4.3 / 8.3, 1.80 | C x1: 6 of 11 (0 of 4) \| 11 of 11 (4 of 4) | 500 $ |
| 500 | 10.7 / 16.5, 1.32 \| 4.3 / 8.3, 1.80 | C compound 1.5: 5 (0) \| C x1: 7 (1) | 750 $ \| 500 $ |
| 1 000 | 10.7 / 16.5, 1.32 \| 7.9 / 15.3, 1.33 | C compound 1.5: 3 (0) \| 5 (1) | none \| 1 000 $ |
| 2 500 | 7.9 / 15.3, 1.33 at 6 ms | C compound 1.5: 0 \| 2 (0) | none here; storm 18 000 $ (guess) |
| 5 000, 7 000, 10 000, 12 500, 15 000 | - | 0 of 1 220 windows, best 3 664 $ | none here; storm 36, 50, 71, 89, 106 thousand $ (guess) |

## Development
Works: C at 6 ms, its own size. Next, by gain: (1) the live share of the prints from the real orders' tapes - it moves the year three times over and costs no money; (2) the crowd wait on about 20 stamped real orders; (3) `walk_of` by stream and a stick's own walk to x4 (one re-run); (4) H-659 as a registered count if the owner says so. Scripts: `tk1129-critic-2027-01-02-month-ladder.py.txt`.

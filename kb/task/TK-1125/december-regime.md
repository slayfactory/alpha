# TK-1125, H-604: what regime December 2026 is

Owner words: «после будет задача - выяснить что  за режим такой в декабре. нет монет волатильных и рынок тихий, биткоин в даунтренде или ещзе че» · «меня че напрягает что ноябрь декабрь мелкий процент» · «ну вернее не мелкий. но как будто можно болше поискать в каждом месяце» · «поверхностные выводы ложно положительные ложноотрицательные не нужны».

Thesis: the strategy lives on sudden pushes in coins with a fine price step. See: how many coins swing widely and how much is traded in them. Do: nothing yet, a description. Why: if few coins swing, few sticks come and those that come are weaker, so the income falls without the rule being broken.

A description of seen days. No filter is proposed, nothing is tuned, no engine run.

## Written before the first number of this look

Already known when this was written (published): $ and trades by month, blows by month, the week of 19 - 25.12. Not yet computed: every market column, the factors, the correlations, the draws.

**Days:** 1 February - 31 July and 1 October - 25 December 2026. Bars of any other day are not decoded (the reader refuses). Listing and delisting use only the presence of a day in a coin's bar index.

**Sources.** Strategy: the stored one-clock runs (cell 3404, 4 ms, four grids, mean), `blow-orders.tsv` for sticks and orders, the site readers' `lots.tsv` (one 500 $ deposit a grid, fine step) for lots and $. Market: 1-min bars `/data/bars/m42` (prices), the engine's `days.tsv` (turnover, $) and `ticks.tsv` (price step of the day before). Funding: the funding rows of the bar store, to 19.12. Open interest and liquidations: no day table on srv, not used. Coins: the archive's crypto names of the two ranges, delisted included.

**Weeks.** 7 days each: from 1.02 (Feb - Jul; the last has 6 days), and backwards from 25.12 (Oct - Dec; the two days 1 - 2.10 join the first). Counts and $ of a week are per 7 days. A lot and a stick belong to the day of their entry / print, UTC (the published month tables go by the exit on GMT+4, so a month may differ by a few lots).

**Periods of the factor table:** February ... July, October, November, 1 - 18 December, 19 - 25 December, 1 - 25 December.

**The money opened as a product** (fine step, per day of the period):
$ = sticks × share with an order sent × share of orders filled × share of fills the deposit takes × lots' $ each.
$ a lot = R × 5 $ = (return on the notional) × (notional); both shown. A stick = one (coin, side, print) of `blow-orders.tsv`, filled or not. Long and short apart. A factor «shrinks in December» if its December value is under the reference period's; the size of the shrink is the ratio, and the factor's part of the gap is ln(ratio) / ln($ ratio).

**Market columns of a week** (a day's value, then the mean of the week's days unless said):

| column | what |
|---|---|
| `coins` | coins with bars that day |
| `wide10`, `wide20` | coins with a day range (high / low - 1, UTC day) of 10 % / 20 % and more |
| `wide10_fine` | `wide10` among coins with the fine step |
| `range_med`, `range_p90` | median and 90th per cent of the day ranges |
| `alt_usd` | turnover of all coins but BTC and ETH, $ |
| `top10_share` | share of the 10 largest coins in `alt_usd` |
| `btc_ret7`, `btc_ret30` | BTC close over 7 / 30 days to the week's last day; empty where the window leaves the allowed days |
| `btc_range` | BTC's day range |
| `btc_share` | BTC's share of all turnover |
| `falling` | share of coins that closed the week under its open |
| `btc_corr` | median over coins of the correlation of hourly returns with BTC's in the week |
| `new`, `gone` | coins whose first / last day of bars falls in the week |
| `fine` | coins with price step / close under 0.01 % |
| `funding`, `funding_neg` | median coin's funding a day; share of coins with a negative day sum (to 19.12) |

**His three guesses**, each by its own columns: no volatile coins = `wide10`, `wide20`, `range_med`; a quiet market = `alt_usd`, `range_med`; BTC in a downtrend = `btc_ret7`, `btc_ret30`. A guess **stands** if (1) December's columns lie outside the middle half of the other periods' weeks in the guessed direction, and (2) the column goes with sticks or R a lot (below). (1) alone = «December is like that, it is not shown to matter».

**«Goes with»:** Spearman rank correlation over the weeks of the column with (a) fine-step sticks a week, all-coin sticks a week, (b) R a lot of the week. Band: 95 %, moving blocks of 4 weeks, 4 000 draws. One calendar month left out at a time (the week's month = of its 4th day): the lowest and highest value. A column **goes with** the target if the band excludes 0 and the sign holds with every month left out. The number of columns and tests is printed; at 95 % one test in 20 passes by chance.

**Likeness.** December = its days 1 - 25. Columns: `wide10`, `wide20`, `range_med`, `range_p90`, ln `alt_usd`, `btc_ret7`, `btc_range`, `falling`, `btc_corr`, `fine`. Each divided by its standard deviation over all weeks; Euclidean distance from December's value; the 5 nearest weeks of February - July, and what the strategy made in them.

**By chance.** Pool: the weeks outside December. A draw: one grid at random, whole weeks in random order, their long lots until December's count of longs, their short lots until December's count of shorts (the last week's lots in random order). 20 000 draws. Where December's $ stand = the share of draws at or under it. For 1 - 18 and 1 - 25 December.

**The evening before.** For each week with 7 allowed days before it: fine-step sticks of those 7 days, and `wide10` of the day before the week, against the next week's $ and sticks (Spearman, same band).

## Results (измерено; seen days; tables `december-regime/*.tsv`)

**In short.** December 1 - 25 earns less because a lot pays less: **R 0.24 against 0.51 in October and 0.65 in November** (February - July 0.27 - 0.80, March 0.07). No market column of the 19 goes with R a lot. His «нет монет волатильных» does not hold: December had more of them. What is scarce is wide-swinging coins **with a fine price step**, and BTC took a record share of the turnover.

### 1. The money opened (fine step, per 7 days, all sides; mean of four grids)

| period | sticks all | sticks fine | fine share | sent | filled | taken | lots | R a lot | notional $ | $ |
|---|---|---|---|---|---|---|---|---|---|---|
| Feb | 222 | 54 | 24 % | 0.94 | 0.47 | 1.00 | 23.9 | 0.27 | 292 | 31.8 |
| Mar | 220 | 45 | 20 % | 0.96 | 0.55 | 0.98 | 23.4 | 0.07 | 310 | 8.6 |
| Apr | 550 | 176 | 32 % | 0.96 | 0.50 | 0.99 | 83.2 | 0.37 | 305 | 152.0 |
| May | 209 | 75 | 36 % | 0.91 | 0.40 | 0.98 | 26.8 | 0.80 | 307 | 106.6 |
| Jun | 379 | 166 | 44 % | 0.92 | 0.41 | 1.00 | 62.2 | 0.38 | 301 | 118.9 |
| Jul | 271 | 84 | 31 % | 0.94 | 0.51 | 1.00 | 40.4 | 0.38 | 303 | 77.5 |
| Oct | 299 | 118 | 40 % | 0.92 | 0.47 | 0.98 | 49.7 | 0.51 | 290 | 127.0 |
| Nov | 229 | 51 | 22 % | 0.92 | 0.43 | 0.99 | 19.6 | 0.65 | 323 | 63.3 |
| Dec 1-18 | 520 | 82 | 16 % | 0.93 | 0.53 | 0.98 | 39.7 | 0.22 | 297 | 44.3 |
| Dec 19-25 | 176 | 19 | 11 % | 0.84 | 0.13 | 1.00 | 2.0 | 1.27 | 339 | 12.7 |
| **Dec 1-25** | 423 | 65 | **15 %** | 0.92 | 0.50 | 0.98 | 29.1 | **0.24** | 297 | 35.5 |

- **Shrinks:** R a lot (return on the notional 41 bps against 88 in October and 100 in November), not the size. Against November December has more fine sticks (×1.28) and fills (×1.17), so the whole gap is R (×0.38). Against October both: sticks ×0.55, R ×0.48.
- **Sent, filled, taken, notional** are ×0.90 - 1.23 of every earlier period: they do not make the gap.
- **Long / short, R a lot:** December 0.55 / 0.12; October 0.81 / 0.28; November 0.36 / 0.78. The low R is in shorts (`factors.tsv`, both sides of every period).
- **19 - 25 December** is another state: 2 lots, 13 % of orders filled; its R of 1.27 is two trades.

### 2. The market (a day's mean; `market.tsv` has every period and column)

| column | Feb - Jul | Oct | Nov | Dec 1-25 |
|---|---|---|---|---|
| coins ≥ 10 % / ≥ 20 % a day | 112 - 192 / 28 - 58 | 147 / 33 | 147 / 33 | 168 / 55 |
| the same ≥ 10 % with the fine step | 19 - 33 | 31 | 22 | **19** |
| coins with the fine step | 56 - 79 | 98 | 65 | **49** |
| median day range, % | 5.9 - 8.8 | 7.1 | 7.4 | 8.4 |
| alt turnover, $bn | 10.7 - 17.7 | 16.1 | 13.1 | 13.1 |
| BTC over 30 days, % | -19 .. +6 | -9 | -18 | **-30** |
| BTC share of turnover, % | 28 - 35 | 30 | 37 | **42** |
| share of coins falling in a week, % | 35 - 66 | 75 | 73 | 46 |

**Why so few fine-step coins: the price, not the exchange** (`finestep.tsv`). Fine in November and not in December: 19 coins, all 19 by the price alone, none by a coarser step; 26 coins got a finer step, none a coarser one. From October: 55 left, 52 by the price alone.

Funding: median 0.024 % a day, 25 % of coins negative (October 15 %, November 20 %), to 18.12 only, none for February - July in the store. Open interest and liquidations: no day table found on srv, not used.

### 3. His guesses, by the rule written before

19 columns × 3 targets = 57 tests; 9 pass, **all on the number of sticks, none on R a lot**; by chance about 3 of 57 would.

| guess | December against the 34 other weeks | goes with | stands |
|---|---|---|---|
| нет волатильных монет | **the opposite:** ≥ 10 %: 168 against a median of 134; ≥ 20 %: 55 against 34 | fine sticks 0.41 / 0.61 | **no** |
| рынок тихий | alt turnover 13.1 against 14.5 (just under the middle half, 8 weeks lower); median range 8.4 % against 6.9 %, not quiet | turnover with fine sticks 0.37 [0.12, 0.57] | **half:** less money, larger swings |
| биткоин в даунтренде | yes: 30 days -30 %, under all 26 weeks that have the number; 7 days -5.6 % | nothing (sticks -0.12 .. 0.14, R 0.07 - 0.17, bands over 0) | **December is so; not shown to matter** |
| или ещё чё | wide coins **with the fine step** 18.6 against 26.1 (1 week of 34 lower); BTC share 42 % against 32 % (above all 34) | fine sticks +0.55 and -0.43 | the candidates |

- **(a) sticks** go with: coins ≥ 20 % (0.61), range p90 (0.60), wide and fine (0.55), BTC share (-0.43), coins ≥ 10 % (0.41), alt turnover (0.37). Part of this is one thing seen twice: a 5 % stick itself widens its coin's day range.
- **(b) R a lot goes with nothing:** all 19 bands cover zero (the largest: funding 0.32 on 11 weeks, fine coins 0.23, falling -0.20, coins ≥ 20 % -0.20).
- So the columns speak about how many sticks there are, not about what December lost, which is R.

### 4. Weeks of February - July most like December (`like.tsv`)

| week | distance | fine sticks | lots | R a lot | $ |
|---|---|---|---|---|---|
| 22 - 28.02 | 2.46 | 64 | 28 | 0.36 | 50 |
| 21 - 27.06 | 2.70 | 86 | 26 | 0.25 | 32 |
| 8 - 14.02 | 2.83 | 37 | 12 | 0.45 | 27 |
| 1 - 7.03 | 2.83 | 35 | 15 | -0.22 | -17 |
| 14 - 20.06 | 3.00 | 195 | 84 | 0.35 | 148 |

Mean of the five: 48 $ a week against December's 35.5. Likeness is loose. BTC over 30 days (-30 %) and its share (42 %) are not in the distance, and no month of February - July reaches them (-19 .. +6 %, 28 - 35 %).

### 5. Is December low by chance (`chance.tsv`)

With the same count of longs and shorts from the other months' weeks: 1 - 18.12, 114 $ against a middle of 216 $ (90 % of draws 64 - 356): **13 of 100 draws are as low**. 1 - 25.12, 127 $ against 220 $: **15 of 100**. A weak month of about one in seven; chance is not excluded.

### 6. What was known the evening before (`evening.tsv`; a description, no filter)

| known | next week's $: rank corr. [band] | one month out | $ a week: low / middle / top third |
|---|---|---|---|
| fine sticks of the last 7 days | **0.49 [0.15, 0.68]** | 0.43 .. 0.57 | 33 / 98 / 116 |
| coins ≥ 10 % yesterday | 0.04 [-0.25, 0.29] | -0.03 .. 0.10 | 59 / 121 / 67 |

Last week's sticks order next week's money and sticks (0.57): busy stretches last. Not checked: how much of it is inside one month. The months left out here were added after the first run; the rest of the rule is as written.

## Checks and limits

- Counts: February - July sticks 7 965 (published 7 965), lots 1 119.75 and 2 141.19 $ equal; 1.10 - 18.12 sticks 3 640 (3 639). A month differs by up to 6 sticks (UTC print day against the published month).
- October reads 562.6 $ / 220 lots here against 569 in the month table (entry day UTC against exit month GMT+4).
- «102 trades / 114 $» of December is **1 - 18.12**; 1 - 25.12 is 104 / 126.6 $.
- 19 - 25.12: 19 fine sticks on grid 0 against the 18 of `week-dec25.md` (all coins 176, as the verifier counted); not traced.
- Bars are missing for 7 % of traded coin-days in February, 6 % in March, 4 % in April, under 2 % from May, none from July: the February - June coin counts are low by about that much.
- Seen days, 38 weeks, one December: a correlation over weeks is not a cause. Nothing here was tried as a filter.

Run: `alpha-look december` (`looks/src/december/`, tests beside), 40 s on srv, `/data/tk1125/december/` (`run.sh`).

# TK-1125, H-604: what regime December 2026 is

Owner words: «после будет задача - выяснить что  за режим такой в декабре. нет монет волатильных и рынок тихий, биткоин в даунтренде или ещзе че» · «меня че напрягает что ноябрь декабрь мелкий процент» · «ну вернее не мелкий. но как будто можно болше поискать в каждом месяце» · «поверхностные выводы ложно положительные ложноотрицательные не нужны».

Thesis: the strategy lives on sudden pushes in coins with a fine price step. See: how many coins swing widely and how much is traded in them. Do: nothing yet, a description. Why: if few coins swing, few sticks come and those that come are weaker, so the income falls without the rule being broken.

A description of seen days. No filter is proposed, nothing is tuned, no engine run.

## Written before the first number of this look

Already known when this was written (published): $ and trades by month, blows by month, the week of 19 - 25.12. Not yet computed: every market column, the factors, the correlations, the draws.

**Days:** 1 February - 31 July and 1 October - 25 December 2026. Bars of any other day are not decoded (the reader refuses). Listing and delisting use only the presence of a day in a coin's bar index.

**Sources.** Strategy: the stored one-clock runs (cell 3404, 4 ms, four grids, mean), `blow-orders.tsv` for sticks and orders, the site readers' `lots.tsv` (one 500 $ deposit a grid, fine step) for lots and $. Market: 1-min bars `/data/bars/m42` (prices), the engine's `days.tsv` (turnover, $) and `ticks.tsv` (price step of the day before). Funding: the funding rows of the bar store, to 19.12. Open interest and liquidations: no day table on srv, not used. Coins: the archive's crypto names of the two ranges, delisted included.

**Weeks.** 7 days each: from 1.02 (Feb - Jul; the last has 6 days), and backwards from 25.12 (Oct - Dec; 1.10 joins the first). Counts and $ of a week are per 7 days. A lot and a stick belong to the day of their entry / print, UTC (the published month tables go by the exit on GMT+4, so a month may differ by a few lots).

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

## Results

(not yet computed)
